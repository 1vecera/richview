// Host reason (ARC-03): the release check that the home page plays its clip in normal motion. The picture comparison runs with reduced motion, where the page loads no clip,
// so this is what proves the clip plays: the judge on readings, the browser driver with a fake Chromium, and stand-in pages in a real Chromium (one that plays, ones that do not).
import assert from "node:assert/strict";
import { execFile, spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import test from "node:test";
import { checkClipPlays, judgeClip, type Browsers, type Reading } from "../steps/site-clip.mts";

const STEPS = new URL("../steps/", import.meta.url).pathname;
const reading = (over: Partial<Reading> = {}): Reading => ({ found: 1, readyState: 4, paused: false, ended: false, currentTime: 0, duration: 4.5, source: "https://richview.ai/landing/hero/pip.av1.mp4", ...over });

test("the clip plays when two readings have data, are not paused, and the later one is further on", () => {
	const verdict = judgeClip([reading({ readyState: 0, paused: true }), reading({ currentTime: 0.4 }), reading({ currentTime: 0.9 })]);
	assert.equal(verdict.ok, true);
	assert.match(verdict.message, /the clip plays: currentTime 0\.40 s then 0\.90 s, not paused/);
});

test("a clip that has already played to its end has played, and one that was never started has not", () => {
	assert.equal(judgeClip([reading({ paused: true, ended: true, currentTime: 4.5 })]).ok, true);
	assert.match(judgeClip([reading({ paused: true, ended: true, currentTime: 4.5 })]).message, /played to its end \(4\.50 s of 4\.50 s\)/);
	assert.equal(judgeClip([reading({ paused: true, ended: true, currentTime: 0 })]).ok, false, "ended at zero is nothing");
});

test("each way the clip can fail to play is refused with its own reason", () => {
	const refused = (readings: Reading[], pattern: RegExp) => { const verdict = judgeClip(readings); assert.equal(verdict.ok, false); assert.match(verdict.message, pattern); };
	refused([], /no video\.hero__clip element/);
	refused([reading({ found: 0 })], /no video\.hero__clip element/);
	refused([reading({ found: 2 })], /2 video\.hero__clip elements, not one/);
	refused([reading({ readyState: 0, paused: true, source: "" }), reading({ readyState: 0, paused: true, source: "" })], /never loaded data: readyState 0$/);
	refused([reading({ readyState: 1, paused: false })], /never loaded data: readyState 1 \(https:\/\/richview\.ai\/landing\/hero\/pip\.av1\.mp4\)/);
	refused([reading({ paused: true }), reading({ paused: true, currentTime: 0 })], /paused at 0\.00 s/);
	refused([reading({ currentTime: 1.2 }), reading({ currentTime: 1.2 }), reading({ currentTime: 1.2 })], /not paused but its currentTime did not move: it stayed at 1\.20 s/);
	refused([reading({ currentTime: 0.2 })], /not paused but its currentTime did not move/, );
	// A time that moves while the video is paused (a seek) or has no data (a stall) is not playing.
	refused([reading({ paused: true, currentTime: 0 }), reading({ paused: true, currentTime: 2 })], /paused at 2\.00 s/);
	refused([reading({ readyState: 1, currentTime: 0 }), reading({ readyState: 1, currentTime: 1 })], /never loaded data/);
});

/** A Chromium whose page answers with the readings it is given, and which records how each context was opened. */
function fakeChromium(statusFor: (url: string) => number, readingsFor: (width: number, n: number) => Reading) {
	const contexts: Record<string, unknown>[] = [], visited: string[] = [], closed: string[] = [];
	const chromium: Browsers = {
		async launch() {
			return {
				async newContext(options) {
					contexts.push(options as Record<string, unknown>);
					const width = (options as { viewport: { width: number } }).viewport.width;
					let n = 0;
					return {
						async newPage() {
							return {
								async goto(url: string) { visited.push(url); return { status: () => statusFor(url) }; },
								evaluate: async <T,>() => readingsFor(width, n++) as T,
								async waitForTimeout() {},
							};
						},
						async close() { closed.push("context"); },
					};
				},
				async close() { closed.push("browser"); },
			};
		},
	};
	return { chromium, contexts, visited, closed };
}

test("the check loads the home page at both sizes with normal motion and reports each size", async () => {
	const fake = fakeChromium(() => 200, (_, n) => reading({ currentTime: n * 0.3 }));
	const lines = await checkClipPlays({ base: "https://richview.ai", chromium: fake.chromium, windowMs: 5000, intervalMs: 1 });
	assert.deepEqual(fake.visited, ["https://richview.ai/", "https://richview.ai/"]);
	assert.deepEqual(fake.contexts.map((c) => [c.viewport, c.reducedMotion, c.deviceScaleFactor]), [[{ width: 1440, height: 900 }, "no-preference", 1], [{ width: 390, height: 844 }, "no-preference", 1]]);
	assert.deepEqual(lines.map((l) => l.slice(0, 7)), ["1440 px", "390 px:"]);
	assert.deepEqual(fake.closed, ["context", "context", "browser"]);
});

test("the check fails with the width and the reason when the clip does not play at one size, and when the page does not answer", async () => {
	const phone = fakeChromium(() => 200, (width, n) => (width === 390 ? reading({ readyState: 0, paused: true }) : reading({ currentTime: n * 0.3 })));
	await assert.rejects(checkClipPlays({ base: "https://richview.ai", chromium: phone.chromium, windowMs: 30, intervalMs: 5 }), /does not play at 390 px in normal motion: the clip never loaded data: readyState 0/);
	assert.deepEqual(phone.closed.slice(-2), ["context", "browser"], "the browser is closed after a failure");
	const down = fakeChromium(() => 503, () => reading());
	await assert.rejects(checkClipPlays({ base: "https://richview.ai", chromium: down.chromium }), /answered 503 at 1440 px, not 200/);
});

test("the command needs a base URL, RV_CHECK_REPO and a sane RV_CLIP_WAIT_MS, and says so", () => {
	const noRepo = spawnSync(process.execPath, [`${STEPS}site-clip.mjs`, "http://127.0.0.1:1"], { encoding: "utf8", env: { PATH: process.env.PATH } });
	assert.equal(noRepo.status, 2);
	assert.match(noRepo.stderr, /usage: RV_CHECK_REPO/);
	const badWait = spawnSync(process.execPath, [`${STEPS}site-clip.mjs`, "http://127.0.0.1:1"], { encoding: "utf8", env: { PATH: process.env.PATH, RV_CHECK_REPO: new URL("../../../", import.meta.url).pathname, RV_CLIP_WAIT_MS: "soon" } });
	assert.equal(badWait.status, 2);
	assert.match(badWait.stderr, /RV_CLIP_WAIT_MS must be a number of milliseconds, 1000 or more, not "soon"/);
});

// The real thing, in a Chromium, against stand-in pages. They are skipped where Playwright or its Chromium is not there (the gate installs both).
const playwright = new URL("../../../node_modules/playwright/index.mjs", import.meta.url);
const chromium = existsSync(playwright) ? ((await import(playwright.href)) as { chromium: Browsers & { executablePath(): string } }).chromium : undefined;
const available = chromium && existsSync(chromium.executablePath()) ? chromium : undefined;
const CLIP = readFileSync(new URL("./fixtures/clip.webm", import.meta.url));

/**
 * A stand-in home page on a loopback port. Like the real one, its clip has a `<source>` that matches only a reader who has not asked for reduced motion, so a check made with
 * reduced motion would find a clip that never loads. `/missing.webm` is a 404.
 */
async function standIn(markup: string) {
	const server = createServer((req, res) => {
		if (req.url === "/") { res.writeHead(200, { "content-type": "text/html" }); res.end(`<!doctype html><title>stand-in</title><body style="margin:0">${markup}`); }
		else if (req.url === "/clip.webm") { res.writeHead(200, { "content-type": "video/webm", "content-length": CLIP.length }); res.end(CLIP); }
		else { res.writeHead(404); res.end("no"); }
	});
	await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
	return { base: `http://127.0.0.1:${(server.address() as AddressInfo).port}`, stop: () => new Promise<void>((resolve) => server.close(() => resolve())) };
}
const VIDEO = (attributes: string, src: string) => `<video class="hero__clip" muted playsinline preload="auto" ${attributes} style="display:block;width:300px"><source media="(prefers-reduced-motion: no-preference)" type="video/webm" src="${src}"></video>`;

test("a stand-in page whose clip plays passes at both sizes, read in a real Chromium", { skip: !available && "needs Playwright's Chromium", timeout: 60_000 }, async () => {
	const page = await standIn(VIDEO("autoplay", "/clip.webm"));
	try {
		const lines = await checkClipPlays({ base: page.base, chromium: available!, windowMs: 20_000, intervalMs: 100 });
		assert.equal(lines.length, 2);
		for (const line of lines) assert.match(line, /^(1440|390) px: the clip plays: currentTime \d\.\d\d s then \d\.\d\d s, not paused$/);
	} finally { await page.stop(); }
});

test("stand-in pages whose clip does not play fail in a real Chromium with the reason: never loads, loads but is not started, has no clip", { skip: !available && "needs Playwright's Chromium", timeout: 60_000 }, async () => {
	for (const [markup, pattern] of [
		[VIDEO("autoplay", "/missing.webm"), /does not play at 1440 px in normal motion: the clip never loaded data: readyState 0/],
		[VIDEO("", "/clip.webm"), /does not play at 1440 px in normal motion: the clip is paused at 0\.00 s/],
		["<p>no clip</p>", /does not play at 1440 px in normal motion: the home page has no video\.hero__clip element/],
	] as const) {
		const page = await standIn(markup);
		try { await assert.rejects(checkClipPlays({ base: page.base, chromium: available!, windowMs: 1500, intervalMs: 100 }), pattern); } finally { await page.stop(); }
	}
});

test("the command, run as the release runs it, prints a line for each size and exits 0 when the clip plays, and exits 1 with the reason when it does not", { skip: !available && "needs Playwright's Chromium", timeout: 60_000 }, async () => {
	const repo = new URL("../../../", import.meta.url).pathname;
	const run = (base: string) => new Promise<{ status: number | null; stdout: string; stderr: string }>((resolve) => execFile(process.execPath, [`${STEPS}site-clip.mjs`, base], { env: { PATH: process.env.PATH, HOME: process.env.HOME, RV_CHECK_REPO: repo, RV_CLIP_WAIT_MS: "2000" } }, (error, stdout, stderr) => resolve({ status: error ? (error.code as number) : 0, stdout, stderr })));
	const playing = await standIn(VIDEO("autoplay", "/clip.webm")), silent = await standIn(VIDEO("", "/clip.webm"));
	try {
		const ok = await run(playing.base);
		assert.equal(ok.status, 0, ok.stderr);
		assert.match(ok.stdout, /^1440 px: the clip plays: .*\n390 px: the clip plays: .*\n$/);
		const refused = await run(silent.base);
		assert.equal(refused.status, 1);
		assert.equal(refused.stdout, "");
		assert.match(refused.stderr, /^The home page's clip does not play at 1440 px in normal motion: the clip is paused at 0\.00 s \(http:\/\/127\.0\.0\.1:\d+\/clip\.webm\) \(\d+ readings over \d+\.\d\d s\)\.\n$/);
	} finally { await playing.stop(); await silent.stop(); }
});
