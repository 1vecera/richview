// Capture the README's first picture, docs/readme/hero.webp, and its still for readers who turn motion off.
// Usage: RICHVIEW_CLI=<released richview> npm run capture:readme-hero, on a host with Playwright Chromium and
// img2webp. The released CLI renders two real reports from their sources in this repository: the landing
// anchor (a line chart sweeping in) and the families-and-lives gallery report (a bubble chart playing its years).
// A stage page shows each report's chart block beside the report, in an iframe. Playwright's fake clock steps
// one frame at a time, so every capture gives the same frames; the playback scene runs at PLAYBACK_PACE times
// the report's own speed so its sixty years fit the loop. Scenes change by a cut, and the loop cuts back to its
// first frame. The bubble chart is taller than it is wide, so its report pane is narrower and shows the report,
// laid out at PLAYBACK_REPORT.width, scaled down until the whole chart, legend included, is in frame. The stage's
// windows, fonts and report rendering are shared with the launch film (report-stage.ts).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium, errors } from 'playwright';
import { root } from './browser-harness.ts';
import { chartExcerpt, ease, escape, releasedCli, renderReport, reportFrame, stageFonts, WINDOW_CSS } from './report-stage.ts';
import { launchBrowser } from '../tools/rv-gate/lib/browser-launch.mts';

const FPS = 25;
const STAGE = { width: 1024, height: 512, scale: 1.25 }; // 1280×640 pixels, GitHub's 2:1 preview ratio
const PLAYBACK_PACE = 4;
const WINDOW = { inset: 26, top: 16, bar: 32, gap: 22 }; // stage pixels around and between the two windows
const PLAYBACK_REPORT = { width: 510, scale: 0.8 }; // wide enough that the chart's title and its buttons share a line
const HOVER_FROM = 0.8, HOVER_TO = 0.185; // fractions of the line chart's width
const OUT = join(root, 'docs/readme');

const { cli, version } = releasedCli();
execFileSync('img2webp', ['-version'], { stdio: 'ignore' });

// Each scene's source excerpt: the report's chart block, shown with the file's own line numbers.
// The block is the first chart block that holds `holds`.
type Scene = { name: string; folder: string; holds: RegExp; mark?: RegExp };
const scenes: Record<'line' | 'playback', Scene> = {
  line: { name: 'anchor', folder: 'assets/landing/anchor', holds: /type: line/ },
  playback: { name: 'families', folder: 'docs/public/gallery/families-and-lives', holds: /kind: playback/, mark: /kind: playback/ },
};

// Seconds on the loop's timeline.
const T = {
  typeEnd: 1.5, // the line chart's block is written, line by line
  commandStart: 1.6, commandEnd: 2.15, generated: 2.3,
  scrollStart: 2.45, scrollEnd: 3.15, // the report scrolls to the chart, which sweeps in as it arrives
  hoverStart: 3.4, hoverEnd: 3.95, // the pointer reads the chart back to the famine dip of 1960
  toPlayback: 4.55, // cut to the playback scene
  play: 4.95, // playback starts on 1960 and reaches 2020 about half a second before the loop ends
  end: 10,
};
const DURATION = T.end;
const COMMAND = 'richview generate report.rmd';

