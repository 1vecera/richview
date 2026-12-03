import { randomGenerator, seed } from "./dataset.mjs";

function sorted(values) {
  return values.filter(Number.isFinite).sort((a, b) => a - b);
}

function percentile(values, proportion) {
  if (!values.length) return undefined;
  const index = (values.length - 1) * proportion;
  const low = Math.floor(index);
  return values[low] + (values[Math.ceil(index)] - values[low]) * (index - low);
}

function quantile(values, proportion) {
  return percentile(sorted(values), proportion);
}

function distribution(values) {
  const observed = sorted(values);
  if (!observed.length) return "—";
  const random = randomGenerator(seed);
  const draws = { p50: [], p95: [] };
  for (let i = 0; i < 1_000; i += 1) {
    const sample = sorted(observed.map(() => observed[Math.floor(random() * observed.length)]));
    draws.p50.push(percentile(sample, 0.5));
    draws.p95.push(percentile(sample, 0.95));
  }
  const show = value => value.toFixed(1);
  const format = (samples, p) => {
    const interval = sorted(samples);
    return `${show(percentile(observed, p))} [${show(percentile(interval, 0.025))}, ${show(percentile(interval, 0.975))}]`;
  };
  return `${format(draws.p50, 0.5)} / ${format(draws.p95, 0.95)} (n=${observed.length})`;
}

function breakdownRows(run) {
  const { coldTiming, warm, afterWarm } = run.breakdown;
  const { navigation, resources, marks, paint } = coldTiming;
  const scripts = resources.filter(entry => /\.m?js$/.test(entry.name));
  const wasm = resources.find(entry => entry.name.endsWith(".wasm"));
  const fonts = resources.filter(entry => entry.name.endsWith(".woff2"));
  const phase = label => marks.find(entry => entry.name.endsWith(label))?.startTime;
  const compileStart = phase("-compile-start");
  const compileEnd = phase("-compile-end");
  const instantiateEnd = phase("-instantiate-end");
  return {
    "HTML response start (navigation clock)": navigation?.responseStart,
    "HTML response end (navigation clock)": navigation?.responseEnd,
    "DOMContentLoaded end (navigation clock)": navigation?.domContentLoadedEventEnd,
    "Page load end (navigation clock)": navigation?.loadEventEnd,
    "Browser first paint (navigation clock)": paint.find(entry => entry.name === "first-paint")?.startTime,
    "Browser first contentful paint (navigation clock)": paint.find(entry => entry.name === "first-contentful-paint")?.startTime,
    "First JavaScript fetch start (navigation clock)": Math.min(...scripts.map(entry => entry.fetchStart)),
    "Last JavaScript response end (navigation clock)": Math.max(...scripts.map(entry => entry.responseEnd)),
    "Wasm fetch start (navigation clock)": wasm?.fetchStart,
    "Wasm response end (navigation clock)": wasm?.responseEnd,
    "Wasm fetch duration": wasm?.responseEnd - wasm?.fetchStart,
    "Wasm compile start (navigation clock)": compileStart,
    "Wasm compile duration": compileEnd - compileStart,
    "Wasm instantiate duration": instantiateEnd - compileEnd,
    "First font fetch start (navigation clock)": Math.min(...fonts.map(entry => entry.fetchStart)),
    "Last font response end (navigation clock)": Math.max(...fonts.map(entry => entry.responseEnd)),
    "Cold mount start (navigation clock)": run.mountStart,
    "Cold mount call duration": run.mountReturn - run.mountStart,
    "Cold mount to renderer settled": run.rendererFinished - run.mountStart,
    "Cold mount to verified paint": run.firstDraw - run.mountStart,
    "Wasm instantiated to renderer settled": run.rendererFinished - instantiateEnd,
    "Cold capture interval": run.paint.captureEnd - run.paint.captureStart,
    "Warm mount call duration": warm.mountReturn - warm.mountStart,
    "Warm mount to renderer settled": warm.rendererFinished - warm.mountStart,
    "Warm mount to verified paint": warm.paint.passed ? warm.paint.captureEnd - warm.mountStart : undefined,
    "Warm capture interval": warm.paint.captureEnd - warm.paint.captureStart,
    "Cold font requests (count)": fonts.length,
    "Warm additional font requests (count)": afterWarm.resources.filter(entry => entry.name.endsWith(".woff2")).length - fonts.length,
    "Warm additional Wasm requests (count)": afterWarm.resources.filter(entry => entry.name.endsWith(".wasm")).length - Number(Boolean(wasm)),
    "Warm additional Wasm instantiations (count)": afterWarm.marks.filter(entry => entry.name.endsWith("-instantiate-end")).length
      - marks.filter(entry => entry.name.endsWith("-instantiate-end")).length,
  };
}

