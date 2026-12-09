// Host reason (ARC-03): the site baseline Daniel keeps when the previous deploy passed and the kit's 42-verify then failed only on the byte comparison of the playing home pictures
// (release 37's deploy of candidate/39, which left no `ok-42-verify`), and how a promoted full prepared on it gets its descriptor: with his answer it passes the baseline, without it, or
// with any other failure, it is refused, and the Worker that must be live is still the one the previous deploy recorded.
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { checkKeptOffline, LIVE_CHECK_FAILED } from "../lib/baseline.mts";
import { verifiedGo } from "../lib/go.mts";
import { sha256 } from "../lib/journal.mts";
import { promotedDescriptor, releaseRoot } from "../lib/promoted.mts";
import { BUILTIN, siteBaseline } from "../lib/predeploy.mts";
import { runRelease } from "../lib/run.mts";
import { renderPlan } from "../release.mts";
import { FIXTURE, harness } from "./harness.mts";
import { FAILED_DEPLOY, KEEP_PICTURES, LISTING, PASSED_DEPLOY, PICTURES_FAILED_AT, buildWorld, historyFor, picturesWorld, useLedger, writePicturesFailure } from "./world.mts";

const offline = (world: ReturnType<typeof picturesWorld>) => { useLedger(world); return checkKeptOffline({ desc: world.desc, releaseDir: world.release, repo: world.repo }); };

