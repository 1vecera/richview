// Host reason (ARC-03): the release kit's bash step records the build private prod runs in the gate's pin file, which the gate's rotation reads
// (tools/rv-gate/lib/target.mts). Use: node pin-prod-build.mjs <bin-release folder> <full commit> [note]
import { pinProdBuild } from "../../rv-gate/lib/target.mts";

const [dir, commit, note] = process.argv.slice(2);
if (!dir || !commit) {
	process.stderr.write("Use: pin-prod-build.mjs <bin-release folder> <full commit> [note]\n");
	process.exit(2);
}
try {
	const { line, kept } = pinProdBuild({ dir, commit, note });
	console.log(`Pinned ${line}${kept ? "" : `; there is no kept build of it in ${dir} yet`}`);
} catch (error) {
	// The step's journal keeps this line: the message, not a stack.
	process.stderr.write(`${error instanceof Error ? error.message : String(error)}\n`);
	process.exit(1);
}
