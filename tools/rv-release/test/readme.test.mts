// Host reason (ARC-03): the README route against a stand-in public repository under a temporary cutover kit's standins, and the next release's preparation on it.
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { headingAnchors, linksOf, readmeChain, readmeRoute } from "../lib/readme.mts";
import { promotedDescriptor, releaseRoot } from "../lib/promoted.mts";
import { renderPlan } from "../release.mts";
import { loadParts, selectable } from "../lib/parts.mts";
import { FIXTURE } from "./harness.mts";

const KIT_STEPS = new URL("../steps/", import.meta.url).pathname;
const RELEASE = new URL("../release.mjs", import.meta.url).pathname;
/** The real cutover kit, outside git: its next-release.sh and check-seed-history.sh make and check the next seed when it is on this machine. */
const REAL_KIT = process.env.RV_CUTOVER_KIT ?? join(dirname(execFileSync("git", ["rev-parse", "--path-format=absolute", "--git-common-dir"], { cwd: KIT_STEPS, encoding: "utf8" }).trim()), "tmp/team/launch/cutover-kit");
const WEBP = (n: number) => Buffer.concat([Buffer.from("RIFF"), Buffer.alloc(4, n), Buffer.from("WEBPVP8 "), Buffer.alloc(32, n)]);
const README = (picture = "docs/readme/hero.webp", extra = "") => `# RichView\n\n<img src="${picture}" alt="A report">\n\n[Install](#try-it) · [Examples](examples/) · [Site](https://richview.ai)\n\n## Try it\n\nRun it.${extra}\n`;

/** A file that is executable. */
const script = (path: string, text: string) => { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, text); chmodSync(path, 0o755); };
const save = (path: string, value: string | Buffer) => { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, value); };

/**
 * A private repository whose release 41 pushed its seed to a stand-in public repository, with the release folder, the seed's scans,
 * a cutover kit (standins, a stand-in public guard) and a launch folder (a stand-in private-term scanner and Gitleaks).
 */
