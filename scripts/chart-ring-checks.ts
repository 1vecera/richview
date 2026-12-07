// Host reason (ARC-03): sample settled Wasm chart pixels after real pointer and keyboard input. The outline every highlight takes
// (FEA-CH-53 as DRAFT-37 amends it) is one ink line at 85% over one paper line, with nothing in the mark's own colour.
import assert from 'node:assert/strict';
import palettes from './fixtures/selection-ring-colours.json' with { type: 'json' };
import type { Locator, Page } from 'playwright';
import type { Item } from './report-model.ts';

type RingStyle = keyof typeof palettes;
/** The share of the ink the outline's ink line keeps (`interaction::outline::INK_ALPHA`). */
const INK_ALPHA = 0.85;
/** How far past a dot's edge the middle of the outline's ink ring lies: it starts at the edge, so half its 1.5 px width. */
const INK_REACH = 0.75;
/** Where a mark's colour lies within this contrast of the solid ink, the ink line starts `DARK_GAP` px past the mark's edge
 * (`interaction::outline::DARK_CONTRAST`, `DARK_GAP`): the paper shows between, so a near-ink mark still reads as outlined. */
const DARK_CONTRAST = 1.5;
const DARK_GAP = 1.0;
type RingCapture = { canvas: Locator; width: number; bar: Extract<Item, { kind: 'rect' }>; slot: number; input: 'pointer' | 'keyboard' };

const report = (style: string, chart: object) => `---\ntitle: Highlight outlines\nstyles: [${style}]\n---\n\n\`\`\`chart\n${JSON.stringify(chart)}\n\`\`\`\n`;
export const paletteReports = Object.fromEntries(Object.entries(palettes).map(([style, { marks }]) => [
  'rings-' + style, report(style, {
    type: 'bar', title: 'Series colours', axes: { y: { min: 0, max: 20 } },
    encoding: { x: 'label', y: 'value', color: 'group' },
    data: { inline: marks.map((_, i) => ({ label: 'All', value: 11.3, group: `Series ${i + 1}` })) },
  }),
]));
export const reducedReport = report('scientific', {
  type: 'scatter', title: 'Two neighbours beside the axis', encoding: { x: 'x', y: 'y' }, data: { csv: 'points.csv' },
});
export const reducedCsv = ['x,y', '0,41.23', '0.00001,41.23',
  ...Array.from({ length: 10001 }, (_, i) => `${80 + i / 1000},${i % 101}`)].join('\n');
export const bubbleReport = report('scientific', {
  type: 'packed-bubble', title: 'A large bubble and an omitted bubble', encoding: { label: 'name', y: 'value' },
  data: { inline: [{ name: 'Large', value: 1000000 }, { name: 'Small', value: 1 }] },
});

