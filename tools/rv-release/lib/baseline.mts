// Host reason (ARC-03): reads the board's answer ledger and the previous release's deploy evidence on disk, and writes one evidence file into the release's journal; no network, no clock but the one it is given.
// A site baseline is normally the previous candidate's deployment with a passed live check (worker-history.mts, checkBaseline). Release 31's deploy of
// candidate/33 failed one live route check and Daniel kept the site anyway (the board's answer richview-ai-keep-or-rollback-33), so its journal never
// recorded the deploy as verified. A release descriptor may name that answer (`worker.keptAfterFailedCheck`); the baseline is then accepted only
// when all three hold: the answer is in the ledger, the deployment is seen live in the Worker's own history, and its Worker id is the one the
// previous deploy recorded. This module holds the first and the paper half of the third; the live listing is checked in worker-history.mts.
import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import type { DescriptorInput } from "./descriptor.mts";

export type Answer = {ask: string; at: string; option: string; label: string; note: string; via: string};
type DeployRecord = {candidate?: string; commit?: string; version?: string; before?: {version?: string}; result?: string; error?: string; finished?: string; liveChecks?: {attempt?: number; result?: string}[]};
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

export type KeptFacts = {answer: Answer; deployFinished: string; message: string; version: string; dir: string};

/**
 * The paper half of a kept baseline: Daniel's recorded answer, the previous deploy's own record (it failed only its live route check, and the Worker
 * it uploaded is the one the descriptor names) and the writer's intent (the upload carried the message the Worker history will show). Throws on the first thing missing.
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
	need(deploy.result === "fail" && deploy.error === LIVE_CHECK_FAILED, `${desc.previous.siteDeploy} did not fail only its live route check (${deploy.result}: ${deploy.error ?? "no error"}); a keep answer covers nothing else`);
	need(deploy.liveChecks?.length && deploy.liveChecks.every((check) => check.result === "fail"), `${desc.previous.siteDeploy} lists no failed live checks`);
	const finished = Date.parse(deploy.finished ?? "");
	need(Number.isFinite(finished), `${desc.previous.siteDeploy} has no finish time`);

	const attempt = json<Attempt>(join(dir, "worker-attempt.json"));
	need(attempt.sha === desc.old && attempt.candidate === desc.oldCandidate && attempt.prior === desc.worker.firstWorker && attempt.priorDeployment === desc.worker.firstDeployment && attempt.message, "the writer's recorded intent (worker-attempt.json) is not this deploy's");
	const journal = readFileSync(join(dir, "steps.tsv"), "utf8").split("\n");
	need(journal.includes(`FINAL\t${desc.old}`) && journal.includes(`BEFORE_WORKER\t${desc.worker.firstWorker}`), "the previous journal is not the one of that deploy");
	need(!existsSync(join(dir, "worker-awaiting-history")) && !existsSync(join(dir, "worker-restored.json")), "the previous deploy has an unresolved or restored Worker history");

	const answer = latestAnswer(kept.ask, ledger);
	need(answer, `Daniel's answer ${kept.ask} is not in the ledger`);
	need(answer.option === kept.option && answer.label === kept.label, `Daniel's latest answer to ${kept.ask} is "${answer.option}" (${answer.label}), not the keep the descriptor names ("${kept.option}")`);
	need(Date.parse(answer.at) > finished, `Daniel's answer ${kept.ask} (${answer.at}) is older than the failed live check (${deploy.finished})`);
	return { answer, deployFinished: deploy.finished!, message: attempt.message!, version: desc.oldWorker, dir };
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