const scratch = join(root, 'tmp');
mkdirSync(scratch, { recursive: true });
const folder = mkdtempSync(join(scratch, 'readme-hero-'));
try {
  const reports: Record<string, string> = {};
  const excerpts: Record<string, string> = {};
  const generated: Record<string, string> = {};
  for (const scene of Object.values(scenes)) {
    const rendered = renderReport(cli, scene.folder, join(folder, scene.name));
    generated[scene.name] = rendered.generated;
    reports[scene.name] = rendered.url;
    excerpts[scene.name] = chartExcerpt(rendered.source, scene.holds, scene.folder, scene.mark);
  }
  const stage = join(folder, 'stage.html');
  writeFileSync(stage, stageHtml(reports, excerpts, generated));

  const frames = join(folder, 'frames');
  mkdirSync(frames);
  const browser = await launchBrowser(chromium, { headless: true }, { TimeoutError: errors.TimeoutError });
  try {
    const context = await browser.newContext({ viewport: { width: STAGE.width, height: STAGE.height }, deviceScaleFactor: STAGE.scale, colorScheme: 'dark', reducedMotion: 'no-preference' });
    const page = await context.newPage();
    await page.clock.install();
    await page.goto(pathToFileURL(stage).href, { waitUntil: 'load' });
    await page.evaluate(() => document.fonts.ready);
    const line = await reportFrame(page, reports.anchor);
    const playback = await reportFrame(page, reports.families);
    await page.clock.runFor(3000);

    // The playback report waits on its chart, scrolled into view, with the playhead back on the first year.
    const chart = await playback.evaluate(() => {
      const canvas = [...document.querySelectorAll('canvas')].find(item => item.getBoundingClientRect().height > 300)!;
      return canvas.closest('figure')!.getBoundingClientRect().top + window.scrollY;
    });
    await playback.evaluate(top => window.scrollTo(0, top - 14), chart);
    await page.clock.runFor(1500);
    const overflow = await playback.evaluate(() => {
      const canvas = [...document.querySelectorAll('canvas')].find(item => item.getBoundingClientRect().height > 300)!;
      return canvas.closest('figure')!.getBoundingClientRect().bottom - window.innerHeight;
    });
    assert.ok(overflow <= 0, `the bubble chart ends ${overflow} px below its report pane`);
    await playback.getByRole('slider').first().focus();
    await page.keyboard.press('Home');
    await playback.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await page.clock.runFor(1500);
    const opening = await line.evaluate(() => Math.max(0, document.querySelector('h1')!.getBoundingClientRect().top + window.scrollY - 250));
    await line.evaluate(y => window.scrollTo(0, y), opening);
    await page.clock.runFor(1500);
    const target = await line.evaluate(() => {
      const figure = document.querySelector('canvas')!.closest('figure')!;
      return figure.getBoundingClientRect().top + window.scrollY - 14;
    });

    // The pointer's path across the line chart, in stage coordinates: from late years back to 1960.
    const box = (await page.locator('#line iframe').boundingBox())!;
    const plot = () => line.evaluate(() => { const r = document.querySelector('canvas')!.getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; });
    let canvas: Awaited<ReturnType<typeof plot>> | undefined;

    const total = Math.round(DURATION * FPS);
    const step = 1000 / FPS;
    for (let index = 0; index < total; index++) {
      const time = index / FPS;
      await page.evaluate(([t, timeline, command]) => (window as unknown as { show: (t: number, timeline: unknown, command: string) => void }).show(t, timeline, command), [time, T, COMMAND] as const);
      if (time >= T.scrollStart && time <= T.scrollEnd + step / 1000) {
        const progress = Math.min(1, (time - T.scrollStart) / (T.scrollEnd - T.scrollStart));
        await line.evaluate(y => window.scrollTo(0, y), Math.round(opening + (target - opening) * ease(progress)));
      }
      if (time >= T.hoverStart && time <= T.hoverEnd + step / 1000) {
        canvas ??= await plot(); // measured once the report has scrolled to the chart
        const progress = ease(Math.min(1, (time - T.hoverStart) / (T.hoverEnd - T.hoverStart)));
        await page.mouse.move(box.x + canvas.x + canvas.width * (HOVER_FROM + (HOVER_TO - HOVER_FROM) * progress), box.y + canvas.y + canvas.height * 0.6);
      }
      if (Math.abs(time - T.toPlayback) < step / 2000) await page.mouse.move(2, 2);
      if (Math.abs(time - T.play) < step / 2000) {
        await playback.getByRole('button', { name: /^play/i }).first().click();
        await page.mouse.move(2, 2);
        await playback.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
      }
      const file = join(frames, `f${String(index).padStart(4, '0')}.png`);
      await page.screenshot({ path: file, omitBackground: true });
      await page.clock.runFor(time >= T.play ? step * PLAYBACK_PACE : step);
    }
  } finally {
    await browser.close();
  }

  // Encode: lossy frames, one duration each, looping forever. The still is the line chart drawn in.
  const names = Array.from({ length: Math.round(DURATION * FPS) }, (_, index) => join(frames, `f${String(index).padStart(4, '0')}.png`));
  const loop = join(folder, 'hero.webp');
  execFileSync('img2webp', ['-loop', '0', '-lossy', '-q', '72', '-m', '6', '-d', String(Math.round(1000 / FPS)), ...names, '-o', loop], { stdio: ['ignore', 'ignore', 'inherit'] });
  const still = join(folder, 'hero-still.webp');
  execFileSync('cwebp', ['-quiet', '-q', '86', '-m', '6', names[Math.round((T.toPlayback - 0.1) * FPS)], '-o', still]);
  assert.ok(statSync(loop).size < 2_000_000, `hero.webp is ${statSync(loop).size} bytes, over 2 MB`);
  renameSync(loop, join(OUT, 'hero.webp'));
  renameSync(still, join(OUT, 'hero-still.webp'));
  console.log(`docs/readme/hero.webp: ${names.length} frames at ${FPS} fps, ${statSync(join(OUT, 'hero.webp')).size} bytes, ${version}`);
} finally {
  if (!process.env.RICHVIEW_KEEP_HERO_FRAMES) rmSync(folder, { recursive: true, force: true });
  else console.log(`frames kept in ${folder}`);
}

