// Host reason (ARC-03): reads the per-release descriptor that names a candidate's pins; no network or clock access.
// A release descriptor (`release.json`, kept in the release's working folder) holds every value that release 31's kit hard-coded:
// the candidate, its full receipt, what it replaces, the Windows ceiling ask and the previous release's evidence.
// A part may replace something other than the rest of the release does: app.richview.ai can still run an earlier candidate than the website, because a release
// may leave a part out. That part then carries its own `old`, `oldCandidate` and `previous` in its section (`hosted`); the others use the release's own.
import { readFileSync } from "node:fs";
import { dirname, isAbsolute, join, resolve } from "node:path";

export type Previous = {release: string; journal: string; retainedFull: string; siteDeploy: string; updateSnapshot?: string};
/** What a part replaces when it differs from the release: the commit, its candidate name and the release that deployed it. */
export type PartBase = {old: string; oldCandidate: string; previous: Pick<Previous, "release" | "journal"> & Partial<Previous>};
/** A previous deployment that Daniel kept although its live route check or its 42-verify failed (lib/baseline.mts): his answer on the board, named by its ask, option and exact label. */
export type KeptAfterFailedCheck = {ask: string; option: string; label: string};
export type DescriptorInput = {
	schema: number; preparation?: "promoted-full"; name: string; tag: string; previousTag: string; binaryVersion: string;
	final: string; old: string; publicBefore: string; publicBeforeScans?: string; previousSeed?: string; candidate: string; oldCandidate: string; full: string; oldWorker: string;
	route: string; windowsScope: string; dir?: string; notes: string; assets: string; previousAssetCount?: number;
	windows: {ask: string; ceilingUsd: number; yes: string; no: string};
	previous: Previous;
	worker: {baselineDeployment: string; firstWorker: string; firstDeployment: string; manifestSha256: string; keptAfterFailedCheck?: KeptAfterFailedCheck};
	hosted: {stack: string; volume: string} & Partial<PartBase>; hosts: {lenovoHome: string};
	pins: {dockerSha256: string; controllerHashes: string; dockerRelease?: string};
};
/** The parts whose descriptor section may carry its own `old` and `previous`. */
export const PART_BASES = ["hosted"] as const;
export type BasePart = (typeof PART_BASES)[number];
export type ReleaseDescriptor = ReturnType<typeof loadDescriptor>;

const SHA40 = /^[0-9a-f]{40}$/;
const UUID = /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/;
const FULL = /^full-\d{8}T\d{6}Z-[0-9a-f]{10}$/;
const CANDIDATE = /^candidate\/[1-9]\d*$/;
const TAG = /^v\d+\.\d+\.\d+$/;
const NAME = /^[a-z0-9][a-z0-9-]*$/;

function need(ok: unknown, message: string): asserts ok {
	if (!ok) throw new Error(`Release descriptor: ${message}`);
}

/** A part's own base is all or nothing: its commit, its candidate name and the release that deployed it travel together. */
function checkPartBase(part: string, section: Partial<PartBase> | undefined) {
	const given = ["old", "oldCandidate", "previous"].filter((key) => section?.[key as keyof PartBase] !== undefined);
	if (!given.length) return;
	need(given.length === 3, `${part} carries its own old, oldCandidate and previous together (it has ${given.join(", ")})`);
	need(SHA40.test(section!.old ?? ""), `${part}.old must be a 40-hex commit`);
	need(CANDIDATE.test(section!.oldCandidate ?? ""), `${part}.oldCandidate must look like candidate/32`);
	const previous = section!.previous!;
	need(previous && NAME.test(previous.release ?? "") && /^go-record-[0-9a-f]{8}$/.test(previous.journal ?? ""), `${part}.previous needs release and journal`);
}

