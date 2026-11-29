// Host reason (ARC-03): the release kit's check of the VS Code extensions (VSIX) it is about to publish, which runs where the release is staged
// and reads zip files, tar archives and the staged checkout; the shell steps call it through steps/kit/verify-vsix.mjs.
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { crc32, inflateRawSync } from "node:zlib";
import { join } from "node:path";

export type Entry = { name: string; data: Buffer; mode: number };
/** One extension of the release: its VS Code target, the archive of the same platform and the file name of the extension. */
export type Pair = { target: string; archive: string; vsix: string };
export type Options = {
	/** The folder holding the staged release assets (archives, extensions and their checksum files). */
	release: string;
	/** The checkout the macOS build staged the extension in: what everything that does not depend on the platform must equal. */
	checkout: string;
	/** The version the release's extensions must carry. */
	version: string;
	/** The public repository's web address, which the extension's manifest, package and readme may link to and no other repository. */
	repository: string;
	pairs: Pair[];
};

/** The members of a zip file (stored or deflated; the extension packages are far below the 4 GiB of zip64). */
export function readZip(zip: Buffer): Entry[] {
	let end = -1;
	for (let at = zip.length - 22; at >= Math.max(0, zip.length - 22 - 0xffff); at--) {
		if (zip.readUInt32LE(at) === 0x06054b50) { end = at; break; }
	}
	if (end < 0) throw new Error("not a zip file: no end of central directory");
	const count = zip.readUInt16LE(end + 10);
	let at = zip.readUInt32LE(end + 16);
	if (count === 0xffff || at === 0xffffffff) throw new Error("zip64 files are not supported");
	const entries: Entry[] = [];
	for (let i = 0; i < count; i++) {
		if (zip.readUInt32LE(at) !== 0x02014b50) throw new Error("bad central directory entry");
		const made = zip.readUInt16LE(at + 4), method = zip.readUInt16LE(at + 10), crc = zip.readUInt32LE(at + 16);
		const packed = zip.readUInt32LE(at + 20), size = zip.readUInt32LE(at + 24);
		const nameLength = zip.readUInt16LE(at + 28), extraLength = zip.readUInt16LE(at + 30), commentLength = zip.readUInt16LE(at + 32);
		const attributes = zip.readUInt32LE(at + 38), local = zip.readUInt32LE(at + 42);
		const name = zip.toString("utf8", at + 46, at + 46 + nameLength);
		if (packed === 0xffffffff || size === 0xffffffff) throw new Error(`${name}: zip64 sizes are not supported`);
		if (zip.readUInt32LE(local) !== 0x04034b50) throw new Error(`${name}: bad local header`);
		const start = local + 30 + zip.readUInt16LE(local + 26) + zip.readUInt16LE(local + 28);
		const raw = zip.subarray(start, start + packed);
		if (method !== 0 && method !== 8) throw new Error(`${name}: unsupported compression method ${method}`);
		const data = method === 0 ? Buffer.from(raw) : inflateRawSync(raw);
		if (data.length !== size || crc32(data) !== crc) throw new Error(`${name}: size or checksum differs from the central directory`);
		// The Unix permission bits sit in the high half of the external attributes when the file was written on Unix.
		entries.push({ name, data, mode: made >> 8 === 3 ? attributes >>> 16 : 0 });
		at += 46 + nameLength + extraLength + commentLength;
	}
	return entries;
}

const sha256 = (data: Buffer) => createHash("sha256").update(data).digest("hex");
/** The parts of the extension the build stages the same on every platform, which must equal the staged checkout's own files. */
const STAGED = ["web/", "dist/", "font-licenses/", "syntaxes/", "snippets/"];

/**
 * Check the extensions of a release. Every problem is collected, so one run shows all of them; the result lists what was checked, one
 * line for each extension, and throws an error listing the problems when there are any.
 */
