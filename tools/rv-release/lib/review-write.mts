// Host reason (ARC-03): builds the Worker bundle the way wrangler would for a deploy (dry run, nothing uploaded) and runs the Windows walk's stamping script at two commits, to record what a refactor of that source changed and did not change.
// The record it writes is the one lib/review.mts checks; nothing here is trusted by the check except the digests git can recompute and the stored files' own bytes.
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { CHANGE, CHANGE_KEYS, checkReview, diffDigest, patchText, pathsDigest, REVIEWS, textDigest, VERDICT } from "./review.mts";
import type { Artifact, Equal, Review } from "./review.mts";

export type Kind = "site-worker" | "windows-walk";
export const KINDS: Record<Kind, string[]> = {
	"site-worker": ["cloudflare/", "wrangler.toml"],
	"windows-walk": ["tools/windows-e2e/walk.sh", "tools/windows-e2e/first-boot.ps1.template"],
};

const git = (repo: string, ...args: string[]) => execFileSync("git", ["-C", repo, ...args], { encoding: "buffer", maxBuffer: 256 * 1024 * 1024 });
const show = (repo: string, commit: string, path: string) => git(repo, "show", `${commit}:${path}`).toString("utf8");

/** esbuild names each bundled module in a comment line of its own (`// cloudflare/interest-worker.mjs`); the file's name is not behaviour. Nothing else is removed. */
export const normalizeBundle = (js: string) => js.split("\n").filter((line) => !/^\/\/ [A-Za-z0-9_./-]+\.(?:mjs|mts|ts|js)$/.test(line)).join("\n");
/** The Worker's entry line names a file; the bundle and everything else in the configuration are compared as they are. */
export const normalizeConfig = (toml: string) => toml.split("\n").filter((line) => !/^main\s*=/.test(line)).join("\n");
/** The walk driver calls the stamping script by file name; the migration renamed the file. */
export const normalizeWalk = (script: string) => script.replaceAll('stamp.mts"', 'stamp.mjs"');

type Side = {text: string; name: string};
const pair = (name: string, a: Side, b: Side, files: [string, string]): {equal: Equal; stored: {name: string; text: string}[]} => ({
	equal: { name, old: textDigest(a.text), new: textDigest(b.text), artifacts: files },
	stored: [{ name: files[0], text: a.text }, { name: files[1], text: b.text }],
});
const plain = (name: string, a: string, b: string): Equal => ({ name, old: textDigest(a), new: textDigest(b) });

/** The Worker the website deploys, as wrangler bundles it at one commit: a dry run, with no credentials and nothing uploaded. */
function bundleAt(repo: string, commit: string, wrangler: string, node_modules: string) {
	const dir = mkdtempSync(join(tmpdir(), "rvreview-"));
	try {
		execFileSync("tar", ["-x", "-C", dir], { input: git(repo, "archive", "--format=tar", commit, "wrangler.toml", "cloudflare"), maxBuffer: 256 * 1024 * 1024 });
		mkdirSync(join(dir, "dist/web"), { recursive: true });
		writeFileSync(join(dir, "dist/web/index.html"), "review\n");
		symlinkSync(node_modules, join(dir, "node_modules"));
		const env = { ...process.env, CI: "1", WRANGLER_SEND_METRICS: "false", WRANGLER_LOG: "warn" } as Record<string, string | undefined>;
		for (const key of Object.keys(env)) if (/^CLOUDFLARE_|^CF_/.test(key)) delete env[key];
		execFileSync(wrangler, ["deploy", "--dry-run", "--outdir", "out", "--config", "wrangler.toml"], { cwd: dir, env, stdio: "pipe" });
		const main = /^main\s*=\s*"([^"]+)"/m.exec(readFileSync(join(dir, "wrangler.toml"), "utf8"))?.[1];
		if (!main) throw new Error(`wrangler.toml at ${commit} names no main`);
		const entry = join(dir, "out", `${main.split("/").pop()!.replace(/\.[^.]+$/, "")}.js`);
		return { bundle: readFileSync(entry, "utf8"), toml: readFileSync(join(dir, "wrangler.toml"), "utf8"), version: execFileSync(wrangler, ["--version"], { encoding: "utf8" }).trim() };
	} finally { rmSync(dir, { recursive: true, force: true }); }
}

