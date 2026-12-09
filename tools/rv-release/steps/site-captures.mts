// Host reason (ARC-03): the pictures of the website's pages that the release compares byte for byte between the staged site and the live one, in a browser.
//
//   node site-captures.mjs <base URL> <out dir>      (RV_CHECK_REPO: a checkout with Playwright installed, as for the smoke run)
//   node site-captures.mjs --names                  (the file names a complete set holds, one to a line)
//
// The smoke run (ops/site-smoke.mjs, outside git) loads each page as a reader with motion sees it. The home page's first screen is a video of Vee at a frame of its own
// clip and a blink at a random time, so two loads of the same page differ by pixels, and a byte comparison of those pictures fails on a correct deploy (release 39's
// rollback). These stills load the same pages with `prefers-reduced-motion: reduce`, with which the page loads no clip and starts no blink and shows Vee at rest
// (homepage.css, start_clips in homepage.rs), under the same names and sizes as the smoke run. Nothing else about the pages differs, so the staged and live stills are equal when the pages are.
import { mkdirSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

/** The pages of the smoke run, and the two window sizes it loads each at. */
export const PAGES = ["/", "/docs/", "/docs/charts", "/docs/gallery/longer-lives/", "/showcase/openai-vs-anthropic/", "/install", "/privacy"];
export const SIZES = [{ width: 1440, height: 900 }, { width: 390, height: 844 }];
/** A capture's file name, as the smoke run names it: the width, then the path in words (`1440-docs-charts.png`; the home page is `home`). */
export const stillName = (width: number, path: string) => `${width}-${path.replace(/[^a-z0-9]+/gi, "-").replace(/^-|-$/g, "") || "home"}.png`;
export const STILLS = SIZES.flatMap(({ width }) => PAGES.map((path) => stillName(width, path)));

type Page = { goto(url: string, options: object): Promise<{ status(): number } | null>; waitForTimeout(ms: number): Promise<void>; screenshot(options: { path: string }): Promise<unknown> };
type Context = { newPage(): Promise<Page>; close(): Promise<void> };
export type Chromium = { launch(options: { headless: boolean }): Promise<{ newContext(options: object): Promise<Context>; close(): Promise<void> }> };

/** Load every page at both sizes with reduced motion and save its picture in `out`; a page that does not answer 200 stops the run. `settleMs` is the smoke run's own wait. */
export async function captureStills({ base, out, chromium, settleMs = 3500 }: { base: string; out: string; chromium: Chromium; settleMs?: number }) {
	mkdirSync(out, { recursive: true });
	const browser = await chromium.launch({ headless: true });
	try {
		for (const { width, height } of SIZES) {
			for (const path of PAGES) {
				const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1, reducedMotion: "reduce" });
				try {
					const page = await context.newPage();
					const response = await page.goto(base + path, { waitUntil: "load", timeout: 45000 });
					if (response?.status() !== 200) throw new Error(`${base}${path} answered ${response?.status() ?? "nothing"} at ${width} px, not 200.`);
					await page.waitForTimeout(settleMs);
					await page.screenshot({ path: join(out, stillName(width, path)) });
				} finally { await context.close(); }
			}
		}
	} finally { await browser.close(); }
}

async function main(args: string[]) {
	if (args[0] === "--names") { process.stdout.write(`${STILLS.join("\n")}\n`); return; }
	const [base, out] = args, repo = process.env.RV_CHECK_REPO;
	if (!base || !out || !repo) { process.stderr.write("usage: RV_CHECK_REPO=<checkout> node site-captures.mjs <base URL> <out dir>\n"); process.exit(2); }
	const { chromium } = await import(pathToFileURL(join(repo, "node_modules/playwright/index.mjs")).href) as { chromium: Chromium };
	await captureStills({ base, out, chromium });
	process.stdout.write(`${STILLS.length} reduced-motion captures of ${base} in ${out}\n`);
}

// Run as a command (through the .mjs launcher beside this file), not when a test or the checks stage imports it. A path through a link, as macOS gives for its temporary folders, is the same file.
const here = fileURLToPath(import.meta.url);
if (process.argv[1] && [here, here.replace(/\.mts$/, ".mjs")].includes(realpathSync(process.argv[1]))) await main(process.argv.slice(2));
