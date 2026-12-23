// Capture the README's showcase pictures in docs/readme/: the wall of chart types, the loop of a reader exploring a
// chart, the blocks around the charts, the same report in each style and a brand, a deck's slides and an agent's
// check, fix and render in a terminal.
// Usage: RICHVIEW_CLI=<released richview> npm run capture:readme-showcase, on a host with Playwright Chromium,
// cwebp and img2webp. RICHVIEW_SHOWCASE_ONLY=charts,explore,... retakes only those pictures.
// Every report pixel is the given CLI's output, rendered from sources in this repository: the chart gallery's own
// examples (docs/public/charts), the gallery reports (docs/public/gallery), the elements example, the docs' CO₂
// example and the README's Longer lives report. A stage page in the hero's colours (report-stage.ts) frames the
// screenshots of those reports and names what each shows in the vocabulary an agent writes. Stills are taken with
// reduced motion, so every chart is drawn in full; the loop runs under Playwright's fake clock, one frame a step,
// so every capture gives the same frames. Stills are 1676 pixels wide, twice GitHub's 838 px README column; the
// loop is drawn at the hero's density, and the style tiles keep the 720 pixels they have always had.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium, errors, type Browser, type BrowserContextOptions, type Page } from 'playwright';
import { root } from './browser-harness.ts';
import { ease, escape, releasedCli, stageFonts, WINDOW_CSS } from './report-stage.ts';
import { launchBrowser } from '../tools/rv-gate/lib/browser-launch.mts';

const OUT = join(root, 'docs/readme');
const COLUMN = 838; // GitHub's README column, in CSS pixels; stills are drawn at twice its density
const STILL = { scale: 2, quality: 84 };
const PICTURE_LIMIT = 1_000_000; // bytes, each
const ALL_LIMIT = 5_000_000; // bytes, all the pictures this script writes together

// The wall: one chart of each of these types, in the order they are laid out, four to a row.
const WALL = ['line', 'sankey', 'bar3d', 'sunburst', 'streamgraph', 'chord', 'candlestick', 'packed-bubble',
  'map', 'density', 'surface', 'flow', 'alluvial', 'wordcloud', 'gauge', 'ribbon'];
const STYLES = ['sleek', 'air', 'scientific', 'brutalist', 'hand-drawn'];
const TILE = { width: 540, height: 694, label: 46, scale: 720 / 540 }; // 720 pixels wide, as the style pictures have always been

const { cli, version } = releasedCli();
for (const tool of ['cwebp', 'img2webp']) execFileSync(tool, ['-version'], { stdio: 'ignore' });
const only = process.env.RICHVIEW_SHOWCASE_ONLY?.split(',').map(item => item.trim()).filter(Boolean);
const wanted = (name: string) => !only || only.includes(name);

const scratch = join(root, 'tmp');
mkdirSync(scratch, { recursive: true });
const folder = mkdtempSync(join(scratch, 'readme-showcase-'));
const written: string[] = [];
try {
  const browser = await launchBrowser(chromium, { headless: true }, { TimeoutError: errors.TimeoutError });
  try {
    if (wanted('charts')) await chartWall(browser);
    if (wanted('explore')) await exploreLoop(browser);
    if (wanted('blocks')) await blockBento(browser);
    if (wanted('styles')) await styleTiles(browser);
    if (wanted('slides')) await slideGrid(browser);
    if (wanted('agent')) await agentTerminal(browser);
  } finally {
    await browser.close();
  }
  const sizes = written.map(file => [file, statSync(join(OUT, file)).size] as const);
  for (const [file, size] of sizes) console.log(`docs/readme/${file}: ${size} bytes`);
  if (!only) {
    const total = sizes.reduce((sum, [, size]) => sum + size, 0);
    assert.ok(total < ALL_LIMIT, `the showcase pictures come to ${total} bytes, over ${ALL_LIMIT}`);
    console.log(`${sizes.length} pictures, ${total} bytes together, ${version}`);
  }
} finally {
  if (!process.env.RICHVIEW_KEEP_SHOWCASE_FRAMES) rmSync(folder, { recursive: true, force: true });
  else console.log(`frames kept in ${folder}`);
}

