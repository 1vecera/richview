// Exercise the installed npm archive and Python wheel in isolated loopback hosts.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { randomBytes } from "node:crypto";
import { once } from "node:events";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import type { AddressInfo } from "node:net";
import { dirname, extname, join, resolve, sep } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { chromium, type Browser, type Locator, type Page } from "playwright";

const [web, python, evidence] = process.argv.slice(2).map(path => resolve(path));
assert.ok(web && python && evidence, "usage: verify-hosts.mts <npm-test-dir> <wheel-python> <evidence-dir>");
await mkdir(evidence, { recursive: true });

const glue = await readFile(join(web, "node_modules/@richviewai/richview-charts/dist/wasm/richview_charts.js"), "utf8");
const fontPlan: Record<string, string[]> = JSON.parse(glue.match(/^const fontPlan = (.*);$/m)![1]);
const presets = { plain: "sleek", vite: "air", notebook: "midnight" } as const;
const fixtures = await Promise.all(["line", "bar", "scatter"].map(async name => {
  const root = resolve("fixtures/charts", name);
  return {
    name,
    spec: JSON.parse(await readFile(join(root, "spec.json"), "utf8")),
    rows: JSON.parse(await readFile(join(root, "data.json"), "utf8")),
    diagnostics: JSON.parse(await readFile(join(root, "diagnostics.json"), "utf8")),
    svg: await readFile(join(root, "chart.svg"), "utf8"),
  };
}));
execFileSync(process.execPath, ["--input-type=module", "-"], { cwd: web, stdio: ["pipe", "inherit", "inherit"], input: `
  import assert from "node:assert/strict";
  import { renderSvg } from "@richviewai/richview-charts/svg";
  for (const { name, spec, rows, svg } of ${JSON.stringify(fixtures)}) {
    assert.equal(await renderSvg(spec, rows, { width: 800 }), svg, name);
    if (name === "line") {
      const marker = "data:font/woff2;base64,";
      assert.ok(svg.includes(marker));
      assert.ok(!(await renderSvg(spec, rows, { width: 800, embedFonts: false })).includes(marker));
      const columns = {
        date: rows.map(row => row.date),
        share: Float64Array.from(rows, row => row.share),
        country: rows.map(row => row.country),
      };
      assert.equal(await renderSvg(spec, columns, { width: 800 }), svg, "named columns match row SVG");
    }
  }
  console.log("Installed npm /svg: line, bar and scatter match Rust byte for byte");
` });

const entry = `<!doctype html><meta charset="UTF-8"><title>RichView package check</title>
<div id="chart" style="width:min(800px, 100%)"></div>
<script type="module" src="/example.js"></script>`;
await writeFile(join(web, "plain.html"), entry.replace('<script type="module"', `
<script type="importmap">{"imports":{"@richviewai/richview-charts":"/node_modules/@richviewai/richview-charts/dist/index.js"}}</script>
<script type="module"`));
await writeFile(join(web, "index.html"), entry.replace("example.js", "react-example.js"));
const sample = `
  const fixtures = ${JSON.stringify(fixtures.map(({ name, spec, rows }) => ({ name, spec, rows })))};
  const rows = fixtures[0].rows;
  const chart = line(rows, {
    x: "date", y: "share", color: "country", title: "CZ leads since March",
  });
`;
const validateSnapshots = `
  window.fixtureDiagnostics = await Promise.all(fixtures.map(({ spec, rows }) => validate(spec, rows)));
`;
await writeFile(join(web, "example.js"), `
  import { line, validate } from "@richviewai/richview-charts";
  import { ChartHandle } from "/node_modules/@richviewai/richview-charts/dist/wasm/richview_charts.js";
  ${sample}
  const free = ChartHandle.prototype.free;
  window.freedCharts = 0;
  ChartHandle.prototype.free = function () {
    free.call(this);
    window.freedCharts += 1;
  };
  const columns = {
    date: rows.map(row => row.date),
    share: Float64Array.from(rows, row => row.share),
    country: rows.map(row => row.country),
  };
  const typed = line(columns, { x: "date", y: "share", color: "country", title: "CZ leads since March" });
  const view = await typed.mount("#chart", { theme: "${presets.plain}", motion: false });
  view.update(columns);
  await view.settled();
  window.releaseChart = () => { view.dispose(); view.dispose(); };
  window.mountWithoutHandle = async () => {
    const mounted = await typed.mount("#chart", { theme: "${presets.plain}", motion: false });
    await mounted.settled();
  };
  ${validateSnapshots}
  window.typedDiagnostics = await validate(fixtures[0].spec, columns);
`);
await writeFile(join(web, "react-example.js"), `
  import { createElement } from "react";
  import { createRoot } from "react-dom/client";
  import { line, validate } from "@richviewai/richview-charts";
  import { Chart } from "@richviewai/richview-charts/react";
  ${sample}
  const root = createRoot(document.querySelector("#chart"));
  root.render(createElement(Chart, { spec: chart.spec(), data: rows, theme: "${presets.vite}", motion: false, actions: ["table", "png"] }));
  window.releaseChart = () => root.unmount();
  ${validateSnapshots}
`);
execFileSync(process.execPath, [
  join(web, "node_modules/vite/bin/vite.js"), "build", "--base=/vite/", "--outDir=bundle",
], { cwd: web, stdio: "inherit" });

