import { config, numeric, painted, series, target, track } from "./browser.mjs";
import { chartPairs, elapsedHour, paintPoints, utcTime } from "./dataset.mjs";
import { paintProbe } from "./pixels.mjs";
import { limits, plot } from "./spec.mjs";

const { time } = series;
const xValue = numeric ? elapsedHour : time => time;
const inspectDuplicates = config.get("axis") === "duplicate-calendar";
let tooltipEntries;
const chart = window.echarts.init(target, null, { renderer: "canvas", devicePixelRatio: 1 });
let zoomed = false;
chart.on("datazoom", event => {
  const range = event.batch?.[0] ?? event;
  zoomed = range.start > 0 || range.end < 100;
});
const bench = track({
  point(epoch, fraction = 0.5) {
    const box = target.getBoundingClientRect();
    return {
      x: box.x + chart.convertToPixel({ xAxisIndex: 0 }, xValue(epoch)),
      y: box.y + plot.y + plot.h * fraction,
    };
  },
  activate(epoch) {
    const value = xValue(epoch);
    const x = chart.convertToPixel({ xAxisIndex: 0 }, value);
    chart.dispatchAction({
      type: "updateAxisPointer", x, y: plot.y + plot.h / 2,
      axesInfo: [{ axisDim: "x", axisIndex: 0, value }],
    });
  },
  readout() {
    const tip = target.querySelector(".bench-tooltip");
    const observation = tip?.querySelector("[data-hour]");
    if (!observation || getComputedStyle(tip).visibility === "hidden" || Number(getComputedStyle(tip).opacity) === 0) {
      return null;
    }
    return { time: Number(observation.dataset.hour), value: Number(observation.dataset.value) };
  },
  zoomed() { return zoomed; },
});
if (inspectDuplicates) bench.tooltipEntries = () => tooltipEntries;

try {
  const pairs = chartPairs(series, numeric);
  const complete = new Promise(resolve => {
    function finished() { chart.off("finished", finished); resolve(); }
    chart.on("finished", finished);
  });
  chart.setOption({
    animation: false,
    useUTC: true,
    title: { text: "Hourly observations" },
    grid: { left: plot.x, top: plot.y, width: plot.w, height: plot.h },
    xAxis: { type: numeric ? "value" : "time", min: xValue(time[0]), max: xValue(time.at(-1)), boundaryGap: false },
    yAxis: { type: "value", min: limits[0], max: limits[1] },
    tooltip: {
      trigger: "axis",
      renderMode: "html",
      className: "bench-tooltip",
      transitionDuration: 0,
      axisPointer: { snap: true },
      formatter(entries) {
        if (inspectDuplicates) tooltipEntries = entries.map(entry => entry.value);
        const [entry] = entries;
        const [hour, value] = entry?.value ?? [];
        return Number.isFinite(value)
          ? `<span data-hour="${numeric ? utcTime(hour) : hour}" data-value="${value}">${numeric ? hour : new Date(hour).toISOString()} · ${value}</span>`
          : "";
      },
    },
    dataZoom: [{ type: "inside", filterMode: "none", zoomOnMouseWheel: "ctrl", moveOnMouseMove: false, throttle: 0 }],
    series: [{
      type: "line",
      dimensions: ["hour", "value"],
      encode: { x: "hour", y: "value" },
      data: pairs,
      progressive: 0,
      showSymbol: false,
      connectNulls: false,
      sampling: config.has("lttb") ? "lttb" : "none",
    }],
  });
  await complete;
  bench.status.rendererFinished = performance.now();
  await painted();
  const sampled = config.has("lttb");
  // Use ECharts' actual retained points for the sampled paint check. Its
  // independent readout checks still compare with the original observations.
  const data = chart.getModel().getSeriesByIndex(0).getData();
  const x = data.mapDimension("x");
  const y = data.mapDimension("y");
  const yAt = i => data.get(y, i);
  const sourceRows = pairs.length / 2;
  const retainedRows = data.count();
  const projectedRows = data.getLayout("points")?.length / 2;
  bench.status.series = { sourceRows, retainedRows, projectedRows, progressive: 0 };
  if ((!sampled && retainedRows !== sourceRows) || retainedRows !== projectedRows) {
    throw new Error("The finished line does not have the expected ECharts geometry");
  }
  if (sampled) {
    let finiteRows = 0;
    let connectedSegments = 0;
    let previous = false;
    for (let i = 0; i < retainedRows; i += 1) {
      const finite = Number.isFinite(yAt(i));
      finiteRows += Number(finite);
      connectedSegments += Number(finite && previous);
      previous = finite;
    }
    Object.assign(bench.status.series, { finiteRows, connectedSegments });
  }
  const witnesses = sampled
    ? paintPoints(retainedRows, yAt, i => numeric ? utcTime(data.get(x, i)) : data.get(x, i)).map(point => ({
      ...point,
      connected: [point.index - 1, point.index + 1]
        .some(index => index >= 0 && index < retainedRows && Number.isFinite(yAt(index))),
    }))
    : paintPoints(time.length, i => series.value[i], i => time[i]);
  const ink = chart.getVisual({ seriesIndex: 0 }, "color");
  bench.ready(paintProbe(target, ink, witnesses, point => ({
    x: chart.convertToPixel({ xAxisIndex: 0 }, xValue(point.time)),
    y: chart.convertToPixel({ yAxisIndex: 0 }, point.value),
  })));
} catch (error) {
  bench.failed(error);
}