export function checkVsix(options: Options): string[] {
	const problems: string[] = [], lines: string[] = [];
	const problem = (text: string) => { problems.push(text); };
	const loaded = options.pairs.map((pair) => {
		const path = join(options.release, pair.vsix);
		const bytes = readFileSync(path);
		return { pair, bytes, entries: new Map(readZip(bytes).map((entry) => [entry.name, entry])) };
	});
	const github = /github\.com[/:]([\w.-]+\/[\w.-]+)/g;
	const allowed = options.repository.replace(/^https:\/\/github\.com\//, "").replace(/\.git$/, "");
	for (const { pair, bytes, entries } of loaded) {
		const where = `${pair.vsix}:`;
		const windows = pair.target.startsWith("win32");
		const digest = sha256(bytes);
		const recorded = readFileSync(join(options.release, `${pair.vsix}.sha256`), "utf8");
		if (recorded !== `${digest}  ${pair.vsix}\n`) problem(`${where} its checksum file does not hold "${digest}  ${pair.vsix}"`);
		const manifest = entries.get("extension.vsixmanifest")?.data.toString("utf8") ?? "";
		const identity = manifest.match(/<Identity\b[^>]*>/)?.[0] ?? "";
		const attribute = (name: string) => identity.match(new RegExp(`\\b${name}="([^"]*)"`))?.[1];
		if (attribute("TargetPlatform") !== pair.target) problem(`${where} its target is ${attribute("TargetPlatform")}, not ${pair.target}`);
		if (attribute("Version") !== options.version) problem(`${where} its version is ${attribute("Version")}, not ${options.version}`);
		// The programs: exactly the editor and the SQL worker of this platform, runnable, and the worker is the archive's own.
		const programs = ["richview-editor", "richview-sql-worker"].map((name) => `extension/bin/${name}${windows ? ".exe" : ""}`);
		const found = [...entries.keys()].filter((name) => name.startsWith("extension/bin/")).sort();
		if (JSON.stringify(found) !== JSON.stringify([...programs].sort())) problem(`${where} bin/ holds ${JSON.stringify(found)}, not ${JSON.stringify(programs)}`);
		for (const name of programs) {
			const program = entries.get(name);
			if (!program || program.data.length === 0) problem(`${where} ${name} is missing or empty`);
			else if (!windows && (program.mode & 0o111) === 0) problem(`${where} ${name} is not executable (mode ${program.mode.toString(8)})`);
		}
		const worker = programs[1].replace("extension/bin/", "./bin/");
		const archived = execFileSync("tar", ["-xOzf", join(options.release, pair.archive), worker], { maxBuffer: 1 << 29 });
		if (!entries.get(programs[1])?.data.equals(archived)) problem(`${where} its SQL worker is not the one in ${pair.archive}`);
		// The files that do not depend on the platform equal the staged checkout's.
		for (const [name, entry] of entries) {
			const staged = STAGED.find((prefix) => name.startsWith(`extension/${prefix}`));
			if (!staged) continue;
			const file = join(options.checkout, "packages/vscode", name.slice("extension/".length));
			if (!existsSync(file)) problem(`${where} ${name} is not in the staged checkout`);
			else if (!entry.data.equals(readFileSync(file))) problem(`${where} ${name} differs from the staged checkout's`);
		}
		const notices = entries.get("extension/dist/THIRD-PARTY-NOTICES.txt")?.data.toString("utf8") ?? "";
		const minimatch = join(options.checkout, "node_modules/minimatch/LICENSE.md");
		if (existsSync(minimatch) && !notices.includes(readFileSync(minimatch, "utf8").trim())) problem(`${where} its notices lack the licence text of the bundled minimatch`);
		// Where the extension points: the manifest, the package and the readme link to the public repository and to no other one.
		const description = JSON.parse(entries.get("extension/package.json")?.data.toString("utf8") ?? "{}") as { version?: string; repository?: { url?: string } };
		if (description.version !== options.version) problem(`${where} package.json says version ${description.version}`);
		if ((description.repository?.url ?? "").replace(/^https:\/\/github\.com\//, "").replace(/\.git$/, "") !== allowed) problem(`${where} package.json points at ${description.repository?.url}, not ${options.repository}`);
		for (const name of ["extension.vsixmanifest", "extension/package.json", "extension/readme.md"]) {
			for (const link of (entries.get(name)?.data.toString("utf8") ?? "").matchAll(github)) {
				if (link[1].replace(/\.git$/, "").toLowerCase() !== allowed.toLowerCase()) problem(`${where} ${name} links to github.com/${link[1]}`);
			}
		}
		lines.push(`PASS ${pair.target} ${pair.vsix} ${bytes.length} bytes sha256 ${digest}`);
	}
	// Across the platforms: the same files, byte for byte, except the programs and the manifest that names the target. The list of content
	// types follows the programs: the Windows programs end in .exe, which vsce adds to the list, so that one entry is set aside before the compare.
	const exeType = /<Default Extension="\.exe" ContentType="[^"]*"\/>/;
	const common = (entries: Map<string, Entry>, windows: boolean) => new Map([...entries]
		.filter(([name]) => !name.startsWith("extension/bin/") && name !== "extension.vsixmanifest")
		.map(([name, entry]): [string, Entry] => name === "[Content_Types].xml" && windows ? [name, { ...entry, data: Buffer.from(entry.data.toString("utf8").replace(exeType, "")) }] : [name, entry]));
	const [first, ...rest] = loaded.map(({ pair, entries }) => common(entries, pair.target.startsWith("win32")));
	for (const [index, other] of rest.entries()) {
		const label = `${loaded[index + 1].pair.vsix} against ${loaded[0].pair.vsix}`;
		const names = new Set([...first.keys(), ...other.keys()]);
		for (const name of [...names].sort()) {
			if (!first.has(name) || !other.has(name)) problem(`${label}: ${name} is in only one of them`);
			else if (!first.get(name)!.data.equals(other.get(name)!.data)) problem(`${label}: ${name} differs`);
		}
	}
	if (problems.length > 0) throw new Error(`${problems.length} problem${problems.length === 1 ? "" : "s"} in the extensions:\n- ${problems.join("\n- ")}`);
	lines.push(`PASS ${loaded.length} extensions: one version, the same platform-independent files, each worker the archive's`);
	return lines;
}
