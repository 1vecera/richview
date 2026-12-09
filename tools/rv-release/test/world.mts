// Host reason (ARC-03): a release 32 in a temporary folder for the tests of the kept site baseline: the previous deploy's evidence, the board's answer ledger and the Worker's live history.
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { loadDescriptor } from "../lib/descriptor.mts";
import type { Deployment } from "../steps/worker-history.mts";

export const FIXTURE_32 = new URL("./fixtures/release-32.json", import.meta.url).pathname;

const MESSAGE = "richview-site 8eb43185-cf9a-4974-bec4-4cd5f4758cdf";
/** Daniel's answer to the failed live check, as the board recorded it on 26 Nov (the failed deploy finished at 00:26 that morning). */
export const KEEP = { at: "2026-11-26T13:30:02+00:00", ask: "richview-ai-keep-or-rollback-33", option: "keep", label: "Keep candidate/33 on richview.ai; the fix and app.richview.ai come with the next candidate", note: "Daniel, relayed by the chief of staff", via: "chief-of-staff" };

export const FAILED_DEPLOY = {
	candidate: "candidate/33", commit: "2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2", version: "61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba",
	before: { version: "ffbd972b-952c-4deb-a8c9-aea3e5ad80b0" },
	liveChecks: [1, 2, 3].map((attempt) => ({ attempt, result: "fail", error: "Live route check failed or omitted coverage" })),
	result: "fail", error: "Live route check failed or omitted coverage", finished: "2026-11-26T00:26:19.683Z",
};
const ATTEMPT = { sha: "2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2", id: "full-20261125T152308Z-2c220f5929", candidate: "candidate/33", prior: "ffbd972b-952c-4deb-a8c9-aea3e5ad80b0", priorDeployment: "14bcb9b1-5e5d-4df2-8f11-9e87f3f4b4bc", message: MESSAGE };

/** The Worker's deployments as `wrangler deployments list` shows them after release 31's deploy, newest first. */
export const LISTING = (): Deployment[] => [
	{ id: "325251fe-79c8-4fa0-af83-d3f8a377a317", created_on: "2026-11-26T00:22:35.934653Z", versions: [{ version_id: "61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba", percentage: 100 }], annotations: { "workers/message": MESSAGE, "workers/triggered_by": "deployment" } },
	{ id: "14bcb9b1-5e5d-4df2-8f11-9e87f3f4b4bc", created_on: "2026-11-24T15:32:59.612486Z", versions: [{ version_id: "ffbd972b-952c-4deb-a8c9-aea3e5ad80b0", percentage: 100 }], annotations: { "workers/message": "richview-site fba3dd1f-9ce3-4ec9-9604-268dcfed0d3f" } },
	{ id: "46d7631b-a08b-405f-a338-d38bb06af1ad", created_on: "2026-11-23T10:00:00.000000Z", versions: [{ version_id: "e742a801-7cad-45c1-9e58-e82660dc7996", percentage: 100 }], annotations: {} },
];

type Options = {answers?: object[] | null; deploy?: object | null; attempt?: object | null; journal?: string[]; strict?: boolean; declared?: boolean};

/**
 * release 32's folder, its previous release's journal and the failed deploy's record, in a temporary repository. `answers: null` writes no ledger;
 * `strict` makes the previous release's evidence the complete record of a deploy that passed (the ordinary baseline).
 */
export function buildWorld({ answers = [KEEP], deploy = FAILED_DEPLOY, attempt = ATTEMPT, journal = ["FINAL\t2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2", "BEFORE_WORKER\tffbd972b-952c-4deb-a8c9-aea3e5ad80b0", "ok-40-dry-run\tyes"], strict = false, declared = true }: Options = {}) {
	const repo = mkdtempSync(join(tmpdir(), "rvworld-"));
	const releases = join(repo, "tmp/team/launch/d16/launch"), release = join(releases, "release-32"), previous = join(releases, "release-31/go-record-2c220f59");
	const here = join(release, "go-record-93a38942");
	for (const dir of [here, previous, join(repo, "tmp/team/launch/restage/site-deploy-33")]) mkdirSync(dir, { recursive: true });
	const raw = JSON.parse(JSON.stringify(loadDescriptor(FIXTURE_32)));
	if (!declared) delete raw.worker.keptAfterFailedCheck;
	delete raw.dir; delete raw.journal; delete raw.file; delete raw.number;
	const descriptorFile = join(release, "release.json");
	writeFileSync(descriptorFile, `${JSON.stringify({ ...raw, dir: release })}\n`);
	const json = (file: string, value: object | null) => value && writeFileSync(file, `${JSON.stringify(value)}\n`);
	json(join(repo, raw.previous.siteDeploy), strict ? { ...FAILED_DEPLOY, result: "pass", http: "pass", error: undefined, finished: FAILED_DEPLOY.finished } : deploy);
	json(join(previous, "worker-attempt.json"), attempt);
	writeFileSync(join(previous, "steps.tsv"), `${[...journal, ...(strict ? ["NEW_WORKER\t61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba", "ok-41-deploy\tyes", "ok-42-verify\tyes"] : [])].join("\n")}\n`);
	if (strict) json(join(previous, "worker-history-observed.json"), { attempt: MESSAGE, deployment: "325251fe-79c8-4fa0-af83-d3f8a377a317", from: "61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba" });
	const ledger = join(repo, "answers.jsonl");
	if (answers) writeFileSync(ledger, `${answers.map((row) => JSON.stringify(row)).join("\n")}\n`);
	return { repo, release, here, previous, ledger, descriptorFile, desc: { ...loadDescriptor(descriptorFile) }, raw };
}

