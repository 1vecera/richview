// Capture RichView's launch film: 46 seconds of the real product at 1920×1080, telling the story in the README's
// order. You ask your agent for a report; it writes the line chart's block of Longer lives; `richview generate`
// renders the report and the line sweeps in; the pointer reads the chart back to the famine of 1960; Families and
// longer lives plays its bubble chart from 1960 to 2020; the same report shows in the five main styles; the end
// card gives the headline, the install line and richview.ai.
// Usage: RICHVIEW_CLI=<released richview> npm run capture:launch-video [-- <out folder>], on a host with Playwright
// Chromium and ffmpeg with libx264. Writes launch-video.mp4 (H.264, at most 10 MB), poster.png (1920×1080) and
// social-preview.png (1280×640, under 1 MB) into the out folder, by default tmp/launch-video. With
// RICHVIEW_FILM_STILLS=<seconds,...> it writes only those frames, as PNGs, for checking a change quickly.
// Every report pixel is the given CLI's output, rendered from sources in this repository and shown in iframes of
// a stage page that draws the agent, the editor and the terminal (report-stage.ts, shared with the README
// picture). The stage is 1280×720 CSS pixels at 1.5×, so the film's text is the size a browser shows it at
// 1280 px. Playwright's fake clock steps one frame at a time and the reports' CSS transitions are held to it,
// so two captures give the same frames. The playback runs at PLAYBACK_PACE times the report's own speed.
import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { chromium, errors, type Frame, type Page } from 'playwright';
import { root } from './browser-harness.ts';
import { chartExcerpt, ease, escape, releasedCli, renderReport, reportFrame, stageFonts, WINDOW_CSS } from './report-stage.ts';
import { launchBrowser } from '../tools/rv-gate/lib/browser-launch.mts';

const FPS = Number(process.env.RICHVIEW_FILM_FPS ?? 60);
const STAGE = { width: 1280, height: 720, scale: 1.5 };
const BUDGET = 10_000_000; // bytes: GitHub's limit for a video attached on the free plan
const PLAYBACK_PACE = 2; // sixty years in nine seconds
const REPORT = { x: 556, y: 24, width: 700, height: 672 }; // the report window, the same from the third scene on
const EDITOR = { x: 56, centred: 340, y: 108, width: 600 }; // stands centred until the report opens beside it
const BAR = 34;
const PANE = REPORT.height - BAR;
const FAMILIES_WIDTH = 790; // the playback report's layout width; scaled to the window, its chart fills the pane's height
const STYLES = ['sleek', 'air', 'scientific', 'brutalist', 'hand-drawn'];
const PROMPT = 'Install RichView and run richview learn. Then make me a beautiful report from my data.';
const INSTALL = 'curl -fsSL https://github.com/1vecera/richview/releases/latest/download/install.sh | sh';

// Seconds on the film's timeline.
const T = {
  // The first frame, which a player shows before it plays, has the prompt half typed.
  promptStart: -0.9, promptEnd: 3.3, sent: 3.75, replies: [4.05, 4.45],
  toEditor: 5.0, writeStart: 5.5, writeEnd: 9.6, // the chart block is written, line by line
  commandStart: 10.4, commandEnd: 11.2, generated: 11.45,
  split: 11.7, splitEnd: 12.5, // the editor moves aside and the report opens
  scrollStart: 13.3, scrollEnd: 14.3, // the report scrolls to its chart, which sweeps in as it arrives
  pointerIn: 15.9, hoverStart: 16.4, hoverEnd: 19.4, // the pointer reads the chart back to 1960
  toPlayback: 21.6, aimStart: 22.3, aimEnd: 23.2, play: 23.45, leave: 24.4,
  toStyles: 34.4, styleEvery: 1.3,
  end: 41.3, duration: 46,
  wipe: 0.5,
};
const CAPTIONS: [number, string][] = [
  [-1, 'Ask your agent for a report.'],
  [T.toEditor, 'It writes plain text and data.'],
  [T.commandStart - 0.3, 'RichView renders the report.'],
  [T.pointerIn - 0.3, 'Point at any year to read it.'],
  [T.toPlayback, 'Press play. Sixty years move.'],
  [T.toStyles, 'One source, five styles.'],
  [T.end, ''],
];
const POSTER = 29; // seconds: the bubbles halfway through their sixty years
const CLOCK = Date.parse('2026-12-17T12:00:00Z'); // the reports' clock, the same in every capture
const layers = ['anchor', 'families', ...STYLES];
const reveals = [T.split, T.toPlayback, ...STYLES.map((_, index) => T.toStyles + index * T.styleEvery)];

