// Host reason (ARC-03): tests of the release kit's check of the three VS Code extensions, on small zip files written here: what passes, and each way
// an extension can differ from what the release promises (target, version, programs, worker, platform-independent files, links, checksum).
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { crc32, deflateRawSync } from "node:zlib";
import { checkVsix, readZip, type Pair } from "../lib/vsix.mts";

type Part = { name: string; data: Buffer | string; mode?: number; deflate?: boolean };

/** A zip file with the Unix permission bits of each member, stored or deflated as asked. */
function zip(parts: Part[]): Buffer {
	const locals: Buffer[] = [], centrals: Buffer[] = [];
	let offset = 0;
	for (const part of parts) {
		const data = Buffer.from(part.data), name = Buffer.from(part.name), packed = part.deflate ? deflateRawSync(data) : data, crc = crc32(data);
		const local = Buffer.alloc(30);
		local.writeUInt32LE(0x04034b50, 0); local.writeUInt16LE(20, 4); local.writeUInt16LE(part.deflate ? 8 : 0, 8);
		local.writeUInt32LE(crc, 14); local.writeUInt32LE(packed.length, 18); local.writeUInt32LE(data.length, 22); local.writeUInt16LE(name.length, 26);
		const central = Buffer.alloc(46);
		central.writeUInt32LE(0x02014b50, 0); central.writeUInt16LE((3 << 8) | 20, 4); central.writeUInt16LE(20, 6); central.writeUInt16LE(part.deflate ? 8 : 0, 10);
		central.writeUInt32LE(crc, 16); central.writeUInt32LE(packed.length, 20); central.writeUInt32LE(data.length, 24); central.writeUInt16LE(name.length, 28);
		central.writeUInt32LE(((part.mode ?? 0o644) << 16) >>> 0, 38); central.writeUInt32LE(offset, 42);
		locals.push(local, name, packed); centrals.push(central, name);
		offset += 30 + name.length + packed.length;
	}
	const directory = Buffer.concat(centrals), end = Buffer.alloc(22);
	end.writeUInt32LE(0x06054b50, 0); end.writeUInt16LE(parts.length, 8); end.writeUInt16LE(parts.length, 10);
	end.writeUInt32LE(directory.length, 12); end.writeUInt32LE(offset, 16);
	return Buffer.concat([...locals, directory, end]);
}

const REPOSITORY = "https://github.com/1vecera/richview";
const VERSION = "3.1.0";
const TARGETS = [
	{ target: "darwin-arm64", platform: "aarch64-apple-darwin", exe: "" },
	{ target: "linux-x64", platform: "x86_64-unknown-linux-gnu", exe: "" },
	{ target: "win32-x64", platform: "x86_64-pc-windows-msvc", exe: ".exe" },
];
const NOTICE = "MIT licence text of minimatch";
/** The list of content types vsce writes: the types of the staged files, and for Windows also the one of its .exe programs. */
const contentTypes = (exe: string) => `<?xml version="1.0" encoding="utf-8"?><Types>${exe ? '<Default Extension=".exe" ContentType="application/octet-stream"/>' : ""}<Default Extension=".js" ContentType="application/javascript"/><Default Extension=".wasm" ContentType="application/wasm"/></Types>`;
type Change = (parts: Map<string, Part[]>, files: { archive: (target: string, worker: string) => void }) => void;

