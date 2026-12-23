#!/usr/bin/env node
// Host reason (ARC-03): prepare a promoted full and deploy its reviewed parts on one go (DEL-83).
//
//   node tools/rv-release/release.mjs plan   --release <release.json> [--parts windows,prod,site,hosted,public]
//   node tools/rv-release/release.mjs run    --release <release.json> --go "<Daniel's words and date>" [--parts ...] [--first-failure-stops]
//   node tools/rv-release/release.mjs run    --release <release.json> --stub --replay <recorded steps.tsv> --scratch <folder> [--go "<words>"]
//   node tools/rv-release/release.mjs report --release <release.json>
//   node tools/rv-release/release.mjs go-text --release <release.json> --part <part>      (the kit's outward steps call this)
//   node tools/rv-release/release.mjs readme [--source <commit>] [--go "<Daniel's words and date>"] [--message "<one line>"]   (dev's README to public main, no release)
//   node tools/rv-release/release.mjs readme --adopt <public commit> --source <commit> --go "<words>"   (record a README commit pushed by hand)
//   node tools/rv-release/release.mjs review-check --release <release.json> --key <key> --old <commit> --paths a,b [--section]   (a recorded review of a source change; --section prints the packet section of a behaviour change instead)
//
// `prepare --receipt FULL` uses the recorded Windows ceiling. `run --go` deploys the prepared candidate.
// `--stub` replaces kit steps and edge checks with local fixtures.
// `--first-failure-stops` ends the release at the first part that fails or is refused: no later step of any part runs.
import { existsSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
import { loadDescriptor, partBase } from "./lib/descriptor.mts";
import { loadParts, selectParts, selectable, STAGES } from "./lib/parts.mts";
import { promotedDescriptor, recordCeiling, releaseRoot } from "./lib/promoted.mts";
import { savePreparation, checkPreparation } from "./lib/packet.mts";
import { leaseReleaseBuild } from "../rv-gate/lib/target.mts";
import { acquireLock, evidenceDir } from "../rv-gate/lib/store.mts";
import { atomic, openJournal } from "./lib/journal.mts";
import { validateWords, verifiedGo } from "./lib/go.mts";
import { observedWorker, kitEnvironment, kitRunner, stubRunner, KIT_DIR } from "./lib/kit.mts";
import { runRelease } from "./lib/run.mts";
import { renderReport } from "./lib/report.mts";
import { changeEvidence, checkReview } from "./lib/review.mts";
import { readmeRoute } from "./lib/readme.mts";

import type { ReleaseDescriptor } from "./lib/descriptor.mts";
import type { Journal } from "./lib/journal.mts";
import type { PartsModel, Step, Builtin } from "./lib/parts.mts";
import type { PartState } from "./lib/run.mts";

const USAGE = `Usage: release.mjs <prepare --receipt FULL|plan|run|report|go-text|review-check|readme> [--release] <release.json> [--parts a,b] [--go "<words>"] [--first-failure-stops] [--stub --replay <steps.tsv> --scratch <dir>] [--part <id> [--stage prepare|deploy]] [--key <review> --old <commit> --paths a,b [--section]] [--kit <dir>] [--repo <dir>]`;
function fail(message: string, code = 2): never { process.stderr.write(`${message}\n`); process.exit(code); };

/** The plan: every part in its fixed order with its stages, gates and rollback, as the lead reads it to Daniel. */
export function renderPlan({ model, desc, chosen, journal }: {model: PartsModel; desc: ReleaseDescriptor; chosen: string[]; journal?: Journal}) {
	const lines = [`Release ${desc.tag} of ${desc.candidate} ${desc.final} (full ${desc.full}); it replaces ${desc.oldCandidate} ${desc.old.slice(0, 10)}.`, desc.preparation === "promoted-full" ? `Selected parts: ${chosen.join(", ")}. Preparation runs at promotion. The go starts deployment.` : `Parts chosen, in the fixed order: ${chosen.join(", ")}.`, ""];
	for (const part of model.parts) {
		if (!part.selectable && !part.always && !part.implicitFor?.some((id) => chosen.includes(id))) continue;
		if (part.selectable && !chosen.includes(part.id)) { lines.push(`- ${part.title}: left out`); continue; }
		const step = (s: Step | Builtin) => s.builtin ? `check ${s.builtin}` : `${s.step}${(s as Step).args.length ? ` ${(s as Step).args.join(" ")}` : ""}${(s as Step).outward ? ` [${(s as Step).outward}]` : ""}`;
		const stages = STAGES.filter((k) => part[k]?.length).map((k) => `${k}${(part.gated ?? []).includes(k) && !(desc.preparation === "promoted-full" && k === "prepare") ? " (needs the go)" : ""}: ${part[k]!.map(step).join(", ")}`);
		const prior = journal?.readPart(part.id);
		lines.push(`- ${part.title}${part.needs.length ? ` (needs ${part.needs.join(", ")})` : ""}${prior?.status === "passed" ? " — passed in an earlier run" : ""}`, ...stages.map((s) => `    ${s}`));
		// A part that replaces something other than the rest of the release does says so, and so does a site baseline Daniel kept after its live check failed.
		const base = partBase(desc, part.id);
		if (base.old !== desc.old) lines.push(`    replaces: ${base.oldCandidate} ${base.old.slice(0, 10)} (${base.previous.release}), not ${desc.oldCandidate} ${desc.old.slice(0, 10)} like the other parts`);
		if (part.id === "site" && desc.worker.keptAfterFailedCheck) lines.push(`    baseline: ${desc.oldCandidate}'s Worker ${desc.oldWorker.slice(0, 8)}, kept after its live check failed (Daniel's answer ${desc.worker.keptAfterFailedCheck.ask}; the checks refuse without it)`);
		if (part.id === "public" && desc.previousSeed && desc.previousSeed !== desc.publicBefore) lines.push(`    public main: README commit ${desc.publicBefore.slice(0, 10)} (${desc.publicBeforeScans}) on ${desc.previousTag}'s seed ${desc.previousSeed.slice(0, 10)}; the seed builds on it`);
		if (part.rollback) lines.push(`    rollback: ${part.rollback.title}${part.rollback.automatic ? ` — runs by itself if the checks after the deploy fail (${part.rollback.basis})` : part.rollback.command ? ` — needs Daniel's words (${part.rollback.words ?? "recovery"}): ${part.rollback.command}` : ""}`);
	}
	return lines.join("\n");
}

async function main() {
	const [command, ...argv] = process.argv.slice(2);
	if (!command || command === "--help" || command === "-h") fail(USAGE, command ? 0 : 2);
	if (command === "readme") return readme(argv);
	const { values } = parseArgs({ args: argv, options: { receipt: { type: "string" }, release: { type: "string" }, parts: { type: "string" }, go: { type: "string" }, stub: { type: "boolean" }, replay: { type: "string" }, scratch: { type: "string" }, part: { type: "string" }, stage: { type: "string" }, key: { type: "string" }, old: { type: "string" }, paths: { type: "string" }, section: { type: "boolean" }, kit: { type: "string" }, repo: { type: "string" }, "first-failure-stops": { type: "boolean" } }, allowPositionals: false });
	if (values.stub && (!values.release || !values.scratch || values.receipt)) fail("--stub requires an explicit descriptor and scratch folder");
	if (values.receipt && (command !== "prepare" || values.release)) fail("Use prepare --receipt FULL to prepare a promoted source");
	if (command === "prepare" && (values.go || values.parts)) fail("Preparation covers all parts and takes no production go");
	const mutating = command === "prepare" || command === "run" && !!(values.go || values.stub);
	if (mutating && !values.stub) process.once("exit", acquireLock("rv-release"));
	const commonRepo = () => dirname(execFileSync("git", ["rev-parse","--path-format=absolute","--git-common-dir"], { encoding: "utf8" }).trim());
	const hostRepo = values.repo ?? process.env.RV_RELEASE_REPO ?? (!values.release ? commonRepo() : undefined);
	const pointer = () => join(releaseRoot(hostRepo ?? commonRepo()), "current-release.json");
	const selected = !values.release && !values.receipt ? JSON.parse(readFileSync(pointer(), "utf8")) : undefined;
	const toolsCheckout = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
	if (command === "run" && values.go && selected && selected.tools !== toolsCheckout)
		fail(`Run from the prepared checkout named in ${pointer()} after reviewing its packet`);
	const desc = values.receipt ? promotedDescriptor(hostRepo!, values.receipt, evidenceDir())
		: loadDescriptor(values.release ?? selected.descriptor);
	if (!values.release && desc.preparation !== "promoted-full") fail("No promoted release is selected");
	if (command === "prepare" && desc.preparation !== "promoted-full") fail("Preparation requires a promoted-full descriptor");
	const model = loadParts();
	// The repository the release folder lives in (the kit derives its ROOT the same way): its deploy worktrees and kept builds are there.
	const repo = resolve(hostRepo ?? execFileSync("git", ["-C", desc.dir, "rev-parse", "--show-toplevel"], { encoding: "utf8" }).trim());
	if (command === "review-check") {
		// A change the kit would refuse, accepted only by a recorded review of exactly this pair of commits (lib/review.mts). Reads; writes nothing.
		if (!values.key || !values.old || !values.paths) fail("--key, --old and --paths are required.");
		try {
			const review = checkReview({ repo, releaseDir: desc.dir, key: values.key, paths: values.paths.split(",").filter(Boolean), old: values.old, final: desc.final });
			if (values.section) process.stdout.write(changeEvidence(desc.dir, values.key)?.section ?? ""); // after the check: the packet shows only a change the kit accepts
			else process.stdout.write(`Recorded review ${review.key}: ${review.old.commit.slice(0, 10)} ${review.old.digest} to ${review.new.commit.slice(0, 10)} ${review.new.digest}, ${review.verdict} (${review.method})${review.reason ? `: ${review.reason}` : ""}\n`);
		} catch (error) { fail((error as Error).message, 1); }
		return;
	}
	let here = desc.journal;
	if (values.stub) {
		if (!values.scratch) fail("--stub needs --scratch <folder> for the dry run's own journal.");
		here = join(resolve(values.scratch), `go-record-${desc.final.slice(0, 8)}`);
		if (resolve(here) === resolve(desc.journal)) fail("Choose a scratch journal outside the real release");
		mkdirSync(here, { recursive: true, mode: 0o700 });
		if (existsSync(desc.journal) && realpathSync(here) === realpathSync(desc.journal)) fail("Choose a scratch journal outside the real release");
		if (!existsSync(join(here, "steps.tsv"))) writeFileSync(join(here, "steps.tsv"), `FINAL\t${desc.final}\n`);
	}
	const journal = openJournal(here);
	if (mutating) {
		const claim = join(here, "runner.lock");
		mkdirSync(claim, {mode: 0o700});
		process.once("exit", () => rmSync(claim, {recursive:true, force:true}));
		writeFileSync(join(claim,"pid"), String(process.pid));
	}
	const passedBefore = new Set(model.parts.filter((p) => journal.readPart(p.id)?.status === "passed").map((p) => p.id));

	if (command === "go-text") {
		if (!values.part) fail("--part is required.");
		try { process.stdout.write(`${verifiedGo(journal, values.part, desc, { stubbed: !!values.stub, stage: values.stage ?? "deploy" })}\n`); } catch (error) { fail((error as Error).message, 1); }
		return;
	}
	if (command === "report") {
		const states = new Map(model.parts.map((p) => [p.id, journal.readPart(p.id)] as const).filter((entry): entry is readonly [string, PartState] => Boolean(entry[1])));
		process.stdout.write(renderReport({ desc, chosen: [...states.keys()], states, goEntries: journal.goEntries(), at: new Date().toISOString() }));
		return;
	}
	let chosen;
	try { chosen = selectParts(model, (values.parts ?? selectable(model).join(",")).split(",").map((s) => s.trim()).filter(Boolean), passedBefore); } catch (error) { fail((error as Error).message); }
	if (command === "plan") { process.stdout.write(`${renderPlan({ model, desc, chosen, journal })}\n`); return; }
	if (command !== "run" && command !== "prepare") fail(USAGE);

	if (command === "run" && values.go === undefined && !values.stub) {
		process.stdout.write(`${renderPlan({ model, desc, chosen, journal })}\n\nNo go: nothing was run, spent or changed. Give Daniel's own words and their date with --go "<words>".\n`);
		process.exitCode = 3;
		return;
	}
	const phase = command === "prepare" ? "prepare" : desc.preparation === "promoted-full" ? "deploy" : undefined;
	const all = selectable(model);
	if (phase && !values.stub && values.kit && resolve(values.kit) !== resolve(KIT_DIR)) fail("Use the release kit bound to the packet");
	if (phase && !values.stub) process.once("exit", leaseReleaseBuild({dir:join(homedir(),"tmp/richview-rewrite/bin-release"), commit:desc.final}).release);
	const operator = phase && !values.stub ? JSON.parse(readFileSync(join(homedir(), "tmp/richview-rewrite/release-operator.json"), "utf8")) : {};
	if (phase && !values.stub && (!operator.awsItem || !operator.resetAddress || !process.env.CARGO_TARGET_DIR))
		fail("Source the shared build environment and configure the Windows credential item and approved test mailbox");
	if (phase === "prepare" && !values.stub) {
		// Revalidate the recorded promotion on retries, even when called with an explicit descriptor.
		if (!values.receipt && promotedDescriptor(repo, desc.full, evidenceDir()).file !== desc.file) fail("Different descriptor registered for the promoted full");
		atomic(pointer(), JSON.stringify({descriptor: desc.file, tools: toolsCheckout, full: desc.full, final: desc.final})+"\n");
		if (journal.goEntries().length) fail("Deployment already started. Resume run from its journal.");
		if (existsSync(join(here,"prepared.json"))) {
			checkPreparation(desc, journal, all, false, operator.resetAddress);
			process.stdout.write(`Already prepared. Review ${join(here, "release-packet.md")}\n`);
			return;
		}
		recordCeiling(desc);
	}
	if (phase === "deploy") {
		if (!values.stub) {
			const preprod = execFileSync("git", ["ls-remote","origin","refs/heads/pre-prod"], {cwd:repo, encoding:"utf8"}).split("\t")[0];
			if (preprod !== desc.final) fail("The prepared candidate was superseded on pre-prod");
		}
		checkPreparation(desc, journal, all, !!values.stub, operator.resetAddress);
	}
	if (command === "run") {
		let words;
		try { words = validateWords(values.go ?? "Dry run: no go, every step stubbed (2026-01-01)"); } catch (error) { fail((error as Error).message); }
		const goName = journal.writeGo({ at: new Date().toISOString(), words, parts: chosen, ...(values.stub ? { stub: true } : {}) });
		if (phase === "deploy") {
			journal.save("DEPLOY_PARTS", chosen.join(","));
			journal.save("GO_DATE", journal.goEntries()[0].at.slice(0,10));
		}
		process.stdout.write(`${renderPlan({ model, desc, chosen, journal })}\n\nGo recorded in ${goName}.${values["first-failure-stops"] ? " The first failure stops the release: no later step of any part runs after it." : ""}\n\n`);
	}
	const stopOnFailure = !!values["first-failure-stops"];
	const scratch = join(here, "edge-scratch");
	const runner = values.stub
		? stubRunner({ journalFile: join(here, "steps.tsv"), recorded: values.replay ? readFileSync(values.replay, "utf8") : "", log: (line) => process.stdout.write(`${line}\n`) })
		: kitRunner({ desc, kit: values.kit ?? KIT_DIR, env: {...kitEnvironment(desc), RV_RELEASE_REPO: repo, RV_RELEASE_AWS_ITEM: operator.awsItem, RV_RELEASE_RESET_ADDRESS: operator.resetAddress} });
	const stubCheck = async () => ({status: "pass", detail: "stubbed"});
	const states = await runRelease({ phase, model, desc, chosen, journal, runner, ctx: { desc, journal, repo, scratch, ...(values.stub && {builtin: {"site-baseline": stubCheck, "site-edge": stubCheck, "public-rules": stubCheck}}), newWorker: () => observedWorker(journal.here) }, log: (line) => process.stdout.write(`${line}\n`), stubbed: !!values.stub, stopOnFailure });
	if (phase === "prepare") {
		if (![...states.values()].every(s => s.done.checks)) { process.exitCode = 1; return; }
		savePreparation(desc, journal, all, !!values.stub, operator.resetAddress);
		process.stdout.write(`Prepared ${desc.candidate}. Review ${join(here, "release-packet.md")}\n`);
		return;
	}
	const report = renderReport({ desc, chosen, states, goEntries: journal.goEntries(), stubbed: !!values.stub, at: new Date().toISOString() });
	writeFileSync(join(here, "report.md"), report);
	writeFileSync(join(here, "report.json"), `${JSON.stringify([...states.values()], null, 1)}\n`);
	process.stdout.write(`\n${report}Report: ${join(here, "report.md")}\n`);
	process.exitCode = chosen.every((id) => states.get(id)?.status === "passed") ? 0 : 1;
}

/** `readme`: dev's README to public main between releases (lib/readme.mts). A dry run without --go; with it, the release lock is held while it pushes and records. */
function readme(argv: string[]) {
	const { values } = parseArgs({ args: argv, options: { source: { type: "string" }, go: { type: "string" }, adopt: { type: "string" }, message: { type: "string" }, public: { type: "string" }, kit: { type: "string" }, launch: { type: "string" }, repo: { type: "string" } }, allowPositionals: false });
	const repo = resolve(values.repo ?? process.env.RV_RELEASE_REPO ?? dirname(execFileSync("git", ["rev-parse", "--path-format=absolute", "--git-common-dir"], { encoding: "utf8" }).trim()));
	if (values.go !== undefined) process.once("exit", acquireLock("rv-release"));
	try {
		const result = readmeRoute({ repo, source: values.source, go: values.go, adopt: values.adopt, message: values.message, publicUrl: values.public, kit: values.kit, launch: values.launch });
		process.exitCode = result.outcome === "dry-run" ? 3 : 0;
	} catch (error) { fail((error as Error).message, 1); }
}

if (process.argv[1] && (resolve(process.argv[1]) === fileURLToPath(import.meta.url) ||
	resolve(process.argv[1]) === fileURLToPath(import.meta.url.replace(/\.mts$/, ".mjs")))) await main();
