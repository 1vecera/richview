// Host reason (ARC-03): publish dev's README to public main between releases, and record it where the next release reads its public base.
//
// A README change needs no release: `release.mjs readme` takes `README.md` and `docs/readme/` from the source (origin/dev), builds one commit on public
// main that changes nothing else, checks its links, pictures and private references, and with Daniel's go pushes it through the public guard with a
// lease. Each pushed commit is recorded in its own folder beside the releases (`readme-<sha8>/readme.json`) with the scans of the public tree it
// leaves, so the next promoted release takes it as `publicBefore` (lib/promoted.mts) and its seed review compares against those scans.
import { execFileSync, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, posix } from "node:path";
import { LINEAR_ID } from "../../rv-gate/lib/checks.mts";
import { loadDescriptor } from "./descriptor.mts";
import { validateWords } from "./go.mts";
import { parseSteps } from "./journal.mts";
import { releaseRoot } from "./promoted.mts";

export const PUBLIC_URL = "git@github.com:1vecera/richview.git";
/** The paths the README route publishes. Everything else on public main changes only through a release. */
export const README_PATHS = ["README.md", "docs/readme"];
export const isReadmePath = (path: string) => path === "README.md" || path.startsWith("docs/readme/");
/** The picture types the README shows, each with the bytes its file starts with. */
const PICTURES: Record<string, (b: Buffer) => boolean> = {
	webp: (b) => b.subarray(0, 4).toString("latin1") === "RIFF" && b.subarray(8, 12).toString("latin1") === "WEBP",
	png: (b) => b.subarray(0, 8).equals(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])),
	gif: (b) => /^GIF8[79]a$/.test(b.subarray(0, 6).toString("latin1")),
	jpg: (b) => b[0] === 0xff && b[1] === 0xd8 && b[2] === 0xff,
	jpeg: (b) => b[0] === 0xff && b[1] === 0xd8 && b[2] === 0xff,
	svg: (b) => /<svg[\s>]/.test(b.subarray(0, 4096).toString("utf8")) && !/<script|\bon[a-z]+\s*=|javascript:/i.test(b.toString("utf8")),
};
const extension = (path: string) => /\.([a-z0-9]+)$/i.exec(path)?.[1].toLowerCase() ?? "";

export type ReadmeChange = {status: string; path: string};
/** One README commit on public main, as `readme-<sha8>/readme.json` records it. */
export type ReadmeRecord = {
	schema: 1; kind: "readme"; public: string; parent: string; tree: string; source: string;
	/** The release whose seed the chain of README commits starts from, the seed and its tag. */
	base: {release: string; seed: string; tag: string};
	changes: ReadmeChange[]; author: {name: string; email: string}; message: string;
	/** `pushed` by this command, or `adopted`: pushed by hand and recorded after checking it is the commit this command builds. */
	how: "pushed" | "adopted"; at: string; go: string;
	/** The scans of the public tree at `public` that the next seed review compares against (named like a release's: scan-<sha8>-*). */
	scans: {privateScan: string; fonts: string; fontsFrom: string};
};
export type RecordedReadme = ReadmeRecord & {folder: string};

const SHA40 = /^[0-9a-f]{40}$/;
function need(ok: unknown, message: string): asserts ok { if (!ok) throw new Error(message); }

/** Every README record beside the releases. */
export function readmeRecords(root: string): RecordedReadme[] {
	if (!existsSync(root)) return [];
	return readdirSync(root).filter((name) => /^readme-[0-9a-f]{8}$/.test(name) && existsSync(join(root, name, "readme.json"))).map((folder) => {
		const record = JSON.parse(readFileSync(join(root, folder, "readme.json"), "utf8")) as ReadmeRecord;
		need(record.schema === 1 && record.kind === "readme" && SHA40.test(record.public) && SHA40.test(record.parent) && folder === `readme-${record.public.slice(0, 8)}`, `README record ${folder} is malformed`);
		return { ...record, folder };
	});
}

/**
 * The README commits on top of a release's seed, oldest first: the record whose parent is the seed, then the one whose parent is that commit, and so on.
 * Two records on one parent are a fork that no push could have made through the lease, so they refuse.
 */