function world() {
	const top = mkdtempSync(join(tmpdir(), "rv-readme-")), repo = join(top, "private"), kit = join(top, "kit"), launch = join(top, "launch");
	const git = (cwd: string, ...args: string[]) => execFileSync("git", args, { cwd, encoding: "utf8", env: { ...process.env, GIT_CONFIG_GLOBAL: "/dev/null", GIT_AUTHOR_DATE: "2026-12-16T08:00:00Z", GIT_COMMITTER_DATE: "2026-12-16T08:00:00Z" } }).trim();
	mkdirSync(repo, { recursive: true });
	git(repo, "init", "-q", "--initial-branch=dev"); git(repo, "config", "user.name", "Private"); git(repo, "config", "user.email", "private@example.invalid");
	save(join(repo, "Cargo.toml"), '[workspace.package]\nversion = "3.3.1"\n');
	save(join(repo, "examples/first/report.rmd"), "# First\n");
	save(join(repo, "README.md"), README());
	save(join(repo, "docs/readme/hero.webp"), WEBP(1));
	save(join(repo, "docs/readme/old.webp"), WEBP(2));
	git(repo, "add", "-A"); git(repo, "commit", "-qm", "Release 41 source");
	const released = git(repo, "rev-parse", "HEAD");

	// The public repository: its own root, then release 41's seed with the released tree, tagged.
	const bare = join(kit, "standins", "public.git"), work = join(top, "public-work");
	git(top, "init", "-q", "--bare", "--initial-branch=main", bare);
	git(top, "init", "-q", "--initial-branch=main", work);
	for (const [k, v] of [["user.name", "Public Name"], ["user.email", "public@example.invalid"]]) git(work, "config", k, v);
	save(join(work, "LICENSE"), "MIT\n"); git(work, "add", "-A"); git(work, "commit", "-qm", "Public root");
	git(work, "fetch", "-q", repo, released);
	const seed = git(work, "commit-tree", `${released}^{tree}`, "-p", "HEAD", "-m", "Public release");
	git(work, "push", "-q", bare, `${seed}:refs/heads/main`, `${seed}:refs/tags/v3.3.1`);

	// The guard stands in for the kit's public-hooks/pre-push: it refuses without the recorded roots, and notes each push it allowed.
	script(join(kit, "public-hooks/pre-push"), `#!/bin/sh
root=$(git config --local --get richview.publicRoot) || { echo 'public guard: no publicRoot' >&2; exit 1; }
git config --local --get-all richview.privateRoot >/dev/null || { echo 'public guard: no privateRoot' >&2; exit 1; }
while read -r l s r o; do [ "$r" = refs/heads/main ] || exit 1; [ "$(git rev-list --max-parents=0 "$s")" = "$root" ] || exit 1; echo "$s" >> "${kit}/guard-passed"; done
`);
	// The private-term scanner and Gitleaks stand in for the launch folder's: a finding is the word PRIVATE-TERM, a leak the prefix ghp_.
	save(join(launch, "d15/repo-move/private-scan.cjs"), `const {execFileSync}=require('node:child_process'),fs=require('node:fs');
const [tested,commit,checkout,out]=process.argv.slice(2), findings=[];
for (const path of execFileSync('git',['-C',checkout,'ls-tree','-r','--name-only','-z',commit],{encoding:'utf8'}).split('\\0').filter(Boolean)) {
  const text=execFileSync('git',['-C',checkout,'show',commit+':'+path]).toString('latin1');
  text.split('\\n').forEach((line,i)=>{ if(line.includes('PRIVATE-TERM')) findings.push({kind:'work',path,line:i+1,value:'PRIVATE-TERM'}); });
}
fs.writeFileSync(out, JSON.stringify({current:{commit,files:1,binary:0,findings},tested}));
`);
	script(join(launch, "restage/dl-gitleaks/gitleaks"), `#!/bin/bash
while [[ $# -gt 1 ]]; do case $1 in --report-path) report=$2; shift 2;; *) shift;; esac; done
files=$(grep -rl 'ghp_' "$1"); sep=; { printf '['; for f in $files; do printf '%s{"File":"%s"}' "$sep" "$f"; sep=,; done; printf ']'; } > "$report"
`);

	// Release 41: its descriptor, a journal that pushed the seed, and the scans of the public tree it left.
	const root = releaseRoot(repo), release = join(root, "release-41"), raw = JSON.parse(readFileSync(FIXTURE, "utf8"));
	const full = "full-20261215T213007Z-" + released.slice(0, 10), journal = join(release, "go-record-" + released.slice(0, 8));
	save(join(release, "release.json"), JSON.stringify({ ...raw, name: "release-41", tag: "v3.3.1", previousTag: "v3.3.0", binaryVersion: "3.3.1", candidate: "candidate/41", final: released, full }));
	save(join(journal, "steps.tsv"), ["ok-42-verify\tyes", "ok-33-windows\tyes", "ok-reopen-signup-after-privacy\tyes", "M\t" + "1".repeat(64), "SEED\t" + seed, "ok-20-seed\tyes", "ok-21-push\tyes"].join("\n") + "\n");
	save(join(journal, "stage.tsv"), "checksum\t123\tasset\n");
	save(join(journal, "worker-history-observed.json"), JSON.stringify({ from: raw.oldWorker, deployment: raw.worker.firstDeployment }));
	save(join(journal, "worker-attempt.json"), JSON.stringify({ prior: raw.worker.firstWorker, priorDeployment: raw.worker.baselineDeployment }));
	for (const f of [raw.pins.controllerHashes, "previous/host-on.tsv", "lenovo-bin/docker"]) save(join(release, f), "fixture");
	save(join(release, `scan-${seed.slice(0, 8)}-private-scan.json`), JSON.stringify({ current: { commit: seed, files: 1, binary: 0, findings: [] } }));
	save(join(release, `scan-${seed.slice(0, 8)}-fonts.json`), "[]\n");

	const lines: string[] = [];
	const route = (opts: Partial<Parameters<typeof readmeRoute>[0]> = {}) => readmeRoute({ repo, kit, launch, publicUrl: `file://${bare}`, source: "HEAD", log: (line) => lines.push(line), ...opts });
	/** Commit a change on the private dev branch and return the new commit. */
	const change = (files: Record<string, string | Buffer | null>, message = "Change") => {
		for (const [path, value] of Object.entries(files)) value === null ? rmSync(join(repo, path)) : save(join(repo, path), value);
		git(repo, "add", "-A"); git(repo, "commit", "-qm", message); return git(repo, "rev-parse", "HEAD");
	};
	const publicMain = () => git(top, "ls-remote", bare, "refs/heads/main").split("\t")[0];
	const guardPassed = () => existsSync(join(kit, "guard-passed")) ? readFileSync(join(kit, "guard-passed"), "utf8").trim().split("\n") : [];
	return { top, repo, kit, launch, bare, root, release, journal, seed, released, full, raw, lines, git, route, change, publicMain, guardPassed };
}