/** Validate a parsed descriptor and return it with resolved paths. */
export function parseDescriptor(input: unknown, file = "release.json") {
	const raw = input as DescriptorInput; // Validate descriptor JSON before any release step reads it.
	need(raw && typeof raw === "object" && raw.schema === 1, "schema must be 1");
	need(raw.preparation === undefined || raw.preparation === "promoted-full", "unknown preparation mode");
	need(NAME.test(raw.name ?? ""), "name must look like release-31");
	need(TAG.test(raw.tag ?? "") && TAG.test(raw.previousTag ?? ""), "tag and previousTag must look like v3.1.0");
	need(/^\d+\.\d+\.\d+$/.test(raw.binaryVersion ?? ""), "binaryVersion must look like 3.0.0");
	need(SHA40.test(raw.final ?? "") && SHA40.test(raw.old ?? "") && SHA40.test(raw.publicBefore ?? ""), "final, old and publicBefore must be 40-hex commits");
	need(CANDIDATE.test(raw.candidate ?? "") && CANDIDATE.test(raw.oldCandidate ?? ""), "candidate and oldCandidate must look like candidate/33");
	need(FULL.test(raw.full ?? "") && raw.full.endsWith(`-${raw.final.slice(0, 10)}`), "full must be the full receipt id of final");
	need(UUID.test(raw.oldWorker ?? ""), "oldWorker must be a Worker version id");
	need(["A", "B"].includes(raw.route), "route must be A or B");
	need(["site", "combined"].includes(raw.windowsScope), "windowsScope must be site or combined");
	const w = raw.windows;
	need(w && NAME.test(w.ask ?? "") && Number.isFinite(w.ceilingUsd) && w.ceilingUsd > 0 && typeof w.yes === "string" && typeof w.no === "string", "windows needs ask, ceilingUsd, yes and no");
	need(typeof raw.notes === "string" && typeof raw.assets === "string", "notes and assets name the release notes and the asset list");
	need(raw.previous && NAME.test(raw.previous.release ?? "") && /^go-record-[0-9a-f]{8}$/.test(raw.previous.journal ?? "") && typeof raw.previous.retainedFull === "string" && typeof raw.previous.siteDeploy === "string", "previous needs release, journal, retainedFull and siteDeploy");
	const worker = raw.worker;
	need(worker && [worker.baselineDeployment, worker.firstDeployment].every((id) => UUID.test(id ?? "")) && UUID.test(worker.firstWorker ?? "") && /^[0-9a-f]{64}$/.test(worker.manifestSha256 ?? ""), "worker needs baselineDeployment, firstWorker, firstDeployment and manifestSha256");
	const kept = worker.keptAfterFailedCheck;
	need(kept === undefined || (NAME.test(kept?.ask ?? "") && typeof kept.option === "string" && kept.option !== "" && typeof kept.label === "string" && kept.label.length >= 8), "worker.keptAfterFailedCheck needs the ask, the option and the exact label of Daniel's answer");
	need(raw.publicBeforeScans === undefined || NAME.test(raw.publicBeforeScans), "publicBeforeScans must name a release folder such as release-30, or a README record such as readme-e525b111");
	need(raw.previousSeed === undefined || SHA40.test(raw.previousSeed), "previousSeed must be the 40-hex seed the previous tag points at");
	need(raw.hosted && typeof raw.hosted.stack === "string" && /^vol-[0-9a-f]+$/.test(raw.hosted.volume ?? ""), "hosted needs stack and volume");
	checkPartBase("hosted", raw.hosted);
	need(raw.hosts && /^\/[\w.\/-]+$/.test(raw.hosts.lenovoHome ?? ""), "hosts needs lenovoHome, the absolute home folder of the build host");
	need(raw.pins && /^[0-9a-f]{64}$/.test(raw.pins.dockerSha256 ?? "") && typeof raw.pins.controllerHashes === "string", "pins needs dockerSha256 and controllerHashes");
	need(raw.pins.dockerRelease === undefined || NAME.test(raw.pins.dockerRelease), "pins.dockerRelease must name a release folder such as release-30");
	need(raw.previousAssetCount === undefined || (Number.isInteger(raw.previousAssetCount) && raw.previousAssetCount > 0), "previousAssetCount must be the whole number of assets the previous release published");
	return { ...raw, number: Number(raw.candidate.split("/")[1]), file };
}

/**
 * What a part replaces. A part with its own `old` and `previous` (hosted) uses them; every other part, and a part without them, uses the release's.
 * The update snapshot is the hosted host's own state, so it follows `previous` of whichever base applies.
 */
export function partBase(desc: Pick<DescriptorInput, "old" | "oldCandidate" | "previous"> & Partial<Pick<DescriptorInput, "hosted">>, part: string): PartBase {
	const own = PART_BASES.includes(part as BasePart) ? desc[part as BasePart] : undefined;
	if (own?.old && own.oldCandidate && own.previous) return { old: own.old, oldCandidate: own.oldCandidate, previous: own.previous };
	return { old: desc.old, oldCandidate: desc.oldCandidate, previous: desc.previous };
}

/** Read a descriptor from disk; `dir` (the release folder) defaults to the descriptor's own folder. */
export function loadDescriptor(file: string) {
	const path = resolve(file);
	const desc = parseDescriptor(JSON.parse(readFileSync(path, "utf8")), path);
	const dir = desc.dir ? (isAbsolute(desc.dir) ? desc.dir : resolve(dirname(path), desc.dir)) : dirname(path);
	return { ...desc, dir, journal: join(dir, `go-record-${desc.final.slice(0, 8)}`) };
}
