// Host reason (ARC-03): reads a recorded review of a source change on disk and the two commits it names from git; no network, no build.
// The kit refuses a release whose candidate changed what the release replaces in places that matter outside the release's own code: the website's Worker
// and its configuration, the Windows walk driver. A refactor that changes the source and not the behaviour (the TypeScript migration of 25 Nov) would
// block every release after it. The kit therefore accepts such a change only through a recorded review of exactly this pair of commits: it names the digest
// of the paths at both, binds the exact diff, and stores what was compared (the Worker's bundle as wrangler builds it, the stamped installer) with the
// digests that must be equal. A later change to those paths, or a different pair of commits, matches no review and is refused again.
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

export const REVIEWS = "reviews";
export const VERDICT = "behaviour-neutral";
const HEX64 = /^[0-9a-f]{64}$/, KEY = /^[a-z][a-z0-9-]*$/;

export type Artifact = {name: string; file: string; sha256: string};
/** One thing compared across the two commits: the digest at each side, which must be equal, and the stored files they were taken from. */
export type Equal = {name: string; old: string; new: string; artifacts?: [string, string]};
export type Review = {
	schema: 1; key: string; paths: string[]; method: string; verdict: typeof VERDICT; at: string;
	old: {commit: string; digest: string}; new: {commit: string; digest: string}; diffSha256: string;
	equal: Equal[]; artifacts: Artifact[];
};

const sha256 = (data: string | Buffer) => createHash("sha256").update(data).digest("hex");
const git = (repo: string, ...args: string[]) => execFileSync("git", ["-C", repo, ...args], { encoding: "buffer", maxBuffer: 256 * 1024 * 1024 });

/** What the paths hold at a commit: every file's mode, object id and name, so a change to any byte, mode or name changes it. */
export function pathsDigest(repo: string, commit: string, paths: string[]) {
	return sha256(git(repo, "ls-tree", "-r", "-z", commit, "--", ...paths));
}
/**
 * The exact change between the two commits: which paths differ, with both sides' modes and full object ids. It is git's raw record, not its patch text, so the
 * same two commits give the same digest on every machine whatever its diff settings or abbreviation length.
 */
export function diffDigest(repo: string, old: string, final: string, paths: string[]) {
	return sha256(git(repo, "diff", "--raw", "-z", "--abbrev=40", "--no-renames", "--no-ext-diff", old, final, "--", ...paths));
}
export const fileDigest = (path: string) => sha256(readFileSync(path));
export const textDigest = sha256;

const reviewFile = (releaseDir: string, key: string) => join(releaseDir, REVIEWS, `${key}.json`);

/**
 * Check a recorded review for one pair of commits and one set of paths; returns it, or throws why it does not cover them. It must name both commits and
 * both digests of the paths as git has them now, the digest of the exact diff, a behaviour-neutral verdict, and every compared pair equal with the stored
 * files still holding the bytes the digests name.
 */
export function checkReview({ repo, releaseDir, key, paths, old, final }: {repo: string; releaseDir: string; key: string; paths: string[]; old: string; final: string}): Review {
	const fail = (why: string): never => { throw new Error(`No recorded review accepts the change of ${paths.join(" ")} from ${old.slice(0, 10)} to ${final.slice(0, 10)} (${key}): ${why}`); };
	if (!KEY.test(key)) fail("the review key is malformed");
	const file = reviewFile(releaseDir, key);
	if (!existsSync(file)) return fail(`${file} does not exist; run steps/review-baseline.mjs ${key} and read what it records`);
	let review: Review;
	try { review = JSON.parse(readFileSync(file, "utf8")) as Review; } catch (error) { return fail(`${file} is not JSON (${(error as Error).message})`); }
	if (review.schema !== 1 || review.key !== key) fail("it is not a schema 1 review of this key");
	if (review.verdict !== VERDICT) fail(`its verdict is "${review.verdict}", not "${VERDICT}"`);
	if (JSON.stringify([...review.paths].sort()) !== JSON.stringify([...paths].sort())) fail(`it covers ${review.paths?.join(" ")}, not these paths`);
	if (review.old?.commit !== old || review.new?.commit !== final) fail(`it reviews ${review.old?.commit?.slice(0, 10)} to ${review.new?.commit?.slice(0, 10)}`);
	if (!HEX64.test(review.old.digest ?? "") || !HEX64.test(review.new.digest ?? "")) fail("it does not name both digests");
	if (pathsDigest(repo, old, paths) !== review.old.digest) fail(`the paths at ${old.slice(0, 10)} are not the ones it digests`);
	if (pathsDigest(repo, final, paths) !== review.new.digest) fail(`the paths at ${final.slice(0, 10)} are not the ones it digests`);
	if (diffDigest(repo, old, final, paths) !== review.diffSha256) fail("the change between the two commits is not the one it reviewed");
	if (!review.equal?.length) fail("it compares nothing");
	const stored = new Map((review.artifacts ?? []).map((a) => [a.name, a]));
	for (const a of stored.values()) {
		const path = join(releaseDir, REVIEWS, key, a.file);
		if (!existsSync(path) || fileDigest(path) !== a.sha256) fail(`the stored file ${a.file} is missing or changed`);
	}
	for (const pair of review.equal) {
		if (!HEX64.test(pair.old ?? "") || pair.old !== pair.new) fail(`"${pair.name}" is not equal at the two commits`);
		for (const name of pair.artifacts ?? []) if (stored.get(name)?.sha256 !== pair.old) fail(`"${pair.name}" names stored file ${name}, which does not hold the compared bytes`);
	}
	return review;
}

/** The digest of the review record itself, which the site's go can bind. */
export const reviewDigest = (releaseDir: string, key: string) => fileDigest(reviewFile(releaseDir, key));