const types: Record<string, string> = {
  ".html": "text/html",
  ".js": "text/javascript",
  ".wasm": "application/wasm",
  ".css": "text/css",
  ".woff2": "font/woff2",
};
const staticHost = createServer(async (req, res) => {
  const pathname = new URL(req.url ?? "/", "http://127.0.0.1").pathname;
  const vite = pathname.startsWith("/vite/");
  const root = vite ? join(web, "bundle") : web;
  const request = vite ? pathname.slice(5) : pathname;
  const path = resolve(root, "." + decodeURIComponent(request));
  const contentType = types[extname(path)];
  if (!path.startsWith(root + sep) || !contentType) {
    res.writeHead(404).end();
    return;
  }
  try {
    const body = await readFile(path);
    res.writeHead(200, { "Content-Type": contentType }).end(body);
  } catch {
    res.writeHead(404).end();
  }
});
staticHost.listen(0, "127.0.0.1");
await once(staticHost, "listening");
const base = `http://127.0.0.1:${(staticHost.address() as AddressInfo).port}`;

let browser: Browser | undefined;
try {
  browser = await chromium.launch({
    headless: true,
    args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
  });
  const failures: Error[] = [];
  for (const [name, path] of [["plain", "/plain.html"], ["vite", "/vite/index.html"]] as const) {
    const page = await browser.newPage({ viewport: { width: 1000, height: 800 }, reducedMotion: "reduce" });
    const errors = watchErrors(page);
    const wasm: number[] = [];
    page.on("response", response => {
      if (new URL(response.url()).pathname.endsWith(".wasm")) wasm.push(response.status());
    });
    try {
      await page.goto(base + path);
      await page.waitForFunction(() => "fixtureDiagnostics" in window);
      const diagnostics = await page.evaluate(() => (window as unknown as { fixtureDiagnostics: unknown }).fixtureDiagnostics);
      assert.deepEqual(diagnostics, fixtures.map(fixture => fixture.diagnostics), name);
      if (name === "plain") {
        await page.waitForFunction(() => "typedDiagnostics" in window);
        const typedDiagnostics = await page.evaluate(() => (window as unknown as { typedDiagnostics: unknown }).typedDiagnostics);
        assert.deepEqual(typedDiagnostics, fixtures[0].diagnostics, "named columns match row diagnostics");
      }
      assert.deepEqual(wasm, [200], "one browser renderer was fetched");
      const figure = await checkPlot(page, name, presets[name]);
      await assertActions(figure, name === "plain" ? ["table", "png", "csv", "expand"] : ["table", "png"]);
      const table = figure.getByRole("button", { name: "Table", exact: true });
      await table.press("Space");
      await page.getByRole("table").waitFor();
      await table.press("Space");
      await page.getByRole("table").waitFor({ state: "hidden" });
      await page.evaluate(() => (window as unknown as { releaseChart: () => void }).releaseChart());
      assert.equal(await page.locator("figure[data-rv-standalone]").count(), 0, "dispose removes the figure");
      if (name === "plain") {
        assert.equal(await page.evaluate(() => (window as unknown as { freedCharts: number }).freedCharts), 1,
          "repeated dispose frees the Wasm handle once");
        await page.evaluate(() => (window as unknown as { mountWithoutHandle: () => Promise<void> }).mountWithoutHandle());
        const cdp = await page.context().newCDPSession(page);
        await cdp.send("HeapProfiler.collectGarbage");
        await page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
        assert.equal(await page.locator("#chart figure[data-rv-standalone] canvas").count(), 1,
          "dropping the caller's handle and collecting garbage keeps the canvas");
        console.log("Chromium plain: explicit dispose freed the Wasm handle once; an unreferenced chart survived GC");
      }
      assert.deepEqual(errors, [], name);
      console.log(`Chromium ${name}: installed npm package drew a chart and diagnostics match Rust`);
    } catch (error) {
      await page.screenshot({ path: join(evidence, `${name}-failure.png`) }).catch(() => undefined);
      failures.push(new Error(`${name} host: ${errors.join("; ") || "no page error"}`, { cause: error }));
    } finally {
      await page.close();
    }
  }
  try {
    await checkNotebook(browser);
  } catch (error) {
    failures.push(new Error("Jupyter host", { cause: error }));
  }
  if (failures.length) throw new AggregateError(failures, "Chart host verification failed");
} finally {
  await browser?.close();
  await new Promise<void>((done, fail) => staticHost.close(error => error ? fail(error) : done()));
}

