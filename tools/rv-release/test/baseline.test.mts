// Host reason (ARC-03): tests of the site baseline Daniel kept after its live check failed: it is accepted only with his recorded answer, the deployment seen live and a matching Worker id, and refused without any one of them.
import test from "node:test";
import assert from "node:assert/strict";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { checkKeptOffline, latestAnswer } from "../lib/baseline.mts";
import { FAILED_DEPLOY, KEEP, LISTING, buildWorld, historyFor, useLedger } from "./world.mts";

const offline = (world: ReturnType<typeof buildWorld>) => { useLedger(world); return checkKeptOffline({ desc: world.desc, releaseDir: world.release, repo: world.repo }); };

test("a kept baseline is accepted on paper with Daniel's answer, the failed deploy's own record and the writer's intent", () => {
	const world = buildWorld();
	const facts = offline(world);
	assert.equal(facts.answer.ask, "richview-ai-keep-or-rollback-33");
	assert.equal(facts.version, "61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba");
	assert.equal(facts.message, "richview-site 8eb43185-cf9a-4974-bec4-4cd5f4758cdf");
});

test("without his answer in the ledger the baseline is refused: no ledger, another ask, or only the other option", () => {
	assert.throws(() => offline(buildWorld({ answers: null })), /answer richview-ai-keep-or-rollback-33 is not in the ledger/);
	assert.throws(() => offline(buildWorld({ answers: [{ ...KEEP, ask: "another-ask" }] })), /is not in the ledger/);
	assert.throws(() => offline(buildWorld({ answers: [{ ...KEEP, option: "rollback", label: "Roll the site back to candidate/32" }] })), /latest answer to richview-ai-keep-or-rollback-33 is "rollback"/);
});

test("his latest answer decides: a later roll back overrides an earlier keep, a later keep overrides an earlier roll back", () => {
	const rollback = { ...KEEP, at: "2026-11-26T18:00:00+00:00", option: "rollback", label: "Roll back" };
	assert.throws(() => offline(buildWorld({ answers: [KEEP, rollback] })), /latest answer .* is "rollback"/);
	assert.doesNotThrow(() => offline(buildWorld({ answers: [{ ...rollback, at: "2026-11-26T01:00:00+00:00" }, KEEP] })));
	assert.equal(latestAnswer("richview-ai-keep-or-rollback-33", buildWorld({ answers: [KEEP, rollback] }).ledger)!.option, "rollback");
});

test("a keep is his exact words, and not older than the failed check it answers", () => {
	assert.throws(() => offline(buildWorld({ answers: [{ ...KEEP, label: "Keep it" }] })), /not the keep the descriptor names/);
	assert.throws(() => offline(buildWorld({ answers: [{ ...KEEP, at: "2026-11-26T00:20:00+00:00" }] })), /older than the failed live check/);
	assert.throws(() => offline(buildWorld({ answers: [{ ...KEEP, at: "yesterday" }] })), /no valid time/);
});

test("the keep covers a failed live route check and nothing else, on the Worker the descriptor names", () => {
	const world = (deploy: object) => buildWorld({ deploy });
	const base = { candidate: "candidate/33", commit: "2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2", version: "61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba", before: { version: "ffbd972b-952c-4deb-a8c9-aea3e5ad80b0" }, liveChecks: [{ attempt: 1, result: "fail" }], result: "fail", error: "Live route check failed or omitted coverage", finished: "2026-11-26T00:26:19.683Z" };
	assert.doesNotThrow(() => offline(world(base)));
	assert.throws(() => offline(world({ ...base, result: "pass" })), /did not fail only its live route check/);
	assert.throws(() => offline(world({ ...base, error: "wrangler deploy exited 1" })), /did not fail only its live route check/);
	assert.throws(() => offline(world({ ...base, version: "11111111-2222-3333-4444-555555555555" })), /records Worker 11111111/);
	assert.throws(() => offline(world({ ...base, before: { version: "11111111-2222-3333-4444-555555555555" } })), /replaced Worker 11111111/);
	assert.throws(() => offline(world({ ...base, commit: "0".repeat(40) })), /is not the deploy of candidate\/33/);
	assert.throws(() => offline(world({ ...base, liveChecks: [] })), /lists no failed live checks/);
	assert.throws(() => offline(world({ ...base, liveChecks: [{ attempt: 1, result: "pass" }] })), /lists no failed live checks/);
	assert.throws(() => offline(world({ ...base, finished: undefined })), /no finish time/);
});

test("the writer's intent and the previous journal must be that deploy's, with no unresolved Worker history", () => {
	assert.throws(() => offline(buildWorld({ attempt: { sha: "0".repeat(40) } })), /worker-attempt.json\) is not this deploy's/);
	assert.throws(() => offline(buildWorld({ attempt: { sha: "2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2", candidate: "candidate/33", prior: "ffbd972b-952c-4deb-a8c9-aea3e5ad80b0", priorDeployment: "14bcb9b1-5e5d-4df2-8f11-9e87f3f4b4bc" } })), /worker-attempt.json/);
	assert.throws(() => offline(buildWorld({ journal: ["FINAL\t" + "0".repeat(40), "BEFORE_WORKER\tffbd972b-952c-4deb-a8c9-aea3e5ad80b0"] })), /not the one of that deploy/);
	const world = buildWorld();
	writeFileSync(join(world.previous, "worker-awaiting-history"), "x\n");
	assert.throws(() => offline(world), /unresolved or restored Worker history/);
});