export function readmeChain(root: string, seed: string): RecordedReadme[] {
	const byParent = new Map<string, RecordedReadme[]>();
	for (const record of readmeRecords(root)) byParent.set(record.parent, [...(byParent.get(record.parent) ?? []), record]);
	const chain: RecordedReadme[] = [];
	for (let at = seed; byParent.has(at);) {
		const next = byParent.get(at)!;
		need(next.length === 1, `Two README records start from ${at.slice(0, 8)} (${next.map((r) => r.folder).join(", ")}); keep the one public main has`);
		need(next[0].base.seed === seed, `README record ${next[0].folder} names seed ${next[0].base.seed.slice(0, 8)}, not ${seed.slice(0, 8)}`);
		need(!chain.includes(next[0]), "The README records form a loop");
		chain.push(next[0]); at = next[0].public;
	}
	for (const record of chain) for (const file of [record.scans.privateScan, record.scans.fonts]) need(existsSync(join(root, record.folder, file)), `README record ${record.folder} is missing its scan ${file}`);
	return chain;
}

/** The release that last pushed public main: the highest-numbered release whose journal holds `ok-21-push`, its seed and its tag. */
export function lastPublicRelease(root: string) {
	const releases = existsSync(root) ? readdirSync(root).filter((name) => /^release-\d+$/.test(name)).sort((a, b) => Number(b.slice(8)) - Number(a.slice(8))) : [];
	for (const name of releases) {
		const file = join(root, name, "release.json");
		if (!existsSync(file)) continue;
		const desc = loadDescriptor(file), steps = join(desc.journal, "steps.tsv");
		if (!existsSync(steps)) continue;
		const keys = parseSteps(readFileSync(steps, "utf8"));
		if (keys.get("ok-21-push") !== "yes") continue;
		const seed = keys.get("SEED")!;
		need(SHA40.test(seed ?? ""), `${name} pushed public main but its journal names no seed`);
		return { release: name, seed, tag: desc.tag, desc };
	}
	throw new Error(`No release in ${root} has pushed public main (ok-21-push)`);
}

// ---- git, with the public repository read and written under a clean configuration, as the kit's `pub` does (steps/lib.sh) ----

function cleanEnv(extra: NodeJS.ProcessEnv = {}) {
	const env: NodeJS.ProcessEnv = { ...process.env, GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_SYSTEM: "/dev/null", GIT_CONFIG_NOSYSTEM: "1", GIT_TERMINAL_PROMPT: "0", ...extra };
	for (const key of Object.keys(env)) if (key === "GIT_CONFIG_COUNT" || key === "GIT_CONFIG_PARAMETERS" || /^GIT_CONFIG_(KEY|VALUE)_\d+$/.test(key) || key === "GIT_DIR" || key === "GIT_INDEX_FILE" || key === "GIT_WORK_TREE") delete env[key];
	return env;
}
const run = (cwd: string, args: string[], { input, env, clean = false }: {input?: string | Buffer; env?: NodeJS.ProcessEnv; clean?: boolean} = {}) =>
	execFileSync("git", args, { cwd, input, env: clean ? cleanEnv(env) : { ...process.env, ...env }, maxBuffer: 256 << 20, stdio: ["pipe", "pipe", "pipe"] });
const git = (cwd: string, ...args: string[]) => run(cwd, args).toString("utf8").trim();
const pub = (cwd: string, ...args: string[]) => run(cwd, args, { clean: true }).toString("utf8").trim();

/** The public URL: the public repository itself, or a stand-in repository under the cutover kit's `standins` (the rule next-release.sh keeps). */
export function checkPublicUrl(url: string, kit: string) {
	if (url === PUBLIC_URL) return url;
	need(url.startsWith("file://"), "The public URL must be the public repository or a local stand-in");
	const path = realpathSync(new URL(url).pathname), stands = realpathSync(join(kit, "standins"));
	need(path.startsWith(stands + "/"), "The stand-in public repository is outside the kit's standins");
	return url;
}

/** The refs of the public repository: main and the tags asked for (a tag's peeled commit wins). */
function publicRefs(cwd: string, url: string, tags: string[]) {
	const lines = pub(cwd, "ls-remote", url, "refs/heads/main", ...tags.flatMap((t) => [`refs/tags/${t}`, `refs/tags/${t}^{}`])).split("\n").filter(Boolean);
	const refs = new Map<string, string>();
	for (const line of lines) {
		const [sha, ref] = line.split("\t");
		const name = ref.replace(/\^\{\}$/, "");
		if (ref.endsWith("^{}") || !refs.has(name)) refs.set(name, sha);
	}
	return refs;
}