// A report folder written from `files` (text) and `copies` (repository paths), rendered by the released CLI.
function render(name: string, files: Record<string, string>, copies: Record<string, string> = {}, args: string[] = []) {
  const into = join(folder, name);
  for (const [path, text] of Object.entries(files)) { mkdirSync(dirname(join(into, path)), { recursive: true }); writeFileSync(join(into, path), text); }
  for (const [path, from] of Object.entries(copies)) { mkdirSync(dirname(join(into, path)), { recursive: true }); cpSync(join(root, from), join(into, path), { recursive: true }); }
  const entry = Object.keys(files).find(path => /\.(rmd|rslide)$/.test(path)) ?? 'report.rmd';
  const run = spawnSync(cli, ['generate', entry, ...args], { cwd: into, encoding: 'utf8' });
  assert.equal(run.status, 0, `${name}: ${run.stderr}`);
  return { url: pathToFileURL(join(into, 'Rendered', entry.replace(/\.(rmd|rslide)$/, '.html'))).href, into };
}

// A gallery report or example folder of this repository, rendered as it is or in another style.
function renderFolder(name: string, from: string, args: string[] = []) {
  return render(name, { 'report.rmd': readFileSync(join(root, from, 'report.rmd'), 'utf8') }, { '.': from }, args);
}

// The first chart block of a chart gallery page, as its own report.
function chartBlock(type: string) {
  const source = readFileSync(join(root, `docs/public/charts/${type}.md`), 'utf8').split('\n');
  const start = source.indexOf('```chart');
  const end = source.indexOf('```', start + 1);
  assert.ok(start >= 0 && end > start, `docs/public/charts/${type}.md opens with a chart block`);
  return source.slice(start, end + 1).join('\n');
}

async function newPage(browser: Browser, options: BrowserContextOptions) {
  const context = await browser.newContext({ deviceScaleFactor: STILL.scale, reducedMotion: 'reduce', ...options });
  return context.newPage();
}

// A rendered report, opened and settled: fonts loaded, every chart scrolled past so it draws.
async function openReport(page: Page, url: string) {
  await page.goto(url, { waitUntil: 'load' });
  await page.evaluate(() => document.fonts.ready);
  const height = await page.evaluate(() => document.documentElement.scrollHeight);
  for (let y = 0; y < height; y += 600) { await page.evaluate(top => window.scrollTo(0, top), y); await page.waitForTimeout(120); }
  await page.evaluate(() => window.scrollTo(0, 0));
  await page.waitForTimeout(600);
}

// The report page's own background colour, so a crop sits on its page.
function pageColour(page: Page) {
  return page.evaluate(() => [document.querySelector('.rv-report'), document.body, document.documentElement]
    .map(item => item && getComputedStyle(item).backgroundColor).find(colour => colour && colour !== 'rgba(0, 0, 0, 0)') ?? '#fff');
}

// A chart's figure from its title to the bottom of its drawing, leaving out the source note under it.
async function shootChart(page: Page, file: string) {
  const figure = page.locator('figure').first();
  await figure.scrollIntoViewIfNeeded();
  await page.waitForTimeout(500);
  const clip = await figure.evaluate(item => {
    const box = item.getBoundingClientRect();
    const drawn = [...item.querySelectorAll('canvas, svg')].map(found => found.getBoundingClientRect()).filter(rect => rect.height > 60);
    const bottom = drawn.length ? Math.max(...drawn.map(rect => rect.bottom)) + 2 : box.bottom;
    const left = Math.max(0, box.left - 4), right = Math.min(window.innerWidth, box.right + 4);
    return { x: left, y: box.top - 2, width: right - left, height: bottom - box.top + 2 };
  });
  const path = join(folder, file);
  await page.screenshot({ path, clip });
  return pathToFileURL(path).href;
}

