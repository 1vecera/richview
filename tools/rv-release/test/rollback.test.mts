// Host reason (ARC-03): the automatic rollback of richview.ai (DEL-48) run as the orchestrator runs it, against a stand-in Wrangler and a stand-in curl:
// release 39's rollback stopped at its first step with `R: unbound variable`, so the pre-authorized rollback had never run (the kit's tests used a runner that executed nothing).
import assert from "node:assert/strict";
import { EventEmitter } from "node:events";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";
import { loadDescriptor } from "../lib/descriptor.mts";
import { kitRunner, observedWorker } from "../lib/kit.mts";
import { runRelease } from "../lib/run.mts";
import { harness } from "./harness.mts";
import { IDS, kitWorld, STEPS, type KitWorld } from "./kit-world.mts";

const needs = ["jq", "shasum"].filter((tool) => spawnSync("which", [tool]).status !== 0);
const skip = needs.length ? `needs ${needs.join(", ")}` : false;
const worker = (w: KitWorld) => readFileSync(join(w.here, "steps.tsv"), "utf8");
const calls = (w: KitWorld, file: string) => (existsSync(join(w.state, file)) ? readFileSync(join(w.state, file), "utf8").trim().split("\n") : []);

test("recover-worker-history reads the receipt from the journal and proves the new Worker's history", { skip }, () => {
	const w = kitWorld();
	const done = w.step("recover-worker-history");
	assert.equal(done.status, 0, done.stderr);
	assert.match(done.stdout, new RegExp(`Proven recovery from ${IDS.next} to ${IDS.prior}`));
	assert.equal(JSON.parse(readFileSync(join(w.here, "worker-history-observed.json"), "utf8")).from, IDS.next);
	assert.match(worker(w), /^ok-recover-worker-history\tyes$/m);
	assert.equal(observedWorker(w.here), IDS.next, "the orchestrator reads the version to restore from what the step recorded");
	assert.deepEqual(calls(w, "rollback-args"), [], "inspecting changes nothing");
});

test("90-rollback restores the previous Worker when the orchestrator runs it, and still asks a person for a terminal when one runs it by hand", { skip }, () => {
	const w = kitWorld();
	assert.equal(w.step("recover-worker-history").status, 0);
	const byHand = w.step("90-rollback", [IDS.next]);
	assert.notEqual(byHand.status, 0);
	assert.match(byHand.stderr, /needs an attended terminal/);
	assert.deepEqual(calls(w, "rollback-args"), [], "nothing was rolled back by the refusal");
	const automatic = w.step("90-rollback", [IDS.next], { RV_RELEASE_AUTOMATIC_ROLLBACK: "yes" });
	assert.equal(automatic.status, 0, automatic.stderr);
	const [args] = calls(w, "rollback-args");
	assert.match(args, new RegExp(`^rollback ${IDS.prior} --config \\S+/site-deploy-33/wrangler.toml --message Restore reviewed Worker ${IDS.prior} --yes$`), "Wrangler is asked for the previous version and told not to prompt");
	assert.equal(JSON.parse(readFileSync(join(w.here, "worker-restored.json"), "utf8")).restored, IDS.restoreDeployment);
	assert.equal(calls(w, "curl-calls").length, 1, "the restored home page was read once from the live site");
	assert.match(worker(w), /^ok-90-rollback\tyes$/m);
});

test("a failing live check rolls richview.ai back through the kit's own steps, run as the orchestrator runs them", { skip }, async () => {
	const w = kitWorld(), desc = { ...loadDescriptor(w.descriptor), preparation: "promoted-full" as const };
	const h = harness({ failing: ["42-verify"], chosen: ["windows", "prod", "site"], world: { desc, repo: w.repo } });
	// The kit's runner, with the shell steps run directly instead of through `steps/run` (which is BSD-only) and with no terminal, as in a promoted release.
	const spawn = ((_program: string, argv: string[], options: { env: NodeJS.ProcessEnv }) => {
		const [step, ...args] = argv.slice(argv.findIndex((a) => a.endsWith("/run")) + 1);
		const child = new EventEmitter();
		const done = spawnSync("bash", [join(STEPS, `${step}.sh`), ...args], { encoding: "utf8", env: { ...w.env, ...(options.env.RV_RELEASE_AUTOMATIC_ROLLBACK ? { RV_RELEASE_AUTOMATIC_ROLLBACK: options.env.RV_RELEASE_AUTOMATIC_ROLLBACK } : {}) }, stdio: ["ignore", "pipe", "pipe"] });
		setImmediate(() => child.emit("close", done.status, null));
		return child;
	}) as never;
	const kit = kitRunner({ desc, spawn, env: { ...w.env } });
	const runner = { step: (input: Parameters<typeof h.runner.step>[0]) => (input.stage === "rollback" ? kit.step(input) : h.runner.step(input)) };
	const states = await runRelease({ model: h.model, desc: h.desc, chosen: h.parts, journal: h.journal, runner, ctx: { ...h.ctx, newWorker: () => observedWorker(h.journal.here) }, log: h.log });
	const site = states.get("site")!;
	assert.equal(site.status, "failed-rolled-back", site.reason);
	assert.deepEqual(site.rollback?.ran?.steps.map((s) => [s.step, s.code]), [["recover-worker-history", 0], ["90-rollback", 0]]);
	assert.deepEqual(site.rollback?.ran?.steps[1].args, [IDS.next], "the version to restore from is the one the history step recorded");
	assert.equal(calls(w, "rollback-args").length, 1);
});

