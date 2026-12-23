// Host reason (ARC-03): release 32 through the stage runner as a dry run: the site part with Daniel's kept baseline, the hosted part replacing an earlier candidate than the rest of the release, and the plan that says both.
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { verifiedGo } from "../lib/go.mts";
import { sha256 } from "../lib/journal.mts";
import { BUILTIN } from "../lib/predeploy.mts";
import { runRelease } from "../lib/run.mts";
import { renderPlan } from "../release.mts";
import { harness, FIXTURE } from "./harness.mts";
import { LISTING, buildWorld, historyFor } from "./world.mts";

const KIT = new URL("../steps/", import.meta.url).pathname;
const run = (h: ReturnType<typeof harness>) => runRelease({ model: h.model, desc: h.desc, chosen: h.parts, journal: h.journal, runner: h.runner, ctx: h.ctx, log: h.log });
const status = (states: Awaited<ReturnType<typeof runRelease>>) => Object.fromEntries([...states].map(([id, s]) => [id, s.status]));

/** What 40-dry-run does at the kept baseline: list the Worker's history (here a recorded listing), check the baseline, and keep the evidence file's digest in the journal. */
async function dryRunOn(world: ReturnType<typeof buildWorld>, rows = LISTING()) {
	const history = await historyFor(world);
	let h: ReturnType<typeof harness>;
	const before = { "40-dry-run": () => { history.checkBaseline(world.release, rows); h.journal.save("BASELINE_KEPT_SHA", sha256(readFileSync(join(world.here, "baseline-kept.json")))); } };
	h = harness({ world, builtin: { "site-baseline": BUILTIN["site-baseline"] }, before });
	return h;
}

test("release 32's site passes with Daniel's answer and the deployment seen live, and his go binds the evidence of both", async () => {
	const h = await dryRunOn(buildWorld());
	const states = await run(h);
	assert.deepEqual(status(states), { shared: "passed", windows: "passed", prod: "passed", build: "passed", site: "passed", hosted: "passed", public: "passed" });
	const checks = states.get("site")!.checks;
	assert.equal(checks[0].id, "site-baseline");
	assert.match(checks[0].detail, /richview-ai-keep-or-rollback-33 \(keep, 2026-11-26T13:30:02\+00:00\) keeps candidate\/33 on Worker 61f5b99a/);
	const kept = h.journal.get("BASELINE_KEPT_SHA");
	assert.match(kept ?? "", /^[0-9a-f]{64}$/);
	assert.match(verifiedGo(h.journal, "site", h.desc), new RegExp(`dry run [0-9a-f]{64}, prior Worker 61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba, kept baseline ${kept}\\]$`));
	assert.doesNotMatch(verifiedGo(h.journal, "hosted", h.desc), /kept baseline/, "only the site's go is bound to it");
});

test("release 32's site is refused before its dry run without Daniel's answer, and the other parts carry on", async () => {
	const h = await dryRunOn(buildWorld({ answers: null }));
	const states = await run(h);
	assert.equal(states.get("site")!.status, "refused");
	assert.match(states.get("site")!.reason, /check site-baseline failed: .*richview-ai-keep-or-rollback-33 is not in the ledger/);
	assert.ok(!h.calls.includes("site:checks:40-dry-run"), "the dry run is never reached");
	assert.ok(!h.calls.some((c) => c.startsWith("site:deploy")), "and nothing of the site deploys");
	assert.equal(h.journal.get("BASELINE_KEPT_SHA"), undefined);
	assert.deepEqual(["prod", "hosted", "public"].map((id) => states.get(id)!.status), ["passed", "passed", "passed"]);
});

test("release 32's site is refused at its dry run when the Worker's history does not show the kept deployment, and the other parts carry on", async () => {
	const rows = LISTING();
	rows[0].versions = [{ version_id: "11111111-2222-3333-4444-555555555555", percentage: 100 }];
	const h = await dryRunOn(buildWorld(), rows);
	const states = await run(h);
	assert.equal(states.get("site")!.status, "refused");
	assert.match(states.get("site")!.reason, /40-dry-run failed/);
	assert.ok(!h.calls.some((c) => c.startsWith("site:deploy")));
	assert.equal(states.get("hosted")!.status, "passed");
});

test("a release that declares no kept baseline is unchanged: the check passes on the previous journal and the binding has no kept baseline", async () => {
	const h = harness({ builtin: { "site-baseline": BUILTIN["site-baseline"] } });
	const states = await run(h);
	assert.equal(states.get("site")!.status, "passed");
	assert.equal(states.get("site")!.checks[0].id, "site-baseline");
	assert.match(states.get("site")!.checks[0].detail, /authenticated by its own journal/);
	assert.equal(h.journal.get("BASELINE_KEPT_SHA"), undefined);
	assert.doesNotMatch(verifiedGo(h.journal, "site", h.desc), /kept baseline/);
});

