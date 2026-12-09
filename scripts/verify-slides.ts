// Verify Rich Slides (FEA-RP-71) in a generated deck: each slide of the `.rslide` source is a
// screen; in a window of 700 x 400 or more, whatever its shape, a slide is a 16:9 stage cut into 24
// columns and 24 rows, its head in rows 1 to 4, its foot in rows 23 and 24 and its slots in the
// tracks of their layout, the same composition at every size, with charts laid out for the room
// their slot gives; the foot of every slide is a published deck's running foot, the deck's title at
// the left, then its source, and at the right the deck's publisher and its count, and a source of
// two or three lines hangs under the foot's hairline, clear of the chart and on the stage; a
// click on the left half of a stage goes back and on its right half goes on, except where a link,
// a chart or a table owns the click; the two buttons show once as a hint and then only to the
// keyboard; on a phone each slide is a card; keys, the counter and the address move through them;
// without scripts the sequence still reads, snaps and counts; and paper is one slide a page. Each builtin style sets the deck on its
// own stage and every stage keeps those fits, and its foot reads at 4.5 to 1; a slide below the
// first screen builds as it arrives and keeps nothing of the build, and reduced motion keeps it
// at rest.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { inflateSync } from 'node:zlib';
import { chromium, firefox, webkit, errors } from 'playwright';
import type { Browser } from 'playwright';
import type { ChartModel } from './report-model.ts';
import { chromiumPath, root, serveStatic, waitForBenchmark } from './browser-harness.ts';
import { launchBrowser } from '../tools/rv-gate/lib/browser-launch.mts';

const cli = process.env.RICHVIEW_CLI || join(root, 'target/release/richview');
const parent = join(root, 'tmp/verification');
mkdirSync(parent, { recursive: true });
const dir = mkdtempSync(join(parent, 'slides-'));
const folder = join(dir, 'warmest-years');
cpSync(join(root, 'docs/public/gallery/warmest-years'), folder, { recursive: true });

// The example is clean: no run carries a finding of the deck.
const result = JSON.parse(execFileSync(cli, ['generate', join(folder, 'deck.rslide'), '--format', 'json'], { stdio: 'pipe' }).toString()) as { diagnostics: { level: string; code: string }[] };
const codes = result.diagnostics.map(d => `${d.level} ${d.code}`);
assert.ok(!codes.some((code: string|string[]) => code.includes(' slides.')), `generate says nothing about a clean deck: ${codes}`);
assert.deepEqual(codes.filter((code: string) => !code.startsWith('info ')), [], 'the gallery example has no warning');
const html = readFileSync(join(folder, 'Rendered/deck.html'), 'utf8');
const SLIDES = 10;
assert.equal((html.match(/<section class="rv-slide[ "]/g) ?? []).length, SLIDES, 'each slide of the source is a slide');
assert.deepEqual([...html.matchAll(/<section class="rv-slide rv-slide--(\w+)/g)].map(m => m[1]), ['cover', 'hero', 'figures', 'figures', 'figures', 'section', 'figures', 'numbers', 'text', 'text'], 'a slide is a cover, a hero, numbers, figures, a section or text by what it holds');
assert.match(html, /<html[^>]* data-rv-slides/, 'the document is marked as slides');
assert.doesNotMatch(html, /class="rv-toc/, 'slides list no contents');
// Each builtin style sets the deck on its own stage.
const STAGES = { deck: 'keynote', air: 'gallery', brutalist: 'poster', 'hand-drawn': 'sketchbook', scientific: 'paper' };
for (const style of Object.keys(STAGES).filter(name => name !== 'deck')) {
  execFileSync(cli, ['generate', join(folder, 'deck.rslide'), '--style', style, '--output', `${style}.html`], { stdio: 'pipe' });
}
for (const [file, stage] of Object.entries(STAGES)) {
  assert.match(readFileSync(join(folder, `Rendered/${file}.html`), 'utf8'), new RegExp(`<html[^>]* data-rv-stage="${stage}"`), `${file} stands on the ${stage} stage`);
}

const engines = { chromium, firefox, webkit };
const engine = process.env.RICHVIEW_VERIFY_BROWSER || 'chromium';
await waitForBenchmark();
const server = await serveStatic({ '/': join(folder, 'Rendered') }, { port: Number(process.env.RICHVIEW_VERIFY_PORT ?? 0) });
const browser: Browser = await launchBrowser(engines[engine as keyof typeof engines], {
  headless: true,
  ...(engine === 'chromium' ? { executablePath: chromiumPath(), args: ['--no-sandbox', ...(process.platform === 'darwin' && process.arch === 'arm64' ? ['--enable-gpu'] : [])] } : {}),
}, { TimeoutError: errors.TimeoutError });
const url = `${server.base}/deck.html`;
const problems: string[] = [];
const watch = (page: import('playwright').Page, label: string) => {
  page.on('pageerror', error => problems.push(`${label}: ${error.message}`));
  page.on('console', message => { if (message.type() === 'error') problems.push(`${label}: console ${message.text()}`); });
};
// The runtime starts after load; wait for it, as the harness's settledCharts does, then for its charts.
const settle = (page: import('playwright').Page) => page.evaluate(async () => {
  const end = performance.now() + 45_000;
  while ((document.documentElement.dataset.rvRuntime !== 'started' || !window.__richview) && performance.now() < end) await new Promise(accept => setTimeout(accept, 50));
  if (!window.__richview) throw new Error('The report runtime did not start');
  await window.__richview.settled();
  await new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
  // A slide's build has ended before anything is measured.
  const builds = document.getAnimations().filter(a => a.effect?.getTiming().iterations !== Infinity);
  await Promise.race([Promise.all(builds.map(a => a.finished.catch(() => {}))), new Promise(done => setTimeout(done, 5_000))]);
});
// Bring a slide to the top without the keys, then let its charts mount and fit.
const show = async (page: import('playwright').Page, n: number) => {
  await page.locator(`.rv-slide[data-rv-slide="${n}"]`).evaluate(slide => slide.scrollIntoView({ behavior: 'instant', block: 'start' }));
  await settle(page);
  await page.waitForTimeout(150);
  await settle(page);
};
// Every box the composition is made of, as shares of the stage, so two window sizes compare.
const measure = (page: import('playwright').Page, n: number) => page.locator(`.rv-slide[data-rv-slide="${n}"]`).evaluate(slide => {
  const stage = slide.querySelector('.rv-slide__body')!.getBoundingClientRect();
  const share = (element: Element) => {
    const r = element.getBoundingClientRect();
    return [(r.left - stage.left) / stage.width, (r.top - stage.top) / stage.width, r.width / stage.width, r.height / stage.width].map(v => Math.round(v * 1000) / 1000);
  };
  const outside = [...slide.querySelectorAll('.rv-slide__body *')].filter(node => {
    // A wide table scrolls inside its own box, as in a report; what it holds may lie outside.
    if (node.closest('.rv-chart__readout, .rv-chart__actions, .rv-table-scroll, .rv-table, [hidden], details:not([open]) > :not(summary)')) return false;
    const r = node.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && (r.right > stage.right + 1 || r.left < stage.left - 1 || r.bottom > stage.bottom + 1 || r.top < stage.top - 1);
  }).map(node => `${node.tagName.toLowerCase()}.${node.className}`);
  return {
    slide: slide.getBoundingClientRect().height,
    stage: [stage.width, stage.height],
    text: parseFloat(getComputedStyle(slide.querySelector('.rv-slide__body')!).fontSize) / stage.width,
    heading: slide.querySelector('.rv-slide__body > .rv-slide__head > .rv-slide__title') ? share(slide.querySelector('.rv-slide__body > .rv-slide__head > .rv-slide__title')!) : null,
    // Each slot's box as shares of the stage, with the stage's row, so a slot is placed on the grid.
    slots: [...slide.querySelectorAll('.rv-slot')].map(slot => ({ name: (slot as HTMLElement).dataset.rvSlot, box: share(slot) })),
    row: (stage.height - parseFloat(getComputedStyle(slide.querySelector('.rv-slide__body')!).paddingTop) - parseFloat(getComputedStyle(slide.querySelector('.rv-slide__body')!).paddingBottom)) / stage.width / 24,
    padTop: parseFloat(getComputedStyle(slide.querySelector('.rv-slide__body')!).paddingTop) / stage.width,
    padSide: parseFloat(getComputedStyle(slide.querySelector('.rv-slide__body')!).paddingLeft) / stage.width,
    head: !!slide.querySelector('.rv-slide__head'),
    foot: !!slide.querySelector('.rv-slide__foot'),
    numbers: [...slide.querySelectorAll('.rv-slide__number')].map(share),
    // A number's figures stay inside its column (a stage's marks, such as a pencil underline,
    // may run past the figures themselves).
    values: [...slide.querySelectorAll('.rv-metric__value')].map(value => {
      const range = document.createRange();
      range.selectNodeContents(value);
      const text = range.getBoundingClientRect();
      const column = value.closest('.rv-slide__number, .rv-metric')!.getBoundingClientRect();
      return { size: parseFloat(getComputedStyle(value).fontSize) / stage.width, fits: text.left >= column.left - 1 && text.right <= column.right + 1 };
    }),
    charts: [...slide.querySelectorAll('figure[data-rv-chart]')].map(figure => {
      const frame = figure.querySelector('.rv-chart__frame')!.getBoundingClientRect();
      const slot = figure.closest('.rv-slide__figure')!.getBoundingClientRect();
      // Its title, legend, plot and source note all stay in the slot the slide gave it.
      const content = figure.closest('.rv-slide__figure')!.lastElementChild!.getBoundingClientRect();
      return { frame: share(figure.querySelector('.rv-chart__frame')!), slot: share(figure.closest('.rv-slide__figure')!), inside: frame.bottom <= slot.bottom + 1 && frame.right <= slot.right + 1 && content.bottom <= slot.bottom + 1, fills: frame.height / slot.height };
    }),
    outside,
    pageWidth: document.documentElement.scrollWidth,
  };
});
type Page = import('playwright').Page;
const state = (page: Page) => page.evaluate(() => ({
  hash: location.hash,
  count: document.querySelector('.rv-slides__count')?.textContent ?? null,
  top: [...document.querySelectorAll('.rv-slide')].findIndex(slide => Math.abs(slide.getBoundingClientRect().top) < 2) + 1,
}));
// The keys glide; wait until the slide the key asked for rests at the top.
const arrive = async (page: import('playwright').Page, n: number) => {
  await page.waitForFunction(n => {
    const slide = document.querySelector(`.rv-slide[data-rv-slide="${n}"]`);
    return Math.abs(slide!.getBoundingClientRect().top) < 2 && document.querySelector('.rv-slides__count')?.textContent === `${n} / ${document.querySelectorAll('.rv-slide').length}`;
  }, n, { timeout: 10_000 });
};

// A screenshot's pixels: an 8-bit RGB or RGBA PNG without interlacing, as Playwright writes it.
const decodePng = (png: Buffer) => {
  let at = 8;
  const parts: Buffer[] = [];
  let width = 0, height = 0, type = 0;
  while (at < png.length) {
    const size = png.readUInt32BE(at);
    const kind = png.toString('ascii', at + 4, at + 8);
    if (kind === 'IHDR') { width = png.readUInt32BE(at + 8); height = png.readUInt32BE(at + 12); type = png[at + 17]; }
    if (kind === 'IDAT') parts.push(png.subarray(at + 8, at + 8 + size));
    at += 12 + size;
  }
  const channels = type === 6 ? 4 : 3;
  const raw = inflateSync(Buffer.concat(parts));
  const stride = width * channels;
  const data = Buffer.alloc(height * stride);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    const line = raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1));
    for (let x = 0; x < stride; x++) {
      const a = x >= channels ? data[y * stride + x - channels] : 0;
      const b = y ? data[(y - 1) * stride + x] : 0;
      const c = x >= channels && y ? data[(y - 1) * stride + x - channels] : 0;
      let value = line[x];
      if (filter === 1) value += a;
      else if (filter === 2) value += b;
      else if (filter === 3) value += (a + b) >> 1;
      else if (filter === 4) { const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c); value += pa <= pb && pa <= pc ? a : pb <= pc ? b : c; }
      data[y * stride + x] = value & 255;
    }
  }
  return { width, height, channels, data };
};

