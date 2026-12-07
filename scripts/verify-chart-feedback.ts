// Interaction feedback, zoom, the overview strip and entrances in the WebGL report runtime
// (FEA-CH-42, FEA-CH-49 to FEA-CH-53). Reads drawn pixels and the geometry model frame by
// frame: emphasis fades in about 150 ms and out in about 250 ms, hover dots and scatter points
// grow in about 120 ms, the hovered pie slice keeps its place, drag-zoom and reset glide
// for about 600 ms with the plot's left edge fixed and no readout, wheel zoom lands at once, the
// readout holds about 250 ms after the pointer leaves, the overview strip follows the zoom and
// drives it, and touch pinches and pans only in the expanded view. Reduced motion lands every
// change at once. RICHVIEW_VERIFY_BROWSER picks the engine.
import assert from 'node:assert/strict';
import { harness, installWasmClock, watchErrors } from './browser-harness.ts';
import { reports } from './report-runtime.ts';
import { bubbleReport, outlineColours, paletteReports, reducedCsv, reducedReport, ringStyles, verifyOmitted, verifyPalette, verifySizedMarker } from './chart-ring-checks.ts';
import type { ChartModel, Item, Observation, Point } from './report-model.ts';

type FeedbackClock = { vt: number; queue: FrameRequestCallback[]; raf: typeof requestAnimationFrame; now: () => number };
type Paint = { id: number; first: number; count: number; clip: [number, number, number, number] | null };
type PixelProbe<T> = (figure: Element, canvas: HTMLCanvasElement | null, index: number) => T;
type TimedValue<T> = { t: number; value: T };
type ZoomSample = { domain: Point; left: number; readout: boolean };

declare global {
  interface Window {
    __probe: number[] | Point;
    __scatterPointerDelivered: Promise<unknown>;
    __markBefore: ImageDataArray;
    __fallbackBefore: ImageDataArray;
    __streamBefore: ImageDataArray;
    __outlineBefore: ImageDataArray;
    __feedbackPaint: Paint[];
    __before: ImageDataArray;
    __clock?: FeedbackClock;
    __finger: (canvas: HTMLElement, id: number, type: string, x: number) => void;
  }
}


const fence = (value: object) => `\n\`\`\`chart\n${JSON.stringify(value)}\n\`\`\`\n`;
const months = Array.from({ length: 24 }, (_, i) => `${2023 + Math.floor(i / 12)}-${String(i % 12 + 1).padStart(2, '0')}-01`);
const lines = months.flatMap((month, i) => ['Exports', 'Imports'].map((flow, k) => ({ month, flow, value: 40 + i * 2 + k * 25 + (i % 5) * 3 })));
const points = Array.from({ length: 30 }, (_, i) => ({ x: i, y: (i * 37) % 23, weight: i + 1, group: i % 2 ? 'Odd' : 'Even' }));
const bars = ['North', 'South', 'East'].flatMap((region, r) => ['2024', '2025'].map((year, y) => ({ region, year, sales: 30 + r * 12 + y * 20 })));
const FIXTURE = '---\ntitle: Feedback\nversion: "1"\n---\n\nInteraction feedback.\n'
  + fence({ type: 'line', title: 'Trade by month', encoding: { x: 'month', y: 'value', color: 'flow' }, data: { inline: lines } })
  + fence({ type: 'bar', title: 'Sales by region', encoding: { x: 'region', y: 'sales', color: 'year' }, data: { inline: bars } })
  + fence({ type: 'scatter', title: 'Points', encoding: { x: 'x', y: 'y', size: 'weight', color: 'group' }, data: { inline: points } })
  + fence({ type: 'pie', title: 'Shares', encoding: { x: 'region', y: 'sales' }, data: { inline: bars.filter(b => b.year === '2024') } })
  + fence({ type: 'rose', title: 'Rain', encoding: { x: 'month', y: 'mm' }, data: { inline: Array.from({ length: 12 }, (_, i) => ({ month: `M${String(i + 1).padStart(2, '0')}`, mm: 30 + i * 8 })) } });
const DECAL_FIXTURE = '---\ntitle: Marker decals\nversion: "1"\nstyles: [hand-drawn]\n---\n'
  + fence({ type: 'scatter', title: 'Small marker shapes', encoding: { x: 'x', y: 'y', size: 'weight', color: 'group' }, data: { inline: Array.from({ length: 6 }, (_, i) => ({ x: i * 10, y: i * 2 + 1, weight: i + 1, group: `Group ${i}` })) } });
const LINE = 0, BAR = 1, SCATTER = 2, PIE = 3, ROSE = 4;
const FRAME_MS = 1000 / 60;

const h = await harness('chart-feedback');
const inputs = await reports(h.dir, {
  only: ['calendar', 'combo', 'dumbbell', 'gauge', 'lollipop', 'sankey', 'waffle', 'streamgraph'],
  extra: { feedback: FIXTURE, decals: DECAL_FIXTURE, ...paletteReports, 'reduced-scatter': reducedReport, 'omitted-bubble': bubbleReport },
  files: { 'reduced-scatter': { 'points.csv': reducedCsv } },
});
const errors: string[] = [];
const failures: string[] = [];
const evidence: Record<string, unknown> = {};
// RICHVIEW_FEEDBACK_ONLY=gallery,sankey runs only the checks whose label has one of these words, to iterate on one; unset, every check runs.
const only = process.env.RICHVIEW_FEEDBACK_ONLY?.split(',').filter(Boolean);
const check = async (label: string, fn: () => unknown) => {
  if (only?.length && !only.some(word => label.includes(word))) return;
  try {
    evidence[label] = await fn();
  } catch (error) {
    failures.push(`${label}: ${(error as Error).message}`);
  }
};

async function open(width: number, { reduce = false } = {}) {
  const context = await h.browser.newContext({ viewport: { width, height: 1000 }, reducedMotion: reduce ? 'reduce' : 'no-preference', hasTouch: false });
  const page = await context.newPage();
  watchErrors(page, errors, `${width}${reduce ? ' reduce' : ''}`);
  await page.goto(`${inputs.base}/feedback/report.html`);
  await page.waitForFunction(() => window.__richview);
  await page.evaluate(() => window.__richview!.settled());
  await installWasmClock(page);
  return { context, page };
}

const settled = (page: import('playwright').Page) => page.evaluate(() => window.__richview!.settled());
const model = (page: import('playwright').Page, k: number) => page.evaluate(async k => { await window.__richview!.settled(); return window.__richview!.charts()[k]; }, k);
const canvasBox = async (page: import('playwright').Page, k: number) => {
  const canvas = page.locator('figure[data-rv-chart]').nth(k).locator('canvas.rv-chart__canvas');
  await canvas.scrollIntoViewIfNeeded();
  await page.evaluate(() => window.__richview!.settled());
  return canvas.boundingBox();
};

/**
 * Run `act` in the page, then record `probe` on every animation frame for `ms`; returns
 * `[{t, value}]` with `t` in milliseconds since the act. Both are function bodies over `k`.
 */
const frames = <T>(page: import('playwright').Page, k: number, act: string, probe: string, ms: number) => page.evaluate(async ({ k, act, probe, ms }) => {
  const figure = document.querySelectorAll('figure[data-rv-chart]')[k];
  const canvas = figure.querySelector<HTMLCanvasElement>('canvas.rv-chart__canvas');
  const run = new Function('figure', 'canvas', 'k', act);
  const read = new Function('figure', 'canvas', 'k', probe) as PixelProbe<T>;
  const out = [];
  const start = performance.now();
  run(figure, canvas, k);
  while (performance.now() - start < ms) {
    await new Promise(accept => requestAnimationFrame(accept));
    out.push({ t: performance.now() - start, value: read(figure, canvas, k) });
  }
  return out;
}, { k, act, probe, ms });

/** A baseline is one real frame, independent of how long setting up its probe took. */
const sampleFrame = <T>(page: import('playwright').Page, k: number, probe: string) => page.evaluate(async ({ k, probe }) => {
  const figure = document.querySelectorAll('figure[data-rv-chart]')[k];
  const canvas = figure.querySelector<HTMLCanvasElement>('canvas.rv-chart__canvas');
  const read = new Function('figure', 'canvas', 'k', probe) as PixelProbe<T>;
  await new Promise(accept => requestAnimationFrame(accept));
  return read(figure, canvas, k);
}, { k, probe });

/**
 * A virtual clock for motion that must be measured exactly: `performance.now` and
 * `requestAnimationFrame` are replaced by a clock the test steps, so an animation's first frame
 * is the one its start time gives, however late the machine is. `thaw` hands pending frames back
 * to the real loop.
 */
const freeze = (page: import('playwright').Page) => page.evaluate(() => {
  const clock: FeedbackClock = { vt: performance.now(), queue: [], raf: window.requestAnimationFrame.bind(window), now: performance.now.bind(performance) };
  window.__clock = clock;
  window.requestAnimationFrame = callback => { clock.queue.push(callback); return clock.queue.length; };
  performance.now = () => clock.vt;
});
const thaw = (page: import('playwright').Page) => page.evaluate(() => {
  const clock = window.__clock!;
  window.requestAnimationFrame = clock.raf;
  performance.now = clock.now;
  clock.queue.splice(0).forEach(callback => clock.raf(callback));
  delete window.__clock;
});
/** Step the frozen clock a frame at a time for `ms`, reading `probe` after each frame is drawn. */
const step = <T>(page: import('playwright').Page, k: number, probe: string, ms: number) => page.evaluate(({ k, probe, ms }) => {
  const clock = window.__clock!;
  const figure = document.querySelectorAll('figure[data-rv-chart]')[k];
  const canvas = figure.querySelector<HTMLCanvasElement>('canvas.rv-chart__canvas');
  const read = new Function('figure', 'canvas', 'k', probe) as PixelProbe<T>;
  const out = [];
  const start = clock.vt;
  while (clock.vt - start < ms) {
    clock.vt += 1000 / 60;
    for (const callback of clock.queue.splice(0)) callback(clock.vt);
    out.push({ t: clock.vt - start, value: read(figure, canvas, k) });
  }
  return out;
}, { k, probe, ms });

/**
 * The drawn pixel at CSS point `p` of chart `k`'s canvas, as `[r, g, b]` the way the reader sees it. A plot left
 * clear over a page with grain (DRAFT-34) shows the page, so a pixel with alpha is laid over the page's colour.
 */
const PIXEL = `
  const ctx = canvas.getContext('2d');
  const scale = canvas.width / canvas.clientWidth;
  const at = window.__probe;
  const d = ctx.getImageData(Math.round(at[0] * scale), Math.round(at[1] * scale), 1, 1).data;
  if (d[3] === 255) return [d[0], d[1], d[2]];
  const colour = text => {
    const one = document.createElement('canvas'); one.width = one.height = 1;
    const c = one.getContext('2d', { willReadFrequently: true }); c.clearRect(0, 0, 1, 1); c.fillStyle = text; c.fillRect(0, 0, 1, 1);
    return [...c.getImageData(0, 0, 1, 1).data];
  };
  let page = [255, 255, 255, 255];
  for (let node = canvas; node; node = node.parentElement) {
    const seen = colour(getComputedStyle(node).backgroundColor);
    if (seen[3] === 255) { page = seen; break; }
  }
  return [0, 1, 2].map(i => Math.round((d[i] * d[3] + page[i] * (255 - d[3])) / 255));`;
/** How many pixels in a box around `window.__probe` differ from `window.__before`. */
const CHANGED = `
  const ctx = canvas.getContext('2d');
  const scale = canvas.width / canvas.clientWidth;
  const [x, y, r] = window.__probe;
  const box = ctx.getImageData(Math.round((x - r) * scale), Math.round((y - r) * scale), Math.round(2 * r * scale), Math.round(2 * r * scale)).data;
  let n = 0;
  for (let i = 0; i < box.length; i += 4) if (Math.abs(box[i] - window.__before[i]) + Math.abs(box[i + 1] - window.__before[i + 1]) + Math.abs(box[i + 2] - window.__before[i + 2]) > 30) n++;
  return n;`;
const BEFORE = `
  const ctx = canvas.getContext('2d');
  const scale = canvas.width / canvas.clientWidth;
  const [x, y, r] = window.__probe;
  window.__before = ctx.getImageData(Math.round((x - r) * scale), Math.round((y - r) * scale), Math.round(2 * r * scale), Math.round(2 * r * scale)).data;`;