test("a keep is accepted for a deploy that passed and whose 42-verify failed only on the home pictures, and the evidence says so", () => {
	const facts = offline(picturesWorld());
	assert.equal(facts.failure.kind, "home-pictures");
	assert.equal(facts.failure.at, PICTURES_FAILED_AT);
	assert.match(facts.failure.text, /^42-verify failed at the byte comparison of the playing home pictures: of 14 pictures only 1440-home\.png and 390-home\.png differ between the staged and the live site, and the gate's browser smoke and both mount checks passed$/);
	assert.equal(facts.version, "61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba");
	assert.equal(offline(picturesWorld({ failure: { differ: ["390-home.png"] } })).failure.text.includes("only 390-home.png differ"), true, "one of the two home pictures is enough");
});

test("a failed live route check is still covered, as before, and its evidence reads as before", () => {
	const world = buildWorld();
	useLedger(world);
	const facts = checkKeptOffline({ desc: world.desc, releaseDir: world.release, repo: world.repo });
	assert.deepEqual(facts.failure, { kind: "route-check", text: LIVE_CHECK_FAILED, at: FAILED_DEPLOY.finished });
});

test("the home pictures are the only difference the keep covers: another picture, no difference, a missing or extra picture all refuse it", () => {
	const refuses = (failure: Parameters<typeof picturesWorld>[0] extends infer O ? (O extends { failure?: infer F } ? F : never) : never, pattern: RegExp) => assert.throws(() => offline(picturesWorld({ failure })), pattern);
	refuses({ differ: ["1440-home.png", "1440-docs.png"] }, /a picture other than the home page's differs between the staged and the live site \(1440-docs\.png\)/);
	refuses({ differ: ["390-privacy.png"] }, /\(390-privacy\.png\); a keep of the playing home pictures does not cover it/);
	refuses({ differ: [] }, /no staged picture differs from the live one, so the failure of 42-verify is not the picture comparison/);
	const world = picturesWorld();
	rmSync(join(world.previous, "site-smoke", "390-install.png"));
	assert.throws(() => offline(world), /staged and live pictures are not the same set of pictures \(14 staged, 13 live\)/);
	const extra = picturesWorld();
	writeFileSync(join(extra.previous, "site-smoke", "390-extra.png"), "x");
	assert.throws(() => offline(extra), /not the same set of pictures \(14 staged, 15 live\)/);
	const noHome = picturesWorld();
	for (const folder of ["staged-captures", "site-smoke"]) rmSync(join(noHome.previous, folder, "390-home.png"));
	assert.throws(() => offline(noHome), /do not include both home pictures/);
});

test("the failure must be the picture comparison: 42-verify recorded as failed, the browser smoke and the mount checks passed before it, and the kit not yet comparing stills", () => {
	const refuses = (failure: Parameters<typeof writePicturesFailure>[1], pattern: RegExp) => assert.throws(() => offline(picturesWorld({ failure })), pattern);
	refuses({ failures: "" }, /records no failure of 42-verify/);
	refuses({ failures: `${PICTURES_FAILED_AT}\t2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2\t41-deploy\t1\n` }, /records no failure of 42-verify/);
	refuses({ failures: `${PICTURES_FAILED_AT}\t${"0".repeat(40)}\t42-verify\t1\n` }, /records no failure of 42-verify/);
	refuses({ failures: "yesterday\t2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2\t42-verify\t1\n" }, /records no failure of 42-verify/);
	refuses({ gate: null }, /left no passed gate-browser\.json, so it failed before the picture comparison/);
	refuses({ gate: "fail" }, /left no passed gate-browser\.json/);
	refuses({ mounts: ["chromium"] }, /left no mount check of firefox/);
	refuses({ mounts: [] }, /left no mount check of chromium/);
	refuses({ stills: true }, /already compared the home page as a still; a failure there is not the home pictures of a playing clip differing/);
});

test("the deploy must have passed its own checks, finished with the Worker the descriptor names, and left no restored history", () => {
	for (const deploy of [{ ...PASSED_DEPLOY, http: "fail" }, { ...PASSED_DEPLOY, http: undefined }, { ...PASSED_DEPLOY, liveChecks: [] }, { ...PASSED_DEPLOY, liveChecks: [{ attempt: 1, result: "fail" }] }, { ...PASSED_DEPLOY, result: "error", error: "wrangler deploy exited 1" }])
		assert.throws(() => offline(picturesWorld({ deploy })), /did not fail only its live route check .* and it did not pass it either/, JSON.stringify(deploy));
	assert.throws(() => offline(picturesWorld({ deploy: { ...PASSED_DEPLOY, version: "11111111-2222-3333-4444-555555555555" } })), /records Worker 11111111/);
	const journal = ["FINAL\t2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2", "BEFORE_WORKER\tffbd972b-952c-4deb-a8c9-aea3e5ad80b0", "ok-40-dry-run\tyes"];
	assert.throws(() => offline(picturesWorld({ journal })), /does not record this deploy as completed with that Worker \(NEW_WORKER, ok-41-deploy\)/);
	assert.throws(() => offline(picturesWorld({ journal: [...journal, "NEW_WORKER\t61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba"] })), /does not record this deploy as completed/);
	assert.throws(() => offline(picturesWorld({ journal: [...journal, "NEW_WORKER\t11111111-2222-3333-4444-555555555555", "ok-41-deploy\tyes"] })), /does not record this deploy as completed/);
	const restored = picturesWorld();
	writeFileSync(join(restored.previous, "worker-restored.json"), "{}\n");
	assert.throws(() => offline(restored), /unresolved or restored Worker history/);
});

test("his answer is needed for this class too: exact, a keep, and later than the failure it answers", () => {
	assert.throws(() => offline(picturesWorld({ answers: null })), /answer richview-ai-keep-or-rollback-33 is not in the ledger/);
	assert.throws(() => offline(picturesWorld({ answers: [{ ...KEEP_PICTURES, option: "rollback", label: "Roll the site back" }] })), /latest answer to richview-ai-keep-or-rollback-33 is "rollback"/);
	assert.throws(() => offline(picturesWorld({ answers: [{ ...KEEP_PICTURES, label: "Keep it" }] })), /not the keep the descriptor names/);
	assert.throws(() => offline(picturesWorld({ answers: [{ ...KEEP_PICTURES, at: "2026-11-26T00:28:00+00:00" }] })), /older than the failed live check \(2026-11-26T00:29:41Z\)/, "an answer given before the pictures failed answers something else");
	assert.doesNotThrow(() => offline(picturesWorld({ answers: [{ ...KEEP_PICTURES, at: "2026-11-26T00:29:42+00:00" }] })));
});

test("the live half is the one of every kept baseline: the deployment in the Worker's history with the writer's message and its predecessor, recorded with the failure it was kept after", async () => {
	const world = picturesWorld(), history = await historyFor(world);
	assert.doesNotThrow(() => history.checkBaseline(world.release, LISTING()));
	const record = JSON.parse(readFileSync(join(world.here, "baseline-kept.json"), "utf8"));
	assert.equal(record.kind, "kept-after-failed-live-check");
	assert.equal(record.previous.version, "61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba");
	assert.match(record.previous.failure, /^42-verify failed at the byte comparison of the playing home pictures: of 14 pictures only 1440-home\.png and 390-home\.png differ/);
	assert.equal(record.previous.finished, PICTURES_FAILED_AT);
	assert.equal(record.observed.deployment, "325251fe-79c8-4fa0-af83-d3f8a377a317");
	assert.equal(record.observed.predecessor.deployment, "14bcb9b1-5e5d-4df2-8f11-9e87f3f4b4bc");
	const first = readFileSync(join(world.here, "baseline-kept.json"), "utf8");
	assert.doesNotThrow(() => history.checkBaseline(world.release, LISTING()));
	assert.equal(readFileSync(join(world.here, "baseline-kept.json"), "utf8"), first, "a second look records nothing new");
});

test("what the baseline proves is not weakened: a Worker that is not the previous deploy's, another writer, or a history that moved on is refused with his answer in the ledger", async () => {
	const refuses = async (change: (rows: ReturnType<typeof LISTING>) => void, pattern: RegExp) => {
		const world = picturesWorld(), history = await historyFor(world), rows = LISTING();
		change(rows);
		assert.throws(() => history.checkBaseline(world.release, rows), pattern);
		assert.equal(existsSync(join(world.here, "baseline-kept.json")), false, "nothing is recorded for a baseline that was refused");
	};
	await refuses((rows) => { rows[0].versions[0].version_id = "11111111-2222-3333-4444-555555555555"; }, /serving Worker 61f5b99a/);
	await refuses((rows) => { rows.shift(); }, /no deployment 325251fe-79c8-4fa0-af83-d3f8a377a317 serving Worker 61f5b99a/);
	await refuses((rows) => { rows[0].annotations = { "workers/message": "richview-site 00000000-0000-0000-0000-000000000000" }; }, /does not carry the message the previous writer recorded/);
	await refuses((rows) => { rows[1].id = "99999999-aaaa-bbbb-cccc-dddddddddddd"; }, /deployment before it is not 14bcb9b1/);
	// The strict check's own reason stays in the message of a refusal, so the one who reads it sees both.
	const world = picturesWorld({ answers: null }), history = await historyFor(world);
	assert.throws(() => history.checkBaseline(world.release, LISTING()), /is not in the ledger \(the strict baseline check said: The previous candidate's deployment evidence differs from the reviewed baseline\.\)/);
});

test("his answer alone creates no path: a descriptor that declares no kept baseline gets the strict check's refusal for this deploy too", async () => {
	const world = picturesWorld({ declared: false }), history = await historyFor(world);
	assert.ok(readFileSync(world.ledger, "utf8").includes("richview-ai-keep-or-rollback-33"), "the keep is in the ledger");
	assert.throws(() => history.checkBaseline(world.release, LISTING()), /deployment evidence differs from the reviewed baseline\.$/);
});

test("the site's checks stage: the baseline passes on the paper half, the dry run records the live half, and his go binds the evidence", async () => {
	const world = picturesWorld(), history = await historyFor(world);
	let h: ReturnType<typeof harness>;
	const before = { "40-dry-run": () => { history.checkBaseline(world.release, LISTING()); h.journal.save("BASELINE_KEPT_SHA", sha256(readFileSync(join(world.here, "baseline-kept.json")))); } };
	h = harness({ world, builtin: { "site-baseline": BUILTIN["site-baseline"] }, before });
	const states = await runRelease({ model: h.model, desc: h.desc, chosen: h.parts, journal: h.journal, runner: h.runner, ctx: h.ctx, log: h.log });
	assert.equal(states.get("site")!.status, "passed");
	assert.match(states.get("site")!.checks[0].detail, /richview-ai-keep-or-rollback-33 \(keep, 2026-11-26T09:25:00\+00:00\) keeps candidate\/33 on Worker 61f5b99a/);
	const kept = h.journal.get("BASELINE_KEPT_SHA");
	assert.match(verifiedGo(h.journal, "site", h.desc), new RegExp(`kept baseline ${kept}\\]$`));
	assert.match(renderPlan({ model: h.model, desc: h.desc, chosen: h.parts }), /baseline: candidate\/33's Worker 61f5b99a, kept after its live check failed \(Daniel's answer richview-ai-keep-or-rollback-33/);
});

test("the site's checks stage refuses before its dry run when the pictures were not the only difference, and the other parts carry on", async () => {
	const h = harness({ world: picturesWorld({ failure: { differ: ["1440-home.png", "390-docs.png"] } }), builtin: { "site-baseline": BUILTIN["site-baseline"] } });
	const states = await runRelease({ model: h.model, desc: h.desc, chosen: h.parts, journal: h.journal, runner: h.runner, ctx: h.ctx, log: h.log });
	assert.equal(states.get("site")!.status, "refused");
	assert.match(states.get("site")!.reason, /check site-baseline failed: .*a picture other than the home page's differs/);
	assert.ok(!h.calls.includes("site:checks:40-dry-run"), "the dry run is never reached");
	assert.deepEqual(["prod", "hosted", "public"].map((id) => states.get(id)!.status), ["passed", "passed", "passed"]);
});

// ---- Candidate 40's preparation: promotedDescriptor on a previous release whose site deploy was never recorded as verified ----

/**
 * A repository with a promoted full on top of the previous release's commit, and the previous release as release 37 left it: its site deploy passed, 42-verify failed on the home pictures,
 * the other parts passed. `keep` writes Daniel's answer to the ask the descriptor will name (the previous candidate's number); `verified` also records `ok-42-verify`.
 */
function promotion({ answers = "keep", verified = false, failure = {}, windows = true }: { answers?: "keep" | "rollback" | "none"; verified?: boolean; failure?: Parameters<typeof writePicturesFailure>[1]; windows?: boolean } = {}) {
	const repo = mkdtempSync(join(tmpdir(), "rv-kept-prep-"));
	const save = (path: string, value: string) => { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, value); };
	const git = (...args: string[]) => execFileSync("git", args, { cwd: repo, encoding: "utf8" }).trim();
	git("init", "-q"); git("config", "user.name", "Fixture"); git("config", "user.email", "fixture@example.invalid");
	save(join(repo, "Cargo.toml"), '[workspace.package]\nversion = "3.2.2"\n');
	git("add", "Cargo.toml"); git("commit", "-qm", "Previous candidate");
	const old = git("rev-parse", "HEAD");
	git("commit", "--allow-empty", "-qm", "Promoted source");
	const final = git("rev-parse", "HEAD"), tree = git("rev-parse", "HEAD^{tree}");
	const raw = JSON.parse(readFileSync(FIXTURE, "utf8"));
	const previousRelease = join(releaseRoot(repo), raw.name), journal = join(previousRelease, `go-record-${old.slice(0, 8)}`), number = Number(raw.candidate.split("/")[1]);
	const WORKER = "13b1aae8-b404-4454-a941-b22ba2657942", PRIOR = "c8924691-7739-4c3d-8f72-81c6d4470fad", PRIOR_DEPLOYMENT = "5e6aa684-d5e5-4304-aca0-eb97f434e09b", DEPLOYMENT = "9692e38c-8738-43d3-b9ff-c96dcfc0a56a";
	save(join(previousRelease, "release.json"), JSON.stringify({ ...raw, final: old, full: `full-20261202T000000Z-${old.slice(0, 10)}` }));
	save(join(journal, "steps.tsv"), [`FINAL\t${old}`, `BEFORE_WORKER\t${PRIOR}`, `NEW_WORKER\t${WORKER}`, "ok-41-deploy\tyes", ...(verified ? ["ok-42-verify\tyes"] : []), ...(windows ? ["ok-33-windows\tyes"] : []), "ok-reopen-signup-after-privacy\tyes", `M\t${"1".repeat(64)}`, `SEED\t${old}`].join("\n") + "\n");
	save(join(journal, "stage.tsv"), "checksum\t123\tasset");
	save(join(journal, "worker-history-observed.json"), JSON.stringify({ attempt: "richview-site fedfec48", deployment: DEPLOYMENT, from: WORKER }));
	save(join(journal, "worker-attempt.json"), JSON.stringify({ sha: old, id: "full-x", candidate: raw.candidate, prior: PRIOR, priorDeployment: PRIOR_DEPLOYMENT, message: "richview-site fedfec48" }));
	save(join(previousRelease, `site-deploy-${number}`, "deploy.json"), JSON.stringify({ ...PASSED_DEPLOY, candidate: raw.candidate, commit: old, version: WORKER, before: { version: PRIOR } }));
	for (const file of [raw.pins.controllerHashes, "previous/host-on.tsv", "lenovo-bin/docker"]) save(join(previousRelease, file), "fixture");
	writePicturesFailure(journal, { failures: `${PICTURES_FAILED_AT}\t${old}\t42-verify\t1\n`, ...failure });
	const full = `full-20261204T000000Z-${final.slice(0, 10)}`;
	save(join(repo, "receipts", `${full}.json`), JSON.stringify({ id: full, kind: "full", result: "pass", commit: final, tree, prod: old }));
	save(join(repo, "receipts", `${full}.promotion.json`), JSON.stringify({ kind: "promotion", receipt: full, commit: final, tree, coveredBase: old }));
	const ledger = join(repo, "answers.jsonl"), ask = `richview-ai-keep-or-rollback-${number}`;
	const answer = { at: "2026-11-26T09:25:00+00:00", ask, option: answers, label: answers === "keep" ? `Keep ${raw.candidate} on richview.ai` : "Roll the site back", note: "Daniel", via: "chief-of-staff" };
	save(ledger, `${JSON.stringify({ at: "2026-11-25T00:00:00+00:00", ask: "another-ask", option: "keep", label: "Something else", note: "", via: "test" })}\n${answers === "none" ? "" : `${JSON.stringify(answer)}\n`}`);
	const refs = new Map([["pre-prod", final], ["prod", old], [raw.candidate, old]]);
	const prepare = () => promotedDescriptor(repo, full, repo, refs, ledger);
	const released = () => readdirSync(releaseRoot(repo)).sort();
	return { repo, raw, ask, answer, ledger, prepare, released, final, old, WORKER, PRIOR, DEPLOYMENT, PRIOR_DEPLOYMENT, previousRelease };
}

test("a promoted full prepared on a site deploy that was never verified is refused without Daniel's keep, and nothing is written", (t) => {
	const world = promotion({ answers: "none" });
	t.after(() => rmSync(world.repo, { recursive: true, force: true }));
	const before = world.released();
	assert.throws(() => world.prepare(), (error: Error) => {
		assert.equal(error.message, `The previous release is incomplete (ok-42-verify): ${world.raw.candidate}'s site deploy in ${world.raw.name} was never recorded as verified. Record Daniel's answer ${world.ask} with the option "keep" in the board's ledger to prepare on it, or reconcile that release's site part first.`);
		return true;
	});
	assert.deepEqual(world.released(), before, "no release folder, no staging folder");
	const rolledBack = promotion({ answers: "rollback" });
	t.after(() => rmSync(rolledBack.repo, { recursive: true, force: true }));
	assert.throws(() => rolledBack.prepare(), new RegExp(`Record Daniel's answer ${rolledBack.ask} .* His latest answer is "rollback"\\.`));
});

test("with his keep the descriptor names it, takes the previous deploy's Worker as the baseline, and the site's baseline passes on it", (t) => {
	const world = promotion();
	t.after(() => rmSync(world.repo, { recursive: true, force: true }));
	const desc = world.prepare();
	assert.deepEqual(desc.worker.keptAfterFailedCheck, { ask: world.ask, option: "keep", label: world.answer.label });
	assert.equal(desc.oldWorker, world.WORKER, "the Worker live now is the one the previous deploy recorded");
	assert.equal(desc.worker.baselineDeployment, world.DEPLOYMENT);
	assert.equal(desc.worker.firstWorker, world.PRIOR);
	assert.equal(desc.worker.firstDeployment, world.PRIOR_DEPLOYMENT);
	assert.equal(desc.candidate, "candidate/34", "the candidate after the one the previous release deployed");
	assert.equal(desc.old, world.old);
	assert.equal(desc.previous.siteDeploy, `${releaseRoot(world.repo).slice(world.repo.length + 1)}/${world.raw.name}/site-deploy-33/deploy.json`);
	assert.equal(world.prepare().file, desc.file, "a second preparation of the same full reads the same descriptor");
	process.env.RV_ANSWERS_LEDGER = world.ledger;
	assert.match(siteBaseline({ desc, repo: world.repo } as Parameters<typeof siteBaseline>[0]).detail, /keeps candidate\/33 on Worker 13b1aae8/);
	// Only the part about the site changes: what the other parts replace is what it was.
	assert.equal(desc.publicBefore, world.old);
	assert.deepEqual(desc.hosted, { stack: world.raw.hosted.stack, volume: world.raw.hosted.volume });
});

test("the keep does not excuse anything else the previous release left undone, or any other failure of its site deploy", (t) => {
	const refuses = (options: Parameters<typeof promotion>[0], pattern: RegExp) => {
		const world = promotion(options);
		t.after(() => rmSync(world.repo, { recursive: true, force: true }));
		const before = world.released();
		assert.throws(() => world.prepare(), pattern);
		assert.deepEqual(world.released(), before, "nothing is written when preparation is refused");
	};
	refuses({ windows: false }, /previous release is incomplete \(ok-33-windows\)\. Reconcile its part baselines first\./);
	refuses({ failure: { differ: ["1440-home.png", "1440-install.png"] } }, /a picture other than the home page's differs between the staged and the live site \(1440-install\.png\)/);
	refuses({ failure: { gate: null } }, /left no passed gate-browser\.json/);
	refuses({ failure: { failures: "" } }, /records no failure of 42-verify/);
	refuses({ failure: { stills: true } }, /already compared the home page as a still/);
});

test("a previous release whose site deploy was verified needs no answer and gets no kept baseline, as before", (t) => {
	const world = promotion({ answers: "none", verified: true });
	t.after(() => rmSync(world.repo, { recursive: true, force: true }));
	const desc = world.prepare();
	assert.equal(desc.worker.keptAfterFailedCheck, undefined);
	assert.equal(desc.oldWorker, world.WORKER);
	appendFileSync(world.ledger, `${JSON.stringify(world.answer)}\n`);
	assert.equal(world.prepare().file, desc.file);
});
