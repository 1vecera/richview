// Host reason (ARC-03): exercise the native, server Wasm and browser chart packages with the docs cohort.
import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { chromium } from "playwright";
import { serveStatic } from "../../../../scripts/browser-harness.ts";

const directory = resolve(process.argv[2] ?? "tmp/chart-docs-conformance");
const staged = resolve(process.argv[3] ?? "dist/charts");
const json = async file => JSON.parse(await readFile(file, "utf8"));
const types = await json(join(directory, "types.json"));
const { width, themes } = await json(join(directory, "matrix.json"));
const pictures = join(directory, "pictures");
const readFixture = kind => json(join(directory, `${kind}.json`));
const moduleAt = path => import(pathToFileURL(path));
const svg = await moduleAt(join(staged, "svg/richview_charts_svg.js"));
await svg.default({ module_or_path: await readFile(join(staged, "svg/richview_charts_svg_bg.wasm")) });
const serializeError = error => Array.isArray(error) ? error : String(error.stack ?? error);

async function compareSvg(kind, theme, spec, rows, native) {
    const actual = {};
    try {
        actual.validated = svg.validate(spec, rows);
    } catch (error) {
        actual.validationError = serializeError(error);
    }
    try {
        const image = svg.renderSvg(spec, rows, { width });
        actual.ok = true;
        actual.bytes = Buffer.byteLength(image);
        if (native.svg?.ok) {
            const expected = await readFile(join(directory, "native", theme, `${kind}.svg`));
            const received = Buffer.from(image);
            actual.identical = received.equals(expected);
            if (!actual.identical) {
                let position = 0;
                while (position < Math.min(received.length, expected.length)
                    && received[position] === expected[position]) position++;
                actual.difference = {
                    position, nativeBytes: expected.length, wasmBytes: received.length,
                    native: expected.subarray(position, position + 80).toString(),
                    wasm: received.subarray(position, position + 80).toString(),
                };
            }
        }
    } catch (error) {
        actual.ok = false;
        actual.error = serializeError(error);
    }
    try {
        assert.ok(!actual.validationError);
        assert.deepEqual(actual.validated, native.diagnostics ?? native.table);
        actual.validationParity = true;
    } catch {
        actual.validationParity = false;
    }
    return actual;
}

