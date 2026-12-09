// Host reason (ARC-03): a release on disk, in a temporary home folder, for the tests that run the kit's own bash steps with the real lib.sh:
// the descriptor, a git repository holding the candidate, the journal, the deploy worktree with a stand-in Wrangler, and a stand-in curl.
// Nothing here reaches the real gate store, the real release folders or the network: every path and the whole environment are built from scratch.
import { execFileSync, spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, mkdtempSync, realpathSync, symlinkSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { FIXTURE } from "./harness.mts";
import { loadDescriptor } from "../lib/descriptor.mts";

const ROOT = new URL("../", import.meta.url).pathname;
export const STEPS = join(ROOT, "steps");
const GATE = new URL("../../rv-gate", import.meta.url).pathname;
const sha256 = (data: string | Buffer) => createHash("sha256").update(data).digest("hex");

export const IDS = {
	/** The Worker version the previous candidate left, and the deployment that made it live. */
	prior: "ffbd972b-952c-4deb-a8c9-aea3e5ad80b0", priorDeployment: "14bcb9b1-5e5d-4df2-8f11-9e87f3f4b4bc",
	/** The Worker version this release's deploy made live, its deployment, and the restoring deployment a rollback makes. */
	next: "11111111-2222-3333-4444-555555555555", nextDeployment: "22222222-2222-3333-4444-555555555555", restoreDeployment: "33333333-2222-3333-4444-555555555555",
	older: "46d7631b-a08b-405f-a338-d38bb06af1ad",
	message: "richview-site 9a8b7c6d-0000-4000-8000-000000000001",
};
export const HOMEPAGE = "<html>the previous candidate's home page</html>\n";
const ago = (minutes: number) => new Date(Date.UTC(2026, 11, 8, 8, 0) - minutes * 60_000).toISOString();

/** `wrangler deployments list --json`, newest first: before a rollback, and after the restoring deployment. */
export const listing = (restored: boolean) => [
	...(restored ? [{ id: IDS.restoreDeployment, created_on: ago(-5), versions: [{ percentage: 100, version_id: IDS.prior }], annotations: { "workers/message": "Restore reviewed Worker" } }] : []),
	{ id: IDS.nextDeployment, created_on: ago(0), versions: [{ percentage: 100, version_id: IDS.next }], annotations: { "workers/message": IDS.message } },
	{ id: IDS.priorDeployment, created_on: ago(60), versions: [{ percentage: 100, version_id: IDS.prior }], annotations: {} },
	{ id: "44444444-2222-3333-4444-555555555555", created_on: ago(120), versions: [{ percentage: 100, version_id: IDS.older }], annotations: {} },
];

/** The journal of a release whose site deploy has run and whose live check has just failed: what the automatic rollback starts from. */
const JOURNAL = (final: string, full: string) => [
	["FINAL", final], ["R", full], ["M", "a".repeat(64)], ["CANDIDATE", "candidate/33"], ["PACKET", "/x/website-review.md"], ["PACKET_SHA", "b".repeat(64)],
	["DRY_SHA", "c".repeat(64)], ["BEFORE_WORKER", IDS.prior], ["NEW_WORKER", IDS.next], ["ok-14-private-prod", "yes"], ["ok-41-deploy", "yes"],
];

/** The shell scripts that stand in for Wrangler (a state folder holds which listing it shows, and what it was asked to do) and for curl (it prints one file). */
const WRANGLER = `#!/bin/bash
state=$RV_FAKE_STATE
echo "$*" >> "$state/wrangler-calls"
case "$1 $2" in
  "deployments list") cat "$state/listing-$(cat "$state/phase").json";;
  "versions view") printf '{"id":"%s","annotations":{"workers/message":"%s"}}\\n' "$3" "$(cat "$state/message")";;
  "rollback "*) echo "$*" > "$state/rollback-args"; echo 2 > "$state/phase";;
  *) echo "unexpected wrangler call: $*" >&2; exit 9;;
esac
`;
const CURL = `#!/bin/bash
echo "$*" >> "$RV_FAKE_STATE/curl-calls"
cat "$RV_FAKE_STATE/homepage"
`;
const sh = (path: string, text: string) => { mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, text, { mode: 0o755 }); chmodSync(path, 0o755); };

/**
 * Build the release. `step(name, args, extraEnv)` runs one kit step (`steps/<name>.sh`) in it, as a child process with no terminal,
 * the way the orchestrator runs a promoted release's steps, and returns its status and output.
 */
