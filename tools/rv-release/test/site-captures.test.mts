// Host reason (ARC-03): the comparison of the staged website's pictures with the live site's, after release 39's site went into its rollback although every page, byte and chart check had
// passed: the home page's first screen is a video of Vee at a frame of its own clip and a blink at a random time, so two pictures of it differ, and `cmp` of them failed.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import test from "node:test";
import { loadDescriptor } from "../lib/descriptor.mts";
import { openJournal } from "../lib/journal.mts";
import { stagedPictures } from "../lib/packet.mts";
import { captureStaged, siteEdge } from "../lib/predeploy.mts";
import { captureStills, PAGES, SIZES, STILLS, stillName, type Chromium } from "../steps/site-captures.mts";
import { siteDeps, stagedSite } from "./edge-world.mts";
import { harness } from "./harness.mts";
import { kitWorld } from "./kit-world.mts";

const STEPS = new URL("../steps/", import.meta.url).pathname;
/** The file names the smoke run (ops/site-smoke.mjs) gave the 14 captures of release 39: the stills must pair with them by name. */
const SMOKE_NAMES = ["docs-charts", "docs-gallery-longer-lives", "docs", "home", "install", "privacy", "showcase-openai-vs-anthropic"].flatMap((page) => [1440, 390].map((width) => `${width}-${page}.png`)).sort();

/** A Chromium that records how each context was opened and writes a small file for each picture, saying what was loaded and how. */
function fakeChromium(notFound = "/missing") {
	const contexts: Record<string, unknown>[] = [], launched: object[] = [], closed: string[] = [];
	const chromium: Chromium = {
		async launch(options) {
			launched.push(options);
			return {
				async newContext(opts) {
					contexts.push(opts as Record<string, unknown>);
					return {
						async newPage() {
							let url = "";
							return {
								async goto(target: string) { url = target; return { status: () => (target.endsWith(notFound) ? 404 : 200) }; },
								async waitForTimeout() {},
								async screenshot({ path }: { path: string }) { writeFileSync(path, JSON.stringify({ url, ...(opts as object) })); },
							};
						},
						async close() { closed.push("context"); },
					};
				},
				async close() { closed.push("browser"); },
			};
		},
	};
	return { chromium, contexts, launched, closed };
}

test("the stills load every page the smoke run loads, at both of its sizes, with reduced motion, and name the pictures as the smoke run does", async () => {
	const fake = fakeChromium(), out = mkdtempSync(join(tmpdir(), "rvstills-"));
	await captureStills({ base: "https://richview.ai", out, chromium: fake.chromium, settleMs: 0 });
	assert.deepEqual(readdirSync(out).sort(), SMOKE_NAMES);
	assert.deepEqual([...STILLS].sort(), SMOKE_NAMES, "the list the shell steps compare by is the same names");
	assert.equal(fake.contexts.length, PAGES.length * SIZES.length);
	for (const context of fake.contexts) assert.equal(context.reducedMotion, "reduce", "every picture is made with reduced motion");
	assert.deepEqual(fake.contexts.map((c) => c.viewport), [...PAGES.map(() => ({ width: 1440, height: 900 })), ...PAGES.map(() => ({ width: 390, height: 844 }))]);
	assert.ok(fake.contexts.every((c) => c.deviceScaleFactor === 1));
	assert.deepEqual(JSON.parse(readFileSync(join(out, "390-docs-charts.png"), "utf8")).url, "https://richview.ai/docs/charts");
	assert.equal(stillName(1440, "/"), "1440-home.png");
	assert.equal(fake.closed.at(-1), "browser");
});

test("a page that does not answer 200 stops the run, and the browser is closed", async () => {
	const fake = fakeChromium("/docs/charts");
	await assert.rejects(captureStills({ base: "https://richview.ai", out: mkdtempSync(join(tmpdir(), "rvstills-")), chromium: fake.chromium, settleMs: 0 }), /https:\/\/richview\.ai\/docs\/charts answered 404 at 1440 px, not 200/);
	assert.deepEqual(fake.closed.slice(-2), ["context", "browser"]);
});