// The stage every still is drawn on: the hero's dark ground and type, COLUMN wide.
function stage(body: string, css: string, width = COLUMN) {
  return `<!doctype html><html><head><meta charset="utf-8"><style>
${stageFonts()}
html, body { margin: 0; background: transparent; }
.stage { position: relative; width: ${width}px; box-sizing: border-box; border-radius: 18px; overflow: hidden;
  background: radial-gradient(120% 90% at 30% 0%, #1b2130 0%, #0e1117 55%, #0a0c11 100%); font-family: Geist, sans-serif; color: #d7dbe4; }
.cap { font: 12px/1 'Geist Mono', monospace; color: #8b93a5; letter-spacing: 0.01em; }
.cap .key { color: #8fb4ff; }
${WINDOW_CSS}
${css}
</style></head><body><div class="stage">${body}</div></body></html>`;
}

// Draw a stage page and write it as a WebP still.
async function still(browser: Browser, html: string, file: string) {
  const path = join(folder, file.replace(/\.webp$/, '.html'));
  writeFileSync(path, html);
  const page = await newPage(browser, { viewport: { width: COLUMN, height: 400 }, colorScheme: 'dark' });
  await page.goto(pathToFileURL(path).href, { waitUntil: 'load' });
  await page.evaluate(() => document.fonts.ready);
  await page.evaluate(() => Promise.all([...document.images].map(image => image.decode())));
  const png = path.replace(/\.html$/, '.png');
  await page.locator('.stage').screenshot({ path: png, omitBackground: true });
  await page.context().close();
  encodeStill(png, file);
}

function encodeStill(png: string, file: string, quality = STILL.quality) {
  const webp = join(folder, file);
  execFileSync('cwebp', ['-quiet', '-q', String(quality), '-m', '6', '-sharp_yuv', png, '-o', webp]);
  keep(webp, file);
}

function keep(webp: string, file: string) {
  const size = statSync(webp).size;
  assert.ok(size < PICTURE_LIMIT, `${file} is ${size} bytes, over ${PICTURE_LIMIT}`);
  renameSync(webp, join(OUT, file));
  written.push(file);
}

// The wall of chart types: each gallery example in Sleek, its figure on a tile named by its type.
async function chartWall(browser: Browser) {
  const page = await newPage(browser, { viewport: { width: 640, height: 900 }, colorScheme: 'dark' });
  const tiles: string[] = [];
  let ground = '';
  for (const type of WALL) {
    const { url } = render(`chart-${type}`, { 'report.rmd': `---\ntitle: ${type}\nstyles: [sleek]\n---\n\n${chartBlock(type)}\n` });
    await openReport(page, url);
    ground ||= await pageColour(page);
    const image = await shootChart(page, `chart-${type}.png`);
    tiles.push(`<div class="tile"><div class="crop"><img src="${image}"></div><div class="cap"><span class="key">type:</span> ${type}</div></div>`);
  }
  await page.context().close();
  await still(browser, stage(`<div class="wall">${tiles.join('')}</div>`, `
.wall { display: grid; grid-template-columns: repeat(4, 1fr); gap: 12px; padding: 16px; }
.tile { border-radius: 10px; overflow: hidden; background: ${ground}; box-shadow: 0 0 0 1px rgb(255 255 255 / 0.08); }
.crop { height: 156px; padding: 6px 6px 0; display: flex; justify-content: center; align-items: center; }
.crop img { max-width: 100%; max-height: 100%; display: block; }
.tile .cap { padding: 8px 11px 9px; font-size: 11px; color: #6b7386; }`), 'charts.webp');
}