const distance = (a: number[], b: number[]) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const domainOf = (m: ChartModel) => m.geometry.panels[0].x!.domain;

// Re-entering before the readout hold ends must resume feedback without trapping the runtime.
for (const reduce of [false, true]) {
  const { context, page } = await open(480, { reduce });
  await check(`${reduce ? 'reduced motion' : 'motion'}: return during the readout hold`, async () => {
    const beforeErrors = errors.length;
    const m = await model(page, LINE);
    const o = m.geometry.panels[0].observations.find(o => o.dots?.length);
    const box = await canvasBox(page, LINE);
    const canvas = page.locator('figure[data-rv-chart]').nth(LINE).locator('canvas.rv-chart__canvas');
    const at = { clientX: box!.x + o!.x, clientY: box!.y + o!.dots![0].at[1], pointerType: 'mouse' };
    await canvas.dispatchEvent('pointermove', at);
    await canvas.dispatchEvent('pointerleave', at);
    await canvas.dispatchEvent('pointermove', at);
    assert.equal(errors.length, beforeErrors, 'returning during the hold produces no runtime error');
    assert.ok((await model(page, LINE)).target, 'the chart still selects an observation');
    await page.locator('figure[data-rv-chart]').nth(LINE).getByRole('button', { name: 'Expand', exact: true }).click();
    await settled(page);
    assert.equal(errors.length, beforeErrors, 'the expanded chart settles without an error');
  });
  await context.close();
}

