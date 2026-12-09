// Host reason (ARC-03): the release check that the home page, in normal motion, really plays its clip, in a browser: staged before the deploy and live after it.
//
//   node site-clip.mjs <base URL>      (RV_CHECK_REPO: a checkout with Playwright installed, as for the smoke run; RV_CLIP_WAIT_MS: how long a size may take to start the clip, 15000 by default)
//
// The home page's first screen is a video of Vee (`video.hero__clip`, autoplay, muted, played once). The release's picture comparison (site-captures.mts) loads the page with
// reduced motion, where the page loads no clip, so it cannot see whether the clip plays; this check loads the page as a reader with motion does, at the two sizes of the
// smoke run, and reads the video twice: it needs the element, data loaded, the video not paused, and its currentTime moving between two reads.
import { realpathSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { SIZES } from "./site-captures.mts";

/** One look at the clip: how many `video.hero__clip` the page has, and the first one's state. */
export type Reading = { found: number; readyState: number; paused: boolean; ended: boolean; currentTime: number; duration: number; source: string };

/** The page's side of a reading. Plain JavaScript once types are stripped, because the browser runs it as text. */
export const readClip = () => {
	const videos = document.querySelectorAll("video.hero__clip");
	const video = videos[0] as HTMLVideoElement | undefined;
	return { found: videos.length, readyState: video?.readyState ?? 0, paused: video?.paused ?? true, ended: video?.ended ?? false, currentTime: video?.currentTime ?? 0, duration: Number.isFinite(video?.duration) ? (video as HTMLVideoElement).duration : 0, source: video?.currentSrc ?? "" };
};

const HAVE_CURRENT_DATA = 2;
const s = (seconds: number) => `${seconds.toFixed(2)} s`;

/**
 * Judge the readings taken so far, oldest first. The clip plays when two readings have data and are not paused and the later one is further on; a clip that has already played
 * to its end (it is played once and holds its last frame) has played. Otherwise the message says what the last reading shows, for whoever reads the refusal.
 */
export function judgeClip(readings: Reading[]) {
	const last = readings.at(-1);
	if (!last || last.found !== 1) return { ok: false, message: last?.found ? `the home page has ${last.found} video.hero__clip elements, not one` : "the home page has no video.hero__clip element" };
	const running = readings.filter((r) => r.readyState >= HAVE_CURRENT_DATA && !r.paused);
	for (const [i, early] of running.entries()) {
		const later = running.slice(i + 1).find((r) => r.currentTime > early.currentTime);
		if (later) return { ok: true, message: `the clip plays: currentTime ${s(early.currentTime)} then ${s(later.currentTime)}, not paused` };
	}
	const ended = readings.find((r) => r.ended && r.currentTime > 0);
	if (ended) return { ok: true, message: `the clip has played to its end (${s(ended.currentTime)} of ${s(ended.duration)})` };
	const where = last.source ? ` (${last.source})` : "";
	if (last.readyState < HAVE_CURRENT_DATA) return { ok: false, message: `the clip never loaded data: readyState ${last.readyState}${where}` };
	if (last.paused) return { ok: false, message: `the clip is paused at ${s(last.currentTime)}${where}` };
	return { ok: false, message: `the clip is not paused but its currentTime did not move: it stayed at ${s(last.currentTime)}${where}` };
}

type Page = { goto(url: string, options: object): Promise<{ status(): number } | null>; evaluate<T>(fn: () => T): Promise<T>; waitForTimeout(ms: number): Promise<void> };
type Context = { newPage(): Promise<Page>; close(): Promise<void> };
export type Browsers = { launch(options: { headless: boolean }): Promise<{ newContext(options: object): Promise<Context>; close(): Promise<void> }> };

/**
 * Load the home page at each size with normal motion and read the clip every `intervalMs` until it is judged to play, for at most `windowMs` from the page's first byte.
 * Throws with the width and the reason when it does not play at one of the sizes; returns a line for each size when it does.
 */
export async function checkClipPlays({ base, chromium, windowMs = 15000, intervalMs = 250 }: { base: string; chromium: Browsers; windowMs?: number; intervalMs?: number }) {
	const browser = await chromium.launch({ headless: true }), lines: string[] = [];
	try {
		for (const { width, height } of SIZES) {
			const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1, reducedMotion: "no-preference" });
			try {
				const page = await context.newPage();
				const started = Date.now();
				const response = await page.goto(`${base}/`, { waitUntil: "domcontentloaded", timeout: 45000 });
				if (response?.status() !== 200) throw new Error(`${base}/ answered ${response?.status() ?? "nothing"} at ${width} px, not 200.`);
				const readings: Reading[] = [];
				let verdict = judgeClip(readings);
				while (!verdict.ok && Date.now() - started < windowMs) {
					readings.push(await page.evaluate(readClip));
					verdict = judgeClip(readings);
					if (!verdict.ok) await page.waitForTimeout(intervalMs);
				}
				if (!verdict.ok) throw new Error(`The home page's clip does not play at ${width} px in normal motion: ${verdict.message} (${readings.length} readings over ${s((Date.now() - started) / 1000)}).`);
				lines.push(`${width} px: ${verdict.message}`);
			} finally { await context.close(); }
		}
	} finally { await browser.close(); }
	return lines;
}

async function main(args: string[]) {
	const [base] = args, repo = process.env.RV_CHECK_REPO;
	if (!base || !repo) { process.stderr.write("usage: RV_CHECK_REPO=<checkout> node site-clip.mjs <base URL>\n"); process.exit(2); }
	const wait = process.env.RV_CLIP_WAIT_MS ?? "15000", windowMs = Number(wait);
	if (!(windowMs >= 1000)) { process.stderr.write(`RV_CLIP_WAIT_MS must be a number of milliseconds, 1000 or more, not "${wait}".\n`); process.exit(2); }
	const { chromium } = await import(pathToFileURL(join(repo, "node_modules/playwright/index.mjs")).href) as { chromium: Browsers };
	try { process.stdout.write(`${(await checkClipPlays({ base, chromium, windowMs })).join("\n")}\n`); } catch (error) { process.stderr.write(`${(error as Error).message}\n`); process.exit(1); }
}

// Run as a command (through the .mjs launcher beside this file), not when a test or the checks stage imports it.
const here = fileURLToPath(import.meta.url);
if (process.argv[1] && [here, here.replace(/\.mts$/, ".mjs")].includes(realpathSync(process.argv[1]))) await main(process.argv.slice(2));
