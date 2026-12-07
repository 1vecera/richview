// Host reason (ARC-03): confirm live provider plans still describe the reviewed destinations and operation.
import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { sha256 } from "../lib/journal.mts";

test("the hosted guard rejects changed mail effects even with a valid new provider fingerprint", t => {
	const root = mkdtempSync(join(tmpdir(),"rv-plan-"));
	t.after(() => rmSync(root,{recursive:true,force:true}));
	const prior = join(root,"previous"), file = join(root,"outbox.plan");
	mkdirSync(prior); writeFileSync(join(root,"compatibility.txt"),"fixture\n");
	const plan = {
		stage:"production", stack:"fixture", account:"fixture", volume:"fixture", operation:"mail-switch",
		instance:"instance", appHost:"fixture.invalid", reportHost:"reports.invalid", bucket:"bucket", ipv4:"test",
		controllerSha256:"controller", workerSha256:"worker", deploySha256:"deployer", changes:["transport"], keeps:["data"],
		from:"smtp", to:"outbox", smtp:{host:"fixture.invalid"}, drift:"none", securityGroup:"group", parameters:["mail"],
		egressBefore:["smtp"],egressAfter:[] as string[],release:{candidate:"old",sha256:"digest"},
	};
	const write = (target: string, value: unknown) => writeFileSync(target,JSON.stringify(value,null,2)+"\n");
	write(join(prior,"outbox.plan"),plan);
	const check = (v: typeof plan, fingerprint = sha256(JSON.stringify(v))) => {
		write(file,v);
		const child = spawnSync("bash",["-c",'source "$1"; get(){ case "$1" in OLD_SHA256) echo digest;; HOSTED_VOLUME) echo fixture;; H) echo new-digest;; esac; }; check_hosted_plan "$2" "$3"',"bash",
			new URL("../steps/hosted-plan.sh",import.meta.url).pathname,file,fingerprint],
			{env:{...process.env,HERE:root,HOSTED_OLD_JOURNAL:prior,HOSTED_OLD:"old",FINAL:"new",STACK:"fixture",ACCOUNT:"fixture"}});
		return child.status;
	};
	assert.equal(check(plan),0);
	assert.notEqual(check(plan,"0".repeat(64)),0);
	assert.notEqual(check({...plan,egressAfter:["unexpected"]}),0);
	assert.notEqual(check({...plan,release:{candidate:"different",sha256:"digest"}}),0);
});