test("the command takes its browser from the checkout RV_CHECK_REPO names and writes the set; --names lists a complete one", () => {
	const repo = mkdtempSync(join(tmpdir(), "rvplaywright-")), out = join(mkdtempSync(join(tmpdir(), "rvstills-")), "stills");
	mkdirSync(join(repo, "node_modules/playwright"), { recursive: true });
	writeFileSync(join(repo, "node_modules/playwright/index.mjs"), `import { writeFileSync } from "node:fs";
export const chromium = { launch: async () => ({ close: async () => {}, newContext: async (o) => ({ close: async () => {}, newPage: async () => { let url; return { goto: async (u) => { url = u; return { status: () => 200 }; }, waitForTimeout: async () => {}, screenshot: async ({ path }) => writeFileSync(path, JSON.stringify({ url, reducedMotion: o.reducedMotion })) }; } }) }) };\n`);
	const run = spawnSync(process.execPath, [join(STEPS, "site-captures.mjs"), "http://127.0.0.1:1", out], { encoding: "utf8", env: { PATH: process.env.PATH, HOME: process.env.HOME, RV_CHECK_REPO: repo } });
	assert.equal(run.status, 0, run.stderr);
	assert.deepEqual(readdirSync(out).sort(), SMOKE_NAMES);
	assert.equal(JSON.parse(readFileSync(join(out, "1440-home.png"), "utf8")).reducedMotion, "reduce");
	assert.equal(spawnSync(process.execPath, [join(STEPS, "site-captures.mjs"), "http://x", out], { encoding: "utf8", env: { PATH: process.env.PATH } }).status, 2, "without a checkout it refuses");
	assert.deepEqual(spawnSync(process.execPath, [join(STEPS, "site-captures.mjs"), "--names"], { encoding: "utf8" }).stdout.trim().split("\n").sort(), SMOKE_NAMES);
});

/**
 * A checkout whose `node_modules/playwright` is a stand-in: every page answers 200, a screenshot is a file naming the motion setting, and the home page's clip plays or stays paused.
 * Each reading of the clip moves the clock it is timed by on 5 s, so a clip that never plays runs out its window at once instead of in real time.
 */
function standInCheckout(clipPlays: boolean) {
	const worktree = mkdtempSync(join(tmpdir(), "rvplaywright-"));
	mkdirSync(join(worktree, "node_modules/playwright"), { recursive: true });
	writeFileSync(join(worktree, "node_modules/playwright/index.mjs"), `import { writeFileSync } from "node:fs"; let time = 0, skew = 0; const now = Date.now; Date.now = () => now() + skew;
export const chromium = { launch: async () => ({ close: async () => {}, newContext: async (o) => ({ close: async () => {}, newPage: async () => ({ goto: async () => ({ status: () => 200 }), waitForTimeout: async () => {}, screenshot: async ({ path }) => writeFileSync(path, o.reducedMotion), evaluate: async () => (skew += 5000, { found: 1, readyState: 4, paused: ${!clipPlays}, ended: false, currentTime: (time += 0.3), duration: 4.5, source: "stand-in.mp4" }) }) }) }) };\n`);
	return worktree;
}

test("the checks stage makes the stills and reads the clip beside the smoke run's captures, only in a promoted release, and the packet binds both folders", async () => {
	const w = kitWorld(), desc = { ...loadDescriptor(w.descriptor), preparation: "promoted-full" as const }, journal = openJournal(w.here);
	const ops = join(dirname(desc.dir), "ops");
	mkdirSync(ops, { recursive: true });
	writeFileSync(join(ops, "site-smoke.mjs"), `import { mkdirSync, writeFileSync } from "node:fs"; import { join } from "node:path"; const [base, out] = process.argv.slice(2); mkdirSync(out, { recursive: true }); writeFileSync(join(out, "1440-home.png"), "smoke " + base);\n`);
	const worktree = standInCheckout(true);
	await captureStaged({ desc, journal, worktree, base: "http://127.0.0.1:9" });
	assert.deepEqual(readdirSync(join(w.here, "staged-captures")), ["1440-home.png"], "the smoke run's captures are made as before");
	assert.deepEqual(readdirSync(join(w.here, "staged-stills")).sort(), SMOKE_NAMES);
	assert.match(readFileSync(join(w.here, "staged-clip.txt"), "utf8"), /^1440 px: the clip plays: currentTime 0\.\d\d s then 0\.\d\d s, not paused\n390 px: the clip plays: .*\n$/, "the clip's two readings at both sizes are kept");
	assert.deepEqual(stagedPictures(w.here).map((f) => f.slice(w.here.length + 1)), ["staged-captures/1440-home.png", ...SMOKE_NAMES.map((n) => `staged-stills/${n}`)], "both folders are bound to the packet");
	// The check calls it for a promoted release only, after the routes and probes passed, with the edge's address.
	const h = harness({ journalKeys: [["M", "a".repeat(64)]] }), staged = stagedSite(), calls: string[] = [];
	const deps = { ...siteDeps(staged.worktree, staged.web, []), capture: async ({ base }: { base: string }) => { calls.push(base); } };
	await siteEdge({ desc: h.desc, journal: h.journal, repo: h.dir, scratch: join(h.dir, "scratch"), deps });
	assert.deepEqual(calls, [], "not for a historical descriptor");
	await siteEdge({ desc: { ...h.desc, preparation: "promoted-full" }, journal: h.journal, repo: h.dir, scratch: join(h.dir, "scratch"), deps });
	assert.equal(calls.length, 1);
	assert.match(calls[0], /^http:\/\/127\.0\.0\.1:\d+$/);
});

