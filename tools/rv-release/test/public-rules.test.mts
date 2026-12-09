// Host reason (ARC-03): the check before any deploy that the public repository's rulesets accept what the public part pushes. Release 39 published its tag and
// then had its push of the new branch `cli-updates` refused (GH013, ruleset 27365657 "Prevent new non-main branches": creations restricted, no bypass).
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import test from "node:test";
import { loadParts } from "../lib/parts.mts";
import { BUILTIN, runBuiltin } from "../lib/predeploy.mts";
import { publicRules, pushes, PUBLIC_REPO, type Gh } from "../lib/rules.mts";
import { runRelease } from "../lib/run.mts";
import { renderPlan } from "../release.mts";
import { harness } from "./harness.mts";

const STEPS = new URL("../steps/", import.meta.url).pathname;
const desc = { tag: "v3.2.2" };
const base = `repos/${PUBLIC_REPO}`;

type Ruleset = { id: number; name: string; target: string; enforcement: string; current_user_can_bypass: string; bypass_actors: object[]; conditions: { ref_name: { include: string[]; exclude: string[] } }; rules: object[] };
/** The ruleset of release 39's refusal, as the rulesets API returns it, with what a test changes. */
const rule = (over: Partial<Ruleset> = {}): Ruleset => ({
	id: 27365657, name: "Prevent new non-main branches", target: "branch", enforcement: "active", current_user_can_bypass: "never", bypass_actors: [],
	conditions: { ref_name: { include: ["~ALL"], exclude: ["~DEFAULT_BRANCH"] } }, rules: [{ type: "creation" }], ...over,
});
/** A stand-in for `gh api`: the rulesets named, the refs that exist already, and a record of every path asked. */
function api(rulesets: Ruleset[], existing: string[] = ["refs/heads/main"]) {
	const asked: string[] = [];
	const gh: Gh = ([path]) => {
		asked.push(path);
		if (path === `${base}/rulesets?per_page=100`) return JSON.stringify(rulesets.map(({ id, name, target, enforcement }) => ({ id, name, target, enforcement })));
		const detail = path.match(/\/rulesets\/(\d+)$/);
		if (detail) return JSON.stringify(rulesets.find((r) => r.id === Number(detail[1])));
		if (path === base) return JSON.stringify({ default_branch: "main" });
		const refs = path.match(/\/git\/matching-refs\/(.+)$/);
		if (refs) return JSON.stringify(existing.filter((r) => r.startsWith(`refs/${refs[1]}`)).map((ref) => ({ ref })));
		throw new Error(`unexpected gh api ${path}`);
	};
	return { gh, asked };
}
const check = (rulesets: Ruleset[], existing?: string[]) => publicRules({ desc, deps: { gh: api(rulesets, existing).gh } });

test("a ruleset that restricts creating a branch refuses the check for the new cli-updates branch, naming the ruleset and the step, before anything is pushed", () => {
	assert.throws(() => check([rule()]), (error: Error) => {
		assert.match(error.message, /refs\/heads\/cli-updates \(34-update-manifest\) would be refused: ruleset "Prevent new non-main branches" \(27365657\) restricts creating the ref; this account cannot bypass it/);
		assert.doesNotMatch(error.message, /refs\/heads\/main|refs\/tags/, "main is not created and the tag is no branch");
		assert.match(error.message, /nothing has been pushed yet/);
		return true;
	});
	const explicit = rule({ conditions: { ref_name: { include: ["refs/heads/**"], exclude: ["refs/heads/main"] } } });
	assert.throws(() => check([explicit]), /refs\/heads\/cli-updates .* restricts creating the ref/, "the same rule written with explicit refs");
});

test("the same ruleset accepts cli-updates once the branch exists, and an account that can bypass it", () => {
	assert.equal(check([rule()], ["refs/heads/main", "refs/heads/cli-updates"]).status, "pass");
	for (const mode of ["always", "exempt"]) assert.equal(check([rule({ current_user_can_bypass: mode })]).status, "pass", mode);
	assert.throws(() => check([rule({ current_user_can_bypass: "pull_requests_only" })]), /cannot bypass/, "a bypass for pull requests does not cover a push");
});

