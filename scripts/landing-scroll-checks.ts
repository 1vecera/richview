// Host reason (ARC-03): drive a browser over the built home page and read where it scrolled.
// The home page stays where its reader put it while the styles row loads its reports, and the row starts at its
// first page. Each report opens at its first chart. When a frame's address ended in that chart's id, the browser
// followed the fragment by bringing the frame into view as well: it scrolled the row to its last page and the page
// down to the row, under a reader still a screen above it. Kept apart from verify-site so that one build's pages can
// be checked alone.
import assert from 'node:assert/strict';
import type { Browser, Page } from 'playwright';

type Site = { browser: Browser; base: string; engine: string };
type Size = { width: number; height: number };

const SIZES: Size[] = [{ width: 1280, height: 900 }, { width: 390, height: 844 }];
/** What one turn of the wheel asks for, in CSS pixels. */
const WHEEL = 100;

const read = (page: Page) => page.evaluate(() => {
  const row = document.querySelector('.voices__pages')!;
  return {
    y: Math.round(scrollY),
    bottom: document.documentElement.scrollHeight - innerHeight,
    section: Math.round(document.querySelector('#styles')!.getBoundingClientRect().top + scrollY),
    rowTop: Math.round(row.getBoundingClientRect().top),
    rowLeft: Math.round(row.scrollLeft),
    sheets: document.querySelectorAll('.voices__sheet').length,
    frames: document.querySelectorAll('.voices__page > iframe').length,
    // Where each report's view stands in its own frame: at the frame's top when the page shows it.
    views: [...document.querySelectorAll('.voices__page > iframe')].map(frame => {
      // The holder names the view; a build whose frame address still ends in a fragment names it there.
      const view = (frame.parentElement as HTMLElement).dataset.view ?? new URL((frame as HTMLIFrameElement).src).hash.slice(1);
      const report = (frame as HTMLIFrameElement).contentDocument;
      const target = view && report && report.readyState !== 'loading' ? report.getElementById(view) : null;
      return target ? Math.round(target.getBoundingClientRect().top) : null;
    }),
  };
});

const place = (page: Page, top: number) => page.evaluate(y => scrollTo({ top: y, behavior: 'instant' }), top);

/** Waits until every page of the row shows its report, then for the frames after it, where a late scroll would land. */
async function shown(page: Page) {
  await page.waitForFunction(() => {
    const sheets = document.querySelectorAll('.voices__sheet');
    return sheets.length > 0 && document.querySelectorAll('.voices__sheet[data-ready] .voices__page > iframe').length === sheets.length;
  }, null, { timeout: 60_000 });
  await page.evaluate(() => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done))));
  await page.waitForTimeout(300);
}

function rowAtRest(state: Awaited<ReturnType<typeof read>>, where: string) {
  assert.equal(state.rowLeft, 0, `${where}: the styles row starts at its first page`);
  assert.equal(state.views.length, state.sheets, `${where}: every page of the row has its report`);
  for (const [index, top] of state.views.entries()) {
    assert.ok(top !== null && Math.abs(top) <= 1, `${where}: page ${index + 1} of the row opens at its report's first chart (${top}px from the frame's top)`);
  }
}

/** Waits until the static page's runtime has started and the page has stopped moving: a second of equal readings. */
async function settled(page: Page) {
  await page.waitForFunction(() => document.documentElement.dataset.homepageEngine === 'rust', null, { timeout: 60_000 });
  let state = await read(page);
  for (let same = 0, tries = 0; same < 4 && tries < 80; tries++) {
    await page.waitForTimeout(250);
    const next = await read(page);
    same = next.y === state.y && next.section === state.section && next.rowTop === state.rowTop ? same + 1 : 0;
    state = next;
  }
  return state;
}

/** A reader placed half a screen above the row, as a link, the keyboard or a restored position places one. */
async function placed({ browser, base, engine }: Site, size: Size) {
  const where = `${engine} ${size.width}px, placed`;
  const context = await browser.newContext({ viewport: size });
  try {
    const page = await context.newPage();
    await page.goto(`${base}/`, { waitUntil: 'load' });
    const start = await read(page);
    assert.equal(start.frames, 0, `${where}: the row has no frames before the reader comes near`);
    // The section's heading comes on screen, which starts the static page's runtime. The row stands more than two
    // screens down and gets no frames yet, and what the starting runtime changes above it has come to rest.
    await place(page, start.section - size.height + 120);
    const far = await settled(page);
    assert.equal(far.frames, 0, `${where}: the row has frames while it stands ${far.rowTop}px down a ${size.height}px screen`);
    // Half a screen under the fold the row is near enough to get its frames, and none of them is on screen.
    const asked = far.y + far.rowTop - Math.round(1.5 * size.height);
    await place(page, asked);
    // Every report has been parsed: a browser following a fragment has scrolled by now. A report under the fold
    // need not finish loading or start its runtime, so neither is waited for.
    await page.waitForFunction(() => {
      const sheets = document.querySelectorAll('.voices__sheet').length;
      const frames = [...document.querySelectorAll('.voices__page > iframe')] as HTMLIFrameElement[];
      return sheets > 0 && frames.length === sheets && frames.every(frame => {
        const report = frame.contentDocument;
        return !!report && report.URL !== 'about:blank' && report.readyState !== 'loading';
      });
    }, null, { timeout: 60_000 });
    await page.waitForTimeout(1500);
    const loaded = await read(page);
    assert.ok(Math.abs(loaded.y - asked) <= 2, `${where}: the page moved from ${asked} to ${loaded.y} while the styles row loaded`);
    assert.equal(loaded.rowLeft, 0, `${where}: the styles row starts at its first page`);
    // On screen, every page shows its report at its first chart, and the page still stands where it was put.
    const onScreen = Math.min(loaded.bottom, loaded.y + loaded.rowTop - 80);
    await place(page, onScreen);
    await shown(page);
    const after = await read(page);
    assert.ok(Math.abs(after.y - onScreen) <= 2, `${where}: the page moved from ${onScreen} to ${after.y} with the styles row on screen`);
    rowAtRest(after, where);
    return { width: size.width, far: far.rowTop, asked, at: loaded.y, onScreen, then: after.y, rowLeft: after.rowLeft, views: after.views };
  } finally { await context.close(); }
}