const settled = (page: Page) => page.evaluate(() => window.__richview!.settled());
const target = (page: Page) => page.evaluate(() => window.__richview!.charts()[0].target?.observation);
const hex = (rgb: number[]) => '#' + rgb.slice(0, 3).map((v: number) => Math.round(255 * v).toString(16).padStart(2, '0')).join('');
const rgb = (hex: string) => hex.slice(1).match(/../g)!.map((v: string) => parseInt(v, 16));
function luminance(colour: number[]) {
  const [r, g, b] = colour.map((v: number) => (v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
async function openChart(page: Page, url: string) {
  await page.goto(url);
  await page.waitForFunction(() => window.__richview?.charts()[0]?.geometry.panels.length);
  const frame = page.locator('.rv-chart__frame').first(), canvas = frame.locator('canvas.rv-chart__canvas');
  await frame.scrollIntoViewIfNeeded();
  await settled(page);
  const geometry = await page.evaluate(() => window.__richview!.charts()[0].geometry);
  return { frame, canvas, geometry, panel: geometry.panels[0] };
}
async function selectKey(page: Page, frame: Locator, index: number, maxSteps: number) {
  await frame.press('Home');
  for (let i = 0; i < maxSteps && await target(page) !== index; i++) await frame.press('ArrowRight');
  await settled(page);
  assert.equal(await target(page), index);
  assert.ok(await frame.evaluate(f => f.hasAttribute('data-rv-selected')));
}
async function pointAt(page: Page, canvas: Locator, width: number, [x, y]: [number, number]) {
  const box = await canvas.boundingBox(), scale = box!.width / width;
  await page.mouse.move(box!.x + x * scale, box!.y + y * scale);
  await settled(page);
}
/** The pixels at CSS points of a chart's canvas. Given `paper`, a pixel the chart drew with alpha is laid over it first, as the
 * reader sees it: a plot left clear over a page with grain (DRAFT-34) shows the page. */
async function pixels(canvas: Locator, width: number, points: number[][], paper?: number[]) {
  return canvas.evaluate((c: HTMLCanvasElement, { width, points, paper }) => {
    const ctx = c.getContext('2d'), scale = c.width / width;
    return points.map(([x,y]) => {
      const [r, g, b, a] = ctx!.getImageData(Math.floor(x * scale), Math.floor(y * scale), 1, 1).data;
      return [r, g, b].map((v, i) => paper && a < 255 ? Math.round((v * a + paper[i] * (255 - a)) / 255) : v);
    });
  }, { width, points, paper });
}
/** The alpha of the chart's canvas at a CSS point: 0 where the plot is clear, 255 where the chart paints its surface. */
const alphaAt = (canvas: Locator, width: number, [x, y]: number[]) => canvas.evaluate((c: HTMLCanvasElement, { width, x, y }) => {
  const scale = c.width / width;
  return c.getContext('2d')!.getImageData(Math.floor(x * scale), Math.floor(y * scale), 1, 1).data[3];
}, { width, x, y });
const distance = (a: number[], b: number[]) => Math.max(...a.map((v: number, i: number) => Math.abs(v - b[i])));

/** The chart's style ink as the outline's ink line shows it over the paper line (`INK_ALPHA` of the ink, the rest paper), and the surface it lies on. */
export async function outlineColours(page: Page, paper?: number[]) {
  const [ink, surface] = await page.evaluate(() => {
    const payload = JSON.parse(document.querySelector('script[data-rv-payload]')!.textContent!);
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = 1;
    const ctx = canvas.getContext('2d')!;
    const rgb = (css: string) => {
      ctx.fillStyle = css;
      ctx.fillRect(0, 0, 1, 1);
      return [...ctx.getImageData(0, 0, 1, 1).data].slice(0, 3);
    };
    return [rgb(payload.theme.ink), rgb(payload.theme.surface)];
  });
  const under = paper ?? surface;
  return { line: ink.map((v: number, i: number) => Math.round(INK_ALPHA * v + (1 - INK_ALPHA) * under[i])), surface: under, solid: ink };
}
export const outlineInk = async (page: Page, paper?: number[]) => (await outlineColours(page, paper)).line;
const contrastOf = (a: number[], b: number[]) => {
  const x = luminance(a), y = luminance(b);
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
};

/** Measure the middle of the outline's ink line just above the bar's top edge, clear paper above it, and the original bar fill below.
 * At 2× the ink line is 3 device pixels wide, and its middle pixel is fully covered by it.
 * Native sRGB and WebGL blending can differ by up to two 8-bit channel levels.
 * The line is the same on every palette slot: the outline has no colour of the mark's own. */
export async function verifyPalette(page: Page, base: string, style: RingStyle, capture?: (entry: RingCapture) => unknown) {
  const { marks, paper } = palettes[style];
  const { frame, canvas, geometry, panel } = await openChart(page, base + '/rings-' + style + '/report.html');
  assert.ok(await canvas.evaluate((c, width: number) => (c as HTMLCanvasElement).width / width >= 1.99, geometry.width));
  const bars = panel.items.filter((m): m is Extract<typeof m, { kind: 'rect' }> => m.kind === 'rect' && m.role === 'mark');
  const results = [];
  for (const [i, colour] of marks.entries()) {
    const bar = bars.find(m => hex(m.fill.color) === colour);
    assert.ok(bar, style + ' ' + colour);
    const { x, y, w, h } = bar.rect, cx = x + w / 2;
    const { line: expected, solid } = await outlineColours(page, rgb(paper));
    // The ink line starts at the bar's top edge and runs outward, so its middle lies half its width above the edge; past a
    // near-ink mark it starts one gap further out.
    const reach = (contrastOf(rgb(colour), solid) <= DARK_CONTRAST ? DARK_GAP : 0) + INK_REACH;
    const probes = [[cx, y - reach], [cx, y - 16], [cx, y + h / 3]];
    assert.ok(y - 16 > panel.plot.y, 'the sample has clear paper inside the plot');
    await page.mouse.move(1, 1);
    await frame.press('Escape');
    await settled(page);
    const idle = await pixels(canvas, geometry.width, probes, rgb(paper));
    // DRAFT-34: Hand-drawn leaves the page's grain showing through its plot, so the canvas there is clear; every other preset paints its surface.
    assert.equal(await alphaAt(canvas, geometry.width, probes[1]), style === 'hand-drawn' ? 0 : 255, `${style} slot ${i + 1}: the plot is ${style === 'hand-drawn' ? 'clear over the page' : 'painted with the chart surface'}`);
    let pointer;
    for (const input of ['pointer', 'keyboard'] as const) {
      if (input === 'pointer') await pointAt(page, canvas, geometry.width, [cx, y + h / 2]);
      else await selectKey(page, frame, bar.obs!, bars.length);
      assert.equal(await target(page), bar.obs);
      const [line, background, fill] = await pixels(canvas, geometry.width, probes, rgb(paper));
      const label = `${style} slot ${i + 1} ${input}`;
      assert.ok(distance(background, rgb(paper)) <= 2, label + ' clear paper ' + background);
      assert.deepEqual(fill, idle[2], label + ' bar fill');
      assert.ok(distance(line, expected) <= 3, label + ' outline ' + line + ' expected the style ink ' + expected + ', not the mark colour ' + colour);
      const contrast = contrastOf(line, background);
      assert.ok(contrast >= 4.5, label + ' measured ' + contrast);
      if (pointer) assert.deepEqual(line, pointer, label + ' matches pointer pixels');
      else pointer = line;
      results.push({ slot: i + 1, input, ring: line, paper: background, contrast });
      if (capture) await capture({ canvas, width: geometry.width, bar, slot: i + 1, input });
    }
  }
  return results;
}

export async function verifyOmitted(page: Page, base: string, kind: string) {
  const { frame, canvas, geometry, panel } = await openChart(page, base + '/' + kind + '/report.html');
  const scatter = kind === 'reduced-scatter';
  const owns = new Set(panel.items.filter(m => m.role === 'mark').map(m => m.obs));
  const index = panel.observations.findIndex((o, j) => !owns.has(j) && (!scatter || Math.abs(o.at[0] - panel.plot.x) < 1));
  assert.ok(index >= 0, kind + ' has an omitted observation');
  const o = panel.observations[index], [x, y] = o.at;
  // The middle of the outline's ink ring round the disc that stands in for the omitted mark.
  const r = Math.max(o.radius, 4) + INK_REACH;
  if (!scatter) {
    const parent = panel.items.find((m): m is Extract<typeof m, { kind: 'point' }> => m.kind === 'point' && m.role === 'mark');
    assert.ok(parent);
    const d = Math.hypot(x - parent.center[0], y - parent.center[1]);
    assert.ok(Math.abs(d - parent.radius) < 0.01, 'the omitted bubble sits on the packed circle');
    assert.ok(Math.min(x, y, geometry.width - x, geometry.height - y) >= 19, 'the whole cue fits the canvas');
  }
  const probes = Array.from({ length: 8 }, (_, i) => [
    x + r * Math.cos(i * Math.PI / 4), y + r * Math.sin(i * Math.PI / 4),
  ]);
  const before = await pixels(canvas, geometry.width, probes);
  let pointer;
  if (scatter) {
    // Just to the right of the two nearby centres selects the omitted right-hand row.
    await pointAt(page, canvas, geometry.width, [x + 1, y]);
    assert.equal(await target(page), index);
    pointer = await pixels(canvas, geometry.width, probes);
  } else {
    assert.equal(o.radius, 0, 'the skipped bubble has no pointer hit area');
  }
  await selectKey(page, frame, index, 3);
  const keyed = await pixels(canvas, geometry.width, probes);
  // The parent's own fill can match part of the ring. The four quadrants must each show
  // a changed pixel in the ink ring, including both quadrants outside the scatter axis.
  // The arc is the outline's ink, not a ring in a colour of the mark's own.
  const expected = await outlineInk(page);
  for (let i = 0; i < probes.length; i += 2) {
    assert.ok([i, i + 1].some(j => distance(keyed[j], before[j]) > 12), kind + ' has an arc in quadrant ' + i / 2);
    assert.ok([i, i + 1].some(j => distance(keyed[j], expected) <= 14), kind + ' has the style ink in quadrant ' + i / 2 + ': ' + [keyed[i], keyed[i + 1]].join(' | ') + ' expected ' + expected);
  }
  if (pointer) assert.deepEqual(keyed, pointer, kind + ' uses identical pixels for both inputs');
  const readout = page.locator('.rv-chart__readout').first();
  assert.ok(await readout.isVisible());
  assert.ok((await readout.innerText()).includes(o.readout.heading));
  if (!scatter) {
    const box = await readout.boundingBox(), surface = await canvas.boundingBox();
    const scale = surface!.width / geometry.width;
    const left = surface!.x + x * scale, top = surface!.y + y * scale;
    const dx = Math.max(box!.x - left, left - box!.x - box!.width, 0);
    const dy = Math.max(box!.y - top, top - box!.y - box!.height, 0);
    assert.ok(Math.hypot(dx, dy) < Math.hypot(surface!.x - left, surface!.y - top) / 2,
      'the readout is near the packed anchor');
  }
  return { index, at: o.at, pointer, keyed };
}

export async function verifySizedMarker(page: Page, base: string, shape: string) {
  const { frame, canvas, geometry, panel } = await openChart(page, base + '/decals/report.html');
  const m = panel.items.find((m): m is Extract<typeof m, { kind: 'point' }> => m.kind === 'point' && m.role === 'mark' && m.shape === shape);
  assert.ok(m);
  const [x,y] = m.center, radius = m.radius * 1.25, band = m.stroke!.width / 2 + INK_REACH;
  // Sample the middle of the ink ring, inside the old circular backing, along the arm or the middle of the slanted facet.
  const at = shape === 'plus' ? [x + radius * 0.48, y + band]
    : [x + radius / 2 + band / Math.SQRT2, y + radius / 2 + band / Math.SQRT2];
  assert.ok(Math.hypot(at[0]-x, at[1]-y) < radius, shape + ' probe inside the backing');
  await pointAt(page, canvas, geometry.width, m.center);
  assert.equal(await target(page), m.obs);
  const paper = rgb(palettes['hand-drawn'].paper);
  const [pointer] = await pixels(canvas, geometry.width, [at], paper);
  const i = palettes['hand-drawn'].marks.indexOf(hex(m.stroke!.color));
  assert.ok(i >= 0);
  const expected = await outlineInk(page, paper);
  assert.ok(distance(pointer, expected) <= 12, shape + ' ink ring ' + pointer + ' expected the style ink ' + expected);
  await selectKey(page, frame, m.obs!, panel.observations.length);
  assert.deepEqual(await pixels(canvas, geometry.width, [at], paper), [pointer]);
  return { shape, pointer };
}

export const ringStyles = Object.keys(palettes) as RingStyle[];