// The reader's loop: the docs' CO₂ example read with the pointer, zoomed to a few years, read again and returned.
async function exploreLoop(browser: Browser) {
  const FPS = 25;
  const SIZE = { height: 560, scale: 1.25 }; // the hero's density
  const LAYOUT = 760; // the report's layout width; its chart is drawn at the report's column width
  const T = {
    enter: [0.5, 1.1], read: [1.1, 2.5], // the pointer comes in and reads back along the record
    press: 2.9, drag: [2.9, 3.6], release: 3.75, // a drag across the last few years, then the zoom eases in
    zoomRead: [4.9, 6.4], // reading the seasonal cycle month by month
    reset: 6.9, leave: [7.4, 8.4], // a double-click returns to the whole record; the pointer goes back where it began
    end: 9,
  };
  const CAPTIONS: [number, string][] = [[0, 'Point at any month'], [2.7, 'Drag to zoom'], [4.7, 'Read the seasons'], [6.7, 'Double-click to return'], [8.0, 'Point at any month']];
  const csv = readFileSync(join(root, 'benchmarks/fixtures/time-series/co2-mauna-loa-monthly.csv'), 'utf8').split('\n').filter(line => !line.startsWith('#')).join('\n');
  const { url } = render('co2', { 'report.rmd': readFileSync(join(root, 'docs/public/examples/co2-mauna-loa-monthly/report.rmd'), 'utf8'), 'data.csv': csv });

  // Measure the report at its layout width to size the window around its chart.
  const probe = await newPage(browser, { viewport: { width: LAYOUT, height: 900 }, deviceScaleFactor: 1, reducedMotion: 'no-preference' });
  await openReport(probe, url);
  const shape = await probe.evaluate(() => {
    const figure = document.querySelector('figure')!.getBoundingClientRect();
    const canvas = document.querySelector('figure canvas')!.getBoundingClientRect();
    const bar = document.querySelector('.rv-report__bar')?.getBoundingClientRect().height ?? 0;
    const ground = [document.querySelector('.rv-report'), document.body, document.documentElement].map(item => item && getComputedStyle(item).backgroundColor).find(colour => colour && colour !== 'rgba(0, 0, 0, 0)') ?? '#fff';
    return { top: figure.top + window.scrollY, height: canvas.bottom - figure.top, left: figure.left, width: figure.width, bar, ground };
  });
  await probe.context().close();
  const BAR = 32;
  const pane = SIZE.height - 2 * 20 - BAR;
  const scale = (pane - 6) / (shape.height + shape.bar + 18);
  const windowWidth = Math.round((shape.width + 2 * 28) * scale);
  const width = windowWidth + 2 * 24; // the stage hugs the window, so GitHub's column shows the report near its own size

  const path = join(folder, 'explore.html');
  writeFileSync(path, stage(`<div class="window report"><div class="bar"><b>report.html</b><span>CO₂ rises through the seasonal cycle</span><span class="tag" id="caption"></span></div>
  <div class="pane"><iframe src="${url}"></iframe></div></div><svg id="pointer" width="20" height="24" viewBox="0 0 20 24"><path d="M2 1.5 L2 19 L6.6 14.8 L9.6 21.6 L12.6 20.3 L9.7 13.6 L16 13.4 Z" fill="#0b0d12" stroke="#fff" stroke-width="1.6" stroke-linejoin="round"/></svg>`, `
.stage { height: ${SIZE.height}px; }
.window { top: 20px; bottom: 20px; left: 24px; width: ${windowWidth}px; display: flex; flex-direction: column; --bar: ${BAR}px; }
.bar .tag { color: #c8d3f5; font-weight: 500; }
.pane { flex: 1; overflow: hidden; position: relative; }
.pane::after { content: ''; position: absolute; left: 0; right: 0; bottom: 0; height: 26px; background: linear-gradient(to bottom, transparent, ${shape.ground}); pointer-events: none; }
.pane iframe { position: absolute; left: ${-(shape.left - 28) * scale}px; top: 0; width: ${LAYOUT}px; height: ${pane / scale}px; transform: scale(${scale}); transform-origin: 0 0; }
#pointer { position: absolute; left: 0; top: 0; pointer-events: none; filter: drop-shadow(0 1px 2px rgb(0 0 0 / 0.5)); }`, width));

  const context = await browser.newContext({ viewport: { width, height: SIZE.height }, deviceScaleFactor: SIZE.scale, colorScheme: 'dark', reducedMotion: 'no-preference' });
  const page = await context.newPage();
  await page.clock.install();
  await page.goto(pathToFileURL(path).href, { waitUntil: 'load' });
  await page.evaluate(() => document.fonts.ready);
  const frame = page.frames().find(item => item.url() === url)!;
  await frame.waitForSelector('canvas', { state: 'attached' });
  await page.clock.runFor(2000);
  await frame.evaluate(top => window.scrollTo(0, top), shape.top - shape.bar - 10);
  await page.clock.runFor(3000);

  // Stage coordinates of a point on the plot, as fractions of the chart's canvas.
  const paneBox = (await page.locator('.pane').boundingBox())!;
  const plot = await frame.evaluate(() => { const r = document.querySelector('figure canvas')!.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; });
  const at = (fx: number, fy: number) => ({ x: paneBox.x + (plot.x + plot.width * fx) * scale, y: paneBox.y + (plot.y + plot.height * fy) * scale });
  const rest = at(0.9, 1.035); // just under the plot, where the pointer reads nothing
  const paths: Record<string, [{ x: number; y: number }, { x: number; y: number }]> = {
    enter: [rest, at(0.45, 0.62)], read: [at(0.45, 0.62), at(0.86, 0.4)],
    drag: [at(0.86, 0.5), at(0.965, 0.5)], zoomRead: [at(0.18, 0.4), at(0.62, 0.4)], leave: [at(0.5, 0.4), rest],
  };
  const lerp = (from: { x: number; y: number }, to: { x: number; y: number }, t: number) => ({ x: from.x + (to.x - from.x) * t, y: from.y + (to.y - from.y) * t });
  const progress = (time: number, [from, to]: number[]) => ease(Math.min(1, Math.max(0, (time - from) / (to - from))));

  const frames = join(folder, 'explore-frames');
  mkdirSync(frames);
  const total = Math.round(T.end * FPS);
  let pressed = false, zoomed = false, reset = false;
  let pointer = rest;
  for (let index = 0; index < total; index++) {
    const time = index / FPS;
    if (time >= T.enter[0] && time < T.read[0]) pointer = lerp(...paths.enter, progress(time, T.enter));
    else if (time >= T.read[0] && time <= T.read[1] + 0.04) pointer = lerp(...paths.read, progress(time, T.read));
    else if (time >= T.drag[0] - 0.4 && time < T.drag[0]) pointer = lerp(paths.read[1], paths.drag[0], progress(time, [T.drag[0] - 0.4, T.drag[0]]));
    else if (time >= T.drag[0] && time <= T.drag[1] + 0.04) pointer = lerp(...paths.drag, progress(time, T.drag));
    else if (time >= T.zoomRead[0] - 0.5 && time < T.zoomRead[0]) pointer = lerp(paths.drag[1], paths.zoomRead[0], progress(time, [T.zoomRead[0] - 0.5, T.zoomRead[0]]));
    else if (time >= T.zoomRead[0] && time <= T.zoomRead[1] + 0.04) pointer = lerp(...paths.zoomRead, progress(time, T.zoomRead));
    else if (time > T.zoomRead[1] && time < T.reset) pointer = lerp(paths.zoomRead[1], paths.leave[0], progress(time, [T.zoomRead[1] + 0.1, T.reset - 0.1]));
    else if (time >= T.leave[0]) pointer = lerp(...paths.leave, progress(time, T.leave));
    await page.mouse.move(pointer.x, pointer.y);
    if (!pressed && time >= T.press) { await page.mouse.down(); pressed = true; }
    if (!zoomed && time >= T.release) { await page.mouse.up(); zoomed = true; }
    if (!reset && time >= T.reset) { await page.mouse.dblclick(pointer.x, pointer.y); reset = true; }
    const caption = CAPTIONS.filter(([from]) => time >= from).at(-1)![1];
    await page.evaluate(([x, y, text]) => {
      document.getElementById('pointer')!.style.transform = `translate(${x - 2}px, ${y - 1.5}px)`;
      document.getElementById('caption')!.textContent = text as string;
    }, [pointer.x, pointer.y, caption] as const);
    await page.screenshot({ path: join(frames, `f${String(index).padStart(4, '0')}.png`), omitBackground: true });
    await page.clock.runFor(1000 / FPS);
  }
  await context.close();
  const names = Array.from({ length: total }, (_, index) => join(frames, `f${String(index).padStart(4, '0')}.png`));
  const loop = join(folder, 'explore.webp');
  // Quality 90: below it the encoder treats faint changes as unchanged, and the zoom leaves ghosts of the old line.
  execFileSync('img2webp', ['-loop', '0', '-lossy', '-q', '90', '-m', '6', '-d', String(Math.round(1000 / FPS)), ...names, '-o', loop], { stdio: ['ignore', 'ignore', 'inherit'] });
  keep(loop, 'explore.webp');
  const still = join(folder, 'explore-still.webp');
  execFileSync('cwebp', ['-quiet', '-q', '84', '-m', '6', names[Math.round(5.6 * FPS)], '-o', still]);
  keep(still, 'explore-still.webp');
  if (!process.env.RICHVIEW_KEEP_SHOWCASE_FRAMES) rmSync(frames, { recursive: true, force: true });
}

