// Host reason (ARC-03): tests of the recorded review that accepts a source change the kit would refuse: it covers exactly one pair of commits and the paths' digests at both, and anything else is refused.
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { checkReview, diffDigest, pathsDigest, REVIEWS, textDigest, VERDICT } from "../lib/review.mts";
import { KINDS, normalizeBundle, normalizeConfig, normalizeWalk, unequal, writeReview } from "../lib/review-write.mts";
import type { Review } from "../lib/review.mts";
import { FIXTURE_32 } from "./world.mts";

const KIT = new URL("..", import.meta.url).pathname;
const env = { ...process.env, GIT_AUTHOR_NAME: "t", GIT_AUTHOR_EMAIL: "t@example.test", GIT_COMMITTER_NAME: "t", GIT_COMMITTER_EMAIL: "t@example.test", GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_SYSTEM: "/dev/null" };
const git = (repo: string, ...args: string[]) => execFileSync("git", ["-C", repo, ...args], { encoding: "utf8", env }).trim();

/** A repository with one commit per entry of `states`; each state is a map of path to text. Returns the repo and the commits. */
function repoWith(states: Record<string, string>[]) {
	const repo = mkdtempSync(join(tmpdir(), "rvrev-"));
	git(repo, "init", "-q");
	const commits: string[] = [];
	for (const [index, files] of states.entries()) {
		for (const [path, text] of Object.entries(files)) { mkdirSync(dirname(join(repo, path)), { recursive: true }); writeFileSync(join(repo, path), text); }
		git(repo, "add", "-A"); git(repo, "commit", "-q", "-m", `state ${index}`);
		commits.push(git(repo, "rev-parse", "HEAD"));
	}
	return { repo, commits };
}

const PATHS = ["src/", "conf.toml"];
/** What a review of the two commits records: the digests git computes, one stored pair that is equal, a verdict. */
function recorded(repo: string, old: string, final: string, change: (review: Review) => void = () => {}) {
	const release = mkdtempSync(join(tmpdir(), "rvrel-")), key = "site-worker", folder = join(release, REVIEWS, key);
	mkdirSync(folder, { recursive: true });
	const text = "bundle bytes\n";
	for (const file of ["bundle-old.js", "bundle-new.js"]) writeFileSync(join(folder, file), text);
	const review: Review = {
		schema: 1, key, paths: PATHS, method: "test", verdict: VERDICT, at: "2026-11-27T12:00:00Z",
		old: { commit: old, digest: pathsDigest(repo, old, PATHS) }, new: { commit: final, digest: pathsDigest(repo, final, PATHS) }, diffSha256: diffDigest(repo, old, final, PATHS),
		equal: [{ name: "the bundle", old: textDigest(text), new: textDigest(text), artifacts: ["bundle-old.js", "bundle-new.js"] }],
		artifacts: ["bundle-old.js", "bundle-new.js"].map((name) => ({ name, file: name, sha256: textDigest(text) })),
	};
	change(review);
	writeFileSync(join(release, REVIEWS, `${key}.json`), JSON.stringify(review));
	return { release, key, folder };
}
const check = (repo: string, release: string, old: string, final: string, paths = PATHS, key = "site-worker") => checkReview({ repo, releaseDir: release, key, paths, old, final });
const world = () => repoWith([{ "src/main.mjs": "export const a = 1;\n", "conf.toml": 'main = "src/main.mjs"\n' }, { "src/main.ts": "export const a: number = 1;\n", "conf.toml": 'main = "src/main.ts"\n' }]);

test("a recorded review accepts exactly the change it names, by the digests of the paths at both commits", () => {
	const { repo, commits: [old, final] } = world(), { release } = recorded(repo, old, final);
	const review = check(repo, release, old, final);
	assert.equal(review.old.digest, pathsDigest(repo, old, PATHS));
	assert.equal(review.new.digest, pathsDigest(repo, final, PATHS));
	assert.notEqual(review.old.digest, review.new.digest);
	assert.equal(check(repo, release, old, final, ["conf.toml", "src/"]).key, "site-worker", "the order of the paths does not matter");
});