function watchErrors(page: Page): string[] {
  const errors: string[] = [];
  page.on("pageerror", error => errors.push(error.message));
  return errors;
}

async function checkPlot(page: Page, name: string, preset: string, index = 0): Promise<Locator> {
  const figure = page.locator("figure[data-rv-standalone]").nth(index);
  await figure.waitFor({ timeout: 45_000 });
  await page.waitForFunction(index => {
    const canvas = document.querySelectorAll("figure[data-rv-standalone]")[index]?.querySelector("canvas");
    if (!canvas || canvas.width === 0 || canvas.height === 0) return false;
    const pixels = canvas.getContext("2d")?.getImageData(0, 0, canvas.width, canvas.height).data;
    if (!pixels) return false;
    const colours = new Set<number>();
    for (let i = 0; i < pixels.length; i += 4) {
      if (pixels[i + 3]) colours.add((pixels[i] << 16) | (pixels[i + 1] << 8) | pixels[i + 2]);
      if (colours.size > 4) return true;
    }
    return false;
  }, index, { timeout: 45_000 });
  assert.equal(await figure.locator(".rv-chart__title").textContent(), "CZ leads since March");
  const scopedStyle = await figure.evaluate(element => {
    const root = element.parentElement;
    const scope = root?.getAttribute("data-rv-chart-scope");
    const style = root?.querySelector<HTMLStyleElement>(":scope > style");
    if (!scope || !style?.sheet) return false;
    const prefix = `:where([data-rv-chart-scope="${CSS.escape(scope)}"])`;
    const selectors = Array.from(style.sheet.cssRules)
      .filter((rule): rule is CSSStyleRule => rule instanceof CSSStyleRule)
      .map(rule => rule.selectorText);
    return [".rv-chart__frame", ".rv-table-scroll"].every(part =>
      selectors.some(selector => selector.startsWith(prefix) && selector.includes(part)),
    );
  });
  assert.ok(scopedStyle, `scoped stylesheet installed for ${name}`);
  assert.equal(await figure.locator("[data-rv-payload]").count(), 0, "package figure keeps no DOM payload");
  const loaded = await figure.evaluate(async () => {
    await document.fonts.ready;
    return Array.from(document.fonts).filter(font => font.status === "loaded").length;
  });
  assert.ok(fontPlan[preset].length > 0 && loaded >= fontPlan[preset].length, `${preset} fonts loaded for ${name}`);
  await figure.screenshot({ path: join(evidence, `${name}.png`) });
  return figure;
}

