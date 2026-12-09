// Host reason (ARC-03): real independent readers exercise retained-build lifetime and immutable identity.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { keepReleaseBuild, leaseReleaseBuild, pinProdBuild } from "../lib/target.mts";

const commits = "abcdef".split("").map(letter => letter.repeat(40));
function fixture(t: test.TestContext, keep = 1) {
	const root = mkdtempSync(join(tmpdir(), "rv-kept-lease-"));
	t.after(() => rmSync(root, { recursive: true, force: true }));
	const options = { dir: join(root, "kept"), target: join(root, "target"), cwd: join(root, "checkout"), keep };
	mkdirSync(join(options.target, "release"), { recursive: true });
	mkdirSync(join(options.cwd, "dist/web"), { recursive: true });
	let order = 0;
	const keepBuild = (commit: string) => {
		writeFileSync(join(options.target, "release/richview"), commit);
		writeFileSync(join(options.target, "release/richview-build-manifest.json"), JSON.stringify({ inputs: { commit } }));
		writeFileSync(join(options.cwd, "dist/web/index.html"), `<p>${commit}</p>`);
		const folder = keepReleaseBuild({ ...options, commit });
		const at = new Date(1_700_000_000_000 + ++order * 1000);
		utimesSync(folder, at, at);
		return folder;
	};
	return { ...options, keep: keepBuild };
}

