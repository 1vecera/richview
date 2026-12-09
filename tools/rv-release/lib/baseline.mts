// Host reason (ARC-03): reads the board's answer ledger and the previous release's deploy evidence on disk, and writes one evidence file into the release's journal; no network, no clock but the one it is given.
// A site baseline is normally the previous candidate's deployment with a passed live check (worker-history.mts, checkBaseline). Two failures of that check leave a deployment
// that Daniel can keep all the same, and a release descriptor may name his answer (`worker.keptAfterFailedCheck`):
//   - the deployer's own live route check failed (release 31's deploy of candidate/33; the board's answer richview-ai-keep-or-rollback-33), so the deploy record says `fail`;
//   - the deploy passed its upload and its route check, and the kit's 42-verify then failed only on the byte comparison of the two home-page pictures of a playing clip
//     (release 37's deploy of candidate/39; richview-ai-keep-or-rollback-39), so the deploy record says `pass` and the journal never got `ok-42-verify`.
// Either way the previous journal never recorded the deploy as verified, and the baseline is accepted only when all three hold: the answer is in the ledger, the deployment
// is seen live in the Worker's own history, and its Worker id is the one the previous deploy recorded. This module holds the first and the paper half of the third, and
// for the second class the proof from the journal that the failure was only what the class says; the live listing is checked in worker-history.mts.
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import type { DescriptorInput } from "./descriptor.mts";

export type Answer = {ask: string; at: string; option: string; label: string; note: string; via: string};
type DeployRecord = {candidate?: string; commit?: string; version?: string; before?: {version?: string}; result?: string; http?: string; error?: string; finished?: string; liveChecks?: {attempt?: number; result?: string}[]};
type Attempt = {sha?: string; candidate?: string; prior?: string; priorDeployment?: string; message?: string};

/** The board's ledger of Daniel's answers, one JSON object a line; the board writes it, nothing here does. RV_ANSWERS_LEDGER names another file for the tests. */
export const LEDGER = join(homedir(), "tmp/richview-rewrite/status/answers.jsonl");
const ledgerFile = () => process.env.RV_ANSWERS_LEDGER || LEDGER;
/** What the site deployer records when the routes it checks after an upload differ: the only failure Daniel's keep answer covers. */
export const LIVE_CHECK_FAILED = "Live route check failed or omitted coverage";
export const EVIDENCE_FILE = "baseline-kept.json";

/** Daniel's latest answer to one ask: the one with the latest time wins, so a later "roll back" overrides an earlier "keep". */
export function latestAnswer(ask: string, path = ledgerFile()): Answer | null {
	let data: string;
	try { data = readFileSync(path, "utf8"); } catch (error) {
		if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
		throw error;
	}
	let latest: Answer | null = null;
	for (const line of data.split(/\r?\n/).filter((text) => text.trim())) {
		const row = JSON.parse(line) as Partial<Answer>;
		if (row.ask !== ask) continue;
		const time = Date.parse(row.at ?? "");
		if (!Number.isFinite(time)) throw new Error(`The ${ask} answer in the ledger has no valid time; hold.`);
		if (!latest || time >= Date.parse(latest.at)) latest = { ask, at: row.at!, option: row.option ?? "", label: row.label ?? "", note: row.note ?? "", via: row.via ?? "" };
	}
	return latest;
}

/** What the previous deploy's failure was, as the journal shows it, and when it happened: the answer must be later. */
export type KeptFailure = {kind: "route-check" | "home-pictures"; text: string; at: string};
export type KeptFacts = {answer: Answer; failure: KeptFailure; message: string; version: string; dir: string};

/** The two home-page pictures of a playing clip (a frame of the clip and a blink at a random time): the only pictures this class of failure may differ in. */
const HOME_PICTURE = /^(?:1440|390)-home\.png$/;

/**
 * Whether the previous release's 42-verify failed only on the byte comparison of the playing home pictures, from what its journal kept. That 42-verify (before the home page was
 * compared as a still, with reduced motion) ran in this order: the live bytes of the home and install pages, the smoke run's pictures (`site-smoke`), the mount checks of both
 * engines, the live Worker and refs, the gate's browser smoke (`gate-browser.json`), and then `cmp` of every picture of `staged-captures` with the live one, home pictures included.
 * So the failure is that comparison when 42-verify is recorded as failed, everything before it left its evidence, and the pictures differ in the home pages only. A journal that
 * holds `staged-stills` was made by the kit that no longer compares the playing home pictures: its 42-verify failed for another reason, and this class does not cover it.
 */
