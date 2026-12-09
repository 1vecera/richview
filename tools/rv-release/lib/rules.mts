// Host reason (ARC-03): the check, before any deploy, that the public repository's rulesets accept what the public part pushes (read-only: `gh api`).
// Release 39 published its tag and then found that a rule refused the new branch `cli-updates` (GH013: "Prevent new non-main branches", creations restricted, no bypass), after the release was public.
import { execFileSync } from "node:child_process";
import type { ReleaseDescriptor } from "./descriptor.mts";

export const PUBLIC_REPO = "1vecera/richview";
export type Gh = (args: string[]) => string;
type Rule = { type: string };
type Ruleset = {
	id: number; name: string; target: string; enforcement: string; current_user_can_bypass?: string;
	conditions?: { ref_name?: { include?: string[]; exclude?: string[] } }; rules?: Rule[];
};
/** One ref the public part writes, and the step that writes it. */
export type Push = { ref: string; kind: "branch" | "tag"; step: string; commits: boolean };

/** What the public part writes: one commit to main (21-push), the release's tag (30-release, `gh release create`) and the CLI manifest branch (34-update-manifest). */
export const pushes = (desc: Pick<ReleaseDescriptor, "tag">): Push[] => [
	{ ref: "refs/heads/main", kind: "branch", step: "21-push", commits: true },
	{ ref: `refs/tags/${desc.tag}`, kind: "tag", step: "30-release", commits: false },
	{ ref: "refs/heads/cli-updates", kind: "branch", step: "34-update-manifest", commits: true },
];

const defaultGh: Gh = (args) => execFileSync("gh", ["api", ...args], { encoding: "utf8" });

/** An fnmatch pattern of a ruleset's ref condition as a regular expression: `*` stays inside one path segment, `**` crosses them. */
const glob = (pattern: string) => new RegExp(`^${pattern.replace(/[.+^${}()|[\]\\]/g, "\\$&").replace(/\*\*/g, "\0").replace(/\*/g, "[^/]*").replace(/\0/g, ".*").replace(/\?/g, "[^/]")}$`);

/** Does the ruleset's condition name this ref? `~ALL` and `~DEFAULT_BRANCH` are GitHub's own words; any other pattern is a glob of the full ref name. */
function named(ruleset: Ruleset, push: Push, defaultBranch: () => string) {
	const prefix = push.kind === "tag" ? "refs/tags/" : "refs/heads/";
	const hit = (pattern: string) => pattern === "~ALL" || (pattern === "~DEFAULT_BRANCH" ? push.ref === `refs/heads/${defaultBranch()}` : glob(pattern.startsWith("refs/") ? pattern : prefix + pattern).test(push.ref));
	const { include = [], exclude = [] } = ruleset.conditions?.ref_name ?? {};
	return include.some(hit) && !exclude.some(hit);
}

/** The reason a rule refuses this write, or null: it allows it, or it says nothing about a write like this one. */
function refuses(rule: Rule, push: Push, creating: boolean) {
	switch (rule.type) {
		case "creation": return creating ? "restricts creating the ref" : null;
		case "update": return creating ? null : "restricts updating the ref";
		case "pull_request": case "required_status_checks": case "merge_queue": case "required_deployments":
			return push.kind === "branch" && push.commits ? `requires changes to the branch to come through ${rule.type.replace(/_/g, " ")}, not a push` : null;
		case "required_signatures": return push.commits ? "requires signed commits, and the kit's commits are not signed" : null;
		default: return null;
	}
}
// The rule types `refuses` weighs, and those that cannot refuse what the kit pushes (single-commit fast-forwards, no deletions). Any other type on a ref the release writes is named in the pass.
const WEIGHED = new Set(["creation", "update", "pull_request", "required_status_checks", "merge_queue", "required_deployments", "required_signatures", "deletion", "non_fast_forward", "required_linear_history"]);

/**
 * Read the public repository's rulesets and say whether each ref the public part pushes would be accepted, as the account `gh` is signed in as
 * (the kit pushes over ssh as the same account). Read-only. A ruleset in force that names a ref, that this account cannot bypass and that
 * restricts a write like this one refuses the check, with the ruleset, the rule and the step; rules it does not weigh are named in the pass.
 */
export function publicRules({ desc, deps }: { desc: Pick<ReleaseDescriptor, "tag">; deps?: { gh?: Gh } }) {
	const gh = deps?.gh ?? defaultGh, json = <T,>(path: string) => JSON.parse(gh([path])) as T;
	const listed = json<Ruleset[]>(`repos/${PUBLIC_REPO}/rulesets?per_page=100`).filter((r) => r.enforcement === "active");
	const rulesets = listed.map((r) => json<Ruleset>(`repos/${PUBLIC_REPO}/rulesets/${r.id}`));
	let branch: string | undefined;
	const defaultBranch = () => (branch ??= json<{ default_branch: string }>(`repos/${PUBLIC_REPO}`).default_branch);
	const refusals: string[] = [], unweighed = new Set<string>();
	for (const push of pushes(desc)) {
		const exists = json<{ ref: string }[]>(`repos/${PUBLIC_REPO}/git/matching-refs/${push.ref.replace(/^refs\//, "")}`).some((r) => r.ref === push.ref);
		for (const ruleset of rulesets) {
			if (ruleset.target !== push.kind || !named(ruleset, push, defaultBranch)) continue;
			if (["always", "exempt"].includes(ruleset.current_user_can_bypass ?? "")) continue;
			for (const rule of ruleset.rules ?? []) {
				const why = refuses(rule, push, !exists);
				if (why) refusals.push(`${push.ref} (${push.step}) would be refused: ruleset "${ruleset.name}" (${ruleset.id}) ${why}; this account cannot bypass it`);
				if (!WEIGHED.has(rule.type)) unweighed.add(rule.type);
			}
		}
	}
	if (refusals.length) throw new Error(`The public repository would refuse what the release pushes, and nothing has been pushed yet: ${refusals.join("; ")}. Change the ruleset or the step before the go.`);
	const refs = pushes(desc).map((p) => p.ref.replace(/^refs\/(heads|tags)\//, "")).join(", ");
	return { status: "pass", detail: `${listed.length} rulesets in force on ${PUBLIC_REPO} accept ${refs} as pushed by this account${unweighed.size ? `; not weighed: ${[...unweighed].sort().join(", ")}` : ""}` };
}
