// Host reason (ARC-03): the hosted mail window's two stops of release 39, run with the kit's real step files and the real journal helpers of lib.sh:
// 58b read the mailbox three seconds after 58a sent the reset mail and gave up on `found 0`, and nothing could resume the window after that stop.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";

const STEPS = new URL("../steps/", import.meta.url).pathname;
const LIB = readFileSync(join(STEPS, "lib.sh"), "utf8");
const SUBSTEPS = ["50a-pause-signup", "51-hosted-before", "52-outbox-plan", "53-outbox", "54-update-plan", "55-update", "56-smtp-plan", "57-smtp", "58a-send-reset", "58b-read-reset", "59-hold"];
const code = (text: string) => text.split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
/** The kit's journal helpers, taken from lib.sh itself so the tests run what the steps run. */
const HELPERS = ["die", "get", "save", "after", "finish", "attempt", "mark_attempt", "load_keys"].map((name) => {
	const line = LIB.split("\n").find((l) => l.startsWith(`${name}() `));
	assert.ok(line, `lib.sh defines ${name}`);
	return line;
}).join("\n");

/** A release folder with a journal, the real mail-prompt.sh and 58b, stand-ins for the other substeps that log themselves, and a stand-in `uv` that plays back a mailbox. */
function mailWorld() {
	const dir = mkdtempSync(join(tmpdir(), "rv-mail-")), here = join(dir, "record"), final = "a".repeat(40), bin = join(dir, "bin");
	for (const d of [here, bin]) mkdirSync(d, { recursive: true });
	for (const name of ["mail-prompt.sh", "58b-read-reset.sh"]) copyFileSync(join(STEPS, name), join(dir, name));
	writeFileSync(join(here, "steps.tsv"), `FINAL\t${final}\nRESET_SINCE\t2026-12-08T08:23:19Z\n`);
	writeFileSync(join(dir, "lib.sh"), [
		"set -euo pipefail", 'S=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)', `FINAL=${final}`, `HERE=${here}`, 'REC=$HERE/steps.tsv', 'STEP=$(basename "$0" .sh)', `OPS=${dir}`,
		HELPERS, "promoted_release() { true; }", "go_text() { echo go; }", 'run() { "$@"; }',
	].join("\n"));
	for (const name of SUBSTEPS.filter((n) => n !== "58b-read-reset")) {
		const marker = { "50a-pause-signup": "pause-signup", "53-outbox": "outbox", "55-update": "update", "57-smtp": "smtp", "58a-send-reset": "reset" }[name];
		writeFileSync(join(dir, `${name}.sh`), `#!/usr/bin/env bash\nset -euo pipefail\nsource "$(dirname "\${BASH_SOURCE[0]}")/lib.sh"\necho "$STEP" >> "$HERE/calls.log"\n${marker ? `mark_attempt ${marker}\n[[ \${DIE_INSIDE:-} != "$STEP" ]] || exit 1\n` : ""}[[ \${DIE_BEFORE:-} != "$STEP" ]] || exit 1\nfinish\n`);
	}
	// The mailbox: one reader output per call, the last repeated; the calls are counted.
	const uv = `#!/bin/bash\nn=$(( $(cat "${dir}/reads" 2>/dev/null || echo 0) + 1 )); echo "$n" > "${dir}/reads"\nfile="${dir}/mail-$n"; [ -f "$file" ] || file=$(ls "${dir}"/mail-* | sort -t- -k2 -n | tail -1)\ncat "$file"\n[ ! -f "${dir}/reader-fails" ]\n`;
	writeFileSync(join(bin, "uv"), uv);
	chmodSync(join(bin, "uv"), 0o755);
	const mail = (n: number, text: string) => writeFileSync(join(dir, `mail-${n}`), text);
	const env = { ...process.env, PATH: `${bin}:${process.env.PATH}`, RICHVIEW_SMTP_PASSWORD: "x".repeat(24), RV_RELEASE_RESET_ADDRESS: "reset@example.test" };
	const run = (script: string, extra: Record<string, string> = {}) => spawnSync("bash", [join(dir, script)], { encoding: "utf8", env: { ...env, ...extra }, timeout: 60_000 });
	const lines = (file: string) => (existsSync(join(here, file)) ? readFileSync(join(here, file), "utf8").trim().split("\n") : []);
	const keys = () => readFileSync(join(here, "steps.tsv"), "utf8");
	const reads = () => Number(existsSync(join(dir, "reads")) ? readFileSync(join(dir, "reads"), "utf8") : 0);
	return { dir, here, mail, run, lines, keys, reads, save: (line: string) => writeFileSync(join(here, "steps.tsv"), `${keys()}${line}\n`), marker: (name: string) => writeFileSync(join(here, `attempt-${name}`), "2026-12-08T08:23:19Z\n") };
}
const NONE = "found 0\n";
const DELIVERED = (dmarc = "pass") => `found 1\n=== Reset your RichView password | received 2026-12-08T08:23:30Z | folder Junk Email | read False | to <daniel>@outlook.com\nAuthentication-Results: mx.microsoft.com 1; spf=pass smtp.mailfrom=cf-bounce.richview.ai; dkim=pass header.d=richview.ai; dmarc=${dmarc} header.from=richview.ai\nfrom: RichView <accounts@richview.ai>\n`;
const FAST = { RV_MAIL_WAIT: "2", RV_MAIL_POLL: "0.05" };

