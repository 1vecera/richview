// Host reason (ARC-03): assemble a release folder from the promoted source and the receipts of the release it replaces.
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync, appendFileSync, mkdtempSync, renameSync, rmSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { homedir } from "node:os";
import { checkKeptOffline, latestAnswer } from "./baseline.mts";
import { loadDescriptor, parseDescriptor, type DescriptorInput, type KeptAfterFailedCheck } from "./descriptor.mts";
import { parseSteps } from "./journal.mts";
import { readmeChain } from "./readme.mts";

export const releaseRoot = (repo: string) => join(repo, "tmp/team/launch/d16/launch");
const json = (file: string) => JSON.parse(readFileSync(file, "utf8"));
const read = (file: string) => readFileSync(file, "utf8");
const git = (repo: string, ...args: string[]) => execFileSync("git", args, {cwd: repo, encoding: "utf8"}).trim();
const gitRefs = (repo: string) => new Map(git(repo, "ls-remote", "--heads", "origin", "pre-prod", "prod", "candidate/*").split("\n").map(line => {
	const [sha, ref] = line.split("\t"); return [ref.replace("refs/heads/", ""), sha];
}));

export function recordCeiling(d: DescriptorInput, ledger = join(homedir(), "tmp/richview-rewrite/status/answers.jsonl")) {
	const {ask, yes, ceilingUsd} = d.windows;
	if (ceilingUsd !== 3 || ask !== `windows-ceiling-${d.final}`) throw Error("Unexpected standing Windows ceiling");
	const prior = read(ledger).trim().split("\n").filter(Boolean).map(line => JSON.parse(line)).filter(row => row.ask === ask);
	// A later operator refusal always wins in the cost guard. Never overwrite or reissue the answer.
	if (prior.length) return;
	appendFileSync(ledger, JSON.stringify({at: new Date().toISOString(), ask, option: ceilingUsd.toFixed(2), label: yes,
		note: `Standing instruction of 3 Dec 2026 for the promoted full. ${d.candidate} ${d.final}, ${d.full}, up to USD ${ceilingUsd} total for the Windows build and checks.`, via: "full-promotion"}) + "\n");
}

/**
 * Daniel's keep for a site deploy that its journal never recorded as verified (no `ok-42-verify`): the board's answer to `richview-ai-keep-or-rollback-<candidate number>`,
 * option "keep", as the descriptor will name it. Whether the deploy's failure is one a keep covers, and whether the Worker live is that deploy's, are checked by checkKeptOffline
 * (here, once the descriptor is built, and again by the site's checks) and by the dry run.
 */
function keptAnswer(previous: {number: number; candidate: string; name: string}, ledger?: string): KeptAfterFailedCheck {
	const ask = `richview-ai-keep-or-rollback-${previous.number}`, answer = latestAnswer(ask, ledger);
	if (answer?.option !== "keep") throw Error(`The previous release is incomplete (ok-42-verify): ${previous.candidate}'s site deploy in ${previous.name} was never recorded as verified. Record Daniel's answer ${ask} with the option "keep" in the board's ledger to prepare on it, or reconcile that release's site part first.${answer ? ` His latest answer is "${answer.option}".` : ""}`);
	return {ask, option: answer.option, label: answer.label};
}