test("the checks stage stops with the clip check's own message when the staged home page's clip does not play, after the pictures are made", async () => {
	const w = kitWorld(), desc = { ...loadDescriptor(w.descriptor), preparation: "promoted-full" as const }, journal = openJournal(w.here);
	const ops = join(dirname(desc.dir), "ops");
	mkdirSync(ops, { recursive: true });
	writeFileSync(join(ops, "site-smoke.mjs"), `import { mkdirSync, writeFileSync } from "node:fs"; import { join } from "node:path"; const [base, out] = process.argv.slice(2); mkdirSync(out, { recursive: true }); writeFileSync(join(out, "1440-home.png"), "smoke " + base);\n`);
	await assert.rejects(captureStaged({ desc, journal, worktree: standInCheckout(false), base: "http://127.0.0.1:9" }), (error: Error) => {
		assert.match(error.message, /^The home page's clip does not play at 1440 px in normal motion: the clip is paused at 0\.\d\d s \(stand-in\.mp4\) \(\d+ readings over \d+\.\d\d s\)\.$/);
		return true;
	});
	assert.deepEqual(readdirSync(join(w.here, "staged-stills")).sort(), SMOKE_NAMES, "the pictures were made first");
	assert.equal(existsSync(join(w.here, "staged-clip.txt")), false, "no evidence of a clip that did not play");
});

/**
 * The comparison block of 42-verify.sh for a promoted release, run with the shell's own text and a stand-in for the browser that "captures" the files of a folder and for the clip
 * check, which answers as the real command does (a line for each size and 0, or its refusal on stderr and 1).
 */
function verify({ staged, smoke, stillsStaged, stillsLive, clip = "plays" }: { staged: Record<string, string>; smoke: Record<string, string>; stillsStaged: Record<string, string>; stillsLive: Record<string, string>; clip?: "plays" | "does not play" }) {
	const dir = realpathSync(mkdtempSync(join(tmpdir(), "rvverify-"))), here = join(dir, "record"), kit = join(dir, "kit"), live = join(dir, "live-source");
	for (const [folder, files] of [["staged-captures", staged], ["site-smoke", smoke], ["staged-stills", stillsStaged], [`../live-source`, stillsLive]] as const) {
		mkdirSync(join(here, folder), { recursive: true });
		for (const [name, text] of Object.entries(files)) writeFileSync(join(here, folder, name), text);
	}
	mkdirSync(kit);
	copyFileSync(join(STEPS, "site-captures.mjs"), join(kit, "site-captures.mjs"));
	copyFileSync(join(STEPS, "site-captures.mts"), join(kit, "site-captures.mts"));
	// Only the capture itself is replaced: it copies the folder `live-source` where the real one would write what the browser saw.
	const source = readFileSync(join(STEPS, "42-verify.sh"), "utf8").split("\n");
	const from = source.findIndex((line) => line === "if promoted_release; then"), to = source.findIndex((line, i) => i > from && line === "else");
	assert.ok(from > 0 && to > from, "42-verify.sh holds the promoted comparison");
	const refusal = "The home page's clip does not play at 1440 px in normal motion: the clip is paused at 0.00 s.";
	writeFileSync(join(kit, "site-clip.mjs"), clip === "plays" ? `console.log("1440 px: the clip plays");console.log("390 px: the clip plays");` : `console.error(${JSON.stringify(refusal)});process.exit(1);`);
	const block = source.slice(from, to).join("\n")
		.replace(/^(\s*)env -u [^\n]*node "\$S\/site-captures\.mjs" https:\/\/richview\.ai "\$HERE\/live-stills"$/m, `$1mkdir -p "$HERE/live-stills" && cp "${live}"/* "$HERE/live-stills/"`)
		.replace(/^(\s*)env -u [^\n]*node "\$S\/site-clip\.mjs" https:\/\/richview\.ai > /m, `$1node "$S/site-clip.mjs" > `);
	assert.match(block, /cp ".*live-source"/, "the browser run was replaced and nothing else");
	assert.match(source.slice(from, to).join("\n"), /^\s*env -u RV_CHECK_HEADERS -u RV_CHECK_BREAK RV_CHECK_REPO="\$SITEWT" node "\$S\/site-clip\.mjs" https:\/\/richview\.ai > "\$HERE\/live-clip\.txt"$/m, "the live clip check is part of the promoted comparison");
	const script = `set -euo pipefail\nS=${JSON.stringify(kit)}\nHERE=${JSON.stringify(here)}\npromoted_release() { true; }\n${block}\nfi\n`;
	return spawnSync("bash", ["-c", script], { encoding: "utf8", env: { PATH: process.env.PATH } });
}
const named = (names: string[], text = "same") => Object.fromEntries(names.map((n) => [n, `${text} ${n}`]));
const smokeSet = () => named(SMOKE_NAMES);
const stills = () => named(SMOKE_NAMES, "still");

test("the live comparison passes when only the home page's moving pictures differ and every still is equal", () => {
	const moving = Object.fromEntries(SMOKE_NAMES.filter((n) => n.endsWith("-home.png")).map((n) => [n, `a different frame of ${n}`]));
	const result = verify({ staged: smokeSet(), smoke: { ...smokeSet(), ...moving }, stillsStaged: stills(), stillsLive: stills() });
	assert.equal(result.status, 0, result.stdout + result.stderr);
});

test("the live comparison still fails on any other picture that differs, and on any still that differs, the home page's included", () => {
	const other = SMOKE_NAMES.filter((n) => !n.endsWith("-home.png"));
	for (const name of other) assert.notEqual(verify({ staged: smokeSet(), smoke: { ...smokeSet(), [name]: "changed" }, stillsStaged: stills(), stillsLive: stills() }).status, 0, `${name} (the page as a reader with motion sees it)`);
	for (const name of SMOKE_NAMES) assert.notEqual(verify({ staged: smokeSet(), smoke: smokeSet(), stillsStaged: stills(), stillsLive: { ...stills(), [name]: "changed" } }).status, 0, `${name} (the still)`);
});

test("the live comparison fails when a still is missing from either set, so an empty or short set never passes", () => {
	const short = Object.fromEntries(Object.entries(stills()).slice(1));
	assert.notEqual(verify({ staged: smokeSet(), smoke: smokeSet(), stillsStaged: short, stillsLive: stills() }).status, 0, "the staged set is short");
	assert.notEqual(verify({ staged: smokeSet(), smoke: smokeSet(), stillsStaged: stills(), stillsLive: short }).status, 0, "the live set is short");
	assert.notEqual(verify({ staged: smokeSet(), smoke: smokeSet(), stillsStaged: {}, stillsLive: {} }).status, 0, "both are empty");
	assert.equal(verify({ staged: smokeSet(), smoke: smokeSet(), stillsStaged: { ...stills(), "extra.png": "x" }, stillsLive: { ...stills(), "extra.png": "x" } }).status === 0, false, "a set that is not the expected one");
	assert.ok(existsSync(join(STEPS, "site-captures.mjs")));
});

test("the live comparison reads the clip last: it keeps what the clip check printed, and a clip that does not play fails it with that message after every picture passed", () => {
	const kept = verify({ staged: smokeSet(), smoke: smokeSet(), stillsStaged: stills(), stillsLive: stills() });
	assert.equal(kept.status, 0, kept.stdout + kept.stderr);
	assert.match(kept.stdout, /^1440 px: the clip plays\n390 px: the clip plays\n$/, "the clip check's lines are shown");
	const stalled = verify({ staged: smokeSet(), smoke: smokeSet(), stillsStaged: stills(), stillsLive: stills(), clip: "does not play" });
	assert.notEqual(stalled.status, 0, "every picture is equal and the comparison still fails");
	assert.match(stalled.stderr, /The home page's clip does not play at 1440 px in normal motion/);
});
