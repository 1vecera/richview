// Host reason (ARC-03): plan a full's check admissions from the previous full receipt.
import { fullSchedule } from "./full.mts";
import { commandOrder, NO_WEIGHTS } from "./weights.mts";
import type { GateStep } from "./steps.mts";
import type { StoredReceipt } from "./store.mts";

const escapePattern = (value: string) => value.replace(/[\\^$.*+?()[\]{}|]/g, "\\$&");

/** Command labels in receipts expand the run directory. Match the whole template, not its index. */
function matchesCommand(template: string, observed: string, receipt: string) {
	if (!template.includes("{run}")) return template === observed;
	const run = ".+/" + escapePattern(receipt);
	return new RegExp("^" + template.split("{run}").map(escapePattern).join(run) + "$").test(observed);
}

export function planFullRun(steps: readonly GateStep[], previous?: StoredReceipt, parallel = 1, weights = NO_WEIGHTS) {
	const failures = new Map((Array.isArray(previous?.steps) ? previous.steps : [])
		.filter(step => step.status === "fail" && !step.reused).map(step => [step.id, step]));
	const schedule = fullSchedule(steps, parallel, weights, new Set(steps.filter(step => failures.has(step.id)).map(step => step.id)));
	const commands: Record<string, { index: number; command: string }[]> = {};
	const prioritizedCommands: Record<string, string[]> = {};
	for (const step of steps) {
		if (!step.run?.length) continue;
		const items = step.run.map((command, index) => ({ index, command: [command.cmd, ...command.args].join(" ") }));
		const ordered = parallel > 1 ? commandOrder(step, items, weights) : items;
		const failed = new Set<number>();
		// Parallel commands are independent by declaration. Keep sequential producers before their consumers.
		if (previous && (step.parallel ?? 0) > 1) {
			for (const outcome of failures.get(step.id)?.details?.commands ?? []) {
				if (outcome.status !== "fail" || typeof outcome.command !== "string") continue;
				const matches = items.filter(item => matchesCommand(item.command, outcome.command!, previous.id));
				if (matches.length === 1) failed.add(matches[0].index);
			}
		}
		commands[step.id] = failed.size ? ordered.toSorted((a, b) => Number(failed.has(b.index)) - Number(failed.has(a.index))) : ordered;
		if (failed.size) prioritizedCommands[step.id] = commands[step.id].filter(item => failed.has(item.index)).map(item => item.command);
	}
	return {
		schedule,
		order: {
			previousFull: previous ? { id: previous.id, commit: previous.commit } : null,
			stepGroups: schedule.groups.map(group => group.map(step => step.id)),
			commands,
			prioritizedCommands,
		},
	};
}

export type FullExecutionOrder = ReturnType<typeof planFullRun>["order"];

export function fullOrderLines(order: FullExecutionOrder) {
	const source = order.previousFull ? "previous full " + order.previousFull.id : "no previous full on this line";
	return [
		`  Full execution order (${source}): ${order.stepGroups.map(group => group.join(" + ")).join(" -> ")}`,
		...Object.entries(order.prioritizedCommands).map(([step, commands]) => `  ${step} runs previous failures first: ${commands.join(" | ")}`),
	];
}