for (const reduce of [false, true]) {
  const { context, page } = await open(1440, { reduce });
  const tag = reduce ? 'reduced motion' : 'motion';
  await page.mouse.move(5, 5);

  await check(`${tag}: legend name turns from soft ink to ink on hover`, async () => {
    const entry = page.locator('figure[data-rv-chart]').nth(BAR).locator('button.rv-chart__legend-entry').first();
    const name = entry.locator('.rv-chart__legend-name');
    await entry.scrollIntoViewIfNeeded();
    const expected = await name.evaluate(node => {
      const probe = document.createElement('span'); node.appendChild(probe);
      probe.style.color = 'var(--rv-ink-soft)'; const soft = getComputedStyle(probe).color;
      probe.style.color = 'var(--rv-ink)'; const ink = getComputedStyle(probe).color;
      probe.remove(); return { soft, ink };
    });
    assert.notEqual(expected.soft, expected.ink, 'the style distinguishes the two inks');
    assert.equal(await name.evaluate(node => getComputedStyle(node).color), expected.soft);
    await entry.hover();
    assert.equal(await name.evaluate(node => getComputedStyle(node).color), expected.ink);
    await page.mouse.move(5, 5);
    return expected;
  });

  await check(`${tag}: emphasis dims the other series and restores them`, async () => {
    const m = await model(page, BAR);
    const bar = m.geometry.panels[0].items.find((i): i is Extract<typeof i, { kind: 'rect' }> => i.kind === 'rect' && i.role === 'mark' && i.series === 1);
    // Automatic values can cover the centre; measure the fade on clear fill.
    const at = [bar!.rect.x + bar!.rect.w / 4, bar!.rect.y + bar!.rect.h / 4];
    await page.evaluate(at => { window.__probe = at; }, at);
    const full = await sampleFrame<number[]>(page, BAR, PIXEL);
    const fill = bar!.fill.color.slice(0, 3).map((v: number) => Math.round(v * 255));
    assert.ok(distance(full, fill) < 3, `the emphasis probe reads clear bar fill: ${full} vs ${fill}`);
    const background = m.geometry.background.slice(0, 3).map(v => Math.round(v * 255));
    // Measured on a stepped clock: a late frame under load cannot hide the fade.
    await freeze(page);
    let enter, leave;
    try {
      await page.evaluate(i => document.querySelectorAll('figure[data-rv-chart]')[i].querySelector('.rv-chart__legend-entry')!.dispatchEvent(new PointerEvent('pointerenter')), BAR);
      enter = await step<number[]>(page, BAR, PIXEL, 450);
      await page.evaluate(i => document.querySelectorAll('figure[data-rv-chart]')[i].querySelector('.rv-chart__legend-entry')!.dispatchEvent(new PointerEvent('pointerleave')), BAR);
      leave = await step<number[]>(page, BAR, PIXEL, 500);
    } finally {
      // A throw while frozen would leave the clock stopped for every later check.
      await thaw(page);
    }
    const strength = (c: number[]) => distance(c, background) / distance(full, background);
    const dimmed = strength(enter.at(-1)!.value);
    assert.ok(Math.abs(dimmed - 0.32) < 0.06, `the other series draws at 32% on the dark page: ${dimmed.toFixed(2)}`);
    assert.ok(strength(leave.at(-1)!.value) > 0.97, 'leaving restores the series');
    const between = (list: TimedValue<number[]>[]) => list.filter((f: { value: number[]; }) => { const s = strength(f.value); return s > 0.36 && s < 0.94; });
    // When the colour stops changing: the last frame that still differs from the final one.
    const arriveFrames = (list: TimedValue<number[]>[]) => {
      const last = list.at(-1)!.value;
      const moving = list.filter((f: { value: number[]; }) => distance(f.value, last) > 1.5);
      return moving.length ? list.indexOf(moving.at(-1)!) + 2 : 1;
    };
    const inFrames = arriveFrames(enter), outFrames = arriveFrames(leave);
    const timing = { in: inFrames * FRAME_MS, out: outFrames * FRAME_MS, in_frames: inFrames, out_frames: outFrames, between_in: between(enter).length, between_out: between(leave).length };
    if (reduce) {
      assert.equal(timing.between_in + timing.between_out, 0, `reduced motion has no in-between frames: ${JSON.stringify(timing)}`);
    } else {
      assert.ok(timing.between_in >= 2 && timing.between_out >= 2, `emphasis fades in and out: ${JSON.stringify(timing)}`);
      assert.ok(inFrames >= 7 && inFrames <= 15, `dims in about 150 ms: ${inFrames} frames`);
      assert.ok(outFrames >= 12 && outFrames <= 22, `restores in about 250 ms: ${outFrames} frames`);
      assert.ok(outFrames > inFrames, 'restoring is slower than dimming');
    }
    return timing;
  });

  if (reduce) await check('pointer returns to the keyboard-selected bar with the other bars at full strength', async () => {
    const m = await model(page, BAR);
    const panel = m.geometry.panels[0];
    const bars = panel.items.filter((item): item is Extract<typeof item, { kind: 'rect' }> => item.kind === 'rect' && item.role === 'mark');
    const frame = page.locator('figure[data-rv-chart]').nth(BAR).locator('.rv-chart__frame');
    const box = await canvasBox(page, BAR);
    await page.mouse.move(1, 1);
    await settled(page);
    const other = bars.find(bar => bar.obs !== 0 && bar.series !== bars[0].series);
    await page.evaluate(at => { window.__probe = at; }, [other!.rect.x + other!.rect.w / 4, other!.rect.y + other!.rect.h / 4]);
    const full = await sampleFrame<number[]>(page, BAR, PIXEL);
    await frame.press('Home');
    await settled(page);
    const key = (await model(page, BAR)).target;
    const bar = bars.find(item => item.obs === key!.observation);
    assert.ok(await frame.evaluate(el => el.hasAttribute('data-rv-selected')), 'keyboard ring shows');
    assert.deepEqual(await sampleFrame<number[]>(page, BAR, PIXEL), full, 'keyboard selection keeps the other bar at full strength');
    await page.mouse.move(box!.x + bar!.rect.x + bar!.rect.w / 2, box!.y + bar!.rect.y + bar!.rect.h / 2);
    await settled(page);
    assert.deepEqual((await model(page, BAR)).target, key);
    assert.equal(await frame.evaluate(el => el.hasAttribute('data-rv-selected')), false, 'pointer takes over the same observation');
    assert.deepEqual(await sampleFrame<number[]>(page, BAR, PIXEL), full, 'the other bar keeps its full colour');
    await page.mouse.move(1, 1);
    await settled(page);
  });

  // Reduced motion draws the final frame at once, so one sample decides.
  if (reduce) await check(`${tag}: hiding a series under the pointer leaves the shown ones in full ink`, async () => {
    const entry = page.locator('figure[data-rv-chart]').nth(BAR).locator('button.rv-chart__legend-entry').first();
    await entry.scrollIntoViewIfNeeded();
    await entry.hover();
    await entry.click();
    await settled(page);
    try {
      assert.equal(await entry.getAttribute('aria-pressed'), 'false', 'the first series is hidden');
      const m = await model(page, BAR);
      const bar = m.geometry.panels[0].items.find((i): i is Extract<typeof i, { kind: 'rect' }> => i.kind === 'rect' && i.role === 'mark' && i.series === 1);
      await page.evaluate(at => { window.__probe = at; }, [bar!.rect.x + bar!.rect.w / 4, bar!.rect.y + bar!.rect.h / 4]);
      const seen = await sampleFrame<number[]>(page, BAR, PIXEL);
      const fill = bar!.fill.color.slice(0, 3).map((v: number) => Math.round(v * 255));
      assert.ok(distance(seen, fill) < 3, `the shown series keeps its fill while the pointer rests on the hidden one: ${seen} vs ${fill}`);
      return { seen, fill };
    } finally {
      await entry.click();
      await page.mouse.move(5, 5);
      await settled(page);
    }
  });

  await check(`${tag}: the hover dot grows in`, async () => {
    const m = await model(page, LINE);
    const o = m.geometry.panels[0].observations[10];
    const box = await canvasBox(page, LINE);
    // The probe covers the filled dot as it grows.
    await page.evaluate(([x, y]) => { window.__probe = [x, y, 13]; }, o.dots![0].at);
    await sampleFrame<void>(page, LINE, BEFORE);
    await freeze(page);
    let grow;
    try {
      await page.mouse.move(box!.x + o.x, box!.y + o.dots![0].at[1]);
      grow = await step<number>(page, LINE, CHANGED, 260);
    } finally {
      await thaw(page);
    }
    await page.mouse.move(5, 5);
    await settled(page);
    const first = grow[0].value, last = grow.at(-1)!.value;
    if (reduce) assert.ok(first >= last * 0.95, `reduced motion shows the full dot at once: ${first} of ${last}`);
    else {
      assert.ok(first < last * 0.97, `the dot starts small: ${first} of ${last}`);
      const full = grow.find(f => f.value >= last * 0.97)?.t;
      assert.ok(full! > 50 && full! < 220, `and is full in about 120 ms: ${full}`);
    }
    return { first, last };
  });

  await check(`${tag}: a scatter point grows while keeping its fill colour`, async () => {
    await page.mouse.move(5, 5);
    await settled(page);
    const m = await model(page, SCATTER);
    const o = m.geometry.panels[0].observations[7];
    const box = await canvasBox(page, SCATTER);
    await page.evaluate(([x, y]) => { window.__probe = [x, y, 14]; }, o.at);
    const original = await sampleFrame<number[]>(page, SCATTER, PIXEL);
    await sampleFrame<void>(page, SCATTER, BEFORE);
    const before = await page.evaluate(() => [...window.__before]);
    const colors = `
      const ctx = canvas.getContext('2d'), scale = canvas.width / canvas.clientWidth;
      const [x, y, r] = window.__probe;
      return [...ctx.getImageData(Math.round((x - r) * scale), Math.round((y - r) * scale), Math.round(2 * r * scale), Math.round(2 * r * scale)).data];`;
    // The browser can defer pointer delivery under load. Step only after the chart has received
    // the actual input, so the frozen clock cannot run ahead of the hover handler.
    await page.evaluate(k => {
      const canvas = document.querySelectorAll('figure[data-rv-chart]')[k].querySelector<HTMLCanvasElement>('canvas.rv-chart__canvas');
      window.__scatterPointerDelivered = new Promise(resolve => canvas!.addEventListener('pointermove', resolve, { once: true }));
    }, SCATTER);
    await freeze(page);
    let fade;
    try {
      await page.mouse.move(box!.x + o.at[0], box!.y + o.at[1]);
      await page.evaluate(() => window.__scatterPointerDelivered);
      fade = await step<number[]>(page, SCATTER, colors, 260);
    } finally {
      await thaw(page);
    }
    // Read the final pixels only after the runtime reports that its pending draws are done.
    await settled(page);
    const settledColors = await sampleFrame<number[]>(page, SCATTER, colors);
    const core = await sampleFrame<number[]>(page, SCATTER, PIXEL);
    await page.mouse.move(5, 5);
    await settled(page);
    assert.deepEqual(core, original, 'the centre keeps the point’s fill colour');
    const lastColors = fade.at(-1)!.value;
    const delta = (colors: number[]) => colors.reduce((sum: number, v: number, i: number) => sum + Math.abs(v - before[i]), 0);
    const first = delta(fade[0].value), last = delta(lastColors);
    const full = fade.find(f => f.value.every((v, i) => v === lastColors[i]))?.t;
    evidence[`${tag}: scatter frame diagnostics`] = { first, last, settled: delta(settledColors), full, original, core };
    assert.deepEqual(lastColors, settledColors, 'the final animation frame agrees with the settled render');
    assert.ok(last > 0, 'the selected point changes pixels as it grows');
    if (reduce) assert.deepEqual(fade[0].value, lastColors, 'reduced motion shows the grown point at once');
    else {
      assert.ok(first < last, `the point grows: ${first} → ${last}`);
      assert.ok(full! > 50 && full! < 220, `the point grows in about 120 ms: ${full}`);
    }
    return { first, last, full, original, core };
  });

  await check(`${tag}: the smallest scatter point keeps its fill colour`, async () => {
    const m = await model(page, SCATTER), panel = m.geometry.panels[0];
    const point = panel.items.filter((i): i is Extract<typeof i, { kind: 'point' }> => i.kind === 'point' && i.role === 'mark' && i.obs != null).sort((a, b) => a.radius - b.radius)[0];
    assert.ok(point, 'the fixture has an observation-owned point');
    const o = panel.observations[point.obs!], box = await canvasBox(page, SCATTER);
    // Read the fill half a radius up and left of the centre: inside the point at rest and on
    // hover. The fixture's smallest point lies on the origin, where the axis line crosses its
    // centre at rest, and a hovered point comes in front of that line (FEA-CH-53), so the
    // centre pixel itself turns from line to fill. Any repaint, recolour or cover of the
    // hovered point's fill still changes this pixel.
    await page.evaluate(at => { window.__probe = at; }, [point.center[0] - point.radius / 2, point.center[1] - point.radius / 2]);
    const before = await sampleFrame<number[]>(page, SCATTER, PIXEL);
    await page.mouse.move(box!.x + o.at[0], box!.y + o.at[1]);
    await settled(page);
    const after = await sampleFrame<number[]>(page, SCATTER, PIXEL);
    await page.mouse.move(5, 5);
    await settled(page);
    assert.deepEqual(after, before, `point radius ${point.radius} keeps its encoded fill`);
    return { radius: point.radius, before, after };
  });

  await check(`${tag}: a pie contour keeps the hovered slice in place`, async () => {
    const m = await model(page, PIE);
    const o = m.geometry.panels[0].observations[1];
    const { center, radius, start, end } = o.wedge!;
    const mid = (start + end) / 2 - Math.PI / 2;
    const outside = [center[0] + (radius + 3.5) * Math.cos(mid), center[1] + (radius + 3.5) * Math.sin(mid)];
    const slice = m.geometry.series[o.series!].color.slice(0, 3).map((v: number) => Math.round(v * 255));
    await page.evaluate(at => { window.__probe = at; }, outside);
    const before = await sampleFrame<number[]>(page, PIE, PIXEL);
    const edge = [center[0] + radius * Math.cos(mid), center[1] + radius * Math.sin(mid), 6];
    await page.evaluate(at => { window.__probe = at; }, edge);
    await sampleFrame<void>(page, PIE, BEFORE);
    const box = await canvasBox(page, PIE);
    await page.mouse.move(box!.x + o.at[0], box!.y + o.at[1]);
    await settled(page);
    const changed = await sampleFrame<number>(page, PIE, CHANGED);
    await page.evaluate(at => { window.__probe = at; }, outside);
    const after = await sampleFrame<number[]>(page, PIE, PIXEL);
    await page.mouse.move(5, 5);
    await settled(page);
    assert.ok(distance(before, slice) > 60, 'outside the pie before hover');
    assert.ok(distance(after, slice) > 60, `the original slice fill must not move beyond the rim: ${after} vs ${slice}`);
    assert.ok(changed > 0, `the selected slice receives an outline: ${changed} changed pixels`);
    return { before, after, slice, changed };
  });

  await check(`${tag}: rose highlights the selected wedge without moving the first`, async () => {
    const m = await model(page, ROSE);
    const panel = m.geometry.panels[0], selected = panel.observations[6], first = panel.observations[0];
    const box = await canvasBox(page, ROSE);
    const pixels = () => page.evaluate(k => {
      const c = document.querySelectorAll('figure[data-rv-chart]')[k].querySelector<HTMLCanvasElement>('canvas');
      return { width: c!.width, height: c!.height, scale: c!.width / c!.clientWidth, data: [...c!.getContext('2d')!.getImageData(0, 0, c!.width, c!.height).data] };
    }, ROSE);
    const before = await pixels();
    await page.mouse.move(box!.x + selected.at[0], box!.y + selected.at[1]);
    await settled(page);
    const after = await pixels();
    await page.mouse.move(5, 5);
    await settled(page);
    // Exclude the shared centre and compare only the angular sector of each wedge, between
    // `inner` and `outer` pixels from its rim.
    const changed = (o: Observation, inner = -Infinity, outer = 10) => {
      const w = o.wedge!, mid = (w.start + w.end) / 2, half = (w.end - w.start) / 2;
      let n = 0;
      for (let y = 0; y < before.height; y++) for (let x = 0; x < before.width; x++) {
        const dx = x / before.scale - w.center[0], dy = y / before.scale - w.center[1];
        const r = Math.hypot(dx, dy), angle = (Math.atan2(dy, dx) + Math.PI / 2 + 2 * Math.PI) % (2 * Math.PI);
        const delta = Math.abs(Math.atan2(Math.sin(angle - mid), Math.cos(angle - mid)));
        if (r < 10 || r < w.radius + inner || r > w.radius + outer || delta > half + 0.02) continue;
        const i = (y * before.width + x) * 4;
        if (Math.abs(before.data[i] - after.data[i]) + Math.abs(before.data[i + 1] - after.data[i + 1]) + Math.abs(before.data[i + 2] - after.data[i + 2]) > 15) n++;
      }
      return n;
    };
    // The first wedge steps back with the others, in place: nothing is drawn past its rim.
    const untouched = changed(first, 2, 10), outlined = changed(selected);
    assert.equal(untouched, 0, `the first wedge must not move or be outlined: ${untouched} changed pixels past its rim`);
    assert.ok(outlined > 10, `the selected wedge receives a contour: ${outlined} changed pixels`);
    return { untouched, outlined };
  });

  await check(`${tag}: drag-zoom and reset glide; wheel zoom lands at once`, async () => {
    const m = await model(page, LINE);
    const plot = m.geometry.panels[0].plot;
    const box = await canvasBox(page, LINE);
    const probe = `const m = window.__richview.charts()[k]; const p = m.geometry.panels[0];
      return { domain: p.x.domain, left: p.plot.x, readout: !figure.querySelector('.rv-chart__readout').hidden };`;
    const startDomain = domainOf(m);
    const y = box!.y + plot.y + plot.h / 2;
    // A point inside the window to be dragged, just under the plot's top, where no line runs.
    await page.evaluate(p => { window.__probe = p; }, [plot.x + plot.w * 0.45, plot.y + 3]);
    const empty = await sampleFrame<number[]>(page, LINE, PIXEL);
    await page.mouse.move(box!.x + plot.x + plot.w * 0.3, y);
    await page.mouse.down();
    await page.mouse.move(box!.x + plot.x + plot.w * 0.6, y, { steps: 4 });
    // On a line chart the crosshair always has a target; the band shows anyway, and the
    // crosshair and readout let go while the drag lasts (FEA-CH-49).
    const banded = await sampleFrame<number[]>(page, LINE, PIXEL);
    const during = await page.evaluate(k => window.__richview!.charts()[k].target, LINE);
    assert.ok(distance(empty, banded) > 8, `the dragged window is tinted: ${empty} → ${banded}`);
    assert.equal(during, null, 'the crosshair lets go while dragging');
    // The mouse up happens inside the page so the glide is timed from it.
    const up = await frames<ZoomSample>(page, LINE, `canvas.dispatchEvent(new PointerEvent('pointerup', { clientX: ${box!.x + plot.x + plot.w * 0.6}, clientY: ${y}, pointerType: 'mouse', button: 0, bubbles: true }))`, probe, 900);
    await page.mouse.up();
    await settled(page);
    const zoomed = await model(page, LINE);
    assert.ok(zoomed.zoom, 'the drag zoomed');
    const final = zoomed.zoom;
    const inBetween = up.filter(f => f.value.domain[0] > startDomain[0] + 1 && Math.abs(f.value.domain[0] - final[0]) > (final[1] - final[0]) * 0.01);
    const lefts = up.map(f => f.value.left);
    assert.ok(Math.max(...lefts) - Math.min(...lefts) < 0.5, `the plot's left edge stays put: ${Math.min(...lefts)}–${Math.max(...lefts)}`);
    const arrived = up.find(f => Math.abs(f.value.domain[0] - final[0]) <= (final[1] - final[0]) * 0.002)?.t;
    if (reduce) assert.equal(inBetween.length, 0, 'reduced motion zooms at once');
    else {
      // Under a loaded host frames drop; three in-between frames still show a glide.
      assert.ok(inBetween.length >= 3, `the zoom glides: ${inBetween.length} frames between`);
      assert.ok(arrived! > 450 && arrived! < 850, `in about 600 ms: ${arrived}`);
      assert.ok(inBetween.every(f => !f.value.readout), 'no readout during the glide');
    }
    // Reset glides back to the whole series.
    const reset = await frames<ZoomSample>(page, LINE, "figure.querySelector('.rv-chart__action--reset').click()", probe, 900);
    const whole = (await model(page, LINE));
    assert.equal(whole.zoom, null, 'reset clears the zoom');
    const resetBetween = reset.filter(f => f.value.domain[0] < final[0] - 1 && f.value.domain[0] > domainOf(whole)[0] + 1);
    if (!reduce) assert.ok(resetBetween.length >= 3, `the reset glides: ${resetBetween.length}`);
    // Ctrl + wheel zooms around the pointer at once.
    await page.mouse.move(box!.x + plot.x + plot.w / 2, y);
    const wheel = await frames<ZoomSample>(page, LINE, `canvas.dispatchEvent(new WheelEvent('wheel', { deltaY: -100, ctrlKey: true, clientX: ${box!.x + plot.x + plot.w / 2}, clientY: ${y}, bubbles: true, cancelable: true }))`, probe, 300);
    const changed = [...new Set(wheel.map(f => f.value.domain.join()))];
    assert.equal(changed.length, 1, `wheel zoom applies at once: ${changed.length} distinct windows`);
    assert.notEqual(changed[0], domainOf(whole).join(), 'and zooms');
    await page.evaluate(() => (document.querySelector('figure[data-rv-chart] .rv-chart__action--reset')! as HTMLElement).click());
    await settled(page);
    return { arrived, between: inBetween.length, reset: resetBetween.length };
  });

  await check(`${tag}: the readout holds about 250 ms after the pointer leaves, then fades in 100 ms`, async () => {
    const m = await model(page, LINE);
    const o = m.geometry.panels[0].observations[5];
    const box = await canvasBox(page, LINE);
    await page.mouse.move(box!.x + o.x, box!.y + o.at[1]);
    await page.waitForFunction(() => !(document.querySelector('figure[data-rv-chart] .rv-chart__readout')! as HTMLElement).hidden);
    const before = Math.floor(250 - FRAME_MS), after = Math.ceil(250 + FRAME_MS);
    await page.clock.pauseAt(await page.evaluate(() => Date.now() + 100));
    try {
      await page.locator('figure[data-rv-chart]').nth(LINE).locator('canvas.rv-chart__canvas').dispatchEvent('pointerleave', { pointerType: 'mouse' });
      await page.clock.runFor(before);
      assert.equal(await page.locator('figure[data-rv-chart]').nth(LINE).locator('.rv-chart__readout').evaluate(n => (n as HTMLElement).hidden), false, `still shown after ${before} ms`);
      await page.clock.runFor(after - before);
      const readout = page.locator('figure[data-rv-chart]').nth(LINE).locator('.rv-chart__readout');
      if (reduce) {
        assert.equal(await readout.evaluate(n => (n as HTMLElement).hidden), true, `gone by ${after} ms`);
      } else {
        assert.deepEqual(await readout.evaluate(n => [(n as HTMLElement).hidden, n.classList.contains('rv-chart__readout--leaving')]), [false, true], `fading at ${after} ms`);
        await page.clock.runFor(100 + Math.ceil(FRAME_MS));
        assert.deepEqual(await readout.evaluate(n => [(n as HTMLElement).hidden, n.classList.contains('rv-chart__readout--leaving')]), [true, false], `gone ${100 + Math.ceil(FRAME_MS)} ms later`);
      }
    } finally {
      await page.clock.resume();
    }
    await page.mouse.move(5, 5);
    const transition = await page.evaluate(() => getComputedStyle(document.querySelector('.rv-chart__readout')!).transitionDuration);
    assert.equal(transition, reduce ? '0s' : '0.18s, 0.1s', 'the readout glides between observations and fades out only with motion');
    return { visible_at: before, hidden_by: after, transition };
  });

  await check(`${tag}: the overview strip follows the zoom and drives it`, async () => {
    const figure = page.locator('figure[data-rv-chart]').nth(LINE);
    // Start from the whole series, whatever an earlier check left.
    if ((await model(page, LINE)).zoom) {
      await page.evaluate(() => (document.querySelector('figure[data-rv-chart] .rv-chart__action--reset')! as HTMLElement).click());
      await settled(page);
    }
    assert.equal(await figure.locator('.rv-chart__overview').count(), 0, 'no strip before a zoom');
    const m = await model(page, LINE);
    const extent = m.geometry.panels[0].x!.extent;
    const span = extent[1] - extent[0];
    // Keyboard zoom (+) lands at once; then set a known window by dragging.
    await figure.locator('.rv-chart__frame').focus();
    await page.keyboard.press('+');
    await settled(page);
    const strip = figure.locator('.rv-chart__overview');
    assert.equal(await strip.count(), 1, 'a zoom shows the strip');
    const handle = strip.locator('.rv-chart__overview-window');
    const read = async () => {
      const z = (await model(page, LINE)).zoom;
      const s = await strip.boundingBox(), w = await handle.boundingBox();
      return { zoom: z, left: (w!.x - s!.x) / s!.width, width: w!.width / s!.width };
    };
    let state = await read();
    const whole = (await model(page, LINE)).geometry.panels[0].x;
    assert.ok(Math.abs(state.left - (state.zoom![0] - extent[0]) / span) < 0.02, `the window sits where the zoom is: ${JSON.stringify(state)}`);
    // Dragging the window pans by the same share of the series.
    const before = state.zoom;
    const w0 = await handle.boundingBox(), s0 = await strip.boundingBox();
    await page.mouse.move(w0!.x + w0!.width / 2, w0!.y + w0!.height / 2);
    await page.mouse.down();
    await page.mouse.move(w0!.x + w0!.width / 2 + s0!.width * 0.1, w0!.y + w0!.height / 2, { steps: 5 });
    await page.mouse.up();
    state = await read();
    const moved = (state.zoom![0] - before![0]) / span;
    assert.ok(Math.abs(moved - 0.1 * (whole!.domain[1] - whole!.domain[0]) / span) < 0.03, `dragging pans: ${moved}`);
    assert.ok(Math.abs((state.zoom![1] - state.zoom![0]) - (before![1] - before![0])) < span * 1e-6, 'and keeps the width');
    // Keys on the window: → pans a tenth of the window, − zooms out, Home resets.
    await handle.focus();
    // + zooms in around the window's centre, leaving room on both sides.
    const wide = state.zoom;
    await page.keyboard.press('+');
    await page.keyboard.press('+');
    state = await read();
    assert.ok(state.zoom![1] - state.zoom![0] < (wide![1] - wide![0]) * 0.7, '+ zooms in');
    const k0 = state.zoom;
    await page.keyboard.press('ArrowRight');
    state = await read();
    assert.ok(Math.abs((state.zoom![0] - k0![0]) - (k0![1] - k0![0]) * 0.1) < (k0![1] - k0![0]) * 0.02, '→ pans a tenth of the window');
    await page.keyboard.press('-');
    state = await read();
    assert.ok(state.zoom![1] - state.zoom![0] > (k0![1] - k0![0]) * 1.2, '− zooms out');
    const valuetext = await handle.getAttribute('aria-valuetext');
    assert.match(valuetext!, /^From \d{4}-\d{2}-\d{2} to \d{4}-\d{2}-\d{2}$/);
    await page.keyboard.press('Home');
    await settled(page);
    assert.equal((await model(page, LINE)).zoom, null, 'Home resets');
    assert.equal(await strip.count(), 0, 'and the strip goes');
    assert.equal(await page.evaluate(() => document.activeElement!.classList.contains('rv-chart__frame')), true, 'focus returns to the chart');
    // A press on the strip outside the window moves the window there.
    await page.keyboard.press('+');
    await settled(page);
    const s1 = await strip.boundingBox();
    await page.mouse.click(s1!.x + s1!.width * 0.92, s1!.y + s1!.height / 2);
    state = await read();
    assert.ok(state.left + state.width > 0.9, `the window moves to the press: ${JSON.stringify(state)}`);
    await page.keyboard.press('Escape');
    await figure.locator('.rv-chart__frame').focus();
    await page.keyboard.press('Escape');
    await settled(page);
    // Scatter plots zoom without a strip.
    const scatter = page.locator('figure[data-rv-chart]').nth(SCATTER);
    await scatter.locator('.rv-chart__frame').focus();
    await page.keyboard.press('+');
    await settled(page);
    assert.ok((await model(page, SCATTER)).zoom, 'the scatter zoomed');
    assert.equal(await scatter.locator('.rv-chart__overview').count(), 0, 'without a strip');
    await page.keyboard.press('Escape');
    await settled(page);
    return { valuetext };
  });
  await context.close();
}

