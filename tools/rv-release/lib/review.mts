// Host reason (ARC-03): reads a recorded review of a source change on disk and the two commits it names from git; no network, no build.
// The kit refuses a release whose candidate changed what the release replaces in places that matter outside the release's own code: the website's Worker
// and its configuration, the Windows walk driver. A refactor that changes the source and not the behaviour (the TypeScript migration of 25 Nov) would
// block every release after it. The kit therefore accepts such a change only through a recorded review of exactly this pair of commits: it names the digest
// of the paths at both, binds the exact diff, and stores what was compared (the Worker's bundle as wrangler builds it, the stamped installer) with the
// digests that must be equal. A later change to those paths, or a different pair of commits, matches no review and is refused again.
// The website's Worker can also change on purpose (a new route). Only that key accepts a second verdict, "behaviour-change": a person read the exact patch and
// accepted it, the record stores the patch text with its digest, and the release packet shows it to Daniel, whose go is bound to the record's digest.
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

export const REVIEWS = "reviews";
export const VERDICT = "behaviour-neutral";
export const CHANGE = "behaviour-change";
/** The keys that accept a reviewed behaviour change, each with the heading its patch has in the release packet. The Windows walk is behaviour-neutral only. */
export const CHANGE_KEYS: Record<string, string> = { "site-worker": "Website Worker change in this release" };
const HEX64 = /^[0-9a-f]{64}$/, KEY = /^[a-z][a-z0-9-]*$/;