const { cli, version } = releasedCli();
execFileSync('ffmpeg', ['-version'], { stdio: 'ignore' });
const out = resolve(process.argv[2] ?? join(root, 'tmp/launch-video'));
mkdirSync(out, { recursive: true });
const stills = process.env.RICHVIEW_FILM_STILLS?.split(',').map(Number);

const scratch = join(root, 'tmp');
mkdirSync(scratch, { recursive: true });
const folder = mkdtempSync(join(scratch, 'launch-video-'));
try {
  const anchor = renderReport(cli, 'assets/landing/anchor', join(folder, 'anchor'));
  const families = renderReport(cli, 'docs/public/gallery/families-and-lives', join(folder, 'families'));
  const styled = STYLES.map(style => renderReport(cli, 'assets/landing/anchor', join(folder, `anchor-${style}`), ['--style', style]));
  const urls = [anchor.url, families.url, ...styled.map(item => item.url)];
  const stage = join(folder, 'stage.html');
  writeFileSync(stage, stageHtml(urls, {
    anchor: chartExcerpt(anchor.source, /type: line/, 'assets/landing/anchor'),
    families: chartExcerpt(families.source, /kind: playback/, 'docs/public/gallery/families-and-lives', /kind: playback/),
    generated: anchor.generated,
    lockup: readFileSync(join(root, 'assets/brand/richview-lockup.svg'), 'utf8'),
  }));

  const browser = await launchBrowser(chromium, { headless: true }, { TimeoutError: errors.TimeoutError });
  try {
    const context = await browser.newContext({ viewport: { width: STAGE.width, height: STAGE.height }, deviceScaleFactor: STAGE.scale, colorScheme: 'dark', reducedMotion: 'no-preference' });
    // CSS transitions and animations run on the compositor's clock, not the page's; hold each one to the page's
    // fake clock, so a report's fades advance with the film's frames.
    await context.addInitScript(() => {
      (window as unknown as { holdMotion: () => void }).holdMotion = () => {
        const now = performance.now();
        for (const animation of document.getAnimations() as (Animation & { heldFrom?: number })[]) {
          if (animation.heldFrom === undefined) {
            animation.heldFrom = now - Number(animation.currentTime ?? 0);
            animation.pause();
          }
          const time = now - animation.heldFrom;
          if (time >= Number(animation.effect?.getComputedTiming().endTime ?? 0)) animation.finish();
          else animation.currentTime = time;
        }
      };
    });
    const page = await context.newPage();
    // Installed, Playwright's clock still follows real time; paused, it moves only when the capture steps it.
    await page.clock.install({ time: CLOCK });
    await page.clock.pauseAt(CLOCK + 1000);
    await page.goto(pathToFileURL(stage).href, { waitUntil: 'load' });
    await page.evaluate(() => document.fonts.ready);
    const frames: Frame[] = [];
    for (const url of urls) frames.push(await clocked(page, reportFrame(page, url)));
    const [line, playback, ...styleFrames] = frames;
    await page.clock.runFor(3000);

    // Every report but the first waits settled at the view its scene shows: the playback report on its chart,
    // with the playhead back on the first year, and each style on its title and chart.
    const figureTop = (frame: Frame, has: string) => frame.evaluate(selector => {
      const figure = [...document.querySelectorAll('figure')].find(item => item.querySelector(selector))!;
      return figure.getBoundingClientRect().top + window.scrollY;
    }, has);
    await playback.evaluate(top => window.scrollTo(0, top - 14), await figureTop(playback, '[class*=control-button--play]'));
    for (const frame of styleFrames) await frame.evaluate(() => window.scrollTo(0, document.querySelector('h1')!.getBoundingClientRect().top + window.scrollY - 22));
    await settle(page, [playback, ...styleFrames]);
    const overflow = await playback.evaluate(() => {
      const figure = [...document.querySelectorAll('figure')].find(item => item.querySelector('[class*=control-button--play]'))!;
      return figure.getBoundingClientRect().bottom - window.innerHeight;
    });
    assert.ok(overflow <= 0, `the bubble chart ends ${overflow} px below its report pane`);
    await playback.getByRole('slider').first().focus();
    await page.keyboard.press('Home');
    await playback.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
    await page.clock.runFor(1500);

    // The line report opens on its title; it scrolls to its chart in the film.
    const opening = await line.evaluate(() => Math.max(0, document.querySelector('h1')!.getBoundingClientRect().top + window.scrollY - 400));
    await line.evaluate(y => window.scrollTo(0, y), opening);
    await page.clock.runFor(1500);
    const target = (await figureTop(line, 'canvas')) - 18;
    const chart = await clocked(page, line.evaluate(async () => {
      const [first] = await (window as unknown as { __richview: { charts: () => Promise<{ geometry: { panels: { plot: { y: number; h: number }; x: { domain: number[]; range: number[] } }[] } }[]> } }).__richview.charts();
      const canvas = document.querySelector('canvas')!.getBoundingClientRect();
      const panel = first.geometry.panels[0];
      return { left: canvas.x, top: canvas.top + window.scrollY, plot: panel.plot, domain: panel.x.domain, range: panel.x.range };
    }));

    // Where the pointer goes, in stage pixels: across the line chart, scrolled to its chart, from a late year back
    // to 1960 at a height where the readout stays clear of the lines it reads; then to the playback's Play button.
    const lineBox = (await page.locator('#layer-anchor iframe').boundingBox())!;
    const yearX = (year: number) => lineBox.x + chart.left + chart.range[0] + (year - chart.domain[0]) / (chart.domain[1] - chart.domain[0]) * (chart.range[1] - chart.range[0]);
    const readingY = lineBox.y + chart.top - target + chart.plot.y + chart.plot.h * 0.62;
    const reading = { from: { x: yearX(2012), y: readingY }, to: { x: yearX(1960), y: readingY } };
    const playbackBox = (await page.locator('#layer-families iframe').boundingBox())!;
    const scale = REPORT.width / FAMILIES_WIDTH;
    const playButton = await playback.evaluate(() => {
      const rect = document.querySelector('[class*=control-button--play]')!.getBoundingClientRect();
      return { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 };
    });
    const play = { x: playbackBox.x + playButton.x * scale, y: playbackBox.y + playButton.y * scale };

    const total = Math.round(T.duration * FPS);
    const step = 1000 / FPS;
    const at = (time: number, event: number) => time <= event && event < time + 1 / FPS;
    const encoder = stills ? undefined : startEncoder(join(folder, 'master.mkv'));
    let posterFrame: Buffer | undefined;
    for (let index = 0; index < total; index++) {
      const time = index / FPS;
      const pointer = pointerAt(time, reading, play);
      await page.evaluate(([t, p]) => (window as unknown as { show: (t: number, p: Pointer) => void }).show(t, p), [time, pointer] as const);
      if (time >= T.scrollStart && time <= T.scrollEnd + step / 1000) {
        const progress = Math.min(1, (time - T.scrollStart) / (T.scrollEnd - T.scrollStart));
        await line.evaluate(y => window.scrollTo(0, y), Math.round(opening + (target - opening) * ease(progress)));
      }
      if (pointer.opacity > 0) await page.mouse.move(pointer.x, pointer.y);
      if (at(time, T.toPlayback) || at(time, T.leave + 0.5)) await page.mouse.move(8, STAGE.height - 8);
      if (at(time, T.play)) {
        await page.mouse.down();
        await page.mouse.up();
      }
      if (at(time, T.leave)) await playback.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
      for (const frame of frames) await frame.evaluate(() => (window as unknown as { holdMotion: () => void }).holdMotion());
      const wanted = stills ? stills.some(still => at(time, still)) : true;
      if (wanted) {
        const shot = await page.screenshot({ type: 'png' });
        if (stills) writeFileSync(join(out, `still-${time.toFixed(2)}.png`), shot);
        else await encoder!.write(shot);
        if (at(time, POSTER)) posterFrame = shot;
      }
      await page.clock.runFor(time >= T.play && time < T.toStyles ? step * PLAYBACK_PACE : step);
    }

    if (encoder) {
      await encoder.close();
      assert.ok(posterFrame, 'the poster frame was captured');
      writeFileSync(join(out, 'poster.png'), posterFrame);
      // The social preview, at GitHub's 1280×640: the headline beside the poster frame's report window.
      await page.setViewportSize({ width: 1280, height: 640 });
      const card = join(folder, 'card.html');
      writeFileSync(card, cardHtml(pathToFileURL(join(out, 'poster.png')).href, readFileSync(join(root, 'assets/brand/richview-lockup.svg'), 'utf8')));
      await page.goto(pathToFileURL(card).href, { waitUntil: 'load' });
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: join(out, 'social-preview.png'), scale: 'css' });
    }
  } finally {
    await browser.close();
  }

  if (!stills) {
    // H.264 for every player: the master encoded at the lowest constant quality that fits the budget.
    const film = join(out, 'launch-video.mp4');
    for (const crf of [18, 20, 22, 24, 26, 28]) {
      execFileSync('ffmpeg', ['-y', '-loglevel', 'error', '-i', join(folder, 'master.mkv'),
        '-vf', 'scale=out_color_matrix=bt709:out_range=tv:flags=lanczos+accurate_rnd+full_chroma_int,format=yuv420p',
        '-c:v', 'libx264', '-preset', 'veryslow', '-crf', String(crf), '-profile:v', 'high', '-tune', 'animation',
        '-colorspace', 'bt709', '-color_primaries', 'bt709', '-color_trc', 'bt709', '-color_range', 'tv',
        '-movflags', '+faststart', '-an', film]);
      if (statSync(film).size <= BUDGET) break;
    }
    assert.ok(statSync(film).size <= BUDGET, `launch-video.mp4 is ${statSync(film).size} bytes, over ${BUDGET}`);
    assert.ok(statSync(join(out, 'social-preview.png')).size < 1_000_000, 'social-preview.png is over 1 MB');
    console.log(`${film}: ${T.duration} s at ${FPS} fps, ${statSync(film).size} bytes, ${version}`);
  } else console.log(`${stills.length} stills in ${out}, ${version}`);
} finally {
  if (!process.env.RICHVIEW_KEEP_FILM_FRAMES) rmSync(folder, { recursive: true, force: true });
  else console.log(`scratch kept in ${folder}`);
}