await check('touch pinches and pans only in the expanded view', async () => {
  const context = await h.browser.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });
  const page = await context.newPage();
  watchErrors(page, errors, 'touch');
  await page.goto(`${inputs.base}/feedback/report.html`);
  await page.waitForFunction(() => window.__richview);
  await settled(page);
  // Fingers move along the plot's own x axis. On this phone held upright the expanded chart is
  // turned a quarter clockwise (FEA-CH-68), so that axis runs down the screen.
  await page.evaluate(() => {
    window.__finger = (canvas, id, type, x) => {
      const r = canvas.getBoundingClientRect();
      const m = new DOMMatrixReadOnly(getComputedStyle(canvas.closest('dialog') ?? document.body).transform);
      const turned = Math.abs(m.b - 1) < 1e-6 && Math.abs(m.c + 1) < 1e-6;
      const y = canvas.offsetHeight / 2;
      const [clientX, clientY] = turned ? [r.right - y, r.top + x] : [r.left + x, r.top + y];
      canvas.dispatchEvent(new PointerEvent(type, { pointerId: id, pointerType: 'touch', clientX, clientY, bubbles: true, isPrimary: id === 1 || id === 7 }));
    };
  });
  const pinch = (selector: string, k: number) => page.evaluate(({ selector, k }) => {
    const canvas = document.querySelectorAll(selector)[k];
    const w = (canvas as HTMLElement).offsetWidth;
    const fire = (type: string, id: number, x: number) => window.__finger(canvas as HTMLCanvasElement, id, type, x);
    fire('pointerdown', 1, w * 0.4); fire('pointerdown', 2, w * 0.5);
    fire('pointermove', 2, w * 0.55);
    for (let s = 1; s <= 5; s++) fire('pointermove', 2, w * (0.5 + 0.1 * s));
    fire('pointerup', 2, w * 0.9); fire('pointerup', 1, w * 0.4);
  }, { selector, k });
  await pinch('figure[data-rv-chart] canvas.rv-chart__canvas', LINE);
  await settled(page);
  assert.equal((await page.evaluate(() => window.__richview!.charts()[0].zoom)), null, 'inline, a pinch does not zoom the chart');
  const inline = await page.evaluate(() => getComputedStyle(document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas.rv-chart__canvas')!).touchAction);
  assert.equal(inline, 'pan-y pinch-zoom', 'inline, touch scrolls and zooms the page');
  await page.locator('figure[data-rv-chart]').nth(LINE).locator('.rv-chart__action--expand').click();
  await page.locator('dialog.rv-chart-dialog canvas.rv-chart__canvas').waitFor();
  await settled(page);
  // The expanded chart is read through its overview strip: the window's share of the series,
  // in the strip's own layout, which turns with the chart.
  const windowShare = () => page.evaluate(() => {
    const strip = document.querySelector('dialog .rv-chart__overview');
    if (!strip) return null;
    const m = new DOMMatrixReadOnly(getComputedStyle(strip.closest('dialog')!).transform);
    const s = strip.getBoundingClientRect(), w = strip.querySelector('.rv-chart__overview-window')!.getBoundingClientRect();
    return Math.abs(m.b - 1) < 1e-6
      ? { left: (w.top - s.top) / s.height, width: w.height / s.height }
      : { left: (w.left - s.left) / s.width, width: w.width / s.width };
  });
  const turn = await page.evaluate(() => {
    const m = new DOMMatrixReadOnly(getComputedStyle(document.querySelector('dialog.rv-chart-dialog')!).transform);
    const plot = document.querySelector<HTMLCanvasElement>('dialog canvas.rv-chart__canvas');
    return { matrix: [m.a, m.b, m.c, m.d].map(v => Math.round(v * 1000) / 1000), plot: [(plot! as HTMLElement).offsetWidth, (plot! as HTMLElement).offsetHeight] };
  });
  assert.deepEqual(turn.matrix, [0, 1, -1, 0], `a phone held upright turns the expanded chart a quarter (FEA-CH-68): ${JSON.stringify(turn)}`);
  assert.ok(turn.plot[0] > turn.plot[1], `the turned chart is laid out in landscape: ${turn.plot}`);
  assert.equal(await page.evaluate(() => getComputedStyle(document.querySelector<HTMLCanvasElement>('dialog canvas.rv-chart__canvas')!).touchAction), 'none');
  assert.equal(await windowShare(), null, 'the expanded chart starts whole');
  await pinch('dialog canvas.rv-chart__canvas', 0);
  await settled(page);
  const zoomed = await windowShare();
  assert.ok(zoomed && zoomed.width < 0.5, `a pinch zooms the expanded chart: ${JSON.stringify(zoomed)}`);
  // One finger pans the zoomed chart.
  await page.evaluate(() => {
    const canvas = document.querySelector<HTMLCanvasElement>('dialog canvas.rv-chart__canvas');
    const w = canvas!.offsetWidth;
    const fire = (type: string, x: number) => window.__finger(canvas as HTMLCanvasElement, 7, type, x);
    fire('pointerdown', w * 0.6);
    for (let s = 1; s <= 6; s++) fire('pointermove', w * (0.6 - 0.05 * s));
    fire('pointerup', w * 0.3);
  });
  await settled(page);
  const panned = await windowShare();
  assert.ok(panned!.left > zoomed.left + 0.02, `a drag to the left pans later: ${zoomed.left} → ${panned!.left}`);
  assert.ok(Math.abs(panned!.width - zoomed.width) < 0.005, 'without changing the width');
  // The overview strip turns too: a press on it centres the window where the finger lands, and
  // a drag moves it along the strip, down the screen.
  const strip = page.locator('dialog .rv-chart__overview');
  const along = async (share: number) => {
    const box = await strip.boundingBox();
    return { x: box!.x + box!.width / 2, y: box!.y + box!.height * share };
  };
  const press = await along(0.25);
  await page.touchscreen.tap(press.x, press.y);
  await settled(page);
  const centred = await windowShare();
  const aim = Math.min(Math.max(0.25, panned!.width / 2), 1 - panned!.width / 2);
  assert.ok(Math.abs(centred!.left + centred!.width / 2 - aim) < 0.03, `a press on the turned strip centres the window there: ${JSON.stringify(centred)}`);
  await page.evaluate(() => {
    const handle = document.querySelector('dialog .rv-chart__overview-window');
    const strip = handle!.parentElement;
    const r = handle!.getBoundingClientRect();
    const fire = (target: Element|null, type: string, dy: number) => target!.dispatchEvent(new PointerEvent(type, { pointerId: 9, pointerType: 'touch', clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 + dy, bubbles: true, isPrimary: true }));
    fire(handle, 'pointerdown', 0);
    for (let s = 1; s <= 4; s++) fire(handle, 'pointermove', strip!.clientWidth * 0.05 * s);
    fire(handle, 'pointerup', strip!.clientWidth * 0.2);
  });
  await settled(page);
  const dragged = await windowShare();
  assert.ok(dragged!.left > centred!.left + 0.1, `a drag down the turned strip moves the window later: ${centred!.left} → ${dragged!.left}`);
  // A wheel pans along the plot's x axis, which runs down the turned screen: scrolling down pans
  // later, and scrolling sideways leaves the window where it is.
  const wheel = (deltaX: number, deltaY: number) => page.evaluate(({ deltaX, deltaY }) => {
    const canvas = document.querySelector<HTMLCanvasElement>('dialog canvas.rv-chart__canvas');
    const r = canvas!.getBoundingClientRect();
    canvas!.dispatchEvent(new WheelEvent('wheel', { deltaX, deltaY, clientX: r.left + r.width / 2, clientY: r.top + r.height / 2, bubbles: true, cancelable: true }));
  }, { deltaX, deltaY });
  await wheel(0, -120);
  await settled(page);
  const wheeled = await windowShare();
  assert.ok(wheeled!.left < dragged!.left - 0.01, `scrolling up the turned chart pans earlier: ${dragged!.left} → ${wheeled!.left}`);
  await wheel(120, 0);
  await settled(page);
  assert.ok(Math.abs((await windowShare())!.left - wheeled!.left) < 0.002, 'scrolling across the turned chart does not pan it');
  // Hiding a series lays the turned chart out again; it still fits the dialog.
  const series = page.locator('dialog.rv-chart-dialog [data-rv-series]').first();
  await series.click();
  await settled(page);
  const overflow = await page.evaluate(() => { const d = document.querySelector('dialog.rv-chart-dialog'); return d!.scrollHeight - d!.clientHeight; });
  assert.ok(overflow <= 1, `with a series hidden the turned chart still fits its dialog: ${overflow}px over`);
  // The value axis runs to the left on the turned screen. Without the production mapping: bars
  // grow rightwards from the baseline at the frame's left, so a tap a third of the way in from the
  // left lies inside North's bars (30 and 50, of a scale reaching beyond 70); a mirrored value
  // axis would put it above them. Categories run down the screen, North first.
  // A phone has no Escape key: the reader taps Close.
  await page.locator('dialog.rv-chart-dialog').getByRole('button', { name: 'Close', exact: true }).tap();
  await page.locator('dialog.rv-chart-dialog').waitFor({ state: 'hidden' });
  await settled(page);
  await page.locator('figure[data-rv-chart]').nth(BAR).locator('.rv-chart__action--expand').click();
  await page.locator('dialog.rv-chart-dialog canvas.rv-chart__canvas').waitFor();
  await settled(page);
  const frame = await page.locator('dialog .rv-chart__frame').boundingBox();
  const readout = page.locator('dialog .rv-chart__readout:not([hidden])');
  await page.touchscreen.tap(frame!.x + frame!.width * 0.33, frame!.y + frame!.height * 0.17);
  await settled(page);
  assert.match(await readout.innerText(), /^North\b/, 'a tap inside a short bar of the turned chart reads it');
  await context.close();
  return { turn, zoomed, panned, centred, dragged };
});

