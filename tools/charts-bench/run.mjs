import { appendFile, mkdir, writeFile } from "node:fs/promises";
import { arch, cpus, platform, release, tmpdir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { chromium } from "playwright";
import { randomGenerator, seed, sizes } from "./dataset.mjs";
import { gpuWindow, memoryProbe, serve } from "./host.mjs";
import { calibrate } from "./layout.mjs";
import { summarize } from "./summary.mjs";

const { values } = parseArgs({
  options: {
    richview: { type: "string" },
    out: { type: "string" },
    "row-path": { type: "boolean" },
    hardware: { type: "boolean" },
    breakdown: { type: "boolean" },
    repeats: { type: "string", default: "30" },
    size: { type: "string", multiple: true },
    library: { type: "string", multiple: true },
    axis: { type: "string", default: "calendar" },
    launch: { type: "string" },
  },
});
if (!values.richview || !values.out) throw new Error("Provide --richview <unpacked npm package> --out <new result directory>");
const selected = values.size?.map(Number) ?? (values.breakdown ? [1_000] : sizes);
const repeats = Number(values.repeats);
if (selected.some(size => !sizes.includes(size)) || !Number.isSafeInteger(repeats) || repeats < 1) {
  throw new Error("Select the declared fixture sizes and a positive integer repeat count");
}
if (!["calendar", "calendar-gap-free", "elapsed-hour", "duplicate-calendar"].includes(values.axis)) {
  throw new Error("Use calendar, calendar-gap-free, elapsed-hour or duplicate-calendar for --axis");
}
if (values.breakdown && (values.axis !== "calendar" || values["row-path"] || selected.length !== 1 || selected[0] !== 1_000)) {
  throw new Error("Use the cold breakdown for the 1,000-point typed calendar case");
}
const richview = resolve(values.richview);
const output = resolve(values.out);
const scratch = dirname(output);
if (values.hardware && (!scratch.startsWith(resolve("tmp") + sep) || !tmpdir().startsWith(scratch + sep))) {
  throw new Error("Run from the repository root with the hardware output and TMPDIR under the same tmp/ scratch directory");
}
await mkdir(output);
const renderMode = values.hardware ? "hardware" : "software (SwiftShader)";
const rendererFlags = values.hardware
  ? ["--enable-gpu", "--use-angle=metal"]
  : ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"];
const directory = fileURLToPath(new URL(".", import.meta.url));
const available = values.breakdown ? ["richview"] : ["richview", "echarts", "echarts-lttb"];
const libraries = values.library ?? available;
if (libraries.some(name => !available.includes(name)) || new Set(libraries).size !== libraries.length) {
  throw new Error("Select distinct benchmark libraries");
}
const random = randomGenerator(seed ^ 0x98f82276);
const schedule = Array.from({ length: repeats }, (_, repeat) => libraries.flatMap(library =>
  selected.map(size => ({ size, library, repeat: repeat + 1 })),
)).flat();
for (let i = schedule.length - 1; i > 0; i -= 1) {
  const j = Math.floor(random() * (i + 1));
  [schedule[i], schedule[j]] = [schedule[j], schedule[i]];
}

const navigationTimeout = 35_000;
let host;
const runs = [];
const meta = {
  renderMode, rendererFlags, repeats, selected, libraries, axis: values.axis, datasetSeed: seed,
  launch: values.launch,
  host: { platform: platform(), release: release(), arch: arch(), cpu: cpus()[0]?.model },
  richviewInput: values["row-path"] ? "rows" : "typed columns",
  paintVerification: "Composited Chromium surface, right edge and three interior peaks; ECharts progressive = 0",
  breakdown: values.breakdown ?? false,
};
const frameMs = 1000 / 60;
const interruption = new AbortController();
const { signal } = interruption;
for (const name of ["SIGINT", "SIGTERM"]) {
  process.once(name, () => {
    process.exitCode = name === "SIGINT" ? 130 : 143;
    interruption.abort(new Error(`Benchmark stopped by ${name}`));
  });
}

class TrialTimeout extends Error {}

async function beforeDeadline(promise, milliseconds, phase) {
  let timer;
  const expired = new Promise((_, reject) => {
    timer = setTimeout(() => reject(new TrialTimeout(`${phase} exceeded ${milliseconds} ms`)), milliseconds);
  });
  try {
    return await Promise.race([promise, expired]);
  } finally {
    clearTimeout(timer);
  }
}

async function observe(page, expected, precise = true) {
  if (precise) {
    await page.evaluate(time => window.bench.probe(time), expected.time);
  } else {
    const point = await page.evaluate(time => {
      window.bench.arm();
      return window.bench.point(time);
    }, expected.time);
    await page.mouse.move(point.x, point.y);
  }
  let observed;
  try {
    const handle = await page.waitForFunction(() => window.bench.sample(), null, { timeout: 900 });
    observed = await handle.jsonValue();
    await handle.dispose();
  } catch (error) {
    if (error.name !== "TimeoutError") throw error;
  }
  const exact = Boolean(observed?.sourceMatch
    && observed.reading.time === expected.time && observed.reading.value === expected.value);
  return { expected, observed: observed ?? null, exact };
}

async function frames(page, move) {
  await page.evaluate(() => window.bench.startFrames());
  const start = performance.now();
  for (let i = 0; i < 32; i += 1) {
    const wait = start + i * frameMs - performance.now();
    if (wait > 0) await sleep(wait);
    i = Math.max(i, Math.floor((performance.now() - start) / frameMs));
    if (i >= 32) break;
    await move(i);
  }
  await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
  return await page.evaluate(() => window.bench.stopFrames());
}

async function capturePaint(page, session, paint) {
  const captureStart = await page.evaluate(() => performance.now());
  const { data } = await session.send("Page.captureScreenshot", {
    format: "png", fromSurface: true, captureBeyondViewport: false, clip: paint.clip,
  });
  const captureEnd = await page.evaluate(() => performance.now());
  const check = await page.evaluate(({ data, paint }) => window.bench.verifyPaint(data, paint), { data, paint });
  return { captureStart, captureEnd, ...check };
}

async function breakdown(page, session, result) {
  const timing = () => ({
    navigation: performance.getEntriesByType("navigation")[0]?.toJSON(),
    resources: performance.getEntriesByType("resource").map(entry => entry.toJSON()),
    paint: performance.getEntriesByType("paint").map(entry => entry.toJSON()),
    marks: performance.getEntriesByType("mark").map(entry => entry.toJSON()),
  });
  const coldTiming = await page.evaluate(timing);
  const warm = await page.evaluate(() => window.bench.warm());
  const warmPaint = await capturePaint(page, session, warm.paint);
  result.breakdown = { coldTiming, warm: { ...warm.timing, paint: warmPaint }, afterWarm: await page.evaluate(timing) };
  if (!warmPaint.passed) throw new Error("Warm paint failed the right-edge and interior pixel check");
}

async function trial({ library, size, repeat }, layout) {
  const windowEnd = values.hardware ? await gpuWindow(scratch, signal) : Infinity;
  const chrome = await chromium.launchServer({
    executablePath: chromium.executablePath(),
    channel: "chromium",
    headless: true,
    args: rendererFlags,
    timeout: Math.max(1, Math.min(30_000, windowEnd - Date.now())),
  });
  const result = { library, size, repeat, errors: [] };
  let browser;
  let stopMemory;
  let timedOut = false;
  let deadlineExpired = false;
  const trialLimit = Math.max(0, Math.min(55_000, windowEnd - Date.now()));
  const interrupt = () => { void chrome.kill().catch(() => {}); };
  signal.addEventListener("abort", interrupt, { once: true });
  const deadline = setTimeout(() => {
    deadlineExpired = true;
    timedOut = true;
    void chrome.kill().catch(() => {});
  }, trialLimit);
  try {
    signal.throwIfAborted();
    browser = await chromium.connect(chrome.wsEndpoint());
    const page = await browser.newPage({
      viewport: { width: 1200, height: values.breakdown ? 1080 : 800 }, deviceScaleFactor: 1, reducedMotion: "reduce",
    });
    page.on("pageerror", error => result.errors.push(error.message));
    const startupError = new Promise((_, reject) => page.once("pageerror", reject));
    if (!meta.chromium) {
      meta.chromium = browser.version();
      const session = await browser.newBrowserCDPSession();
      const system = await session.send("SystemInfo.getInfo");
      meta.gpu = system.gpu;
      meta.commandLine = chrome.process().spawnargs;
      const active = system.gpu.auxAttributes?.glRenderer ?? "";
      if (values.hardware && (!active || /SwiftShader|llvmpipe|Software Renderer/i.test(active))) {
        throw new Error(`The hardware run started without an active hardware renderer: ${active}`);
      }
    }

    stopMemory = await memoryProbe(chrome.process().pid);
    const query = new URLSearchParams({ size, axis: values.axis, layout: JSON.stringify(layout) });
    if (library === "echarts-lttb") query.set("lttb", "");
    if (library === "richview" && values["row-path"]) query.set("rows", "");
    if (values.breakdown) query.set("breakdown", "");
    const pageName = library === "richview" ? "richview" : "echarts";
    await Promise.race([
      page.goto(`${host.url}/${pageName}.html?${query}`, { waitUntil: "commit", timeout: navigationTimeout })
        .then(() => page.waitForFunction(
          () => window.bench?.status.frameReady || window.bench?.status.error, null, { timeout: navigationTimeout },
        )),
      startupError,
    ]);
    const setup = await page.evaluate(() => ({
      status: window.bench.status, paint: window.bench.paint, checks: window.bench.checks, duplicate: window.bench.duplicate,
    }));
    Object.assign(result, setup.status);
    if (result.error) return result;

    const surface = await page.context().newCDPSession(page);
    result.paint = await capturePaint(page, surface, setup.paint);
    if (result.paint.passed) {
      result.firstDraw = result.paint.captureEnd;
    } else {
      result.error = "First paint failed the right-edge and interior pixel check";
    }
    if (values.breakdown) {
      if (result.paint.passed) await breakdown(page, surface, result);
      return result;
    }

    const first = await beforeDeadline(observe(page, setup.checks[2], false), 5_000, "First hover probe");
    result.firstHover = first.observed?.sourceMatch ? first.observed.time : null;
    result.firstHoverInput = first;
    result.resources = await page.evaluate(() => [...performance.getEntriesByType("navigation"), ...performance.getEntriesByType("resource")]
      .filter(({ name }) => name.startsWith(location.origin))
      .map(({ name, encodedBodySize, transferSize }) => ({
        path: new URL(name).pathname, encodedBodySize, transferSize,
      })));

    result.correctness = [];
    for (const point of setup.checks) {
      result.correctness.push(await beforeDeadline(observe(page, point), 5_000, "Readout probe"));
    }
    if (setup.duplicate) {
      const probe = await observe(page, { time: setup.duplicate.time, value: setup.duplicate.values[0] });
      const entries = await page.evaluate(() => window.bench.tooltipEntries?.());
      result.duplicateProbe = { source: setup.duplicate, observed: probe.observed, entries };
    }
    const sweep = await page.evaluate(() => {
      const checks = window.bench.checks;
      const lo = checks[0].time;
      const hi = checks.at(-1).time;
      return Array.from({ length: 32 }, (_, i) => window.bench.point(lo + (hi - lo) * i / 31));
    });
    result.hoverFrames = await beforeDeadline(frames(page, i => page.mouse.move(sweep[i].x, sweep[i].y)), 8_000, "Hover sweep");

    const center = await page.evaluate(() => window.bench.point(window.bench.checks[2].time, 0.18));
    await page.mouse.move(center.x, center.y);
    await page.keyboard.down("Control");
    try {
      const zoomStart = await page.evaluate(() => performance.now());
      await beforeDeadline(page.mouse.wheel(0, -120), 5_000, "First wheel event");
      try {
        const handle = await page.waitForFunction(() => window.bench.zoomed() && performance.now(), null, { timeout: 900 });
        result.zoomVerifiedAt = await handle.jsonValue();
        result.firstZoom = result.zoomVerifiedAt - zoomStart;
        await handle.dispose();
      } catch (error) {
        if (error.name !== "TimeoutError") throw error;
        result.firstZoom = null;
      }
      result.zoomInput = await page.evaluate(() => window.bench.wheel());
      result.zoomFrames = await beforeDeadline(frames(page, i => page.mouse.wheel(0, i % 2 === 0 ? 120 : -120)), 8_000, "Zoom sweep");
    } catch (error) {
      timedOut ||= error instanceof TrialTimeout;
      throw error;
    } finally {
      if (!timedOut) await page.keyboard.up("Control");
    }
  } catch (error) {
    const reason = deadlineExpired ? `Trial exceeded ${trialLimit} ms`
      : signal.aborted ? signal.reason.message : error.message;
    if (result.error) result.errors.push(reason);
    result.error ??= reason;
    timedOut ||= error instanceof TrialTimeout || error.name === "TimeoutError";
    if (values.hardware && /active hardware renderer/.test(result.error)) throw error;
  } finally {
    clearTimeout(deadline);
    signal.removeEventListener("abort", interrupt);
    try {
      if (stopMemory) result.memory = await stopMemory();
    } finally {
      if (timedOut || signal.aborted) {
        await chrome.kill();
      } else {
        await browser?.close().catch(() => {});
        await chrome.close();
      }
    }
  }
  return result;
}

try {
  if (values.hardware) await gpuWindow(scratch, signal);
  meta.layouts = await calibrate(richview, selected, values.axis, values["row-path"]);
  host = await serve(directory, richview);
  for (const job of schedule) {
    if (signal.aborted) break;
    const run = await trial(job, meta.layouts[job.size]);
    runs.push(run);
    await appendFile(join(output, "runs.ndjson"), `${JSON.stringify(run)}\n`);
    const exact = run.correctness?.filter(sample => sample.exact).length;
    const accuracy = exact === undefined ? "" : `, accuracy ${exact}/5`;
    console.log(`[${runs.length}/${schedule.length}] ${job.library} ${job.size} ${run.error ?? `draw ${run.firstDraw.toFixed(1)} ms${accuracy}`}`);
  }
} catch (error) {
  if (!signal.aborted) throw error;
} finally {
  host?.close();
  await writeFile(join(output, "raw.json"), JSON.stringify({ meta, runs }, null, 2));
  await writeFile(join(output, "summary.md"), summarize(meta, runs));
}