test("only rulesets in force count, and only those that name the ref and the kind of ref the release writes", () => {
	const ignored = [rule({ enforcement: "disabled" }), rule({ id: 2, enforcement: "evaluate" }), rule({ id: 3, target: "push" }),
		rule({ id: 5, conditions: { ref_name: { include: ["refs/heads/feature/*"], exclude: [] } } })];
	const { gh, asked } = api(ignored);
	assert.equal(publicRules({ desc, deps: { gh } }).status, "pass");
	assert.ok(!asked.some((path) => /rulesets\/[12]$/.test(path)), "a ruleset not in force is not even read");
	assert.equal(check([rule({ id: 4, target: "tag", conditions: { ref_name: { include: ["~ALL"], exclude: [] } }, rules: [{ type: "update" }] })]).status, "pass", "a tag ruleset restricting updates does not refuse a tag that is created, or any branch");
	assert.throws(() => check([rule({ id: 6, conditions: { ref_name: { include: ["refs/heads/cli-*"], exclude: [] } } })]), /\(6\)/, "a glob that names it");
	assert.throws(() => check([rule({ target: "tag", conditions: { ref_name: { include: ["refs/tags/v*"], exclude: [] } } })]), /refs\/tags\/v3\.2\.2 \(30-release\) would be refused/, "a tag ruleset refuses the release's tag");
	assert.equal(check([rule({ target: "tag", conditions: { ref_name: { include: ["refs/tags/v*"], exclude: [] } } })], ["refs/heads/main", "refs/heads/cli-updates", "refs/tags/v3.2.2"]).status, "pass", "the creation rule does not apply to a tag that exists");
});

test("rules that route changes through pull requests, require signed commits or restrict updates refuse a push of the kit's unsigned commit to main and cli-updates", () => {
	const onAll = (rules: object[]) => rule({ conditions: { ref_name: { include: ["~ALL"], exclude: [] } }, rules });
	const existing = ["refs/heads/main", "refs/heads/cli-updates"];
	assert.throws(() => check([onAll([{ type: "pull_request" }])], existing), /refs\/heads\/main \(21-push\) .*pull request/);
	assert.throws(() => check([onAll([{ type: "update" }])], existing), /refs\/heads\/main \(21-push\) .*restricts updating the ref/);
	assert.throws(() => check([onAll([{ type: "required_signatures" }])], existing), /refs\/heads\/cli-updates \(34-update-manifest\) .*signed commits/);
	assert.throws(() => check([onAll([{ type: "required_status_checks" }])], existing), /refs\/heads\/main/);
	const harmless = check([onAll([{ type: "deletion" }, { type: "non_fast_forward" }, { type: "required_linear_history" }])], existing);
	assert.equal(harmless.status, "pass", "a ref that is pushed to by fast-forward and never deleted");
	assert.match(check([onAll([{ type: "workflows" }, { type: "max_file_size" }, { type: "branch_name_pattern" }])], existing).detail, /not weighed: branch_name_pattern, max_file_size, workflows/, "rules the check does not weigh are named");
});

/** The three rulesets the public repository had on 8 December 2026 after the exclusion of `cli-updates` (ruleset 27365657 at 10:26), as the API returned them. */
const LIVE = (excluded: string[]) => [
	rule({ conditions: { ref_name: { include: ["~ALL"], exclude: excluded } } }),
	rule({ id: 27365658, name: "Protect main history", conditions: { ref_name: { include: ["refs/heads/main"], exclude: [] } }, rules: [{ type: "deletion" }, { type: "non_fast_forward" }, { type: "required_linear_history" }] }),
	rule({ id: 27365661, name: "Protect release tags", target: "tag", conditions: { ref_name: { include: ["refs/tags/*", "refs/tags/**/*"], exclude: [] } }, rules: [{ type: "update" }, { type: "deletion" }] }),
];

