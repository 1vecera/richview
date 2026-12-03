import assert from "node:assert/strict";
import { cp, mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { test } from "node:test";

test("shares one lazy runtime with other package copies and notebook cells", async () => {
  const temp = await mkdtemp(join(tmpdir(), "richview-charts-"));
  const originalObserver = globalThis.ResizeObserver;
  try {
    await cp(new URL("../dist/", import.meta.url), temp, { recursive: true });
    const lib = await import(pathToFileURL(join(temp, "index.js")).href) as typeof import("../src/index.js");
    const rows = [{ date: "2026-03-01", value: 7 }];
    const chart = lib.line(rows, { x: "date", y: "value" });
    assert.equal(chart.spec().type, "line");

    const wasm = join(temp, "wasm");
    await mkdir(wasm, { recursive: true });
    await cp(new URL("fixtures/fake-runtime.ts", import.meta.url), join(wasm, "richview_charts.js"));
    const fake = await import(pathToFileURL(join(wasm, "richview_charts.js")).href);
    assert.deepEqual(fake.calls, []);

    const element = { id: "chart" } as unknown as Element;
    const options = { theme: "air", actions: ["table", "png"] } as const;
    const [handle, findings] = await Promise.all([chart.mount(element, options), chart.validate()]);
    handle.update(rows);
    handle.resize();
    await handle.settled();
    assert.deepEqual(findings, handle.diagnostics());
    assert.equal("free" in handle, false);
    assert.equal(Symbol.dispose in handle, false);
    handle.dispose();
    handle.dispose();
    assert.deepEqual(fake.calls, [
      ["preload", chart.spec(), options], ["init"],
      ["mount", element, chart.spec(), rows, options], ["validate", chart.spec(), rows],
      ["update", rows], ["resize"], ["settled"], ["diagnostics"], ["dispose"], ["free"],
    ]);
    assert.deepEqual(findings, fake.findings);

    // A copy of the package has its own module state, just as a separately built app would.
    const copy = join(temp, "copy");
    await cp(new URL("../dist/", import.meta.url), copy, { recursive: true });
    const second = await import(pathToFileURL(join(copy, "index.js")).href) as typeof lib;
    const secondView = await second.mount(element, chart.spec(), rows);
    secondView.dispose();

    // Anywidget can evaluate the same module independently for different cells.
    const widgetSource = await readFile(new URL(
      "../../../bindings/python/src/richview_charts/_widget.mjs", import.meta.url,
    ), "utf8");
    const widgetUrl = "data:text/javascript;base64," + Buffer.from(widgetSource).toString("base64");
    globalThis.ResizeObserver = class {
      observe() {}
      unobserve() {}
      disconnect() {}
    };
    const prepare = { v: 1, payload: { projected: "fixture" }, diagnostics: [] };
    const widgetOptions = { actions: ["png"], motion: false };
    const fonts = { ["f".repeat(64)]: "data:font/woff2;base64,dGVzdA==" };
    const cells = ["first", "second"].map(async id => {
      const { default: widget } = await import(widgetUrl + "#" + id);
      const model = {
        get: (field: string) => ({
          prepared: JSON.stringify(prepare), options: widgetOptions, font_sources: fonts,
        } as Record<string, unknown>)[field],
        set: (field: string, value: unknown) => {
          assert.equal(field, "diagnostics");
          assert.deepEqual(value, fake.findings);
        },
        save_changes() {},
      };
      return widget.render({ model, el: { id } }) as Promise<() => void>;
    });
    for (const dispose of await Promise.all(cells)) dispose();
    assert.equal(fake.calls.filter(([name]: [string]) => name === "init").length, 1);
    const mounts = fake.calls.filter(([name]: [string]) => name === "mountPrepared");
    const fontCalls = fake.calls.filter(([name]: [string]) => name === "configureChartFonts");
    assert.deepEqual(fontCalls, [["configureChartFonts", fonts], ["configureChartFonts", fonts]]);
    for (const id of ["first", "second"]) {
      assert.deepEqual(mounts.find(([, target]: [string, { id: string }]) => target.id === id),
        ["mountPrepared", { id }, prepare, widgetOptions]);
    }
    assert.equal(fake.calls.filter(([name]: [string]) => name === "free").length, 4);
  } finally {
    globalThis.ResizeObserver = originalObserver;
    delete (globalThis as typeof globalThis & Record<symbol, unknown>)[Symbol.for("richview.charts.browser-runtime.v1")];
    await rm(temp, { recursive: true, force: true });
  }
});

test("uses the SVG runtime in Node without mounting a browser view", async () => {
  const temp = await mkdtemp(join(tmpdir(), "richview-svg-"));
  try {
    await cp(new URL("../dist/", import.meta.url), temp, { recursive: true });
    const wasm = join(temp, "wasm");
    await mkdir(wasm, { recursive: true });
    await cp(new URL("fixtures/fake-svg.ts", import.meta.url), join(wasm, "richview_charts_svg.js"));
    await writeFile(join(wasm, "richview_charts_svg_bg.wasm"), Uint8Array.of(7));
    const { renderSvg } = await import(pathToFileURL(join(temp, "svg.js")).href) as typeof import("../src/svg.js");
    const rows = [{ date: "2026-03-01", value: 7 }];
    const spec = { v: 1, type: "line", encoding: { x: "date", y: "value" } } as const;
    assert.equal(await renderSvg(spec, rows, { width: 640 }), '<svg width="640"></svg>');
    assert.equal(await renderSvg(spec, rows), '<svg width="800"></svg>');
  } finally {
    await rm(temp, { recursive: true, force: true });
  }
});