test("the links and anchors of a README are read as GitHub shows them", () => {
	const md = "# A title\n\n## Try it\n\n## Try it\n\n```md\n[not](a-link.md)\n```\n\n[x](docs/a.md#b) ![p](docs/readme/p.webp \"t\") `[code](no.md)`\n<source srcset=\"docs/readme/s.webp 1x, docs/readme/s2.webp 2x\"><a href=\"#try-it-1\">\n[ref]: examples/\n";
	assert.deepEqual(linksOf(md).sort(), ["#try-it-1", "docs/a.md#b", "docs/readme/p.webp", "docs/readme/s.webp", "docs/readme/s2.webp", "examples/"].sort());
	assert.deepEqual([...headingAnchors(md)], ["a-title", "try-it", "try-it-1"]);
	assert.ok(headingAnchors("## What your agent writes\n## Contributing and problems\n").has("what-your-agent-writes"));
});

test("a dry run builds and checks the README commit and pushes and records nothing; a README already on public main is current", (t) => {
	const w = world(); t.after(() => rmSync(w.top, { recursive: true, force: true }));
	assert.equal(w.route().outcome, "current");
	assert.match(w.lines.join("\n"), /Nothing to publish/);
	w.change({ "README.md": README("docs/readme/hero.webp", "\n\nNew line.") , "docs/readme/old.webp": null, "src/lib.rs": "fn main() {}\n" });
	const dry = w.route();
	assert.equal(dry.outcome, "dry-run");
	assert.deepEqual(dry.changes, [{ status: "M", path: "README.md" }, { status: "D", path: "docs/readme/old.webp" }], "only the README paths, and nothing of the other change on dev");
	assert.match(w.lines.join("\n"), /Would push [0-9a-f]{10} \(parent [0-9a-f]{10}, "Update the README", Public Name <public@example\.invalid>\)[^\n]*--force-with-lease=refs\/heads\/main:/);
	assert.equal(w.publicMain(), w.seed, "public main did not move");
	assert.deepEqual(readdirSync(w.root).filter((n) => n.startsWith("readme-") || n.startsWith(".readme-")), [], "nothing was recorded");
});

test("with the go it pushes through the guard with a lease, records the commit, and the next README commit builds on it", (t) => {
	const w = world(); t.after(() => rmSync(w.top, { recursive: true, force: true }));
	w.change({ "README.md": README("docs/readme/hero2.webp"), "docs/readme/hero2.webp": WEBP(3), "docs/readme/hero.webp": null });
	const first = w.route({ go: "Publish the README now, 17 Dec 2026", message: "Open the README with a new picture" });
	assert.equal(first.outcome, "pushed");
	assert.equal(w.publicMain(), first.commit);
	assert.deepEqual(w.guardPassed(), [first.commit], "the push went through the public guard");
	assert.equal(w.git(w.bare, "rev-list", "--parents", "-n", "1", first.commit!), `${first.commit} ${w.seed}`);
	assert.deepEqual(w.git(w.bare, "diff", "--name-only", w.seed, first.commit!).split("\n"), ["README.md", "docs/readme/hero.webp", "docs/readme/hero2.webp"]);
	assert.equal(w.git(w.bare, "show", "-s", "--format=%an <%ae> %s", first.commit!), "Public Name <public@example.invalid> Open the README with a new picture");
	const folder = join(w.root, `readme-${first.commit!.slice(0, 8)}`), record = JSON.parse(readFileSync(join(folder, "readme.json"), "utf8"));
	assert.deepEqual([record.how, record.parent, record.base, record.go], ["pushed", w.seed, { release: "release-41", seed: w.seed, tag: "v3.3.1" }, "Publish the README now, 17 Dec 2026"]);
	assert.equal(JSON.parse(readFileSync(join(folder, record.scans.privateScan), "utf8")).current.commit, first.commit, "the private-term scan describes the new public main");
	assert.equal(readFileSync(join(folder, record.scans.fonts), "utf8"), "[]\n", "the font inventory carries over from the seed's");

	w.change({ "README.md": README("docs/readme/hero2.webp", "\n\nA second change.") });
	const second = w.route({ go: "Publish the README again, 17 Dec 2026" });
	assert.equal(second.parent, first.commit, "the second README commit builds on the first");
	assert.deepEqual(readmeChain(w.root, w.seed).map((r) => r.public), [first.commit, second.commit]);
});

