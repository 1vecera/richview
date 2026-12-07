// Host reason (ARC-03): bind the packet and deploy inputs to a successful pre-prod preparation.
import { execFileSync } from "node:child_process";
import { readFileSync, readdirSync } from "node:fs";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { atomic, sha256, type Journal } from "./journal.mts";
import type { ReleaseDescriptor } from "./descriptor.mts";
import { bindingFor } from "./go.mts";
import { changeEvidence } from "./review.mts";

/** The website Worker's reviewed behaviour change, when the release records one and deploys the site: the patch Daniel reads, and the stored files his go is bound to. */
const workerChange = (desc: ReleaseDescriptor, parts: string[]) => parts.includes("site") ? changeEvidence(desc.dir, "site-worker") : undefined;

function preparationRecord(desc: ReleaseDescriptor, journal: Journal, parts: string[], stub: boolean, resetAddress?: string) {
	const evidence = journal.evidence();
	if (!stub && (evidence.get("R") !== desc.full || evidence.get("FINAL") !== desc.final || evidence.get("CANDIDATE") !== desc.candidate))
		throw Error("The release journal differs from the promoted source");
	const bindings = parts.map(id => bindingFor(id, desc, evidence, {stubbed: stub}));
	const captures = join(journal.here, "staged-captures");
	const baseline = desc.hosted.previous ?? desc.previous;
	const prior = join(desc.dir, "..", baseline.release, baseline.journal);
	const files = stub ? [] : [
		desc.file, join(desc.dir, desc.notes), evidence.get("GATE_PACKET")!, evidence.get("PACKET")!,
		...["reviewed-dry.json", "stage.tsv", "compatibility.txt", "hosted-archive.diff", "all-paths.tsv", "source-claims.tsv",
			"site-claims.tsv", "predeploy-site-edge.json", "check-inputs.log", "staged-outbox.plan", "projected-public-walk.json"].map(name => join(journal.here, name)),
		...["outbox.plan", "update.plan", "smtp.plan"].map(name => join(prior, name)),
		join(desc.dir, desc.pins.controllerHashes), join(desc.dir, "delta-"+desc.final.slice(0,8)+".patch"),
		join(desc.dir, "seed-"+evidence.get("SEED")!.slice(0,8)+".md"),
		...readdirSync(captures).sort().map(f => join(captures, f)),
		...(workerChange(desc, parts)?.files ?? []),
	];
	const kit = stub ? "stub" : execFileSync("git", ["rev-parse","HEAD:tools/rv-release"], {
		cwd: dirname(fileURLToPath(import.meta.url)), encoding: "utf8",
	}).trim();
	return {
		candidate: desc.candidate, final: desc.final, receipt: desc.full, descriptor: sha256(readFileSync(desc.file)),
		stub, kit, resetAddress, bindings, files: files.map(file => ({file: relative(journal.here,file), sha256: sha256(readFileSync(file))})),
	};
}

export function savePreparation(desc: ReleaseDescriptor, journal: Journal, parts: string[], stub: boolean, resetAddress?: string) {
	const record = preparationRecord(desc, journal, parts, stub, resetAddress), change = workerChange(desc, parts);
	const packet = [
		`# Release ${desc.tag} · ${desc.candidate}`, "", `Commit \`${desc.final}\` passed \`${desc.full}\`.`, "",
		"Review the gate visuals, staged desktop and mobile captures, public seed scans, release notes, claims and assets before giving the go.", "",
		"The hosted update takes a snapshot of the existing data volume, pauses sign-up and switches mail to outbox and back to SMTP. Review the compatibility finding and source diff for writes the previous binary must read after rollback.", "",
		...(resetAddress ? [`The mail check sends one reset message to ${resetAddress}.`, ""] : []),
		...(change ? [change.section] : []),
		...record.files.map(f => `- [${f.file}](<${f.file}>) · \`${f.sha256}\``), "", ...record.bindings, "",
	].join("\n");
	atomic(join(journal.here, "release-packet.md"), packet);
	atomic(join(journal.here, "prepared.json"), JSON.stringify({...record, packet: sha256(packet)})+"\n");
}

export function checkPreparation(desc: ReleaseDescriptor, journal: Journal, parts: string[], stub: boolean, resetAddress?: string) {
	const current = preparationRecord(desc, journal, parts, stub, resetAddress);
	const packet = sha256(readFileSync(join(journal.here, "release-packet.md")));
	if (readFileSync(join(journal.here, "prepared.json"),"utf8").trim() !== JSON.stringify({...current, packet}))
		throw Error("Prepared release evidence changed. Review a new packet before deploying.");
}
