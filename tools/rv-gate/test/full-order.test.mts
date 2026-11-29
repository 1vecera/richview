// Host reason (ARC-03): exercise full admission order with retained and removed failures.
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { latestFullOnLine } from "../lib/affected-history.mts";
import { planFullRun, fullOrderLines } from "../lib/full-order.mts";
import { fullSchedule, runFullSteps } from "../lib/full.mts";
import { NO_WEIGHTS } from "../lib/weights.mts";
import type { GateStep } from "../lib/steps.mts";
import type { StoredReceipt } from "../lib/store.mts";

const command = (...args: string[]) => ({ cmd: "node", args });
const step = (id: string, options: Partial<GateStep> = {}): GateStep => ({
	id, tier: "full", title: id, cards: [], run: [command(id)], ...options,
});
const browser = step("chromium", { parallel: 4, run: [
	command("verify-browser.ts"),
	command("verify-readout.ts", "--styles=air"),
	command("verify-readout.ts", "--styles=sleek", "--out", "{run}/readout"),
	command("verify-docs.ts"),
] });
const steps = [
	step("pins"), step("build"), step("host"), browser,
	step("perf", { alone: true }), step("journeys"), step("exports"),
	step("vscode", { parallel: 1, after: ["exports"] }), step("smoke"),
];
const previous: StoredReceipt = {
	id: "full-20261128T090531Z-62ac0b687d", kind: "full", result: "fail",
	commit: "a".repeat(40), tree: "tree", at: "2026-11-28T11:15:56Z",
	steps: [
		{ id: "chromium", status: "fail", details: { commands: [
			{ command: "node verify-browser.ts", status: "pass" },
			{ command: "node verify-readout.ts --styles=old", status: "fail" },
			{ command: "node verify-readout.ts --styles=sleek --out /machine/gate folder/" +
				"full-20261128T090531Z-62ac0b687d/readout", status: "fail" },
			{ command: "node verify-docs.ts", status: "pass", flaky: true },
		] } },
		{ id: "exports", status: "fail" },
		{ id: "removed-step", status: "fail" },
	],
};

test("previous failures go first between the serial build and quiet barriers", async () => {
	const plan = planFullRun(steps, previous);
	const admitted: string[] = [];
	const results = await runFullSteps(steps, async item => {
		admitted.push(item.id);
		return { status: item.id === "chromium" ? "fail" : "pass" };
	}, 1, NO_WEIGHTS, { schedule: plan.schedule });

	assert.deepEqual(admitted, ["pins", "build", "chromium", "host", "perf", "exports", "journeys", "vscode", "smoke"]);
	assert.deepEqual(admitted, plan.order.stepGroups.flat());
	assert.deepEqual(results.map(item => item.id), steps.map(item => item.id));
	assert.deepEqual(results.filter(item => item.status === "fail").map(item => item.id), ["chromium"]);
	assert.deepEqual(plan.order.commands.chromium.map(item => item.index), [2, 0, 1, 3]);
	assert.match(fullOrderLines(plan.order).join("\n"), /previous full full-20261128T090531Z-62ac0b687d/);
	assert.match(fullOrderLines(plan.order).join("\n"), /chromium runs previous failures first: node verify-readout.ts --styles=sleek/);
});

test("no previous receipt keeps the current serial and weighted parallel orders", () => {
	const weights = { steps: new Map([["host", 5], ["chromium", 10]]),
		commands: new Map([["chromium", [10, 20, 30, 40]]]) };
	const serial = planFullRun(steps);
	assert.deepEqual(serial.order.stepGroups.flat(), steps.map(item => item.id));
	assert.deepEqual(serial.order.commands.chromium.map(item => item.index), [0, 1, 2, 3]);
	assert.equal(serial.order.previousFull, null);
	const parallel = planFullRun(steps, undefined, 3, weights);
	assert.deepEqual(parallel.schedule, fullSchedule(steps, 3, weights));
	assert.deepEqual(parallel.order.commands.chromium.map(item => item.index), [3, 2, 1, 0]);
});

test("a removed command leaves current commands and sequential producers in order", () => {
	const producer = step("publish", { run: [command("build"), command("test")] });
	const plan = planFullRun([steps[1], browser, producer], { ...previous, steps: [
		{ id: "chromium", status: "fail", details: { commands: [{ command: "node verify-readout.ts --styles=old", status: "fail" }] } },
		{ id: "publish", status: "fail", details: { commands: [{ command: "node test", status: "fail" }] } },
	] });
	assert.deepEqual(plan.order.commands.chromium.map(item => item.index), [0, 1, 2, 3]);
	assert.deepEqual(plan.order.commands.publish.map(item => item.index), [0, 1]);
	assert.deepEqual(plan.order.prioritizedCommands, {});
});

test("parallel work keeps the quiet turn last and admits artifact consumers after their producer", async () => {
	const consumer = step("consumer", { after: ["host"], fn: "consumer", run: undefined });
	const checks = [...steps.slice(0, 7), consumer, ...steps.slice(7)];
	const failures: StoredReceipt = { ...previous, steps: [...previous.steps!, { id: "consumer", status: "fail" }] };
	const plan = planFullRun(checks, failures, 2);
	assert.deepEqual(plan.order.stepGroups.slice(0, 2), [["pins"], ["build"]]);
	assert.deepEqual(plan.order.stepGroups[2].slice(0, 2), ["chromium", "exports"]);
	assert.deepEqual(plan.order.stepGroups.at(-1), ["perf"]);
	const started: string[] = [], finished = new Set<string>();
	await runFullSteps(checks, async item => {
		if (item.id === "consumer") assert.ok(finished.has("host"));
		if (item.id === "perf") assert.equal(finished.size, checks.length - 1);
		started.push(item.id);
		await new Promise(resolve => setImmediate(resolve));
		finished.add(item.id);
		return { status: "pass" };
	}, 2, NO_WEIGHTS, { schedule: plan.schedule });
	assert.deepEqual(started.slice(0, 4), ["pins", "build", "chromium", "exports"]);
	assert.equal(started.length, checks.length);
});

test("select the newest completed full on the head's ancestry, including a pass", t => {
	const dir = mkdtempSync(join(tmpdir(), "full-order-"));
	t.after(() => rmSync(dir, { recursive: true, force: true }));
	const put = (stamp: string, digit: string, result: string) => {
		const receipt = { ...previous, id: `full-${stamp}Z-${digit.repeat(10)}`, commit: digit.repeat(40), result };
		writeFileSync(join(dir, receipt.id + ".json"), JSON.stringify(receipt));
		return receipt;
	};
	put("20261128T090531", "a", "fail");
	const passing = put("20261128T100531", "b", "pass");
	put("20261128T110531", "c", "fail");
	writeFileSync(join(dir, "full-20261128T120531Z-dddddddddd.json"), "{");
	assert.equal(latestFullOnLine(sha => sha.startsWith("a") || sha.startsWith("b"), dir)?.id, passing.id);
	assert.equal(latestFullOnLine(() => false, dir), undefined);
});
