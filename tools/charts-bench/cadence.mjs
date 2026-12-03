import { writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { chromium } from "playwright";
import { gpuWindow } from "./host.mjs";

const output = resolve(process.argv[2]);
const launch = process.argv[3];
const samples = 30;
const scratch = dirname(dirname(output));
const args = ["--enable-gpu", "--use-angle=metal"];

await gpuWindow(scratch);
const nodeTimeout = [];
for (let sample = 0; sample < samples; sample += 1) {
  const start = performance.now();
  await sleep(16);
  nodeTimeout.push(performance.now() - start);
}

const windowEnd = await gpuWindow(scratch);
const chrome = await chromium.launchServer({
  channel: "chromium", executablePath: chromium.executablePath(), headless: true, args,
  timeout: Math.max(1, Math.min(30_000, windowEnd - Date.now())),
});
const deadline = setTimeout(() => { void chrome.kill().catch(() => {}); }, Math.max(0, Math.min(55_000, windowEnd - Date.now())));
let browser;
try {
  browser = await chromium.connect(chrome.wsEndpoint());
  const session = await browser.newBrowserCDPSession();
  const { gpu } = await session.send("SystemInfo.getInfo");
  const renderer = gpu.auxAttributes?.glRenderer ?? "";
  if (!renderer || /SwiftShader|llvmpipe|Software Renderer/i.test(renderer)) {
    throw new Error(`The cadence probe requires a hardware renderer: ${renderer}`);
  }
  const page = await browser.newPage({ viewport: { width: 1200, height: 800 } });
  await page.goto("data:text/html,<title>Browser cadence</title><p>Browser cadence</p>");
  const measurements = await page.evaluate(async count => {
    const timeout = [];
    for (let sample = 0; sample < count; sample += 1) {
      const start = performance.now();
      await new Promise(resolve => setTimeout(resolve, 16));
      timeout.push(performance.now() - start);
    }
    const frame = [];
    let previous = await new Promise(resolve => requestAnimationFrame(resolve));
    for (let sample = 0; sample < count; sample += 1) {
      const current = await new Promise(resolve => requestAnimationFrame(resolve));
      frame.push(current - previous);
      previous = current;
    }
    return { timeout, frame };
  }, samples);
  await writeFile(output, JSON.stringify({
    launch, nodeTimeout, ...measurements, chromium: browser.version(), gpu, commandLine: chrome.process().spawnargs,
  }, null, 2));
} finally {
  clearTimeout(deadline);
  await browser?.close().catch(() => {});
  await chrome.close().catch(() => {});
}