/** A release folder of three extensions that pass, an archive for each platform and the checkout they were staged from; `change` alters it first. */
function world(change: Change = () => {}) {
	const dir = mkdtempSync(join(tmpdir(), "rv-vsix-"));
	const release = join(dir, "release"), checkout = join(dir, "checkout");
	const write = (path: string, data: Buffer | string) => { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, data); };
	const staged: Part[] = [
		{ name: "extension/web/richview_runtime.js", data: "runtime js" },
		{ name: "extension/web/richview_runtime_bg.wasm", data: Buffer.from([0, 97, 115, 109, 1]), deflate: true },
		{ name: "extension/dist/extension.js", data: "bundle" },
		{ name: "extension/dist/THIRD-PARTY-NOTICES.txt", data: `notices ${NOTICE}` },
		{ name: "extension/font-licenses/Face.txt", data: "face licence" },
	];
	for (const part of staged) write(join(checkout, "packages/vscode", part.name.slice("extension/".length)), part.data);
	write(join(checkout, "node_modules/minimatch/LICENSE.md"), `${NOTICE}\n`);
	const parts = new Map<string, Part[]>();
	const workers = new Map<string, Buffer>();
	for (const { target, exe } of TARGETS) {
		workers.set(target, Buffer.from(`worker for ${target}`));
		parts.set(target, [
			{ name: "[Content_Types].xml", data: contentTypes(exe) },
			{ name: "extension.vsixmanifest", data: `<PackageManifest><Metadata><Identity Language="en-US" Id="richview-vscode" Version="${VERSION}" Publisher="richview" TargetPlatform="${target}"/><Properties><Property Id="Links.Source" Value="${REPOSITORY}.git"/><Property Id="Links.Support" Value="${REPOSITORY}/issues"/></Properties></Metadata></PackageManifest>` },
			{ name: "extension/package.json", data: JSON.stringify({ name: "richview-vscode", version: VERSION, repository: { type: "git", url: REPOSITORY } }) },
			{ name: "extension/readme.md", data: `Read more at ${REPOSITORY}/tree/dev/packages/vscode` },
			...staged,
			{ name: `extension/bin/richview-editor${exe}`, data: `editor for ${target}`, mode: exe ? 0 : 0o755 },
			{ name: `extension/bin/richview-sql-worker${exe}`, data: workers.get(target)!, mode: exe ? 0 : 0o755 },
		]);
	}
	const archiveOf = (target: string, worker: Buffer) => {
		const { platform, exe } = TARGETS.find((t) => t.target === target)!;
		const folder = join(dir, `archive-${platform}`), path = join(release, `richview-${platform}.tar.gz`);
		write(join(folder, `bin/richview-sql-worker${exe}`), worker); write(join(folder, `bin/richview${exe}`), "cli");
		mkdirSync(release, { recursive: true });
		execFileSync("tar", ["-czf", path, "-C", folder, "./bin"]);
	};
	const archives = new Map(workers);
	change(parts, { archive: (target, worker) => { archives.set(target, Buffer.from(worker)); } });
	for (const { target } of TARGETS) {
		archiveOf(target, archives.get(target)!);
		const name = `richview-vscode-${target}.vsix`, bytes = zip(parts.get(target)!);
		write(join(release, name), bytes);
		write(join(release, `${name}.sha256`), `${createHash("sha256").update(bytes).digest("hex")}  ${name}\n`);
	}
	const pairs: Pair[] = TARGETS.map(({ target, platform }) => ({ target, archive: `richview-${platform}.tar.gz`, vsix: `richview-vscode-${target}.vsix` }));
	return { dir, options: { release, checkout, version: VERSION, repository: REPOSITORY, pairs } };
}

/** Run `check` on a world made by `change`, and remove it. */
function on<T>(change: Change, check: (options: ReturnType<typeof world>["options"]) => T): T {
	const made = world(change);
	try { return check(made.options); } finally { rmSync(made.dir, { recursive: true, force: true }); }
}
const refused = (change: Change, pattern: RegExp) => on(change, (options) => assert.throws(() => checkVsix(options), pattern));
const edit = (parts: Map<string, Part[]>, target: string, name: string, change: Partial<Part>) => {
	const part = parts.get(target)!.find((p) => p.name === name);
	assert.ok(part, `${target} has ${name}`);
	Object.assign(part, change);
};

test("three extensions of one version, with each platform's worker and the same files everywhere else, pass", () => {
	const lines = on(() => {}, checkVsix);
	assert.equal(lines.length, 4);
	assert.match(lines[0], /^PASS darwin-arm64 richview-vscode-darwin-arm64\.vsix \d+ bytes sha256 [0-9a-f]{64}$/);
	assert.match(lines[3], /^PASS 3 extensions/);
});

test("a zip file is read whether its members are stored or deflated, and a damaged member is refused", () => {
	const bytes = zip([{ name: "a.txt", data: "stored", mode: 0o755 }, { name: "b.txt", data: "deflated ".repeat(50), deflate: true }]);
	const entries = readZip(bytes);
	assert.deepEqual(entries.map((e) => e.name), ["a.txt", "b.txt"]);
	assert.equal(entries[0].data.toString(), "stored");
	assert.equal(entries[0].mode & 0o777, 0o755);
	assert.equal(entries[1].data.toString(), "deflated ".repeat(50));
	const damaged = Buffer.from(bytes);
	damaged[30 + "a.txt".length] ^= 0xff;
	assert.throws(() => readZip(damaged), /a\.txt: size or checksum differs/);
	assert.throws(() => readZip(Buffer.from("not a zip file at all")), /not a zip file/);
});

test("an extension for the wrong target or version is refused", () => {
	refused((parts) => edit(parts, "linux-x64", "extension.vsixmanifest", { data: `<Identity Id="richview-vscode" Version="${VERSION}" Publisher="richview" TargetPlatform="darwin-arm64"/>` }), /richview-vscode-linux-x64\.vsix: its target is darwin-arm64, not linux-x64/);
	refused((parts) => edit(parts, "win32-x64", "extension.vsixmanifest", { data: `<Identity Id="richview-vscode" Version="3.0.0" Publisher="richview" TargetPlatform="win32-x64"/>` }), /its version is 3\.0\.0, not 3\.1\.0/);
	refused((parts) => edit(parts, "darwin-arm64", "extension/package.json", { data: JSON.stringify({ version: "3.0.0", repository: { url: REPOSITORY } }) }), /package\.json says version 3\.0\.0/);
});