type Point = { x: number; y: number };
type Pointer = Point & { opacity: number; press: number };

// Runs the fake clock until every chart of the given reports is mounted, painted and at rest.
async function settle(page: Page, reports: Frame[]) {
  await clocked(page, Promise.all(reports.map(frame => frame.evaluate(() => (window as unknown as { __richview: { settled: () => Promise<unknown> } }).__richview.settled()))));
}

// Awaits work in the stage's reports that waits on their frames, running the fake clock until it is done.
async function clocked<Result>(page: Page, work: Promise<Result>): Promise<Result> {
  let done = false;
  const finished = work.finally(() => { done = true; });
  for (let waited = 0; !done && waited < 600; waited++) {
    await page.clock.runFor(100);
    await new Promise(resolve => setTimeout(resolve, 20));
  }
  return finished;
}

// Where the drawn pointer is at a time, and how visible: it reads the line chart, then presses Play and leaves.
function pointerAt(time: number, reading: { from: Point; to: Point }, play: Point): Pointer {
  const ramp = (from: number, to: number) => Math.max(0, Math.min(1, (time - from) / (to - from)));
  const mix = (a: Point, b: Point, t: number) => ({ x: a.x + (b.x - a.x) * t, y: a.y + (b.y - a.y) * t });
  if (time >= T.pointerIn && time < T.toPlayback + T.wipe) {
    const place = mix(reading.from, reading.to, ease(ramp(T.hoverStart, T.hoverEnd)));
    return { ...place, opacity: ramp(T.pointerIn, T.pointerIn + 0.25) * (1 - ramp(T.toPlayback, T.toPlayback + 0.3)), press: 0 };
  }
  if (time >= T.aimStart - 0.25 && time < T.leave + 0.5) {
    const start = { x: play.x - 230, y: play.y - 44 }; // from the left, above the plot, so no bubble answers on the way
    const away = { x: play.x + 40, y: REPORT.y + BAR / 2 };
    const place = time < T.play + 0.2 ? mix(start, play, ease(ramp(T.aimStart, T.aimEnd))) : mix(play, away, ease(ramp(T.play + 0.2, T.leave)));
    const press = time >= T.play ? Math.max(0, 1 - (time - T.play) / 0.45) : 0;
    return { ...place, opacity: ramp(T.aimStart - 0.25, T.aimStart) * (1 - ramp(T.leave, T.leave + 0.3)), press };
  }
  return { x: 0, y: 0, opacity: 0, press: 0 };
}