export function kitWorld() {
	const home = realpathSync(mkdtempSync(join(tmpdir(), "rvkit-")));
	const repo = join(home, "code/richview"), release = join(repo, "tmp/team/launch/d16/launch/release-x"), previous = join(dirname(release), "release-30");
	mkdirSync(release, { recursive: true });
	execFileSync("git", ["init", "-q", repo]);
	writeFileSync(join(repo, "Cargo.toml"), '[workspace.package]\nversion = "3.0.0"\n');
	const git = (...args: string[]) => execFileSync("git", ["-C", repo, "-c", "user.name=Kit test", "-c", "user.email=kit@example.test", ...args], { encoding: "utf8" }).trim();
	git("add", "Cargo.toml"); git("commit", "-qm", "candidate");
	const final = git("rev-parse", "HEAD"), full = `full-20261125T152308Z-${final.slice(0, 10)}`;
	mkdirSync(join(repo, "tools"), { recursive: true });
	symlinkSync(GATE, join(repo, "tools/rv-gate")); // the Worker tool loads the gate's lock helpers from the repository it is given

	// The previous candidate's retained build manifest: the descriptor binds its digest, and it names the home page the rolled-back Worker must serve.
	const base = JSON.parse(JSON.stringify(loadDescriptor(FIXTURE)));
	for (const key of ["dir", "journal", "file", "number"]) delete base[key];
	const manifest = `${JSON.stringify({ mode: "full", inputs: { commit: base.old, dirty: false }, outputs: { "checkout:dist/web/index.html": { sha256: sha256(HOMEPAGE) } } })}\n`;
	const retained = join(previous, base.previous.retainedFull, "build-manifest.json");
	mkdirSync(dirname(retained), { recursive: true });
	writeFileSync(retained, manifest);
	const descriptor = join(release, "release.json");
	writeFileSync(descriptor, `${JSON.stringify({ ...base, final, full, worker: { ...base.worker, manifestSha256: sha256(manifest) } })}\n`);

	// The journal and the attempt record the deploy wrote; the deploy worktree with its Wrangler; the stand-ins for node and curl.
	const here = join(release, `go-record-${final.slice(0, 8)}`);
	mkdirSync(join(here, "parts"), { recursive: true, mode: 0o700 });
	writeFileSync(join(here, "steps.tsv"), JOURNAL(final, full).map(([key, value]) => `${key}\t${value}\n`).join(""));
	writeFileSync(join(here, "go-01.json"), `${JSON.stringify({ at: "2026-12-08T08:14:17.665Z", words: "Daniel, 8 Dec: launch now", parts: ["windows", "prod", "site", "hosted", "public"] })}\n`);
	writeFileSync(join(here, "attempt-deploy"), "2026-12-08T08:14:30Z\n");
	writeFileSync(join(here, "worker-attempt.json"), `${JSON.stringify({ sha: final, id: full, candidate: "candidate/33", prior: IDS.prior, priorDeployment: IDS.priorDeployment, message: IDS.message })}\n`);
	const state = join(home, "fake-state"), worktree = join(repo, ".claude/worktrees/site-deploy-33");
	mkdirSync(state, { recursive: true });
	for (const [name, text] of [["phase", "1\n"], ["message", IDS.message], ["homepage", HOMEPAGE], ["listing-1.json", JSON.stringify(listing(false))], ["listing-2.json", JSON.stringify(listing(true))]]) writeFileSync(join(state, name), text);
	sh(join(worktree, "node_modules/.bin/wrangler"), WRANGLER);
	writeFileSync(join(worktree, "wrangler.toml"), 'name = "richview-teaser"\n');
	sh(join(home, "tmp/richview-rewrite/node-v26.5.0/bin/node"), `#!/bin/sh\n[ "$1" = --version ] && { echo v26.5.0; exit 0; }\nexec "${process.execPath}" "$@"\n`);
	sh(join(home, "fake-bin/curl"), CURL);
	mkdirSync(join(home, ".local/share/richview-gate"), { recursive: true });
	mkdirSync(join(home, "provider"), { recursive: true });
	writeFileSync(join(home, "provider/sign-in-aws-config"), "[default]\ncli_history = disabled\n");

	// A rollback step must never touch the real home: everything it reads or locks is below this one.
	const env = { PATH: `${join(home, "fake-bin")}:${process.env.PATH}`, HOME: home, TMPDIR: tmpdir(), LANG: "C", RV_RELEASE_REPO: repo, RV_RELEASE_FINAL: final, RV_RELEASE_DESCRIPTOR: descriptor, RV_RELEASE_DIR: release,
		RV_HOSTED_PROVIDER: join(home, "provider"), RV_FAKE_STATE: state, GIT_CONFIG_GLOBAL: "/dev/null" };
	if (!env.HOME.startsWith(tmpdir()) && !env.HOME.startsWith(realpathSync(tmpdir()))) throw Error("the kit world must live in a temporary home");
	return {
		home, repo, release, here, final, full, descriptor, state, env,
		step: (name: string, args: string[] = [], extra: Record<string, string> = {}) => spawnSync("bash", [join(STEPS, `${name}.sh`), ...args], { encoding: "utf8", env: { ...env, ...extra }, stdio: ["ignore", "pipe", "pipe"], timeout: 120_000 }),
	};
}
export type KitWorld = ReturnType<typeof kitWorld>;
