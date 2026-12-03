import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { elapsedHour, observations } from "./dataset.mjs";
import { lineSpec, plot } from "./spec.mjs";

function plotFromSvg(svg) {
  const clip = svg.match(/<clipPath id="rvc0"><rect x="([^"]*)" y="([^"]*)" width="([^"]*)" height="([^"]*)"/);
  const clipped = [...svg.matchAll(/<g clip-path="url\(#rvc0\)">([\s\S]*?)<\/g>/g)];
  const strokes = clipped.flatMap(([, body]) =>
    [...body.matchAll(/<path d="([^"]*)"[^>]*?stroke="([^"]+)" stroke-width="([^"]+)"/g)]);
  const line = strokes.sort((left, right) => right[1].length - left[1].length)[0];
  if (!clip || !line) throw new Error("Cannot identify the chart's plot and line ink in its SVG");
  const [x, y, w, h] = clip.slice(1).map(Number);
  const [, , ink, strokeWidth] = line;
  const reach = Number(strokeWidth) / 2;
  // The SVG writer expands the plot clip by half the mark stroke and gives the
  // top 3 px of clearance and each other side 1 px (richview-chart/src/vector.rs).
  return { x: x + 1 + reach, y: y + 3 + reach, w: w - 2 - 2 * reach, h: h - 4 - 2 * reach, ink };
}

// Use the public SVG renderer before the measured trials. Keep the date domain,
// author precision, hour spacing and fixed y domain of the measured chart.
export async function calibrate(richview, sizes, axis, rowPath = false) {
  const { renderSvg } = await import(pathToFileURL(join(richview, "dist/svg.js")).href);
  const layouts = {};
  const numeric = axis === "elapsed-hour";
  for (const size of sizes) {
    const { time, value } = observations(size, numeric, axis === "calendar-gap-free");
    const edge = Math.min(96, Math.floor(size / 2));
    const times = Float64Array.from([...time.subarray(0, edge), ...time.subarray(-edge)]);
    const values = Int32Array.from([...value.subarray(0, edge), ...value.subarray(-edge)]);
    const data = rowPath ? Array.from(times, (epoch, i) => ({
      hour: numeric ? elapsedHour(epoch) : new Date(epoch).toISOString(),
      value: values[i],
    })) : {
      hour: numeric ? Int32Array.from(times, elapsedHour) : { kind: "timestamp-ms", values: times },
      value: values,
    };
    let width = 866;
    let ratio = 2;
    for (let attempt = 0; attempt < 8; attempt += 1) {
      const svg = await renderSvg(lineSpec(ratio, numeric), data, { width, locale: "en-GB", embedFonts: false });
      const actual = plotFromSvg(svg);
      if (Math.abs(plot.w - actual.w) <= 1 && Math.abs(plot.h - actual.h) <= 1) {
        layouts[size] = { width, ratio, ...actual };
        break;
      }
      width += Math.round(plot.w - actual.w);
      ratio = width / (width / ratio + plot.h - actual.h);
    }
    if (!layouts[size]) throw new Error(`The RichView plot at ${size} could not be calibrated to 800 × 400`);
  }
  return layouts;
}
