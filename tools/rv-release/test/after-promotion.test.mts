// Host reason (ARC-03): stub the full controller's outward command and bind it to a strict promotion.
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, mkdirSync, rmSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { prepareAfterPromotion, prepareFromController } from "../lib/after-promotion.mts";
test("only a strict full handoff dispatches preparation for that full", () => {
	const head = "b".repeat(40), receipt = "full-20261204T010000Z-"+head.slice(0,10);
	const calls: string[] = [], prepare = (id: string) => {calls.push(id);};
	prepareAfterPromotion({head,receipt},prepare);
	assert.throws(() => prepareAfterPromotion({head,receipt,prepareRelease:"other"},prepare));
	prepareAfterPromotion({head,receipt,prepareRelease:receipt},prepare);
	assert.deepEqual(calls,[receipt]);
});

test("the controller runs prepare from the pinned checkout and propagates a failure", t => {
	const repo = mkdtempSync(join(tmpdir(),"rv-controller-"));
	t.after(() => rmSync(repo,{recursive:true,force:true}));
	const git = (...args: string[]) => execFileSync("git",args,{cwd:repo,encoding:"utf8"}).trim();
	git("init","-q");
	mkdirSync(join(repo,"tools/rv-release"),{recursive:true});
	writeFileSync(join(repo,"tools/rv-release/release.mjs"), `import fs from 'node:fs';
		const [command, flag, repo, receiptFlag, receipt] = process.argv.slice(2);
		if(command !== 'prepare' || flag !== '--repo' || receiptFlag !== '--receipt') process.exit(2);
		if(fs.existsSync(repo+'/refuse')) process.exit(1);
		fs.writeFileSync(repo+'/observed', JSON.stringify({cwd:process.cwd(),receipt}));`);
	git("add","tools"); git("-c","user.name=Fixture","-c","user.email=fixture@example.invalid","commit","-qm","stub release runner");
	const head = git("rev-parse","HEAD"), receipt = "full-20261204T010000Z-"+head.slice(0,10);
	const result = {head,receipt,prepareRelease:receipt};
	prepareFromController(result,repo,head);
	const actual = JSON.parse(readFileSync(join(repo,"observed"),"utf8"));
	assert.equal(actual.receipt,receipt);
	assert.equal(execFileSync("git",["rev-parse","HEAD"],{cwd:actual.cwd,encoding:"utf8"}).trim(),head);
	writeFileSync(join(repo,"refuse"),"stop");
	assert.throws(() => prepareFromController(result,repo,head),/Preparation .* stopped/);
});