// What a reader reads, against the pixels behind it: the foot's texts at 4.5 to 1, the buttons'
// glyphs at 3 to 1. The texts are made transparent for the picture, so a field, a gradient or a
// picture under them is measured as it is, and the worst pixel decides.
const legibility = async (page: Page, n: number) => {
  const targets = await page.evaluate((n: number) => {
    const slide = document.querySelector(`.rv-slide[data-rv-slide="${n}"]`)!;
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = 1;
    const paint = canvas.getContext('2d', { willReadFrequently: true })!;
    const rgba = (value: string) => {
      paint.clearRect(0, 0, 1, 1);
      paint.fillStyle = '#000';
      paint.fillStyle = value;
      paint.fillRect(0, 0, 1, 1);
      const d = paint.getImageData(0, 0, 1, 1).data;
      return [d[0], d[1], d[2], d[3] / 255];
    };
    const list: { name: string; need: number; color: number[]; opacity: number; rects: { x: number; y: number; w: number; h: number }[] }[] = [];
    const add = (name: string, need: number, element: Element | null, whole: boolean) => {
      if (!element) return;
      const style = getComputedStyle(element);
      if (style.display === 'none' || style.visibility === 'hidden') return;
      // The buttons are measured as they show (the hint and the keyboard's focus draw them whole).
      let opacity = 1;
      if (!element.classList.contains('rv-slides__nav')) for (let e: Element | null = element; e; e = e.parentElement) opacity *= Number(getComputedStyle(e).opacity);
      const range = document.createRange();
      range.selectNodeContents(element);
      const boxes = whole ? [element.getBoundingClientRect()] : [...range.getClientRects()];
      const rects = boxes.filter(r => r.width > 1 && r.height > 1).map(r => ({ x: r.left, y: r.top, w: r.width, h: r.height }));
      if (rects.length) list.push({ name, need, color: rgba(style.color), opacity, rects });
    };
    for (const [name, selector] of [['deck', '.rv-slide__deck'], ['source', '.rv-slide__source'], ['publisher', '.rv-slide__publisher'], ['count', '.rv-slide__count']]) add(name, 4.5, slide.querySelector(`.rv-slide__foot ${selector}`), false);
    for (const link of slide.querySelectorAll('.rv-slide__foot a')) add('link', 4.5, link, false);
    for (const name of ['previous', 'next']) {
      const button = document.querySelector(`.rv-slides__nav--${name}`);
      if (button && !(button as HTMLButtonElement).disabled) add(name, 3, button, true);
    }
    const veil = document.createElement('style');
    veil.id = 'rv-verify-veil';
    veil.textContent = '.rv-slide__foot, .rv-slide__foot * { color: transparent !important; text-decoration-color: transparent !important; text-shadow: none !important; } .rv-slides__ui { visibility: hidden !important; }';
    document.head.append(veil);
    return list;
  }, n);
  const png = await page.screenshot();
  await page.evaluate(() => document.getElementById('rv-verify-veil')?.remove());
  const image = decodePng(png);
  const light = (r: number, g: number, b: number) => [r, g, b].map(v => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }).reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
  return targets.map(target => {
    let worst = Infinity;
    for (const r of target.rects) {
      const x0 = Math.max(0, Math.floor(r.x)), x1 = Math.min(image.width, Math.ceil(r.x + r.w));
      const y0 = Math.max(0, Math.floor(r.y)), y1 = Math.min(image.height, Math.ceil(r.y + r.h));
      const alpha = target.color[3] * target.opacity;
      for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) {
        const at = (y * image.width + x) * image.channels;
        const back = [image.data[at], image.data[at + 1], image.data[at + 2]];
        const front = back.map((b, k) => target.color[k] * alpha + b * (1 - alpha));
        const [a, b] = [light(front[0], front[1], front[2]), light(back[0], back[1], back[2])];
        worst = Math.min(worst, (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05));
      }
    }
    return { name: target.name, need: target.need, worst: Math.round(worst * 100) / 100 };
  });
};
// Nothing of a slide stands on its foot or leaves the stage: its slots, their charts, tables and
// text, in the room the stage gives at this size. A big number's glyph box is taller than its
// figures, so it is not read as a box; the rest allows a few pixels for a line's own leading.
const holds = (page: Page, n: number) => page.locator(`.rv-slide[data-rv-slide="${n}"]`).evaluate(slide => {
  const stage = slide.querySelector('.rv-slide__body')!.getBoundingClientRect();
  const foot = slide.querySelector('.rv-slide__foot')!.getBoundingClientRect();
  const slack = Math.max(4, stage.width * 0.006);
  const found: string[] = [];
  for (const slot of slide.querySelectorAll('.rv-slot')) {
    const name = (slot as HTMLElement).dataset.rvSlot;
    const box = slot.getBoundingClientRect();
    if (box.bottom > foot.top + slack) found.push(`slot ${name} stands ${Math.round(box.bottom - foot.top)}px on the foot`);
    for (const part of slot.querySelectorAll('.rv-metric, .rv-metric__label, .rv-metric__delta, .rv-chart__frame, table, p, li, svg, canvas')) {
      const r = part.getBoundingClientRect();
      if (!r.width || !r.height || part.closest('[hidden], details:not([open]) > :not(summary), .rv-chart__readout')) continue;
      if (r.bottom > foot.top + slack || r.bottom > stage.bottom + 1 || r.right > stage.right + 1 || r.left < stage.left - 1) found.push(`${part.tagName.toLowerCase()}.${part.className} in slot ${name} runs ${Math.round(Math.max(r.bottom - foot.top, r.right - stage.right, stage.left - r.left))}px out`);
    }
  }
  return found;
});

