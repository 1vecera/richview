import { mount } from "/richview/dist/index.js";
import { config, numeric, painted, series, target, track } from "./browser.mjs";
import { elapsedHour, paintPoints, utcTime } from "./dataset.mjs";
import { paintProbe } from "./pixels.mjs";
import { limits, lineSpec } from "./spec.mjs";
import { traceWasm } from "./timing.mjs";

const layout = config.has("layout") ? JSON.parse(config.get("layout"))
  : { width: 866, ratio: 2, x: 43, y: 22, w: 800, h: 400 };
target.style.width = `${layout.width}px`;
const { time, value } = series;
const number = text => Number(text.replace(/[\s,]/g, "").replace("−", "-"));
const breakdown = config.has("breakdown");
if (breakdown) traceWasm();

const canvas = () => target.querySelector(".rv-chart__canvas");
const bench = track({
  point(epoch, fraction = 0.5) {
    const box = canvas().getBoundingClientRect();
    return {
      x: box.x + layout.x + layout.w * (epoch - time[0]) / (time.at(-1) - time[0]),
      y: box.y + layout.y + layout.h * fraction,
    };
  },
  activate(epoch) {
    const point = bench.point(epoch);
    canvas().dispatchEvent(new PointerEvent("pointermove", {
      bubbles: true, pointerType: "mouse", clientX: point.x, clientY: point.y,
    }));
  },
  readout() {
    const tip = target.querySelector(".rv-chart__readout:not([hidden])");
    const head = tip?.querySelector(".rv-chart__readout-head")?.textContent?.trim();
    const value = tip?.querySelector(".rv-chart__readout-value")?.textContent;
    if (!head || !value) return null;
    return {
      time: numeric ? utcTime(number(head.replace(/^Hour\s+/, ""))) : Date.parse(`${head} UTC`),
      value: number(value),
    };
  },
  zoomed() { return Boolean(target.querySelector(".rv-chart__action--reset:not([hidden])")); },
});

async function draw(host) {
  const timing = {};
  const hour = numeric ? Int32Array.from(time, elapsedHour) : { kind: "timestamp-ms", values: time };
  const data = config.has("rows")
    ? Array.from(time, (epoch, index) => ({
      hour: numeric ? elapsedHour(epoch) : new Date(epoch).toISOString(),
      value: value[index],
    }))
    : { hour, value };
  timing.mountStart = performance.now();
  const view = await mount(host, lineSpec(layout.ratio, numeric), data, { locale: "en-GB", actions: ["reset"], motion: false });
  timing.mountReturn = performance.now();
  const failure = view.diagnostics().filter(diagnostic => diagnostic.level === "error");
  if (failure.length) throw failure;
  await view.settled();
  timing.rendererFinished = performance.now();
  await painted();
  const layer = host.querySelector(".rv-chart__canvas");
  if (!layer) throw new Error("The renderer did not mount a canvas");
  const origin = host.getBoundingClientRect();
  const box = layer.getBoundingClientRect();
  const first = time[0];
  const span = time.at(-1) - first;
  const witnesses = paintPoints(time.length, i => value[i], i => time[i]);
  const paint = paintProbe(host, layout.ink, witnesses, point => ({
    x: box.x - origin.x + layout.x + layout.w * (point.time - first) / span,
    y: box.y - origin.y + layout.y + layout.h * (limits[1] - point.value) / (limits[1] - limits[0]),
  }));
  return { view, timing, paint };
}

try {
  const { view, timing, paint } = await draw(target);
  bench.dispose = () => view.dispose();
  Object.assign(bench.status, timing);
  if (breakdown) {
    bench.warm = async () => {
      const host = document.createElement("div");
      host.style.width = target.style.width;
      target.after(host);
      const { view, timing, paint } = await draw(host);
      timing.frameReady = performance.now();
      bench.disposeWarm = () => view.dispose();
      return { timing, paint };
    };
  }
  bench.ready(paint);
} catch (error) {
  bench.failed(error);
}