test("the plan says what hosted replaces and that the site's baseline is a kept one", () => {
	const h = harness({ world: buildWorld() });
	const plan = renderPlan({ model: h.model, desc: h.desc, chosen: h.parts });
	assert.match(plan, /it replaces candidate\/33 2c220f5929\./);
	assert.match(plan, /replaces: candidate\/32 3d62257a3b \(release-30\), not candidate\/33 2c220f5929 like the other parts/);
	assert.match(plan, /baseline: candidate\/33's Worker 61f5b99a, kept after its live check failed \(Daniel's answer richview-ai-keep-or-rollback-33/);
	assert.equal(plan.match(/replaces:/g)?.length, 1, "only hosted differs");
	const ordinary = renderPlan({ model: harness().model, desc: harness().desc, chosen: harness().parts });
	assert.doesNotMatch(ordinary, /replaces:|baseline:/);
});

/** The values the kit's steps read for what each part replaces: bases.sh run on a descriptor. */
function bases(descriptor: string, folder: string) {
	const script = `D='${descriptor}'; L='${folder}'; source '${join(KIT, "bases.sh")}'; for v in OLD OLD_CANDIDATE OLD_JOURNAL HOSTED_OLD HOSTED_OLD_CANDIDATE HOSTED_OLD_JOURNAL HOSTED_UPDATE_SNAPSHOT SCANS PREV_SEED LENOVO_DOCKER_RELEASE; do printf '%s=%s\\n' "$v" "\${!v}"; done`;
	return Object.fromEntries(execFileSync("bash", ["-c", script], { encoding: "utf8" }).trim().split("\n").map((line) => [line.slice(0, line.indexOf("=")), line.slice(line.indexOf("=") + 1)]));
}

test("the kit reads what hosted replaces from its own section, and the other parts and the scans from the release's", () => {
	const world = buildWorld(), values = bases(world.descriptorFile, world.release);
	assert.equal(values.OLD, "2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2");
	assert.equal(values.OLD_CANDIDATE, "candidate/33");
	assert.equal(resolve(values.OLD_JOURNAL), join(world.release, "../release-31/go-record-2c220f59"));
	assert.equal(values.HOSTED_OLD, "3d62257a3bf5983d82cec8f4649b501c9d9254c1");
	assert.equal(values.HOSTED_OLD_CANDIDATE, "candidate/32");
	assert.equal(resolve(values.HOSTED_OLD_JOURNAL), join(world.release, "../release-30/go-record-3d62257a"));
	assert.equal(values.HOSTED_UPDATE_SNAPSHOT, "snap-09f5977bc25daba66");
	assert.equal(resolve(values.SCANS), join(world.release, "../release-30"), "the public repository's scans were made by the release that published it");
	assert.equal(values.LENOVO_DOCKER_RELEASE, "release-30", "Lenovo's wrapper is the one the last release that built there left");
});

test("without a section of its own, hosted replaces what the release does: release 31's descriptor reads as before", () => {
	const values = bases(FIXTURE, "/tmp/rvrel-x/release-31");
	assert.equal(values.HOSTED_OLD, values.OLD);
	assert.equal(values.HOSTED_OLD_CANDIDATE, values.OLD_CANDIDATE);
	assert.equal(values.HOSTED_OLD_JOURNAL, values.OLD_JOURNAL);
	assert.equal(values.HOSTED_UPDATE_SNAPSHOT, "snap-09f5977bc25daba66", "release 31's top-level previous carried it");
	assert.equal(values.SCANS, "/tmp/rvrel-x/release-31/../release-30", "the scans default to the previous release");
	assert.equal(values.PREV_SEED, "091eac49953a50aa3f5b0cfc62c2594f6490ce77", "with no README commit on public main, the previous tag is on public main itself");
	assert.equal(values.LENOVO_DOCKER_RELEASE, "release-30", "and so does Lenovo's wrapper");
});

test("a hosted section with its own previous release does not borrow the release's update snapshot", () => {
	const world = buildWorld();
	const raw = JSON.parse(readFileSync(world.descriptorFile, "utf8"));
	raw.previous.updateSnapshot = "snap-0aaaaaaaaaaaaaaaa";
	delete raw.hosted.previous.updateSnapshot;
	const file = join(world.release, "own-without-snapshot.json");
	writeFileSync(file, JSON.stringify(raw));
	assert.equal(bases(file, world.release).HOSTED_UPDATE_SNAPSHOT, "", "it belongs to the release that last updated the host");
});