// The blocks around the charts, each cropped from a real report in Air at a phone's width and named by its tag.
async function blockBento(browser: Browser) {
  const page = await newPage(browser, { viewport: { width: 380, height: 900 }, colorScheme: 'light' });
  const warmer = renderFolder('air-we-changed', 'docs/public/gallery/air-we-changed');
  const elements = renderFolder('elements', 'examples/elements', ['--style', 'air']);
  const crops: Record<string, string> = {};
  await openReport(page, warmer.url);
  const ground = await pageColour(page);
  crops.metric = await crop(page, '.rv-metric', 'block-metric.png');
  crops.table = await crop(page, '.rv-table:has-text("warmest year first")', 'block-table.png');
  crops.callout = await crop(page, '.rv-callout', 'block-callout.png', 1);
  await openReport(page, elements.url);
  crops.sketch = await crop(page, '.rv-sketch', 'block-sketch.png', 1);
  crops.image = await crop(page, '.rv-image', 'block-image.png', 1);
  await page.context().close();
  const card = (tag: string) => `<div class="card"><div class="cap"><span class="fence">\`\`\`</span>${tag}</div><img src="${crops[tag]}"></div>`;
  await still(browser, stage(`<div class="bento"><div class="col">${card('metric')}${card('callout')}</div><div class="col">${card('table')}</div><div class="col">${card('sketch')}${card('image')}</div></div>`, `
.bento { display: grid; grid-template-columns: 1fr 1.08fr 1fr; gap: 12px; padding: 16px; align-items: start; }
.col { display: flex; flex-direction: column; gap: 12px; }
.card { border-radius: 10px; overflow: hidden; background: ${ground}; box-shadow: 0 0 0 1px rgb(255 255 255 / 0.1); }
.card .cap { padding: 9px 12px; background: #141821; border-bottom: 1px solid rgb(255 255 255 / 0.07); color: #e6e9ef; }
.card .cap .fence { color: #6b7386; }
.card img { width: 100%; display: block; padding-bottom: 12px; }`), 'blocks.webp');
}

