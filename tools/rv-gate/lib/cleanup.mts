// Disk housekeeping for gate runs. A run's temp folders go when it ends, pass or fail,
// and the evidence store keeps run folders only for the latest run per open PR. Receipts, stored
// captures, baselines and the change log always stay.

import { mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { isAbsolute, join, resolve } from "node:path";
import type { StoredReceipt } from "./store.mts";

/** Select an override only when the complete Chromium singleton socket still fits on macOS. */
export function tempRoot({ env = process.env, platform = process.platform, systemTemp = tmpdir() }: { env?: NodeJS.ProcessEnv; platform?: NodeJS.Platform; systemTemp?: string } = {}) {
	const configured = env.RV_GATE_TEMP_ROOT;
	if (configured === undefined) return platform === "darwin" ? "/tmp" : systemTemp;
	if (!configured || !isAbsolute(configured) || configured.includes("\0")) throw new Error("RV_GATE_TEMP_ROOT must be a non-empty absolute path");
	const root = resolve(configured);
	// Chromium creates this socket two levels under TMPDIR; macOS permits at most 103 bytes.
	const socket = join(root, "rvg-XXXXXX", ".org.chromium.Chromium.XXXXXX", "SingletonSocket");
	if (Buffer.byteLength(socket) > 103) throw new Error("RV_GATE_TEMP_ROOT leaves no room for Chromium's 103-byte socket path");
	return root;
}

/** Where a run's TMPDIR lives; macOS defaults to /tmp because its usual temp path is too long. */
export const TEMP_ROOT = tempRoot();

/** Create a fresh temp folder for one run, making a configured root when needed. */
export function runTemp(root = TEMP_ROOT) {
	mkdirSync(root, { recursive: true });
	return mkdtempSync(join(root, "rvg-"));
}

/**
 * Delete run temp folders older than a day: a run stopped by a signal skips its own cleanup.
 * Younger ones may belong to runs still going in other checkouts.
 */
export function sweepRunTemps(root = TEMP_ROOT, now = Date.now()) {
	for (const name of entries(root)) {
		if (!name.startsWith("rvg-")) continue;
		const path = join(root, name);
		try {
			if (now - statSync(path).mtimeMs > 24 * 3600_000) removeTree(path);
		} catch {
			// Gone already, or not ours to read.
		}
	}
}

export function removeTree(path: string) {
	rmSync(path, { recursive: true, force: true, maxRetries: 3 });
}

function entries(dir: string) {
	try {
		return readdirSync(dir);
	} catch {
		return [];
	}
}

/** Caches outlive runs; everything else a run writes under `tmp/` is that run's output. */
const CACHE = /cache/;

/** The checkout's `tmp/` entries and those of `tmp/verification`, where the suites write. */
export function tmpSnapshot(cwd: string) {
	const tmp = join(cwd, "tmp");
	return new Set([...entries(tmp), ...entries(join(tmp, "verification")).map((name) => `verification/${name}`)]);
}

/**
 * Delete what runs left under the checkout's `tmp/`, caches excepted. With `before`, only the
 * entries a run added since that snapshot go, so an author's own suite output stays; without it
 * the gate owns the checkout and every entry goes. Returns how many entries were deleted.
 */
export function cleanCheckoutTmp(cwd: string, before?: ReadonlySet<string>) {
	let removed = 0;
	for (const name of tmpSnapshot(cwd)) {
		if (CACHE.test(name.split("/")[0]) || before?.has(name)) continue;
		removeTree(join(cwd, "tmp", name));
		removed++;
	}
	return removed;
}

/** How many failed full and prod runs per kind keep their logs, and for how long every failed one does (reviewer, 1 Nov). */
export const FAILED_RUNS_KEPT = 10;
export const FAILED_RUN_HOURS = 48;

type RetentionReceipt = Pick<StoredReceipt, "kind" | "at" | "result" | "pr" | "steps">;
interface RetentionInput { runs: readonly string[]; receipts: ReadonlyMap<string, RetentionReceipt>; now?: number }
const verdict = (result: RetentionReceipt["result"]) => typeof result === "string" ? result : result?.status;
const failedRun = (receipt?: RetentionReceipt): receipt is RetentionReceipt =>
	receipt !== undefined && ["full", "prod"].includes(receipt.kind) && verdict(receipt.result) === "fail";

/**
 * The failed full and prod runs whose evidence stays so a failure can be told from a flake after the
 * fact: the latest ten of each kind, and every one from the last 48 hours. Only their logs and the folders
 * of their failed steps stay once a newer run exists (`trimFailedRun`); a full run folder holds gigabytes of captures.
 */
export function failedRunsKept({ runs, receipts, now = Date.now() }: RetentionInput) {
	const kept = new Set<string>(), byKind = new Map<string, string[]>();
	for (const id of [...runs].sort()) {
		const receipt = receipts.get(id);
		if (!failedRun(receipt)) continue;
		byKind.set(receipt.kind, [...(byKind.get(receipt.kind) ?? []), id]);
		if (now - Date.parse(receipt.at) < FAILED_RUN_HOURS * 3600_000) kept.add(id);
	}
	for (const ids of byKind.values()) for (const id of ids.slice(-FAILED_RUNS_KEPT)) kept.add(id);
	return kept;
}

/**
 * Remove the heavy artifact folders of a kept failed run, leaving its files, `logs`, `attempts` and the
 * folder of every step that failed. Returns how many entries went; running it again removes nothing.
 */
export function trimFailedRun(dir: string, receipt: Pick<RetentionReceipt, "steps">) {
	const failedSteps = new Set((receipt.steps ?? []).filter((step) => step.status === "fail").map((step) => step.id));
	let removed = 0;
	for (const entry of readdirSync(dir, { withFileTypes: true })) {
		if (!entry.isDirectory() || ["logs", "attempts"].includes(entry.name) || failedSteps.has(entry.name)) continue;
		rmSync(join(dir, entry.name), { recursive: true, force: true });
		removed++;
	}
	return removed;
}

/**
 * The evidence run folders to delete. A dev run stays while its PR is open and it is that PR's
 * latest run. The latest full run and the latest prod run also stay: no PR owns them, and their
 * logs explain a failure on dev or on a candidate. A folder without a receipt is left from an
 * interrupted run and goes, unless it is `current`, the run that is ending now, or `active(id)` says
 * its run is still going: a run without a receipt yet is never pruned.
 *
 * The failed full and prod runs of `failedRunsKept` stay too. `runs` are folder names (receipt IDs, which
 * sort by time within a kind), `receipts` maps IDs to receipts and `openPrs` holds the open PR numbers.
 */
export function runsToPrune({ runs, receipts, openPrs, current, active = () => false, now = Date.now() }: RetentionInput & {
	openPrs: ReadonlySet<number>; current?: string; active?: (id: string) => boolean;
}) {
	const latest = new Map<string, string>();
	const passing = new Map<string, string>();
	for (const id of [...runs].sort()) {
		const receipt = receipts.get(id);
		if (!receipt) continue;
		const owner = receipt.kind === "dev" ? (openPrs.has(receipt.pr!) ? `pr ${receipt.pr}` : undefined) : receipt.kind;
		if (!owner) continue;
		latest.set(owner, id);
		// The newest passing run of each kind is the evidence a release or candidate stands on (DEL-21).
		if (verdict(receipt.result) === "pass") passing.set(owner, id);
	}
	const keep = new Set([...latest.values(), ...passing.values(), ...failedRunsKept({ runs, receipts, now })]);
	return runs.filter((id) => !keep.has(id) && !(!receipts.has(id) && (id === current || active(id))));
}

const processAlive = (pid: number) => {
	try {
		process.kill(pid, 0);
		return true;
	} catch (error) {
		return (error as NodeJS.ErrnoException).code === "EPERM";
	}
};

/**
 * Whether the run in `dir` may still be going: its owner process is alive, or, without an owner
 * file, the folder changed within a day (the age `sweepRunTemps` uses).
 */
export function runActive(dir: string, now = Date.now()) {
	try {
		const owner: { pid: number } = JSON.parse(readFileSync(join(dir, "owner.json"), "utf8"));
		if (Number.isInteger(owner.pid)) return processAlive(owner.pid);
	} catch {
		// No owner file: fall back to the age.
	}
	try {
		return now - statSync(dir).mtimeMs < 24 * 3600_000;
	} catch {
		return false;
	}
}