test("a release that names no kept baseline gets no kept path", () => {
	assert.throws(() => offline(buildWorld({ declared: false })), /names no kept baseline/);
});

test("the live half: the deployment is seen in the Worker's history with the writer's message, its predecessor is the one replaced, and it is recorded", async () => {
	const world = buildWorld(), history = await historyFor(world);
	assert.doesNotThrow(() => history.checkBaseline(world.release, LISTING()));
	const record = JSON.parse(readFileSync(join(world.here, "baseline-kept.json"), "utf8"));
	assert.equal(record.kind, "kept-after-failed-live-check");
	assert.equal(record.answer.ask, "richview-ai-keep-or-rollback-33");
	assert.equal(record.observed.deployment, "325251fe-79c8-4fa0-af83-d3f8a377a317");
	assert.equal(record.observed.version, "61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba");
	assert.equal(record.observed.predecessor.deployment, "14bcb9b1-5e5d-4df2-8f11-9e87f3f4b4bc");
	assert.match(record.observedAt, /^\d{4}-\d{2}-\d{2}T/);
	const first = readFileSync(join(world.here, "baseline-kept.json"), "utf8");
	assert.doesNotThrow(() => history.checkBaseline(world.release, LISTING()), "a second look at the same deployment passes and records nothing new");
	assert.equal(readFileSync(join(world.here, "baseline-kept.json"), "utf8"), first);
});

test("the live half refuses a history that does not show it: another deployment, another Worker, another predecessor, another writer", async () => {
	const refuses = async (change: (rows: ReturnType<typeof LISTING>) => void, pattern: RegExp) => {
		const world = buildWorld(), history = await historyFor(world), rows = LISTING();
		change(rows);
		assert.throws(() => history.checkBaseline(world.release, rows), pattern);
		assert.equal(existsSync(join(world.here, "baseline-kept.json")), false, "nothing is recorded for a baseline that was refused");
	};
	await refuses((rows) => { rows.shift(); }, /no deployment 325251fe-79c8-4fa0-af83-d3f8a377a317 serving Worker 61f5b99a/);
	await refuses((rows) => { rows[0].versions[0].version_id = "11111111-2222-3333-4444-555555555555"; }, /serving Worker 61f5b99a/);
	await refuses((rows) => { rows[0].versions = [{ version_id: "61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba", percentage: 50 }, { version_id: "ffbd972b-952c-4deb-a8c9-aea3e5ad80b0", percentage: 50 }]; }, /Cannot identify a single Worker version/);
	await refuses((rows) => { rows[1].id = "99999999-aaaa-bbbb-cccc-dddddddddddd"; }, /deployment before it is not 14bcb9b1/);
	await refuses((rows) => { rows[1].versions[0].version_id = "11111111-2222-3333-4444-555555555555"; }, /deployment before it is not 14bcb9b1/);
	await refuses((rows) => { rows[0].annotations = { "workers/message": "richview-site 00000000-0000-0000-0000-000000000000" }; }, /does not carry the message the previous writer recorded/);
	await refuses((rows) => { rows[0].annotations = {}; }, /does not carry the message/);
});

test("without his answer the live half refuses too, even when the history matches", async () => {
	const world = buildWorld({ answers: null }), history = await historyFor(world);
	assert.throws(() => history.checkBaseline(world.release, LISTING()), /is not in the ledger/);
	assert.equal(existsSync(join(world.here, "baseline-kept.json")), false);
});

test("a later look that sees a different deployment than the one recorded is refused", async () => {
	const world = buildWorld(), history = await historyFor(world);
	history.checkBaseline(world.release, LISTING());
	const rows = LISTING();
	rows[0].created_on = "2026-11-26T00:22:36.000000Z";
	assert.throws(() => history.checkBaseline(world.release, rows), /differs from the one recorded/);
});

test("the ordinary baseline is unchanged: a previous deploy that passed its live check needs no answer and records no kept evidence", async () => {
	const world = buildWorld({ strict: true, answers: null }), history = await historyFor(world);
	assert.doesNotThrow(() => history.checkBaseline(world.release, LISTING()));
	assert.equal(existsSync(join(world.here, "baseline-kept.json")), false);
});

test("his answer alone creates no path: a release that declares no kept baseline gets the ordinary check's own refusal", async () => {
	const world = buildWorld({ declared: false, strict: true }), history = await historyFor(world);
	writeFileSync(join(world.repo, world.raw.previous.siteDeploy), `${JSON.stringify(FAILED_DEPLOY)}\n`);
	assert.ok(readFileSync(world.ledger, "utf8").includes("richview-ai-keep-or-rollback-33"), "the keep answer is in the ledger");
	assert.throws(() => history.checkBaseline(world.release, LISTING()), /deployment evidence differs from the reviewed baseline\.$/);
	assert.equal(existsSync(join(world.here, "baseline-kept.json")), false);
});