test("58b reads again until the reset mail has been delivered, then makes the same checks", () => {
	const w = mailWorld();
	w.save("ok-58a-send-reset\tyes");
	w.mail(1, NONE); w.mail(2, NONE); w.mail(3, DELIVERED());
	const done = w.run("58b-read-reset.sh", FAST);
	assert.equal(done.status, 0, done.stderr);
	assert.equal(w.reads(), 3, "two empty reads, then the mail");
	assert.match(w.keys(), /^ok-58b-read-reset\tyes$/m);
	assert.match(readFileSync(join(w.here, "reset-headers.txt"), "utf8"), /^found 1$/m, "the headers file holds the read that found the mail");
});

test("58b still refuses a mail that fails an authentication check, a second mail and a reader that fails, without waiting for them", () => {
	type World = ReturnType<typeof mailWorld>;
	for (const [label, setup] of [
		["dmarc fails", (w: World) => w.mail(1, DELIVERED("fail"))],
		["two mails", (w: World) => w.mail(1, DELIVERED().replace("found 1", "found 2"))],
		["the reader fails", (w: World) => { w.mail(1, NONE); writeFileSync(join(w.dir, "reader-fails"), ""); }],
	] as const) {
		const w = mailWorld();
		w.save("ok-58a-send-reset\tyes");
		setup(w);
		const result = w.run("58b-read-reset.sh", FAST);
		assert.notEqual(result.status, 0, label);
		assert.equal(w.reads(), 1, `${label}: one read, no waiting`);
		assert.doesNotMatch(w.keys(), /ok-58b/, label);
	}
});

test("58b waits a bounded time for a mail that never comes, and then fails on found 0 as before", () => {
	const w = mailWorld();
	w.save("ok-58a-send-reset\tyes");
	w.mail(1, NONE);
	const started = Date.now();
	const result = w.run("58b-read-reset.sh", { RV_MAIL_WAIT: "2", RV_MAIL_POLL: "0.1" });
	assert.notEqual(result.status, 0);
	// Bash counts whole seconds, so two seconds of limit are at least one real second; how many reads fit in them depends on the load of the machine, which the arrival test above does not.
	assert.ok(w.reads() >= 1 && w.reads() < 40, `it read, and not endlessly (${w.reads()})`);
	assert.ok(Date.now() - started >= 1000, "it waited for the limit");
	assert.ok(Date.now() - started < 20_000, "and stopped");
	assert.doesNotMatch(w.keys(), /ok-58b/, "and the step is not done");
	assert.equal(w.run("58b-read-reset.sh", { RV_MAIL_WAIT: "soon" }).status !== 0, true, "a limit that is not a number is refused");
});

test("58b waits five minutes at most, reading every ten seconds, unless told otherwise", () => {
	const text = code(readFileSync(join(STEPS, "58b-read-reset.sh"), "utf8"));
	assert.match(text, /limit=\$\{RV_MAIL_WAIT:-300\}; poll=\$\{RV_MAIL_POLL:-10\}/);
});

test("the mail window runs every substep, in order, when the journal holds none of them", () => {
	const w = mailWorld();
	w.mail(1, DELIVERED());
	const done = w.run("mail-prompt.sh", FAST);
	assert.equal(done.status, 0, done.stderr);
	assert.deepEqual(w.lines("calls.log"), SUBSTEPS.filter((name) => name !== "58b-read-reset"), "every stand-in ran, in order; 58b is the real step and read the mailbox once");
	assert.equal(w.reads(), 1);
	for (const name of SUBSTEPS) assert.match(w.keys(), new RegExp(`^ok-${name}\\tyes$`, "m"), `${name} ran and is in the journal`);
	assert.doesNotMatch(done.stdout, /Skipping/);
});