function siteWorker(repo: string, old: string, final: string, wrangler: string, node_modules: string) {
	const a = bundleAt(repo, old, wrangler, node_modules), b = bundleAt(repo, final, wrangler, node_modules);
	const bundle = pair("the Worker bundle wrangler would deploy (dry run), without its module path comments", { text: normalizeBundle(a.bundle), name: "old" }, { text: normalizeBundle(b.bundle), name: "new" }, ["bundle-old.js", "bundle-new.js"]);
	const config = pair("wrangler.toml except the main line", { text: normalizeConfig(a.toml), name: "old" }, { text: normalizeConfig(b.toml), name: "new" }, ["wrangler-old.toml", "wrangler-new.toml"]);
	const treeOf = (commit: string) => git(repo, "rev-parse", `${commit}:cloudflare/migrations`).toString("utf8").trim();
	return {
		method: `wrangler ${a.version} deploy --dry-run --outdir at each commit, no credentials, nothing uploaded; esbuild module path comments removed from the bundle; the entry file name removed from wrangler.toml. The rest of cloudflare/ (the Publish Worker, README) is not part of the website's deploy`,
		equal: [bundle.equal, config.equal, plain("the D1 migrations folder (git tree)", treeOf(old), treeOf(final))],
		stored: [...bundle.stored, ...config.stored],
	};
}

/** Run the stamping script of one commit on fixed inputs: the emitted installer, what it prints, and how it refuses a bad commit. */
function stampAt(repo: string, commit: string, script: string, template: string) {
	const dir = mkdtempSync(join(tmpdir(), "rvreview-"));
	try {
		const file = join(dir, script);
		writeFileSync(file, show(repo, commit, `tools/windows-e2e/${script}`));
		writeFileSync(join(dir, "archive.tar.gz"), "review archive\n");
		writeFileSync(join(dir, "install-template.ps1"), template);
		const final = "0123456789abcdef0123456789abcdef01234567", base = "http://127.0.0.1:8765";
		const stdout = execFileSync(process.execPath, [file, join(dir, "install-template.ps1"), join(dir, "archive.tar.gz"), final, base, join(dir, "install.ps1")], { encoding: "utf8" });
		let refusal = "";
		try { execFileSync(process.execPath, [file, join(dir, "install-template.ps1"), join(dir, "archive.tar.gz"), "zz", base, join(dir, "bad.ps1")], { encoding: "utf8", stdio: "pipe" }); refusal = "accepted"; } catch (error) {
			const err = error as {status?: number; stderr?: string};
			refusal = `exit ${err.status}: ${/^Error: (.*)$/m.exec(err.stderr ?? "")?.[1]?.replace(/stamp\.m[jt]s/g, "stamp") ?? "no message"}`;
		}
		return { installer: readFileSync(join(dir, "install.ps1"), "utf8"), stdout: stdout.replaceAll(dir, "<dir>"), refusal };
	} finally { rmSync(dir, { recursive: true, force: true }); }
}

function windowsWalk(repo: string, old: string, final: string) {
	const template = show(repo, final, "scripts/install.ps1");
	const a = stampAt(repo, old, "stamp.mjs", template), b = stampAt(repo, final, "stamp.mts", template);
	const walkOld = show(repo, old, "tools/windows-e2e/walk.sh"), walkNew = show(repo, final, "tools/windows-e2e/walk.sh");
	const installer = pair("the installer the walk stamps for the machine (the emitted script)", { text: a.installer, name: "old" }, { text: b.installer, name: "new" }, ["installer-old.ps1", "installer-new.ps1"]);
	const printed = pair("what the stamping script prints (the archive digest the walk records)", { text: a.stdout, name: "old" }, { text: b.stdout, name: "new" }, ["stamp-output-old.txt", "stamp-output-new.txt"]);
	return {
		method: "tools/windows-e2e/stamp.mjs at the old commit and stamp.mts at the new one, run with the same template (scripts/install.ps1 at the new commit), archive, commit and loopback URL; a bad commit is refused with the same exit status and message apart from the file name; the walk driver differs only by that file name; the first-boot template is the same blob",
		equal: [
			installer.equal, printed.equal,
			plain("how a bad commit is refused (exit status and message, file name removed)", a.refusal, b.refusal),
			plain("walk.sh, with the stamping script's file name made the same", walkOld, normalizeWalk(walkNew)),
			plain("first-boot.ps1.template (git blob)", show(repo, old, "tools/windows-e2e/first-boot.ps1.template"), show(repo, final, "tools/windows-e2e/first-boot.ps1.template")),
		],
		stored: [...installer.stored, ...printed.stored],
	};
}