export function summarize(meta, runs) {
  const lines = [
    "# Charts benchmark",
    "",
    `Rendering mode **${meta.renderMode}**. Axis **${meta.axis}**. RichView input **${meta.richviewInput}**. Chromium ${meta.chromium ?? "unavailable"}.`,
    "",
  ];
  if (meta.launch) lines.push(`Launch mode **${meta.launch}**.`, "");
  if (meta.paintVerification) lines.push(meta.paintVerification, "");
  const breakdowns = runs.filter(run => run.breakdown).map(breakdownRows);
  if (breakdowns.length) {
    lines.push(
      "## RichView cold and warm timings at 1,000 observations",
      "",
      "Times in milliseconds unless marked as counts. Columns show median / p95 with 95% bootstrap intervals. Streaming compilation overlaps the Wasm fetch.",
      "",
      "| Browser timing | Median / p95 |",
      "| --- | --- |",
      ...Object.keys(breakdowns[0]).map(label => `| ${label} | ${distribution(breakdowns.map(sample => sample[label]))} |`),
      "",
    );
  }
  if (!meta.breakdown) lines.push(
    "Cells show median / p95 across independent trials with 95% percentile bootstrap intervals. Frame columns first reduce each trial's frame samples to the indicated quantile. Only exact source matches contribute input-to-readout latency. Peak RSS includes attempts that stopped before drawing. An em dash means there was no valid measurement.",
    "",
    "| Library | Observations | Drew / attempted | Exact readouts / requested | Draw ms | Hover usable ms | First zoom delay ms | Hover frame p50 ms | Hover frame p95 ms | Zoom frame p50 ms | Zoom frame p95 ms | Exact readout latency ms | Peak RSS delta MiB | First-mount gzip/body KiB |",
    "| --- | ---: | ---: | ---: | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |",
  );
  for (const size of meta.breakdown ? [] : meta.selected) {
    for (const library of ["richview", "echarts", "echarts-lttb"]) {
      const attempts = runs.filter(run => run.size === size && run.library === library);
      if (!attempts.length) continue;
      const completed = attempts.filter(run => Number.isFinite(run.firstDraw));
      const correct = attempts.flatMap(run => run.correctness ?? []).filter(sample => sample.exact).length;
      const requested = attempts.filter(run => Number.isFinite(run.firstDraw) || run.correctness).length * 5;
      const values = [
        run => run.firstDraw,
        run => run.firstHover,
        run => run.firstZoom,
        run => quantile(run.hoverFrames ?? [], 0.5),
        run => quantile(run.hoverFrames ?? [], 0.95),
        run => run.firstZoom == null ? undefined : quantile(run.zoomFrames ?? [], 0.5),
        run => run.firstZoom == null ? undefined : quantile(run.zoomFrames ?? [], 0.95),
        run => quantile((run.correctness ?? []).filter(sample => sample.exact).map(sample => sample.observed.delay), 0.5),
      ].map(metric => distribution(completed.map(metric)));
      values.push(
        distribution(attempts.map(run => run.memory?.aboveBlank / 2 ** 20)),
        distribution(attempts.map(run => run.resources?.reduce((bytes, entry) => bytes + entry.encodedBodySize, 0) / 1024)),
      );
      lines.push(`| ${library} | ${size} | ${completed.length}/${attempts.length} | ${correct}/${requested} | ${values.join(" | ")} |`);
    }
  }
  const failed = runs.filter(run => run.error);
  if (failed.length) {
    lines.push("", "## Failed trials", "");
    for (const reason of new Set(failed.map(run => run.error))) {
      lines.push(`- ${failed.filter(run => run.error === reason).length} trial(s). ${reason}`);
    }
  }
  return `${lines.join("\n")}\n`;
}