type Encoder = { write: (frame: Buffer) => Promise<void>; close: () => Promise<void> };
// A lossless master from PNG frames on standard input; the MP4 is encoded from it.
function startEncoder(file: string): Encoder {
  const ffmpeg = spawn('ffmpeg', ['-y', '-loglevel', 'error', '-f', 'image2pipe', '-framerate', String(FPS), '-c:v', 'png', '-i', '-',
    '-c:v', 'libx264rgb', '-qp', '0', '-preset', 'ultrafast', file], { stdio: ['pipe', 'inherit', 'inherit'] });
  const exited = new Promise<number | null>(resolve => ffmpeg.on('close', resolve));
  return {
    write: frame => new Promise((resolve, reject) => ffmpeg.stdin.write(frame, error => error ? reject(error) : resolve())),
    close: async () => {
      ffmpeg.stdin.end();
      assert.equal(await exited, 0, 'ffmpeg wrote the master');
    },
  };
}

// The stage: captions, the agent's terminal, the two editors, the style list and the report window, whose layers
// are the reports, each revealed by a wipe. window.show(t, pointer) draws the frame at time t.
function stageHtml(urls: string[], parts: { anchor: string; families: string; generated: string; lockup: string }) {
  const scaled = REPORT.width / FAMILIES_WIDTH;
  const config = { T, CAPTIONS, PROMPT, STYLES, EDITOR, reveals, generated: parts.generated };
  return `<!doctype html><html><head><meta charset="utf-8"><style>
${stageFonts(true)}
html, body { margin: 0; background: #0a0c11; }
.stage { position: relative; width: ${STAGE.width}px; height: ${STAGE.height}px; overflow: hidden; font-family: Geist, sans-serif;
  background: radial-gradient(120% 95% at 28% 0%, #1b2130 0%, #0e1117 55%, #0a0c11 100%); --bar: ${BAR}px; --bar-text: 13px; --code: 15px; --gutter: 44px; --terminal: 72px; }
${WINDOW_CSS}
.window { display: flex; flex-direction: column; will-change: transform, opacity; }
.caption { position: absolute; left: 56px; top: 34px; margin: 0; font: 600 30px/1.2 'Bricolage Grotesque', Geist, sans-serif; letter-spacing: -0.02em; color: #f4f1ea; white-space: nowrap; }
.agent { left: 240px; width: 800px; }
.agent .body { flex: 1; padding: 22px 26px 26px; font: 18px/1.6 'Geist Mono', monospace; color: #d7dbe4; display: flex; flex-direction: column; justify-content: flex-end; gap: 12px; }
.agent .input { border: 1px solid rgb(255 255 255 / 0.14); border-radius: 10px; padding: 14px 18px 14px 42px; text-indent: -23px; min-height: 58px; box-sizing: border-box; background: rgb(255 255 255 / 0.025); }
.agent .input .mark, .agent .sent .mark { color: #69d39a; }
.agent .sent { color: #8b93a5; padding-left: 22px; text-indent: -22px; }
.agent .reply { display: flex; gap: 12px; align-items: baseline; color: #d7dbe4; }
.agent .reply::before { content: ''; flex: none; width: 8px; height: 8px; border-radius: 50%; background: #7aa2ff; transform: translateY(-1px); }
.agent .caret, .editor .caret { width: 9px; height: 19px; vertical-align: -4px; }
.editor { top: ${EDITOR.y}px; bottom: 24px; width: ${EDITOR.width}px; left: 0; }
.editor .source { padding: 14px 0; -webkit-mask-image: none; }
.editor .line .code { flex: 1; min-width: 0; white-space: pre-wrap; padding-left: 4ch; text-indent: -4ch; }
.editor .line.mark .code { padding-left: 6ch; text-indent: -6ch; }
.editor .terminal { padding: 12px 18px; }
.tabs { display: flex; gap: 18px; align-items: center; }
.tabs .off { color: #6b7386; }
.report { left: ${REPORT.x}px; top: ${REPORT.y}px; width: ${REPORT.width}px; height: ${REPORT.height}px; background: #0b0d12; }
.pane { position: relative; flex: 1; overflow: hidden; }
.layer { position: absolute; inset: 0; overflow: hidden; }
.layer iframe { width: ${REPORT.width}px; height: ${PANE}px; }
#layer-families iframe { width: ${FAMILIES_WIDTH}px; height: ${PANE / scaled}px; transform: scale(${scaled}); transform-origin: 0 0; }
.edge { position: absolute; top: 0; bottom: 0; width: 2px; margin-left: -1px; background: #7aa2ff; box-shadow: 0 0 18px 2px rgb(122 162 255 / 0.55); opacity: 0; z-index: 20; }
.styles { position: absolute; left: 56px; top: 112px; width: 476px; }
.styles ol { list-style: none; margin: 0; padding: 0; position: relative; }
.styles li { position: relative; padding-left: 26px; height: 58px; font: 600 36px/58px 'Bricolage Grotesque', Geist, sans-serif; letter-spacing: -0.02em; color: #3b4252; }
.styles .marker { position: absolute; left: 0; top: 17px; width: 4px; height: 24px; border-radius: 2px; background: #7aa2ff; }
.styles .terminal { margin-top: 38px; height: auto; border: 0; border-radius: 10px; background: #0d1016; box-shadow: 0 0 0 1px rgb(255 255 255 / 0.08); padding: 14px 18px; font-size: 14px; }
.cursor { position: absolute; left: 0; top: 0; width: 24px; height: 24px; z-index: 40; pointer-events: none; opacity: 0; }
.cursor svg { display: block; filter: drop-shadow(0 2px 4px rgb(0 0 0 / 0.45)); }
.press { position: absolute; left: -22px; top: -22px; width: 44px; height: 44px; border-radius: 50%; border: 2px solid #7aa2ff; opacity: 0; }
.end { position: absolute; inset: 0; z-index: 50; background: #1a6dac; color: #faf9f6; display: flex; flex-direction: column; align-items: center; justify-content: center; text-align: center; }
.end > * { opacity: 0; }
.end .lockup svg { display: block; width: 230px; height: auto; }
.end .lockup svg * { fill: #faf9f6; }
.end h1 { margin: 34px 0 0; font: 600 96px/1 'Bricolage Grotesque', Geist, sans-serif; letter-spacing: -0.04em; }
.end code { margin-top: 44px; padding: 15px 22px; border-radius: 12px; background: rgb(6 30 52 / 0.42); box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.14); font: 16px/1.4 'Geist Mono', monospace; color: #faf9f6; }
.end code span { color: #9cc7ea; }
.end .site { margin-top: 30px; font: 600 26px/1 Geist, sans-serif; letter-spacing: -0.01em; }
</style></head><body><div class="stage">
${CAPTIONS.map(([, text]) => `<p class="caption">${escape(text)}</p>`).join('')}
<div class="window agent" id="agent"><div class="bar"><b>Terminal</b><span>~/reports</span><span class="tag">your coding agent</span></div>
  <div class="body"><div class="sent" id="sent" style="display:none"><span class="mark">›</span> ${escape(PROMPT)}</div>
    <div class="reply" id="reply-0" style="display:none">Ran richview learn</div><div class="reply" id="reply-1" style="display:none">Writing report.rmd</div>
    <div class="input" id="input"><span class="mark">›</span> <span id="typed"></span><span class="caret" id="prompt-caret"></span></div></div></div>
<div class="window editor" id="editor"><div class="bar"><span class="tabs"><b>report.rmd</b><span class="off">data/life-expectancy-by-region.csv</span></span><span class="tag">written by your agent</span></div>
  <div class="source" id="lines">${parts.anchor}</div>
  <div class="terminal"><div><span class="prompt">$</span> <span id="command"></span><span class="caret" id="caret"></span></div><div class="done" id="generated">&nbsp;</div></div></div>
<div class="window editor" id="editor-families" style="left:${EDITOR.x}px"><div class="bar"><span class="tabs"><b>report.rmd</b><span class="off">data/families-and-lives.csv</span></span></div>
  <div class="source">${parts.families}</div>
  <div class="terminal"><div><span class="prompt">$</span> richview generate report.rmd</div><div class="done">${escape(parts.generated)}</div></div></div>
<div class="styles" id="styles"><ol>${STYLES.map(style => `<li>${style}</li>`).join('')}<span class="marker" id="marker"></span></ol>
  <div class="terminal"><div><span class="prompt">$</span> richview generate report.rmd --style <span id="style-name"></span></div><div class="done">${escape(parts.generated)}</div></div></div>
<div class="window report" id="report"><div class="bar"><b>report.html</b><span>rendered by RichView</span></div>
  <div class="pane">${urls.map((url, index) => `<div class="layer" id="layer-${layers[index]}" style="z-index:${index + 1}"><iframe src="${url}"></iframe></div>`).join('')}<div class="edge" id="edge"></div></div></div>
<div class="cursor" id="cursor"><span class="press" id="press"></span><svg width="24" height="24" viewBox="0 0 24 24"><path d="M5 2.5v17.2l4.6-4.4 3 6.6 3.1-1.4-3-6.5h6.3z" fill="#fff" stroke="#0a0c11" stroke-width="1.4" stroke-linejoin="round"/></svg></div>
<div class="end" id="end"><div class="lockup">${parts.lockup}</div><h1>Let your agent present.</h1>
  <code><span>$</span> ${escape(INSTALL)}</code><div class="site">richview.ai</div></div>
</div><script>(${stageScript.toString()})(${JSON.stringify(config)});</script></body></html>`;
}