test("a change with no recorded review is refused, and so is a review of another key", () => {
	const { repo, commits: [old, final] } = world();
	const empty = mkdtempSync(join(tmpdir(), "rvrel-"));
	assert.throws(() => check(repo, empty, old, final), /No recorded review accepts the change of src\/ conf\.toml from .* \(site-worker\): .*does not exist/);
	assert.throws(() => check(repo, recorded(repo, old, final).release, old, final, PATHS, "windows-walk"), /does not exist/);
	assert.throws(() => check(repo, empty, old, final, PATHS, "../x"), /key is malformed/);
});

test("a review covers one pair of commits and one set of paths", () => {
	const { repo, commits: [old, final] } = world(), { release } = recorded(repo, old, final);
	assert.throws(() => check(repo, release, final, old), /it reviews/);
	assert.throws(() => check(repo, release, old, old), /it reviews/);
	assert.throws(() => check(repo, release, old, final, ["src/"]), /it covers src\/ conf\.toml, not these paths/);
});

test("a later change to the reviewed paths, or to the change itself, refuses the review again", () => {
	const { repo, commits: [old, final] } = repoWith([{ "src/main.mjs": "a\n", "conf.toml": "main\n" }, { "src/main.ts": "a\n", "conf.toml": "main ts\n" }, { "src/main.ts": "a changed\n" }]);
	const { release } = recorded(repo, old, final);
	assert.doesNotThrow(() => check(repo, release, old, final));
	const later = git(repo, "rev-parse", "HEAD");
	const other = recorded(repo, old, later, (r) => { r.new.commit = final; }); // a record that claims the earlier commit but digests the later paths
	assert.throws(() => check(repo, other.release, old, final), /the paths at .* are not the ones it digests/);
	const stale = recorded(repo, old, final, (r) => { r.diffSha256 = "0".repeat(64); });
	assert.throws(() => check(repo, stale.release, old, final), /the change between the two commits is not the one it reviewed/);
	const edited = recorded(repo, old, final, (r) => { r.old.digest = "1".repeat(64); });
	assert.throws(() => check(repo, edited.release, old, final), /the paths at .* are not the ones it digests/);
});

test("a review must name both digests, a behaviour-neutral verdict and a comparison that came out equal", () => {
	const { repo, commits: [old, final] } = world();
	const refuses = (change: (review: Review) => void, pattern: RegExp) => assert.throws(() => check(repo, recorded(repo, old, final, change).release, old, final), pattern);
	refuses((r) => { r.old.digest = "x"; }, /does not name both digests/);
	refuses((r) => { r.verdict = "looks fine" as typeof VERDICT; }, /its verdict is "looks fine"/);
	refuses((r) => { r.schema = 2 as 1; }, /not a schema 1 review/);
	refuses((r) => { r.equal = []; }, /compares nothing/);
	refuses((r) => { r.equal[0].new = "2".repeat(64); }, /"the bundle" is not equal at the two commits/);
	refuses((r) => { r.equal[0].artifacts = ["bundle-old.js", "missing.js"]; }, /names stored file missing\.js, which does not hold the compared bytes/);
});

test("the stored files must still hold the bytes the digests name", () => {
	const { repo, commits: [old, final] } = world();
	const made = recorded(repo, old, final);
	writeFileSync(join(made.folder, "bundle-new.js"), "a different bundle\n");
	assert.throws(() => check(repo, made.release, old, final), /the stored file bundle-new\.js is missing or changed/);
	const gone = recorded(repo, old, final, (r) => { r.artifacts[0].file = "nowhere.js"; });
	assert.throws(() => check(repo, gone.release, old, final), /the stored file nowhere\.js is missing or changed/);
});

