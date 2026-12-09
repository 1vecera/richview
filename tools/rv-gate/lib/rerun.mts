// Host reason (ARC-03): retain one prelaunch rerun and both attempts' raw files (DEL-82).
import {existsSync, mkdirSync, renameSync} from "node:fs";
import {dirname, isAbsolute, join, relative, resolve, sep} from "node:path";
import type {PhasePolicy} from "./phase.mts";
import type {GateCommand, GateStep} from "./steps.mts";
import type {CommandVerdict, StepOutcome} from "./results.mts";

type Attempt = StepOutcome & {number: number; interrupted?: boolean};
interface ArchiveContext {
	runDir: string;
	tempDir?: string;
	snapshot?: string;
	snapshotFiles?: unknown[];
	captures?: Record<string, string>;
	captureDiffs?: unknown[];
}

/** One rerun only; a second failure or unrun never becomes a pass. */
export async function withRerun(policy: PhasePolicy|undefined, run: (attempt: number) => StepOutcome | Promise<StepOutcome>, {signal, beforeRerun}: {signal?: AbortSignal; beforeRerun?: (first: Attempt) => StepOutcome | Promise<StepOutcome>} = {}) {
	const started = performance.now(), attempts: Attempt[] = [];
	const attempt = async (number: number) => {
		let result: StepOutcome;
		try { result = await run(number); } catch (error) { result = {status: "fail", reason: String((error as Error | undefined)?.message ?? error)}; }
		attempts.push({...result, number, ...(signal?.aborted && {interrupted: true})}); return result;
	};
	let result = await attempt(1);
	if (policy!.phase === "prelaunch" && result.status === "fail" && !signal?.aborted) {
		try {
			if (beforeRerun) attempts[0] = {...await beforeRerun(attempts[0]), number: 1};
			result = await attempt(2);
			if (result.status !== "pass") result = {...result, status: "fail", reason: result.reason ?? "The prelaunch rerun did not pass"};
		} catch (error) { result = {...result, status: "fail", reason: `Cannot prepare a fresh rerun: ${(error as Error).message}`}; }
	}
	const flaky = attempts.length === 2 && attempts[0].status === "fail" && attempts[1].status === "pass";
	const browserRelaunches = attempts.flatMap(attempt => attempt.details?.browserRelaunches ?? []);
	const previewReloads = attempts.flatMap(attempt => attempt.details?.previewReloads ?? []);
	return {...result, durationMs: performance.now() - started, flaky, attempts,
		...((browserRelaunches.length || previewReloads.length) && {details: {...result.details,
			...(browserRelaunches.length && {browserRelaunches}), ...(previewReloads.length && {previewReloads})}})};
}

function ownedRelative(root: string, path: string) {
	const rel = relative(resolve(root), resolve(path));
	if (!rel || rel === ".." || rel.startsWith(`..${sep}`) || isAbsolute(rel)) throw new Error(`Attempt artifact leaves its run: ${path}`);
	return rel;
}