export function promotedDescriptor(repo: string, full: string, evidence: string, refs = gitRefs(repo), ledger?: string) {
	if (!/^full-\d{8}T\d{6}Z-[0-9a-f]{10}$/.test(full)) throw Error("An exact full receipt is required");
	const receipt = json(join(evidence, "receipts", full + ".json")), note = json(join(evidence, "receipts", full + ".promotion.json"));
	const {commit: final, prod: old} = receipt;
	if (receipt.id !== full || receipt.kind !== "full" || receipt.result !== "pass" || receipt.cancelled || !/^[0-9a-f]{40}$/.test(final) ||
		!full.endsWith("-" + final.slice(0, 10)) || note.kind !== "promotion" || (note.coveredBase ?? note.base) !== old || note.receipt !== full || note.commit !== final || note.tree !== receipt.tree ||
		git(repo, "rev-parse", final + "^{tree}") !== receipt.tree || refs.get("pre-prod") !== final || refs.get("prod") !== old || final === old)
		throw Error("Release preparation requires the promoted, unreleased full at current pre-prod and prod base");
	const root = releaseRoot(repo);
	const releases = readdirSync(root).filter(name => /^release-\d+$/.test(name)).sort((a, b) => Number(b.slice(8))-Number(a.slice(8)));
	const descriptors = releases.map(name => join(root, name, "release.json")).filter(existsSync).map(loadDescriptor);
	const existing = descriptors.find(d => d.final === final);
	if (existing) {
		if (existing.full !== full || existing.old !== old || existing.preparation !== "promoted-full") throw Error("This source already has a different release journal. Reconcile before any spend.");
		return existing;
	}
	const previous = descriptors.find(d => d.final === old && existsSync(join(d.journal, "steps.tsv")));
	if (!previous) throw Error("Missing the release descriptor for the current prod base");
	const steps = parseSteps(read(join(previous.journal, "steps.tsv")));
	for (const key of ["ok-33-windows", "ok-reopen-signup-after-privacy"])
		if (steps.get(key) !== "yes") throw Error(`The previous release is incomplete (${key}). Reconcile its part baselines first.`);
	// A site deploy that was never verified is the baseline only as one Daniel kept (lib/baseline.mts): his answer is named in the descriptor, and the checks refuse without it.
	const kept = steps.get("ok-42-verify") === "yes" ? undefined : keptAnswer(previous, ledger);
	const seen = json(join(previous.journal, "worker-history-observed.json")), attempt = json(join(previous.journal, "worker-attempt.json"));
	// Public main is the previous release's seed, or the last README commit recorded on it (lib/readme.mts): this release's seed builds on that,
	// and its seed review compares against the scans in that commit's record. The previous tag stays on the seed.
	const seed = steps.get("SEED")!, readme = readmeChain(root, seed).at(-1);
	const name = "release-" + (Number(releases[0].slice(8)) + 1), dir = join(root, name);
	const candidates = [...refs.keys()].filter(k => /^candidate\/[1-9]\d*$/.test(k)).sort((a,b) => Number(b.slice(10))-Number(a.slice(10)));
	const latest = candidates[0];
	const candidate = latest && refs.get(latest) === final ? latest : "candidate/" + (Number(latest?.slice(10) ?? 0) + 1);
	const version = /^version = "([0-9.]+)"$/m.exec(git(repo, "show", final + ":Cargo.toml"))?.[1];
	if (!version) throw Error("Missing workspace version");
	const oldVersion = previous.tag.slice(1).split(".").map(Number), binary = version.split(".").map(Number);
	const newer = binary.findIndex((v,i) => v !== oldVersion[i]);
	const tag = newer >= 0 && binary[newer] > oldVersion[newer] ? "v"+version : `v${oldVersion[0]}.${oldVersion[1]}.${oldVersion[2]+1}`;
	const raw: DescriptorInput = {schema: 1, preparation: "promoted-full", name, candidate, oldCandidate: previous.candidate, tag, previousTag: previous.tag,
		old, final, full, binaryVersion: version, publicBefore: readme?.public ?? seed, ...(readme && {publicBeforeScans: readme.folder, previousSeed: seed}), oldWorker: seen.from, route: "B", windowsScope: "combined",
		windows: {ask: "windows-ceiling-"+final, ceilingUsd: 3, yes: `Windows build and checks for ${candidate} ${tag} may spend up to 3 USD in total`, no: `No Windows spend for ${candidate}`},
		notes: "release-notes.md", assets: "release-assets.tsv", previousAssetCount: read(join(previous.journal, "stage.tsv")).trim().split("\n").length,
		worker: {baselineDeployment: seen.deployment, firstWorker: attempt.prior, firstDeployment: attempt.priorDeployment, manifestSha256: steps.get("M")!},
		previous: {release: previous.name, journal: "go-record-"+old.slice(0,8), retainedFull: "retained-full/"+previous.full, updateSnapshot: steps.get("S_UPDATE"),
			siteDeploy: relative(repo, join(previous.dir, "site-deploy-"+previous.number, "deploy.json"))},
		hosted: {stack: previous.hosted.stack, volume: previous.hosted.volume}, hosts: previous.hosts, pins: {...previous.pins, dockerRelease: previous.name},
	};
	if (kept) raw.worker.keptAfterFailedCheck = kept;
	const file = join(dir, "release.json");
	parseDescriptor(raw, file);
	// Refuse at preparation, before anything is spent, when the kept baseline's paper half does not hold (the same code the site's checks run).
	if (kept) checkKeptOffline({desc: raw, releaseDir: dir, repo, ledger});
	const staging = mkdtempSync(join(root, ".prepare-"));
	try {
		for (const path of [previous.pins.controllerHashes, "previous/host-on.tsv", "lenovo-bin/docker"]) {
			mkdirSync(dirname(join(staging, path)), {recursive: true});
			copyFileSync(join(previous.dir,path), join(staging,path));
		}
		const changes = git(repo, "diff", "--stat", old, final);
		writeFileSync(join(staging, "visitor-table.md"), `## Candidate changes\n\n${candidate} replaces ${previous.candidate}. The staged website and its claims are included in the release packet.\n\n\`\`\`\n${changes}\n\`\`\`\n`);
		// Only public-facing paths in release notes. Private commit subjects may contain issue identifiers.
		writeFileSync(join(staging, raw.notes), `# RichView ${tag.slice(1)}\n\nThis release includes the CLI, installers and editor extensions for macOS, Linux and Windows.\n`);
		writeFileSync(join(staging, "release.json"), JSON.stringify(raw, null, 2)+"\n", {flag:"wx", mode:0o600});
		renameSync(staging, dir);
	} finally { rmSync(staging, {recursive: true, force: true}); }
	return loadDescriptor(file);
}