let counter = 0;
/** Point the kit at this world's ledger (and nothing at Daniel's real one). */
export function useLedger(world: ReturnType<typeof buildWorld>) { process.env.RV_ANSWERS_LEDGER = world.ledger; }
/** The Worker history tool as this world's descriptor configures it: the module reads RV_RELEASE_DESCRIPTOR and RV_REPO once, when it loads. */
export async function historyFor(world: ReturnType<typeof buildWorld>) {
	useLedger(world);
	process.env.RV_RELEASE_DESCRIPTOR = world.descriptorFile;
	process.env.RV_REPO = world.repo;
	return (await import(`../steps/worker-history.mts?world=${counter++}`)) as typeof import("../steps/worker-history.mts");
}

// ---- The second class of failure a keep covers: the deploy passed, and the kit's 42-verify then failed only on the playing home pictures (release 37's deploy of candidate/39). ----

/** The deploy record of such a deploy: the upload and the deployer's own live route check passed. */
export const PASSED_DEPLOY = { ...FAILED_DEPLOY, result: "pass", http: "pass", error: undefined, liveChecks: [{ attempt: 1, at: "2026-11-26T00:26:19.105Z", result: "pass" }], finished: "2026-11-26T00:26:19.683Z" };
/** When 42-verify failed (failures.tsv keeps whole seconds), and Daniel's keep of it, later. */
export const PICTURES_FAILED_AT = "2026-11-26T00:29:41Z";
export const KEEP_PICTURES = { ...KEEP, at: "2026-11-26T09:25:00+00:00" };
const PAGES = ["docs-charts", "docs-gallery-longer-lives", "docs", "home", "install", "privacy", "showcase-openai-vs-anthropic"];
export const PICTURE_NAMES = PAGES.flatMap((page) => [1440, 390].map((width) => `${width}-${page}.png`)).sort();

type Failure = {
	/** The pictures whose live bytes differ from the staged ones. */ differ?: string[];
	/** Make a `staged-stills` folder, as the kit that compares the home page as a still does. */ stills?: boolean;
	/** What gate-browser.json says, or null for none. */ gate?: string | null;
	/** The engines whose mount check left a record. */ mounts?: string[];
	/** The text of failures.tsv. */ failures?: string;
};

/** The evidence of a failed 42-verify in the previous release's journal: the two sets of pictures, the browser smoke and mount checks that ran before the comparison, and the failure row. */
export function writePicturesFailure(previous: string, { differ = ["1440-home.png", "390-home.png"], stills = false, gate = "pass", mounts = ["chromium", "firefox"], failures = `${PICTURES_FAILED_AT}\t2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2\t42-verify\t1\n` }: Failure = {}) {
	for (const folder of ["staged-captures", "site-smoke"]) mkdirSync(join(previous, folder), { recursive: true });
	for (const name of PICTURE_NAMES) {
		writeFileSync(join(previous, "staged-captures", name), `staged ${name}`);
		writeFileSync(join(previous, "site-smoke", name), differ.includes(name) ? `a later frame of ${name}` : `staged ${name}`);
	}
	if (stills) mkdirSync(join(previous, "staged-stills"), { recursive: true });
	if (gate !== null) writeFileSync(join(previous, "gate-browser.json"), `${JSON.stringify({ status: gate, pages: [] })}\n`);
	for (const engine of mounts) { mkdirSync(join(previous, `mount-${engine}`), { recursive: true }); writeFileSync(join(previous, `mount-${engine}`, "record.json"), "{}\n"); }
	writeFileSync(join(previous, "failures.tsv"), failures);
}

/** release 32's folder with the previous deploy as release 37's was: passed, its Worker recorded, 42-verify failed on the home pictures, and Daniel's keep after it. */
export function picturesWorld({ failure = {}, ...options }: Options & { failure?: Failure } = {}) {
	const world = buildWorld({
		answers: [KEEP_PICTURES], deploy: PASSED_DEPLOY,
		journal: ["FINAL\t2c220f5929aca0cc0b59cdae0a11d5b77b9a2db2", "BEFORE_WORKER\tffbd972b-952c-4deb-a8c9-aea3e5ad80b0", "ok-40-dry-run\tyes", "NEW_WORKER\t61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba", "ok-41-deploy\tyes"],
		...options,
	});
	writePicturesFailure(world.previous, failure);
	// What the writer observed of the deploy, which release 37's journal has too: the ordinary check reads it before it finds the missing `ok-42-verify`.
	writeFileSync(join(world.previous, "worker-history-observed.json"), `${JSON.stringify({ attempt: MESSAGE, deployment: "325251fe-79c8-4fa0-af83-d3f8a377a317", from: "61f5b99a-c50c-4330-ba37-c8ac7b1ae5ba" })}\n`);
	return world;
}
