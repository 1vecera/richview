// Host reason (ARC-03): the release kit's check of the VS Code extensions before they are published; 19-kit runs it on the staged release folder
// (node steps/kit/verify-vsix.mjs --release DIR --checkout DIR --version X.Y.Z --repository URL --target TARGET:ARCHIVE:VSIX ...).
import { checkVsix, type Pair } from "../../lib/vsix.mts";

const args = process.argv.slice(2);
const options = new Map<string, string[]>();
for (let i = 0; i < args.length; i += 2) {
	const key = args[i], value = args[i + 1];
	if (!["--release", "--checkout", "--version", "--repository", "--target"].includes(key) || value === undefined) throw new Error(`usage: verify-vsix.mjs --release DIR --checkout DIR --version X.Y.Z --repository URL --target TARGET:ARCHIVE:VSIX ... (got ${key})`);
	options.set(key, [...(options.get(key) ?? []), value]);
}
const one = (key: string) => {
	const values = options.get(key) ?? [];
	if (values.length !== 1) throw new Error(`${key} is needed exactly once`);
	return values[0];
};
const pairs: Pair[] = (options.get("--target") ?? []).map((spec) => {
	const [target, archive, vsix, ...extra] = spec.split(":");
	if (!target || !archive || !vsix || extra.length > 0) throw new Error(`--target wants TARGET:ARCHIVE:VSIX, got ${spec}`);
	return { target, archive, vsix };
});
if (pairs.length === 0) throw new Error("--target is needed at least once");
const version = one("--version");
if (!/^\d+\.\d+\.\d+$/.test(version)) throw new Error(`--version must look like 3.1.0, got ${version}`);
try {
	for (const line of checkVsix({ release: one("--release"), checkout: one("--checkout"), version, repository: one("--repository"), pairs })) console.log(line);
} catch (error) {
	console.error((error as Error).message);
	process.exit(1);
}