function homePicturesFailure(dir: string, final: string, need: (ok: unknown, message: string) => asserts ok): KeptFailure {
	need(!existsSync(join(dir, "staged-stills")), "the previous 42-verify already compared the home page as a still; a failure there is not the home pictures of a playing clip differing, which is all this keep covers");
	const failures = readFileSync(join(dir, "failures.tsv"), "utf8").split("\n").filter(Boolean).map((line) => line.split("\t"));
	const row = failures.filter(([, sha, step]) => sha === final && step === "42-verify").at(-1);
	need(row && Number.isFinite(Date.parse(row[0])), "the previous journal records no failure of 42-verify (failures.tsv)");
	const gate = existsSync(join(dir, "gate-browser.json")) ? JSON.parse(readFileSync(join(dir, "gate-browser.json"), "utf8")) as {status?: string} : {};
	need(gate.status === "pass", "the previous 42-verify left no passed gate-browser.json, so it failed before the picture comparison");
	for (const engine of ["chromium", "firefox"]) need(existsSync(join(dir, `mount-${engine}`, "record.json")), `the previous 42-verify left no mount check of ${engine}, so it failed before the picture comparison`);
	const pictures = (folder: string) => { try { return readdirSync(join(dir, folder)).filter((name) => name.endsWith(".png")).sort(); } catch { return []; } };
	const staged = pictures("staged-captures"), live = pictures("site-smoke");
	need(staged.length > 0 && JSON.stringify(staged) === JSON.stringify(live), `the previous journal's staged and live pictures are not the same set of pictures (${staged.length} staged, ${live.length} live)`);
	need(staged.filter((name) => HOME_PICTURE.test(name)).length === 2, "the previous journal's pictures do not include both home pictures");
	const differ = staged.filter((name) => !readFileSync(join(dir, "staged-captures", name)).equals(readFileSync(join(dir, "site-smoke", name))));
	need(differ.length > 0, "no staged picture differs from the live one, so the failure of 42-verify is not the picture comparison");
	const other = differ.filter((name) => !HOME_PICTURE.test(name));
	need(!other.length, `a picture other than the home page's differs between the staged and the live site (${other.join(", ")}); a keep of the playing home pictures does not cover it`);
	return { kind: "home-pictures", at: row![0], text: `42-verify failed at the byte comparison of the playing home pictures: of ${staged.length} pictures only ${differ.join(" and ")} differ between the staged and the live site, and the gate's browser smoke and both mount checks passed` };
}


/**
 * The paper half of a kept baseline: Daniel's recorded answer, the previous deploy's own record (it failed only its live route check, or it passed that and its journal
 * shows 42-verify failed only on the playing home pictures; either way the Worker it uploaded is the one the descriptor names) and the writer's intent (the upload carried
 * the message the Worker history will show). Throws on the first thing missing.
 */