/** Where the page rests: two equal readings 60 ms apart, or the latest one after a second. */
async function rested(page: Page) {
  let state = await read(page);
  for (let tries = 0; tries < 16; tries++) {
    await page.waitForTimeout(60);
    const next = await read(page);
    if (next.y === state.y) return next;
    state = next;
  }
  return state;
}

/** A reader turning the wheel from the top of the page until the row reaches the top of the screen. */
async function wheeled({ browser, base, engine }: Site, size: Size) {
  const where = `${engine} ${size.width}px, wheel`;
  const context = await browser.newContext({ viewport: size });
  try {
    const page = await context.newPage();
    await page.goto(`${base}/`, { waitUntil: 'load' });
    // At the page's edge, over no frame and no box that scrolls by itself.
    await page.mouse.move(2, size.height / 2);
    // One turn moves the page by what the wheel asks, or by a little more when the turn before it was still
    // settling. A page thrown to the row moves by more than a screen.
    const most = 3 * WHEEL;
    let turns = 0, state = await rested(page);
    while (state.rowTop > 0 && state.y < state.bottom - 1) {
      assert.ok(turns < 400, `${where}: the styles row never reached the top of the screen (page at ${state.y})`);
      await page.mouse.wheel(0, WHEEL);
      turns += 1;
      const next = await rested(page);
      assert.ok(next.y - state.y <= most, `${where}: turn ${turns} of the wheel moved the page from ${state.y} to ${next.y}, ${next.y - state.y}px for a ${WHEEL}px turn`);
      state = next;
    }
    await shown(page);
    const after = await read(page);
    assert.ok(Math.abs(after.y - state.y) <= 2, `${where}: the page moved from ${state.y} to ${after.y} after the wheel stopped`);
    rowAtRest(after, where);
    return { width: size.width, turns, at: after.y, rowLeft: after.rowLeft, views: after.views };
  } finally { await context.close(); }
}

/** A reader without JavaScript: the markup's own frames load, and no script places anything. */
async function withoutScript({ browser, base, engine }: Site, size: Size) {
  const where = `${engine} ${size.width}px, no JavaScript`;
  const context = await browser.newContext({ viewport: size, javaScriptEnabled: false });
  try {
    const page = await context.newPage();
    const stripFrames = () => page.frames().filter(frame => new URL(frame.url(), base).pathname.startsWith('/landing/anchor'));
    await page.goto(`${base}/`, { waitUntil: 'load' });
    await page.waitForTimeout(300);
    const loaded = await read(page);
    assert.equal(loaded.y, 0, `${where}: the page opens at its top`);
    const asked = loaded.section - size.height;
    await place(page, asked);
    await page.locator('.voices__page > noscript > iframe').first().waitFor({ state: 'attached', timeout: 30_000 });
    await assert.doesNotReject(async () => {
      const until = Date.now() + 30_000;
      while (stripFrames().length < loaded.sheets) {
        if (Date.now() > until) throw new Error(`${stripFrames().length} of ${loaded.sheets} frames`);
        await page.waitForTimeout(100);
      }
      await Promise.all(stripFrames().map(frame => frame.waitForLoadState('load', { timeout: 30_000 })));
    }, `${where}: the row's frames load`);
    await page.waitForTimeout(500);
    const after = await read(page);
    assert.ok(Math.abs(after.y - asked) <= 2, `${where}: the page moved from ${asked} to ${after.y} while the styles row loaded`);
    assert.equal(after.rowLeft, 0, `${where}: the styles row starts at its first page`);
    return { width: size.width, asked, at: after.y, rowLeft: after.rowLeft, frames: stripFrames().length };
  } finally { await context.close(); }
}

/**
 * The journeys, at desktop and phone widths, in which loading the styles row must move neither the page nor the row.
 * The wheel walk runs in Chromium, where a turn of Playwright's wheel is its distance in pixels.
 */
export function landingScrollCases(site: Site) {
  return SIZES.flatMap(size => [
    { name: `placed ${size.width}`, run: () => placed(site, size) },
    ...(site.engine === 'chromium' ? [{ name: `wheel ${size.width}`, run: () => wheeled(site, size) }] : []),
    { name: `no JavaScript ${size.width}`, run: () => withoutScript(site, size) },
  ]);
}

/** Runs every journey and returns what each measured; the first one that moved the page fails. */
export async function checkLandingStaysPut(site: Site) {
  const evidence: Record<string, unknown> = {};
  for (const { name, run } of landingScrollCases(site)) evidence[name] = await run();
  return evidence;
}