test("a retry after a stop at 58b continues at 58b and runs nothing before it", () => {
	const w = mailWorld();
	w.mail(1, NONE); w.mail(2, DELIVERED());
	// Release 39's stop: with no waiting 58b reads once, finds 0 and fails; the mail is delivered a few seconds later.
	const first = w.run("mail-prompt.sh", { RV_MAIL_WAIT: "0" });
	assert.notEqual(first.status, 0);
	assert.match(w.keys(), /^ok-58a-send-reset\tyes$/m);
	assert.doesNotMatch(w.keys(), /ok-58b/);
	const calls = w.lines("calls.log").length;
	const retry = w.run("mail-prompt.sh", FAST);
	assert.equal(retry.status, 0, retry.stderr);
	assert.deepEqual(w.lines("calls.log").slice(calls), ["59-hold"], "58b is the real step; only 59 is a stand-in that logs itself");
	assert.equal(w.reads(), 2, "58b read the mailbox again");
	for (const name of SUBSTEPS.slice(0, 9)) assert.match(retry.stdout, new RegExp(`Skipping ${name}: the journal holds ok-${name}`));
	assert.match(w.keys(), /^ok-58b-read-reset\tyes$/m);
	assert.match(w.keys(), /^ok-59-hold\tyes$/m);
});

test("a retry stops, and runs nothing, when the stop was inside a substep that changes the host", () => {
	for (const inside of ["50a-pause-signup", "53-outbox", "55-update", "57-smtp", "58a-send-reset"]) {
		const w = mailWorld();
		w.mail(1, DELIVERED());
		const first = w.run("mail-prompt.sh", { ...FAST, DIE_INSIDE: inside });
		assert.notEqual(first.status, 0, inside);
		const calls = w.lines("calls.log").length;
		const retry = w.run("mail-prompt.sh", FAST);
		assert.notEqual(retry.status, 0, `${inside}: refused`);
		assert.match(retry.stderr, new RegExp(`stopped inside ${inside}: attempt-[a-z-]+ is recorded and ok-${inside} is not`), inside);
		assert.equal(w.lines("calls.log").length, calls, `${inside}: nothing ran again`);
	}
});

test("a retry refuses a journal that holds a later substep without the one before it, and does nothing when everything is done", () => {
	const w = mailWorld();
	w.save("ok-50a-pause-signup\tyes"); w.save("ok-52-outbox-plan\tyes");
	const refused = w.run("mail-prompt.sh", FAST);
	assert.notEqual(refused.status, 0);
	assert.match(refused.stderr, /holds ok-52-outbox-plan but not ok-51-hosted-before/);
	assert.deepEqual(w.lines("calls.log"), []);
	const done = mailWorld();
	for (const name of SUBSTEPS) { done.save(`ok-${name}\tyes`); }
	for (const marker of ["pause-signup", "outbox", "update", "smtp", "reset"]) done.marker(marker);
	const nothing = done.run("mail-prompt.sh", FAST);
	assert.equal(nothing.status, 0, nothing.stderr);
	assert.match(nothing.stdout, /Every substep of the mail window is already done/);
	assert.deepEqual(done.lines("calls.log"), []);
});

test("the markers mail-prompt.sh refuses a retry for are the ones the real substeps take, and no other substep takes one", () => {
	const table = new Map([...code(readFileSync(join(STEPS, "mail-prompt.sh"), "utf8")).matchAll(/([0-9a-z-]+)\) echo ([a-z-]+);;/g)].map((m) => [m[1], m[2]]));
	const taken = new Map<string, string>();
	for (const name of SUBSTEPS) {
		const found = [...code(readFileSync(join(STEPS, `${name}.sh`), "utf8")).matchAll(/(?:^|[;&]\s*|\s)(?:mark_)?attempt ([a-z][a-z-]*)/gm)].map((m) => m[1]);
		if (found.length) taken.set(name, found.join(","));
	}
	assert.deepEqual(Object.fromEntries(table), Object.fromEntries(taken));
	assert.equal(table.size, 5);
	assert.ok(readdirSync(STEPS).includes("mail-prompt.sh"));
});
