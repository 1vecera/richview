// Host reason (ARC-03): the command that records a review of a source change the kit would otherwise refuse (lib/review.mts); it builds and runs at two commits and writes into a release folder.
//   node tools/rv-release/steps/review-baseline.mjs <site-worker|windows-walk> --old <commit> --final <commit> --out <release folder> [--repo <checkout>] [--wrangler <path>] [--force]
// Run it from a checkout with `npm ci` done (site-worker uses its wrangler, the one the release deploys with). It prints what moved when the change is not behaviour-neutral and writes nothing then.
import { resolve } from "node:path";
import { parseArgs } from "node:util";
import { KINDS, writeReview } from "../lib/review-write.mts";
import type { Kind } from "../lib/review-write.mts";

const { values, positionals } = parseArgs({ allowPositionals: true, options: { old: { type: "string" }, final: { type: "string" }, out: { type: "string" }, repo: { type: "string" }, wrangler: { type: "string" }, force: { type: "boolean" } } });
const kind = positionals[0] as Kind;
if (!(kind in KINDS) || !/^[0-9a-f]{40}$/.test(values.old ?? "") || !/^[0-9a-f]{40}$/.test(values.final ?? "") || !values.out) {
	process.stderr.write(`Usage: review-baseline.mjs <${Object.keys(KINDS).join("|")}> --old <40-hex> --final <40-hex> --out <release folder> [--repo <checkout>] [--wrangler <path>] [--force]\n`);
	process.exit(2);
}
const repo = resolve(values.repo ?? process.cwd());
try {
	const review = writeReview({ kind, repo, old: values.old!, final: values.final!, out: resolve(values.out!), wrangler: resolve(values.wrangler ?? `${repo}/node_modules/.bin/wrangler`), nodeModules: `${repo}/node_modules`, force: values.force });
	process.stdout.write(`Recorded review ${review.key}: ${review.old.commit.slice(0, 10)} ${review.old.digest} to ${review.new.commit.slice(0, 10)} ${review.new.digest}\n${review.equal.map((e) => `  equal  ${e.name}  ${e.old}`).join("\n")}\n`);
} catch (error) {
	process.stderr.write(`${(error as Error).message}\n`);
	process.exit(3);
}