export function checkKeptOffline({ desc, releaseDir, repo, ledger = ledgerFile() }: {desc: DescriptorInput; releaseDir: string; repo: string; ledger?: string}): KeptFacts {
	const kept = desc.worker.keptAfterFailedCheck;
	if (!kept) throw new Error("This release names no kept baseline (worker.keptAfterFailedCheck in release.json).");
	const dir = join(releaseDir, "..", desc.previous.release, desc.previous.journal);
	const json = <T,>(file: string) => JSON.parse(readFileSync(file, "utf8")) as T;
	function need(ok: unknown, message: string): asserts ok { if (!ok) throw new Error(`Kept baseline ${desc.oldCandidate}: ${message}`); }

	const deploy = json<DeployRecord>(join(repo, desc.previous.siteDeploy));
	need(deploy.candidate === desc.oldCandidate && deploy.commit === desc.old, `${desc.previous.siteDeploy} is not the deploy of ${desc.oldCandidate} at ${desc.old.slice(0, 10)}`);
	need(deploy.version === desc.oldWorker, `${desc.previous.siteDeploy} records Worker ${deploy.version}, not ${desc.oldWorker}`);
	need(deploy.before?.version === desc.worker.firstWorker, `${desc.previous.siteDeploy} replaced Worker ${deploy.before?.version}, not ${desc.worker.firstWorker}`);
	const routeFailed = deploy.result === "fail" && deploy.error === LIVE_CHECK_FAILED;
	const passed = deploy.result === "pass" && deploy.http === "pass" && !!deploy.liveChecks?.length && deploy.liveChecks.every((check) => check.result === "pass");
	need(routeFailed || passed, `${desc.previous.siteDeploy} did not fail only its live route check (${deploy.result}: ${deploy.error ?? "no error"}), and it did not pass it either; a keep answer covers nothing else`);
	let failure: KeptFailure;
	if (routeFailed) {
		need(deploy.liveChecks?.length && deploy.liveChecks.every((check) => check.result === "fail"), `${desc.previous.siteDeploy} lists no failed live checks`);
		const finished = Date.parse(deploy.finished ?? "");
		need(Number.isFinite(finished), `${desc.previous.siteDeploy} has no finish time`);
		failure = { kind: "route-check", text: LIVE_CHECK_FAILED, at: deploy.finished! };
	} else failure = homePicturesFailure(dir, desc.old, need);

	const attempt = json<Attempt>(join(dir, "worker-attempt.json"));
	need(attempt.sha === desc.old && attempt.candidate === desc.oldCandidate && attempt.prior === desc.worker.firstWorker && attempt.priorDeployment === desc.worker.firstDeployment && attempt.message, "the writer's recorded intent (worker-attempt.json) is not this deploy's");
	const journal = readFileSync(join(dir, "steps.tsv"), "utf8").split("\n");
	need(journal.includes(`FINAL\t${desc.old}`) && journal.includes(`BEFORE_WORKER\t${desc.worker.firstWorker}`), "the previous journal is not the one of that deploy");
	need(!existsSync(join(dir, "worker-awaiting-history")) && !existsSync(join(dir, "worker-restored.json")), "the previous deploy has an unresolved or restored Worker history");
	if (failure.kind === "home-pictures") need(journal.includes(`NEW_WORKER\t${desc.oldWorker}`) && journal.includes("ok-41-deploy\tyes"), "the previous journal does not record this deploy as completed with that Worker (NEW_WORKER, ok-41-deploy)");

	const answer = latestAnswer(kept.ask, ledger);
	need(answer, `Daniel's answer ${kept.ask} is not in the ledger`);
	need(answer.option === kept.option && answer.label === kept.label, `Daniel's latest answer to ${kept.ask} is "${answer.option}" (${answer.label}), not the keep the descriptor names ("${kept.option}")`);
	need(Date.parse(answer.at) > Date.parse(failure.at), `Daniel's answer ${kept.ask} (${answer.at}) is older than the failed live check (${failure.at})`);
	return { answer, failure, message: attempt.message!, version: desc.oldWorker, dir };
}

export type KeptEvidence = {
	kind: "kept-after-failed-live-check"; candidate: string; previous: {candidate: string; commit: string; version: string; failure: string; finished: string};
	answer: {ask: string; option: string; label: string; at: string; via: string; note: string};
	observed: {deployment: string; created: string; version: string; message: string; predecessor: {deployment: string; version: string}};
};

/**
 * Record what was seen live next to the paper evidence, once, in the release's journal. A later look must find the same deployment: a different one
 * means the history changed under the evidence Daniel's go is bound to, and the baseline is refused. Returns the file's SHA-256 (the journal key BASELINE_KEPT_SHA).
 */
export function recordKept(here: string, evidence: KeptEvidence, now = () => new Date().toISOString()) {
	const file = join(here, EVIDENCE_FILE);
	if (existsSync(file)) {
		const earlier = JSON.parse(readFileSync(file, "utf8")) as KeptEvidence & {observedAt?: string};
		const { observedAt: _at, ...rest } = earlier;
		if (JSON.stringify(rest) !== JSON.stringify(evidence)) throw new Error(`The kept baseline seen now differs from the one recorded in ${file}; preserve the journal and ask Daniel again.`);
	} else writeFileSync(file, `${JSON.stringify({ ...evidence, observedAt: now() }, null, 1)}\n`, { flag: "wx", mode: 0o600 });
	return createHash("sha256").update(readFileSync(file)).digest("hex");
}