test("it refuses a broken link, a picture that is not one, a private reference, an issue id or a leak, and pushes nothing", (t) => {
	const w = world(); t.after(() => rmSync(w.top, { recursive: true, force: true }));
	const refused = (files: Record<string, string | Buffer | null>, pattern: RegExp) => {
		w.change(files);
		assert.throws(() => w.route({ go: "Publish the README now, 17 Dec 2026" }), pattern);
		assert.equal(w.publicMain(), w.seed);
	};
	refused({ "README.md": README("docs/readme/missing.webp") }, /docs\/readme\/missing\.webp, which public main would not have/);
	refused({ "README.md": README("docs/readme/hero.webp", "\n\n[gone](#no-such-heading)") }, /names no heading in README\.md/);
	refused({ "README.md": README("docs/readme/fake.webp"), "docs/readme/fake.webp": "not a picture" }, /docs\/readme\/fake\.webp is not a webp picture/);
	refused({ "README.md": README(), "docs/readme/fake.webp": null, "docs/readme/notes.json": "{}" }, /publishes Markdown and pictures/);
	refused({ "docs/readme/notes.json": null, "README.md": README("docs/readme/hero.webp", "\n\nAsk PRIVATE-TERM.") }, /README\.md:\d+ has a private reference \(work\)/);
	refused({ "README.md": README("docs/readme/hero.webp", "\n\nSee " + "S27" + "-1264.") }, /README\.md:\d+ has an issue id/);
	refused({ "README.md": README("docs/readme/hero.webp", "\n\ntoken ghp_abc") }, /README\.md has a Gitleaks finding/);
	assert.deepEqual(w.guardPassed(), []);
	assert.deepEqual(readdirSync(w.root).filter((n) => /readme-/.test(n)), []);
});

test("it refuses when public main moved outside the route, and adopts a README commit pushed by hand only when it is the one the route builds", (t) => {
	const w = world(); t.after(() => rmSync(w.top, { recursive: true, force: true }));
	const source = w.change({ "README.md": README("docs/readme/hero.webp", "\n\nBy hand.") });
	// The lead's push of 17 Dec: dev's README on the seed, pushed without the route.
	const hand = join(w.top, "hand");
	w.git(w.top, "clone", "-q", w.bare, hand);
	for (const [k, v] of [["user.name", "Public Name"], ["user.email", "public@example.invalid"]]) w.git(hand, "config", k, v);
	cpSync(join(w.repo, "README.md"), join(hand, "README.md"));
	w.git(hand, "commit", "-qam", "Open the README by hand"); w.git(hand, "push", "-q", "origin", "main");
	const pushed = w.git(hand, "rev-parse", "HEAD");
	assert.throws(() => w.route(), /Public main is [0-9a-f]{10}, not [0-9a-f]{10}: something reached it outside the README route/);
	assert.throws(() => w.route({ adopt: pushed }), /--adopt takes the full commit on public main and the words of the go/);
	const other = w.change({ "README.md": README("docs/readme/hero.webp", "\n\nAnother text.") });
	assert.throws(() => w.route({ adopt: pushed, source: other, go: "Shorten this right now, 17 Dec 2026" }), /is not the README of/);
	const adopted = w.route({ adopt: pushed, source, go: "Shorten this right now, 17 Dec 2026" });
	assert.equal(adopted.outcome, "adopted");
	assert.equal(JSON.parse(readFileSync(join(adopted.record!, "readme.json"), "utf8")).how, "adopted");
	assert.deepEqual(w.guardPassed(), [], "adopting pushes nothing");
	assert.equal(w.route({ source }).outcome, "current", "the route now starts from the adopted commit");
	assert.equal(w.route({ source: other }).parent, pushed);
});