// The first `count` elements matching `selector` (all of them by default), shot together with a margin of their
// page around them, centred in the window so the report's sticky bar stays clear of them.
async function crop(page: Page, selector: string, file: string, count = Infinity) {
  const found = page.locator(selector);
  assert.ok(await found.count() > 0, `the report has ${selector}`);
  await found.first().evaluate(item => item.scrollIntoView({ block: 'center' }));
  await page.waitForTimeout(500);
  const clip = await found.evaluateAll((items, take) => {
    const rects = items.slice(0, take).map(item => item.getBoundingClientRect());
    const top = Math.min(...rects.map(rect => rect.top)) - 12, bottom = Math.max(...rects.map(rect => rect.bottom));
    const left = Math.max(0, Math.min(...rects.map(rect => rect.left)) - 14), right = Math.min(window.innerWidth, Math.max(...rects.map(rect => rect.right)) + 14);
    const bar = document.querySelector('.rv-report__bar')?.getBoundingClientRect().bottom ?? 0;
    if (top < bar) window.scrollBy(0, top - bar - 8);
    return { left, right, height: bottom - top, top: Math.max(top, bar + 8) };
  }, count);
  await page.waitForTimeout(300);
  const path = join(folder, file);
  await page.screenshot({ path, clip: { x: clip.left, y: clip.top, width: clip.right - clip.left, height: clip.height } });
  return pathToFileURL(path).href;
}