async function reader(t: test.TestContext, dir: string, commit: string) {
	const module = new URL("../lib/target.mts", import.meta.url).href;
	const source = `import {leaseReleaseBuild} from ${JSON.stringify(module)};
import {readFileSync,writeFileSync} from 'node:fs';
const lease=leaseReleaseBuild({dir:process.argv[1],commit:process.argv[2]});
process.on('message',message=>{
 if(message==='read')process.send({bytes:readFileSync(lease.folder+'/richview','utf8')});
 if(message==='release'){lease.release();lease.release();process.send({released:true});}
 if(message==='guard'){writeFileSync(process.argv[1]+'/.rv-kept-build.lock',process.pid+'\\n',{flag:'wx'});process.send({guarded:true});}
});
process.send({folder:lease.folder});`;
	const child = spawn(process.execPath, ["--input-type=module", "-e", source, dir, commit], { stdio: ["ignore", "ignore", "pipe", "ipc"] });
	let stderr = "";
	assert.ok(child.stderr);
	child.stderr.on("data", bytes => { stderr += bytes; });
	const ended = once(child, "exit");
	const receive = () => Promise.race([once(child, "message").then(([message]) => message), ended.then(() => { throw new Error(`Lease reader exited: ${stderr}`); })]);
	t.after(async () => { if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL"); await ended; });
	const first = await receive(), pid = child.pid;
	assert.ok(pid);
	return { child, pid, folder: first.folder, async send(message: string|number|bigint|boolean|object) { const reply = receive(); child.send(message); return reply; }, async stop() { child.kill("SIGKILL"); await ended; } };
}

test("independent live readers survive pruning and replacement; only the last exited owner permits cleanup", async t => {
	const f = fixture(t), folder = f.keep(commits[0]);
	const one = await reader(t, f.dir, commits[0]), two = await reader(t, f.dir, commits[0]);
	f.keep(commits[1]); f.keep(commits[2]);
	assert.ok(existsSync(join(folder, "richview")), "pruning deleted a live reader's bundle");
	assert.equal(readFileSync(join(folder, "richview"), "utf8"), commits[0], "pruning must preserve the actual live reader's bytes");
	assert.equal((await one.send("read")).bytes, commits[0]);
	assert.equal((await two.send("read")).bytes, commits[0]);
	assert.throws(() => f.keep(commits[0]), /Cannot replace a live leased build/);
	assert.equal(readFileSync(join(folder, "richview"), "utf8"), commits[0]);
	assert.deepEqual(await one.send("release"), { released: true });
	f.keep(commits[3]);
	assert.equal((await two.send("read")).bytes, commits[0], "one reader releasing cannot release the other");
	await two.stop();
	assert.throws(() => process.kill(two.pid, 0), { code: "ESRCH" });
	f.keep(commits[4]);
	assert.equal(existsSync(folder), false, "an abandoned lease is reclaimed after its real owner exits");
	assert.ok(existsSync(join(f.dir, commits[4].slice(0, 10), "richview")));
});

test("lease admission binds the full commit and release detects manifest replacement", t => {
	const f = fixture(t), folder = f.keep(commits[0]);
	assert.throws(() => leaseReleaseBuild({ dir: f.dir, commit: commits[0].slice(0, 10) }), /full commit/);
	const collision = commits[0].slice(0, 10) + commits[1].slice(10);
	assert.throws(() => leaseReleaseBuild({ dir: f.dir, commit: collision }), /expected full commit/);
	const lease = leaseReleaseBuild({ dir: f.dir, commit: commits[0] });
	writeFileSync(join(folder, "build-manifest.json"), JSON.stringify({ inputs: { commit: commits[0] }, changed: true }));
	assert.throws(() => f.keep(commits[1]), /live leased build changed identity/);
	assert.equal(existsSync(join(f.dir, commits[1].slice(0, 10))), false, "a broken binding must fail before touching another build");
	assert.throws(lease.release, /leased build changed identity/);
	lease.release();
});

test("corrupt lease metadata refuses retention, while a confirmed different process start cannot pin a bundle", t => {
	const f = fixture(t), folder = f.keep(commits[0]);
	leaseReleaseBuild({ dir: f.dir, commit: commits[0] });
	const leases = join(f.dir, ".rv-build-leases", commits[0].slice(0, 10));
	const recorded = readdirSync(leases).find(name => name.endsWith(".json"));
	assert.ok(recorded);
	const file = join(leases, recorded);
	const record = JSON.parse(readFileSync(file, "utf8"));
	writeFileSync(file, "{");
	assert.throws(() => f.keep(commits[1]), SyntaxError);
	assert.equal(readFileSync(join(folder, "richview"), "utf8"), commits[0]);
	writeFileSync(file, JSON.stringify({ ...record, started: "a different kernel process start" }));
	f.keep(commits[1]);
	assert.equal(existsSync(folder), false, "PID reuse must not inherit the prior process's lease");
});

test("a displaced release cannot remove an identically named replacement lease", t => {
	const f = fixture(t); f.keep(commits[0]);
	const lease = leaseReleaseBuild({ dir: f.dir, commit: commits[0] });
	const leases = join(f.dir, ".rv-build-leases", commits[0].slice(0, 10));
	const recorded = readdirSync(leases).find(name => name.endsWith(".json"));
	assert.ok(recorded);
	const file = join(leases, recorded);
	const bytes = readFileSync(file);
	writeFileSync(file + ".replacement", bytes);
	renameSync(file + ".replacement", file);
	assert.throws(lease.release, /refusing to remove its replacement/);
	assert.deepEqual(readFileSync(file), bytes);
});

test("an unavailable process-start lookup preserves existing readers and refuses a new lease", t => {
	const f = fixture(t), folder = f.keep(commits[0]);
	const lease = leaseReleaseBuild({ dir: f.dir, commit: commits[0] });
	const bin = join(f.dir, "unavailable-ps"); mkdirSync(bin);
	writeFileSync(join(bin, "ps"), "#!/bin/sh\nexit 1\n"); chmodSync(join(bin, "ps"), 0o755);
	const before = process.env.PATH;
	try {
		process.env.PATH = bin;
		f.keep(commits[1]);
		assert.ok(existsSync(join(folder, "richview")), "an unavailable owner lookup must preserve the live reader");
		assert.equal(readFileSync(join(folder, "richview"), "utf8"), commits[0]);
		assert.throws(() => leaseReleaseBuild({ dir: f.dir, commit: commits[1] }), /Cannot identify.*lease owner/);
	} finally { process.env.PATH = before; }
	lease.release();
});

test("a live mutation guard refuses both lease and prune without effects, then a dead owner is reclaimed", async t => {
	const f = fixture(t), folder = f.keep(commits[0]);
	const owner = await reader(t, f.dir, commits[0]);
	assert.deepEqual(await owner.send("guard"), { guarded: true });
	assert.throws(() => f.keep(commits[1]), /retention is busy/);
	assert.throws(() => leaseReleaseBuild({ dir: f.dir, commit: commits[0] }), /retention is busy/);
	assert.equal(existsSync(join(f.dir, commits[1].slice(0, 10))), false);
	assert.equal(readFileSync(join(folder, "richview"), "utf8"), commits[0]);
	await owner.stop();
	assert.throws(() => process.kill(owner.pid, 0), { code: "ESRCH" });
	f.keep(commits[1]);
	assert.equal(existsSync(folder), false);
	assert.ok(existsSync(join(f.dir, commits[1].slice(0, 10), "richview")));
});

// The build prod runs was rotated out once, when two newer single-binary keeps pushed it past the limit.
const pin = (dir: string, text: string) => { mkdirSync(dir, { recursive: true }); writeFileSync(join(dir, ".rv-pinned"), text); };
const prefix = (commit: string) => commit.slice(0, 10);

test("a pinned build survives newer keeps past the limit, and unpinned builds still rotate", t => {
	const f = fixture(t), kept = f.keep(commits[0]);
	pin(f.dir, `${prefix(commits[0])} the released build\n`);
	const [b, c, d] = [1, 2, 3].map(index => f.keep(commits[index]));
	assert.ok(existsSync(join(kept, "richview")), "the pinned build outlived three newer keeps at a limit of one");
	assert.equal(existsSync(b) || existsSync(c), false, "unpinned builds still rotate down to the limit");
	assert.ok(existsSync(d));
	rmSync(join(f.dir, ".rv-pinned"));
	const e = f.keep(commits[4]);
	assert.equal(existsSync(kept), false, "without its pin the old build rotates out like any other");
	assert.ok(existsSync(e));
});

test("a pinned build does not take one of the places the limit gives to unpinned builds", t => {
	const f = fixture(t, 2), older = f.keep(commits[1]);
	pin(f.dir, `${prefix(commits[0])}\n`);
	const pinned = f.keep(commits[0]), newest = f.keep(commits[2]);
	assert.ok(existsSync(pinned) && existsSync(older) && existsSync(newest), "two unpinned builds and the pinned one are kept");
});

test("the build origin/prod names survives without a pin file", t => {
	const f = fixture(t), git = (...args: string[]) => execFileSync("git", ["-c", "user.name=Test", "-c", "user.email=test@example.test", ...args], { cwd: f.cwd, encoding: "utf8", env: { ...process.env, GIT_CONFIG_GLOBAL: "/dev/null", GIT_CONFIG_SYSTEM: "/dev/null" } }).trim();
	git("init", "-q"); git("commit", "-q", "--allow-empty", "-m", "prod");
	const released = git("rev-parse", "HEAD");
	const kept = f.keep(released);
	git("update-ref", "refs/remotes/origin/prod", released);
	const [b, c] = [1, 2].map(index => f.keep(commits[index]));
	assert.equal(existsSync(join(f.dir, ".rv-pinned")), false, "no pin file was written");
	assert.ok(existsSync(join(kept, "richview")), "the build prod runs outlived two newer keeps at a limit of one");
	assert.equal(existsSync(b), false);
	assert.ok(existsSync(c));
});

test("a malformed pin line pins nothing, and a good line beside it still does", t => {
	const f = fixture(t), kept = f.keep(commits[0]), bad = prefix(commits[1]);
	pin(f.dir, [prefix(commits[0]) + "\tthe released build, then a note", bad.slice(0, 9), bad.toUpperCase(), commits[1], `# ${bad}`, `x${bad}`, `${bad}${bad.slice(0, 2)}`, "", "  "].join("\r\n"));
	const unpinned = f.keep(commits[1]);
	f.keep(commits[2]);
	assert.equal(existsSync(unpinned), false, "no malformed line protected the build it names");
	assert.ok(existsSync(join(kept, "richview")), "the valid line still protected its build");
});

test("a pin file that cannot be read stops the rotation before it changes anything", t => {
	const f = fixture(t), kept = f.keep(commits[0]);
	mkdirSync(join(f.dir, ".rv-pinned"));
	assert.throws(() => f.keep(commits[1]), /Cannot read the kept-build pin file.*nothing was changed/);
	assert.ok(existsSync(join(kept, "richview")), "the existing build is untouched");
	assert.equal(existsSync(join(f.dir, prefix(commits[1]))), false, "the new build was not started");
});

test("pinProdBuild replaces its own earlier line, keeps every other line, and the rotation honours what it wrote", t => {
	const f = fixture(t), first = f.keep(commits[0]);
	pin(f.dir, `# kept by hand\n${prefix(commits[5])} a build I compare against\n`);
	assert.deepEqual(pinProdBuild({ dir: f.dir, commit: commits[0], note: "v3.2.2\tcandidate/39\nrelease" }), { line: `${prefix(commits[0])} prod v3.2.2 candidate/39 release`, kept: true }, "a note stays on one line");
	const file = join(f.dir, ".rv-pinned");
	assert.equal(readFileSync(file, "utf8"), `# kept by hand\n${prefix(commits[5])} a build I compare against\n${prefix(commits[0])} prod v3.2.2 candidate/39 release\n`);
	pinProdBuild({ dir: f.dir, commit: commits[0], note: "v3.2.2 candidate/39 release" });
	assert.equal(readFileSync(file, "utf8").split("\n").filter(line => line.includes(" prod ")).length, 1, "the same call twice leaves one line");
	f.keep(commits[1]); f.keep(commits[2]);
	assert.ok(existsSync(join(first, "richview")), "the build the pin file names outlived two newer keeps");
	assert.deepEqual(pinProdBuild({ dir: f.dir, commit: commits[2], note: "v3.3.0" }), { line: `${prefix(commits[2])} prod v3.3.0`, kept: true });
	assert.equal(readFileSync(file, "utf8"), `# kept by hand\n${prefix(commits[5])} a build I compare against\n${prefix(commits[2])} prod v3.3.0\n`, "the earlier prod line is replaced, the others stay");
	f.keep(commits[3]);
	assert.equal(existsSync(first), false, "the build prod no longer runs rotates out again");
	assert.equal(pinProdBuild({ dir: f.dir, commit: "9".repeat(40) }).kept, false, "a pin for a commit with no kept build says so");
	assert.throws(() => pinProdBuild({ dir: f.dir, commit: prefix(commits[0]) }), /full commit/);
});

test("pinProdBuild creates the pin file and the folder, and refuses while another process holds the retention guard", async t => {
	const f = fixture(t), kept = f.keep(commits[0]);
	rmSync(f.dir, { recursive: true });
	assert.equal(pinProdBuild({ dir: f.dir, commit: commits[0] }).line, `${prefix(commits[0])} prod`);
	assert.equal(readFileSync(join(f.dir, ".rv-pinned"), "utf8"), `${prefix(commits[0])} prod\n`);
	assert.equal(existsSync(kept), false);
	f.keep(commits[0]);
	const owner = await reader(t, f.dir, commits[0]);
	assert.deepEqual(await owner.send("guard"), { guarded: true });
	assert.throws(() => pinProdBuild({ dir: f.dir, commit: commits[1] }), /retention is busy/);
	assert.equal(readFileSync(join(f.dir, ".rv-pinned"), "utf8"), `${prefix(commits[0])} prod\n`, "a refused pin changes nothing");
});
