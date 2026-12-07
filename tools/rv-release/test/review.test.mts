// Host reason (ARC-03): tests of the recorded review that accepts a source change the kit would refuse: it covers exactly one pair of commits and the paths' digests at both, and anything else is refused.
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { CHANGE, changeEvidence, checkReview, diffDigest, patchText, pathsDigest, REVIEWS, textDigest, VERDICT } from "../lib/review.mts";
import { KINDS, normalizeBundle, normalizeConfig, normalizeWalk, unequal, writeReview } from "../lib/review-write.mts";
import type { Accepted } from "../lib/review-write.mts";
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
function recorded(repo: string, old: string, final: string, change: (review: Review) => void = () => {}, paths = PATHS) {
	const release = mkdtempSync(join(tmpdir(), "rvrel-")), key = "site-worker", folder = join(release, REVIEWS, key);
	mkdirSync(folder, { recursive: true });
	const text = "bundle bytes\n";
	for (const file of ["bundle-old.js", "bundle-new.js"]) writeFileSync(join(folder, file), text);
	const review: Review = {
		schema: 1, key, paths, method: "test", verdict: VERDICT, at: "2026-11-27T12:00:00Z",
		old: { commit: old, digest: pathsDigest(repo, old, paths) }, new: { commit: final, digest: pathsDigest(repo, final, paths) }, diffSha256: diffDigest(repo, old, final, paths),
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

// A behaviour change the website's Worker makes on purpose (a new route) has no equal bundle to compare. It is accepted only as a recorded review of the exact
// patch, with the reviewer's reason, and the release packet shows the patch to Daniel.
const SITE = KINDS["site-worker"];
const ACCEPTED: Accepted = { reviewer: "the release lead", reason: "the Worker now serves the CLI's update manifests" };
const workerWorld = () => repoWith([
	{ "cloudflare/interest-worker.ts": "export default { fetch: () => new Response(\"a\") };\n", "wrangler.toml": 'main = "cloudflare/interest-worker.ts"\n' },
	{ "cloudflare/interest-worker.ts": "export default { fetch: (r: Request) => (r.url.includes(\"/releases/\") ? proxy(r) : new Response(\"a\")) };\n", "wrangler.toml": 'main = "cloudflare/interest-worker.ts"\nroutes = ["richview.ai/releases/*"]\n' },
	{ "cloudflare/interest-worker.ts": "export default {};\n" },
]);
/** Record the behaviour change of the first two commits of the worker world into a fresh release folder. */
function accepted(repo: string, old: string, final: string, who: Accepted = ACCEPTED) {
	const out = mkdtempSync(join(tmpdir(), "rvrel-"));
	const review = writeReview({ kind: "site-worker", repo, old, final, out, wrangler: "unused", nodeModules: "unused", accepted: who });
	return { out, review, record: join(out, REVIEWS, "site-worker.json"), patch: join(out, REVIEWS, "site-worker", "change.patch") };
}
const checkSite = (repo: string, out: string, old: string, final: string, key = "site-worker", paths = SITE) => checkReview({ repo, releaseDir: out, key, paths, old, final });
const edit = (record: string, change: (review: Review) => void) => { const review = JSON.parse(readFileSync(record, "utf8")) as Review; change(review); writeFileSync(record, JSON.stringify(review)); };

test("a reviewed behaviour change of the Worker is recorded with its exact patch, reviewer and reason, and the check accepts it", () => {
	const { repo, commits: [old, final] } = workerWorld();
	const made = accepted(repo, old, final), review = checkSite(repo, made.out, old, final);
	assert.equal(review.verdict, CHANGE);
	assert.equal(review.reviewer, ACCEPTED.reviewer);
	assert.equal(review.reason, ACCEPTED.reason);
	assert.deepEqual(review.equal, [], "nothing is compared for a behaviour change");
	assert.deepEqual(review.paths, SITE);
	assert.deepEqual([review.old.commit, review.new.commit], [old, final]);
	assert.equal(review.old.digest, pathsDigest(repo, old, SITE));
	assert.equal(review.new.digest, pathsDigest(repo, final, SITE));
	assert.equal(review.diffSha256, diffDigest(repo, old, final, SITE), "it keeps the raw diff digest");
	const patch = readFileSync(made.patch);
	assert.deepEqual(review.artifacts, [{ name: "change.patch", file: "change.patch", sha256: textDigest(patch) }]);
	assert.equal(review.patch, "change.patch");
	assert.deepEqual(patch, patchText(repo, old, final, SITE), "the stored patch is git's patch for the two commits");
	assert.match(patch.toString("utf8"), /^diff --git a\/cloudflare\/interest-worker\.ts b\/cloudflare\/interest-worker\.ts\n/);
	assert.match(patch.toString("utf8"), /^\+routes = \["richview\.ai\/releases\/\*"\]$/m);
	assert.throws(() => writeReview({ kind: "site-worker", repo, old, final, out: made.out, wrangler: "unused", nodeModules: "unused", accepted: ACCEPTED }), /already exists/);
});

test("the stored patch is the same bytes whatever the order of the paths or the git settings of the machine", () => {
	const { repo, commits: [old, final] } = workerWorld();
	const plain = patchText(repo, old, final, SITE);
	assert.deepEqual(patchText(repo, old, final, [...SITE].reverse()), plain);
	for (const [key, value] of [["diff.noprefix", "true"], ["diff.context", "0"], ["diff.algorithm", "patience"], ["diff.renames", "copies"], ["diff.mnemonicPrefix", "true"], ["diff.suppressBlankEmpty", "true"], ["core.quotePath", "false"]]) git(repo, "config", key, value);
	assert.deepEqual(patchText(repo, old, final, SITE), plain);
});

test("a behaviour change needs a reviewer, a reason in one line and a change to review, and the Windows walk accepts none", () => {
	const { repo, commits: [old, final] } = workerWorld();
	const write = (kind: "site-worker" | "windows-walk", who: Accepted | undefined, from = old, to = final) => () => writeReview({ kind, repo, old: from, final: to, out: mkdtempSync(join(tmpdir(), "rvrel-")), wrangler: "unused", nodeModules: "unused", accepted: who });
	assert.throws(write("site-worker", { reviewer: "", reason: "r" }), /needs a reviewer, in one line/);
	assert.throws(write("site-worker", { reviewer: "me", reason: "two\nlines" }), /needs a reason, in one line/);
	assert.throws(write("site-worker", { reviewer: "me", reason: "  " }), /needs a reason, in one line/);
	assert.throws(write("site-worker", ACCEPTED, old, old), /are the same at both commits; there is no change to review/);
	assert.throws(write("windows-walk", ACCEPTED), /accepted for site-worker only; windows-walk stays behaviour-neutral/);
	// a record that claims a behaviour change under the Windows walk's key is refused by the check, whatever else it holds
	const made = accepted(repo, old, final);
	edit(made.record, (r) => { r.key = "windows-walk"; r.paths = KINDS["windows-walk"]; });
	writeFileSync(join(made.out, REVIEWS, "windows-walk.json"), readFileSync(made.record));
	assert.throws(() => checkSite(repo, made.out, old, final, "windows-walk", KINDS["windows-walk"]), /a behaviour-change is accepted for site-worker only, not for windows-walk/);
});

test("a behaviour-change record is refused after a changed stored patch, another pair of commits or paths, or a later edit", () => {
	const { repo, commits: [old, final, later] } = workerWorld();
	const refuse = (made: {out: string}, pattern: RegExp, from = old, to = final, paths = SITE) => assert.throws(() => checkSite(repo, made.out, from, to, "site-worker", paths), pattern);
	const fresh = () => accepted(repo, old, final);
	assert.doesNotThrow(() => checkSite(repo, fresh().out, old, final));
	// one byte of the stored patch
	const edited = fresh();
	writeFileSync(edited.patch, readFileSync(edited.patch, "utf8").replace("+routes", "+route5"));
	refuse(edited, /the stored file change\.patch is missing or changed/);
	const gone = fresh();
	edit(gone.record, (r) => { r.artifacts[0].file = "nowhere.patch"; });
	refuse(gone, /the stored file nowhere\.patch is missing or changed/);
	// a patch that is not the change, stored consistently with its digest in the record
	const forged = fresh(), text = "diff --git a/cloudflare/interest-worker.ts b/cloudflare/interest-worker.ts\n+nothing to see\n";
	writeFileSync(forged.patch, text);
	edit(forged.record, (r) => { r.artifacts[0].sha256 = textDigest(text); });
	refuse(forged, /the stored patch change\.patch is not the patch of the change between the two commits/);
	// the record without its patch, reviewer or reason
	const bare = fresh();
	edit(bare.record, (r) => { r.patch = "other.patch"; });
	refuse(bare, /it names no stored patch/);
	const nobody = fresh();
	edit(nobody.record, (r) => { r.reviewer = " "; });
	refuse(nobody, /it names no reviewer \(one line\)/);
	const noreason = fresh();
	edit(noreason.record, (r) => { delete r.reason; });
	refuse(noreason, /it names no reason \(one line\)/);
	// another pair of commits, or other paths
	refuse(fresh(), /it reviews/, final, old);
	refuse(fresh(), /it reviews/, old, later);
	refuse(fresh(), /it covers cloudflare\/ wrangler\.toml, not these paths/, old, final, ["cloudflare/"]);
	// a later edit of the reviewed paths: the record holds the earlier commit's name but the later paths
	const sneaky = accepted(repo, old, later);
	edit(sneaky.record, (r) => { r.new.commit = final; });
	refuse(sneaky, /the paths at .* are not the ones it digests/);
	const stale = fresh();
	edit(stale.record, (r) => { r.diffSha256 = "0".repeat(64); });
	refuse(stale, /the change between the two commits is not the one it reviewed/);
	// the behaviour-neutral rules still hold for a record that says so: it must compare something
	const neutral = recorded(repo, old, final, (r) => { r.equal = []; }, SITE);
	refuse({ out: neutral.release }, /compares nothing/);
	const wrong = recorded(repo, old, final, (r) => { r.verdict = "behaviour-better" as typeof VERDICT; }, SITE);
	refuse({ out: wrong.release }, /its verdict is "behaviour-better", not "behaviour-neutral" or "behaviour-change"/);
});

test("the packet section shows the heading, the reviewer, the reason, the digests and the exact patch, and only for a behaviour change", () => {
	const { repo, commits: [old, final] } = workerWorld();
	const made = accepted(repo, old, final), evidence = changeEvidence(made.out, "site-worker")!;
	const record = textDigest(readFileSync(made.record));
	assert.match(evidence.section, /^## Website Worker change in this release\n/);
	assert.ok(evidence.section.includes(`${ACCEPTED.reviewer} read the patch below and accepted it. Reason: ${ACCEPTED.reason}`));
	assert.ok(evidence.section.includes(`\`${record}\``), "the digest of the record Daniel's go is bound to");
	assert.ok(evidence.section.includes(`\`${textDigest(readFileSync(made.patch))}\``), "the digest of the stored patch");
	assert.ok(evidence.section.includes(`\`${old}\``) && evidence.section.includes(`\`${final}\``));
	assert.ok(evidence.section.includes(`\`\`\`diff\n${readFileSync(made.patch, "utf8").replace(/\n$/, "")}\n\`\`\`\n`), "the patch text, in a diff block");
	assert.deepEqual(evidence.files, [made.record, made.patch]);
	// a patch that holds a fence of its own cannot end the block early
	const fenced = repoWith([{ "cloudflare/a.ts": "a\n", "wrangler.toml": "x\n" }, { "cloudflare/a.ts": "a\n````\n", "wrangler.toml": "x\n" }]);
	assert.match(changeEvidence(accepted(fenced.repo, fenced.commits[0], fenced.commits[1]).out, "site-worker")!.section, /\n`{5}diff\n[\s\S]*\n`{5}\n$/);
	// nothing for no record, a behaviour-neutral one or another key; a stored patch that changed is not shown
	assert.equal(changeEvidence(mkdtempSync(join(tmpdir(), "rvrel-")), "site-worker"), undefined);
	assert.equal(changeEvidence(recorded(repo, old, final, () => {}, SITE).release, "site-worker"), undefined);
	assert.equal(changeEvidence(made.out, "windows-walk"), undefined);
	writeFileSync(made.patch, "changed\n");
	assert.throws(() => changeEvidence(made.out, "site-worker"), /The stored patch change\.patch of the review of site-worker is missing or changed/);
});

/** A release descriptor for the worker world's commits, in the release folder `out`, as the kit reads it. */
function descriptorIn(out: string, final: string) {
	const raw = JSON.parse(readFileSync(FIXTURE_32, "utf8"));
	Object.assign(raw, { final, full: `full-20261126T234532Z-${final.slice(0, 10)}` });
	const file = join(out, "release.json");
	writeFileSync(file, JSON.stringify(raw));
	return file;
}

test("the CLI accepts a behaviour change through the review and prints its section for the packet only after the check", () => {
	const { repo, commits: [old, final] } = workerWorld();
	const made = accepted(repo, old, final), descriptor = descriptorIn(made.out, final);
	const run = (...extra: string[]) => spawnSync(process.execPath, [join(KIT, "release.mjs"), "review-check", "--release", descriptor, "--repo", repo, "--key", "site-worker", "--old", old, "--paths", "cloudflare/,wrangler.toml", ...extra], { encoding: "utf8" });
	const accepts = run();
	assert.equal(accepts.status, 0, accepts.stderr);
	assert.match(accepts.stdout, new RegExp(`Recorded review site-worker: ${old.slice(0, 10)} [0-9a-f]{64} to ${final.slice(0, 10)} [0-9a-f]{64}, behaviour-change .*: ${ACCEPTED.reason}`));
	const section = run("--section");
	assert.equal(section.status, 0, section.stderr);
	assert.equal(section.stdout, changeEvidence(made.out, "site-worker")!.section);
	// one byte of the stored patch: refused, and nothing is printed for the packet
	writeFileSync(made.patch, readFileSync(made.patch, "utf8").replace("+routes", "+route5"));
	for (const extra of [[], ["--section"]]) {
		const refused = run(...extra);
		assert.equal(refused.status, 1);
		assert.equal(refused.stdout, "");
		assert.match(refused.stderr, /the stored file change\.patch is missing or changed/);
	}
});

test("the review command records a behaviour change from the command line, for the Worker only", () => {
	const { repo, commits: [old, final] } = workerWorld();
	const out = mkdtempSync(join(tmpdir(), "rvrel-")), command = join(KIT, "steps/review-baseline.mjs");
	const run = (...args: string[]) => spawnSync(process.execPath, [command, ...args, "--repo", repo, "--old", old, "--final", final, "--out", out], { encoding: "utf8" });
	assert.equal(run("site-worker", "--behaviour-change", "--reviewer", "the lead").status, 3, "a reason is needed");
	assert.equal(run("site-worker", "--reviewer", "the lead", "--reason", "x").status, 2, "reviewer and reason belong to --behaviour-change");
	assert.equal(run("windows-walk", "--behaviour-change", "--reviewer", "the lead", "--reason", "x").status, 3);
	const recorded = run("site-worker", "--behaviour-change", "--reviewer", "the lead", "--reason", "a new route");
	assert.equal(recorded.status, 0, recorded.stderr);
	assert.match(recorded.stdout, /^Recorded review site-worker: .*, behaviour-change\n  patch  [0-9a-f]{64}  the lead: a new route\n$/);
	assert.doesNotThrow(() => checkSite(repo, out, old, final));
	assert.ok(!existsSync(join(out, REVIEWS, "windows-walk.json")));
});

test("the website packet shows a reviewed Worker change in full, and nothing for an unchanged or behaviour-neutral Worker", () => {
	const { repo, commits: [old, final] } = workerWorld();
	const authority = readFileSync(join(KIT, "steps/site-authority.sh"), "utf8");
	const fn = /^site_packet\(\) \{\n[\s\S]*?\n\}$/m.exec(authority)?.[0];
	assert.ok(fn, "site-authority.sh defines site_packet");
	const packet = (out: string, from: string, to: string) => {
		const here = mkdtempSync(join(tmpdir(), "rvhere-")), steps = mkdtempSync(join(tmpdir(), "rvsteps-"));
		writeFileSync(join(out, "visitor-table.md"), "## Candidate changes\n\nthe visitor table\n");
		// the gate's packet retention is its own step; here it only has to name a file
		writeFileSync(join(steps, "packet-directory.mjs"), 'import { writeFileSync } from "node:fs"; writeFileSync(`${process.argv[4]}/retained.md`, "retained\\n"); console.log(`${process.argv[4]}/retained.md`);\n');
		const script = `set -euo pipefail; ${fn}
hashfile() { shasum -a 256 "$1" | awk '{print $1}'; }
get() { echo full-x; }
save() { :; }
cd '${repo}'; export HERE='${here}' S='${steps}' L='${out}' D='${descriptorIn(out, to)}' KITROOT='${KIT}' BASE=${from} FINAL=${to} C=candidate/1 RV_RELEASE_REPO='${repo}'
site_packet gate.md`;
		const result = spawnSync("bash", ["-c", script], { encoding: "utf8" });
		return { result, cover: join(here, "website-review.md") };
	};
	const made = accepted(repo, old, final), shown = packet(made.out, old, final);
	assert.equal(shown.result.status, 0, shown.result.stderr);
	const cover = readFileSync(shown.cover, "utf8");
	assert.ok(cover.includes(changeEvidence(made.out, "site-worker")!.section), "the cover holds the section the check printed");
	assert.match(cover, /^# Website review for candidate\/1 at [0-9a-f]{40}\n\n## Candidate changes\n\nthe visitor table\n\n## Website Worker change in this release\n/);
	assert.ok(cover.includes(textDigest(readFileSync(made.record))), "it names the digest of the record the site's go binds");
	assert.match(cover, /\n\+routes = \["richview\.ai\/releases\/\*"\]\n/);
	// a stored patch that changed after the review refuses the packet and writes none
	writeFileSync(made.patch, "changed\n");
	const refused = packet(made.out, old, final);
	assert.notEqual(refused.result.status, 0);
	assert.match(refused.result.stderr, /the stored file change\.patch is missing or changed/);
	assert.ok(!existsSync(refused.cover));
	// a Worker that did not change, and a behaviour-neutral review of one that did, add no section
	const same = packet(mkdtempSync(join(tmpdir(), "rvrel-")), old, old);
	assert.equal(same.result.status, 0, same.result.stderr);
	assert.doesNotMatch(readFileSync(same.cover, "utf8"), /Website Worker change/);
	const neutral = packet(recorded(repo, old, final, () => {}, SITE).release, old, final);
	assert.equal(neutral.result.status, 0, neutral.result.stderr);
	assert.doesNotMatch(readFileSync(neutral.cover, "utf8"), /Website Worker change/);
});