// A stage: 16:9, as large as the window allows, the same composition at every size, in every
// style. The default style is also checked for what its charts draw.
const stageChecks = async (file: string) => {
  const stages: Record<number, Awaited<ReturnType<typeof measure>>[]> = {};
  const url = `${server.base}/${file}.html`;
  for (const [width, height] of [[1440, 900], [1920, 1080], [1280, 720]] as const) {
    const context = await browser.newContext({ viewport: { width, height }, reducedMotion: file === 'deck' ? 'no-preference' : 'reduce' });
    const page = await context.newPage();
    watch(page, `${file} ${width}`);
    await page.goto(url);
    await settle(page);
    stages[width] = [];
    for (let n = 1; n <= SLIDES; n++) {
      await show(page, n);
      const m = await measure(page, n);
      stages[width].push(m);
      const stageWidth = Math.min(width, height * 16 / 9);
      assert.ok(Math.abs(m.stage[0] - stageWidth) <= 1 && Math.abs(m.stage[1] - stageWidth * 9 / 16) <= 1, `${file} ${width}: slide ${n} is a 16:9 stage, got ${m.stage}`);
      assert.ok(Math.abs(m.slide - height) <= 1, `${file} ${width}: slide ${n} is one screen high, got ${m.slide}`);
      assert.deepEqual(m.outside, [], `${file} ${width}: slide ${n} keeps everything on its stage`);
      assert.ok(m.pageWidth <= width, `${file} ${width}: no sideways scroll on slide ${n}`);
      assert.ok(Math.abs(m.text - 0.015) < 0.0005, `${file} ${width}: text is 1.5% of the stage's width on slide ${n}, got ${m.text}`);
      for (const value of m.values) assert.ok(value.fits, `${file} ${width}: a big number stays in its column on slide ${n}`);
      // A table is sized to its slot: on a stage it never scrolls sideways inside it.
      const scrolled = await page.locator(`.rv-slide[data-rv-slide="${n}"] .rv-slide__figure--table .rv-table-scroll`).evaluateAll((all: { scrollWidth: number; clientWidth: number; }[]) => all.map((box: { scrollWidth: number; clientWidth: number; }) => box.scrollWidth - box.clientWidth));
      for (const over of scrolled) assert.ok(over <= 1, `${file} ${width}: the table on slide ${n} fits its slot, ${over}px over`);
      for (const chart of m.charts) {
        assert.ok(chart.inside, `${file} ${width}: a chart stays in its slot on slide ${n}`);
        assert.ok(chart.fills > 0.6, `${file} ${width}: a chart takes the room its slot leaves on slide ${n}, got ${chart.fills}`);
      }
      // The grid: a head takes rows 1 to 4 and a foot rows 23 and 24, and the slots share the rest.
      const first = m.padTop + (m.head ? 4 : 0) * m.row;
      const last = m.padTop + 22 * m.row;
      if (m.slots.length) {
        const top = Math.min(...m.slots.map(slot => slot.box[1]));
        const bottom = Math.max(...m.slots.map(slot => slot.box[1] + slot.box[3]));
        const left = Math.min(...m.slots.map(slot => slot.box[0]));
        const right = Math.max(...m.slots.map(slot => slot.box[0] + slot.box[2]));
        assert.ok(Math.abs(top - first) <= 0.004 && Math.abs(bottom - last) <= 0.004, `${file} ${width}: the slots of slide ${n} stand in rows ${m.head ? 5 : 1} to 22: ${top} to ${bottom}, wanted ${first} to ${last}`);
        assert.ok(Math.abs(left - m.padSide) <= 0.004 && Math.abs(right - (1 - m.padSide)) <= 0.004, `${file} ${width}: the slots of slide ${n} fill the stage between its margins: ${left} to ${right}`);
      }
    }
    const at = (n: number) => stages[width][n - 1];
    const slot = (n: number, name: string) => at(n).slots.find(item => item.name === name)!.box;
    // The hero is the largest number the format sets; numbers beside one another are a band.
    assert.deepEqual(at(2).slots.map(item => item.name), ['main']);
    assert.ok(at(2).values[0].size > 0.12, `${file} ${width}: the hero number is large`);
    assert.equal(at(8).values.length, 3);
    assert.ok(at(8).values.every((value: { size: number; }) => value.size < at(2).values[0].size / 1.5), `${file} ${width}: three numbers are a band, not the slide`);
    const band = ['left', 'middle', 'right'].map(name => slot(8, name));
    assert.ok(band.every(box => Math.abs(box[1] - band[0][1]) < 0.002 && Math.abs(box[2] - band[0][2]) < 0.002) && band[1][0] > band[0][0] + band[0][2] && band[2][0] > band[1][0] + band[1][2], `${file} ${width}: three numbers stand side by side in one row: ${JSON.stringify(band)}`);
    // The golden split: 9 parts to 15 of what the gutter leaves.
    const [text, figure] = [slot(4, 'left'), slot(4, 'right')];
    assert.ok(Math.abs(text[2] / figure[2] - 9 / 15) < 0.01 && Math.abs(text[1] - figure[1]) < 0.002, `${file} ${width}: \`cols: 9-15\` cuts the stage at the golden split: ${text} ${figure}`);
    // A table beside its note, the columns cut 14 to 10 and the two on one row.
    const [grid, note] = [slot(5, 'left'), slot(5, 'right')];
    assert.ok(Math.abs(grid[2] / note[2] - 14 / 10) < 0.01 && Math.abs(grid[1] - note[1]) < 0.002 && note[0] > grid[0] + grid[2], `${file} ${width}: \`cols: 14-10\` sets a table beside its note: ${grid} ${note}`);
    assert.equal(at(3).charts.length, 1);
    assert.equal(at(4).charts.length, 1);
    // One across two below it, the rows cut 15 to 9.
    const [across, lower, upper] = [slot(7, 'top'), slot(7, 'bottom-left'), slot(7, 'bottom-right')];
    assert.ok(Math.abs(across[3] / lower[3] - 15 / 9) < 0.02 && Math.abs(lower[1] - upper[1]) < 0.002 && Math.abs(lower[2] - upper[2]) < 0.002 && Math.abs(across[2] - (lower[2] + upper[2] + (upper[0] - lower[0] - lower[2]))) < 0.003, `${file} ${width}: \`rows: 15-9\` puts one slot across two below it: ${JSON.stringify([across, lower, upper])}`);
    // A table is set to read from the back of the room, and a section is its head alone.
    const table = await page.locator('.rv-slide[data-rv-slide="5"] table').evaluate((table: Element) => parseFloat(getComputedStyle(table).fontSize) / document.querySelector('.rv-slide[data-rv-slide="5"] .rv-slide__body')!.getBoundingClientRect().width);
    assert.ok(table >= 0.015, `${file} ${width}: the table is not set smaller than the text: ${table}`);
    assert.equal(at(6).slots.length, 0, `${file} ${width}: a section holds no slot`);
    assert.ok(at(6).head && at(6).foot, `${file} ${width}: a section has its head and its foot`);
    // A slide shows its charts without the report's tools. On a stage the number is the message:
    // every bar carries its value, so none lacks one its neighbour has, and a line names its
    // values. A group of bars stands centred on its category's name, and on a stage a few
    // columns take their band's share of a wide plot.
    if (width === 1440 && file === 'deck') {
      assert.equal(await page.locator('.rv-slide .rv-chart__actions').evaluateAll(all => all.filter(a => a.getClientRects().length).length), 0, 'no chart actions on a slide');
      // The slide's head speaks: a chart's own title stays for screen readers on a slide with a head.
      const titles = await page.locator('.rv-slide:not(.rv-slide--nohead) .rv-slot--chart .rv-chart__title').evaluateAll(all => all.map(title => title.getBoundingClientRect().width));
      assert.ok(titles.length === 3 && titles.every((w: number) => w <= 2), `a slide with a head shows no chart title: ${titles}`);
      const charts = await page.evaluate(() => window.__richview!.charts().map(model => {
        const g = model.geometry;
        const panel = g.panels[0];
        // The numbers the chart printed by itself, not its series names.
        const values = panel.items.filter((i): i is Extract<typeof i, { kind: 'text' }> => i.kind === 'text' && i.role === 'label' && /\d/.test(i.text)).map(i => i.text);
        const sizes = { value: panel.items.find((i): i is Extract<typeof i, { kind: 'text' }> => i.kind === 'text' && i.role === 'label' && /\d/.test(i.text))?.size, tick: panel.items.find((i): i is Extract<typeof i, { kind: 'text' }> => i.kind === 'text' && i.role === 'tick')?.size };
        const bars = panel.items.filter((i): i is Extract<typeof i, { kind: 'rect' }> => i.kind === 'rect' && i.role === 'mark').map(i => [i.rect.x, i.rect.x + i.rect.w] as const);
        const names = panel.items.filter((i): i is Extract<typeof i, { kind: 'text' }> => i.kind === 'text' && i.role === 'axis-label' && /^[A-Z][a-z]{2}$/.test(i.text)).map(i => [i.text, i.bounds.x + i.bounds.w / 2] as const);
        const slide = Number((document.getElementById(model.id)?.closest('.rv-slide') as HTMLElement)?.dataset.rvSlide);
        return { kind: g.kind, values, sizes, bars, names, stack: (model as ChartModel & { block?: { stack?: boolean } }).block?.stack ?? false, slide };
      }));
      // An author who sets `auto_annotations: false` on a chart asks for no value it adds itself.
      const quiet = new Set(readFileSync(join(folder, 'deck.rslide'), 'utf8').split(/^---$/m).flatMap((text, number) => number && /^\s*auto_annotations: false$/m.test(text) ? [number] : []));
      assert.ok(quiet.size >= 1, 'the example has a chart whose author turned its values off');
      for (const chart of charts.filter((c: { slide: number; }) => !quiet.has(c.slide))) {
        // A bar of zero draws no rectangle but still has its value, so the values may outnumber the marks.
        if (chart.kind === 'bar') assert.ok(chart.values.length >= chart.bars.length, `every bar on a slide carries its value: ${chart.values.length} values for ${chart.bars.length} bars (${chart.values})`);
        else assert.ok(chart.values.length >= 2, `a ${chart.kind} chart on a slide names its values: ${chart.values}`);
        // In the axis's compact form, as the headlines write them, and larger than the axis.
        assert.ok(chart.values.every((value: string) => !/thousand|million|billion/.test(value)), `a slide's values are compact: ${chart.values}`);
        assert.ok(!chart.sizes.tick || chart.sizes.value! >= chart.sizes.tick * 1.4, `a slide's values are set larger than its axis: ${JSON.stringify(chart.sizes)}`);
      }
      for (const chart of charts.filter(c => c.kind === 'bar' && c.names.length)) {
        for (const [name, centre] of chart.names) {
          const mine = chart.bars.filter(([a, b]) => Math.abs((a + b) / 2 - centre) < 200);
          const from = Math.min(...mine.map(b => b[0])), to = Math.max(...mine.map(b => b[1]));
          assert.ok(mine.length && Math.abs((from + to) / 2 - centre) <= 2, `bars of ${name} stand centred on its name: ${from}..${to} against ${centre}`);
        }
        // Not a report's 64 px cap: a column takes its band's share, which a chart of many bars
        // makes narrower than that.
        const widest = Math.max(...chart.bars.map(([a, b]) => b - a));
        const pitch = Math.min(...chart.bars.slice(1).map(([a], i) => a - chart.bars[i][0]).filter((gap: number) => gap > 1), Infinity);
        assert.ok(widest > 64 || widest >= pitch * 0.5, `a bar chart's columns take their band's share on a slide, not a report's 64 px: ${widest}px of a ${pitch}px band`);
      }
    }
    await context.close();
  }
  const close = (a: number[], b: number[]) => a.length === b.length && a.every((value: number, i: number) => Math.abs(value - b[i]) <= 0.012);
  for (let n = 1; n <= SLIDES; n++) {
    const [a, b] = [stages[1440][n - 1], stages[1920][n - 1]];
    if (a.heading) assert.ok(close(a.heading, b.heading!), `${file} slide ${n}: the title sits alike at 1440 and 1920: ${a.heading} ${b.heading}`);
    a.slots.forEach((slot, i) => assert.ok(close(slot.box, b.slots[i].box), `${file} slide ${n}: slot ${slot.name} sits alike at 1440 and 1920: ${slot.box} ${b.slots[i].box}`));
    // A chart's slot is the composition's; inside it the engine lays the chart out, and may name
    // series in a legend at one size and inside the plot at another, so its plot is near alike.
    a.charts.forEach((chart, i) => {
      assert.ok(chart.frame.every((value: number, j: number) => Math.abs(value - b.charts[i].frame[j]) <= 0.03), `${file} slide ${n}: chart ${i + 1} sits near alike at 1440 and 1920: ${chart.frame} ${b.charts[i].frame}`);
    });
  }
};