// ---- the checks of the README tree ----

/** GitHub's anchor for a heading: lower case, punctuation dropped, spaces as hyphens; a repeated heading gets -1, -2. */
export function headingAnchors(markdown: string) {
	const anchors = new Set<string>(), seen = new Map<string, number>();
	for (const [, text] of stripCode(markdown).matchAll(/^#{1,6}[ \t]+(.+?)[ \t#]*$/gm)) {
		const plain = text.replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1").replace(/<[^>]+>/g, "").replace(/[`*~]/g, "");
		const slug = plain.trim().toLowerCase().replace(/[^\p{L}\p{N}\s_-]/gu, "").replace(/\s/g, "-");
		const n = seen.get(slug) ?? 0;
		anchors.add(n ? `${slug}-${n}` : slug); seen.set(slug, n + 1);
	}
	for (const [, id] of markdown.matchAll(/<a\s[^>]*(?:id|name)="([^"]+)"/g)) anchors.add(id);
	return anchors;
}
/** Markdown without fenced code blocks and code spans, whose text is not a link. */
function stripCode(markdown: string) {
	return markdown.replace(/^(`{3,}|~{3,})[^\n]*\n[\s\S]*?^\1[ \t]*$/gm, "").replace(/`[^`\n]*`/g, "");
}
/** Every link and picture a Markdown file names: Markdown links and pictures, reference definitions, and href, src and srcset in its HTML. */
export function linksOf(markdown: string) {
	const text = stripCode(markdown), links: string[] = [];
	for (const [, target] of text.matchAll(/!?\[[^\]]*\]\(\s*<?([^)\s>]+)>?(?:\s+"[^"]*")?\s*\)/g)) links.push(target);
	for (const [, target] of text.matchAll(/^[ \t]*\[[^\]]+\]:[ \t]*<?(\S+?)>?(?:[ \t].*)?$/gm)) links.push(target);
	for (const [, target] of text.matchAll(/\s(?:href|src)="([^"]+)"/g)) links.push(target);
	for (const [, set] of text.matchAll(/\ssrcset="([^"]+)"/g)) for (const part of set.split(",")) links.push(part.trim().split(/\s+/)[0]);
	return [...new Set(links.filter(Boolean))];
}

type Tree = {kind: (path: string) => "blob" | "tree" | undefined; blob: (path: string) => Buffer};
function treeOf(cwd: string, commit: string): Tree {
	const entries = new Map<string, {type: string; sha: string}>();
	for (const line of run(cwd, ["ls-tree", "-r", "-t", "-z", "--full-tree", commit]).toString("utf8").split("\0").filter(Boolean)) {
		const tab = line.indexOf("\t"), [, type, sha] = line.slice(0, tab).split(" ");
		entries.set(line.slice(tab + 1), { type, sha });
	}
	return {
		kind: (path) => { const type = entries.get(path.replace(/\/$/, ""))?.type; return type === "blob" || type === "tree" ? type : undefined; },
		blob: (path) => run(cwd, ["cat-file", "blob", entries.get(path)!.sha]),
	};
}

/** What is wrong with the links and pictures of the README files at a commit, one line each; empty when nothing is. */
export function checkLinks(tree: Tree, files: string[]) {
	const problems: string[] = [];
	for (const file of files.filter((f) => f.endsWith(".md"))) {
		const markdown = tree.blob(file).toString("utf8"), here = posix.dirname(file);
		for (const link of linksOf(markdown)) {
			if (/^[a-z][a-z0-9+.-]*:/i.test(link) || link.startsWith("//")) continue; // https:, mailto: and the like are outside the tree
			const [rawPath, anchor] = link.split("#", 2);
			let path: string;
			try { path = decodeURIComponent(rawPath.split("?")[0]); } catch { problems.push(`${file}: ${link} is not a valid link`); continue; }
			const target = path ? posix.normalize(path.startsWith("/") ? path.slice(1) : posix.join(here, path)) : file;
			if (target.startsWith("../") || target === "..") { problems.push(`${file}: ${link} points outside the repository`); continue; }
			const kind = tree.kind(target);
			if (!kind) { problems.push(`${file}: ${link} names ${target}, which public main would not have`); continue; }
			if (anchor && kind === "blob" && target.endsWith(".md") && !headingAnchors(tree.blob(target).toString("utf8")).has(anchor)) problems.push(`${file}: ${link} names no heading in ${target}`);
			if (kind === "blob" && PICTURES[extension(target)] && !PICTURES[extension(target)](tree.blob(target))) problems.push(`${file}: ${target} is not a ${extension(target)} picture`);
		}
	}
	return problems;
}

/** The kinds of file the README route publishes: Markdown and the pictures it shows. A font, page or data file would change the public tree's scans. */
export function checkKinds(tree: Tree, changes: ReadmeChange[]) {
	const problems: string[] = [];
	for (const { status, path } of changes) {
		if (!isReadmePath(path)) { problems.push(`${path} is outside README.md and docs/readme/`); continue; }
		if (status === "D") continue;
		const ext = extension(path);
		if (ext !== "md" && !PICTURES[ext]) { problems.push(`${path}: the README route publishes Markdown and pictures (${Object.keys(PICTURES).join(", ")}), not .${ext || "(none)"}`); continue; }
		const bytes = tree.blob(path);
		if (!bytes.length) problems.push(`${path} is empty`);
		else if (PICTURES[ext] && !PICTURES[ext](bytes)) problems.push(`${path} is not a ${ext} picture${ext === "svg" ? " without script" : ""}`);
	}
	return problems;
}

// ---- the route ----

export type ReadmeOptions = {
	/** The private repository (its origin, its release folders under tmp/team/launch/d16/launch). */ repo: string;
	/** The source commit or ref; origin/dev after a fetch when not given. */ source?: string;
	/** Daniel's words and their date; without them the route is a dry run. */ go?: string;
	/** Record a commit already on public main (pushed by hand) instead of building and pushing one. */ adopt?: string;
	message?: string; publicUrl?: string;
	/** The cutover kit (public-hooks/pre-push, standins) and the launch folder (the private-term scanner and Gitleaks), both outside git. */ kit?: string; launch?: string;
	log?: (line: string) => void; now?: () => Date;
};
export type ReadmeResult = {outcome: "current" | "dry-run" | "pushed" | "adopted"; commit?: string; parent: string; record?: string; changes: ReadmeChange[]};

/** One line per finding of the private-term scanner (outside git, like its rules) and Gitleaks on the changed README files. */
function scanFiles({ launch, checkout, commit, source, repo, changed, out }: {launch: string; checkout: string; commit: string; source: string; repo: string; changed: string[]; out: string}) {
	const scanner = join(launch, "d15/repo-move/private-scan.cjs"), gitleaks = join(launch, "restage/dl-gitleaks/gitleaks");
	need(existsSync(scanner) && existsSync(gitleaks), `The private-term scanner and Gitleaks are not in ${launch}`);
	const scanFile = join(out, `scan-${commit.slice(0, 8)}-private-scan.json`);
	const scan = spawnSync(process.execPath, [scanner, source, commit, checkout, scanFile], { cwd: repo, encoding: "utf8" });
	need(scan.status === 0, `The private-term scan failed: ${(scan.stderr || scan.stdout).trim().slice(0, 400)}`);
	const result = JSON.parse(readFileSync(scanFile, "utf8")) as {current: {commit: string; findings: {kind: string; path: string; line: number}[]}};
	need(result.current?.commit === commit, "The private-term scan describes another commit");
	const problems = result.current.findings.filter((f) => changed.includes(f.path)).map((f) => `${f.path}:${f.line} has a private reference (${f.kind})`);
	const files = join(out, "changed"), report = join(out, "gitleaks.json");
	for (const path of changed) { mkdirSync(dirname(join(files, path)), { recursive: true }); writeFileSync(join(files, path), run(checkout, ["show", `${commit}:${path}`])); }
	if (changed.length) {
		const leaks = spawnSync(gitleaks, ["dir", "--redact=100", "--report-format", "json", "--report-path", report, files], { encoding: "utf8" });
		const found = existsSync(report) ? (JSON.parse(readFileSync(report, "utf8")) as {File: string}[]) : null;
		if (!found) problems.push(`Gitleaks wrote no report (exit ${leaks.status})`);
		else for (const leak of found) problems.push(`${leak.File.startsWith(files + "/") ? leak.File.slice(files.length + 1) : leak.File} has a Gitleaks finding`);
	}
	return { problems, scanFile };
}

/**
 * Build the README commit on public main and check it; with Daniel's go, push it through the public guard with a lease and record it. Refuses, naming
 * why, when public main is not the last recorded state, a release prepared on it waits for its push, anything but the README would change, or a check fails.
 */
export function readmeRoute(opts: ReadmeOptions): ReadmeResult {
	const log = opts.log ?? ((line: string) => process.stdout.write(`${line}\n`));
	const repo = opts.repo, root = releaseRoot(repo), now = opts.now ?? (() => new Date());
	const kit = opts.kit ?? process.env.RV_CUTOVER_KIT ?? join(repo, "tmp/team/launch/cutover-kit");
	const launch = opts.launch ?? join(repo, "tmp/team/launch");
	const url = checkPublicUrl(opts.publicUrl ?? PUBLIC_URL, kit);
	const go = opts.go === undefined ? undefined : validateWords(opts.go);
	need(!opts.adopt || (SHA40.test(opts.adopt) && go), "--adopt takes the full commit on public main and the words of the go that pushed it (--go)");
	if (!opts.source) git(repo, "fetch", "-q", "origin", "dev");
	const source = git(repo, "rev-parse", "--verify", `${opts.source ?? "origin/dev"}^{commit}`);

	// Where public main should be: the last public release's seed, and the README commits recorded on it.
	const base = lastPublicRelease(root), chain = readmeChain(root, base.seed), tip = chain.at(-1);
	const parent = tip?.public ?? base.seed, scansFrom = tip?.folder ?? base.release;
	log(`Public main should be ${parent.slice(0, 10)}: ${tip ? `the README commit ${tip.folder} (${chain.length} on ${base.tag}'s seed ${base.seed.slice(0, 10)})` : `${base.tag}'s seed from ${base.release}`}.`);
	pendingRelease(repo, root, parent);
	const refs = publicRefs(repo, url, [base.tag]), main = refs.get("refs/heads/main");
	need(refs.get(`refs/tags/${base.tag}`) === base.seed, `Public ${base.tag} is at ${refs.get(`refs/tags/${base.tag}`)?.slice(0, 10) ?? "nothing"}, not ${base.release}'s seed ${base.seed.slice(0, 10)}`);
	if (opts.adopt) need(main === opts.adopt, `Public main is ${main?.slice(0, 10)}, not the commit to adopt ${opts.adopt.slice(0, 10)}`);
	else need(main === parent, `Public main is ${main?.slice(0, 10)}, not ${parent.slice(0, 10)}: something reached it outside the README route and the releases. Record it with --adopt if it is a README commit, or reconcile it first`);

	const work = mkdtempSync(join(tmpdir(), "rv-readme-")), checkout = join(work, "checkout"), out = join(work, "scans");
	try {
		mkdirSync(out);
		run(work, ["init", "-q", "--initial-branch=unborn", checkout], { clean: true });
		pub(checkout, "fetch", "-q", "--no-tags", url, `refs/heads/main:refs/heads/main`);
		need(git(checkout, "rev-parse", "refs/heads/main") === main, "Public main moved during the fetch");
		need(git(checkout, "rev-parse", "--is-shallow-repository") === "false", "The public fetch is shallow");

		// The tree: public main's, with README.md and docs/readme/ exactly as the source has them. Blobs are copied one by one, so no private commit enters.
		const index = { GIT_INDEX_FILE: join(work, "index") };
		run(checkout, ["read-tree", parent], { env: index });
		run(checkout, ["rm", "-r", "-q", "--cached", "--ignore-unmatch", "--", ...README_PATHS], { env: index });
		for (const line of run(repo, ["ls-tree", "-r", "-z", source, "--", ...README_PATHS]).toString("utf8").split("\0").filter(Boolean)) {
			const tab = line.indexOf("\t"), [mode, type, sha] = line.slice(0, tab).split(" "), path = line.slice(tab + 1);
			need(type === "blob" && (mode === "100644" || mode === "100755"), `${path} is not a plain file (${mode} ${type})`);
			const copied = run(checkout, ["hash-object", "-w", "--stdin"], { input: run(repo, ["cat-file", "blob", sha]) }).toString("utf8").trim();
			need(copied === sha, `${path} changed in the copy`);
			run(checkout, ["update-index", "--add", "--cacheinfo", `${mode},${sha},${path}`], { env: index });
		}
		const tree = run(checkout, ["write-tree"], { env: index }).toString("utf8").trim();
		const status = run(checkout, ["diff-tree", "-r", "-z", "--no-renames", "--name-status", parent, tree]).toString("utf8").split("\0").filter(Boolean);
		const changes: ReadmeChange[] = [];
		for (let i = 0; i < status.length; i += 2) changes.push({ status: status[i], path: status[i + 1] });
		if (!changes.length) {
			need(!opts.adopt, `${opts.adopt?.slice(0, 10)} changes nothing of ${parent.slice(0, 10)}'s README; there is nothing to adopt`);
			log(`Public main already has the README of ${source.slice(0, 10)}. Nothing to publish.`);
			return { outcome: "current", parent, changes };
		}
		log(`README of ${source.slice(0, 10)} against public main ${parent.slice(0, 10)}:`);
		for (const { status: s, path } of changes) log(`  ${s} ${path}`);

		// The commit: the identity of public main's commit, as a release's seed takes it (steps/15-seed.sh), and a message with no private reference.
		const [name, email] = git(checkout, "show", "-s", "--format=%an%x00%ae", parent).split("\0");
		const message = opts.message ?? "Update the README";
		need(!/[\r\n]/.test(message) && message.trim().length >= 4, "The commit message is one line");
		let commit: string;
		if (opts.adopt) {
			commit = opts.adopt;
			need(git(checkout, "rev-list", "--parents", "-n", "1", commit) === `${commit} ${parent}`, `${commit.slice(0, 10)} is not one commit on ${parent.slice(0, 10)}`);
			need(git(checkout, "rev-parse", `${commit}^{tree}`) === tree, `${commit.slice(0, 10)} is not the README of ${source.slice(0, 10)} on ${parent.slice(0, 10)}: it changes something else, or another README`);
			need(git(checkout, "show", "-s", "--format=%an%x00%ae", commit) === `${name}\0${email}`, `${commit.slice(0, 10)} has another author than public main`);
		} else {
			const stamp = now().toISOString().replace(/\.\d{3}Z$/, "Z");
			const identity = { GIT_AUTHOR_NAME: name, GIT_AUTHOR_EMAIL: email, GIT_AUTHOR_DATE: stamp, GIT_COMMITTER_NAME: name, GIT_COMMITTER_EMAIL: email, GIT_COMMITTER_DATE: stamp };
			commit = run(checkout, ["commit-tree", tree, "-p", parent], { input: `${message}\n`, env: identity, clean: true }).toString("utf8").trim();
		}
		const commitMessage = git(checkout, "show", "-s", "--format=%B", commit);

		// The checks: the kinds of file, links and pictures, issue ids, the private-term scan and Gitleaks.
		const at = treeOf(checkout, commit), live = changes.filter((c) => c.status !== "D").map((c) => c.path);
		const readmes = ["README.md", ...live.filter((p) => p.endsWith(".md") && p !== "README.md")].filter((p) => at.kind(p) === "blob");
		const problems = [...checkKinds(at, changes), ...checkLinks(at, readmes)];
		if (LINEAR_ID.test(commitMessage)) problems.push("The commit message has an issue id");
		for (const path of live) {
			const text = at.blob(path).toString("latin1"), line = text.split("\n").findIndex((l) => LINEAR_ID.test(l));
			if (line >= 0) problems.push(`${path}:${line + 1} has an issue id`);
		}
		const scans = scanFiles({ launch, checkout, commit, source, repo, changed: live, out });
		problems.push(...scans.problems);
		need(!problems.length, `The README commit is refused:\n${problems.map((p) => `  - ${p}`).join("\n")}`);
		log(`Checks passed: only README paths change; ${readmes.length} Markdown file(s) with every local link and picture present; no issue id, private reference or Gitleaks finding in ${live.length} changed file(s).`);

		// The scans the next release's seed review compares against: the private-term scan of this commit, and the font inventory, which a README change cannot move.
		const fontsFrom = join(root, scansFrom, `scan-${parent.slice(0, 8)}-fonts.json`), previousScan = join(root, scansFrom, `scan-${parent.slice(0, 8)}-private-scan.json`);
		need(existsSync(fontsFrom) && existsSync(previousScan) && JSON.parse(readFileSync(previousScan, "utf8")).current?.commit === parent, `${scansFrom} lacks the scans of public main ${parent.slice(0, 8)}`);
		copyFileSync(fontsFrom, join(out, `scan-${commit.slice(0, 8)}-fonts.json`));

		const push = ["-c", `core.hooksPath=${join(kit, "public-hooks")}`, "push", `--force-with-lease=refs/heads/main:${parent}`, "--no-follow-tags", "--no-recurse-submodules", url, `${commit}:refs/heads/main`];
		if (!go) {
			log(`Would push ${commit.slice(0, 10)} (parent ${parent.slice(0, 10)}, "${message}", ${name} <${email}>) with: git ${push.join(" ")}`);
			log(`Dry run: nothing was pushed or recorded. Give Daniel's words and their date with --go "<words>" to publish.`);
			return { outcome: "dry-run", commit, parent, changes };
		}

		// The record, staged beside the releases before the push and moved into place once public main has it.
		const folder = `readme-${commit.slice(0, 8)}`, staging = mkdtempSync(join(root, ".readme-"));
		const record: ReadmeRecord = { schema: 1, kind: "readme", public: commit, parent, tree, source, base: { release: base.release, seed: base.seed, tag: base.tag },
			changes, author: { name, email }, message: commitMessage, how: opts.adopt ? "adopted" : "pushed", at: now().toISOString(), go: go!,
			scans: { privateScan: `scan-${commit.slice(0, 8)}-private-scan.json`, fonts: `scan-${commit.slice(0, 8)}-fonts.json`, fontsFrom: `${scansFrom}/scan-${parent.slice(0, 8)}-fonts.json` } };
		try {
			need(!existsSync(join(root, folder)), `${folder} is already recorded`);
			for (const file of [record.scans.privateScan, record.scans.fonts]) copyFileSync(join(out, file), join(staging, file));
			writeFileSync(join(staging, "readme.json"), `${JSON.stringify(record, null, 2)}\n`, { mode: 0o600 });
			if (!opts.adopt) {
				run(checkout, ["config", "richview.publicRoot", git(checkout, "rev-list", "--max-parents=0", commit)]);
				for (const r of git(repo, "rev-list", "--max-parents=0", source).split("\n")) run(checkout, ["config", "--add", "richview.privateRoot", r]);
				const pushed = spawnSync("git", push, { cwd: checkout, env: cleanEnv(), encoding: "utf8" });
				log((pushed.stderr + pushed.stdout).trim());
				need(pushed.status === 0, "The push was refused; public main is unchanged");
				const after = publicRefs(repo, url, []).get("refs/heads/main");
				need(after === commit, `Public main is ${after?.slice(0, 10)} after the push, not ${commit.slice(0, 10)}. Look at it, then record it with --adopt if it is this commit`);
			}
			renameSync(staging, join(root, folder));
		} finally { rmSync(staging, { recursive: true, force: true }); }
		log(`${opts.adopt ? "Recorded" : "Pushed and recorded"} ${commit} on public main in ${join(root, folder)}. The next release builds its seed on it.`);
		return { outcome: opts.adopt ? "adopted" : "pushed", commit, parent, record: join(root, folder), changes };
	} finally { rmSync(work, { recursive: true, force: true }); }
}

/**
 * A prepared release whose public push is still to come built its seed on public main as it is now; a README commit would make it refuse at 20-seed. The release
 * publishes its source's README anyway, so the route waits for it: the selected release (current-release.json) while its source is pre-prod and it has not pushed.
 */
function pendingRelease(repo: string, root: string, parent: string) {
	const pointer = join(root, "current-release.json");
	if (!existsSync(pointer)) return;
	const { descriptor } = JSON.parse(readFileSync(pointer, "utf8")) as {descriptor: string};
	if (!descriptor || !existsSync(descriptor)) return;
	const desc = loadDescriptor(descriptor), steps = join(desc.journal, "steps.tsv");
	const keys = existsSync(steps) ? parseSteps(readFileSync(steps, "utf8")) : new Map<string, string>();
	if (keys.get("ok-21-push") === "yes" || desc.publicBefore !== parent) return;
	const parts = keys.get("DEPLOY_PARTS");
	if (parts && !parts.split(",").includes("public")) return;
	const preprod = git(repo, "ls-remote", "origin", "refs/heads/pre-prod").split("\t")[0];
	need(preprod !== desc.final, `${desc.name} (${desc.tag}, ${desc.candidate}) is prepared on public main ${parent.slice(0, 10)} and has not pushed; it publishes its source's README. Release it first, or wait until a newer full supersedes it`);
}