// Draws the frame at time t; runs in the stage page, so it takes everything it needs as its argument.
function stageScript(config: { T: typeof T; CAPTIONS: [number, string][]; PROMPT: string; STYLES: string[]; EDITOR: typeof EDITOR; reveals: number[]; generated: string }) {
  const { T, CAPTIONS, PROMPT, STYLES, EDITOR, reveals } = config;
  const $ = (id: string) => document.getElementById(id) as HTMLElement;
  const clamp = (x: number) => Math.max(0, Math.min(1, x));
  const ramp = (t: number, from: number, to: number) => clamp((t - from) / (to - from));
  const out = (x: number) => 1 - (1 - x) ** 3;
  const inOut = (x: number) => x < 0.5 ? 4 * x * x * x : 1 - (-2 * x + 2) ** 3 / 2;
  const captions = [...document.querySelectorAll<HTMLElement>('.caption')];
  const lines = [...document.querySelectorAll<HTMLElement>('#lines .line')];
  const rows = [...document.querySelectorAll<HTMLElement>('.styles li')];
  const layers = [...document.querySelectorAll<HTMLElement>('.layer')];
  const ends = [...document.querySelectorAll<HTMLElement>('.end > *')];
  const tag = document.querySelector<HTMLElement>('#editor .tag')!;
  // The prompt is typed at a person's uneven pace: each character's share of the time varies a little.
  const weights = [...PROMPT].map((char, index) => (char === ' ' ? 1.25 : 1) * (0.7 + 0.6 * ((Math.sin(index * 12.9898) * 43758.5453) % 1 + 1) % 1));
  const sum = weights.reduce((a, b) => a + b, 0);
  const typedAt = weights.reduce<number[]>((times, weight) => [...times, (times.at(-1) ?? 0) + weight / sum], []);
  const blink = (t: number) => Math.floor(t * 2.2) % 2 === 0;

  (window as unknown as { show: (t: number, pointer: { x: number; y: number; opacity: number; press: number }) => void }).show = (t, pointer) => {
    // Captions: each fades up as its scene starts and fades out as the next begins.
    captions.forEach((caption, index) => {
      const start = CAPTIONS[index][0], next = CAPTIONS[index + 1]?.[0] ?? Infinity;
      const into = start < 0 ? 1 : out(ramp(t, start, start + 0.5));
      const opacity = into * (1 - ramp(t, next - 0.3, next));
      caption.style.opacity = String(opacity);
      caption.style.transform = `translateY(${(1 - into) * 10}px)`;
    });

    // 1. The agent's terminal: the prompt is typed and sent, and the agent answers.
    const agent = $('agent');
    const leaving = inOut(ramp(t, T.toEditor - 0.3, T.toEditor));
    agent.style.opacity = String(1 - leaving);
    agent.style.transform = `translateY(${-14 * leaving}px) scale(${1 - 0.02 * leaving})`;
    // The window holds the prompt alone, then grows as the conversation fills it, staying centred.
    const height = 150 + 178 * inOut(ramp(t, T.sent - 0.05, T.replies[1] + 0.25));
    agent.style.height = `${height}px`;
    agent.style.top = `${360 - height / 2}px`;
    const sent = t >= T.sent;
    const typed = typedAt.filter(share => T.promptStart + share * (T.promptEnd - T.promptStart) <= t).length;
    $('typed').textContent = sent ? '' : PROMPT.slice(0, typed);
    $('prompt-caret').style.visibility = (t > T.promptStart && t < T.promptEnd) || blink(t) ? 'visible' : 'hidden';
    $('sent').style.display = sent ? 'block' : 'none';
    T.replies.forEach((time, index) => {
      const reply = $(`reply-${index}`);
      reply.style.display = t >= time ? 'flex' : 'none';
      reply.style.opacity = String(out(ramp(t, time, time + 0.2)));
    });

    // 2. The editor: the chart block is written line by line; then the editor moves aside for the report.
    const editor = $('editor');
    const arrive = out(ramp(t, T.toEditor, T.toEditor + 0.45));
    const aside = inOut(ramp(t, T.split, T.splitEnd));
    const gone = ramp(t, T.toPlayback, T.toPlayback + 0.22);
    editor.style.opacity = String(arrive * (1 - gone));
    editor.style.transform = `translate(${EDITOR.centred + (EDITOR.x - EDITOR.centred) * aside}px, ${(1 - arrive) * 16}px)`;
    tag.style.opacity = String(1 - ramp(t, T.split, T.split + 0.25));
    lines.forEach((line, index) => {
      const time = T.writeStart + index * (T.writeEnd - T.writeStart) / lines.length;
      line.style.opacity = String(out(ramp(t, time, time + 0.14)));
    });
    const chars = Math.round('richview generate report.rmd'.length * ramp(t, T.commandStart, T.commandEnd));
    $('command').textContent = 'richview generate report.rmd'.slice(0, chars);
    $('caret').style.visibility = t >= T.generated ? 'hidden' : (t >= T.commandStart && t <= T.commandEnd) || blink(t) ? 'visible' : 'hidden';
    $('generated').textContent = t >= T.generated ? config.generated : '\u00a0';

    // 3 to 6. The report window opens beside the editor; each later report wipes in over the one before.
    const report = $('report');
    const open = out(ramp(t, T.split, T.splitEnd + 0.15));
    report.style.opacity = String(out(ramp(t, T.split, T.split + 0.18)));
    report.style.transform = `translateX(${(1 - open) * 140}px)`;
    let edge = -1;
    layers.forEach((layer, index) => {
      const shown = index === 0 ? 1 : inOut(ramp(t, reveals[index], reveals[index] + T.wipe));
      layer.style.clipPath = `inset(0 ${(1 - shown) * 100}% 0 0)`;
      if (shown > 0 && shown < 1) edge = shown;
    });
    $('edge').style.opacity = edge < 0 ? '0' : String(Math.min(1, 4 * Math.min(edge, 1 - edge)));
    $('edge').style.left = `${Math.max(0, edge) * 100}%`;

    // 5. The playback report's own source.
    const families = $('editor-families');
    const familiesIn = out(ramp(t, T.toPlayback + 0.22, T.toPlayback + 0.62));
    families.style.opacity = String(familiesIn * (1 - ramp(t, T.toStyles, T.toStyles + 0.22)));
    families.style.transform = `translateY(${(1 - familiesIn) * 12}px)`;

    // 6. The style list: the marker moves to the style the report wears.
    const styles = $('styles');
    const stylesIn = out(ramp(t, T.toStyles + 0.22, T.toStyles + 0.62));
    styles.style.opacity = String(stylesIn);
    styles.style.transform = `translateY(${(1 - stylesIn) * 12}px)`;
    const position = STYLES.reduce((at, _, index) => index === 0 ? 0 : at + inOut(ramp(t, reveals[index + 2], reveals[index + 2] + T.wipe)), 0);
    const current = Math.round(position);
    $('marker').style.transform = `translateY(${position * 58}px)`;
    rows.forEach((row, index) => { row.style.color = index === current ? '#f4f1ea' : '#3b4252'; });
    $('style-name').textContent = STYLES[current];

    // The pointer, drawn where the real mouse is.
    const cursor = $('cursor');
    cursor.style.opacity = String(pointer.opacity);
    cursor.style.transform = `translate(${pointer.x - 5}px, ${pointer.y - 2.5}px)`;
    const press = $('press');
    press.style.opacity = String(pointer.press * 0.9);
    press.style.transform = `translate(5px, 2.5px) scale(${0.4 + 0.8 * (1 - pointer.press)})`;

    // 7. The end card: the brand blue rises, then the headline, the install line and the site.
    const end = $('end');
    const rise = inOut(ramp(t, T.end, T.end + 0.75));
    end.style.clipPath = `inset(${(1 - rise) * 100}% 0 0 0)`;
    ends.forEach((item, index) => {
      const time = T.end + 0.45 + index * 0.16;
      const into = out(ramp(t, time, time + 0.6));
      item.style.opacity = String(into);
      item.style.transform = `translateY(${(1 - into) * 18}px)`;
    });
  };
}

