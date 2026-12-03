// Development browser host. Serve only the staged chart files on loopback.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { createServer } from "node:http";
import { mkdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { pathToFileURL } from "node:url";
import { chromium } from "playwright";

const staged = resolve(process.argv[2] ?? "dist/charts");
const evidence = resolve("tmp/charts-verification");
const glue = await readFile(resolve(staged, "richview_charts.js"), "utf8");
const fontPlan = JSON.parse(glue.match(/^const fontPlan = (.*);$/m)[1]);
const nativeHtml = await readFile(resolve(staged, "native.html"), "utf8");
const prepared = JSON.parse(nativeHtml.match(/<script id="prepared" type="application\/json">([^]*?)<\/script>/)[1]);
const files = new Map([
    ["/demo.html", "text/html"],
    ["/native.html", "text/html"],
    ["/richview_charts.js", "text/javascript"],
    ["/richview_charts_bg.wasm", "application/wasm"],
]);
const server = createServer(async (req, res) => {
    const path = req.url;
    const type = files.get(path) ?? (/^\/fonts\/[a-f0-9]{64}\.woff2$/.test(path) ? "font/woff2" : undefined);
    if (!type) {
        res.writeHead(404).end();
        return;
    }
    try {
        res.writeHead(200, { "Content-Type": type }).end(await readFile(resolve(staged, path.slice(1))));
    } catch {
        res.destroy();
    }
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
const base = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({
    headless: true,
    args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
});
await mkdir(evidence, { recursive: true });

async function pixels(page) {
    return page.locator("canvas").evaluate((canvas) => {
        const { data } = canvas.getContext("2d").getImageData(0, 0, canvas.width, canvas.height);
        let fingerprint = 0;
        const colours = new Set();
        for (let i = 0; i < data.length; i += 4) {
            const color = data[i] * 65536 + data[i + 1] * 256 + data[i + 2];
            if (data[i + 3]) colours.add(color);
            fingerprint = (fingerprint + color * (i % 247)) % 4294967291;
        }
        return { colours: colours.size, fingerprint, width: canvas.width };
    });
}

try {
    const page = await browser.newPage({ viewport: { width: 900, height: 700 }, reducedMotion: "reduce" });
    const errors = [];
    const fontRequests = [];
    page.on("pageerror", (error) => errors.push(error.message));
    page.on("request", (request) => {
        if (request.resourceType() === "font") fontRequests.push(request.url());
    });
    await page.goto(`${base}/demo.html`);
    await page.waitForFunction(() => document.getElementById("chart")?.dataset.ready === "true");
    const fonts = await page.evaluate(async () => {
        await window.demoChart.settled();
        const face = document.querySelector(".rv-chart__title");
        const resources = performance.getEntriesByType("resource");
        const wasm = resources.find(entry => entry.name.endsWith("_bg.wasm"));
        const loaded = [...document.fonts].filter(font => font.status === "loaded");
        return {
            caption: getComputedStyle(face).fontFamily,
            loaded: loaded.map(font => font.family.replaceAll('"', "")),
            distinctFaces: new Set(loaded.map(font => `${font.family}:${font.weight}:${font.unicodeRange}`)).size,
            overlap: Boolean(wasm && resources.some(entry =>
                entry.name.endsWith(".woff2") && entry.startTime < wasm.responseEnd)),
        };
    });
    assert.match(fonts.caption, /Space Grotesk/);
    assert.ok(fonts.loaded.includes("Geist Mono"), JSON.stringify(fonts));
    assert.ok(fonts.overlap, "the preset's font requests start before Wasm loading finishes");
    assert.equal(fonts.distinctFaces, fonts.loaded.length, "the mount adopts the registered faces");
    assert.deepEqual(
        [...fontRequests].sort(),
        fontPlan.air.map(id => `${base}/fonts/${id}.woff2`).sort(),
        "only the resolved theme's declared assets are loaded",
    );
    assert.equal(await page.locator("main [data-rv-payload]").count(), 0, "package mount keeps its chart in memory");
    const initial = await pixels(page);
    assert.ok(initial.colours > 4, "mount painted the chart through the real WebGL renderer");
    await page.screenshot({ path: resolve(evidence, "package-browser.png") });

    const table = page.getByRole("button", { name: "Table", exact: true });
    await table.press("Space");
    await page.getByRole("table").waitFor();
    assert.equal(await table.getAttribute("aria-pressed"), "true");
    await table.press("Space");
    await page.getByRole("table").waitFor({ state: "hidden" });
    for (const [label, extension] of [["CSV", ".csv"], ["Download PNG", ".png"]]) {
        const [download] = await Promise.all([
            page.waitForEvent("download"),
            page.getByRole("button", { name: label, exact: true }).click(),
        ]);
        assert.ok(download.suggestedFilename().endsWith(extension));
        assert.ok((await readFile(await download.path())).length > 16);
    }
    await page.getByRole("button", { name: "Expand", exact: true }).press("Enter");
    await page.locator("main dialog[open]").waitFor();
    assert.equal(await page.locator("body.rv-scroll-locked").count(), 0);
    await page.getByRole("button", { name: "Close", exact: true }).press("Enter");
    await page.locator("main dialog").waitFor({ state: "detached" });
    assert.equal(await page.locator(".rv-chart__action--reset").count(), 1);
    await page.evaluate(() => window.demoChart.settled());
    const beforeRejectedUpdate = await pixels(page);

    const mountOptions = await page.evaluate(async prepared => {
        const { mount, mountPrepared } = await import("/richview_charts.js");
        const spec = { v: 1, type: "bar", title: "Test", encoding: { x: "x", y: "y" } };
        const target = document.createElement("div");
        target.style.width = "800px";
        document.body.append(target);
        const rows = { x: ["a"], y: new Float64Array([12.5]) };
        const quiet = mount(target, spec, rows, { actions: false });
        const quietActions = target.querySelectorAll(".rv-chart__actions button").length;
        const figure = target.querySelector("figure");
        const inset = getComputedStyle(figure).paddingLeft;
        const frameWidth = figure.querySelector(".rv-chart__frame").clientWidth;
        quiet.dispose();
        const localized = mount(target, spec, rows, { actions: ["table"], locale: "cs-CZ" });
        target.querySelector(".rv-chart__action--table").click();
        const displayedValue = target.querySelector("tbody td.num")?.textContent;
        localized.dispose();
        let unknown;
        try {
            mountPrepared(target, prepared, { locale: "en-US" });
        } catch (errors) {
            unknown = errors;
        }
        const tableOnly = mountPrepared(target, prepared, { actions: ["table"] });
        const buttons = [...target.querySelectorAll(".rv-chart__actions button")].map(b => b.getAttribute("aria-label"));
        tableOnly.dispose();
        target.remove();
        return { quietActions, buttons, unknown, displayedValue, inset, frameWidth };
    }, prepared);
    assert.equal(mountOptions.quietActions, 0);
    assert.deepEqual(mountOptions.buttons, ["Table"]);
    assert.equal(mountOptions.displayedValue, "12,5");
    assert.equal(mountOptions.inset, "15px");
    assert.equal(mountOptions.frameWidth, 770);
    assert.equal(fontRequests.length, new Set(fontRequests).size, "the page requests each face once");
    assert.ok(mountOptions.unknown.some(d => d.code === "block.schema" && d.path === "options.locale"));

    const workspace = await page.evaluate(async () => {
        const { default: init, mount, mountPrepared } = await import("/richview_charts.js");
        const { memory } = await init();
        const target = document.createElement("div");
        const spec = { v: 1, type: "line", encoding: { x: "hour", y: "value" } };
        const rows = new Array(1_000_000);
        rows.toJSON = () => { throw new Error("the workspace check should precede JSON"); };
        const typed = {
            hour: { kind: "timestamp-ms", values: new Float64Array(rows.length) },
            value: new Int32Array(rows.length),
        };
        const before = memory.buffer.byteLength;
        const diagnostics = [
            () => mount(target, spec, typed),
            () => mount(target, spec, rows),
            () => mount(target, { ...spec, data: { inline: rows } }),
            () => mountPrepared(target, { v: 1, payload: { rows }, diagnostics: [] }),
            () => window.demoChart.update(typed),
        ].map(attempt => {
            try { attempt(); } catch (errors) { return errors[0]; }
        });
        return { diagnostics, grew: memory.buffer.byteLength !== before, mounted: target.childElementCount };
    });
    assert.deepEqual(workspace.diagnostics.map(d => d.path), [
        "chart.data", "chart.data", "chart.data.inline", "prepared.payload.rows", "chart.data",
    ]);
    assert.ok(workspace.diagnostics.every(d => d.level === "error" && d.code === "chart.failed"
        && d.tag === "chart" && d.line === undefined && /Wasm workspace limit/.test(d.message)));
    assert.equal(workspace.mounted, 0);
    assert.equal(workspace.grew, false, "refuse oversized data before growing Wasm memory");
    assert.deepEqual(await pixels(page), beforeRejectedUpdate, "a rejected large update preserves the chart");

    const rejected = await page.evaluate(() => {
        document.querySelector("main").append(Object.assign(document.createElement("p"), { id: "host-content" }));
        try {
            window.demoChart.update({ v: 99, type: "bar", encoding: { x: "month", y: "tickets" } });
        } catch (errors) {
            return errors;
        }
    });
    assert.ok(rejected.some((d) => d.code === "block.schema" && d.path === "chart.v"
        && d.line === undefined && d.tag === "chart"));
    assert.deepEqual(await pixels(page), beforeRejectedUpdate, "a rejected update preserves the original chart");

    await page.evaluate(async () => {
        window.demoChart.update([
            { month: "Feb", tickets: 120 },
            { month: "Mar", tickets: 195 },
            { month: "Apr", tickets: 140 },
        ]);
        await window.demoChart.settled();
    });
    assert.notEqual((await pixels(page)).fingerprint, initial.fingerprint, "updating rows redraws the plot");
    const rowUpdate = await pixels(page);
    await page.evaluate(async () => {
        window.demoChart.update({
            month: ["Feb", "Mar", "Apr"],
            tickets: new Int32Array([185, 140, 235]),
            type: ["group", "group", "group"],
        });
        await window.demoChart.settled();
    });
    assert.notEqual((await pixels(page)).fingerprint, rowUpdate.fingerprint, "typed columns update the plot");

    await page.evaluate(async () => {
        window.demoChart.update({
            v: 1, type: "bar", title: "March leads", encoding: { x: "month", y: "tickets" },
            theme: "air",
        });
        document.querySelector("main").style.width = "420px";
        window.demoChart.resize();
        await window.demoChart.settled();
    });
    assert.equal(await page.locator(".rv-chart__title").textContent(), "March leads");
    assert.ok((await pixels(page)).width < initial.width, "resize follows the caller's element");

    await page.evaluate(() => {
        window.demoChart.dispose();
        window.demoChart.dispose();
    });
    assert.equal(await page.locator("figure").count(), 0);
    assert.equal(await page.locator("#host-content").count(), 1);

    await page.evaluate(async () => {
        const { mount } = await import("/richview_charts.js");
        const x = Int32Array.from({ length: 600 }, (_, index) => index);
        const y = Float64Array.from(x, index => index === 0 ? 12.345678901 : 20 + index % 3);
        window.demoChart = mount(document.querySelector("main"), {
            v: 1, type: "line", title: "Indexed line", encoding: { x: "x", y: "y" },
        }, { x, y }, { motion: false });
        await window.demoChart.settled();
    });
    await page.getByRole("button", { name: "Expand", exact: true }).press("Enter");
    const dialog = page.locator("main dialog[open]");
    await dialog.locator("[data-rv-painted]").waitFor();
    assert.equal(await page.locator("main [data-rv-payload]").count(), 0, "expanded package chart shares its in-memory data");
    await dialog.locator(".rv-chart__frame").press("Home");
    assert.equal(await dialog.locator(".rv-chart__readout-value").first().textContent(), "12.3");
    await dialog.getByRole("button", { name: "Table", exact: true }).press("Enter");
    await dialog.getByRole("table").waitFor();
    assert.equal(await dialog.locator("tbody tr").first().locator("td").last().textContent(), "12.3");
    const [csv] = await Promise.all([
        page.waitForEvent("download"),
        dialog.getByRole("button", { name: "CSV", exact: true }).click(),
    ]);
    const lines = (await readFile(await csv.path(), "utf8")).trimEnd().split(/\r?\n/);
    assert.equal(lines.length, 601);
    assert.equal(lines[1], "0,12.3");
    await page.evaluate(() => window.demoChart.dispose());
    assert.equal(await page.locator("main figure, main dialog").count(), 0);
    assert.deepEqual(errors, []);

    const exports = [];
    const overviews = [];
    for (const deviceScaleFactor of [1, 2]) {
        const screen = await browser.newPage({ viewport: { width: 1000, height: 800 }, deviceScaleFactor, reducedMotion: "reduce" });
        try {
            await screen.goto(`${base}/demo.html`);
            await screen.waitForFunction(() => window.demoChart);
            await screen.evaluate(async () => {
                await window.demoChart.settled();
                window.demoChart.dispose();
                const { mount } = await import("/richview_charts.js");
                const host = document.querySelector("main");
                host.style.width = "883px";
                const x = Int32Array.from({ length: 12_000 }, (_, i) => i);
                const y = Int32Array.from(x, i => i % 31 + (i % 211 === 0 ? 180 : 0));
                window.demoChart = mount(host, {
                    v: 1, type: "line", title: "Dense PNG", encoding: { x: "x", y: "y" },
                    style: { curve: "linear" },
                }, { x, y }, { motion: false });
                await window.demoChart.settled();
            });
            const size = await screen.locator("canvas.rv-chart__canvas").evaluate(canvas => ({
                cssWidth: Number.parseFloat(canvas.style.width),
                backingWidth: canvas.width,
            }));
            assert.equal(size.backingWidth, Math.round(size.cssWidth * deviceScaleFactor));
            const [download] = await Promise.all([
                screen.waitForEvent("download"),
                screen.getByRole("button", { name: "Download PNG", exact: true }).click(),
            ]);
            const bytes = await readFile(await download.path());
            assert.equal(bytes.subarray(1, 4).toString(), "PNG");
            assert.equal(bytes.readUInt32BE(16), Math.round(size.cssWidth * 2));
            exports.push({ width: size.cssWidth, sha256: createHash("sha256").update(bytes).digest("hex") });
            await screen.locator(".rv-chart__frame").press("=");
            const overview = screen.locator(".rv-chart__overview");
            const overviewState = () => overview.evaluate(node => ({
                paths: [...node.querySelectorAll("svg path")].map(path => path.getAttribute("d")),
                window: node.querySelector("[role=slider]")?.getAttribute("aria-valuetext"),
            }));
            const zoomed = await overviewState();
            assert.ok(zoomed.paths.length > 0 && zoomed.window);
            if (deviceScaleFactor === 1) {
                const session = await screen.context().newCDPSession(screen);
                await session.send("Emulation.setDeviceMetricsOverride", {
                    width: 1000, height: 800, deviceScaleFactor: 2, mobile: false,
                });
                await screen.evaluate(async () => {
                    window.demoChart.resize();
                    await window.demoChart.settled();
                });
                const resized = await screen.locator("canvas.rv-chart__canvas")
                    .evaluate(canvas => ({ width: canvas.width, cssWidth: Number.parseFloat(canvas.style.width) }));
                assert.equal(resized.cssWidth, size.cssWidth);
                assert.equal(resized.width, Math.round(size.cssWidth * 2));
                assert.deepEqual(await overviewState(), zoomed);
            }
            overviews.push(zoomed);
        } finally {
            await screen.close();
        }
    }
    assert.deepEqual(exports[0], exports[1], "the dense 2× PNG is identical on 1× and 2× screens");
    assert.deepEqual(overviews[0], overviews[1], "the overview keeps the same paths and window at both ratios");
    console.log("Dense PNG SHA-256 agrees at screen DPR 1 and 2", exports[0].sha256);

    const grid = await browser.newPage({ viewport: { width: 1000, height: 800 }, reducedMotion: "reduce" });
    await grid.goto(`${base}/demo.html`);
    await grid.waitForFunction(() => window.demoChart);
    const gridUpdate = await grid.evaluate(async () => {
        await window.demoChart.settled();
        window.demoChart.dispose();
        const { mount } = await import("/richview_charts.js");
        const host = document.createElement("section");
        document.body.appendChild(host);
        host.style.cssText = "width:800px;display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr))";
        const spec = {
            v: 1, type: "line", title: "Grid line", encoding: { x: "x", y: "y" },
            style: { curve: "linear", points: "m4" },
        };
        const x = Int32Array.from({ length: 1_100 }, (_, i) => i);
        const y = Int32Array.from(x, () => 10);
        const chart = mount(host, spec, { x, y }, { motion: false });
        await chart.settled();
        const snapshot = () => ({
            width: host.querySelector("canvas").width,
            title: host.querySelector(".rv-chart__title").textContent,
            diagnostics: chart.diagnostics(),
        });
        const cold = snapshot();
        chart.update(spec);
        const beforeResize = snapshot();
        await chart.settled();
        const updated = snapshot();
        chart.update({ v: 1, type: "scatter", title: "Grid scatter", encoding: { x: "x", y: "y" } });
        await chart.settled();
        const scatter = snapshot();
        const root = host.querySelector("[data-rv-chart-scope]");
        let rejected = false;
        try {
            chart.update({ v: 1, type: "scatter", title: "Invalid", encoding: { x: "absent", y: "y" } });
        } catch {
            rejected = true;
        }
        const afterFailure = snapshot();
        const frame = host.querySelector(".rv-chart__frame");
        frame.focus();
        const focusWasOnFrame = document.activeElement === frame;
        const getContext = HTMLCanvasElement.prototype.getContext;
        let mountRejected = false;
        try {
            HTMLCanvasElement.prototype.getContext = function (kind, ...args) {
                if (kind === "2d" && this.classList.contains("rv-chart__canvas")) {
                    throw new Error("Cannot create replacement canvas");
                }
                return getContext.call(this, kind, ...args);
            };
            chart.update(spec);
        } catch {
            mountRejected = true;
        } finally {
            HTMLCanvasElement.prototype.getContext = getContext;
        }
        const focusRestoredAfterMountFailure = document.activeElement === frame;
        const expand = host.querySelector(".rv-chart__action--expand");
        expand.click();
        const modal = document.querySelector("dialog:modal");
        if (!modal) throw new Error("Expand did not open a modal dialog");
        const beforeModalFailure = host.querySelector("[data-rv-chart-scope]");
        let modalUpdateRejected = false;
        try {
            HTMLCanvasElement.prototype.getContext = function (kind, ...args) {
                if (kind === "2d" && this.classList.contains("rv-chart__canvas")) {
                    throw new Error("Cannot create replacement canvas");
                }
                return getContext.call(this, kind, ...args);
            };
            chart.update(spec);
        } catch {
            modalUpdateRejected = true;
        } finally {
            HTMLCanvasElement.prototype.getContext = getContext;
        }
        const modalRollback = {
            rejected: modalUpdateRejected,
            restoredRoot: beforeModalFailure === host.querySelector("[data-rv-chart-scope]"),
            sameModal: modal === document.querySelector("dialog:modal"),
            modalOpen: modal.matches(":modal"),
            focusInside: modal.contains(document.activeElement),
        };
        return {
            cold, beforeResize, updated, scatter, rejected, afterFailure, mountRejected,
            retained: root === host.querySelector("[data-rv-chart-scope]"),
            focusWasOnFrame,
            restoredFocus: focusRestoredAfterMountFailure,
            afterMountFailure: snapshot(), modalRollback,
        };
    });
    assert.ok(gridUpdate.cold.width > 700, "there is one chart track in the 800px grid");
    assert.deepEqual(gridUpdate.beforeResize, gridUpdate.cold, "update measures the same final track as a cold mount");
    assert.deepEqual(gridUpdate.updated, gridUpdate.cold);
    assert.equal(gridUpdate.scatter.title, "Grid scatter");
    assert.equal(gridUpdate.scatter.width, gridUpdate.cold.width);
    assert.ok(gridUpdate.focusWasOnFrame, "the rollback check starts with focus inside the old frame");
    assert.ok(gridUpdate.rejected && gridUpdate.mountRejected && gridUpdate.retained && gridUpdate.restoredFocus,
        JSON.stringify({
            rejected: gridUpdate.rejected,
            mountRejected: gridUpdate.mountRejected,
            retained: gridUpdate.retained,
            focusWasOnFrame: gridUpdate.focusWasOnFrame,
            restoredFocus: gridUpdate.restoredFocus,
        }));
    assert.deepEqual(gridUpdate.afterFailure, gridUpdate.scatter);
    assert.deepEqual(gridUpdate.afterMountFailure, gridUpdate.scatter);
    assert.deepEqual(gridUpdate.modalRollback, {
        rejected: true, restoredRoot: true, sameModal: true, modalOpen: true, focusInside: true,
    }, "a failed update restores the old chart and its open Expand dialog");
    await grid.close();

    const hidden = await browser.newPage({ viewport: { width: 900, height: 700 }, reducedMotion: "reduce" });
    const discardedDownloads = [];
    hidden.on("download", download => discardedDownloads.push(download.suggestedFilename()));
    await hidden.route("**/settlement.html", route => route.fulfill({
        contentType: "text/html",
        body: '<!doctype html><main id="discarded"></main><main id="survivor"></main>',
    }));
    await hidden.addInitScript(() => {
        window.chartsHidden = false;
        window.shadersReady = false;
        window.clockAdvance = 0;
        Object.defineProperty(document, "hidden", { get: () => window.chartsHidden });
        let frame = 0;
        window.requestAnimationFrame = () => ++frame;
        window.cancelAnimationFrame = () => {};
        const now = Performance.prototype.now;
        Performance.prototype.now = function () { return now.call(this) + window.clockAdvance; };
        const gl = WebGL2RenderingContext.prototype;
        const extension = gl.getExtension;
        const parameter = gl.getProgramParameter;
        gl.getExtension = function (name) {
            return name === "KHR_parallel_shader_compile" ? {} : extension.call(this, name);
        };
        gl.getProgramParameter = function (program, name) {
            return name === 0x91b1 ? window.shadersReady : parameter.call(this, program, name);
        };
    });
    await hidden.goto(`${base}/settlement.html`);
    const held = await hidden.evaluate(async () => {
        const { default: init, mount } = await import("/richview_charts.js");
        await init();
        const spec = { v: 1, type: "line", title: "Hidden tab", encoding: { x: "x", y: "y" } };
        const rows = [{ x: 1, y: 1 }, { x: 2, y: 4 }];
        const discardedRoot = document.getElementById("discarded");
        const survivorRoot = document.getElementById("survivor");
        const discarded = mount(discardedRoot, spec, rows, { motion: false });
        const survivor = mount(survivorRoot, spec, rows, { motion: false });
        const pending = promise => Promise.race([
            promise,
            new Promise((_, reject) => setTimeout(() => reject(new Error("Hidden chart did not complete")), 3000)),
        ]);
        const old = discardedRoot.querySelector("canvas");
        const before = old.toDataURL();
        const removed = discarded.settled();
        const timedOut = survivor.settled().then(() => null, findings => findings);
        discardedRoot.querySelector(".rv-chart__action--png").click();
        window.chartsHidden = true;
        discarded.dispose();
        await pending(removed);
        const disposedWhilePending = !window.shadersReady && !discardedRoot.querySelector("figure");
        window.clockAdvance = 31_000;
        const findings = await pending(timedOut);
        window.clockAdvance = 0;
        const surviving = survivor.settled();
        window.shadersReady = true;
        await pending(surviving);
        return {
            disposedWhilePending,
            findings,
            painted: Boolean(survivorRoot.querySelector("[data-rv-painted]")),
            discardedCanvasChanged: old.toDataURL() !== before,
        };
    });
    assert.ok(held.disposedWhilePending && held.painted);
    assert.equal(held.findings[0].message, "The chart did not settle");
    assert.equal(held.discardedCanvasChanged, false);
    assert.deepEqual(discardedDownloads, []);
    await hidden.close();

    // The host can clip its children. The same anchored, styled readout fits inside it.
    const narrow = await browser.newPage({ viewport: { width: 360, height: 320 }, reducedMotion: "reduce" });
    await narrow.goto(`${base}/demo.html`);
    await narrow.waitForFunction(() => window.demoChart);
    const line = JSON.parse(await readFile("fixtures/charts/line/spec.json", "utf8"));
    const lineRows = JSON.parse(await readFile("fixtures/charts/line/data.json", "utf8"));
    await narrow.evaluate(async ({ spec, rows }) => {
        await window.demoChart.settled();
        window.demoChart.dispose();
        const { mount } = await import("/richview_charts.js");
        const host = document.querySelector("main");
        document.body.style.cssText = "width:360px;margin:0;padding:0";
        host.style.overflow = "hidden";
        window.demoChart = mount(host, { ...spec, theme: "sleek" }, rows);
        await window.demoChart.settled();
        const outsider = document.createElement("p");
        outsider.className = "rv-chart__readout";
        outsider.id = "host-readout";
        host.after(outsider);
    }, { spec: line, rows: lineRows });
    await narrow.locator("canvas").hover({ position: { x: 175, y: 48 } });
    await narrow.evaluate(() => window.demoChart.settled());
    const readout = await narrow.locator("figure .rv-chart__readout").evaluate(node => {
        const box = node.getBoundingClientRect();
        const host = node.closest("main").getBoundingClientRect();
        const row = node.querySelector(".rv-chart__readout-line");
        return {
            anchored: getComputedStyle(node).top === "0px" && getComputedStyle(node).left === "0px",
            bounded: box.width > 0 && box.height > 0 && box.left >= host.left
                && box.right <= Math.min(host.right, innerWidth)
                && box.top >= Math.max(0, host.top)
                && box.bottom <= Math.min(host.bottom, innerHeight),
            rowLayout: row && getComputedStyle(row).display,
            outside: getComputedStyle(document.getElementById("host-readout")).position,
        };
    });
    assert.deepEqual(readout, { anchored: true, bounded: true, rowLayout: "flex", outside: "static" });
    await narrow.getByRole("button", { name: "Table", exact: true }).press("Enter");
    const headers = await narrow.getByRole("columnheader").allTextContents();
    assert.deepEqual(headers.map(name => name.trim().toLowerCase()), ["date", "country", "share"]);
    await narrow.close();

    assert.ok(!nativeHtml.includes("0.287654321"), "the native export omits unprojected values");
    const embedded = await browser.newPage({ viewport: { width: 900, height: 700 }, reducedMotion: "reduce" });
    const requests = [];
    embedded.on("request", (req) => requests.push(req.url()));
    await embedded.goto(`${base}/native.html`);
    await embedded.locator("canvas").waitFor();
    for (let attempt = 0; (await pixels(embedded)).colours <= 4 && attempt < 20; attempt++) {
        await sleep(100);
    }
    assert.ok((await pixels(embedded)).colours > 4, "the native HTML drew its prepared chart");
    assert.deepEqual(requests, [`${base}/native.html`], "the native HTML has its runtime inline");
    console.log("Chromium: mount, keyboard Table, CSV, PNG, Expand, action lists, locale, updates, resize, disposal, and native HTML passed");
} finally {
    await browser.close();
    await new Promise((done, fail) => server.close((error) => error ? fail(error) : done()));
}

const { initSync, renderSvg, validate } = await import(pathToFileURL(resolve(staged, "svg/richview_charts_svg.js")));
initSync({ module: await readFile(resolve(staged, "svg/richview_charts_svg_bg.wasm")) });
for (const name of ["line", "bar", "scatter"]) {
    const read = (file) => readFile(resolve("fixtures/charts", name, file), "utf8");
    const spec = JSON.parse(await read("spec.json"));
    const data = JSON.parse(await read("data.json"));
    assert.deepEqual(validate(spec, data), JSON.parse(await read("diagnostics.json")), name);
    assert.equal(renderSvg(spec, data, { width: 800 }), await read("chart.svg"), name);
}
console.log("Node: all three diagnostics and SVG files match native Rust byte for byte");

const timeSpec = { v: 1, type: "line", title: "UTC readings", encoding: { x: "hour", y: "count" } };
const times = [-3_600_000, 0, 3_600_000];
const totals = [12, 31, 24];
const timeRows = times.map((hour, index) => ({ hour: new Date(hour).toISOString(), count: totals[index] }));
const svgOptions = { width: 800, embedFonts: false };
for (const count of [new Float64Array(totals), new Int32Array(totals), new BigInt64Array(totals.map(BigInt))]) {
    const cols = { hour: { kind: "timestamp-ms", values: new BigInt64Array(times.map(BigInt)) }, count };
    Object.defineProperty(cols, "toJSON", { value() { throw new Error("typed columns must not be JSON-stringified"); } });
    assert.deepEqual(validate(timeSpec, cols), validate(timeSpec, timeRows));
    assert.equal(renderSvg(timeSpec, cols, svgOptions), renderSvg(timeSpec, timeRows, svgOptions));
}
assert.ok(validate(timeSpec, {
    hour: { kind: "timestamp-ms", values: new Float64Array([0.1]) },
    count: new Int32Array([1]),
}).some(d => d.code === "data.inline" && d.path === "columns[0][0]"));
assert.ok(validate(timeSpec, {
    hour: new Int32Array([0, 1]),
    count: new Int32Array([1]),
}).some(d => d.code === "data.inline" && d.path === "columns[1]"));
assert.ok(validate(timeSpec, { hour: new Int32Array(1_000_001) })
    .some(d => d.code === "data.inline" && d.path === "chart.data"));
console.log("Node: typed column SVGs and diagnostics match row ingress. Timestamp and dimension errors are registered.");
