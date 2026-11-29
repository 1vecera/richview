// Retake the landing demo's stills from the current staged report (FEA-SF-29).
// Run npm run capture:demo-stills on a build host with Playwright Chromium and cwebp.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, renameSync, rmSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { chromium, errors } from 'playwright';
import demoStills from '../assets/browser/demo-stills.json' with { type: 'json' };
import { root, serveStatic } from './browser-harness.ts';
import { launchBrowser } from '../tools/rv-gate/lib/browser-launch.mts';

execFileSync('cwebp', ['-version'], { stdio: 'ignore' });
execFileSync('cargo', ['run', '--release', '--locked', '-p', 'richview-build', '--', '--repository-public'], {
  cwd: root, stdio: 'inherit'
});

const scratch = join(root, 'tmp');
mkdirSync(scratch, { recursive: true });
const folder = mkdtempSync(join(scratch, 'demo-stills-'));
try {
  const site = await serveStatic({ '/': join(root, 'dist/web') });
  try {
    const browser = await launchBrowser(chromium, { headless: true }, { TimeoutError: errors.TimeoutError });
    try {
      for (const { width, height, dpr, file } of demoStills) {
        const isMobile = width <= 430;
        const page = await browser.newPage({
          viewport: { width, height }, deviceScaleFactor: dpr, isMobile, hasTouch: isMobile,
          colorScheme: 'light', serviceWorkers: 'block'
        });
        try {
          await page.goto(site.base, { waitUntil: 'domcontentloaded' });
          const pane = page.locator('.report-viewport');
          await pane.scrollIntoViewIfNeeded();
          const iframe = page.locator('#demo-result');
          await page.frameLocator('#demo-result').locator('canvas.rv-chart__canvas').first().waitFor({ state: 'attached' });
          const frame = await (await iframe.elementHandle()).contentFrame();
          assert.ok(frame, 'the embedded report frame is attached');
          assert.equal(frame.url(), site.base + '/landing/demo', 'capture the canonical cover-first report');
          await frame.evaluate(async () => {
            if (!window.__richview) throw new Error('The demo report runtime did not start');
            await window.__richview.settled();
            const cover = document.querySelector<HTMLImageElement>('.rv-report__header .rv-image img');
            if (!cover || scrollY !== 0) throw new Error('The settled demo must open on its cover');
            await cover.decode();
          });
          await page.waitForFunction(() => document.documentElement.dataset.homepageEngine === 'rust');
          await page.locator('#demo-fallback').waitFor({ state: 'hidden' });
          await page.evaluate(async () => { await document.fonts.ready; });
          await pane.evaluate(element => {
            const box = element.getBoundingClientRect();
            scrollBy({ top: box.top - (innerHeight - box.height) / 2, behavior: 'instant' });
          });
          await page.evaluate(() => new Promise<void>(resolve => requestAnimationFrame(() => requestAnimationFrame(() => resolve()))));
          const box = await pane.boundingBox();
          assert.ok(box && box.y >= 0 && box.y + box.height <= height, `the complete report pane fits on screen at ${width} px`);
          const png = join(folder, 'pane.png');
          await page.screenshot({ path: png, clip: box, scale: 'device' });
          const output = join(folder, file);
          execFileSync('cwebp', ['-quiet', '-size', '59000', '-pass', '10', '-m', '6', '-sharp_yuv', '-metadata', 'none', png, '-o', output]);
          const bytes = statSync(output).size;
          assert.ok(bytes <= 60_000, `${file} exceeds 60 kB (${bytes} bytes)`);
          console.log(`${file} ${bytes} bytes`);
        } finally {
          await page.close();
        }
      }
    } finally {
      await browser.close();
    }
  } finally {
    await site.close();
  }
  // Keep the committed set together until every capture and byte check has passed.
  for (const { file } of demoStills) renameSync(join(folder, file), join(root, 'assets/landing', file));
} finally {
  rmSync(folder, { recursive: true, force: true });
}