// The README's Longer lives report, without its photo, in each main style and in an invented company's brand.
async function styleTiles(browser: Browser) {
  const source = readFileSync(join(root, 'assets/landing/anchor/report.rmd'), 'utf8').replace(/^title_image:\n(?: {2}.*\n)+/m, '');
  assert.ok(!source.includes('title_image'), 'the report keeps no title photo');
  const tiles: [string, string, Record<string, string>][] = STYLES.map(style => [style, style, {}]);
  tiles.push(['brand', 'air, company.rstyle.yaml', {
    'company.rstyle.yaml': 'assets/landing/brand/company.rstyle.yaml', 'brand/logo.png': 'assets/landing/brand/logo.png',
    'brand/fraunces-600.woff2': 'assets/showcase/fonts/fraunces-latin-wght-normal.woff2',
  }]);
  for (const [name, styles, extra] of tiles) {
    const { url } = render(`style-${name}`, { 'report.rmd': source.replace(/^styles: .*$/m, `styles: [${styles}]`) }, { data: 'assets/landing/anchor/data', ...extra });
    const page = await newPage(browser, { viewport: { width: TILE.width, height: TILE.height - TILE.label }, deviceScaleFactor: TILE.scale, colorScheme: 'light' });
    await openReport(page, url);
    const ground = await pageColour(page);
    const ink = await page.evaluate(() => getComputedStyle(document.querySelector('.rv-report__lede') ?? document.body).color);
    const crop = join(folder, `style-${name}-crop.png`);
    await page.screenshot({ path: crop });
    await page.context().close();
    const label = name === 'brand' ? 'your brand' : name;
    const html = `<!doctype html><html><head><meta charset="utf-8"><style>${stageFonts()}
html, body { margin: 0; } .stage { position: relative; width: ${TILE.width}px; background: ${ground}; }
.stage::after { content: ''; position: absolute; inset: 0; box-shadow: inset 0 0 0 1px rgb(128 128 128 / 0.3); } /* an edge on GitHub's light and dark pages alike */
img { display: block; width: ${TILE.width}px; }
.fade { height: 44px; margin-top: -44px; position: relative; background: linear-gradient(to bottom, transparent, ${ground} 85%); }
.label { height: ${TILE.label}px; display: flex; align-items: center; justify-content: center; font: 19px 'Geist Mono', monospace; color: ${ink}; opacity: 0.72; }
</style></head><body><div class="stage"><img src="${pathToFileURL(crop).href}"><div class="fade"></div><div class="label">${escape(label)}</div></div></body></html>`;
    const path = join(folder, `style-${name}.html`);
    writeFileSync(path, html);
    const tile = await newPage(browser, { viewport: { width: TILE.width, height: TILE.height }, deviceScaleFactor: TILE.scale });
    await tile.goto(pathToFileURL(path).href, { waitUntil: 'load' });
    await tile.evaluate(() => document.fonts.ready);
    const png = path.replace(/\.html$/, '.png');
    await tile.locator('.stage').screenshot({ path: png });
    await tile.context().close();
    encodeStill(png, `style-${name}.webp`, 80);
  }
}

