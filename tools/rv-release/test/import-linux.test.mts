// Host reason (ARC-03): exercise the remote import retry against local files only.
import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

test("Linux reuses only an exact, clean import and leaves existing build output alone", t => {
	const root = mkdtempSync(join(tmpdir(),"rv-linux-import-"));
	t.after(() => rmSync(root,{recursive:true,force:true}));
	const incoming = join(root,"incoming"), dest = join(root,"next-12345678"), checkout = join(dest,"checkout");
	mkdirSync(incoming);
	mkdirSync(checkout,{recursive:true});
	const git = (...args: string[]) => execFileSync("git",args,{cwd:checkout,encoding:"utf8"}).trim();
	git("init","-q"); git("-c","user.name=Fixture","-c","user.email=fixture@example.invalid","commit","--allow-empty","-qm","seed");
	const final = git("rev-parse","HEAD");
	for (const [file,bytes] of [["manifest","tested="+final+"\n"],["public.bundle","sealed fixture"]]) {
		writeFileSync(join(incoming,file),bytes);
		copyFileSync(join(incoming,file),join(dest,file));
	}
	writeFileSync(join(root,"check-seed-history.sh"), 'test "$(git -C "$1/checkout" rev-parse HEAD)" = "'+final+'"\n');
	writeFileSync(join(root,"import-bundle.sh"),"exit 17\n");
	mkdirSync(join(dest,"linux"));
	const retry = () => spawnSync("bash",[new URL("../steps/kit/import-linux.sh",import.meta.url).pathname,root,incoming,dest,final],{encoding:"utf8"});
	assert.equal(retry().status,0);
	writeFileSync(join(incoming,"public.bundle"),"different transfer"); assert.notEqual(retry().status,0);
	copyFileSync(join(dest,"public.bundle"),join(incoming,"public.bundle"));
	writeFileSync(join(checkout,"unexpected"),"dirty"); assert.notEqual(retry().status,0);
});