test("the next release builds its seed on the last README commit and compares against its scans; the previous tag stays on the seed", (t) => {
	const w = world(); t.after(() => rmSync(w.top, { recursive: true, force: true }));
	w.change({ "README.md": README("docs/readme/hero.webp", "\n\nBetween releases.") });
	const readme = w.route({ go: "Publish the README now, 17 Dec 2026" });
	// A full promoted on top: the release-41 source is prod, the new commit is pre-prod.
	const final = w.change({ "src/lib.rs": "fn main() {}\n" }), tree = w.git(w.repo, "rev-parse", "HEAD^{tree}");
	const full = "full-20261218T000000Z-" + final.slice(0, 10), receipts = join(w.top, "evidence");
	save(join(receipts, "receipts", full + ".json"), JSON.stringify({ id: full, kind: "full", result: "pass", commit: final, tree, prod: w.released }));
	save(join(receipts, "receipts", full + ".promotion.json"), JSON.stringify({ kind: "promotion", receipt: full, commit: final, tree, coveredBase: w.released }));
	const desc = promotedDescriptor(w.repo, full, receipts, new Map([["pre-prod", final], ["prod", w.released], ["candidate/41", w.released]]));
	assert.deepEqual([desc.name, desc.publicBefore, desc.publicBeforeScans, desc.previousSeed, desc.previousTag], ["release-42", readme.commit, `readme-${readme.commit!.slice(0, 8)}`, w.seed, "v3.3.1"]);
	const plan = renderPlan({ model: loadParts(), desc, chosen: selectable(loadParts()) });
	assert.match(plan, new RegExp(`public main: README commit ${readme.commit!.slice(0, 10)} \\(readme-${readme.commit!.slice(0, 8)}\\) on v3\\.3\\.1's seed ${w.seed.slice(0, 10)}`));

	// What the kit reads (bases.sh): the scans of public main where check-inputs and 15-seed look for them, and the tag's seed.
	const values = Object.fromEntries(execFileSync("bash", ["-c", `D='${desc.file}'; L='${desc.dir}'; source '${join(KIT_STEPS, "bases.sh")}'; printf 'SCANS=%s\\nPREV_SEED=%s\\n' "$SCANS" "$PREV_SEED"`], { encoding: "utf8" }).trim().split("\n").map((l) => l.split("=")));
	assert.equal(values.PREV_SEED, w.seed);
	const scan = JSON.parse(readFileSync(join(values.SCANS, `scan-${readme.commit!.slice(0, 8)}-private-scan.json`), "utf8"));
	assert.equal(scan.current.commit, desc.publicBefore, "check-inputs: the private scan describes public main");
	assert.ok(existsSync(join(values.SCANS, `scan-${readme.commit!.slice(0, 8)}-fonts.json`)));
	// A release that has none keeps the old shape.
	const plain = world(); t.after(() => rmSync(plain.top, { recursive: true, force: true }));
	const plainFinal = plain.change({ "src/lib.rs": "fn main() {}\n" }), plainTree = plain.git(plain.repo, "rev-parse", "HEAD^{tree}"), plainFull = "full-20261218T000000Z-" + plainFinal.slice(0, 10);
	save(join(plain.top, "evidence/receipts", plainFull + ".json"), JSON.stringify({ id: plainFull, kind: "full", result: "pass", commit: plainFinal, tree: plainTree, prod: plain.released }));
	save(join(plain.top, "evidence/receipts", plainFull + ".promotion.json"), JSON.stringify({ kind: "promotion", receipt: plainFull, commit: plainFinal, tree: plainTree, coveredBase: plain.released }));
	const ordinary = promotedDescriptor(plain.repo, plainFull, join(plain.top, "evidence"), new Map([["pre-prod", plainFinal], ["prod", plain.released]]));
	assert.deepEqual([ordinary.publicBefore, ordinary.publicBeforeScans, ordinary.previousSeed], [plain.seed, undefined, undefined]);
});