// Four slides of the gallery's deck, A warmer world's data as a talk.
async function slideGrid(browser: Browser) {
  const SLIDES = [1, 3, 4, 8];
  const deck = readFileSync(join(root, 'docs/public/gallery/warmest-years/deck.rslide'), 'utf8');
  const { url } = render('deck', { 'deck.rslide': deck }, { data: 'docs/public/gallery/warmest-years/data' });
  const shots: string[] = [];
  for (const slide of SLIDES) {
    const page = await newPage(browser, { viewport: { width: 960, height: 540 }, colorScheme: 'dark' });
    await page.goto(`${url}#slide=${slide}`, { waitUntil: 'load' });
    await page.evaluate(() => document.fonts.ready);
    await page.waitForTimeout(3200); // the round arrows show for the deck's first two seconds
    const path = join(folder, `slide-${slide}.png`);
    await page.screenshot({ path });
    await page.context().close();
    shots.push(`<div class="slide"><img src="${pathToFileURL(path).href}"></div>`);
  }
  await still(browser, stage(`<div class="slides">${shots.join('')}</div>`, `
.slides { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; padding: 16px; }
.slide { border-radius: 8px; overflow: hidden; box-shadow: 0 0 0 1px rgb(255 255 255 / 0.1); }
.slide img { width: 100%; display: block; }`), 'slides.webp');
}

// An agent's terminal: check finds the missing source note, the agent adds it, check passes and the report renders.
async function agentTerminal(browser: Browser) {
  const block = chartBlock('bar');
  const first = render('agent', { 'report.rmd': `---\ntitle: Waiting at the airport\nstyles: [sleek]\n---\n\n${block}\n` });
  // Each command runs in a shell with its two streams merged, so the lines come in the order a terminal shows them.
  const shell = (line: string) => spawnSync('/bin/sh', ['-c', `${line} 2>&1`], { cwd: first.into, encoding: 'utf8', env: { ...process.env, PATH: `${dirname(cli)}:${process.env.PATH}` } });
  const before = shell('richview check report.rmd');
  assert.match(before.stdout, /block\.source/, 'the report without a source note draws a block.source warning');
  const note = '*Source: Airport operations log, Friday 6 to 9 am.*';
  const append = `echo '${note}' >> report.rmd`;
  assert.equal(shell(append).status, 0, append);
  const after = shell('richview check report.rmd');
  assert.match(after.stdout, /clean/, 'the report with its source note checks clean');
  const rendered = shell('richview generate report.rmd');
  assert.equal(rendered.status, 0, rendered.stdout);
  const out = (text: string) => text.trim().split('\n').map(line => `<div class="out">${escape(line)}</div>`).join('');
  const command = (text: string) => `<div><span class="prompt">$</span> ${escape(text)}</div>`;
  const comment = (text: string) => `<div class="comment"># ${escape(text)}</div>`;
  const lines = [
    command('richview check report.rmd'), out(before.stdout),
    comment('the agent adds the source note under the chart'),
    command(append),
    command('richview check report.rmd'), out(after.stdout),
    command('richview generate report.rmd'), out(rendered.stdout.replace(`${first.into}/`, '')),
  ].join('');
  await still(browser, stage(`<div class="window term"><div class="bar"><b>Terminal</b><span>your agent, in the report folder</span></div><div class="lines">${lines}</div></div>`, `
.term { position: relative; margin: 16px; }
.lines { padding: 14px 18px 16px; background: #0d1016; font: 13px/1.7 'Geist Mono', monospace; color: #d7dbe4; white-space: pre-wrap; }
.prompt { color: #69d39a; } .out { color: #aeb5c4; } .comment { color: #6b7386; }`), 'agent.webp');
}