// Entrances (FEA-CH-51): the first screen keeps its painted state; a chart below it waits for
// the reader, plays once when half of it shows and never replays. No settled() call here: it
// finishes every entrance at once (FEA-CH-54).
await check('motion: a chart below the first screen enters once, when half of it shows', async () => {
  const context = await h.browser.newContext({ viewport: { width: 1440, height: 700 }, reducedMotion: 'no-preference' });
  const page = await context.newPage();
  watchErrors(page, errors, 'entrance');
  await page.goto(`${inputs.base}/feedback/report.html`);
  await page.waitForFunction(() => window.__richview && window.__richview.charts().length === 5);
  await page.waitForTimeout(400);
  const ids = await page.evaluate(() => [...document.querySelectorAll('figure[data-rv-chart]')].map(f => f.id));
  const waiting = await page.evaluate(() => window.__richview!.pending());
  assert.ok(!waiting.includes(ids[LINE]), `the first-screen chart is not waiting: ${waiting}`);
  assert.ok(waiting.includes(ids[PIE]), `a chart below the first screen waits for the reader: ${waiting}`);
  // Ink: canvas pixels that differ from the canvas's corner, sampled every fourth pixel.
  const INK = `
    const ctx = canvas.getContext('2d');
    const d = ctx.getImageData(0, 0, canvas.width, canvas.height).data;
    let n = 0;
    for (let i = 0; i < d.length; i += 16) if (Math.abs(d[i] - d[0]) + Math.abs(d[i + 1] - d[1]) + Math.abs(d[i + 2] - d[2]) > 30) n++;
    return n;`;
  const enter = await frames<number>(page, PIE, "figure.scrollIntoView({ block: 'center' })", INK, 1200);
  const last = enter.at(-1)!.value;
  const moving = enter.filter(f => Math.abs(f.value - last) > last * 0.01);
  const done = moving.length ? moving.at(-1)!.t : 0;
  assert.ok(enter[0].value < last * 0.9, `the slices start partly drawn: ${enter[0].value} of ${last}`);
  assert.ok(done > 350 && done < 1000, `and fan out in about 700 ms: ${Math.round(done)}`);
  assert.ok(!(await page.evaluate(() => window.__richview!.pending())).includes(ids[PIE]), 'then the chart is settled');
  await page.evaluate(() => window.scrollTo(0, 0));
  await page.waitForTimeout(200);
  const again = await frames<number>(page, PIE, "figure.scrollIntoView({ block: 'center' })", INK, 400);
  assert.ok(again.every(f => Math.abs(f.value - last) <= last * 0.01), `scrolling back never replays it: ${again.map(f => f.value)}`);
  await context.close();
  return { first: enter[0].value, last, done: Math.round(done) };
});

// Decal markers have different silhouettes, but hover must never repaint their centres.
for (const shape of ['circle', 'square', 'triangle', 'diamond', 'plus', 'cross']) {
  await check(`decal ${shape}: the original centre is preserved`, async () => {
    const context = await h.browser.newContext({ viewport: { width: 1440, height: 1000 }, reducedMotion: 'reduce' });
    try {
      const page = await context.newPage();
      watchErrors(page, errors, `decal ${shape}`);
      await page.goto(`${inputs.base}/decals/report.html`);
      await page.waitForFunction(() => window.__richview);
      await settled(page);
      const panel = (await model(page, 0)).geometry.panels[0];
      const marks = panel.items.filter((i): i is Extract<typeof i, { kind: 'point' }> => i.kind === 'point' && i.role === 'mark' && i.obs != null);
      const point = marks.find(mark => mark.shape === shape);
      assert.ok(point, `missing marker shape ${shape}; rendered shapes: ${[...new Set(marks.map(mark => mark.shape))].join(', ') || 'none'}`);
      const box = await canvasBox(page, 0), observation = panel.observations[point.obs!];
      await page.evaluate(at => { window.__probe = at; }, point.center);
      const before = await sampleFrame<number[]>(page, 0, PIXEL);
      await page.mouse.move(box!.x + observation.at[0], box!.y + observation.at[1]);
      await settled(page);
      assert.equal((await model(page, 0)).target?.observation, point.obs);
      const after = await sampleFrame<number[]>(page, 0, PIXEL);
      assert.deepEqual(after, before, `the ${shape} centre keeps its mark or hollow interior`);
      return { radius: point.radius, before, after };
    } finally { await context.close(); }
  });
}

// Exact device-pixel probes for the ring are separate from the one-frame timing checks.
{
  const context = await h.browser.newContext({ viewport: { width: 1280, height: 960 }, deviceScaleFactor: 2, reducedMotion: 'reduce' });
  try {
    const page = await context.newPage();
    watchErrors(page, errors, 'selection ring');
    for (const style of ringStyles) await check(style + ' ring colours', () => verifyPalette(page, inputs.base, style));
    for (const kind of ['reduced-scatter', 'omitted-bubble']) await check(kind + ' selection', () => verifyOmitted(page, inputs.base, kind));
    for (const shape of ['plus', 'diamond']) await check('sized ' + shape + ' ring', () => verifySizedMarker(page, inputs.base, shape));
  } finally { await context.close(); }
}

// Each contained observation receives feedback on every owned mark, never its hit rectangle.
for (const [name, index] of [['feedback', 0], ['dumbbell', 0], ['combo', 2], ['waffle', 1], ['lollipop', 0], ['gauge', 0]] as const) {
  await check(`contained ${name}: feedback follows the observation's marks`, async () => {
    const context = await h.browser.newContext({ viewport: { width: 1440, height: 1000 }, reducedMotion: 'no-preference' });
    try {
      const page = await context.newPage();
      watchErrors(page, errors, name);
      await page.goto(`${inputs.base}/${name}/report.html`);
      await page.waitForFunction(() => window.__richview);
      await settled(page);
      const chart = name === 'feedback' ? BAR : 0;
      const m = await model(page, chart), panel = m.geometry.panels[0], o = panel.observations[index];
      const owned = panel.items.filter(i => i.role === 'mark' && i.obs === index);
      const box = await canvasBox(page, chart);
      await page.evaluate(k => {
        const c = document.querySelectorAll('figure[data-rv-chart]')[k].querySelector<HTMLCanvasElement>('canvas');
        window.__markBefore = c!.getContext('2d')!.getImageData(0, 0, c!.width, c!.height).data;
      }, chart);
      await freeze(page);
      await page.mouse.move(box!.x + o.at[0], box!.y + o.at[1]);
      const unchanged = await page.evaluate(k => {
        const c = document.querySelectorAll('figure[data-rv-chart]')[k].querySelector<HTMLCanvasElement>('canvas');
        return c!.getContext('2d')!.getImageData(0, 0, c!.width, c!.height).data.every((value, i) => value === window.__markBefore[i]);
      }, chart);
      assert.ok(unchanged, 'hover starts at rest instead of flashing a hit box');
      await step(page, chart, 'return 0;', 200);
      assert.equal((await model(page, chart)).target?.observation, index, 'the pointer selected the intended observation');
      const result = await page.evaluate(({ chart, owned }) => {
        const c = document.querySelectorAll('figure[data-rv-chart]')[chart].querySelector<HTMLCanvasElement>('canvas');
        const before = window.__markBefore, after = c!.getContext('2d')!.getImageData(0, 0, c!.width, c!.height).data, scale = c!.width / c!.clientWidth;
        const changes = owned.filter((i): i is Extract<typeof i, { kind: 'rect' | 'point' }> => i.kind === 'rect' || i.kind === 'point').map(mark => {
          const r = mark.kind === 'rect' ? mark.rect : { x: mark.center[0] - mark.radius, y: mark.center[1] - mark.radius, w: mark.radius * 2, h: mark.radius * 2 };
          let n = 0;
          const x0 = Math.max(0, Math.floor((r.x - 4) * scale)), x1 = Math.min(c!.width, Math.ceil((r.x + r.w + 4) * scale));
          const y0 = Math.max(0, Math.floor((r.y - 4) * scale)), y1 = Math.min(c!.height, Math.ceil((r.y + r.h + 4) * scale));
          for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) {
            const j = (y * c!.width + x) * 4;
            if (Math.abs(before[j] - after[j]) + Math.abs(before[j + 1] - after[j + 1]) + Math.abs(before[j + 2] - after[j + 2]) > 15) n++;
          }
          return n;
        });
        const pointCentres = owned.filter((i): i is Extract<typeof i, { kind: 'point' }> => i.kind === 'point').map(point => {
          const x = Math.round(point.center[0] * scale), y = Math.round(point.center[1] * scale), i = (y * c!.width + x) * 4;
          return { before: [...before.slice(i, i + 4)], after: [...after.slice(i, i + 4)] };
        });
        return { changes, pointCentres, identical: after.every((value, i) => value === before[i]) };
      }, { chart, owned });
      if (name === 'gauge') {
        assert.ok(o.area, 'the gauge has a pointer area');
        const sample = await page.evaluate(({ chart, at, area }) => {
          const c = document.querySelectorAll('figure[data-rv-chart]')[chart].querySelector<HTMLCanvasElement>('canvas');
          const before = window.__markBefore, after = c!.getContext('2d')!.getImageData(0, 0, c!.width, c!.height).data, scale = c!.width / c!.clientWidth;
          const changed = (x: number, y: number) => {
            x = Math.round(x * scale); y = Math.round(y * scale);
            if (x < 0 || y < 0 || x >= c!.width || y >= c!.height) return false;
            const i = (y * c!.width + x) * 4;
            return Math.abs(before[i] - after[i]) + Math.abs(before[i + 1] - after[i + 1]) + Math.abs(before[i + 2] - after[i + 2]) > 15;
          };
          const center = [area.x + area.w / 2, area.y + area.w / 2], delta = [at[0] - center[0], at[1] - center[1]], length = Math.hypot(...delta);
          let bandChanges = 0;
          for (let d = -40; d <= 40; d++) for (let dx = -1; dx <= 1; dx++) for (let dy = -1; dy <= 1; dy++)
            if (changed(at[0] + d * delta[0] / length + dx, at[1] + d * delta[1] / length + dy)) bandChanges++;
          let cornerChanges = 0;
          for (const x of [area.x, area.x + area.w]) for (const y of [area.y, area.y + area.h])
            for (let dx = -2; dx <= 2; dx++) for (let dy = -2; dy <= 2; dy++) if (changed(x + dx, y + dy)) cornerChanges++;
          return { bandChanges, cornerChanges };
        }, { chart, at: o.at, area: o.area });
        assert.ok(sample.bandChanges > 0, 'the selected gauge band receives a contour');
        assert.equal(sample.cornerChanges, 0, 'the gauge hit rectangle stays invisible');
        return sample;
      }
      assert.ok(owned.length > 0, 'the observation owns its painted marks');
      const { changes, pointCentres } = result;
      assert.ok(pointCentres.every(p => p.before.every((v, i) => v === p.after[i])), `point centres keep their original fill: ${JSON.stringify(pointCentres)}`);
      assert.ok(changes.length && changes.every(n => n > 0), `every owned shape receives a contour: ${changes}`);
      return { marks: owned.length, changes };
    } finally { await context.close(); }
  });
}