export type Artifact = {name: string; file: string; sha256: string};
/** One thing compared across the two commits: the digest at each side, which must be equal, and the stored files they were taken from. */
export type Equal = {name: string; old: string; new: string; artifacts?: [string, string]};
/** `reviewer`, `reason` and `patch` (the name of the stored patch among the artifacts) are present exactly when the verdict is a behaviour change. */
export type Review = {
	schema: 1; key: string; paths: string[]; method: string; verdict: typeof VERDICT | typeof CHANGE; at: string;
	old: {commit: string; digest: string}; new: {commit: string; digest: string}; diffSha256: string;
	equal: Equal[]; artifacts: Artifact[]; reviewer?: string; reason?: string; patch?: string;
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
/**
 * The exact patch text of the change, with every option that could alter it fixed (no colour, renames, external or text conversion, context, algorithm, prefixes
 * or order file) and the user's and system's git configuration left out, so the same two commits give the same bytes on every machine.
 */
export function patchText(repo: string, old: string, final: string, paths: string[]) {
	const env = { ...process.env, GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_SYSTEM: "/dev/null", GIT_CONFIG_NOSYSTEM: "1" };
	return execFileSync("git", ["-C", repo, "-c", "diff.suppressBlankEmpty=false", "diff", "--no-color", "--no-ext-diff", "--no-textconv", "--no-renames", "--full-index", "--unified=3", "--inter-hunk-context=0",
		"--diff-algorithm=myers", "--indent-heuristic", "--src-prefix=a/", "--dst-prefix=b/", "-O/dev/null", old, final, "--", ...paths], { encoding: "buffer", maxBuffer: 256 * 1024 * 1024, env });
}
export const fileDigest = (path: string) => sha256(readFileSync(path));
export const textDigest = sha256;

const reviewFile = (releaseDir: string, key: string) => join(releaseDir, REVIEWS, `${key}.json`);

/**
 * Check a recorded review for one pair of commits and one set of paths; returns it, or throws why it does not cover them. It must name both commits and
 * both digests of the paths as git has them now, the digest of the exact diff, and a verdict. A behaviour-neutral verdict needs every compared pair equal; a
 * behaviour change (the website's Worker only) needs a reviewer, a reason and the stored patch, which must be the patch git gives for the two commits now.
 * The stored files must still hold the bytes the digests name.
 */
export function checkReview({ repo, releaseDir, key, paths, old, final }: {repo: string; releaseDir: string; key: string; paths: string[]; old: string; final: string}): Review {
	const fail = (why: string): never => { throw new Error(`No recorded review accepts the change of ${paths.join(" ")} from ${old.slice(0, 10)} to ${final.slice(0, 10)} (${key}): ${why}`); };
	if (!KEY.test(key)) fail("the review key is malformed");
	const file = reviewFile(releaseDir, key);
	if (!existsSync(file)) return fail(`${file} does not exist; run steps/review-baseline.mjs ${key} and read what it records`);
	let review: Review;
	try { review = JSON.parse(readFileSync(file, "utf8")) as Review; } catch (error) { return fail(`${file} is not JSON (${(error as Error).message})`); }
	if (review.schema !== 1 || review.key !== key) fail("it is not a schema 1 review of this key");
	const allowed = Object.hasOwn(CHANGE_KEYS, key) ? [VERDICT, CHANGE] : [VERDICT];
	if (!allowed.includes(review.verdict)) fail(review.verdict === CHANGE ? `a ${CHANGE} is accepted for ${Object.keys(CHANGE_KEYS).join(", ")} only, not for ${key}` : `its verdict is "${review.verdict}", not ${allowed.map((v) => `"${v}"`).join(" or ")}`);
	const change = review.verdict === CHANGE;
	if (JSON.stringify([...review.paths].sort()) !== JSON.stringify([...paths].sort())) fail(`it covers ${review.paths?.join(" ")}, not these paths`);
	if (review.old?.commit !== old || review.new?.commit !== final) fail(`it reviews ${review.old?.commit?.slice(0, 10)} to ${review.new?.commit?.slice(0, 10)}`);
	if (!HEX64.test(review.old.digest ?? "") || !HEX64.test(review.new.digest ?? "")) fail("it does not name both digests");
	if (pathsDigest(repo, old, paths) !== review.old.digest) fail(`the paths at ${old.slice(0, 10)} are not the ones it digests`);
	if (pathsDigest(repo, final, paths) !== review.new.digest) fail(`the paths at ${final.slice(0, 10)} are not the ones it digests`);
	if (diffDigest(repo, old, final, paths) !== review.diffSha256) fail("the change between the two commits is not the one it reviewed");
	if (!change && !review.equal?.length) fail("it compares nothing");
	if (change) for (const field of ["reviewer", "reason"] as const) if (typeof review[field] !== "string" || !review[field]!.trim() || /[\r\n]/.test(review[field]!)) fail(`it names no ${field} (one line)`);
	const stored = new Map((review.artifacts ?? []).map((a) => [a.name, a]));
	for (const a of stored.values()) {
		const path = join(releaseDir, REVIEWS, key, a.file);
		if (!existsSync(path) || fileDigest(path) !== a.sha256) fail(`the stored file ${a.file} is missing or changed`);
	}
	if (change) {
		const patch = stored.get(review.patch ?? "");
		if (!patch) return fail("it names no stored patch");
		if (fileDigest(join(releaseDir, REVIEWS, key, patch.file)) !== sha256(patchText(repo, old, final, paths))) fail(`the stored patch ${patch.file} is not the patch of the change between the two commits`);
	}
	for (const pair of review.equal ?? []) {
		if (!HEX64.test(pair.old ?? "") || pair.old !== pair.new) fail(`"${pair.name}" is not equal at the two commits`);
		for (const name of pair.artifacts ?? []) if (stored.get(name)?.sha256 !== pair.old) fail(`"${pair.name}" names stored file ${name}, which does not hold the compared bytes`);
	}
	return review;
}

/** The digest of the review record itself, which the site's go can bind. */
export const reviewDigest = (releaseDir: string, key: string) => fileDigest(reviewFile(releaseDir, key));

/** A fence of backticks longer than any run in the text, so the patch cannot end its own block. */
const fence = (text: string) => "`".repeat(Math.max(3, ...[...text.matchAll(/`+/g)].map((m) => m[0].length + 1)));

/**
 * What a behaviour-change review shows Daniel before his go: the heading, who accepted the change and why, the digest of the record his go is bound to, and the
 * exact patch, with the stored files it came from. Undefined when there is no such review (no record, or a behaviour-neutral one). It reads the stored patch
 * against the digest the record names, and throws when they differ; the full check against git is checkReview's.
 */
export function changeEvidence(releaseDir: string, key: string): {section: string; files: string[]} | undefined {
	const file = reviewFile(releaseDir, key);
	if (!Object.hasOwn(CHANGE_KEYS, key) || !existsSync(file)) return undefined;
	const review = JSON.parse(readFileSync(file, "utf8")) as Review;
	if (review.verdict !== CHANGE) return undefined;
	const artifact = (review.artifacts ?? []).find((a) => a.name === review.patch);
	if (!artifact) throw new Error(`The review of ${key} names no stored patch`);
	const patchFile = join(releaseDir, REVIEWS, key, artifact.file);
	if (!existsSync(patchFile) || fileDigest(patchFile) !== artifact.sha256) throw new Error(`The stored patch ${artifact.file} of the review of ${key} is missing or changed`);
	const patch = readFileSync(patchFile, "utf8"), ticks = fence(patch);
	const section = [
		`## ${CHANGE_KEYS[key]}`, "",
		`This release changes the website's Worker (${review.paths.map((p) => `\`${p}\``).join(", ")}), and the change is not behaviour-neutral: the Worker does something it did not do before. ${review.reviewer} read the patch below and accepted it. Reason: ${review.reason}`, "",
		`Your go for the website is bound to this review record. Changed from \`${review.old.commit}\` to \`${review.new.commit}\`.`, "",
		`- Review record: [${REVIEWS}/${key}.json](<${resolve(file)}>) · \`${fileDigest(file)}\``,
		`- Patch: [${REVIEWS}/${key}/${artifact.file}](<${resolve(patchFile)}>) · \`${artifact.sha256}\``, "",
		`${ticks}diff`, patch.replace(/\n$/, ""), ticks, "",
	].join("\n");
	return { section, files: [file, patchFile] };
}
