// The stage the product films share: real reports rendered by a released RichView CLI from sources in this
// repository, shown in windows of a stage page beside the Rich Markdown an agent wrote, and captured frame by
// frame under Playwright's fake clock. capture-readme-hero.ts (the README's loop) and capture-launch-video.ts
// (the launch film) build on it: rendering and excerpting a report, the editor, terminal and report windows,
// the fonts, and the easing curve.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync, type SpawnSyncReturns } from 'node:child_process';
import { cpSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import type { Frame, Page } from 'playwright';
import { root } from './browser-harness.ts';

// The version line of the CLI a capture shows, from RICHVIEW_CLI.
export function releasedCli(): { cli: string; version: string } {
  const cli = process.env.RICHVIEW_CLI;
  assert.ok(cli, 'Set RICHVIEW_CLI to the released richview binary the picture shows');
  return { cli, version: execFileSync(cli, ['--version'], { encoding: 'utf8' }).trim() };
}

// A report folder of this repository copied to `into` and rendered there by `richview generate report.rmd`.
// `generated` is the CLI's own "Generated" line with the path from the report folder, as a terminal shows it.
export type Rendered = { url: string; generated: string; source: string[] };
export function renderReport(cli: string, folder: string, into: string, args: string[] = []): Rendered {
  cpSync(join(root, folder), into, { recursive: true });
  const rendered: SpawnSyncReturns<string> = spawnSync(cli, ['generate', 'report.rmd', ...args], { cwd: into, encoding: 'utf8' });
  assert.equal(rendered.status, 0, rendered.stderr);
  const done = `${rendered.stdout}${rendered.stderr}`.match(/^Generated .*(Rendered\/report\.html.*)$/m);
  assert.ok(done, 'richview generate names the report it wrote');
  return {
    url: pathToFileURL(join(into, 'Rendered/report.html')).href,
    generated: `Generated ${done[1].replace(/ \(.*\)$/, '')}`,
    source: readFileSync(join(into, 'report.rmd'), 'utf8').split('\n'),
  };
}

// The report's first chart block that holds `holds`, as editor lines with the file's own line numbers; lines
// matching `mark` are highlighted.
export function chartExcerpt(source: string[], holds: RegExp, label: string, mark?: RegExp) {
  const blocks = source.flatMap((text, start) => text === '```chart' ? [[start, source.indexOf('```', start + 1)]] : []);
  const found = blocks.find(([start, end]) => source.slice(start, end).some(text => holds.test(text)));
  assert.ok(found, `${label}/report.rmd has a chart block with ${holds}`);
  const [start, end] = found;
  return source.slice(start, end + 1).map((text, index) => codeLine(start + 1 + index, text, mark?.test(text) ?? false)).join('');
}

export function ease(t: number) { return t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2; }

export function escape(text: string) { return text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;'); }

// One source line, YAML keys and fences coloured as an editor would.
// The marked line wraps as an editor's soft wrap would, only between its comma-separated pairs.
export function codeLine(number: number, text: string, mark: boolean) {
  let html = escape(text);
  if (/^```/.test(text)) html = `<span class="fence">${html}</span>`;
  else html = html.replace(/^(\s*(?:- )?)([a-z_]+)(:)/, '$1<span class="key">$2</span>$3').replace(/([{,] )([a-z_]+)(:)/g, '$1<span class="key">$2</span>$3');
  if (mark) html = html.replace(/(<[^>]*>)|(?<!,) /g, (_, tag: string | undefined) => tag ?? '\u00a0');
  return `<div class="line${mark ? ' mark' : ''}"><span class="no">${number}</span><span class="code">${html || ' '}</span></div>`;
}

// The iframe of the stage that shows `url`, once its report has a chart.
export async function reportFrame(page: Page, url: string): Promise<Frame> {
  const frame = page.frames().find(item => item.url() === url);
  assert.ok(frame, `the stage holds ${url}`);
  await frame.waitForSelector('canvas', { state: 'attached' });
  return frame;
}

// @font-face rules for the faces the stage draws in, from the repository's own font files.
export function stageFonts(display = false) {
  const font = (file: string) => pathToFileURL(join(root, file)).href;
  return `@font-face { font-family: Geist; src: url(${font('assets/showcase/fonts/geist-latin-wght-normal.woff2')}); font-weight: 100 900; }
@font-face { font-family: 'Geist Mono'; src: url(${font('assets/showcase/fonts/geist-mono-latin-wght-normal.woff2')}); font-weight: 100 900; }${display ? `
@font-face { font-family: 'Bricolage Grotesque'; src: url(${font('assets/site-fonts/bricolage-grotesque-600.woff2')}); font-weight: 600; }` : ''}`;
}

// The editor, terminal and report windows. Sizes come from custom properties so each film sets its own scale;
// the defaults are the README picture's.
export const WINDOW_CSS = `.window { position: absolute; border-radius: 12px; overflow: hidden; background: #141821;
  box-shadow: 0 0 0 1px rgb(255 255 255 / 0.09), 0 18px 40px rgb(0 0 0 / 0.45); }
.bar { flex: none; height: var(--bar, 32px); box-sizing: border-box; display: flex; align-items: center; gap: 8px; padding: 0 14px; font-size: var(--bar-text, 12.5px); color: #8b93a5;
  border-bottom: 1px solid rgb(255 255 255 / 0.07); letter-spacing: 0.01em; }
.bar b { color: #e6e9ef; font-weight: 500; }
.bar .tag { margin-left: auto; color: #6b7386; }
.code { white-space: pre; }
.source { flex: 1; padding: 10px 0; font: var(--code, 13.6px)/1.62 'Geist Mono', monospace; color: #d7dbe4; overflow: hidden;
  -webkit-mask-image: linear-gradient(90deg, #000 88%, transparent 99%); }
.line { display: flex; padding-right: 8px; }
.line .no { flex: none; width: var(--gutter, 40px); padding-right: 14px; text-align: right; color: #4a5162; }
.line.mark { background: rgb(122 162 255 / 0.13); box-shadow: inset 2px 0 0 #7aa2ff; padding-right: 14%; }
.line.mark .code { flex: 1; min-width: 0; white-space: pre-wrap; padding-left: 6ch; text-indent: -6ch; }
.key { color: #8fb4ff; } .fence { color: #6b7386; }
.hidden { visibility: hidden; }
.terminal { flex: none; height: var(--terminal, 62px); padding: 10px 16px; box-sizing: border-box; background: #0d1016; border-top: 1px solid rgb(255 255 255 / 0.07);
  font: var(--code, 13.6px)/1.55 'Geist Mono', monospace; color: #d7dbe4; }
.terminal .prompt { color: #69d39a; } .terminal .done { color: #8b93a5; }
.caret { display: inline-block; width: 7px; height: 15px; margin-left: 1px; vertical-align: -2px; background: #d7dbe4; }
iframe { flex: 1; width: 100%; border: 0; display: block; background: #fff; }`;