await check('sankey: a hovered node or ribbon takes a dark outline and the other marks keep their colour', async () => {
  const context = await h.browser.newContext({ viewport: { width: 1440, height: 1000 }, reducedMotion: 'reduce' });
  try {
    const page = await context.newPage();
    watchErrors(page, errors, 'sankey');
    await page.goto(`${inputs.base}/sankey/report.html`);
    await page.waitForFunction(() => window.__richview);
    await settled(page);
    const results = [];
    for (const index of [2, 9]) {
      await page.mouse.move(5, 5);
      await settled(page);
      const panel = (await model(page, 0)).geometry.panels[0];
      const observation = panel.observations[index];
      const mark = panel.items.find(item => item.role === 'mark' && item.obs === index);
      assert.ok(mark, `observation ${index} owns a shape`);
      assert.ok(['area', 'rect'].includes(mark.kind), `observation ${index} owns a ribbon or node`);
      const box = await canvasBox(page, 0);
      const pixels = () => page.evaluate(at => {
        const canvas = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas');
        const scale = canvas!.width / canvas!.clientWidth;
        const ctx = canvas!.getContext('2d');
        return {
          mark: [...ctx!.getImageData(Math.round(at[0] * scale), Math.round(at[1] * scale), 1, 1).data],
          chart: [...ctx!.getImageData(0, 0, canvas!.width, canvas!.height).data],
        };
      }, observation.at);
      // Another mark, far from this one: it must not step back (the outline answers, not a dimming).
      const other = panel.observations[index === 2 ? 9 : 2].at;
      const colourAt = (at: Point) => page.evaluate(at => {
        const canvas = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas');
        const scale = canvas!.width / canvas!.clientWidth;
        return [...canvas!.getContext('2d')!.getImageData(Math.round(at[0] * scale), Math.round(at[1] * scale), 1, 1).data];
      }, at);
      const before = await pixels();
      const otherBefore = await colourAt(other);
      await page.mouse.move(box!.x + observation.at[0], box!.y + observation.at[1]);
      await settled(page);
      assert.equal((await model(page, 0)).target?.observation, index, 'the intended mark is selected');
      const after = await pixels();
      assert.deepEqual(after.mark, before.mark, `observation ${index} keeps its colour`);
      assert.deepEqual(await colourAt(other), otherBefore, `other marks keep their colour for observation ${index}`);
      const difference = after.chart.reduce((sum, value, i) => sum + Math.abs(value - before.chart[i]), 0);
      assert.ok(difference > 0, `observation ${index} takes a dark outline`);
      results.push({ index, difference });
    }
    return results;
  } finally { await context.close(); }
});