// The two buttons show when the deck opens, for about two seconds, then are gone for good: the
// opacity of the next button is sampled from the moment it exists until it has been gone a while.
const hintSeries = (page: Page) => page.evaluate(async () => {
  while (!document.querySelector('.rv-slides__nav--next')) await new Promise(accept => setTimeout(accept, 10));
  const button = document.querySelector('.rv-slides__nav--next') as HTMLElement;
  const samples: { t: number; opacity: number }[] = [];
  const start = performance.now();
  while (performance.now() - start < 4800) {
    samples.push({ t: Math.round(performance.now() - start), opacity: Number(getComputedStyle(button).opacity) });
    await new Promise(accept => setTimeout(accept, 40));
  }
  return { samples, animation: getComputedStyle(button).animationName };
});
const checkHint = (label: string, hint: Awaited<ReturnType<typeof hintSeries>>, reduced: boolean) => {
  const shown = hint.samples.filter(sample => sample.opacity >= 0.99);
  assert.ok(shown.length && shown[0].t < 400, `${label}: the buttons show as the deck opens`);
  const last = shown[shown.length - 1].t;
  assert.ok(last - shown[0].t >= 1500 && last - shown[0].t <= 3300, `${label}: the hint stays about two seconds, ${last - shown[0].t} ms`);
  const gone = hint.samples.filter(sample => sample.t > last);
  assert.ok(gone.length && gone[gone.length - 1].opacity === 0, `${label}: then they are gone`);
  assert.ok(hint.samples.filter(sample => sample.t > last + 700).every(sample => sample.opacity === 0), `${label}: and stay away`);
  const between = hint.samples.some(sample => sample.opacity > 0.02 && sample.opacity < 0.98);
  assert.equal(between, !reduced, `${label}: ${reduced ? 'with reduced motion the hint goes without a fade' : 'the hint fades out'}`);
};
// A click at a place on the window, then the slide the page is on once it has settled.
const clickAt = async (page: Page, x: number, y: number, from: number) => {
  await page.mouse.click(x, y);
  await page.waitForTimeout(450);
  return (await state(page)).top === from ? from : (await state(page)).top;
};

