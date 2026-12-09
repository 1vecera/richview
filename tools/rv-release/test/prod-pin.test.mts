// Host reason (ARC-03): the release kit's `pin_prod_build` (steps/lib.sh, called by 14-private-prod) run with the real lib.sh in a temporary home, so
// the kept build that private prod runs is pinned against the gate's rotation (tools/rv-gate/lib/target.mts) and a failed pin never fails the step.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { kitWorld, STEPS, type KitWorld } from "./kit-world.mts";

const needs = ["jq", "shasum"].filter((tool) => spawnSync("which", [tool]).status !== 0);
const skip = needs.length ? `needs ${needs.join(", ")}` : false;
const journal = (w: KitWorld) => readFileSync(join(w.here, "steps.tsv"), "utf8");

/** Source the kit's lib.sh the way a step does, call `pin_prod_build`, and report what the function itself returned. */
function pin(w: KitWorld) {
	const probe = join(w.home, "probe-pin.sh");
	writeFileSync(probe, `source "${join(STEPS, "lib.sh")}"\npin_prod_build\necho "returned=$?"\n`);
	return spawnSync("bash", [probe], { encoding: "utf8", env: w.env, stdio: ["ignore", "pipe", "pipe"], timeout: 120_000 });
}
const pinFile = (w: KitWorld) => join(w.home, "tmp/richview-rewrite/bin-release/.rv-pinned");

test("pin_prod_build writes the candidate's prod line, replaces the previous prod line and keeps the others", { skip }, (t) => {
	const w = kitWorld();
	t.after(() => rmSync(w.home, { recursive: true, force: true }));
	mkdirSync(join(w.home, "tmp/richview-rewrite/bin-release"), { recursive: true });
	writeFileSync(pinFile(w), `# by hand\n${"1".repeat(10)} prod v3.1.0 candidate/31\n${"2".repeat(10)} a build I compare against\n`);
	const done = pin(w);
	assert.equal(done.status, 0, done.stderr);
	assert.match(done.stdout, /returned=0/);
	assert.match(done.stdout, new RegExp(`^Pinned ${w.final.slice(0, 10)} prod v\\d+\\.\\d+\\.\\d+ candidate/\\d+`, "m"));
	const lines = readFileSync(pinFile(w), "utf8").trim().split("\n");
	assert.deepEqual(lines.slice(0, 2), ["# by hand", `${"2".repeat(10)} a build I compare against`]);
	assert.equal(lines.length, 3, "the earlier prod line is gone");
	assert.match(lines[2], new RegExp(`^${w.final.slice(0, 10)} prod v\\d+\\.\\d+\\.\\d+ candidate/\\d+$`));
	assert.match(journal(w), new RegExp(`^PROD_PIN\\t${w.final.slice(0, 10)}$`, "m"));
	assert.doesNotMatch(journal(w), /PROD_PIN_FAILED/);
});

test("a pin that cannot be written is reported and journaled and does not fail the step", { skip }, (t) => {
	const w = kitWorld();
	t.after(() => rmSync(w.home, { recursive: true, force: true }));
	mkdirSync(join(w.home, "tmp/richview-rewrite"), { recursive: true });
	writeFileSync(join(w.home, "tmp/richview-rewrite/bin-release"), "a file where the kept builds folder should be\n");
	const done = pin(w);
	assert.equal(done.status, 0, "prod has already moved: the step goes on");
	assert.match(done.stdout, /returned=0/);
	assert.match(done.stderr, new RegExp(`^WARNING: the kept build of prod ${w.final.slice(0, 10)} is not pinned`, "m"));
	assert.match(journal(w), /^PROD_PIN_FAILED\tEEXIST: file already exists, mkdir '[^']*bin-release'$/m, "the journal keeps the reason on one line, without a stack");
	assert.doesNotMatch(journal(w), /^PROD_PIN\t/m);
});

test("14-private-prod pins right after it has checked that prod moved, before anything that can fail", () => {
	const text = readFileSync(join(STEPS, "14-private-prod.sh"), "utf8");
	const at = (needle: string) => { const index = text.indexOf(needle); assert.ok(index > 0, `${needle} is in the step`); return index; };
	assert.ok(at("\ncheck_prod\n") < at("\npin_prod_build\n"), "the pin follows the check that private prod is the candidate");
	assert.ok(at("\npin_prod_build\n") < at("\njq -e"), "the pin does not wait for the receipt checks that follow");
	assert.ok(at("\npin_prod_build\n") < at("\nfinish"));
});