test("a release prepared on public main and waiting for its push holds the route", (t) => {
	const w = world(); t.after(() => rmSync(w.top, { recursive: true, force: true }));
	const final = w.change({ "README.md": README("docs/readme/hero.webp", "\n\nWith the release.") });
	const raw = JSON.parse(readFileSync(join(w.release, "release.json"), "utf8"));
	const prepared = join(w.root, "release-42");
	save(join(prepared, "release.json"), JSON.stringify({ ...raw, name: "release-42", candidate: "candidate/42", tag: "v3.3.2", previousTag: "v3.3.1", final, full: "full-20261218T000000Z-" + final.slice(0, 10), publicBefore: w.seed }));
	save(join(prepared, "go-record-" + final.slice(0, 8), "steps.tsv"), `SEED\t${"f".repeat(40)}\nok-15-seed\tyes\n`);
	save(join(w.root, "current-release.json"), JSON.stringify({ descriptor: join(prepared, "release.json"), final }));
	// Its source is pre-prod: the private repository's origin says so.
	const origin = join(w.top, "origin.git");
	w.git(w.top, "init", "-q", "--bare", origin); w.git(w.repo, "push", "-q", origin, `${final}:refs/heads/pre-prod`); w.git(w.repo, "remote", "add", "origin", origin);
	assert.throws(() => w.route(), /release-42 \(v3\.3\.2, candidate\/42\) is prepared on public main [0-9a-f]{10} and has not pushed/);
	// Superseded on pre-prod by a newer full, it no longer holds the route.
	const newer = w.change({ "src/lib.rs": "fn newer() {}\n" });
	w.git(w.repo, "push", "-q", "-f", origin, `${newer}:refs/heads/pre-prod`);
	assert.equal(w.route().outcome, "dry-run");
});

test("the command line runs the route: a dry run exits 3, and the public URL must be the public repository or a stand-in", (t) => {
	const w = world(); t.after(() => rmSync(w.top, { recursive: true, force: true }));
	w.change({ "README.md": README("docs/readme/hero.webp", "\n\nFrom the command line.") });
	const cli = (...args: string[]) => spawnSync(process.execPath, [RELEASE, "readme", "--repo", w.repo, "--kit", w.kit, "--launch", w.launch, "--source", "HEAD", ...args], { encoding: "utf8", env: { ...process.env, RV_GATE_HOME: join(w.top, "gate") } });
	const dry = cli("--public", `file://${w.bare}`);
	assert.equal(dry.status, 3, dry.stderr + dry.stdout);
	assert.match(dry.stdout, /Dry run: nothing was pushed or recorded/);
	const outside = join(w.top, "elsewhere.git");
	w.git(w.top, "clone", "-q", "--bare", w.bare, outside);
	const refused = cli("--public", `file://${outside}`);
	assert.equal(refused.status, 1);
	assert.match(refused.stderr, /outside the kit's standins/);
	const pushed = cli("--public", `file://${w.bare}`, "--go", "Publish the README now, 17 Dec 2026");
	assert.equal(pushed.status, 0, pushed.stderr + pushed.stdout);
	assert.match(pushed.stdout, /Pushed and recorded [0-9a-f]{40} on public main/);
});

test("the real public guard lets the README commit through, and the real cutover kit makes the next seed on it and its history check passes", { skip: !existsSync(join(REAL_KIT, "next-release.sh")) && "the cutover kit is not on this machine" }, (t) => {
	const w = world(); t.after(() => rmSync(w.top, { recursive: true, force: true }));
	cpSync(join(REAL_KIT, "public-hooks/pre-push"), join(w.kit, "public-hooks/pre-push"));
	w.change({ "README.md": README("docs/readme/hero.webp", "\n\nBetween releases.") });
	const readme = w.route({ go: "Publish the README now, 17 Dec 2026" });
	assert.match(w.lines.join("\n"), new RegExp(`public guard: PASS [^\n]* -> refs/heads/main at ${readme.commit}, one line from public root`));
	for (const file of ["next-release.sh", "check-seed-history.sh"]) cpSync(join(REAL_KIT, file), join(w.kit, file));
	const final = w.change({ "src/lib.rs": "fn main() {}\n" }), next = join(w.top, "next");
	// As steps/15-seed.sh calls it: the parent is publicBefore, the identity that of its commit.
	const made = spawnSync("sh", [join(w.kit, "next-release.sh"), "--source", w.repo, "--commit", final, "--public-url", `file://${w.bare}`, "--parent", readme.commit!, "--name", "Public Name", "--email", "public@example.invalid", "--output", next], { encoding: "utf8" });
	assert.equal(made.status, 0, made.stderr + made.stdout);
	const checked = spawnSync("sh", [join(w.kit, "check-seed-history.sh"), next], { encoding: "utf8" });
	assert.equal(checked.status, 0, checked.stderr);
	assert.match(checked.stdout, new RegExp(`PASS seed [0-9a-f]{40} tree [0-9a-f]{40} parent ${readme.commit}`));
});