async function mountExample(page, spec, rows, theme, kind) {
    const mounted = await page.evaluate(async ({ spec, rows }) => {
        const host = document.querySelector("main");
        try {
            window.chart = window.charts.mount(host, spec, rows, { motion: false });
            const diagnostics = window.chart.diagnostics();
            await window.chart.settled();
            const canvas = host.querySelector("canvas");
            const width = canvas?.width ?? 0;
            const height = canvas?.height ?? 0;
            const data = width && height ? canvas.getContext("2d").getImageData(0, 0, width, height).data : [];
            const colors = new Set();
            for (let i = 0; i < data.length && colors.size < 8; i += 4) {
                if (data[i + 3]) colors.add(`${data[i]},${data[i + 1]},${data[i + 2]},${data[i + 3]}`);
            }
            const reset = host.querySelector(".rv-chart__action--reset");
            const resetStyle = reset && getComputedStyle(reset);
            const frame = host.querySelector(".rv-chart__frame");
            const note = host.querySelector(".rv-chart__method");
            const legend = host.querySelector(".rv-chart__legend");
            const outer = host.getBoundingClientRect();
            const noteRange = new Range();
            if (note) noteRange.selectNodeContents(note);
            const domTextOutside = [];
            for (const element of host.querySelectorAll([
                ".rv-chart__title", ".rv-chart__subtitle", ".rv-chart__method",
                ".rv-chart__legend-name", ".rv-chart__notice", ".rv-chart__hint",
                ".rv-chart__controls label", ".rv-chart__controls button",
            ].join(","))) {
                if (!element.checkVisibility({ visibilityProperty: true })) continue;
                const range = new Range();
                range.selectNodeContents(element);
                for (const rect of range.getClientRects()) {
                    if (rect.left < outer.left - 0.5 || rect.right > outer.right + 0.5
                        || rect.top < outer.top - 0.5 || rect.bottom > outer.bottom + 0.5) {
                        domTextOutside.push({
                            text: element.textContent.trim(), bounds: [
                                rect.left - outer.left, rect.top - outer.top, rect.width, rect.height,
                            ],
                        });
                    }
                }
            }
            return {
                diagnostics, width, height, colors: colors.size,
                painted: Boolean(host.querySelector("[data-rv-painted]")) && colors.size > 1,
                outerWidth: outer.width,
                frameWidth: frame?.clientWidth,
                domTextOutside,
                method: note?.getClientRects().length ? note.textContent.trim() : null,
                methodLines: new Set([...noteRange.getClientRects()].map(rect => rect.top)).size,
                methodSize: note ? Number.parseFloat(getComputedStyle(note).fontSize) : null,
                legend: legend?.getClientRects().length ? {
                    position: frame.compareDocumentPosition(legend) & Node.DOCUMENT_POSITION_FOLLOWING
                        ? "below" : "above",
                    entries: [...legend.querySelectorAll(".rv-chart__legend-entry")].map(entry => {
                        const swatch = entry.querySelector(".rv-chart__swatch");
                        return {
                            name: entry.querySelector(".rv-chart__legend-name").textContent,
                            x: entry.getBoundingClientRect().left - outer.left,
                            shape: ["square", "line", "dot"].find(shape => swatch.classList.contains(`rv-chart__swatch--${shape}`)),
                            cue: swatch.querySelector("svg")?.querySelectorAll("path, rect, circle").length ?? 0,
                        };
                    }),
                } : null,
                reset: reset && {
                    name: reset.getAttribute("aria-label"),
                    width: reset.getBoundingClientRect().width,
                    hidden: resetStyle.visibility === "hidden" || resetStyle.display === "none",
                    gap: getComputedStyle(reset.parentElement).columnGap,
                },
            };
        } catch (error) {
            return { error: Array.isArray(error) ? error : String(error.stack ?? error) };
        }
    }, { spec, rows });
    try {
        if (mounted.painted) {
            assert.equal(mounted.outerWidth, width);
            const png = join(pictures, theme, `${kind}.png`);
            await mkdir(dirname(png), { recursive: true });
            await page.locator("main").screenshot({ path: png, timeout: 10000 });
            mounted.picture = png;
        }
    } finally {
        mounted.disposed = await page.evaluate(() => {
            if (!window.chart) return null;
            window.chart.dispose();
            window.chart = undefined;
            const host = document.querySelector("main");
            return host.children.length === 1 && host.firstElementChild.id === "sentinel";
        });
    }
    return mounted;
}