test("the programs of an extension are exactly its platform's editor and worker, and they can run", () => {
	refused((parts) => parts.get("linux-x64")!.push({ name: "extension/bin/richview", data: "the CLI", mode: 0o755 }), /bin\/ holds .*richview-editor.*richview-sql-worker/);
	refused((parts) => edit(parts, "win32-x64", "extension/bin/richview-editor.exe", { name: "extension/bin/richview-editor" }), /bin\/ holds .*not \[.*richview-editor\.exe/);
	refused((parts) => edit(parts, "linux-x64", "extension/bin/richview-editor", { mode: 0o644 }), /richview-editor is not executable \(mode 644\)/);
	refused((parts) => edit(parts, "darwin-arm64", "extension/bin/richview-editor", { data: "" }), /richview-editor is missing or empty/);
});

test("the worker in an extension is the one in the archive of its platform", () => {
	refused((parts, files) => files.archive("linux-x64", "another worker"), /richview-vscode-linux-x64\.vsix: its SQL worker is not the one in richview-x86_64-unknown-linux-gnu\.tar\.gz/);
	refused((parts, files) => files.archive("win32-x64", "another worker"), /richview-vscode-win32-x64\.vsix: its SQL worker is not the one in richview-x86_64-pc-windows-msvc\.tar\.gz/);
});

test("files that do not depend on the platform equal the staged checkout's and each other", () => {
	refused((parts) => edit(parts, "linux-x64", "extension/web/richview_runtime.js", { data: "other runtime" }), /richview-vscode-linux-x64\.vsix: extension\/web\/richview_runtime\.js differs from the staged checkout's/);
	refused((parts) => parts.get("darwin-arm64")!.push({ name: "extension/web/extra.js", data: "x" }), /extension\/web\/extra\.js is not in the staged checkout/);
	refused((parts) => edit(parts, "win32-x64", "extension/readme.md", { data: `Read more at ${REPOSITORY}/tree/dev/other` }), /richview-vscode-win32-x64\.vsix against richview-vscode-darwin-arm64\.vsix: extension\/readme\.md differs/);
	refused((parts) => parts.get("win32-x64")!.push({ name: "extension/changelog.md", data: "x" }), /extension\/changelog\.md is in only one of them/);
	refused((parts) => edit(parts, "darwin-arm64", "extension/dist/THIRD-PARTY-NOTICES.txt", { data: "no licence" }), /notices lack the licence text of the bundled minimatch/);
});

test("the list of content types may differ across platforms by the .exe entry of Windows, and by nothing else", () => {
	on(() => {}, (options) => assert.equal(checkVsix(options).length, 4));
	refused((parts) => edit(parts, "win32-x64", "[Content_Types].xml", { data: contentTypes(".exe").replace("</Types>", '<Default Extension=".dll" ContentType="application/octet-stream"/></Types>') }), /richview-vscode-win32-x64\.vsix against richview-vscode-darwin-arm64\.vsix: \[Content_Types\]\.xml differs/);
	refused((parts) => edit(parts, "linux-x64", "[Content_Types].xml", { data: contentTypes(".exe") }), /richview-vscode-linux-x64\.vsix against richview-vscode-darwin-arm64\.vsix: \[Content_Types\]\.xml differs/);
});

test("an extension links to the public repository and to no other, and its checksum file is its own", () => {
	const private_ = "https://github.com/richview-universe/richview-v3";
	refused((parts) => parts.forEach((list, target) => edit(parts, target, "extension/package.json", { data: JSON.stringify({ version: VERSION, repository: { url: private_ } }) })), /package\.json points at https:\/\/github\.com\/richview-universe\/richview-v3, not https:\/\/github\.com\/1vecera\/richview/);
	refused((parts) => edit(parts, "linux-x64", "extension/readme.md", { data: `See ${private_}` }), /extension\/readme\.md links to github\.com\/richview-universe\/richview-v3/);
	const made = world();
	try {
		writeFileSync(join(made.options.release, "richview-vscode-linux-x64.vsix.sha256"), `${"0".repeat(64)}  richview-vscode-linux-x64.vsix\n`);
		assert.throws(() => checkVsix(made.options), /its checksum file does not hold/);
		assert.equal(readFileSync(join(made.options.release, "richview-vscode-linux-x64.vsix")).length > 0, true);
	} finally { rmSync(made.dir, { recursive: true, force: true }); }
});
