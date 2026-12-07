// Host reason (ARC-03): exercise preparation and deployment against a disposable journal and fake kit.
import test from "node:test";
import assert from "node:assert/strict";
import { runRelease } from "../lib/run.mts";
import { harness } from "./harness.mts";

test("promotion overlaps the private Windows walk with native builds, checks before go and deploys once", {timeout: 3000}, async () => {
	const h = harness({go: false}), archive = Promise.withResolvers<void>(), site = Promise.withResolvers<void>(), native = Promise.withResolvers<void>(), windows = Promise.withResolvers<void>();
	const runner = {step: async (input: Parameters<typeof h.runner.step>[0]) => {
		if (input.step === "11-windows" && input.args[0] === "site") { windows.resolve(); await native.promise; }
		if (input.step === "16-macos") { native.resolve(); await windows.promise; }
		if (input.step === "49-archive") { archive.resolve(); await site.promise; }
		if (input.step === "40-dry-run") { site.resolve(); await archive.promise; }
		return h.runner.step(input);
	}};
	const options = { ...h, chosen: h.parts, runner };
	const prepared = await runRelease({...options, phase: "prepare"});
	assert.ok([...prepared.values()].every(s => s.done.checks));
	assert.deepEqual(h.journal.goEntries(), []);
	assert.ok(h.calls.every(c => !/:(deploy|closing):/.test(c)));
	assert.ok(h.calls.indexOf("windows:prepare:10-cut B") < h.calls.indexOf("windows:prepare:11-windows site"));
	h.journal.writeGo({at: new Date().toISOString(), words: "Release this reviewed candidate", parts: h.parts});
	h.calls.length = 0;
	await runRelease({...options, phase: "deploy"});
	assert.ok(h.calls.includes("prod:deploy:14-private-prod"));
	assert.ok(h.calls.every(c => /:(deploy|closing):/.test(c)));
});

test("deploy refuses an unprepared candidate before any step", async () => {
	const h = harness();
	await assert.rejects(runRelease({...h, chosen: h.parts, phase: "deploy"}), /prepar/i);
	assert.deepEqual(h.calls, []);
});