async function inspectExports(page, kind, theme, mounted, native) {
    const renderings = [];
    const folder = join(directory, "native", theme);
    if (native.svg?.ok) {
        renderings.push({ format: "svg", source: await readFile(join(folder, `${kind}.svg`), "utf8") });
    }
    if (native.png?.ok) {
        renderings.push({
            format: "png", source: await readFile(join(folder, `${kind}-raster.svg`), "utf8"),
            image: `/fixture/native/${theme}/${kind}.png`,
        });
    }
    const actual = await page.evaluate(async renderings => {
        const words = text => text.replace(/\s+/gu, " ").replace(/-\s+/gu, "-").trim();
        const content = element => words([...element.querySelectorAll("text")].map(t => t.textContent).join(" "));
        const output = {};
        const slot = document.createElement("div");
        slot.style.cssText = "position:absolute;left:-100000px;top:0;visibility:hidden";
        document.body.append(slot);
        try {
            for (const { format, source, image } of renderings) {
                const root = document.importNode(new DOMParser().parseFromString(source, "image/svg+xml").documentElement, true);
                slot.replaceChildren(root);
                const plot = root.querySelector(":scope > svg");
                const note = root.querySelector(":scope > [data-rv-export='method']");
                const legend = root.querySelector(":scope > [data-rv-export='legend']");
                let context;
                let bitmap;
                if (image && (note || legend)) {
                    bitmap = await createImageBitmap(await (await fetch(image)).blob());
                    const canvas = new OffscreenCanvas(bitmap.width, bitmap.height);
                    context = canvas.getContext("2d");
                    context.drawImage(bitmap, 0, 0);
                }
                const ink = element => {
                    const box = element.getBBox();
                    const viewport = root.viewBox.baseVal;
                    if (box.width <= 0 || box.height <= 0 || box.x < 0 || box.y < 0
                        || box.x + box.width > viewport.width || box.y + box.height > viewport.height) return false;
                    if (!context) return true;
                    const sx = bitmap.width / viewport.width;
                    const sy = bitmap.height / viewport.height;
                    const pixels = context.getImageData(Math.floor(box.x * sx), Math.floor(box.y * sy),
                        Math.ceil(box.width * sx) + 1, Math.ceil(box.height * sy) + 1).data;
                    const background = context.getImageData(0, 0, 1, 1).data;
                    return pixels.some((channel, i) => channel !== background[i % 4]);
                };
                const position = node => {
                    const box = node.getBBox();
                    const top = Number(plot.getAttribute("y"));
                    const bottom = top + Number(plot.getAttribute("height"));
                    if (box.y + box.height <= top + 0.1) return "above";
                    if (box.y >= bottom - 0.1) return "below";
                    return "overlap";
                };
                output[format] = {
                    method: note ? {
                        text: content(note), position: position(note),
                        lines: note.querySelectorAll("text").length,
                        size: Number(note.querySelector("text")?.getAttribute("font-size")),
                        ink: [...note.querySelectorAll("text")].every(ink),
                    } : null,
                    legend: legend ? {
                        position: position(legend),
                        entries: [...legend.querySelectorAll("[data-rv-swatch]")].map(entry => {
                            const shape = entry.getAttribute("data-rv-swatch");
                            const swatch = entry.firstElementChild;
                            const cue = swatch.localName === "svg"
                                ? [...swatch.querySelectorAll("path, rect, circle")].filter(part => !part.closest("defs")).length : 0;
                            const x = swatch.localName === "circle"
                                ? Number(swatch.getAttribute("cx")) - Number(swatch.getAttribute("r"))
                                : Number(swatch.getAttribute("x"));
                            return {
                                name: content(entry), shape, cue, x,
                                ink: (cue > 0 || swatch.localName === (shape === "dot" ? "circle" : "rect"))
                                    && [...entry.querySelectorAll("text")].every(ink),
                            };
                        }),
                    } : null,
                };
                bitmap?.close();
            }
        } finally {
            slot.remove();
        }
        return output;
    }, renderings);
    const normalize = value => value.replace(/\s+/gu, " ").replace(/-\s+/gu, "-").trim();
    for (const rendering of Object.values(actual)) {
        rendering.methodParity = mounted.method
            ? rendering.method?.text === normalize(mounted.method) && rendering.method.position === "below" && rendering.method.ink
                && rendering.method.lines === mounted.methodLines
                // SVG writes CSS pixel sizes to two decimal places.
                && Math.abs(rendering.method.size - mounted.methodSize) <= 0.01
            : !rendering.method;
        const legend = rendering.legend;
        const expected = mounted.legend;
        rendering.legendParity = expected ? legend?.position === expected.position
            && legend.entries.length === expected.entries.length
            && legend.entries.every((entry, i) => entry.ink && entry.name === normalize(expected.entries[i].name)
                && entry.shape === expected.entries[i].shape && entry.cue === expected.entries[i].cue
                && Math.abs(entry.x - expected.entries[i].x) <= 1)
            : !legend;
    }
    return actual;
}

const comparable = ({ level, code, message }) => JSON.stringify([level, code, message]);
const moreThanInfo = d => d.level === "warning" || d.level === "error";
const plotTextFactors = new Map([["ledger", 0.9], ["signal", 1.1]]);
const plotTextWarnings = new Set(["chart.label-collision", "chart.label-unfit"]);

async function comparePlotThemes(kind, preset, factor) {
    const name = `${kind}-payload.json`;
    const report = await json(join(directory, "report", preset, name));
    const native = await json(join(directory, "native", preset, name));
    const { size: reportSize, ...reportTokens } = report.theme;
    const { size: packageSize, ...packageTokens } = native.theme;
    return {
        reportSize, packageSize, factor,
        pass: packageSize === reportSize * factor && isDeepStrictEqual(packageTokens, reportTokens),
    };
}