// The window is a stage whatever its shape from 700 x 400: half of a laptop screen, a tall window,
// the narrowest laptop split. Each slide holds its composition at the size, its foot has its count
// and its hairline, the two buttons step through the slides, and every foot text reads.
const windowChecks = async (file: string, windows: readonly (readonly [number, number])[]) => {
  for (const [width, height] of windows) {
    const label = `${file} ${width} x ${height}`;
    const context = await browser.newContext({ viewport: { width, height }, reducedMotion: 'reduce' });
    const page = await context.newPage();
    watch(page, label);
    await page.goto(`${server.base}/${file}.html`);
    // The hint: shown as the deck opens, gone after about two seconds, with no fade for reduced motion.
    if (file === 'deck' || width === 700) checkHint(label, await hintSeries(page), true);
    await settle(page);
    for (let n = 1; n <= SLIDES; n++) {
      await show(page, n);
      const m = await measure(page, n);
      const stageWidth = Math.min(width, height * 16 / 9);
      assert.ok(Math.abs(m.stage[0] - stageWidth) <= 1 && Math.abs(m.stage[1] - stageWidth * 9 / 16) <= 1, `${label}: slide ${n} is a 16:9 stage, got ${m.stage}`);
      assert.ok(Math.abs(m.slide - height) <= 1, `${label}: slide ${n} is one screen high, got ${m.slide}`);
      assert.deepEqual(m.outside, [], `${label}: slide ${n} keeps everything on its stage`);
      assert.ok(m.pageWidth <= width, `${label}: no sideways scroll on slide ${n}`);
      assert.deepEqual(await holds(page, n), [], `${label}: slide ${n} holds its composition`);
      const foot = await page.locator(`.rv-slide[data-rv-slide="${n}"] .rv-slide__foot`).evaluate(element => {
        const stage = element.closest('.rv-slide')!.querySelector('.rv-slide__body')!.getBoundingClientRect();
        const box = element.getBoundingClientRect();
        const count = element.querySelector('.rv-slide__count') as HTMLElement | null;
        const style = getComputedStyle(element);
        return {
          type: parseFloat(style.fontSize) / stage.width,
          rule: parseFloat(style.borderTopWidth),
          shown: !!count && count.getClientRects().length > 0 && getComputedStyle(count).visibility === 'visible',
          count: count?.textContent ?? null,
          inside: box.left >= stage.left - 1 && box.right <= stage.right + 1 && box.bottom <= stage.bottom + 1,
        };
      });
      assert.ok(foot.type >= 0.0115, `${label}: slide ${n}'s foot is set at the note size or larger, ${foot.type}`);
      assert.ok(foot.rule >= 1, `${label}: slide ${n}'s foot stands under a hairline`);
      assert.ok(foot.shown && foot.count === `${n} / ${SLIDES}` && foot.inside, `${label}: slide ${n}'s foot shows its count on the stage: ${JSON.stringify(foot)}`);
    }
    // A click moves the stage: its left half goes back, its right half goes on. The buttons are
    // real and labelled, hidden once the hint is over, and shown while the keyboard has one.
    await show(page, 9);
    const half = width / 2;
    assert.equal(await clickAt(page, width * 0.1, height * 0.5, 9), 8, `${label}: a click on the left of the stage goes back`);
    assert.equal(await clickAt(page, width * 0.9, height * 0.5, 8), 9, `${label}: a click on the right of the stage goes on`);
    assert.equal(await clickAt(page, half - 12, height * 0.5, 9), 8, `${label}: just left of the middle goes back`);
    assert.equal(await clickAt(page, half + 12, height * 0.5, 8), 9, `${label}: just right of the middle goes on`);
    assert.equal((await state(page)).hash, '#slide=9', `${label}: a click moves the address too`);
    // A drag that selects text is not a click, and a double click is not two steps.
    const line = await page.locator('.rv-slide[data-rv-slide="9"] li').first().evaluate(item => {
      const range = document.createRange();
      range.selectNodeContents(item);
      const first = range.getClientRects()[0];
      return { x: first.left, y: first.top + first.height / 2, width: first.width };
    });
    await page.mouse.move(line.x + 6, line.y);
    await page.mouse.down();
    await page.mouse.move(line.x + Math.min(160, line.width - 8), line.y, { steps: 6 });
    assert.ok(await page.evaluate(() => String(window.getSelection()).length > 3), `${label}: the drag selected some text`);
    await page.mouse.up();
    await page.waitForTimeout(300);
    assert.equal((await state(page)).top, 9, `${label}: a drag that selects text stays on the slide`);
    await page.evaluate(() => window.getSelection()?.removeAllRanges());
    // Links, a chart and a table keep their own clicks.
    // A link is followed by the browser after the deck has looked at the click: the page stops it
    // at the window, so the test stays on the deck.
    await page.evaluate(() => window.addEventListener('click', event => { if ((event.target as Element).closest('a')) event.preventDefault(); }));
    await show(page, SLIDES - 1);
    const publisher = await page.locator(`.rv-slide[data-rv-slide="${SLIDES - 1}"] .rv-slide__publisher a`).boundingBox();
    assert.ok(publisher && publisher.x + publisher.width / 2 > half, `${label}: the publisher's link is in the right half`);
    assert.equal(await clickAt(page, publisher.x + publisher.width / 2, publisher.y + publisher.height / 2, SLIDES - 1), SLIDES - 1, `${label}: a link in the right half keeps its click`);
    await show(page, 3);
    const chart = await page.locator('.rv-slide[data-rv-slide="3"] .rv-chart__frame').boundingBox();
    assert.ok(chart, `${label}: the chart has a frame`);
    assert.equal(await clickAt(page, chart.x + chart.width * 0.25, chart.y + chart.height * 0.5, 3), 3, `${label}: a click on a chart in the left half stays on its slide`);
    await page.keyboard.press('Escape');
    await page.waitForTimeout(300);
    await show(page, 5);
    const table = await page.locator('.rv-slide[data-rv-slide="5"] table').first().boundingBox();
    assert.ok(table, `${label}: the table is there`);
    assert.equal(await clickAt(page, table.x + table.width * 0.3, table.y + table.height * 0.5, 5), 5, `${label}: a click on a table keeps the table`);
    // The buttons stay: two real, labelled controls, off the screen's eye once the hint is over.
    await show(page, 2);
    const places = await page.locator('.rv-slides__nav').evaluateAll(all => all.map(button => {
      const r = button.getBoundingClientRect();
      return { name: button.className, label: button.getAttribute('aria-label'), tag: button.tagName, width: r.width, height: r.height, left: r.left, right: r.right, top: r.top, bottom: r.bottom, opacity: Number(getComputedStyle(button).opacity), disabled: (button as HTMLButtonElement).disabled };
    }));
    assert.deepEqual(places.map(b => [b.tag, b.label]), [['BUTTON', 'Previous slide'], ['BUTTON', 'Next slide']], `${label}: previous and next stay real, labelled buttons`);
    assert.ok(places.every(b => b.opacity === 0 && !b.disabled), `${label}: they are not drawn after the hint, and not disabled between the ends`);
    await page.mouse.move(places[0].left + places[0].width / 2, places[0].top + places[0].height / 2);
    await page.mouse.move(places[1].left + places[1].width / 2, places[1].top + places[1].height / 2, { steps: 4 });
    await page.waitForTimeout(350);
    assert.deepEqual(await page.locator('.rv-slides__nav').evaluateAll(all => all.map(button => Number(getComputedStyle(button).opacity))), [0, 0], `${label}: neither hover nor moving the mouse brings them back`);
    // With the keyboard on one, it shows while it has focus, on the window, at a size a mouse hits.
    await page.keyboard.press('Tab');
    await page.locator('.rv-slides__nav--next').focus();
    const focused = await page.locator('.rv-slides__nav--next').evaluate(button => { const r = button.getBoundingClientRect(); return { opacity: Number(getComputedStyle(button).opacity), width: r.width, height: r.height, left: r.left, right: r.right, top: r.top, bottom: r.bottom, outline: getComputedStyle(button).outlineStyle }; });
    assert.equal(focused.opacity, 1, `${label}: the button with the keyboard's focus is shown`);
    assert.ok(focused.width >= 28 && focused.height >= 28 && focused.left >= 0 && focused.right <= width && focused.top >= 0 && focused.bottom <= height && focused.outline !== 'none', `${label}: and it is on the window, large, with a focus ring: ${JSON.stringify(focused)}`);
    await page.keyboard.press('Space');
    await arrive(page, 3);
    await page.locator('.rv-slides__nav--next').evaluate(button => (button as HTMLElement).blur());
    await page.waitForTimeout(200);
    assert.equal(await page.locator('.rv-slides__nav--next').evaluate(button => Number(getComputedStyle(button).opacity)), 0, `${label}: and it is gone again when the focus leaves`);
    assert.equal(await page.locator('.rv-progress').count(), 0, `${label}: a deck has no progress element`);
    await show(page, 1);
    assert.ok(await page.locator('.rv-slides__nav--previous').isDisabled(), `${label}: previous rests on the first slide`);
    // Every foot text reads on what is behind it, on a plain slide, a hero, a section and a cover.
    if (width <= 760 || (width === 1000 && height === 650)) {
      for (const n of [1, 2, 3, 6, 10]) {
        await show(page, n);
        for (const item of await legibility(page, n)) assert.ok(item.worst >= item.need, `${label}: slide ${n}'s ${item.name} reads at ${item.need} to 1 on its stage, ${item.worst}`);
      }
    }
    await context.close();
  }
};

// Below 700 x 400 the slides are the card column: no stage, no buttons, the runtime's counter.
const columnChecks = async (file: string, windows: readonly (readonly [number, number])[]) => {
  for (const [width, height] of windows) {
    const label = `${file} ${width} x ${height}`;
    const context = await browser.newContext({ viewport: { width, height }, reducedMotion: 'reduce' });
    const page = await context.newPage();
    watch(page, label);
    await page.goto(`${server.base}/${file}.html`);
    await settle(page);
    await show(page, 3);
    const found = await page.evaluate(() => ({
      buttons: [...document.querySelectorAll('.rv-slides__nav')].filter(b => b.getClientRects().length).length,
      counter: document.querySelector('.rv-slides__count')?.getClientRects().length ?? 0,
      footCount: [...document.querySelectorAll('.rv-slide__foot .rv-slide__count')].filter(c => c.getClientRects().length).length,
      width: document.documentElement.scrollWidth,
      cardHeight: document.querySelector('.rv-slide[data-rv-slide="3"]')!.getBoundingClientRect().height,
    }));
    assert.deepEqual([found.buttons, found.footCount], [0, 0], `${label}: the column has no buttons and counts in the runtime's own counter`);
    assert.ok(found.counter > 0, `${label}: the runtime's counter shows`);
    assert.ok(found.width <= width, `${label}: no sideways scroll`);
    await context.close();
  }
};

// A phone: each slide a card at the style's own sizes, its slots one under another in reading
// order, nothing wider than the screen.
const phoneChecks = async (file: string) => {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2, isMobile: true, hasTouch: true, reducedMotion: 'reduce' });
  const page = await context.newPage();
  watch(page, `${file} phone`);
  await page.goto(`${server.base}/${file}.html`);
  await settle(page);
  for (let n = 1; n <= SLIDES; n++) {
    await show(page, n);
    const m = await measure(page, n);
    assert.ok(m.slide >= 844 - 1, `${file} phone: slide ${n} is at least a screen high`);
    assert.ok(m.pageWidth <= 390, `${file} phone: no sideways scroll on slide ${n}, page is ${m.pageWidth}`);
    assert.deepEqual(m.outside, [], `${file} phone: slide ${n} keeps everything inside`);
    for (const value of m.values) assert.ok(value.fits, `${file} phone: a big number stays in its column on slide ${n}`);
    // Nothing is clipped: the example's four-column table fits the screen whole.
    const over = await page.locator(`.rv-slide[data-rv-slide="${n}"] .rv-table-scroll`).evaluateAll((all: { scrollWidth: number; clientWidth: number; }[]) => all.map((box: { scrollWidth: number; clientWidth: number; }) => box.scrollWidth - box.clientWidth));
    for (const px of over) assert.ok(px <= 1, `${file} phone: the table on slide ${n} fits the screen, ${px}px over`);
    // The slots stand one under another in reading order, as wide as the card: no `cols` or `rows`.
    const boxes = m.slots.map(slot => slot.box);
    assert.ok(boxes.every((box, i) => i === 0 || box[1] >= boxes[i - 1][1] + boxes[i - 1][3] - 0.003), `${file} phone: the slots of slide ${n} stand in reading order, one under another: ${JSON.stringify(boxes)}`);
    assert.ok(boxes.every(box => Math.abs(box[2] - boxes[0][2]) < 0.003), `${file} phone: the slots of slide ${n} are one width: ${JSON.stringify(boxes)}`);
  }
  await context.close();
};