function stageHtml(reports: Record<string, string>, excerpts: Record<string, string>, generated: Record<string, string>) {
  const pane = Math.round(PLAYBACK_REPORT.width * PLAYBACK_REPORT.scale);
  const paneHeight = STAGE.height - 2 * WINDOW.top - WINDOW.bar;
  return `<!doctype html><html><head><meta charset="utf-8"><style>
${stageFonts()}
html, body { margin: 0; background: transparent; }
.stage { position: relative; width: ${STAGE.width}px; height: ${STAGE.height}px; border-radius: 18px; overflow: hidden;
  background: radial-gradient(120% 90% at 30% 0%, #1b2130 0%, #0e1117 55%, #0a0c11 100%); font-family: Geist, sans-serif; }
.scene { position: absolute; inset: 0; }
${WINDOW_CSS}
.window { top: ${WINDOW.top}px; bottom: ${WINDOW.top}px; --bar: ${WINDOW.bar}px; }
.editor { left: ${WINDOW.inset}px; width: 404px; display: flex; flex-direction: column; }
.report { left: ${WINDOW.inset + 404 + WINDOW.gap}px; right: ${WINDOW.inset}px; display: flex; flex-direction: column; background: #0b0d12; }
#playback .editor { width: ${STAGE.width - 2 * WINDOW.inset - WINDOW.gap - pane}px; }
#playback .report { left: auto; width: ${pane}px; }
#playback iframe { flex: none; width: ${PLAYBACK_REPORT.width}px; height: ${paneHeight / PLAYBACK_REPORT.scale}px; transform: scale(${PLAYBACK_REPORT.scale}); transform-origin: 0 0; }
</style></head><body><div class="stage">
<div class="scene" id="line">
  <div class="window editor"><div class="bar"><b>report.rmd</b><span>Longer lives</span><span class="tag">written by your agent</span></div>
    <div class="source" id="lines">${excerpts.anchor}</div>
    <div class="terminal"><div><span class="prompt">$</span> <span id="command"></span><span class="caret" id="caret"></span></div><div class="done" id="generated">&nbsp;</div></div></div>
  <div class="window report"><div class="bar"><b>report.html</b><span>rendered by RichView</span></div><iframe src="${reports.anchor}"></iframe></div>
</div>
<div class="scene" id="playback" style="opacity:0; pointer-events:none">
  <div class="window editor"><div class="bar"><b>report.rmd</b><span>Families and longer lives</span><span class="tag">written by your agent</span></div>
    <div class="source">${excerpts.families}</div>
    <div class="terminal"><div><span class="prompt">$</span> ${COMMAND}</div><div class="done">${escape(generated.families)}</div></div></div>
  <div class="window report"><div class="bar"><b>report.html</b><span>rendered by RichView</span></div><iframe src="${reports.families}"></iframe></div>
</div>
</div><script>
const lines = [...document.querySelectorAll('#lines .line')];
window.show = (t, T, command) => {
  const typed = Math.min(lines.length, 2 + Math.floor((lines.length - 2) * Math.max(0, t) / T.typeEnd));
  lines.forEach((line, index) => line.classList.toggle('hidden', index >= typed));
  const chars = Math.round(command.length * Math.min(1, Math.max(0, (t - T.commandStart) / (T.commandEnd - T.commandStart))));
  document.getElementById('command').textContent = command.slice(0, chars);
  document.getElementById('caret').style.visibility = t >= T.generated || (t > T.typeEnd && t < T.commandStart && Math.floor(t * 4) % 2) ? 'hidden' : 'visible';
  document.getElementById('generated').textContent = t >= T.generated ? ${JSON.stringify(generated.anchor)} : '\\u00a0';
  const cut = t >= T.toPlayback;
  document.getElementById('line').style.visibility = cut ? 'hidden' : 'visible';
  const playback = document.getElementById('playback');
  playback.style.opacity = cut ? 1 : 0;
  playback.style.pointerEvents = cut ? 'auto' : 'none';
};
</script></body></html>`;
}