test("the orchestrator says a rollback is automatic to the kit, and says nothing of the kind for any other step", async () => {
	const desc = { ...loadDescriptor(new URL("./fixtures/release-31.json", import.meta.url).pathname), preparation: "promoted-full" as const };
	const seen: Record<string, string | undefined>[] = [];
	const spawn = ((_program: string, _argv: string[], options: { env: NodeJS.ProcessEnv }) => {
		seen.push({ automatic: options.env.RV_RELEASE_AUTOMATIC_ROLLBACK });
		const child = new EventEmitter();
		setImmediate(() => child.emit("close", 0, null));
		return child;
	}) as never;
	const runner = kitRunner({ desc, spawn, env: {} });
	const spec = { step: "90-rollback", args: [] };
	await runner.step({ step: "41-deploy", args: [], part: "site", stage: "deploy", spec });
	await runner.step({ step: "90-rollback", args: ["x"], part: "site", stage: "rollback", spec });
	assert.deepEqual(seen, [{ automatic: undefined }, { automatic: "yes" }]);
});

test("every variable a kit step reads is one its own code, lib.sh or a documented input of the run defines", { skip }, () => {
	// `set -u` makes a variable nothing defined a failure only when its step runs, and the rollback steps run only after a failed deploy: this reads them all now.
	const w = kitWorld();
	const probe = spawnSync("bash", ["-c", 'source "$1"; compgen -v', "probe", join(STEPS, "lib.sh")], { encoding: "utf8", env: w.env });
	assert.equal(probe.status, 0, probe.stderr);
	const defined = new Set(probe.stdout.split("\n").filter(Boolean));
	assert.ok(defined.has("SITEWT") && defined.has("RFULL") && !defined.has("R"), "lib.sh defines the release's values and leaves R to `inputs`");
	const code = (file: string) => readFileSync(file, "utf8").split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
	// Read by the run's own environment, not by lib.sh: the orchestrator exports them (release.mts refuses to run without CARGO_TARGET_DIR), or the step tested them non-empty a line before.
	const environment: Record<string, string[]> = { "16-macos": ["CARGO_TARGET_DIR"], "provider-check": ["RV_REQUIRE_HOST_ARCHIVE"] };
	// Sourced by other steps, which supply what they read: lib.sh's own parts, and c-windows.sh, whose functions read the receipt R that each step sourcing it sets with `inputs` first.
	const libraries = new Set(["lib", "bases", "assets", "hosted-plan", "site-authority", "c-windows"]);
	let scanned = 0;
	for (const file of readdirSync(STEPS).filter((name) => name.endsWith(".sh"))) {
		const step = file.slice(0, -3);
		if (libraries.has(step)) continue;
		const text = code(join(STEPS, file));
		const own = new Set<string>();
		for (const m of text.matchAll(/(?:^|[\s;&|({])(?:local |export |declare -?\w* |readonly )?([A-Za-z_]\w*)\+?=/gm)) own.add(m[1]);
		for (const m of text.matchAll(/\bread (?:-\w+ ?(?:'[^']*'|"[^"]*"|\S+)? ?)*([A-Za-z_]\w*)/g)) own.add(m[1]);
		for (const m of text.matchAll(/\bload_keys ([A-Z_ ]+)/g)) for (const key of m[1].trim().split(/\s+/)) own.add(key);
		for (const m of text.matchAll(/\bfor (\w+) in/g)) own.add(m[1]);
		if (/(^|[\s;&|({])inputs\b/m.test(text)) for (const key of ["R", "M", "siteargs"]) own.add(key);
		if (/\barchive_args\b/.test(text)) for (const key of ["H", "TEXT", "common", "archive"]) own.add(key);
		// A name read bare, `$NAME` or `${NAME}`, not one given a default or a message (`${NAME:-}`, `${NAME:?...}`).
		const read = new Set([...text.matchAll(/\$(?:\{([A-Z][A-Z0-9_]*)(?![A-Za-z0-9_])(?!:[-?+=])|([A-Z][A-Z0-9_]*)(?![A-Za-z0-9_]))/g)].map((m) => m[1] ?? m[2]));
		scanned += 1;
		const unknown = [...read].filter((name) => !defined.has(name) && !own.has(name) && !(environment[step] ?? []).includes(name));
		assert.deepEqual(unknown, [], `${step}.sh reads ${unknown.join(", ")}, which nothing defines before it runs`);
	}
	const sourcing = readdirSync(STEPS).filter((name) => name.endsWith(".sh") && /source "\$S\/c-windows\.sh"/.test(code(join(STEPS, name))));
	assert.ok(sourcing.length >= 1);
	for (const file of sourcing) assert.match(code(join(STEPS, file)), /(^|[\s;&|({])inputs\b/m, `${file} sources c-windows.sh, so it sets R with inputs first`);
	assert.ok(scanned > 60, `the lint read the kit's steps (${scanned})`);
	assert.ok(statSync(join(STEPS, "recover-worker-history.sh")).isFile());
});