try {
  for (const file of Object.keys(STAGES)) {
    await stageChecks(file);
    await phoneChecks(file);
    // Half a laptop screen, a narrow window and a tall one are stages; the column stays below 700 x 400.
    await windowChecks(file, [[700, 420], [720, 900], [760, 480]]);
  }
  await windowChecks('deck', [[1000, 650], [1000, 1000], [1100, 1200]]);
  for (const file of ['deck', 'brutalist']) await columnChecks(file, [[699, 600], [844, 390], [390, 844]]);

  // Keys, the counter and the address.
  {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const page = await context.newPage();
    watch(page, 'keys');
    await page.goto(url);
    // With motion allowed the hint fades out; it never comes back on its own.
    checkHint('keys 1440 x 900', await hintSeries(page), false);
    await settle(page);
    assert.deepEqual(await state(page), { hash: '', count: `1 / ${SLIDES}`, top: 1 }, 'the address is untouched until the reader moves');
    const entries = await page.evaluate(() => history.length);
    for (const [key, n] of [['ArrowRight', 2], ['Space', 3], ['PageDown', 4], ['ArrowDown', 5], ['Shift+Space', 4], ['ArrowLeft', 3], ['PageUp', 2], ['ArrowUp', 1], ['End', SLIDES], ['Home', 1]] as const) {
      await page.keyboard.press(key);
      await arrive(page, n);
      assert.equal((await state(page)).hash, `#slide=${n}`, `${key} goes to slide ${n} and the address follows`);
    }
    assert.equal(await page.evaluate(() => history.length), entries, 'moving adds no history entries');
    // A chart that has focus keeps the arrows; paging still moves the slides.
    for (const n of [2, 3, 4]) {
      await page.keyboard.press('PageDown');
      await arrive(page, n);
    }
    await settle(page);
    await page.locator('.rv-slide[data-rv-slide="4"] .rv-chart__frame').focus();
    await page.keyboard.press('ArrowRight');
    await page.waitForTimeout(400);
    assert.equal((await state(page)).top, 4, 'an arrow on a focused chart stays with the chart');
    await page.keyboard.press('PageDown');
    await arrive(page, 5);
    // The address opens a slide, and a changed address moves to it.
    await page.goto(`${url}#slide=6`);
    await page.reload();
    await settle(page);
    assert.deepEqual(await state(page), { hash: '#slide=6', count: `6 / ${SLIDES}`, top: 6 }, 'a deep link opens its slide');
    await page.evaluate(() => { location.hash = '#slide=2'; });
    await arrive(page, 2);
    await context.close();
  }

  // The foot is a published deck's running foot (Daniel, 8 December 2026): the deck's title at the
  // left, the slide's source after it, and at the right who published the deck, RichView unless the
  // deck names its own, then the count, every text at the note size. The cover leaves the title
  // out, the last slide's foot is every slide's, nothing is drawn along the window's bottom, and
  // `colophon: hide` leaves an unnamed publisher out.
  {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
    const page = await context.newPage();
    watch(page, 'foot');
    await page.goto(url);
    await settle(page);
    const read = (n: number) => page.locator(`.rv-slide[data-rv-slide="${n}"] .rv-slide__foot`).evaluate(element => {
      const stage = element.closest('.rv-slide')!.querySelector('.rv-slide__body')!.getBoundingClientRect();
      const box = (selector: string) => element.querySelector(selector)?.getBoundingClientRect() ?? null;
      const left = (selector: string) => { const r = box(selector); return r ? (r.left - stage.left) / stage.width : null; };
      const right = (selector: string) => { const r = box(selector); return r ? (r.right - stage.left) / stage.width : null; };
      const text = (selector: string) => element.querySelector(selector)?.textContent ?? null;
      const sizes = [...element.querySelectorAll(':scope > *')].map(e => parseFloat(getComputedStyle(e).fontSize));
      const chart = element.closest('.rv-slide')!.querySelector('.rv-chart');
      return {
        deck: text('.rv-slide__deck'),
        source: text('.rv-slide__source'),
        publisher: text('.rv-slide__publisher'),
        link: (element.querySelector('.rv-slide__publisher a') as HTMLAnchorElement | null)?.href ?? null,
        count: text('.rv-slide__count'),
        at: { deck: left('.rv-slide__deck'), source: left('.rv-slide__source'), publisher: left('.rv-slide__publisher'), count: left('.rv-slide__count') },
        end: right('.rv-slide__count'),
        foot: (element.getBoundingClientRect().right - stage.left) / stage.width,
        sizes,
        chart: chart ? parseFloat(getComputedStyle(chart).getPropertyValue('--rv-chart-text')) : null,
      };
    });
    const third = await read(3);
    assert.equal(third.deck, 'The warmest years on record', "the deck's title stands at the left of the foot");
    assert.equal(third.source, 'NASA GISS GISTEMP v4, annual land–ocean temperature index');
    assert.equal(third.publisher, 'RichView', 'the gallery deck names RichView as its publisher');
    assert.equal(third.link, 'https://richview.ai/', 'and links it home');
    assert.equal(third.count, `3 / ${SLIDES}`);
    assert.ok(third.at.deck! < 0.06 && third.at.deck! < third.at.source! && third.at.source! < third.at.publisher! && third.at.publisher! < third.at.count!, `the title, then the source, then the publisher and the count: ${JSON.stringify(third.at)}`);
    assert.ok(Math.abs(third.end! - third.foot) < 0.002 && third.at.publisher! > 0.8, `the publisher and the count stand at the foot's right: ${JSON.stringify(third)}`);
    assert.ok(new Set(third.sizes).size === 1 && third.chart !== null && Math.abs(third.sizes[0] - third.chart) <= 0.5, `every text of the foot is at the note size, a chart's lettering: ${third.sizes} against ${third.chart}`);
    const cover = await read(1);
    assert.deepEqual([cover.deck, cover.publisher, cover.count], [null, 'RichView', `1 / ${SLIDES}`], 'the cover shows its title large and does not repeat it in its foot');
    const last = await read(SLIDES);
    assert.deepEqual([last.deck, last.publisher], ['The warmest years on record', 'RichView'], "the last slide's foot is every slide's");
    assert.ok(!html.includes('Made with RichView') && !html.includes('rv-slide__credit'), 'a deck says RichView, not "Made with RichView"');
    assert.equal(await page.locator('.rv-slide__publisher').count(), SLIDES, 'every slide names the publisher');
    // A deck has no bar along the bottom of the window: no element, and no rule for one.
    assert.equal(await page.locator('.rv-progress').count(), 0, 'a deck has no progress element');
    assert.ok(!html.includes('rv-progress'), 'and its page holds no rule for one');
    await context.close();
    // Without a named publisher, `colophon: hide` leaves the foot without one, as it leaves a
    // report without its colophon; a house style that names its company names it on every slide.
    const plain = join(dir, 'unnamed');
    cpSync(join(root, 'docs/public/gallery/warmest-years'), plain, { recursive: true });
    const unnamed = join(plain, 'deck.rslide');
    writeFileSync(unnamed, readFileSync(unnamed, 'utf8').replace(/^footer:\n  name: RichView\n  link: https:\/\/richview\.ai\n/m, ''));
    assert.ok(!readFileSync(unnamed, 'utf8').includes('footer:'), 'the unnamed deck names no publisher');
    writeFileSync(join(plain, 'hidden.rstyle.yaml'), 'preset: sleek\ncolophon: hide\n');
    execFileSync(cli, ['generate', unnamed, '--style', 'hidden.rstyle.yaml', '--output', 'hidden.html'], { stdio: 'pipe' });
    const quiet = readFileSync(join(plain, 'Rendered/hidden.html'), 'utf8');
    assert.ok(!quiet.includes('class="rv-slide__publisher"') && !quiet.includes('RichView</a>'), 'colophon: hide leaves an unnamed publisher out');
    assert.equal((quiet.match(/class="rv-slide__deck"/g) ?? []).length, SLIDES - 1, "and keeps the deck's title on every slide but the cover");
    writeFileSync(join(plain, 'house.rstyle.yaml'), 'preset: sleek\nfooter:\n  name: Contoso Research\n  link: https://contoso.example/\n');
    execFileSync(cli, ['generate', unnamed, '--style', 'house.rstyle.yaml', '--output', 'house.html'], { stdio: 'pipe' });
    const named = readFileSync(join(plain, 'Rendered/house.html'), 'utf8');
    assert.equal((named.match(/<p class="rv-slide__publisher"><a href="https:\/\/contoso\.example\/" rel="noopener noreferrer">Contoso Research<\/a><\/p>/g) ?? []).length, SLIDES, "a house style's footer name is the publisher of every slide");
    assert.ok(!named.includes('RichView</a>'), 'and RichView stands nowhere in its foot');
  }

  // A source that wraps. The source is the slide's note, in its foot after the deck's title, and
  // real citations are long: two and three lines of it stand under the foot's hairline and on the
  // stage, the chart above keeps its rows, and two lines leave the count where a one-line source
  // has it, in every style, at 1280 x 720, at the smallest stage, at 1920 and on paper; on a phone
  // the source stands under the slide's content. A source past two lines of its foot warns.
  {
    const long = join(dir, 'long-sources');
    cpSync(join(root, 'docs/public/gallery/warmest-years'), long, { recursive: true });
    const two = 'NASA Goddard Institute for Space Studies, GISS Surface Temperature Analysis v4, annual mean land–ocean temperature index, retrieved 8 December 2026';
    // Three lines at 1280 in every style and engine beside the deck's title, the publisher and the
    // count; a smaller stage may set four, which stay under the hairline and clear of the chart but
    // need not keep the margin.
    const three = two.replace('retrieved', '1880 to 2025, against the 1951 to 1980 average; retrieved');
    const slides = readFileSync(join(long, 'deck.rslide'), 'utf8').split(/^---$/m);
    slides[3] = slides[3].replace(/^source: .*$/m, `source: ${two}`);
    slides[4] = slides[4].replace(/^source: .*$/m, `source: ${three}`);
    // The docs benchmark's own last slide: its source of two lines beside the deck's title and a
    // slide `footer` as long as a title in the publisher's place, which once pushed the line and the
    // count under the source and onto the chart.
    const cited = 'NASA GISS Surface Temperature Analysis v4, annual land-ocean index, retrieved 8 December 2026';
    slides[10] = `${slides[10].trimEnd()}\nfooter: The warmest years on record\nsource: ${cited}\n`;
    writeFileSync(join(long, 'deck.rslide'), slides.join('---'));
    const files: Record<string, string> = {};
    const dense: Record<string, string[]> = {};
    for (const style of Object.keys(STAGES)) {
      const name = style === 'deck' ? 'deck' : style;
      const run = JSON.parse(execFileSync(cli, ['generate', join(long, 'deck.rslide'), ...(style === 'deck' ? [] : ['--style', style]), '--output', `${name}.html`, '--format', 'json'], { stdio: 'pipe' }).toString()) as { diagnostics: { level: string; code: string; path: string }[] };
      dense[style] = run.diagnostics.filter(d => d.code === 'slides.density').map(d => d.path);
      files[style] = `${name}.html`;
    }
    // The foot's other long parts (DRAFT-55): a deck whose title runs past its quarter of the foot,
    // published by a company with a long name, with the two-line source on slide 3. The title keeps
    // one line and ends in an ellipsis, the name wraps, and no text of the foot touches another.
    const stressed = join(dir, 'long-names');
    cpSync(long, stressed, { recursive: true });
    const LONG_TITLE = "The eleven warmest years in NASA's 146-year record of global temperature are the last eleven";
    writeFileSync(join(stressed, 'deck.rslide'), readFileSync(join(long, 'deck.rslide'), 'utf8')
      .replace(/^title: .*$/m, `title: ${LONG_TITLE}`)
      .replace(/^footer:\n  name: RichView\n  link: https:\/\/richview\.ai\n/m, 'footer:\n  name: Northwind and West Strategic Advisory Partners\n'));
    for (const style of Object.keys(STAGES)) {
      execFileSync(cli, ['generate', join(stressed, 'deck.rslide'), ...(style === 'deck' ? [] : ['--style', style]), '--output', `names-${style}.html`], { stdio: 'pipe' });
      cpSync(join(stressed, 'Rendered', `names-${style}.html`), join(long, 'Rendered', `names-${style}.html`));
    }
    const apart = (page: Page, n: number) => page.locator(`.rv-slide[data-rv-slide="${n}"]`).evaluate((slide, title) => {
      const stage = slide.querySelector('.rv-slide__body')!.getBoundingClientRect();
      const hairline = slide.querySelector('.rv-slide__foot')!.getBoundingClientRect().top;
      const problems: string[] = [];
      const parts = ['deck', 'source', 'publisher', 'count'].flatMap(name => {
        const element = slide.querySelector(`.rv-slide__foot .rv-slide__${name}`) as HTMLElement | null;
        if (!element || !element.getClientRects().length) return [];
        const box = element.getBoundingClientRect();
        // An ellipsis hides the rest of the title inside its box, so the box is what shows.
        const range = document.createRange();
        range.selectNodeContents(element);
        const rects = name === 'deck' ? [box] : [...range.getClientRects()].filter(r => r.width > 0);
        if (name === 'deck' && (element.textContent !== title || element.scrollWidth <= element.clientWidth)) problems.push(`the title is not one shortened line of the whole title: ${element.textContent}`);
        if (box.left < stage.left - 1 || box.right > stage.right + 1) problems.push(`${name} leaves the stage's sides`);
        if (Math.min(...rects.map(r => r.top)) < hairline) problems.push(`${name} stands on the hairline`);
        return [{ name, rects }];
      });
      for (let i = 0; i < parts.length; i++) for (let j = i + 1; j < parts.length; j++) {
        for (const a of parts[i].rects) for (const b of parts[j].rects) {
          if (a.left < b.right - 1 && b.left < a.right - 1 && a.top < b.bottom - 1 && b.top < a.bottom - 1) problems.push(`${parts[i].name} touches ${parts[j].name}`);
        }
      }
      return [...new Set(problems)];
    }, LONG_TITLE);
    const served = await serveStatic({ '/': join(long, 'Rendered') });
    const source = (page: Page, n: number) => page.locator(`.rv-slide[data-rv-slide="${n}"]`).evaluate(slide => {
      const stage = slide.querySelector('.rv-slide__body')!.getBoundingClientRect();
      const range = document.createRange();
      range.selectNodeContents(slide.querySelector('.rv-slide__source')!);
      const glyphs = [...range.getClientRects()].filter(r => r.width > 0);
      const count = slide.querySelector('.rv-slide__count')!;
      const above = [...slide.querySelectorAll('.rv-slot, .rv-chart__frame')].map(e => e.getBoundingClientRect());
      return {
        stage: { top: stage.top, bottom: stage.bottom, right: stage.right },
        hairline: slide.querySelector('.rv-slide__foot')!.getBoundingClientRect().top,
        lines: new Set(glyphs.map(r => Math.round(r.top))).size,
        top: Math.min(...glyphs.map(r => r.top)),
        bottom: Math.max(...glyphs.map(r => r.bottom)),
        right: Math.max(...glyphs.map(r => r.right)),
        count: count.getClientRects().length ? count.getBoundingClientRect().top : null,
        content: Math.max(...above.map(r => r.bottom)),
        slide: slide.getBoundingClientRect().bottom,
      };
    });
    try {
      for (const [style, file] of Object.entries(files)) {
        for (const [width, height, print] of [[1280, 720, false], [700, 400, false], [1920, 1080, false], [1280, 720, true]] as const) {
          const label = `long sources, ${style} ${width} x ${height}${print ? ' on paper' : ''}`;
          const context = await browser.newContext({ viewport: { width, height }, reducedMotion: 'reduce' });
          const page = await context.newPage();
          watch(page, label);
          await page.goto(`${served.base}/${file}`);
          await settle(page);
          if (print) await page.emulateMedia({ media: 'print' });
          const at: Record<number, Awaited<ReturnType<typeof source>>> = {};
          for (const n of [3, 10, 4, 7]) {
            await show(page, n);
            at[n] = await source(page, n);
            const f = at[n];
            assert.ok(f.top >= f.hairline + 1, `${label}: slide ${n}'s source stands under the foot's hairline: ${f.top} against ${f.hairline}`);
            assert.ok(f.content <= f.hairline + 1, `${label}: slide ${n}'s chart keeps its rows above the foot: ${f.content} against ${f.hairline}`);
            assert.deepEqual(await holds(page, n), [], `${label}: nothing of slide ${n} stands on its foot`);
            if (f.lines <= 3) assert.ok(f.bottom <= f.stage.bottom - (width >= 1280 ? width * 0.01 : 0), `${label}: slide ${n}'s source of ${f.lines} lines stays on the stage, ${Math.round(f.stage.bottom - f.bottom)}px from its edge`);
          }
          // Paper has no count, so its sources have a little more room than the screen's.
          if (width === 1280 && style === 'deck' && !print) assert.deepEqual([at[3].lines, at[4].lines, at[7].lines, at[10].lines], [2, 3, 1, 2], `${label}: the sources wrap to two and three lines`);
          for (const n of [3, 10]) if (!print && at[n].lines <= 2) assert.ok(Math.abs(at[n].count! - at[7].count!) <= 0.6, `${label}: a source of two lines on slide ${n} leaves the count where one line has it: ${at[n].count} against ${at[7].count}`);
          // The same slides with a long title and a long publisher.
          await page.goto(`${served.base}/names-${style}.html`);
          await settle(page);
          if (print) await page.emulateMedia({ media: 'print' });
          for (const n of [1, 3, 7, 10]) {
            await show(page, n);
            assert.deepEqual(await apart(page, n), [], `${label}, a long title and a long publisher: the foot of slide ${n} keeps its texts apart`);
            if (n === 1) continue;
            const f = await source(page, n);
            if (f.lines <= 3) assert.ok(f.bottom <= f.stage.bottom, `${label}, a long title and a long publisher: slide ${n}'s source of ${f.lines} lines stays on the stage`);
          }
          await context.close();
        }
      }
      // On a phone a slide is a card: its source stands under its content and inside the card.
      const context = await browser.newContext({ viewport: { width: 390, height: 844 }, reducedMotion: 'reduce' });
      const page = await context.newPage();
      watch(page, 'long sources on a phone');
      await page.goto(`${served.base}/${files.deck}`);
      await settle(page);
      for (const n of [3, 4]) {
        await page.locator(`.rv-slide[data-rv-slide="${n}"] .rv-slide__foot`).scrollIntoViewIfNeeded();
        const f = await source(page, n);
        assert.ok(f.top >= f.content && f.bottom <= f.slide && f.right <= 390, `long sources on a phone: slide ${n}'s source stands under its content, in its card: ${JSON.stringify(f)}`);
      }
      await context.close();
      for (const [style, paths] of Object.entries(dense)) assert.deepEqual(paths, ['slides[4].source'], `${style}: only the source past two lines of its foot warns`);
    } finally {
      await served.close();
    }
  }

  // A step on the stage shows the next slide at once, whatever the reader's motion setting, as a
  // button click does; the card column glides only when the reader allows motion.
  for (const [viewport, reducedMotion, behaviour] of [
    [{ width: 1440, height: 900 }, 'reduce', 'auto'], [{ width: 1440, height: 900 }, 'no-preference', 'auto'],
    [{ width: 390, height: 844 }, 'reduce', 'auto'], [{ width: 390, height: 844 }, 'no-preference', 'smooth'],
  ] as const) {
    const context = await browser.newContext({ viewport, reducedMotion });
    const page = await context.newPage();
    await page.goto(url);
    assert.equal(await page.evaluate(() => getComputedStyle(document.documentElement).scrollBehavior), behaviour, `${viewport.width} px, ${reducedMotion}: scrolling is ${behaviour}`);
    await context.close();
  }

  // A slide below the first screen builds as it arrives and keeps nothing of the build; over a
  // field the buttons take the field's ink.
  {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: 'no-preference' });
    const page = await context.newPage();
    watch(page, 'arrival');
    await page.goto(url);
    await settle(page);
    const waiting = await page.locator('.rv-slide').evaluateAll(all => all.map(slide => slide.classList.contains('rv-slide--enter')));
    assert.deepEqual(waiting, [false, ...Array(SLIDES - 1).fill(true)], 'every slide but the first screen waits to build');
    // A colour as this browser serializes it: Chromium writes `oklch(1 0 0)` as it was given on one
    // build and as `rgb(255, 255, 255)` on another, so white is what the page computes for it.
    const white = await page.evaluate(() => {
      const probe = document.body.appendChild(document.createElement('i'));
      probe.style.color = 'oklch(1 0 0)';
      const color = getComputedStyle(probe).color;
      probe.remove();
      return color;
    });
    const counter = () => page.locator('.rv-slides__nav--next').evaluate(button => getComputedStyle(button).color);
    assert.notEqual(await counter(), white, 'the buttons keep their own ink off a field');
    await page.keyboard.press('ArrowRight');
    await arrive(page, 2);
    await settle(page);
    const built = await page.locator('.rv-slide[data-rv-slide="2"]').evaluate(slide => ({
      entered: slide.classList.contains('rv-slide--entered'),
      parts: [...slide.querySelectorAll('.rv-slide__body > *, .rv-slide__number, .rv-metric__value')].map(part => {
        const style = getComputedStyle(part);
        return [style.opacity, style.translate, style.scale, style.clipPath, part.getAnimations().length].join(' ');
      }),
    }));
    assert.ok(built.entered, 'the second slide built as it arrived');
    assert.ok(built.parts.every((part: string) => part === '1 none none none 0'), `a built slide keeps nothing of its build: ${built.parts}`);
    assert.equal(await counter(), white, 'over a field the buttons take its ink');
    await page.keyboard.press('ArrowRight');
    await arrive(page, 3);
    assert.notEqual(await counter(), white, 'off the field the buttons take their own ink again');
    await context.close();
    const still = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
    const quiet = await still.newPage();
    await quiet.goto(url);
    await settle(quiet);
    assert.equal(await quiet.locator('.rv-slide--enter').count(), 0, 'reduced motion: every slide is at rest');
    await still.close();
  }

  // Paper numbers its figures and tables as a paper does.
  {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
    const page = await context.newPage();
    await page.goto(`${server.base}/scientific.html`);
    // Each chart and table slot carries its number, counted apart in the order written, and the
    // stage's caption prints it.
    const numbers = await page.locator('.rv-slide__figure').evaluateAll((all: Element[]) => all.map((figure: Element) => `${figure.classList.contains('rv-slide__figure--table') ? 'table' : 'figure'} ${getComputedStyle(figure).getPropertyValue('--rv-n').trim()}`));
    assert.deepEqual(numbers, ['figure 1', 'figure 2', 'table 1', 'figure 3'], `figures and tables count apart, in order: ${numbers}`);
    await context.close();
  }

  // Without scripts the sequence reads and snaps, and each slide's foot still counts it; the
  // buttons and the runtime's counter are the runtime's.
  {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, javaScriptEnabled: false });
    const page = await context.newPage();
    await page.goto(url);
    assert.equal(await page.locator('.rv-slide').count(), SLIDES);
    assert.equal(await page.locator('.rv-slides__count, .rv-slides__nav').count(), 0, 'no runtime counter or buttons without scripts');
    assert.equal(await page.locator('.rv-slide[data-rv-slide="2"] .rv-slide__foot .rv-slide__count').textContent(), `2 / ${SLIDES}`, 'the foot counts without scripts');
    assert.ok(await page.locator('.rv-slide[data-rv-slide="2"] .rv-slide__foot .rv-slide__count').isVisible(), 'and shows its count');
    assert.equal(await page.locator('html').evaluate((root: Element) => getComputedStyle(root).scrollSnapType), 'y mandatory');
    assert.ok(await page.locator('.rv-slide[data-rv-slide="2"] .rv-metric__value').isVisible(), 'a number reads without scripts');
    await context.close();
  }

  // Paper: one slide a page, 16:9.
  if (engine === 'chromium') {
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
    const page = await context.newPage();
    watch(page, 'print');
    await page.goto(url);
    await settle(page);
    await page.emulateMedia({ media: 'print' });
    // A page keeps its foot (source and deck line) and drops what only a screen uses.
    const onPaper = await page.evaluate(() => ({
      feet: [...document.querySelectorAll('.rv-slide__foot')].filter(foot => foot.getClientRects().length && getComputedStyle(foot).display !== 'none').length,
      counts: [...document.querySelectorAll('.rv-slide__foot > .rv-slide__count, .rv-slides__ui')].filter(e => e.getClientRects().length).length,
    }));
    assert.deepEqual(onPaper, { feet: SLIDES, counts: 0 }, 'on paper every slide keeps its foot, and no count or button');
    const pdf = await page.pdf({ preferCSSPageSize: true, printBackground: true });
    const text = pdf.toString('latin1');
    const pages = (text.match(/\/Type\s*\/Page\b(?!s)/g) ?? []).length;
    assert.equal(pages, SLIDES, `paper is one slide a page: ${pages} pages`);
    const box = text.match(/\/MediaBox\s*\[\s*0\s+0\s+([\d.]+)\s+([\d.]+)\s*\]/);
    assert.ok(box && Math.abs(Number(box[1]) - 960) <= 1 && Math.abs(Number(box[2]) - 540) <= 1, `a page is 13.33 × 7.5 in: ${box?.slice(1)}`);
    await context.close();
    // The command's PDF is the same pages, whatever `--page` says. The command finds its browser
    // as a reader's run does (RICHVIEW_BROWSER, then an installed Chrome), as the other PDF checks
    // do: Playwright's Chrome for Testing, handed to it, stalls on its first page in the full.
    const named = chromiumPath();
    const printed = JSON.parse(execFileSync(cli, ['generate', join(folder, 'deck.rslide'), '--to', 'pdf', '--page', 'letter', ...(named ? ['--browser', named] : []), '--format', 'json'], { stdio: 'pipe', timeout: 180_000 }).toString());
    assert.equal(printed.page, '16:9', `the result names the slides' page: ${printed.page}`);
    assert.equal(printed.pages, SLIDES, `generate --to pdf prints one slide a page: ${printed.pages} pages`);
    const file = readFileSync(printed.output).toString('latin1');
    const boxes = [...file.matchAll(/\/MediaBox\s*\[\s*0\s+0\s+([\d.]+)\s+([\d.]+)\s*\]/g)].map(m => [Number(m[1]), Number(m[2])]);
    assert.ok(boxes.length && boxes.every(([w, h]) => Math.abs(w - 960) <= 1 && Math.abs(h - 540) <= 1), `every page of generate --to pdf is 13.33 × 7.5 in: ${JSON.stringify(boxes.slice(0, 3))}`);
  }
  assert.deepEqual(problems, [], 'no page errors');
  console.log(`Slides verified (${engine}): ${SLIDES} slides on five stages at 700, 720, 760, 1280, 1440, 1920 and on a phone, the foot and long sources, the clicks and the hint, arrivals, keys, address, no scripts${engine === 'chromium' ? ', paper and generate --to pdf' : ''}`);
} finally {
  await browser.close();
  await server.close();
}
