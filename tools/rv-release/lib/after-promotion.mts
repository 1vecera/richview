// Host reason (ARC-03): invoke the checked-in release command from the full-loop controller, at an immutable revision.
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { dirname, join } from "node:path";

type Promotion = {prepareRelease?: string; receipt: string; head: string};

export function prepareAfterPromotion(promotion: Promotion, prepare: (receipt: string) => void) {
	if (!promotion.prepareRelease) return;
	if (promotion.prepareRelease !== promotion.receipt || !/^[0-9a-f]{40}$/.test(promotion.head) ||
		!/^full-\d{8}T\d{6}Z-[0-9a-f]{10}$/.test(promotion.receipt) || !promotion.receipt.endsWith("-"+promotion.head.slice(0,10)))
		throw Error("Release handoff differs from the promoted full");
	prepare(promotion.receipt);
}

export function prepareFromController(promotion: Promotion, launcher: string, runner: string) {
	prepareAfterPromotion(promotion, receipt => {
		const git = (cwd: string, ...args: string[]) => execFileSync("git", args, {cwd, encoding:"utf8"}).trim();
		const repo = dirname(git(launcher,"rev-parse","--path-format=absolute","--git-common-dir"));
		const kit = join(repo,".claude/worktrees","release-tools-"+promotion.head.slice(0,10)+"-"+runner.slice(0,10));
		if (!existsSync(kit)) git(repo,"worktree","add","--lock","--reason","release preparation","--detach",kit,runner);
		if (git(kit,"rev-parse","HEAD") !== runner || git(kit,"status","--porcelain")) throw Error("The release tools checkout changed");
		const result = spawnSync(process.execPath, ["tools/rv-release/release.mjs","prepare","--repo",repo,"--receipt",receipt],
			{cwd:kit,stdio:"inherit"});
		if (result.error || result.status !== 0) throw Error(`Preparation of ${receipt} stopped. See the release journal and rerun prepare --receipt ${receipt} from ${kit}.`);
	});
}