/** What differs, when the two sides of a compared pair are not equal: the names, so the lead is told which behaviour moved. */
export const unequal = (equal: Equal[]) => equal.filter((e) => e.old !== e.new).map((e) => e.name);

/** Who accepted a behaviour change and why: one line each, which the packet shows Daniel. */
export type Accepted = {reviewer: string; reason: string};
const oneLine = (what: string, text: string | undefined) => { if (!text?.trim() || /[\r\n]/.test(text)) throw new Error(`A behaviour change needs ${what}, in one line`); return text.trim(); };

/**
 * Build the evidence at both commits and write the review into `<out>/reviews/`; throws, writing nothing, when anything compared is not equal.
 * With `accepted` (the website's Worker only) nothing is built or compared: the record stores the exact patch of the change and the reviewer's reason, and the
 * verdict is a behaviour change, which the release packet shows to Daniel.
 */
export function writeReview({ kind, repo, old, final, out, wrangler, nodeModules, force = false, accepted, now = () => new Date().toISOString() }: {kind: Kind; repo: string; old: string; final: string; out: string; wrangler: string; nodeModules: string; force?: boolean; accepted?: Accepted; now?: () => string}) {
	const paths = KINDS[kind];
	if (accepted && !Object.hasOwn(CHANGE_KEYS, kind)) throw new Error(`A behaviour change is accepted for ${Object.keys(CHANGE_KEYS).join(", ")} only; ${kind} stays behaviour-neutral`);
	const who = accepted && { reviewer: oneLine("a reviewer", accepted.reviewer), reason: oneLine("a reason", accepted.reason) };
	const patch = who ? patchText(repo, old, final, paths) : undefined;
	if (patch && !patch.length) throw new Error(`${paths.join(" ")} are the same at both commits; there is no change to review`);
	const made = who ? { method: `the exact patch of git diff between the two commits, read and accepted by ${who.reviewer}; nothing built or compared`, equal: [] as Equal[], stored: [{ name: "change.patch", text: patch! }] }
		: kind === "site-worker" ? siteWorker(repo, old, final, wrangler, nodeModules) : windowsWalk(repo, old, final);
	const different = unequal(made.equal);
	if (different.length) throw new Error(`NOT behaviour-neutral: ${different.join("; ")}`);
	const file = join(out, REVIEWS, `${kind}.json`), folder = join(out, REVIEWS, kind);
	if (existsSync(file) && !force) throw new Error(`${file} already exists; a recorded review is replaced only with --force`);
	mkdirSync(folder, { recursive: true });
	const artifacts: Artifact[] = made.stored.map(({ name, text }: {name: string; text: string | Buffer}) => { writeFileSync(join(folder, name), text, { mode: 0o600 }); return { name, file: name, sha256: textDigest(text) }; });
	const review: Review = {
		schema: 1, key: kind, paths, method: made.method, verdict: who ? CHANGE : VERDICT, at: now(),
		old: { commit: old, digest: pathsDigest(repo, old, paths) }, new: { commit: final, digest: pathsDigest(repo, final, paths) },
		diffSha256: diffDigest(repo, old, final, paths), equal: made.equal, artifacts, ...(who && { ...who, patch: "change.patch" }),
	};
	writeFileSync(file, `${JSON.stringify(review, null, 1)}\n`, { mode: 0o600 });
	checkReview({ repo, releaseDir: out, key: kind, paths, old, final }); // the record must satisfy the check that will read it
	return review;
}
