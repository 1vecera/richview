// Host reason (ARC-03): schedule candidate preparation from the kit's declared inputs.
import type { Part, Step, Builtin } from "./parts.mts";

type Stage = "prepare" | "checks";
type Task = { part: Part; stage: Stage; item: Step | Builtin; needs: string[] };

/** Within a part the kit consumes the previous output. Explicit edges bind inputs from other parts. */
export async function prepareParts(parts: Part[], execute: (task: Task) => Promise<boolean>, blocked: (task: Task, reason: string) => void, stopOnFailure: boolean) {
	const tasks = new Map<string, Task>();
	for (const part of parts) {
		let previous: string | undefined;
		for (const stage of ["prepare", "checks"] as const) for (const item of part[stage] ?? []) {
			const key = item.builtin ?? item.done ?? item.step;
			if (tasks.has(key)) throw Error(`Repeated preparation task: ${key}`);
			tasks.set(key, { part, stage, item, needs: [...(previous ? [previous] : []), ...(item.after ?? [])] });
			previous = key;
		}
	}
	const ordered = new Set<string>(), visiting = new Set<string>();
	function visit(key: string) {
		if (ordered.has(key)) return;
		const task = tasks.get(key);
		if (!task || visiting.has(key)) throw Error(`Invalid preparation dependency: ${key}`);
		visiting.add(key);
		task.needs.forEach(visit);
		visiting.delete(key);
		ordered.add(key);
	}
	for (const key of tasks.keys()) visit(key);
	const scheduled = new Map<string, Promise<boolean>>();
	let failure: string | undefined;
	for (const key of ordered) {
		const task = tasks.get(key)!;
		const inputs = task.needs.map(id => scheduled.get(id)!);
		const result = Promise.all(inputs).then(async results => {
			const missing = task.needs[results.indexOf(false)] ?? (stopOnFailure && failure);
			if (missing) { blocked(task, missing); return false; }
			const ok = await execute(task);
			if (!ok) failure ??= key;
			return ok;
		});
		scheduled.set(key, result);
	}
	const outcomes = await Promise.allSettled(scheduled.values());
	for (const result of outcomes) if (result.status === "rejected") throw result.reason;
}
