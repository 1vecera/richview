import { boxplot, histogram, line, mount, parallel, sankey, validate, type ChartColumns, type ChartSpec } from "../../dist/index.js";
import { renderSvg } from "../../dist/svg.js";

interface Observation {
  date: string;
  share: number;
  country: string;
}

const rows: Observation[] = [{ date: "2026-03-01", share: 0.31, country: "CZ" }];
const chart = line(rows, { x: "date", y: "share", color: "country" });
chart.y({ min: 0, format: "percent" }).note("Above target", { date: "2026-03-01", share: 0.31 });
parallel(rows, { dimensions: ["share", "date"] });
const plain: ChartSpec = chart.spec();
void mount(document.createElement("div"), plain, rows, { actions: ["table", "png"] }).then(view => view.update(rows));

const columns = {
  date: { kind: "timestamp-ms", values: new BigInt64Array([0n, 3_600_000n]) },
  share: new Float64Array([0.31, 0.32]),
  country: ["CZ", null],
} satisfies ChartColumns;
const columnChart = line(columns, { x: "date", y: "share", color: "country" });
void validate(columnChart.spec(), columns);
void renderSvg(columnChart.spec(), columns);
void mount("#chart", columnChart.spec(), columns).then(view => {
  view.update(columns);
  view.update(rows);
  // @ts-expect-error a column update must supply the fields of the mounted chart
  view.update({ date: columns.date, shrae: columns.share });
});
// @ts-expect-error typed buffers still bind channels to their own column names
line(columns, { x: "date", y: "shrae" });
// @ts-expect-error a directly mounted spec cannot refer to a missing column
void mount("#chart", { type: "line", encoding: { x: "daet", y: "share" } }, columns);
// @ts-expect-error renderSvg checks named buffer keys too
void renderSvg({ type: "line", encoding: { x: "date", y: "shrae" } }, columns);

// @ts-expect-error a misspelt field cannot be inferred from the options
line(rows, { x: "daet", y: "share" });
// @ts-expect-error chart branches require their channels
line(rows, { x: "date" });
// @ts-expect-error Sankey still requires its target
sankey(rows, { source: "country", y: "share" });
// @ts-expect-error a numeric value cannot stand in for the name of a column
boxplot(rows, { y: 1 });
// @ts-expect-error presets are limited to the registry values
chart.theme("not-a-preset");
// @ts-expect-error histograms do not take a y channel
histogram(rows, { x: "share", y: "share" });
// @ts-expect-error list channels also accept only known column names
parallel(rows, { dimensions: ["share", "shrae"] });
// @ts-expect-error format names come from the schema
chart.y({ format: "percentage" });
// @ts-expect-error point anchors refer to columns and axis names
chart.note("Above target", { contry: "CZ" });
// @ts-expect-error a band takes one axis
chart.band({ x: ["A", "B"], y: [0, 1] });

// @ts-expect-error action names are shared with the renderer
void chart.mount("#chart", { actions: ["download"] });