test("the live rulesets of 8 December accept main, the tag and cli-updates once cli-updates is excluded from the creation ruleset, and refuse it while only main is excluded and cli-updates is missing", () => {
	const existing = ["refs/heads/main", "refs/heads/cli-updates"], tag = { tag: "v3.2.3" };
	const accepted = publicRules({ desc: tag, deps: { gh: api(LIVE(["refs/heads/main", "refs/heads/cli-updates"]), existing).gh } });
	assert.equal(accepted.status, "pass");
	assert.match(accepted.detail, /3 rulesets in force on .* accept main, v3\.2\.3, cli-updates as pushed by this account/);
	// With only main excluded, as at release 39, a cli-updates that does not exist yet is refused (the push creates it), and one that exists is not.
	assert.throws(() => publicRules({ desc: tag, deps: { gh: api(LIVE(["refs/heads/main"]), ["refs/heads/main"]).gh } }), /refs\/heads\/cli-updates \(34-update-manifest\) would be refused: ruleset "Prevent new non-main branches" \(27365657\)/);
	assert.equal(publicRules({ desc: tag, deps: { gh: api(LIVE(["refs/heads/main"]), existing).gh } }).status, "pass", "an existing branch needs no creation");
});

test("the check passes with no rulesets and names what it looked at; it reads and writes nothing else", () => {
	const { gh, asked } = api([]);
	const result = publicRules({ desc, deps: { gh } });
	assert.equal(result.status, "pass");
	assert.match(result.detail, /^0 rulesets in force on 1vecera\/richview accept main, v3\.2\.2, cli-updates/);
	assert.ok(asked.every((path) => path.startsWith(base)), "only the public repository is asked");
	assert.deepEqual(asked.filter((path) => path.includes("matching-refs")).sort(), [`${base}/git/matching-refs/heads/cli-updates`, `${base}/git/matching-refs/heads/main`, `${base}/git/matching-refs/tags/v3.2.2`]);
});

test("the checks stage of the public part holds it, the plan names it, and a refusal refuses that part before any deploy and leaves the others to run", async () => {
	const model = loadParts();
	assert.deepEqual(model.byId.get("public")!.checks!.filter((c) => c.builtin).map((c) => c.builtin), ["public-rules"]);
	assert.ok(BUILTIN["public-rules"], "the release's own registry has it");
	const h = harness({ builtin: { "public-rules": async () => ({ status: "fail", detail: "refs/heads/cli-updates would be refused" }) } });
	assert.match(renderPlan({ model, desc: h.desc, chosen: h.parts }), /checks: 18-stage, 19-kit, check public-rules/);
	const states = await runRelease({ model: h.model, desc: h.desc, chosen: h.parts, journal: h.journal, runner: h.runner, ctx: h.ctx, log: h.log });
	assert.equal(states.get("public")!.status, "refused");
	assert.match(states.get("public")!.reason, /check public-rules failed: refs\/heads\/cli-updates would be refused/);
	assert.ok(!h.calls.some((c) => c.startsWith("public:deploy")), "no push, release or manifest step ran");
	assert.equal(states.get("site")!.status, "passed");
	assert.equal(states.get("prod")!.status, "passed");
	const registry = await runBuiltin("public-rules", { desc: h.desc, journal: h.journal, repo: h.dir, scratch: h.dir, deps: { gh: api([rule()]).gh } });
	assert.equal(registry.status, "fail");
	assert.match(registry.detail, /34-update-manifest/);
});

test("the refs the check weighs are the refs the public part's steps write", () => {
	const code = (name: string) => readFileSync(join(STEPS, `${name}.sh`), "utf8").split("\n").filter((line) => !line.trimStart().startsWith("#")).join("\n");
	assert.match(code("21-push"), /HEAD:refs\/heads\/main/);
	assert.match(code("30-release"), /gh release create "\$TAG" -R 1vecera\/richview/);
	assert.match(code("34-update-manifest"), /ref=refs\/heads\/cli-updates/);
	assert.deepEqual(pushes(desc).map((p) => [p.ref, p.step]), [["refs/heads/main", "21-push"], ["refs/tags/v3.2.2", "30-release"], ["refs/heads/cli-updates", "34-update-manifest"]]);
	// No other deploy step pushes to the public repository (the recovery steps do, with Daniel's words).
	const pushing = readdirSync(STEPS).filter((n) => n.endsWith(".sh") && !n.startsWith("recover-") && /\bpush\b[^\n]*\$PUBLIC|PUBLIC[^\n]*\bpush\b/.test(code(n.slice(0, -3)))).map((n) => n.slice(0, -3)).sort();
	assert.deepEqual(pushing, ["21-push", "34-update-manifest"]);
});