const passes = ({ native, server, browser, report, exports }) =>
    report.checked && report.charts === 1 && native.valid && native.svg?.ok && native.png?.ok
    && server.identical && server.validationParity
    && browser.painted && browser.disposed && !browser.extraDiagnostics.length && !browser.pageErrors.length
    && browser.resetParity && browser.plotTheme.pass && (width !== 360 || !browser.domTextOutside.length)
    && [exports.svg, exports.png].every(result => result?.methodParity && result.legendParity);
const rows = [];
const landing = join(directory, "mount.html");
await writeFile(landing, `<!doctype html><meta charset="utf-8"><style>body{margin:0}main{width:${width}px}</style><main><span hidden id="sentinel"></span></main>`);
const server = await serveStatic({ "/chart/": staged, "/fixture/": directory });
const browser = await chromium.launch({
    headless: true,
    // Compare the face's CSS-pixel advances without Linux's device-specific font hinting.
    args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--font-render-hinting=none"],
});
try {
    const page = await browser.newPage({ viewport: { width: width === 360 ? width : width + 60, height: 900 }, deviceScaleFactor: 1, reducedMotion: "reduce" });
    const faults = [];
    page.on("pageerror", error => faults.push(String(error)));
    await page.goto(`${server.base}/fixture/mount.html`);
    await page.evaluate(async () => {
        window.charts = await import("/chart/richview_charts.js");
        await window.charts.default();
    });
    for (const kind of types) {
        const fixture = await readFixture(kind);
        for (const theme of themes) {
            const spec = { ...fixture.spec, theme: { preset: theme } };
            const native = await json(join(directory, "native", theme, `${kind}.json`));
            const report = fixture.report[theme];
            const start = faults.length;
            const server = await compareSvg(kind, theme, spec, fixture.rows, native);
            const browser = await mountExample(page, spec, fixture.rows, theme, kind)
                .catch(error => ({ error: serializeError(error) }));
            browser.pageErrors = faults.slice(start);
            const factor = plotTextFactors.get(theme) ?? 1;
            browser.plotTheme = await comparePlotThemes(kind, theme, factor)
                .catch(error => ({ pass: false, error: serializeError(error) }));
            const extra = (browser.diagnostics ?? []).filter(moreThanInfo)
                .filter(diagnostic => !report.diagnostics.some(item => comparable(item) === comparable(diagnostic)));
            // Only exceptions caused by plot-label fit at the package's size, confirmed by its native renderer.
            browser.plotTextWarnings = extra.filter(diagnostic => factor !== 1 && diagnostic.level === "warning"
                && plotTextWarnings.has(diagnostic.code)
                && native.matrixDiagnostics?.some(item => comparable(item) === comparable(diagnostic)));
            browser.extraDiagnostics = extra.filter(diagnostic => !browser.plotTextWarnings.includes(diagnostic));
            browser.resetParity = report.reset
                ? browser.reset?.hidden && browser.reset.width > 0
                    && browser.reset.name === (report.reset === "view" ? "Reset view" : "Reset zoom")
                : !browser.reset?.width;
            const exports = await inspectExports(page, kind, theme, browser, native);
            rows.push({ kind, theme, source: fixture.source, line: fixture.line, native, server, browser, report, exports });
        }
        console.log(`${kind}: ${rows.slice(-themes.length).map(r =>
            `${r.theme} native=${r.native.valid && r.native.svg?.ok} png=${r.native.png?.ok} svg=${r.server.identical} browser=${r.browser.painted}`).join(" | ")}`);
    }
    await writeFile(join(directory, "results.json"), JSON.stringify({ width, browser: browser.version(), rows }, null, 2));
    const failures = rows.filter(row => !passes(row));
    console.log(`${rows.length - failures.length} / ${rows.length} preset cases passed`);
    if (failures.length) process.exitCode = 1;
} finally {
    await browser.close();
    await server.close();
}
