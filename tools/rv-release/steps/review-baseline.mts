// Host reason (ARC-03): the command that records a review of a source change the kit would otherwise refuse (lib/review.mts); it builds and runs at two commits (or stores the patch of a reviewed change) and writes into a release folder.
//   node tools/rv-release/steps/review-baseline.mjs <site-worker|windows-walk> --old <commit> --final <commit> --out <release folder> [--repo <checkout>] [--wrangler <path>] [--force]
//   node tools/rv-release/steps/review-baseline.mjs site-worker --behaviour-change --reviewer "<name>" --reason "<one line>" --old <commit> --final <commit> --out <release folder> [--repo <checkout>] [--force]
// Run the first from a checkout with `npm ci` done (site-worker uses its wrangler, the one the release deploys with). It prints what moved when the change is not behaviour-neutral and writes nothing then.
// The second, for the website's Worker only, records a change made on purpose: it stores the exact patch with the reviewer and the reason, builds nothing, and the release packet shows the patch to Daniel.
import { resolve } from "node:path";
import { parseArgs } from "node:util";
import { KINDS, writeReview } from "../lib/review-write.mts";
import type { Kind } from "../lib/review-write.mts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { old: { type: "string" }, final: { type: "string" }, out: { type: "string" }, repo: { type: "string" }, wrangler: { type: "string" }, force: { type: "boolean" }, "behaviour-change": { type: "boolean" }, reviewer: { type: "string" }, reason: { type: "string" } } });
const kind = positionals[0] as Kind;
if (!(kind in KINDS) || !/^[0-9a-f]{40}$/.test(values.old ?? "") || !/^[0-9a-f]{40}$/.test(values.final ?? "") || !values.out) {
	process.stderr.write(`Usage: review-baseline.mjs <${Object.keys(KINDS).join("|")}> --old <40-hex> --final <40-hex> --out <release folder> [--repo <checkout>] [--wrangler <path>] [--force]\n       review-baseline.mjs site-worker --behaviour-change --reviewer "<name>" --reason "<one line>" --old <40-hex> --final <40-hex> --out <release folder> [--repo <checkout>] [--force]\n`);
	process.exit(2);
}
if (!values["behaviour-change"] && (values.reviewer !== undefined || values.reason !== undefined)) {
	process.stderr.write("--reviewer and --reason belong to --behaviour-change.\n");
	process.exit(2);
}
const repo = resolve(values.repo ?? process.cwd());
try {
	const accepted = values["behaviour-change"] ? { reviewer: values.reviewer ?? "", reason: values.reason ?? "" } : undefined;
	const review = writeReview({ kind, repo, old: values.old!, final: values.final!, out: resolve(values.out!), wrangler: resolve(values.wrangler ?? `${repo}/node_modules/.bin/wrangler`), nodeModules: `${repo}/node_modules`, force: values.force, accepted });
	process.stdout.write(`Recorded review ${review.key}: ${review.old.commit.slice(0, 10)} ${review.old.digest} to ${review.new.commit.slice(0, 10)} ${review.new.digest}, ${review.verdict}\n${review.equal.map((e) => `  equal  ${e.name}  ${e.old}`).join("\n")}${review.equal.length ? "\n" : ""}${review.patch ? `  patch  ${review.artifacts[0].sha256}  ${review.reviewer}: ${review.reason}\n` : ""}`);
} catch (error) {
	process.stderr.write(`${(error as Error).message}\n`);
	process.exit(3);
}