// The social preview: the headline beside the film's poster frame, readable as a small link card.
function cardHtml(poster: string, lockup: string) {
  const scale = 560 / REPORT.height; // the report window, 560 px tall
  const shot = { scale, width: Math.round(REPORT.width * scale), height: 560 };
  return `<!doctype html><html><head><meta charset="utf-8"><style>
${stageFonts(true)}
html, body { margin: 0; }
.card { position: relative; width: 1280px; height: 640px; overflow: hidden; background: radial-gradient(120% 95% at 28% 0%, #1b2130 0%, #0e1117 55%, #0a0c11 100%); color: #f4f1ea; font-family: Geist, sans-serif; }
.shot { position: absolute; left: ${1280 - 48 - shot.width}px; top: 40px; width: ${shot.width}px; height: ${shot.height}px; overflow: hidden; border-radius: 12px;
  box-shadow: 0 0 0 1px rgb(255 255 255 / 0.1), 0 24px 60px rgb(0 0 0 / 0.5); }
.shot img { position: absolute; left: ${-REPORT.x * shot.scale}px; top: ${-REPORT.y * shot.scale}px; width: ${STAGE.width * shot.scale}px; }
.words { position: absolute; left: 64px; top: 0; bottom: 0; width: ${1280 - 64 - 48 - 40 - shot.width}px; display: flex; flex-direction: column; justify-content: center; }
.lockup svg { display: block; width: 190px; height: auto; }
.lockup path[fill="#1F1C19"] { fill: #f4f1ea; }
h1 { margin: 34px 0 0; font: 600 72px/1 'Bricolage Grotesque', Geist, sans-serif; letter-spacing: -0.04em; }
p { margin: 26px 0 0; font: 400 24px/1.35 Geist, sans-serif; color: #aeb5c4; }
</style></head><body><div class="card"><div class="shot"><img src="${poster}" alt=""></div>
<div class="words"><div class="lockup">${lockup}</div><h1>Let your agent present.</h1><p>Plain text in, an interactive report out.</p></div></div></body></html>`;
}