await check('contained fallback: the hit outline fades in', async () => {
  const context = await h.browser.newContext({ viewport: { width: 1440, height: 1000 }, reducedMotion: 'no-preference' });
  try {
    const page = await context.newPage();
    watchErrors(page, errors, 'calendar');
    await page.goto(`${inputs.base}/calendar/report.html`);
    await page.waitForFunction(() => window.__richview);
    await settled(page);
    const o = (await model(page, 0)).geometry.panels[0].observations[0];
    const box = await canvasBox(page, 0);
    await page.evaluate(() => { const c = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas'); window.__fallbackBefore = c!.getContext('2d')!.getImageData(0, 0, c!.width, c!.height).data; });
    const delta = () => page.evaluate(() => {
      const c = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas'), a = c!.getContext('2d')!.getImageData(0, 0, c!.width, c!.height).data, b = window.__fallbackBefore;
      return a.reduce((sum: number, value: number, i: number) => sum + Math.abs(value - b[i]), 0);
    });
    await freeze(page);
    await page.mouse.move(box!.x + o.at[0], box!.y + o.at[1]);
    const first = await delta();
    await step(page, 0, 'return 0;', 60); const middle = await delta();
    await step(page, 0, 'return 0;', 60); const last = await delta();
    assert.equal(first, 0, `no box flashes at the beginning: ${first}`);
    assert.ok(middle > 0 && middle < last, `the fallback outline fades in: ${first}, ${middle}, ${last}`);
    return { first, middle, last };
  } finally { await context.close(); }
});

await check('streamgraph: the crosshair, the readout and a ringed dot on every layer', async () => {
  const context = await h.browser.newContext({ viewport: { width: 1440, height: 1000 }, reducedMotion: 'reduce' });
  try {
    const page = await context.newPage();
    watchErrors(page, errors, 'streamgraph');
    await page.goto(`${inputs.base}/streamgraph/report.html`);
    await page.waitForFunction(() => window.__richview);
    await settled(page);
    const m = await model(page, 0), panel = m.geometry.panels[0], o = panel.observations[5];
    assert.ok(o.dots!.length > 0, 'the fixture has layer dot positions');
    const box = await canvasBox(page, 0);
    await page.evaluate(() => { const c = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas'); window.__streamBefore = c!.getContext('2d')!.getImageData(0, 0, c!.width, c!.height).data; });
    // Above every layer, so that no layer is under the pointer, none steps back and every layer takes its dot.
    await page.mouse.move(box!.x + o.at[0], box!.y + panel.plot.y + 2);
    await settled(page);
    assert.equal((await model(page, 0)).target?.observation, 5);
    assert.equal(await page.locator('figure[data-rv-chart] .rv-chart__readout').isVisible(), true, 'the readout remains visible');
    const result = await page.evaluate(({ o, plot }) => {
      const c = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas'), before = window.__streamBefore;
      const after = c!.getContext('2d')!.getImageData(0, 0, c!.width, c!.height).data, scale = c!.width / c!.clientWidth;
      const changed = (x: number, y: number) => { const i = (y * c!.width + x) * 4; return Math.abs(before[i] - after[i]) + Math.abs(before[i + 1] - after[i + 1]) + Math.abs(before[i + 2] - after[i + 2]) > 15; };
      // The dots sit on the layers' upper edges, a ring round each, beside the crosshair.
      let dots = 0, crosshair = 0;
      for (let y = Math.max(0, Math.floor(plot.y * scale)); y < Math.min(c!.height, Math.ceil((plot.y + plot.h) * scale)); y++) {
        for (let x = Math.max(0, Math.floor((o.x - 10) * scale)); x < Math.min(c!.width, Math.ceil((o.x + 10) * scale)); x++) {
          if (Math.abs(x / scale - o.x) > 3 && changed(x, y)) dots++;
        }
      }
      for (let y = Math.max(0, Math.floor(plot.y * scale)); y < Math.min(c!.height, Math.ceil((plot.y + plot.h) * scale)); y++) {
        for (let x = Math.max(0, Math.floor((o.x - 2) * scale)); x < Math.min(c!.width, Math.ceil((o.x + 2) * scale)); x++) if (changed(x, y)) crosshair++;
      }
      return { dots, crosshair };
    }, { o, plot: panel.plot });
    assert.ok(result.dots > 0, `every layer takes its dot and ring: ${result.dots} changed pixels`);
    assert.ok(result.crosshair > 0, 'the crosshair remains visible');
    const dots = [...o.dots!].sort((a, b) => a.at[1] - b.at[1]);
    assert.ok(dots.length >= 2, 'keyboard can choose between layers');
    const pixels = () => page.evaluate(points => {
      const c = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas'), scale = c!.width / c!.clientWidth;
      return points.map(p => [...c!.getContext('2d')!.getImageData(Math.round(p.at[0] * scale), Math.round(p.at[1] * scale), 1, 1).data]);
    }, dots);
    const frame = page.locator('figure[data-rv-chart] .rv-chart__frame');
    await page.mouse.move(5, 5);
    await frame.focus();
    await page.keyboard.press('Home');
    for (let i = 0; i < 5; i++) await page.keyboard.press('ArrowRight');
    await settled(page);
    const keyboardTop = await pixels();
    await page.mouse.move(box!.x + dots[0].at[0], box!.y + dots[0].at[1]);
    await settled(page);
    const pointerTop = await pixels();
    assert.deepEqual(keyboardTop, pointerTop, 'keyboard and pointer emphasise the same top layer');
    await page.mouse.move(5, 5);
    await frame.focus();
    await page.keyboard.press('Home');
    for (let i = 0; i < 5; i++) await page.keyboard.press('ArrowRight');
    await page.keyboard.press('ArrowDown');
    await settled(page);
    const keyboardLower = await pixels();
    await page.mouse.move(box!.x + dots[1].at[0], box!.y + dots[1].at[1]);
    await settled(page);
    assert.deepEqual(keyboardLower, await pixels(), 'Down selects the next layer like the pointer');
    return result;
  } finally { await context.close(); }
});


// FEA-CH-41: a hover is not the first tap of a touch selection.
for (const reduce of [false, true]) {
  await check(`touch ${reduce ? 'reduced' : 'motion'}: the first tap pins a hovered mark and the second clears it`, async () => {
    const context = await h.browser.newContext({ viewport: { width: 390, height: 900 }, hasTouch: true, reducedMotion: reduce ? 'reduce' : 'no-preference' });
    try {
      const page = await context.newPage();
      watchErrors(page, errors, `touch ${reduce}`);
      await page.goto(`${inputs.base}/feedback/report.html`);
      const figure = page.locator('figure[data-rv-chart]').nth(BAR);
      const canvas = figure.locator('canvas.rv-chart__canvas');
      await canvas.scrollIntoViewIfNeeded();
      await page.waitForFunction(k => window.__richview?.charts()[k]?.settled, BAR);
      const box = await canvas.boundingBox();
      const first = await page.evaluate(k => window.__richview!.charts()[k].geometry.panels.flatMap(p => p.observations).find(o => o.area), BAR);
      const point = { x: box!.x + first!.area!.x + first!.area!.w / 2, y: box!.y + first!.area!.y + first!.area!.h / 2 };
      const readout = figure.locator('.rv-chart__readout');
      const state = () => page.evaluate(k => {
        const m = window.__richview!.charts()[k];
        return { target: m.target, pinned: m.pinned };
      }, BAR);
      await page.mouse.move(point.x, point.y);
      await figure.locator('.rv-chart__readout:not([hidden])').waitFor();
      const hovered = await state(), text = await readout.textContent();
      assert.equal(hovered.pinned, false, 'Mouse hover must be distinct from a pinned touch selection');
      await page.touchscreen.tap(point.x, point.y);
      const tapped = await state();
      assert.equal(tapped.pinned, true, 'A first touch on a hovered mark pins it instead of clearing it');
      assert.deepEqual(tapped.target, hovered.target);
      assert.equal(await readout.getAttribute('hidden'), null);
      assert.equal(await readout.textContent(), text);
      await page.touchscreen.tap(point.x, point.y);
      const cleared = await state();
      assert.equal(cleared.pinned, false);
      assert.equal(cleared.target, null);
      assert.notEqual(await readout.getAttribute('hidden'), null);
      return { hovered, tapped, cleared, text };
    } finally { await context.close(); }
  });
}

// The stored chart mesh is uploaded before the framebuffer is cleared. Feedback
// meshes are uploaded after the clear. Inspect their actual WebGL scissors so
// changes to the base marks' opacity do not count as new paint.
function observeFeedbackPaint() {
  const prototype = WebGL2RenderingContext.prototype;
  const states = new WeakMap<WebGL2RenderingContext, { born: Map<WebGLVertexArrayObject, number>; bound: WebGLVertexArrayObject | null }>();
  let mesh = 0;
  const clear = prototype.clear;
  const create = prototype.createVertexArray;
  const bind = prototype.bindVertexArray;
  const draw = prototype.drawArrays;
  window.__feedbackPaint = [];
  prototype.clear = function (mask) {
    if (mask & this.COLOR_BUFFER_BIT) states.set(this, { born: new Map(), bound: null });
    return clear.call(this, mask);
  };
  prototype.createVertexArray = function () {
    const array = create.call(this);
    states.get(this)?.born.set(array!, ++mesh);
    return array;
  };
  prototype.bindVertexArray = function (array) {
    const state = states.get(this);
    if (state) state.bound = array;
    return bind.call(this, array);
  };
  prototype.drawArrays = function (...args) {
    const state = states.get(this);
    const id = state?.born.get(state.bound!);
    if (id) {
      const clip = this.isEnabled(this.SCISSOR_TEST) ? [...this.getParameter(this.SCISSOR_BOX) as Int32Array] as Paint["clip"] : null;
      window.__feedbackPaint.push({ id, first: args[1], count: args[2], clip });
    }
    return draw.apply(this, args);
  };
}

/** The chart canvas as it is now, kept in the page to be compared with the next state. */
const snapshotCanvas = (page: import('playwright').Page) => page.evaluate(() => {
  const canvas = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas.rv-chart__canvas')!;
  window.__outlineBefore = canvas.getContext('2d')!.getImageData(0, 0, canvas.width, canvas.height).data;
});
/** How far past a mark's own box its outline can reach, in CSS pixels: the paper line of a line's dot lies 5.75 px past it. */
const OUTLINE_MARGIN = 10;
type Box = { x: number; y: number; w: number; h: number };
/**
 * The box of the focused observation's own marks, in CSS pixels of the chart, with the outline's margin: the area, the point and the dots
 * of its observation, its wedge, and every mark the layout drew for it. A repaint elsewhere on the canvas (a dimmed chart, a moved readout)
 * is not its outline, so only this box is read for ink. Undefined when the observation owns nothing drawn.
 */
const markBox = (panel: { items: Item[]; observations: Observation[] }, index: number): Box | undefined => {
  const o = panel.observations[index];
  const points: Point[] = [];
  const reach = (box: Box) => points.push([box.x, box.y], [box.x + box.w, box.y + box.h]);
  if (o.area) reach(o.area);
  if (o.wedge) points.push([o.wedge.center[0] - o.wedge.radius, o.wedge.center[1] - o.wedge.radius], [o.wedge.center[0] + o.wedge.radius, o.wedge.center[1] + o.wedge.radius]);
  points.push(o.at, ...(o.dots ?? []).map(dot => dot.at));
  for (const item of panel.items) {
    if (item.kind === 'text' || item.role !== 'mark' || item.obs !== index) continue;
    if (item.kind === 'rect') reach(item.rect);
    else if (item.kind === 'point') points.push([item.center[0] - item.radius, item.center[1] - item.radius], [item.center[0] + item.radius, item.center[1] + item.radius]);
    else for (const command of item.path.cmds) if (command.c !== 'z') points.push(command.p);
  }
  if (!points.length) return undefined;
  const xs = points.map(point => point[0]), ys = points.map(point => point[1]);
  const [x0, y0] = [Math.min(...xs) - OUTLINE_MARGIN, Math.min(...ys) - OUTLINE_MARGIN];
  return { x: x0, y: y0, w: Math.max(...xs) + OUTLINE_MARGIN - x0, h: Math.max(...ys) + OUTLINE_MARGIN - y0 };
};
/**
 * What a focused mark's outline shows against what it lies on, inside `box` (the mark's own box and its margin; the whole canvas when
 * there is none): the pixels that changed since the snapshot and are the outline's ink (its ink line over its paper line, FEA-CH-53 as
 * DRAFT-37 amends it), and, of the first 400, the share with a neighbour 2 to 3 device pixels away that the ink reaches 3:1 against (the
 * paper line, the paper beyond it, the mark's own fill, or, where the plot meets the canvas's edge, the page past it: a mark's paper line
 * is left out along the plot's edge where its ink reads, so the paper there is past the edge, which the chart's surface stands for).
 * `repainted` counts every changed pixel of the canvas.
 */
const measureOutline = (page: import('playwright').Page, colours: { line: number[]; surface: number[] }, box?: Box) => page.evaluate(({ line, surface, box }) => {
  const canvas = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas.rv-chart__canvas')!;
  const { width, height } = canvas, scale = canvas.width / window.__richview!.charts()[0].geometry.width;
  const [x0, y0, x1, y1] = box
    ? [Math.max(0, Math.floor(box.x * scale)), Math.max(0, Math.floor(box.y * scale)), Math.min(width, Math.ceil((box.x + box.w) * scale)), Math.min(height, Math.ceil((box.y + box.h) * scale))]
    : [0, 0, width, height];
  const after = canvas.getContext('2d')!.getImageData(0, 0, width, height).data, before = window.__outlineBefore;
  const channel = (v: number) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
  const luminance = (c: number[]) => 0.2126 * channel(c[0]) + 0.7152 * channel(c[1]) + 0.0722 * channel(c[2]);
  const contrast = (a: number[], b: number[]) => { const x = luminance(a), y = luminance(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  // A clear pixel shows the page: the chart's surface.
  const at = (data: ImageDataArray, i: number) => data[i + 3] < 255 ? [0, 1, 2].map(k => Math.round((data[i + k] * data[i + 3] + surface[k] * (255 - data[i + 3])) / 255)) : [data[i], data[i + 1], data[i + 2]];
  const changed = (i: number) => Math.abs(before[i] - after[i]) + Math.abs(before[i + 1] - after[i + 1]) + Math.abs(before[i + 2] - after[i + 2]) + Math.abs(before[i + 3] - after[i + 3]) > 15;
  const ink = (i: number) => { const c = at(after, i); return Math.max(Math.abs(c[0] - line[0]), Math.abs(c[1] - line[1]), Math.abs(c[2] - line[2])) <= 8; };
  // Neighbours 2 and 3 pixels away at 1.5x, the same distance in CSS pixels at any other density.
  const steps = [2, 3].map(d => Math.max(d, Math.round(d * devicePixelRatio / 1.5)));
  let inkPixels = 0, sampled = 0, readable = 0, repainted = 0;
  const directions = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, -1], [1, -1], [-1, 1]];
  for (let y = 0; y < height; y++) for (let x = 0; x < width; x++) {
    const i = (y * width + x) * 4;
    if (!changed(i)) continue;
    repainted++;
    if (x < x0 || x >= x1 || y < y0 || y >= y1 || !ink(i)) continue;
    inkPixels++;
    if (sampled >= 400 || inkPixels % 3) continue;
    sampled++;
    const here = at(after, i);
    if (directions.some(([dx, dy]) => steps.some(d => {
      const nx = x + dx * d, ny = y + dy * d;
      const beyond = nx < 0 || ny < 0 || nx >= width || ny >= height;
      return contrast(here, beyond ? surface : at(after, (ny * width + nx) * 4)) >= 3;
    }))) readable++;
  }
  return { inkPixels, sampled, readable, repainted };
}, { ...colours, box });
/** The pixels of the outline's exact ink colour in a region of the canvas, in CSS pixels: what an outline already on the mark shows. */
const inkIn = (page: import('playwright').Page, colours: { line: number[]; surface: number[] }, region: { x: number; y: number; w: number; h: number }, width: number) =>
  page.evaluate(({ line, surface, region, width }) => {
    const canvas = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas.rv-chart__canvas')!;
    const scale = canvas.width / width;
    const x0 = Math.max(0, Math.floor(region.x * scale)), y0 = Math.max(0, Math.floor(region.y * scale));
    const x1 = Math.min(canvas.width, Math.ceil((region.x + region.w) * scale)), y1 = Math.min(canvas.height, Math.ceil((region.y + region.h) * scale));
    const data = canvas.getContext('2d')!.getImageData(x0, y0, x1 - x0, y1 - y0).data;
    let count = 0;
    for (let i = 0; i < data.length; i += 4) {
      const c = data[i + 3] < 255 ? [0, 1, 2].map(k => Math.round((data[i + k] * data[i + 3] + surface[k] * (255 - data[i + 3])) / 255)) : [data[i], data[i + 1], data[i + 2]];
      if (Math.max(Math.abs(c[0] - line[0]), Math.abs(c[1] - line[1]), Math.abs(c[2] - line[2])) <= 8) count++;
    }
    return count;
  }, { ...colours, region, width });
/** Whether `shown` is an outline that is there and reads. */
const outlined = (shown: { inkPixels: number; sampled: number; readable: number; repainted: number }) => shown.inkPixels >= 6 && shown.readable >= 0.9 * shown.sampled;

await check('gallery: mark feedback follows the mark’s clip', async () => {
  const gallery = await fetch(h.base + '/docs/charts').then(response => response.text());
  const kinds = [...new Set([...gallery.matchAll(/<h3 id="[^"]+"><a href="\/docs\/charts\/([^"]+)"/g)].map(match => match[1]))];
  assert.ok(kinds.length >= 40, `expected the chart gallery, got ${kinds.length} kinds`);
  const styles = ['sleek', 'air', 'scientific', 'brutalist', 'hand-drawn'];
  const context = await h.browser.newContext({
    viewport: { width: 390, height: 844 }, deviceScaleFactor: 1.5, reducedMotion: 'reduce',
  });
  await context.addInitScript(observeFeedbackPaint);
  const cases: { kind: string; style: string; key: string; input: string; clipped: number; scatterDraws: number; whole: number }[] = [];
  const failures: object[] = [];
  // The same case in a page at 3x, to read a ring too thin to resolve at 1.5x.
  let fineContext: import('playwright').BrowserContext | undefined;
  const measureFine = async (kind: string, style: string, key: string, box?: Box) => {
    fineContext ??= await h.browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, reducedMotion: 'reduce' });
    const page = await fineContext.newPage();
    // The docs previews name 1.5 as the most their charts draw at (they are shown scaled down); this page lifts it to the most the runtime allows.
    await page.route('**/docs/previews/**', async route => {
      const response = await route.fetch();
      await route.fulfill({ response, body: (await response.text()).replace('name="richview-max-dpr" content="1.5"', 'name="richview-max-dpr" content="3"') });
    });
    try {
      await page.goto(`${h.base}/docs/previews/${kind}/${style}.html`);
      const frame = page.locator('figure[data-rv-chart] .rv-chart__frame').first();
      await frame.scrollIntoViewIfNeeded();
      await page.waitForFunction(() => window.__richview?.charts()[0]?.geometry?.panels?.length);
      await settled(page);
      const colours = await outlineColours(page);
      await snapshotCanvas(page);
      await frame.press(key);
      await settled(page);
      return await measureOutline(page, colours, box);
    } finally { await page.close(); }
  };
  const outlines: ({ kind: string; style: string; key: string; unplaced: boolean; fine: boolean; wornAtRest: boolean; atRest: number } & Awaited<ReturnType<typeof measureOutline>>)[] = [];
  const take = (page: import('playwright').Page) => page.evaluate(() => {
    const model = window.__richview!.charts()[0];
    const canvas = document.querySelector<HTMLCanvasElement>('figure[data-rv-chart] canvas.rv-chart__canvas');
    const paint = [...new Map(window.__feedbackPaint.splice(0).map(entry => [JSON.stringify(entry), entry])).values()];
    return { model, dpr: devicePixelRatio, height: canvas!.height, paint };
  });
  const inspect = (kind: string, style: string, key: string, input: string, data: Awaited<ReturnType<typeof take>>) => {
    const {model, height, dpr, paint} = data;
    const {plot, targeting, observations} = model.geometry.panels[model.target!.panel];
    const scissor = (margin: number) => {
      const x = plot.x - margin, y = plot.y - margin;
      const w = plot.w + 2 * margin, h = plot.h + 2 * margin;
      return [
        Math.ceil(x * dpr), Math.ceil(height - (y + h) * dpr),
        Math.floor((x + w) * dpr), Math.floor(height - y * dpr),
      ];
    };
    const bounds = scissor(0);
    const [pointX, pointY] = observations[model.target!.observation].at;
    const rounding = 1e-9;
    const onPlot = pointX >= plot.x - rounding && pointX <= plot.x + plot.w + rounding
      && pointY >= plot.y - rounding && pointY <= plot.y + plot.h + rounding;
    const scatterOnPlot = kind === 'scatter' && onPlot;
    const glyphBounds = scatterOnPlot ? scissor(8) : null;
    const clipped = paint.filter(entry => entry.clip) as (Paint & { clip: NonNullable<Paint['clip']> })[];
    const whole = paint.length - clipped.length;
    // The scatter backing, grown glyph and ring use exactly the same expanded scissor.
    let scatterDraws = 0;
    const escapes = clipped.filter(({clip: [x, y, w, h]}) => {
      const edges = [x, y, x + w, y + h];
      if (x >= bounds[0] && y >= bounds[1] && edges[2] <= bounds[2] && edges[3] <= bounds[3]) return false;
      if (glyphBounds?.every((value, edge) => value === edges[edge])) {
        scatterDraws++;
        return false;
      }
      return true;
    });
    const panel = model.geometry.panels[model.target!.panel];
    const owns = (type: string) => panel.items.some(item => item.role === 'mark' && item.obs === model.target!.observation && item.kind === type);
    // A scatter matrix's diagonal and correlation cells own no point: they take the outline of their cell.
    const shared = ['line', 'area', 'band', 'density', 'ecdf', 'streamgraph', 'bar', 'packed-bubble', 'scatter', 'strip', 'qq', 'scatter3d'].includes(kind) || (kind === 'splom' && owns('point')) || (kind === 'flow' && (owns('area') || owns('rect')));
    const lineBased = ['line', 'area', 'band', 'density', 'ecdf', 'streamgraph'].includes(kind);
    const expectsRing = shared && (lineBased || kind === 'flow' || onPlot || (kind === 'bar' && owns('rect')) || (kind === 'packed-bubble' && owns('point')));
    const strict = clipped.filter(({ clip: [x, y, w, h] }) =>
      x >= bounds[0] && y >= bounds[1] && x + w <= bounds[2] && y + h <= bounds[3]);
    // A crosshair, a single scatter backing or a filled dot cannot on its own satisfy a ring.
    const ringDraws = lineBased ? whole : kind === 'scatter' ? scatterDraws : strict.length;
    if (expectsRing && ringDraws < 2) failures.push({ kind, style, key, input, ringDraws, missingRing: true });
    const hasLineDots = targeting.toLowerCase().replaceAll('_', '').replaceAll('-', '') === 'nearestx';
    // The pointer, a finger and the keyboard draw one outline (FEA-CH-53 as DRAFT-37 amends it), so none of them paints a whole, unclipped ring: only a line's hover dot stays whole at an axis.
    if (escapes.length || (whole && !hasLineDots)) {
      failures.push({kind, style, key, input, bounds, escapes, targeting, whole});
    }
    cases.push({kind, style, key, input, clipped: clipped.length, scatterDraws, whole});
  };
  try {
    const page = await context.newPage();
    watchErrors(page, errors, 'gallery borders');
    for (const kind of [...new Set([...kinds, 'flow', 'pivot'])]) {
      for (const style of styles) {
        const path = `/docs/previews/${kind}/${style}.html`;
        const response = await page.goto(h.base + path);
        assert.ok(response?.ok(), path);
        const frame = page.locator('figure[data-rv-chart] .rv-chart__frame').first();
        const canvas = frame.locator('canvas.rv-chart__canvas');
        await frame.scrollIntoViewIfNeeded();
        await page.waitForFunction(() => window.__richview?.charts()[0]?.geometry?.panels?.length);
        await settled(page);
        await take(page);
        const colours = await outlineColours(page);
        for (const key of ['Home', 'End']) {
          await snapshotCanvas(page);
          await frame.press(key);
          await settled(page);
          const selected = await take(page);
          assert.ok(selected.model.target, `${path} ${key}: no selected observation`);
          inspect(kind, style, key, 'keyboard', selected);
          // The focused mark is outlined, whatever the type or the style: the outline's ink shows on the canvas and reads against what it lies on.
          // The one exception is a focus that owns no drawn mark: a word that found no room stays in the keyboard order (the chart's note says
          // so), has no box to outline, and its readout carries the focus. It must paint no outline, not a ring in the plot's corner.
          const focused = selected.model.geometry.panels[selected.model.target.panel].observations[selected.model.target.observation];
          const unplaced = kind === 'wordcloud' && !focused.area;
          // Only the focused mark's own box is read: a repaint elsewhere (a dimmed chart, a moved readout) is not its outline.
          const markArea = unplaced ? undefined : markBox(selected.model.geometry.panels[selected.model.target.panel], selected.model.target.observation);
          let shown = await measureOutline(page, colours, markArea);
          // A thin ring round a small mark is anti-aliased at 1.5x: few of its pixels reach the ink's exact colour. A case that does not
          // show an outline here is read again at 3x, where the 1.5 px line is 4.5 pixels wide. The test is the same; nothing paints it.
          let fine = false;
          if (!unplaced && !outlined(shown) && shown.repainted > 0) {
            fine = true;
            shown = await measureFine(kind, style, key, markArea);
          }
          // An author's highlight wears the same outline at rest, and keyboard focus on that mark draws it again on itself: nothing changes on
          // screen, and the outline must be there. Its marks are the ones the layout traced an outline along (a paper line and an ink line).
          const focusedPanel = selected.model.geometry.panels[selected.model.target.panel];
          const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
          // A box's outline lines are the box grown past its edge on each side, or run just inside it where the box meets the plot's
          // edge: every side lies within the outline's margin of the box's, and the line is not the box itself.
          const grownBox = (line: Box, box: Box) => {
            const sides = [box.x - line.x, box.y - line.y, line.x + line.w - box.x - box.w, line.y + line.h - box.y - box.h];
            return sides.every(side => Math.abs(side) <= OUTLINE_MARGIN) && sides.some(side => side > 1e-6);
          };
          const traced = (item: Item, mark: Item) => item.role === 'annotation' && item.kind === mark.kind && (
            (item.kind === 'rect' && mark.kind === 'rect' && grownBox(item.rect, mark.rect))
            || (item.kind === 'point' && mark.kind === 'point' && same(item.center, mark.center))
            || (item.kind === 'line' && mark.kind === 'line' && same(item.path, mark.path)));
          const wornAtRest = focusedPanel.items.some(mark => mark.role === 'mark' && mark.kind !== 'text' && mark.obs === selected.model.target!.observation
            && focusedPanel.items.some(item => item.kind !== 'text' && traced(item, mark)));
          let atRest = 0;
          if (!unplaced && wornAtRest && shown.repainted === 0) {
            const area = focused.area ?? { x: focused.at[0] - 16, y: focused.at[1] - 16, w: 32, h: 32 };
            atRest = await inkIn(page, colours, { x: area.x - 8, y: area.y - 8, w: area.w + 16, h: area.h + 16 }, selected.model.geometry.width);
            // The mark looks as it did at rest, so the readout is the focus cue a keyboard reader gets: it must show, headed with the mark's name.
            const readout = await page.evaluate(() => {
              const node = document.querySelector<HTMLElement>('figure[data-rv-chart] .rv-chart__readout')!;
              return { hidden: node.hidden, text: node.textContent ?? '' };
            });
            if (readout.hidden || !focused.readout.heading || !readout.text.includes(focused.readout.heading)) {
              failures.push({ kind, style, key, input: 'keyboard', readoutMissing: true, heading: focused.readout.heading, hidden: readout.hidden, text: readout.text.slice(0, 80) });
            }
          }
          outlines.push({ kind, style, key, unplaced, fine, wornAtRest, atRest, ...shown });
          if (unplaced) {
            if (shown.inkPixels > 0 || !focused.readout.heading) failures.push({ kind, style, key, input: 'keyboard', strayOutline: shown.inkPixels, readout: focused.readout.heading });
          } else if (!outlined(shown) && atRest < 24) failures.push({ kind, style, key, input: 'keyboard', missingOutline: true, fine, wornAtRest, atRest, ...shown });
          const {panel, observation} = selected.model.target;
          const layout = selected.model.geometry;
          const { plot, observations } = layout.panels[panel];
          const { at, area, dots } = observations[observation];
          await frame.press('Escape');
          await frame.evaluate((element: HTMLElement) => element.blur());
          await page.mouse.move(1, 1);
          await settled(page);
          await take(page);
          const box = await canvas.boundingBox();
          const aims = [at, ...(dots ?? []).map(dot => dot.at)];
          if (area) aims.push([area.x + area.w / 2, area.y + area.h / 2]);
          const inside = (value: number, origin: number, size: number) => Math.max(origin + 0.5, Math.min(origin + size - 0.5, value));
          let pointed;
          for (const [x, y] of aims) {
            await page.mouse.move(
              box!.x + inside(x, plot.x, plot.w) * box!.width / layout.width,
              box!.y + inside(y, plot.y, plot.h) * box!.height / layout.height,
            );
            await settled(page);
            pointed = await take(page);
            if (pointed.model.target) break;
          }
          if (pointed?.model.target) inspect(kind, style, key, 'pointer', pointed);
          await page.mouse.move(1, 1);
          await settled(page);
          await take(page);
        }
      }
    }
  } finally {
    await fineContext?.close();
    await context.close();
  }
  h.save('plot-borders.json', { cases, outlines, failures });
  for (const input of ['keyboard', 'pointer']) {
    assert.ok(cases.some(row => row.kind === 'scatter' && row.input === input && row.scatterDraws),
      `${input} exercised the scatter glyph's bounded scissor`);
  }
  assert.equal(failures.length, 0, `feedback paint escaped its plot or lost its ring: ${JSON.stringify(failures.slice(0, 3))}`);
  assert.equal(new Set(cases.filter(row => row.input === 'pointer').map(row => row.kind)).size, new Set(kinds.concat('flow', 'pivot')).size,
    'each chart kind received at least one real hover');
  return { kinds: [...new Set(cases.map(row => row.kind))], styles, samples: cases.length };
});

await inputs.close();
const evidencePath = h.save('chart-feedback.json', { evidence, errors, failures });
await h.close();
if (errors.length) failures.push(...errors.map(e => `page error: ${e}`));
if (failures.length) {
  console.error(`FAIL chart feedback (${failures.length} failures; ${evidencePath})\n${failures.join('\n')}`);
  process.exitCode = 1;
} else {
  console.log('PASS chart feedback: gallery plot borders, entrances, emphasis, hover marks, zoom glides, readout hold, overview strip and expanded touch, with motion and reduced');
}
