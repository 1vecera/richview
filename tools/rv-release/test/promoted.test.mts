// Host reason (ARC-03): prepare and deploy a synthetic full using disposable refs, receipts and a stub kit.
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { tmpdir } from "node:os";
import { promotedDescriptor, recordCeiling, releaseRoot } from "../lib/promoted.mts";
import { FIXTURE } from "./harness.mts";

test("a strict promotion creates one reusable descriptor, records one ceiling and deploys only its reviewed packet", t => {
	const repo = mkdtempSync(join(tmpdir(),"rv-promoted-"));
	t.after(() => rmSync(repo,{recursive:true,force:true}));
	const save = (path: string, value: string) => {
		mkdirSync(dirname(path),{recursive: true});
		writeFileSync(path,value);
	};
	const git = (...args: string[]) => execFileSync("git", args, {cwd:repo, encoding:"utf8"}).trim();
	git("init","-q"); git("config","user.name","Fixture"); git("config","user.email","fixture@example.invalid");
	save(join(repo,"Cargo.toml"), '[workspace.package]\nversion = "3.2.2"\n');
	git("add","Cargo.toml"); git("commit","-qm","Old prod");
	const old = git("rev-parse","HEAD");
	git("commit","--allow-empty","-qm","Promoted source");
	const final = git("rev-parse","HEAD"), tree = git("rev-parse","HEAD^{tree}");
	const raw = JSON.parse(readFileSync(FIXTURE,"utf8"));
	const baseline = join(releaseRoot(repo),raw.name), prior = join(baseline, "go-record-"+old.slice(0,8));
	save(join(baseline,"release.json"),JSON.stringify({...raw,final:old,full:"full-20261202T000000Z-"+old.slice(0,10)}));
	save(join(prior,"steps.tsv"),["ok-42-verify\tyes","ok-33-windows\tyes","ok-reopen-signup-after-privacy\tyes","M\t"+"1".repeat(64),"SEED\t"+old].join("\n"));
	save(join(prior,"stage.tsv"),"checksum\t123\tasset");
	save(join(prior,"worker-history-observed.json"),JSON.stringify({from:raw.oldWorker,deployment:raw.worker.firstDeployment}));
	save(join(prior,"worker-attempt.json"),JSON.stringify({prior:raw.worker.firstWorker,priorDeployment:raw.worker.baselineDeployment}));
	for (const f of [raw.pins.controllerHashes,"previous/host-on.tsv","lenovo-bin/docker"]) save(join(baseline,f),"fixture");
	const full = "full-20261204T000000Z-"+final.slice(0,10);
	const file = join(repo,"receipts",full+".json"), note = {kind:"promotion",receipt:full,commit:final,tree,coveredBase:old};
	const receipt = {id:full, kind:"full", result:"pass", commit:final, tree, prod:old};
	save(file.replace(/\.json$/,".promotion.json"), JSON.stringify(note));
	const refs = new Map([["pre-prod",final],["prod",old],[raw.candidate,old]]);
	save(file,JSON.stringify({...receipt,kind:"affected"}));
	assert.throws(() => promotedDescriptor(repo,full,repo,refs), /promoted/);
	save(file,JSON.stringify(receipt));
	assert.throws(() => promotedDescriptor(repo,full,repo,new Map(refs).set("pre-prod",old)), /promoted/);
	const desc = promotedDescriptor(repo,full,repo,refs);
	assert.equal(desc.tag,"v3.2.2"); assert.equal(desc.candidate,"candidate/34"); assert.equal(desc.publicBefore,old);
	assert.equal(promotedDescriptor(repo,full,repo,refs).file,desc.file);
	const ledger = join(repo,"answers.jsonl"); save(ledger,"");
	recordCeiling(desc,ledger); recordCeiling(desc,ledger);
	const answer = JSON.parse(readFileSync(ledger,"utf8"));
	assert.equal(answer.option,"3.00"); assert.equal(answer.ask,"windows-ceiling-"+final);
	appendFileSync(ledger,JSON.stringify({...answer,option:"no",label:desc.windows.no})+"\n");
	recordCeiling(desc,ledger); assert.equal(readFileSync(ledger,"utf8").trim().split("\n").length,2);

	const scratch = join(repo,"stub"), journal = join(scratch,"go-record-"+final.slice(0,8));
	const cli = (verb: string, ...args: string[]) => spawnSync(process.execPath,[new URL("../release.mjs",import.meta.url).pathname,verb,
		"--repo",repo,"--release",desc.file,"--stub","--scratch",scratch,...args],{encoding:"utf8"});
	// A reviewed behaviour change of the website's Worker is shown in the packet Daniel reads. (The check against git is review.test.mts's; the packet reads the stored record.)
	const patch = "diff --git a/cloudflare/interest-worker.ts b/cloudflare/interest-worker.ts\n+export const route = \"/releases/latest.json\";\n", digest = createHash("sha256").update(patch).digest("hex");
	save(join(desc.dir,"reviews/site-worker/change.patch"),patch);
	save(join(desc.dir,"reviews/site-worker.json"),JSON.stringify({schema:1,key:"site-worker",paths:["cloudflare/","wrangler.toml"],method:"fixture",verdict:"behaviour-change",at:"2026-12-04T00:00:00Z",
		old:{commit:old,digest:"1".repeat(64)},new:{commit:final,digest:"2".repeat(64)},diffSha256:"3".repeat(64),equal:[],artifacts:[{name:"change.patch",file:"change.patch",sha256:digest}],reviewer:"Fixture Reviewer",reason:"a new route",patch:"change.patch"}));
	const prep = cli("prepare");
	assert.equal(prep.status,0,prep.stderr+prep.stdout);
	const shown = readFileSync(join(journal,"release-packet.md"),"utf8");
	assert.match(shown,/\n## Website Worker change in this release\n[\s\S]*Fixture Reviewer read the patch below and accepted it\. Reason: a new route[\s\S]*\n\+export const route = "\/releases\/latest\.json";\n```\n/);
	assert.match(prep.stdout,/STUB 11-windows site/); assert.doesNotMatch(prep.stdout,/STUB 14-private-prod/);
	const packet = join(journal,"release-packet.md"), bytes = readFileSync(packet);
	appendFileSync(packet,"unreviewed");
	assert.notEqual(cli("run","--go","Release the reviewed fixture").status,0);
	assert.ok(!existsSync(join(journal,"go-01.json")));
	writeFileSync(packet,bytes);
	const deployed = cli("run","--go","Release the reviewed fixture");
	assert.equal(deployed.status,0,deployed.stderr+deployed.stdout);
	assert.match(deployed.stdout,/STUB 14-private-prod/); assert.doesNotMatch(deployed.stdout,/STUB (11-windows|17-linux|40-dry-run)/);
	assert.ok(!existsSync(desc.journal));
});