async function assertActions(figure: Locator, expected: string[]) {
  const actions = figure.locator(".rv-chart__actions").getByRole("button");
  const ids = await actions.evaluateAll(buttons => buttons.map(button =>
    Array.from(button.classList).find(name => name.startsWith("rv-chart__action--"))?.slice("rv-chart__action--".length)
  ));
  assert.deepEqual(ids, expected, "visible actions");
}

type MountedChart = {
  settled(): Promise<void>;
  update(prepared: unknown): void;
  dispose(): void;
  free(): void;
};

type MotionProbeWindow = Window & {
  probeChartMotion(): Promise<{ enabled: number; configured: number }>;
};

async function observeNotebookMotion(page: Page) {
  await page.evaluate(async () => {
    const key = Symbol.for("richview.charts.browser-runtime.v1");
    const runtime = await Reflect.get(window, key) as {
      mountPrepared(target: Element, prepared: unknown, options: { motion?: boolean }): MountedChart;
    };
    Reflect.set(window, key, Promise.resolve({
      ...runtime,
      mountPrepared(target: Element, prepared: unknown, options: { motion?: boolean }) {
        const chart = runtime.mountPrepared(target, prepared, options);
        (window as unknown as MotionProbeWindow).probeChartMotion = async () => {
          await chart.settled();
          // Both updates use the real host and the same prepared chart. Only the motion
          // option differs. Count frames queued during update, before observers can run.
          const host = document.createElement("div");
          host.style.width = `${target.clientWidth}px`;
          target.after(host);
          const control = runtime.mountPrepared(host, prepared, { ...options, motion: true });
          const request = window.requestAnimationFrame;
          function update(view: MountedChart) {
            let scheduled = 0;
            window.requestAnimationFrame = callback => {
              scheduled++;
              return request.call(window, callback);
            };
            try {
              view.update(prepared);
              return scheduled;
            } finally {
              window.requestAnimationFrame = request;
            }
          }
          try {
            await control.settled();
            return { enabled: update(control), configured: update(chart) };
          } finally {
            control.dispose();
            control.free();
            host.remove();
          }
        };
        return chart;
      },
    }));
  });
}