test("the CLI accepts a change only through the review, and exits 1 with its reason otherwise", () => {
	const { repo, commits: [old, final] } = world();
	const made = recorded(repo, old, final);
	const raw = JSON.parse(readFileSync(FIXTURE_32, "utf8"));
	Object.assign(raw, { final, full: `full-20261126T234532Z-${final.slice(0, 10)}` });
	writeFileSync(join(made.release, "release.json"), JSON.stringify(raw));
	const run = (...extra: string[]) => spawnSync(process.execPath, [join(KIT, "release.mjs"), "review-check", "--release", join(made.release, "release.json"), "--repo", repo, "--key", "site-worker", ...extra], { encoding: "utf8" });
	const accepted = run("--old", old, "--paths", "src/,conf.toml");
	assert.equal(accepted.status, 0, accepted.stderr);
	assert.match(accepted.stdout, new RegExp(`Recorded review site-worker: ${old.slice(0, 10)} [0-9a-f]{64} to ${final.slice(0, 10)} [0-9a-f]{64}, behaviour-neutral`));
	const refused = run("--old", old, "--paths", "src/");
	assert.equal(refused.status, 1);
	assert.match(refused.stderr, /not these paths/);
	assert.equal(run("--old", old).status, 2, "it needs the paths");
});

test("the kit's shell function accepts an unchanged path, a reviewed change and nothing else", () => {
	const { repo, commits: [old, final] } = world();
	const made = recorded(repo, old, final);
	const raw = JSON.parse(readFileSync(FIXTURE_32, "utf8"));
	Object.assign(raw, { final, full: `full-20261126T234532Z-${final.slice(0, 10)}` });
	const descriptor = join(made.release, "release.json");
	writeFileSync(descriptor, JSON.stringify(raw));
	const lib = readFileSync(join(KIT, "steps/lib.sh"), "utf8");
	const fn = /^unchanged_or_reviewed\(\) \{\n[\s\S]*?\n\}$/m.exec(lib)?.[0];
	assert.ok(fn, "lib.sh defines unchanged_or_reviewed");
	// The function runs the kit's own command, which finds the repository from the release folder; this folder is outside it, so RV_RELEASE_REPO names it.
	const cli = (args: string) => spawnSync("bash", ["-c", `set -u; ${fn}; cd '${repo}'; FINAL=${final}; KITROOT='${KIT}'; D='${descriptor}'; export RV_RELEASE_REPO='${repo}'; unchanged_or_reviewed ${args}`], { encoding: "utf8" });
	assert.equal(cli(`site-worker ${old} nothing-changed-here.txt`).status, 0, "no change: no review needed");
	assert.equal(cli(`site-worker ${old} src/ conf.toml`).status, 0, "a change with a review of this pair");
	assert.notEqual(cli(`windows-walk ${old} src/ conf.toml`).status, 0, "a change with no review under that key");
	assert.notEqual(cli(`site-worker ${old} src/`).status, 0, "a change whose paths no review names");
});

test("what is removed before the bundles are compared is only a module path comment, the entry name and the stamping script's file name", () => {
	assert.equal(normalizeBundle("a\n// cloudflare/interest-worker.mjs\nb\n// cloudflare/interest-worker.ts\n"), "a\nb\n");
	const code = "// Legal: keep this comment\nvar x = '// not/a.ts';\n// path with spaces/a.ts\n";
	assert.equal(normalizeBundle(code), code, "comments with prose, strings and paths with spaces stay");
	assert.equal(normalizeBundle("// a.ts\nreturn 1;\n// b.mjs\nreturn 2;\n"), "return 1;\nreturn 2;\n");
	assert.notEqual(normalizeBundle("return 1;\n"), normalizeBundle("return 2;\n"));
	assert.equal(normalizeConfig('name = "w"\nmain = "a.mjs"\nx = 1\n'), 'name = "w"\nx = 1\n');
	assert.notEqual(normalizeConfig('name = "w"\nmain = "a.mjs"\n'), normalizeConfig('name = "v"\nmain = "a.mjs"\n'));
	assert.equal(normalizeWalk('node "$HERE/stamp.mts" "$RUN/x"'), 'node "$HERE/stamp.mjs" "$RUN/x"');
	assert.notEqual(normalizeWalk('node "$HERE/other.mts" x'), 'node "$HERE/other.mjs" x');
	assert.deepEqual(unequal([{ name: "a", old: "1", new: "1" }, { name: "b", old: "1", new: "2" }]), ["b"]);
});