/** The run-relative paths a command names in its arguments, environment and shard output (`{run}/parity/out` is `parity/out`). */
function namedPaths(command: Pick<GateCommand, "args" | "env" | "shard">) {
	return [...command.args, ...Object.values(command.env ?? {}), command.shard?.out]
		.filter((value): value is string => typeof value === "string" && value.startsWith("{run}"))
		.map(value => value.slice(5).replace(/^\//, ""));
}

/**
 * Move only this step's outputs, never the complete shared run or another step's files.
 *
 * `earlier` holds the commands that ran before `step.run` in the same step, when one command of it is
 * archived on its own for a retry. A path they name is theirs: the retried command reads it (the News
 * release the parity test replays, built by the command before it), and moving it would leave the
 * retry nothing to run on and its message naming the missing folder, not the failure it retries.
 */
export function archiveAttempt<T extends Pick<StepOutcome, "logs" | "details">>(step: GateStep, ctx: ArchiveContext, result: T, { earlier = [] }: { earlier?: readonly GateCommand[] } = {}) {
	if (!/^[a-z][a-z0-9-]*$/.test(step.id)) throw new Error("Invalid rerun step id");
	const root = resolve(ctx.runDir), paths = new Set(step.retryArtifacts ?? []);
	const theirs = earlier.flatMap(namedPaths).filter(Boolean);
	const inTheirs = (rel: string) => theirs.some(other => rel === other || rel.startsWith(`${other}/`) || other.startsWith(`${rel}/`));
	for (const command of step.run ?? []) for (const rel of namedPaths(command)) {
		if (!rel) { if (!step.retryArtifacts?.length) throw new Error(`${step.id} needs explicit retryArtifacts for a run-root output`); continue; }
		if (!inTheirs(rel)) paths.add(rel);
	}
	for (const command of step.run ?? []) {
		const protocol = command.env?.RV_GATE_FIREFOX_PROTOCOL_LOG;
		if (typeof protocol === "string" && protocol.startsWith("{run}/")) paths.add(protocol.slice(6) + ".meta.json");
	}
	if (step.id === "build") paths.add("build-manifest.json");
	for (const log of result.logs ?? []) {
		paths.add(ownedRelative(root, log));
		if (existsSync(`${log}.browser-events.jsonl`)) paths.add(ownedRelative(root, `${log}.browser-events.jsonl`));
	}
	const relativePaths = [...paths].map(path => ownedRelative(root, join(root, path))).sort();
	const roots = relativePaths.filter(path => !relativePaths.some(parent => parent !== path && path.startsWith(`${parent}${sep}`)));
	const archive = join(root, "attempts", step.id, "1"), moved: Record<string, string> = {};
	for (const rel of roots) {
		const source = join(root, rel); if (!existsSync(source)) continue;
		const target = join(archive, rel); if (existsSync(target)) throw new Error(`Previous attempt archive exists: ${target}`);
		mkdirSync(dirname(target), {recursive: true}); renameSync(source, target); moved[source] = target;
	}
	const relocated = (path: string) => {
		if (typeof path !== "string") return path;
		for (const [from, to] of Object.entries(moved)) if (path === from || path.startsWith(from + sep)) return to + path.slice(from.length);
		return path;
	};
	const events = <T extends {journal: string; screenshot?: string}>(values: T[]): T[] => values.map(event => ({...event, journal: relocated(event.journal), ...(event.screenshot && {screenshot: relocated(event.screenshot)})}));
	const protocol = (value: NonNullable<CommandVerdict["firefoxProtocol"]>) => ({...value, metadataPath: relocated(value.metadataPath)});
	return {...result, logs: result.logs?.map(relocated), artifactArchive: moved,
		...(step.id === "build" && {snapshotFiles: ctx.snapshotFiles ?? []}),
		...(step.fn === "captures" && {captures: ctx.captures, captureDiffs: ctx.captureDiffs}),
		...(result.details && {details: {...result.details,
			...(result.details.browserRelaunches && {browserRelaunches: events(result.details.browserRelaunches)}),
			...(result.details.previewReloads && {previewReloads: events(result.details.previewReloads)}),
			...(result.details.commands && {commands: result.details.commands.map(command => ({...command,
				...(command.firefoxProtocol && {firefoxProtocol: protocol(command.firefoxProtocol)}),
				...(command.browserRelaunches && {browserRelaunches: events(command.browserRelaunches)}),
				...(command.previewReloads && {previewReloads: events(command.previewReloads)})}))})}})};
}

/** Preserve a failed build's private copy before relinking the checkout to shared Cargo outputs. */
export function archiveBuildSnapshot(ctx: ArchiveContext) {
	if (!ctx.tempDir) return;
	const source = join(ctx.tempDir, "target");
	if (ctx.snapshot && resolve(ctx.snapshot) !== resolve(source)) throw new Error("Build snapshot is outside its owned temporary folder");
	let archive;
	if (existsSync(source)) {
		archive = join(ctx.runDir, "attempts/build/1/private-target");
		if (existsSync(archive)) throw new Error("A previous build attempt is already archived");
		mkdirSync(dirname(archive), {recursive: true}); renameSync(source, archive);
	}
	ctx.snapshot = undefined; ctx.snapshotFiles = [];
	return archive;
}