async function checkNotebook(browser: Browser) {
  const notebook = join(evidence, "notebook");
  await mkdir(notebook, { recursive: true });
  const source = `import json
import richview_charts as rv
rows = json.loads('${JSON.stringify(fixtures[0].rows)}')
chart = rv.line(rows, x="date", y="share", color="country", title="CZ leads since March").theme("${presets.notebook}")
assert "0.287654321" not in chart.to_html()
chart
`;
  await writeFile(join(notebook, "market-share.ipynb"), JSON.stringify({
    nbformat: 4, nbformat_minor: 5,
    metadata: { kernelspec: { name: "python3", display_name: "Python 3", language: "python" } },
    cells: [source, 'chart.show(actions=["table", "png"], locale="cs-CZ", motion=False)'].map((source, index) => ({
      id: `chart-${index}`, cell_type: "code", source, execution_count: null, metadata: {}, outputs: [],
    })),
  }));
  const probe = createServer();
  probe.listen(0, "127.0.0.1");
  await once(probe, "listening");
  const port = (probe.address() as AddressInfo).port;
  await new Promise<void>(done => probe.close(() => done()));
  const token = randomBytes(24).toString("hex");
  const local = `http://127.0.0.1:${port}`;
  // Stop the enclosing npm project from overriding JupyterLab’s bundled Node scripts.
  await writeFile(join(dirname(python), "../package.json"), '{"type":"commonjs"}\n');
  const server = spawn(python, [
    "-m", "jupyterlab", "--no-browser", "--ServerApp.ip=127.0.0.1", `--ServerApp.port=${port}`,
    "--ServerApp.port_retries=0", `--ServerApp.root_dir=${notebook}`, "--ServerApp.terminals_enabled=False",
    "--LabApp.extension_manager=readonly",
  ], {
    cwd: notebook,
    env: {
      ...process.env,
      PATH: `${dirname(python)}:${process.env.PATH}`,
      JUPYTER_TOKEN: token,
      JUPYTER_CONFIG_DIR: join(evidence, "jupyter-config"),
      JUPYTER_RUNTIME_DIR: join(evidence, "jupyter-runtime"),
      IPYTHONDIR: join(evidence, "ipython"),
    },
    stdio: ["ignore", "ignore", "pipe"],
  });
  const exit = once(server, "exit");
  let log = "";
  server.stderr.on("data", chunk => { log = (log + String(chunk)).slice(-16000); });
  const page = await browser.newPage({ viewport: { width: 1150, height: 900 }, reducedMotion: "no-preference" });
  const errors = watchErrors(page);
  const consoleErrors: string[] = [];
  page.on("console", message => {
    if (message.type() === "error") consoleErrors.push(message.text().slice(0, 1000));
  });
  try {
    let ready = false;
    for (let attempt = 0; attempt < 150 && server.exitCode === null; attempt++) {
      ready = await fetch(`${local}/api/status`, { headers: { Authorization: `token ${token}` } })
        .then(response => response.ok, () => false);
      if (ready) break;
      await sleep(200);
    }
    assert.ok(ready, "JupyterLab did not start");
    await page.route(/^https?:/, route => new URL(route.request().url()).origin === local ? route.continue() : route.abort());
    await page.goto(`${local}/lab/tree/market-share.ipynb?token=${token}`);
    const cells = page.locator(".jp-Notebook .jp-CodeCell");
    async function runCell(index: number) {
      await cells.nth(index).locator(".jp-InputArea-editor").click({ timeout: 40_000 });
      await page.keyboard.press("Shift+Enter");
    }
    await runCell(0);
    const defaults = await checkPlot(page, "jupyter", presets.notebook);
    await observeNotebookMotion(page);
    await runCell(1);
    const configured = await checkPlot(page, "jupyter-configured", presets.notebook, 1);
    await assertActions(defaults, ["table", "png", "csv", "expand"]);
    await assertActions(configured, ["table", "png"]);
    await configured.getByRole("button", { name: "Table", exact: true }).press("Space");
    const table = configured.getByRole("table");
    await table.waitFor();
    assert.ok((await table.locator("td.num").allTextContents()).includes("0,201"), "Czech locale reaches the table");
    const motion = await page.evaluate(() => (window as unknown as MotionProbeWindow).probeChartMotion());
    assert.ok(motion.enabled > 0, "the matching chart with motion enabled requests an update frame");
    assert.equal(motion.configured, 0, "the notebook chart with motion disabled draws the update immediately");
    await defaults.getByRole("button", { name: "Expand", exact: true }).press("Enter");
    await page.locator(".jp-OutputArea dialog[open]").waitFor();
    await page.getByRole("button", { name: "Close", exact: true }).press("Enter");
    await page.locator(".jp-OutputArea dialog").waitFor({ state: "detached" });
    assert.deepEqual(errors, [], "Jupyter page errors");
    console.log("Chromium JupyterLab: the installed wheel drew default and configured widgets, applied locale and motion, and expanded inside the output");
  } catch (error) {
    await page.screenshot({ path: join(evidence, "jupyter-failure.png") }).catch(() => undefined);
    const output = await page.locator(".jp-OutputArea").allTextContents();
    const notes = log.split("\n").filter(line => line.length < 1200).slice(-30).join("\n");
    console.error(notes.replaceAll(token, "[test token]"), errors, consoleErrors, output);
    const message = error instanceof Error ? error.message : String(error);
    throw new Error(message.replaceAll(token, "[test token]"));
  } finally {
    await page.close();
    if (server.exitCode === null && server.signalCode === null) server.kill("SIGTERM");
    await exit;
  }
}