/** The stamping script of the Windows walk, reduced to what the review compares: the stamped installer, what it prints, and how it refuses a bad commit. */
const stamp = (name: string, extra = "") => `import { createHash } from 'node:crypto';\nimport { readFileSync, writeFileSync } from 'node:fs';\nconst [template, archive, commit, base, output] = process.argv.slice(2);\nif (!/^[0-9a-f]{40}$/.test(commit ?? '') || !output) throw new Error('usage: ${name} TEMPLATE ARCHIVE COMMIT BASE OUTPUT');\nconst sha = createHash('sha256').update(readFileSync(archive)).digest('hex');\nwriteFileSync(output, readFileSync(template, 'utf8') + \`# \${commit} \${base} \${sha}\\n\`${extra});\nconsole.log(sha + '  archive');\n`;

/** A repository holding the Windows walk's files at two commits, the second one migrated the way the real one was. */
function walkRepo(newStamp: string) {
	const base = { "scripts/install.ps1": "Write-Host install\n", "tools/windows-e2e/first-boot.ps1.template": "first boot\n" };
	return repoWith([
		{ ...base, "tools/windows-e2e/walk.sh": 'node "$HERE/stamp.mjs" "$X"\n', "tools/windows-e2e/stamp.mjs": stamp("stamp.mjs") },
		{ ...base, "tools/windows-e2e/walk.sh": 'node "$HERE/stamp.mts" "$X"\n', "tools/windows-e2e/stamp.mts": newStamp },
	]);
}

test("the Windows walk review is recorded when the stamped installer and the rest come out the same, and refused when they do not", () => {
	const { repo, commits: [old, final] } = walkRepo(stamp("stamp.mts"));
	const out = mkdtempSync(join(tmpdir(), "rvout-"));
	const review = writeReview({ kind: "windows-walk", repo, old, final, out, wrangler: "unused", nodeModules: "unused" });
	assert.equal(review.verdict, VERDICT);
	assert.deepEqual(review.paths, KINDS["windows-walk"]);
	assert.deepEqual(review.equal.map((e) => e.name.split(" (")[0]), ["the installer the walk stamps for the machine", "what the stamping script prints", "how a bad commit is refused", "walk.sh, with the stamping script's file name made the same", "first-boot.ps1.template"]);
	assert.doesNotThrow(() => checkReview({ repo, releaseDir: out, key: "windows-walk", paths: KINDS["windows-walk"], old, final }));
	assert.throws(() => writeReview({ kind: "windows-walk", repo, old, final, out, wrangler: "unused", nodeModules: "unused" }), /already exists/);
	// a stamping script that emits a different installer is not behaviour-neutral and records nothing
	const changed = walkRepo(stamp("stamp.mts", " + '# one more line\\n'"));
	const none = mkdtempSync(join(tmpdir(), "rvout-"));
	assert.throws(() => writeReview({ kind: "windows-walk", repo: changed.repo, old: changed.commits[0], final: changed.commits[1], out: none, wrangler: "unused", nodeModules: "unused" }), /NOT behaviour-neutral: the installer the walk stamps for the machine/);
	assert.throws(() => readFileSync(join(none, REVIEWS, "windows-walk.json")), /ENOENT/);
});
