// Host reason (ARC-03): expose the schema-defined chart builders to TypeScript callers.
// Generated from the chart schema, registry reference and docs fixtures.
import { Chart, type Column, type HighlightValue } from "./builder.js";
import type { ChartData, ChartRow } from "./runtime.js";

export type ChartType = "line" | "bar" | "scatter" | "area" | "pie" | "heatmap" | "histogram" | "boxplot" | "interval" | "waterfall" | "treemap" | "funnel" | "dumbbell" | "band" | "bullet" | "candlestick" | "icicle" | "map" | "ohlc" | "radar" | "sunburst" | "pareto" | "tree" | "combo" | "rose" | "waffle" | "gauge" | "calendar" | "streamgraph" | "ribbon" | "sankey" | "alluvial" | "chord" | "network" | "lollipop" | "violin" | "dotplot" | "bin2d" | "hexbin" | "density" | "ecdf" | "qq" | "strip" | "splom" | "parallel" | "gantt" | "contour" | "packed-bubble" | "wordcloud" | "venn" | "vector" | "flow" | "pivot" | "surface" | "scatter3d" | "bar3d";
export type ChartFields = { "annotations"?: ReadonlyArray<{ "at"?: Record<string, unknown>; "from"?: Record<string, unknown>; "kind": "point" | "range" | "line" | "band" | "text"; "rotate"?: number; "text"?: string; "to"?: Record<string, unknown> }>; "auto_annotations"?: boolean; "axes"?: { "color"?: { "digits"?: number; "format"?: "number" | "number_compact" | "percent" | "year"; "label"?: string; "unit"?: string }; "x"?: { "digits"?: number; "format"?: "number" | "number_compact" | "percent" | "year"; "label"?: string; "locale"?: "en-US" | "en-GB" | "cs-CZ" | "de-DE" | "ja-JP"; "unit"?: string }; "y"?: { "digits"?: number; "format"?: "number" | "number_compact" | "percent" | "year"; "label"?: string; "max"?: number; "min"?: number; "unit"?: string }; "y2"?: { "digits"?: number; "format"?: "number" | "number_compact" | "percent" | "year"; "label"?: string; "max"?: number; "min"?: number; "unit"?: string } }; "binning"?: { "count"?: number; "edges"?: ReadonlyArray<number>; "extent"?: ReadonlyArray<number>; "measure"?: "count" | "proportion" | "density" }; "controls"?: ReadonlyArray<{ "all"?: string; "as"?: "buttons" | "dropdown"; "field"?: string; "id"?: string; "initial"?: string | number | boolean; "kind": "playback" | "filter" | "metric" | "variant"; "label"?: string; "loop"?: boolean; "options"?: unknown; "speed"?: number }>; "data"?: { "cache"?: { "key": string; "ttl"?: string }; "csv"?: string; "inline"?: ReadonlyArray<Record<string, unknown>>; "json"?: string; "metricflow"?: { "cache"?: { "freshness"?: string; "key"?: string; "refresh"?: boolean; "ttl"?: string }; "connector": string; "group_by"?: ReadonlyArray<string>; "limit"?: number; "metrics": ReadonlyArray<string>; "order_by"?: ReadonlyArray<string>; "where"?: ReadonlyArray<string> }; "parquet"?: string; "sql"?: { "cache"?: { "freshness"?: string; "key"?: string; "refresh"?: boolean; "ttl"?: string }; "connector": string; "inline"?: string; "params"?: Record<string, unknown>; "query"?: string }; "url"?: string }; "digits"?: number; "direction"?: "down" | "right"; "edges"?: ReadonlyArray<string | Record<string, unknown>>; "groups"?: ReadonlyArray<{ "label": string; "nodes": ReadonlyArray<string>; "tone"?: "alert" | "muted" }>; "highlight"?: { "by": string; "include": ReadonlyArray<string | number | boolean>; "mute"?: boolean; "priority"?: ReadonlyArray<string | number | boolean> }; "nodes"?: ReadonlyArray<{ "id"?: string; "kind"?: "step" | "decision" | "start" | "end" | "store" | "object"; "lines"?: string | ReadonlyArray<string>; "title": string; "tone"?: "alert" | "muted" }>; "readout_digits"?: number; "stack"?: boolean; "style"?: { "azimuth"?: number; "bands"?: ReadonlyArray<Record<string, unknown>>; "bandwidth"?: number; "cells"?: number; "curvature"?: number; "curve"?: "linear" | "monotone" | "step" | "step_before" | "step_after"; "elevation"?: number; "facet_scale"?: "shared" | "free"; "gaps"?: "break" | "bridge"; "inner"?: number; "max"?: number; "min"?: number; "orientation"?: "auto" | "vertical" | "horizontal"; "palette"?: "air" | "brutalist" | "hand-drawn" | "scientific" | "sleek"; "points"?: "all" | "m4" | "band"; "ranges"?: ReadonlyArray<number>; "ratio"?: number | string; "shade"?: boolean }; "subtitle"?: string; "theme"?: "sleek" | "air" | "scientific" | "brutalist" | "hand-drawn" | "midnight" | "ledger" | "meadow" | "signal" | "chalk" | { "colors"?: { "background"?: string; "brand"?: string; "secondary"?: string }; "corners"?: "xsmall" | "small" | "medium" | "large" | "xlarge"; "gridlines"?: "xsmall" | "small" | "medium" | "large" | "xlarge"; "lines"?: "xsmall" | "small" | "medium" | "large" | "xlarge"; "motion"?: "xsmall" | "small" | "medium" | "large" | "xlarge"; "preset"?: "sleek" | "air" | "scientific" | "brutalist" | "hand-drawn" | "midnight" | "ledger" | "meadow" | "signal" | "chalk"; "text-size"?: "xsmall" | "small" | "medium" | "large" | "xlarge"; "tint"?: "xsmall" | "small" | "medium" | "large" | "xlarge" }; "title"?: string; "v"?: 1; "wide"?: boolean };
export type XAxis = {
  /** Significant digits of x values on this axis, from 2 to 6. */
  "digits"?: number;
  /** The number format of x values. */
  "format"?: "number" | "number_compact" | "percent" | "year";
  /** The x axis title. */
  "label"?: string;
  /** The locale of x values and calendar labels; the report's lang otherwise. */
  "locale"?: "en-US" | "en-GB" | "cs-CZ" | "de-DE" | "ja-JP";
  /** A unit printed with x values, by the unit rule. */
  "unit"?: string;
};
export type YAxis = {
  /** Significant digits of values on this axis, from 2 to 6. */
  "digits"?: number;
  /** The number format of values. */
  "format"?: "number" | "number_compact" | "percent" | "year";
  /** The value axis title. */
  "label"?: string;
  /** The highest value the axis shows. */
  "max"?: number;
  /** The lowest value the axis shows; below axes.y.max. */
  "min"?: number;
  /** A unit printed with values, by the unit rule. */
  "unit"?: string;
};
/** The base palette, typography and visual settings for the chart. */
export type Preset = ["sleek", "air", "scientific", "brutalist", "hand-drawn", "midnight", "ledger", "meadow", "signal", "chalk"][number];
export type Theme = "sleek" | "air" | "scientific" | "brutalist" | "hand-drawn" | "midnight" | "ledger" | "meadow" | "signal" | "chalk" | { "colors"?: { "background"?: string; "brand"?: string; "secondary"?: string }; "corners"?: "xsmall" | "small" | "medium" | "large" | "xlarge"; "gridlines"?: "xsmall" | "small" | "medium" | "large" | "xlarge"; "lines"?: "xsmall" | "small" | "medium" | "large" | "xlarge"; "motion"?: "xsmall" | "small" | "medium" | "large" | "xlarge"; "preset"?: "sleek" | "air" | "scientific" | "brutalist" | "hand-drawn" | "midnight" | "ledger" | "meadow" | "signal" | "chalk"; "text-size"?: "xsmall" | "small" | "medium" | "large" | "xlarge"; "tint"?: "xsmall" | "small" | "medium" | "large" | "xlarge" };
/** Override the chosen preset. Use `xsmall`, `small`, `medium`, `large`, `xlarge`. The preset's own value is `medium`. */
export type ThemeSettings = {
  /** Images, embeds, code, the readout and bar ends. */
  "corners"?: "xsmall" | "small" | "medium" | "large" | "xlarge";
  /** The chart's soft rules: gridlines, and the tracks and empty cells some charts draw. */
  "gridlines"?: "xsmall" | "small" | "medium" | "large" | "xlarge";
  /** Header bars, callout and metric rules (hairlines stay at least 1 px). */
  "lines"?: "xsmall" | "small" | "medium" | "large" | "xlarge";
  /** How far and how long blocks and charts move. */
  "motion"?: "xsmall" | "small" | "medium" | "large" | "xlarge";
  /** The whole type scale. */
  "textSize"?: "xsmall" | "small" | "medium" | "large" | "xlarge";
  /** How much of your hue the page, rules and text carry. */
  "tint"?: "xsmall" | "small" | "medium" | "large" | "xlarge";
  /** The authored background colour. */
  "background"?: string;
  /** The authored brand colour. */
  "brand"?: string;
  /** The authored secondary colour. */
  "secondary"?: string;
};

export type LineEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type LineSpec<C extends string = string> = ChartFields & { type: "line"; encoding: LineEncoding<C> };
export type LineOptions<R extends object> = LineEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw values over a time axis, one line per series.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { line } from "@richviewai/richview-charts";
 * const rows = [
 *   { bike: "Classic", month: "2025-01", trips: 41200 },
 *   { bike: "Classic", month: "2025-02", trips: 43900 },
 *   { bike: "Classic", month: "2025-03", trips: 58300 },
 * ];
 * const chart = line(rows, {
 *   x: "month",
 *   y: "trips",
 *   color: "bike",
 *   title: "E-bikes overtook classic bikes in July",
 * });
 * chart.spec();
 * ```
 */
export function line<D extends ChartData>(data: D, options: LineOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, LineSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, LineSpec<Column<ChartRow<D>>>>(data, "line", options);
}

export type BarEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type BarSpec<C extends string = string> = ChartFields & { type: "bar"; encoding: BarEncoding<C> };
export type BarOptions<R extends object> = BarEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw values per category, one bar per series.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { bar } from "@richviewai/richview-charts";
 * const rows = [
 *   { checkpoint: "Terminal 1 North", minutes: 31 },
 *   { checkpoint: "Terminal 2 West", minutes: 14 },
 *   { checkpoint: "Terminal 1 South", minutes: 12 },
 * ];
 * const chart = bar(rows, {
 *   x: "checkpoint",
 *   y: "minutes",
 *   title: "Terminal 1 North kept passengers waiting twice the promised time",
 * });
 * chart.spec();
 * ```
 */
export function bar<D extends ChartData>(data: D, options: BarOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, BarSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, BarSpec<Column<ChartRow<D>>>>(data, "bar", options);
}

export type ScatterEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column whose values label scatter points. */
  label?: C;
  /** Optional. Column name. The column that sizes bubbles on a scatter chart, or gives the length and colour of the arrows of a vector chart. */
  size?: C;
};
export type ScatterSpec<C extends string = string> = ChartFields & { type: "scatter"; encoding: ScatterEncoding<C> };
export type ScatterOptions<R extends object> = ScatterEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw points on two numeric axes, optionally sized and labelled.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `label`. Optional. Column name. The column whose values label scatter points.
 * - `size`. Optional. Column name. The column that sizes bubbles on a scatter chart, or gives the length and colour of the arrows of a vector chart.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { scatter } from "@richviewai/richview-charts";
 * const rows = [
 *   { altitude: 1720, bags: 22, farm: "La Esperanza", process: "Natural", score: 90.5 },
 *   { altitude: 1900, bags: 30, farm: "Las Nubes", process: "Natural", score: 89 },
 *   { altitude: 1560, bags: 75, farm: "San Isidro", process: "Natural", score: 87.5 },
 * ];
 * const chart = scatter(rows, {
 *   x: "altitude",
 *   y: "score",
 *   color: "process",
 *   label: "farm",
 *   size: "bags",
 *   title: "Higher farms scored better, with one frost-hit exception",
 * });
 * chart.spec();
 * ```
 */
export function scatter<D extends ChartData>(data: D, options: ScatterOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, ScatterSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, ScatterSpec<Column<ChartRow<D>>>>(data, "scatter", options);
}

export type AreaEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type AreaSpec<C extends string = string> = ChartFields & { type: "area"; encoding: AreaEncoding<C> };
export type AreaOptions<R extends object> = AreaEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw values over a time axis, filled to the baseline.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { area } from "@richviewai/richview-charts";
 * const rows = [
 *   { hour: 0, mw: 22, source: "Wind" },
 *   { hour: 2, mw: 24, source: "Wind" },
 *   { hour: 4, mw: 23, source: "Wind" },
 * ];
 * const chart = area(rows, {
 *   x: "hour",
 *   y: "mw",
 *   color: "source",
 *   title: "Solar carried the island's midday load; diesel filled the evening peak",
 * });
 * chart.spec();
 * ```
 */
export function area<D extends ChartData>(data: D, options: AreaOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, AreaSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, AreaSpec<Column<ChartRow<D>>>>(data, "area", options);
}

export type PieEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type PieSpec<C extends string = string> = ChartFields & { type: "pie"; encoding: PieEncoding<C> };
export type PieOptions<R extends object> = PieEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw shares of a total by category.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { pie } from "@richviewai/richview-charts";
 * const rows = [
 *   { litres: 34, use: "Showers" },
 *   { litres: 24, use: "Toilets" },
 *   { litres: 17, use: "Laundry" },
 * ];
 * const chart = pie(rows, {
 *   x: "use",
 *   y: "litres",
 *   title: "Showers and toilets use more than half of a household's water",
 * });
 * chart.spec();
 * ```
 */
export function pie<D extends ChartData>(data: D, options: PieOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, PieSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, PieSpec<Column<ChartRow<D>>>>(data, "pie", options);
}

export type HeatmapEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Required. Column name. The column whose distinct values become series. */
  color: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type HeatmapSpec<C extends string = string> = ChartFields & { type: "heatmap"; encoding: HeatmapEncoding<C> };
export type HeatmapOptions<R extends object> = HeatmapEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a grid of cells coloured by a numeric value.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Required. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { heatmap } from "@richviewai/richview-charts";
 * const rows = [
 *   { day: "Mon", hour: "06:00", swimmers: 40 },
 *   { day: "Mon", hour: "09:00", swimmers: 16 },
 *   { day: "Mon", hour: "12:00", swimmers: 34 },
 * ];
 * const chart = heatmap(rows, {
 *   x: "hour",
 *   y: "day",
 *   color: "swimmers",
 *   title: "The pool is busiest on weekday evenings and Saturday mornings",
 * });
 * chart.spec();
 * ```
 */
export function heatmap<D extends ChartData>(data: D, options: HeatmapOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, HeatmapSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, HeatmapSpec<Column<ChartRow<D>>>>(data, "heatmap", options);
}

export type HistogramEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type HistogramSpec<C extends string = string> = ChartFields & { type: "histogram"; encoding: HistogramEncoding<C> };
export type HistogramOptions<R extends object> = HistogramEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw counts of one numeric field in bins.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { histogram } from "@richviewai/richview-charts";
 * const rows = [
 *   { minutes: 209 },
 *   { minutes: 217 },
 *   { minutes: 218 },
 * ];
 * const chart = histogram(rows, {
 *   x: "minutes",
 *   title: "Runners bunch just under the four-hour mark",
 * });
 * chart.spec();
 * ```
 */
export function histogram<D extends ChartData>(data: D, options: HistogramOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, HistogramSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, HistogramSpec<Column<ChartRow<D>>>>(data, "histogram", options);
}

export type BoxplotEncoding<C extends string = string> = {
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column on the x axis or the categories. */
  x?: C;
};
export type BoxplotSpec<C extends string = string> = ChartFields & { type: "boxplot"; encoding: BoxplotEncoding<C> };
export type BoxplotOptions<R extends object> = BoxplotEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw the distribution of a numeric field per category.
 *
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `x`. Optional. Column name. The column on the x axis or the categories.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { boxplot } from "@richviewai/richview-charts";
 * const rows = [
 *   { oven: "Wood-fired", seconds: 88 },
 *   { oven: "Wood-fired", seconds: 90 },
 *   { oven: "Wood-fired", seconds: 92 },
 * ];
 * const chart = boxplot(rows, {
 *   y: "seconds",
 *   x: "oven",
 *   title: "The wood-fired oven bakes a pizza in half the time, and more evenly",
 * });
 * chart.spec();
 * ```
 */
export function boxplot<D extends ChartData>(data: D, options: BoxplotOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, BoxplotSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, BoxplotSpec<Column<ChartRow<D>>>>(data, "boxplot", options);
}

export type IntervalEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column with each interval's lower bound; interval charts only. */
  lower: C;
  /** Required. Column name. The column with each interval's upper bound; interval charts only. */
  upper: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that gives the values. */
  y?: C;
};
export type IntervalSpec<C extends string = string> = ChartFields & { type: "interval"; encoding: IntervalEncoding<C> };
export type IntervalOptions<R extends object> = IntervalEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw authored lower and upper bounds per category, with an optional estimate.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `lower`. Required. Column name. The column with each interval's lower bound; interval charts only.
 * - `upper`. Required. Column name. The column with each interval's upper bound; interval charts only.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `y`. Optional. Column name. The column that gives the values.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { interval } from "@richviewai/richview-charts";
 * const rows = [
 *   { high: 62, low: 54, proposal: "Library", share: 58 },
 *   { high: 51, low: 43, proposal: "Sports hall", share: 47 },
 *   { high: 35, low: 27, proposal: "Car park", share: 31 },
 * ];
 * const chart = interval(rows, {
 *   x: "proposal",
 *   lower: "low",
 *   upper: "high",
 *   y: "share",
 *   title: "Only the library has majority support beyond the margin of error",
 * });
 * chart.spec();
 * ```
 */
export function interval<D extends ChartData>(data: D, options: IntervalOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, IntervalSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, IntervalSpec<Column<ChartRow<D>>>>(data, "interval", options);
}

export type WaterfallEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that marks each waterfall row as `delta` (a step), `start` or `total`. */
  measure?: C;
};
export type WaterfallSpec<C extends string = string> = ChartFields & { type: "waterfall"; encoding: WaterfallEncoding<C> };
export type WaterfallOptions<R extends object> = WaterfallEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw signed steps from a start to a total, each step drawn from the running level.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `measure`. Optional. Column name. The column that marks each waterfall row as `delta` (a step), `start` or `total`.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { waterfall } from "@richviewai/richview-charts";
 * const rows = [
 *   { amount: 2000, kind: "start", step: "January" },
 *   { amount: 900, step: "Referrals" },
 *   { amount: 350, step: "Search" },
 * ];
 * const chart = waterfall(rows, {
 *   x: "step",
 *   y: "amount",
 *   measure: "kind",
 *   title: "Referrals more than made up for every reader the newsletter lost",
 * });
 * chart.spec();
 * ```
 */
export function waterfall<D extends ChartData>(data: D, options: WaterfallOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, WaterfallSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, WaterfallSpec<Column<ChartRow<D>>>>(data, "waterfall", options);
}

export type TreemapEncoding<C extends string = string> = {
  /** Required. Column name. The column whose values label scatter points. */
  label: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that names each row's parent tile in a treemap. */
  parent?: C;
};
export type TreemapSpec<C extends string = string> = ChartFields & { type: "treemap"; encoding: TreemapEncoding<C> };
export type TreemapOptions<R extends object> = TreemapEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a hierarchy of named parts whose tile areas are their values.
 *
 * - `label`. Required. Column name. The column whose values label scatter points.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `parent`. Optional. Column name. The column that names each row's parent tile in a treemap.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { treemap } from "@richviewai/richview-charts";
 * const rows = [
 *   { part: "Forest" },
 *   { kind: "Forest", km2: 310, part: "Conifer forest" },
 *   { kind: "Forest", km2: 190, part: "Broadleaf forest" },
 * ];
 * const chart = treemap(rows, {
 *   label: "part",
 *   y: "km2",
 *   parent: "kind",
 *   title: "Forest covers more than half the national park",
 * });
 * chart.spec();
 * ```
 */
export function treemap<D extends ChartData>(data: D, options: TreemapOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, TreemapSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, TreemapSpec<Column<ChartRow<D>>>>(data, "treemap", options);
}

export type FunnelEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
};
export type FunnelSpec<C extends string = string> = ChartFields & { type: "funnel"; encoding: FunnelEncoding<C> };
export type FunnelOptions<R extends object> = FunnelEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw stages from first to last as centred bands as wide as their values.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { funnel } from "@richviewai/richview-charts";
 * const rows = [
 *   { stage: "Planted", trees: 9600 },
 *   { stage: "First summer", trees: 6900 },
 *   { stage: "First winter", trees: 4700 },
 * ];
 * const chart = funnel(rows, {
 *   x: "stage",
 *   y: "trees",
 *   title: "One in five seedlings became an established tree",
 * });
 * chart.spec();
 * ```
 */
export function funnel<D extends ChartData>(data: D, options: FunnelOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, FunnelSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, FunnelSpec<Column<ChartRow<D>>>>(data, "funnel", options);
}

export type DumbbellEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column with each interval's lower bound; interval charts only. */
  lower: C;
  /** Required. Column name. The column with each interval's upper bound; interval charts only. */
  upper: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type DumbbellSpec<C extends string = string> = ChartFields & { type: "dumbbell"; encoding: DumbbellEncoding<C> };
export type DumbbellOptions<R extends object> = DumbbellEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a line per category between two values, with a hollow start and a filled end.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `lower`. Required. Column name. The column with each interval's lower bound; interval charts only.
 * - `upper`. Required. Column name. The column with each interval's upper bound; interval charts only.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { dumbbell } from "@richviewai/richview-charts";
 * const rows = [
 *   { after: 66, before: 48, school: "Elm Park" },
 *   { after: 67, before: 52, school: "Mill Lane" },
 *   { after: 70, before: 61, school: "St Anne's" },
 * ];
 * const chart = dumbbell(rows, {
 *   x: "school",
 *   lower: "before",
 *   upper: "after",
 *   title: "Reading scores rose in every school, most where they started lowest",
 * });
 * chart.spec();
 * ```
 */
export function dumbbell<D extends ChartData>(data: D, options: DumbbellOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, DumbbellSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, DumbbellSpec<Column<ChartRow<D>>>>(data, "dumbbell", options);
}

export type BandEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column with each interval's lower bound; interval charts only. */
  lower: C;
  /** Required. Column name. The column with each interval's upper bound; interval charts only. */
  upper: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that gives the values. */
  y?: C;
};
export type BandSpec<C extends string = string> = ChartFields & { type: "band"; encoding: BandEncoding<C> };
export type BandOptions<R extends object> = BandEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a filled range between a lower and an upper value over x, with an optional line for a central value.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `lower`. Required. Column name. The column with each interval's lower bound; interval charts only.
 * - `upper`. Required. Column name. The column with each interval's upper bound; interval charts only.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `y`. Optional. Column name. The column that gives the values.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { band } from "@richviewai/richview-charts";
 * const rows = [
 *   { day: "2025-04-07", high: 2.2, level: 2.1, low: 2 },
 *   { day: "2025-04-08", high: 2.5, level: 2.3, low: 2.1 },
 *   { day: "2025-04-09", high: 3, level: 2.7, low: 2.5 },
 * ];
 * const chart = band(rows, {
 *   x: "day",
 *   lower: "low",
 *   upper: "high",
 *   y: "level",
 *   title: "The river could pass its flood stage this weekend",
 * });
 * chart.spec();
 * ```
 */
export function band<D extends ChartData>(data: D, options: BandOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, BandSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, BandSpec<Column<ChartRow<D>>>>(data, "band", options);
}

export type BulletEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that gives each target. */
  target?: C;
};
export type BulletSpec<C extends string = string> = ChartFields & { type: "bullet"; encoding: BulletEncoding<C> };
export type BulletOptions<R extends object> = BulletEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw a value bar against a target, with optional shaded ranges, per category.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `target`. Optional. Column name. The column that gives each target.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { bullet } from "@richviewai/richview-charts";
 * const rows = [
 *   { full: 84, goal: 75, reservoir: "Northfork" },
 *   { full: 64, goal: 60, reservoir: "Highmoor" },
 *   { full: 58, goal: 70, reservoir: "Cedar Lake" },
 * ];
 * const chart = bullet(rows, {
 *   x: "reservoir",
 *   y: "full",
 *   target: "goal",
 *   title: "Ashby and Stone Creek sit far below their seasonal targets",
 * });
 * chart.spec();
 * ```
 */
export function bullet<D extends ChartData>(data: D, options: BulletOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, BulletSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, BulletSpec<Column<ChartRow<D>>>>(data, "bullet", options);
}

export type CandlestickEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The opening value. */
  open: C;
  /** Required. Column name. The highest value. */
  high: C;
  /** Required. Column name. The lowest value. */
  low: C;
  /** Required. Column name. The closing value. */
  close: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type CandlestickSpec<C extends string = string> = ChartFields & { type: "candlestick"; encoding: CandlestickEncoding<C> };
export type CandlestickOptions<R extends object> = CandlestickEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw open, high, low and close per period, drawn as a body with wicks.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `open`. Required. Column name. The opening value.
 * - `high`. Required. Column name. The highest value.
 * - `low`. Required. Column name. The lowest value.
 * - `close`. Required. Column name. The closing value.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { candlestick } from "@richviewai/richview-charts";
 * const rows = [
 *   { close: 84.2, day: "2025-10-06", high: 84.6, low: 82.8, open: 83.4 },
 *   { close: 85.1, day: "2025-10-07", high: 85.5, low: 83.3, open: 83.9 },
 *   { close: 84.6, day: "2025-10-08", high: 86.3, low: 83.7, open: 85.4 },
 * ];
 * const chart = candlestick(rows, {
 *   x: "day",
 *   open: "open",
 *   high: "high",
 *   low: "low",
 *   close: "close",
 *   title: "Shares fell 12% on the profit warning and won back half within two weeks",
 * });
 * chart.spec();
 * ```
 */
export function candlestick<D extends ChartData>(data: D, options: CandlestickOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, CandlestickSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, CandlestickSpec<Column<ChartRow<D>>>>(data, "candlestick", options);
}

export type IcicleEncoding<C extends string = string> = {
  /** Required. Column name. The column whose values label scatter points. */
  label: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that names each row's parent tile in a treemap. */
  parent?: C;
};
export type IcicleSpec<C extends string = string> = ChartFields & { type: "icicle"; encoding: IcicleEncoding<C> };
export type IcicleOptions<R extends object> = IcicleEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a hierarchy as stacked bands by depth; widths are shares of the whole.
 *
 * - `label`. Required. Column name. The column whose values label scatter points.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `parent`. Optional. Column name. The column that names each row's parent tile in a treemap.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { icicle } from "@richviewai/richview-charts";
 * const rows = [
 *   { part: "Images" },
 *   { kb: 820, kind: "Images", part: "Hero photo" },
 *   { kb: 640, kind: "Images", part: "Gallery" },
 * ];
 * const chart = icicle(rows, {
 *   label: "part",
 *   y: "kb",
 *   parent: "kind",
 *   title: "Images weigh more than all the code on the page",
 * });
 * chart.spec();
 * ```
 */
export function icicle<D extends ChartData>(data: D, options: IcicleOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, IcicleSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, IcicleSpec<Column<ChartRow<D>>>>(data, "icicle", options);
}

export type MapEncoding<C extends string = string> = {
  /** Required. Column name. The column naming each region. */
  region: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type MapSpec<C extends string = string> = ChartFields & { type: "map"; encoding: MapEncoding<C> };
export type MapOptions<R extends object> = MapEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw regions shaded by value.
 *
 * - `region`. Required. Column name. The column naming each region.
 * - `y`. Required. Column name. The column that gives the values.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { map } from "@richviewai/richview-charts";
 * const rows = [
 *   { country: "United States", readers: 412 },
 *   { country: "India", readers: 288 },
 *   { country: "Germany", readers: 164 },
 * ];
 * const chart = map(rows, {
 *   region: "country",
 *   y: "readers",
 *   title: "Subscribers on every inhabited continent, led by the United States and India",
 * });
 * chart.spec();
 * ```
 */
export function map<D extends ChartData>(data: D, options: MapOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, MapSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, MapSpec<Column<ChartRow<D>>>>(data, "map", options);
}

export type OhlcEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The opening value. */
  open: C;
  /** Required. Column name. The highest value. */
  high: C;
  /** Required. Column name. The lowest value. */
  low: C;
  /** Required. Column name. The closing value. */
  close: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type OhlcSpec<C extends string = string> = ChartFields & { type: "ohlc"; encoding: OhlcEncoding<C> };
export type OhlcOptions<R extends object> = OhlcEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw open, high, low and close per period, drawn as ticks on a vertical bar.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `open`. Required. Column name. The opening value.
 * - `high`. Required. Column name. The highest value.
 * - `low`. Required. Column name. The lowest value.
 * - `close`. Required. Column name. The closing value.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { ohlc } from "@richviewai/richview-charts";
 * const rows = [
 *   { close: 211.6, day: "2025-05-05", high: 212.6, low: 211.3, open: 212 },
 *   { close: 211.5, day: "2025-05-06", high: 212.1, low: 211.1, open: 211.6 },
 *   { close: 211.4, day: "2025-05-07", high: 212, low: 210.1, open: 211.6 },
 * ];
 * const chart = ohlc(rows, {
 *   x: "day",
 *   open: "open",
 *   high: "high",
 *   low: "low",
 *   close: "close",
 *   title: "Wheat climbed through the dry spell and eased once the rain came",
 * });
 * chart.spec();
 * ```
 */
export function ohlc<D extends ChartData>(data: D, options: OhlcOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, OhlcSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, OhlcSpec<Column<ChartRow<D>>>>(data, "ohlc", options);
}

export type RadarEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type RadarSpec<C extends string = string> = ChartFields & { type: "radar"; encoding: RadarEncoding<C> };
export type RadarOptions<R extends object> = RadarEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw spokes at equal angles with one polygon per group.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { radar } from "@richviewai/richview-charts";
 * const rows = [
 *   { camera: "Superzoom", measure: "Zoom", score: 9 },
 *   { camera: "Superzoom", measure: "Low light", score: 4 },
 *   { camera: "Superzoom", measure: "Battery", score: 7 },
 * ];
 * const chart = radar(rows, {
 *   x: "measure",
 *   y: "score",
 *   color: "camera",
 *   title: "The superzoom reaches furthest but gives up low light and pocket size",
 * });
 * chart.spec();
 * ```
 */
export function radar<D extends ChartData>(data: D, options: RadarOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, RadarSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, RadarSpec<Column<ChartRow<D>>>>(data, "radar", options);
}

export type SunburstEncoding<C extends string = string> = {
  /** Required. Column name. The column whose values label scatter points. */
  label: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that names each row's parent tile in a treemap. */
  parent?: C;
};
export type SunburstSpec<C extends string = string> = ChartFields & { type: "sunburst"; encoding: SunburstEncoding<C> };
export type SunburstOptions<R extends object> = SunburstEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a hierarchy as rings by depth; angles are shares of the whole.
 *
 * - `label`. Required. Column name. The column whose values label scatter points.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `parent`. Optional. Column name. The column that names each row's parent tile in a treemap.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { sunburst } from "@richviewai/richview-charts";
 * const rows = [
 *   { hours: 8.2, part: "Sleep" },
 *   { part: "Work" },
 *   { hours: 3.9, of: "Work", part: "Focused work" },
 * ];
 * const chart = sunburst(rows, {
 *   label: "part",
 *   y: "hours",
 *   parent: "of",
 *   title: "Screens take more of the day than sport and friends together",
 * });
 * chart.spec();
 * ```
 */
export function sunburst<D extends ChartData>(data: D, options: SunburstOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, SunburstSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, SunburstSpec<Column<ChartRow<D>>>>(data, "sunburst", options);
}

export type ParetoEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type ParetoSpec<C extends string = string> = ChartFields & { type: "pareto"; encoding: ParetoEncoding<C> };
export type ParetoOptions<R extends object> = ParetoEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw bars sorted from the largest down with a running share of the total on a second axis.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { pareto } from "@richviewai/richview-charts";
 * const rows = [
 *   { cause: "Password resets", tickets: 410 },
 *   { cause: "Printers", tickets: 260 },
 *   { cause: "VPN", tickets: 190 },
 * ];
 * const chart = pareto(rows, {
 *   x: "cause",
 *   y: "tickets",
 *   title: "Three causes explain four in five help-desk tickets",
 * });
 * chart.spec();
 * ```
 */
export function pareto<D extends ChartData>(data: D, options: ParetoOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, ParetoSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, ParetoSpec<Column<ChartRow<D>>>>(data, "pareto", options);
}

export type TreeEncoding<C extends string = string> = {
  /** Required. Column name. The column whose values label scatter points. */
  label: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that names each row's parent tile in a treemap. */
  parent?: C;
  /** Optional. Column name. The column that gives the values. */
  y?: C;
};
export type TreeSpec<C extends string = string> = ChartFields & { type: "tree"; encoding: TreeEncoding<C> };
export type TreeOptions<R extends object> = TreeEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw a hierarchy as nodes joined by elbow curves, with an optional value per node.
 *
 * - `label`. Required. Column name. The column whose values label scatter points.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `parent`. Optional. Column name. The column that names each row's parent tile in a treemap.
 * - `y`. Optional. Column name. The column that gives the values.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { tree } from "@richviewai/richview-charts";
 * const rows = [
 *   { part: "Orchestra" },
 *   { part: "Strings", section: "Orchestra" },
 *   { part: "Violins", players: 30, section: "Strings" },
 * ];
 * const chart = tree(rows, {
 *   label: "part",
 *   parent: "section",
 *   y: "players",
 *   title: "Strings fill four of the orchestra's ten sections",
 * });
 * chart.spec();
 * ```
 */
export function tree<D extends ChartData>(data: D, options: TreeOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, TreeSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, TreeSpec<Column<ChartRow<D>>>>(data, "tree", options);
}

export type ComboEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Required. Column name. The column drawn as a line on the second axis. */
  line: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type ComboSpec<C extends string = string> = ChartFields & { type: "combo"; encoding: ComboEncoding<C> };
export type ComboOptions<R extends object> = ComboEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw bars for one measure with a line for another on a second axis.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `line`. Required. Column name. The column drawn as a line on the second axis.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { combo } from "@richviewai/richview-charts";
 * const rows = [
 *   { litres: 140, month: "Mar", temp: 7 },
 *   { litres: 220, month: "Apr", temp: 12 },
 *   { litres: 350, month: "May", temp: 17 },
 * ];
 * const chart = combo(rows, {
 *   x: "month",
 *   y: "litres",
 *   line: "temp",
 *   title: "Ice-cream sales rise and fall with the temperature",
 * });
 * chart.spec();
 * ```
 */
export function combo<D extends ChartData>(data: D, options: ComboOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, ComboSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, ComboSpec<Column<ChartRow<D>>>>(data, "combo", options);
}

export type RoseEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type RoseSpec<C extends string = string> = ChartFields & { type: "rose"; encoding: RoseEncoding<C> };
export type RoseOptions<R extends object> = RoseEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw bars around a circle, one per category, with radius as the value.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { rose } from "@richviewai/richview-charts";
 * const rows = [
 *   { month: "Jan", visitors: 18 },
 *   { month: "Feb", visitors: 15 },
 *   { month: "Mar", visitors: 7 },
 * ];
 * const chart = rose(rows, {
 *   x: "month",
 *   y: "visitors",
 *   title: "The lake has two seasons, swimmers in July and skaters in January",
 * });
 * chart.spec();
 * ```
 */
export function rose<D extends ChartData>(data: D, options: RoseOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, RoseSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, RoseSpec<Column<ChartRow<D>>>>(data, "rose", options);
}

export type WaffleEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type WaffleSpec<C extends string = string> = ChartFields & { type: "waffle"; encoding: WaffleEncoding<C> };
export type WaffleOptions<R extends object> = WaffleEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a grid of squares in which each category fills a share of the whole.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { waffle } from "@richviewai/richview-charts";
 * const rows = [
 *   { donors: 45, type: "O" },
 *   { donors: 40, type: "A" },
 *   { donors: 11, type: "B" },
 * ];
 * const chart = waffle(rows, {
 *   x: "type",
 *   y: "donors",
 *   title: "Types O and A make up 85 of every 100 blood donors",
 * });
 * chart.spec();
 * ```
 */
export function waffle<D extends ChartData>(data: D, options: WaffleOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, WaffleSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, WaffleSpec<Column<ChartRow<D>>>>(data, "waffle", options);
}

export type GaugeEncoding<C extends string = string> = {
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column on the x axis or the categories. */
  x?: C;
};
export type GaugeSpec<C extends string = string> = ChartFields & { type: "gauge"; encoding: GaugeEncoding<C> };
export type GaugeOptions<R extends object> = GaugeEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw one value on an arc, with optional bands that split the scale.
 *
 * - `y`. Required. Column name. The column that gives the values.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `x`. Optional. Column name. The column on the x axis or the categories.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { gauge } from "@richviewai/richview-charts";
 * const rows = [
 *   { aqi: 132, station: "City centre" },
 * ];
 * const chart = gauge(rows, {
 *   y: "aqi",
 *   x: "station",
 *   title: "Tuesday's air was unhealthy for sensitive groups",
 * });
 * chart.spec();
 * ```
 */
export function gauge<D extends ChartData>(data: D, options: GaugeOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, GaugeSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, GaugeSpec<Column<ChartRow<D>>>>(data, "gauge", options);
}

export type CalendarEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type CalendarSpec<C extends string = string> = ChartFields & { type: "calendar"; encoding: CalendarEncoding<C> };
export type CalendarOptions<R extends object> = CalendarEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw a square for each day in week columns, coloured by value, one strip per year.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { calendar } from "@richviewai/richview-charts";
 * const rows = [
 *   { day: "2025-03-04", km: 9 },
 *   { day: "2025-03-05", km: 10 },
 *   { day: "2025-03-06", km: 6 },
 * ];
 * const chart = calendar(rows, {
 *   x: "day",
 *   y: "km",
 *   title: "The weekly long run grows for six weeks, then tapers before the race",
 * });
 * chart.spec();
 * ```
 */
export function calendar<D extends ChartData>(data: D, options: CalendarOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, CalendarSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, CalendarSpec<Column<ChartRow<D>>>>(data, "calendar", options);
}

export type StreamgraphEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type StreamgraphSpec<C extends string = string> = ChartFields & { type: "streamgraph"; encoding: StreamgraphEncoding<C> };
export type StreamgraphOptions<R extends object> = StreamgraphEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw stacked areas around a moving centre line, one stream per group, thickness as the value.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { streamgraph } from "@richviewai/richview-charts";
 * const rows = [
 *   { month: "2025-01", range: "Ski", sales: 92 },
 *   { month: "2025-02", range: "Ski", sales: 84 },
 *   { month: "2025-03", range: "Ski", sales: 51 },
 * ];
 * const chart = streamgraph(rows, {
 *   x: "month",
 *   y: "sales",
 *   color: "range",
 *   title: "Ski gear gives way to hiking and swimwear, then returns in autumn",
 * });
 * chart.spec();
 * ```
 */
export function streamgraph<D extends ChartData>(data: D, options: StreamgraphOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, StreamgraphSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, StreamgraphSpec<Column<ChartRow<D>>>>(data, "streamgraph", options);
}

export type RibbonEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type RibbonSpec<C extends string = string> = ChartFields & { type: "ribbon"; encoding: RibbonEncoding<C> };
export type RibbonOptions<R extends object> = RibbonEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw stacked bars ranked by value in each category, with ribbons joining each group across categories.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { ribbon } from "@richviewai/richview-charts";
 * const rows = [
 *   { hours: 48, sport: "Tennis", year: "2021" },
 *   { hours: 46, sport: "Tennis", year: "2022" },
 *   { hours: 45, sport: "Tennis", year: "2023" },
 * ];
 * const chart = ribbon(rows, {
 *   x: "year",
 *   y: "hours",
 *   color: "sport",
 *   title: "Padel climbed from last to first in four years while squash fell to last",
 * });
 * chart.spec();
 * ```
 */
export function ribbon<D extends ChartData>(data: D, options: RibbonOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, RibbonSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, RibbonSpec<Column<ChartRow<D>>>>(data, "ribbon", options);
}

export type SankeyEncoding<C extends string = string> = {
  /** Required. Column name. The column with the node each link starts at. */
  source: C;
  /** Required. Column name. The column with the node each link ends at. */
  target: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type SankeySpec<C extends string = string> = ChartFields & { type: "sankey"; encoding: SankeyEncoding<C> };
export type SankeyOptions<R extends object> = SankeyEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw flows between named nodes as ribbons as wide as their values, in columns by longest path from a source.
 *
 * - `source`. Required. Column name. The column with the node each link starts at.
 * - `target`. Required. Column name. The column with the node each link ends at.
 * - `y`. Required. Column name. The column that gives the values.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { sankey } from "@richviewai/richview-charts";
 * const rows = [
 *   { from: "Harvested", to: "Transport", tonnes: 88 },
 *   { from: "Harvested", to: "Field loss", tonnes: 12 },
 *   { from: "Transport", to: "Shops", tonnes: 76 },
 * ];
 * const chart = sankey(rows, {
 *   source: "from",
 *   target: "to",
 *   y: "tonnes",
 *   title: "Barely half of what is harvested gets eaten",
 * });
 * chart.spec();
 * ```
 */
export function sankey<D extends ChartData>(data: D, options: SankeyOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, SankeySpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, SankeySpec<Column<ChartRow<D>>>>(data, "sankey", options);
}

export type AlluvialEncoding<C extends string = string> = {
  /** Required. Column names. The columns of categories, in order from left to right. */
  dimensions: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that gives the values. */
  y?: C;
};
export type AlluvialSpec<C extends string = string> = ChartFields & { type: "alluvial"; encoding: AlluvialEncoding<C> };
export type AlluvialOptions<R extends object> = AlluvialEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw rows as paths through several categorical fields, drawn as ribbons between the categories of neighbouring columns.
 *
 * - `dimensions`. Required. Column names. The columns of categories, in order from left to right.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `y`. Optional. Column name. The column that gives the values.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { alluvial } from "@richviewai/richview-charts";
 * const rows = [
 *   { Bin: "Sorted", Fate: "Recycled", Material: "Glass", tonnes: 62 },
 *   { Bin: "Sorted", Fate: "Landfill", Material: "Glass", tonnes: 4 },
 *   { Bin: "Mixed", Fate: "Landfill", Material: "Glass", tonnes: 9 },
 * ];
 * const chart = alluvial(rows, {
 *   dimensions: ["Material", "Bin", "Fate"],
 *   y: "tonnes",
 *   title: "Most plastic is burned, even from the sorted bin; glass and paper mostly come back",
 * });
 * chart.spec();
 * ```
 */
export function alluvial<D extends ChartData>(data: D, options: AlluvialOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, AlluvialSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, AlluvialSpec<Column<ChartRow<D>>>>(data, "alluvial", options);
}

export type ChordEncoding<C extends string = string> = {
  /** Required. Column name. The column with the node each link starts at. */
  source: C;
  /** Required. Column name. The column with the node each link ends at. */
  target: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type ChordSpec<C extends string = string> = ChartFields & { type: "chord"; encoding: ChordEncoding<C> };
export type ChordOptions<R extends object> = ChordEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw nodes as arcs around a circle sized by their flow, with ribbons between them as wide as the flow they carry.
 *
 * - `source`. Required. Column name. The column with the node each link starts at.
 * - `target`. Required. Column name. The column with the node each link ends at.
 * - `y`. Required. Column name. The column that gives the values.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { chord } from "@richviewai/richview-charts";
 * const rows = [
 *   { from: "Main Island", k: 42, to: "Sandray" },
 *   { from: "Main Island", k: 35, to: "Kelda" },
 *   { from: "Main Island", k: 12, to: "Orsay" },
 * ];
 * const chart = chord(rows, {
 *   source: "from",
 *   target: "to",
 *   y: "k",
 *   title: "Most ferry passengers travel between the three largest islands",
 * });
 * chart.spec();
 * ```
 */
export function chord<D extends ChartData>(data: D, options: ChordOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, ChordSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, ChordSpec<Column<ChartRow<D>>>>(data, "chord", options);
}

export type NetworkEncoding<C extends string = string> = {
  /** Required. Column name. The column with the node each link starts at. */
  source: C;
  /** Required. Column name. The column with the node each link ends at. */
  target: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that gives the values. */
  y?: C;
};
export type NetworkSpec<C extends string = string> = ChartFields & { type: "network"; encoding: NetworkEncoding<C> };
export type NetworkOptions<R extends object> = NetworkEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw nodes joined by lines in a fixed force layout, with node size by number of links and an optional value that widens each line.
 *
 * - `source`. Required. Column name. The column with the node each link starts at.
 * - `target`. Required. Column name. The column with the node each link ends at.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `y`. Optional. Column name. The column that gives the values.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { network } from "@richviewai/richview-charts";
 * const rows = [
 *   { dish: "Soup", ingredient: "Garlic" },
 *   { dish: "Stew", ingredient: "Garlic" },
 *   { dish: "Curry", ingredient: "Garlic" },
 * ];
 * const chart = network(rows, {
 *   source: "ingredient",
 *   target: "dish",
 *   title: "Garlic and olive oil hold the menu together",
 * });
 * chart.spec();
 * ```
 */
export function network<D extends ChartData>(data: D, options: NetworkOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, NetworkSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, NetworkSpec<Column<ChartRow<D>>>>(data, "network", options);
}

export type LollipopEncoding<C extends string = string> = {
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column on the x axis or the categories. */
  x?: C;
};
export type LollipopSpec<C extends string = string> = ChartFields & { type: "lollipop"; encoding: LollipopEncoding<C> };
export type LollipopOptions<R extends object> = LollipopEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a stem from zero with a dot at the value, per category.
 *
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `x`. Optional. Column name. The column on the x axis or the categories.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { lollipop } from "@richviewai/richview-charts";
 * const rows = [
 *   { change: 38, species: "Blackcap" },
 *   { change: 27, species: "Goldfinch" },
 *   { change: 19, species: "Wood pigeon" },
 * ];
 * const chart = lollipop(rows, {
 *   y: "change",
 *   x: "species",
 *   title: "Swifts fell furthest while blackcaps boomed",
 * });
 * chart.spec();
 * ```
 */
export function lollipop<D extends ChartData>(data: D, options: LollipopOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, LollipopSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, LollipopSpec<Column<ChartRow<D>>>>(data, "lollipop", options);
}

export type ViolinEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type ViolinSpec<C extends string = string> = ChartFields & { type: "violin"; encoding: ViolinEncoding<C> };
export type ViolinOptions<R extends object> = ViolinEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw the distribution of a numeric field per category as a mirrored density shape with quartiles and median.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { violin } from "@richviewai/richview-charts";
 * const rows = [
 *   { class: "Class A", score: 52 },
 *   { class: "Class A", score: 55 },
 *   { class: "Class A", score: 58 },
 * ];
 * const chart = violin(rows, {
 *   x: "class",
 *   y: "score",
 *   title: "Both classes average 68, but class B is split in two",
 * });
 * chart.spec();
 * ```
 */
export function violin<D extends ChartData>(data: D, options: ViolinOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, ViolinSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, ViolinSpec<Column<ChartRow<D>>>>(data, "violin", options);
}

export type DotplotEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type DotplotSpec<C extends string = string> = ChartFields & { type: "dotplot"; encoding: DotplotEncoding<C> };
export type DotplotOptions<R extends object> = DotplotEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw counts of one numeric field in equal-width intervals, one stacked dot for every observation.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { dotplot } from "@richviewai/richview-charts";
 * const rows = [
 *   { grinder: "New", seconds: 27.5 },
 *   { grinder: "New", seconds: 27.5 },
 *   { grinder: "New", seconds: 28 },
 * ];
 * const chart = dotplot(rows, {
 *   x: "seconds",
 *   color: "grinder",
 *   title: "The new grinder pulls every shot within a second of 28; the old one wanders",
 * });
 * chart.spec();
 * ```
 */
export function dotplot<D extends ChartData>(data: D, options: DotplotOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, DotplotSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, DotplotSpec<Column<ChartRow<D>>>>(data, "dotplot", options);
}

export type Bin2dEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type Bin2dSpec<C extends string = string> = ChartFields & { type: "bin2d"; encoding: Bin2dEncoding<C> };
export type Bin2dOptions<R extends object> = Bin2dEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw counts of observations in a grid of rectangles over two numeric fields, coloured by count.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { bin2d } from "@richviewai/richview-charts";
 * const rows = [
 *   { area: 31, price: 35 },
 *   { area: 34, price: 38 },
 *   { area: 43, price: 41 },
 * ];
 * const chart = bin2d(rows, {
 *   x: "area",
 *   y: "price",
 *   title: "Most flats for sale are small and cheap; family flats form a second cluster",
 * });
 * chart.spec();
 * ```
 */
export function bin2d<D extends ChartData>(data: D, options: Bin2dOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, Bin2dSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, Bin2dSpec<Column<ChartRow<D>>>>(data, "bin2d", options);
}

export type HexbinEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type HexbinSpec<C extends string = string> = ChartFields & { type: "hexbin"; encoding: HexbinEncoding<C> };
export type HexbinOptions<R extends object> = HexbinEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw counts of observations in a tiling of hexagons over two numeric fields, coloured by count.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { hexbin } from "@richviewai/richview-charts";
 * const rows = [
 *   { distance: 23.7, fare: 16.8 },
 *   { distance: 6, fare: 7.1 },
 *   { distance: 38, fare: 46.7 },
 * ];
 * const chart = hexbin(rows, {
 *   x: "distance",
 *   y: "fare",
 *   title: "Longer rides cost more",
 * });
 * chart.spec();
 * ```
 */
export function hexbin<D extends ChartData>(data: D, options: HexbinOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, HexbinSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, HexbinSpec<Column<ChartRow<D>>>>(data, "hexbin", options);
}

export type DensityEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type DensitySpec<C extends string = string> = ChartFields & { type: "density"; encoding: DensityEncoding<C> };
export type DensityOptions<R extends object> = DensityEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a smooth estimate of how values are spread, one filled curve per group.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { density } from "@richviewai/richview-charts";
 * const rows = [
 *   { grams: 1050, sex: "Female" },
 *   { grams: 1120, sex: "Female" },
 *   { grams: 1120, sex: "Female" },
 * ];
 * const chart = density(rows, {
 *   x: "grams",
 *   color: "sex",
 *   title: "Female hawks are heavier than males, with little overlap",
 * });
 * chart.spec();
 * ```
 */
export function density<D extends ChartData>(data: D, options: DensityOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, DensitySpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, DensitySpec<Column<ChartRow<D>>>>(data, "density", options);
}

export type EcdfEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type EcdfSpec<C extends string = string> = ChartFields & { type: "ecdf"; encoding: EcdfEncoding<C> };
export type EcdfOptions<R extends object> = EcdfEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a step line of the share of values at or below each value, per group.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { ecdf } from "@richviewai/richview-charts";
 * const rows = [
 *   { minutes: 3, rider: "Member" },
 *   { minutes: 4, rider: "Member" },
 *   { minutes: 5, rider: "Member" },
 * ];
 * const chart = ecdf(rows, {
 *   x: "minutes",
 *   color: "rider",
 *   title: "Four in five member trips end within 15 minutes; most visitor trips run longer",
 * });
 * chart.spec();
 * ```
 */
export function ecdf<D extends ChartData>(data: D, options: EcdfOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, EcdfSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, EcdfSpec<Column<ChartRow<D>>>>(data, "ecdf", options);
}

export type QqEncoding<C extends string = string> = {
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type QqSpec<C extends string = string> = ChartFields & { type: "qq"; encoding: QqEncoding<C> };
export type QqOptions<R extends object> = QqEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw sample values against normal quantiles, with a quartile reference line.
 *
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { qq } from "@richviewai/richview-charts";
 * const rows = [
 *   { grams: 157 },
 *   { grams: 166 },
 *   { grams: 171 },
 * ];
 * const chart = qq(rows, {
 *   y: "grams",
 *   title: "Apple weights follow a normal curve, apart from three giants",
 * });
 * chart.spec();
 * ```
 */
export function qq<D extends ChartData>(data: D, options: QqOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, QqSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, QqSpec<Column<ChartRow<D>>>>(data, "qq", options);
}

export type StripEncoding<C extends string = string> = {
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column names. Extra columns shown in readouts, Table views and downloads. */
  detail?: readonly C[];
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column on the x axis or the categories. */
  x?: C;
};
export type StripSpec<C extends string = string> = ChartFields & { type: "strip"; encoding: StripEncoding<C> };
export type StripOptions<R extends object> = StripEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw every observation as a point, spread sideways so none hide, per category.
 *
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `detail`. Optional. Column names. Extra columns shown in readouts, Table views and downloads.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `x`. Optional. Column name. The column on the x axis or the categories.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { strip } from "@richviewai/richview-charts";
 * const rows = [
 *   { kg: 4.7, variety: "Roma" },
 *   { kg: 3.9, variety: "Roma" },
 *   { kg: 4.2, variety: "Roma" },
 * ];
 * const chart = strip(rows, {
 *   y: "kg",
 *   x: "variety",
 *   title: "Roma plants yield alike; Brandywine is a gamble",
 * });
 * chart.spec();
 * ```
 */
export function strip<D extends ChartData>(data: D, options: StripOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, StripSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, StripSpec<Column<ChartRow<D>>>>(data, "strip", options);
}

export type SplomEncoding<C extends string = string> = {
  /** Required. Column names. */
  dimensions: readonly C[];
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column whose values label scatter points. */
  label?: C;
};
export type SplomSpec<C extends string = string> = ChartFields & { type: "splom"; encoding: SplomEncoding<C> };
export type SplomOptions<R extends object> = SplomEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw every pair of several numeric fields as a small scatterplot in a grid, with the field names on the diagonal.
 *
 * - `dimensions`. Required. Column names.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `label`. Optional. Column name. The column whose values label scatter points.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { splom } from "@richviewai/richview-charts";
 * const rows = [
 *   { Diameter: 8.3, Height: 70, Volume: 10.3 },
 *   { Diameter: 8.6, Height: 65, Volume: 10.3 },
 *   { Diameter: 8.8, Height: 63, Volume: 10.2 },
 * ];
 * const chart = splom(rows, {
 *   dimensions: ["Diameter", "Height", "Volume"],
 *   title: "Thicker cherry trees hold far more timber; height tells much less",
 * });
 * chart.spec();
 * ```
 */
export function splom<D extends ChartData>(data: D, options: SplomOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, SplomSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, SplomSpec<Column<ChartRow<D>>>>(data, "splom", options);
}

export type ParallelEncoding<C extends string = string> = {
  /** Required. Column names. */
  dimensions: readonly C[];
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column whose values label scatter points. */
  label?: C;
};
export type ParallelSpec<C extends string = string> = ChartFields & { type: "parallel"; encoding: ParallelEncoding<C> };
export type ParallelOptions<R extends object> = ParallelEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw a vertical axis for each of several numeric fields, scaled to its own range, with one line per row across them.
 *
 * - `dimensions`. Required. Column names.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `label`. Optional. Column name. The column whose values label scatter points.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { parallel } from "@richviewai/richview-charts";
 * const rows = [
 *   { accel: 12.5, class: "Small", model: "Mini", mpg: 38, power: 85, weight: 1050 },
 *   { accel: 13.8, class: "Small", model: "Zip", mpg: 42, power: 75, weight: 980 },
 *   { accel: 11.9, class: "Small", model: "Kei", mpg: 35, power: 95, weight: 1120 },
 * ];
 * const chart = parallel(rows, {
 *   dimensions: ["mpg", "power", "weight", "accel"],
 *   color: "class",
 *   label: "model",
 *   title: "Sports cars trade mileage for power and speed",
 * });
 * chart.spec();
 * ```
 */
export function parallel<D extends ChartData>(data: D, options: ParallelOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, ParallelSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, ParallelSpec<Column<ChartRow<D>>>>(data, "parallel", options);
}

export type GanttEncoding<C extends string = string> = {
  /** Required. Column name. The column whose values label scatter points. */
  label: C;
  /** Required. Column name. The column holding each task's start, as a date or a number. */
  start: C;
  /** Required. Column name. The column holding each task's end, as a date or a number of the same kind as the start. */
  end: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type GanttSpec<C extends string = string> = ChartFields & { type: "gantt"; encoding: GanttEncoding<C> };
export type GanttOptions<R extends object> = GanttEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw one bar per task from its start to its end on a time axis, tasks in source order.
 *
 * - `label`. Required. Column name. The column whose values label scatter points.
 * - `start`. Required. Column name. The column holding each task's start, as a date or a number.
 * - `end`. Required. Column name. The column holding each task's end, as a date or a number of the same kind as the start.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { gantt } from "@richviewai/richview-charts";
 * const rows = [
 *   { end: "2025-02-28", phase: "Vines", start: "2025-01-08", task: "Winter pruning" },
 *   { end: "2025-05-30", phase: "Vines", start: "2025-04-14", task: "Tying the shoots" },
 *   { end: "2025-07-18", phase: "Vines", start: "2025-06-09", task: "Leaf thinning" },
 * ];
 * const chart = gantt(rows, {
 *   label: "task",
 *   start: "start",
 *   end: "end",
 *   color: "phase",
 *   title: "Harvest, pressing and fermentation all crowd into September",
 * });
 * chart.spec();
 * ```
 */
export function gantt<D extends ChartData>(data: D, options: GanttOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, GanttSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, GanttSpec<Column<ChartRow<D>>>>(data, "gantt", options);
}

export type ContourEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Required. Column name. The numeric column drawn as iso-lines or as the third coordinate. */
  z: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type ContourSpec<C extends string = string> = ChartFields & { type: "contour"; encoding: ContourEncoding<C> };
export type ContourOptions<R extends object> = ContourEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw iso-lines of a value over the plane at round levels, coloured along the style's ramp, with a key.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `z`. Required. Column name. The numeric column drawn as iso-lines or as the third coordinate.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { contour } from "@richviewai/richview-charts";
 * const rows = [
 *   { east: 0, height: 13.7, north: 0 },
 *   { east: 1, height: 16.8, north: 0 },
 *   { east: 2, height: 21.6, north: 0 },
 * ];
 * const chart = contour(rows, {
 *   x: "east",
 *   y: "north",
 *   z: "height",
 *   title: "Two hills rise above the valley floor",
 * });
 * chart.spec();
 * ```
 */
export function contour<D extends ChartData>(data: D, options: ContourOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, ContourSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, ContourSpec<Column<ChartRow<D>>>>(data, "contour", options);
}

export type PackedBubbleEncoding<C extends string = string> = {
  /** Required. Column name. The column whose values label scatter points. */
  label: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type PackedBubbleSpec<C extends string = string> = ChartFields & { type: "packed-bubble"; encoding: PackedBubbleEncoding<C> };
export type PackedBubbleOptions<R extends object> = PackedBubbleEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw circles packed together, each as large in area as its value, coloured by group.
 *
 * - `label`. Required. Column name. The column whose values label scatter points.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { packedBubble } from "@richviewai/richview-charts";
 * const rows = [
 *   { product: "Coffee", sector: "Farming", usd: 480 },
 *   { product: "Flowers", sector: "Farming", usd: 310 },
 *   { product: "Tea", sector: "Farming", usd: 190 },
 * ];
 * const chart = packedBubble(rows, {
 *   label: "product",
 *   y: "usd",
 *   color: "sector",
 *   title: "Coffee and tourism each earn more than all industry together",
 * });
 * chart.spec();
 * ```
 */
export function packedBubble<D extends ChartData>(data: D, options: PackedBubbleOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, PackedBubbleSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, PackedBubbleSpec<Column<ChartRow<D>>>>(data, "packed-bubble", options);
}

export type WordcloudEncoding<C extends string = string> = {
  /** Required. Column name. The column whose values label scatter points. */
  label: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type WordcloudSpec<C extends string = string> = ChartFields & { type: "wordcloud"; encoding: WordcloudEncoding<C> };
export type WordcloudOptions<R extends object> = WordcloudEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw words sized by their values, packed together without overlap.
 *
 * - `label`. Required. Column name. The column whose values label scatter points.
 * - `y`. Required. Column name. The column that gives the values.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { wordcloud } from "@richviewai/richview-charts";
 * const rows = [
 *   { reviews: 412, word: "quiet" },
 *   { reviews: 388, word: "breakfast" },
 *   { reviews: 301, word: "view" },
 * ];
 * const chart = wordcloud(rows, {
 *   label: "word",
 *   y: "reviews",
 *   title: "The quiet and the breakfast come up most in the guesthouse's reviews",
 * });
 * chart.spec();
 * ```
 */
export function wordcloud<D extends ChartData>(data: D, options: WordcloudOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, WordcloudSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, WordcloudSpec<Column<ChartRow<D>>>>(data, "wordcloud", options);
}

export type VennEncoding<C extends string = string> = {
  /** Required. Column name. The column naming the sets of each row, joined by `&` or a comma, such as `A&B`. */
  sets: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
};
export type VennSpec<C extends string = string> = ChartFields & { type: "venn"; encoding: VennEncoding<C> };
export type VennOptions<R extends object> = VennEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw two or three overlapping circles whose areas are the sets' sizes and whose overlaps are drawn at their own sizes.
 *
 * - `sets`. Required. Column name. The column naming the sets of each row, joined by `&` or a comma, such as `A&B`.
 * - `y`. Required. Column name. The column that gives the values.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { venn } from "@richviewai/richview-charts";
 * const rows = [
 *   { format: "Print", members: 900 },
 *   { format: "E-book", members: 500 },
 *   { format: "Audio", members: 420 },
 * ];
 * const chart = venn(rows, {
 *   sets: "format",
 *   y: "members",
 *   title: "Print and e-book borrowers are nearly separate crowds; audiobook listeners overlap both",
 * });
 * chart.spec();
 * ```
 */
export function venn<D extends ChartData>(data: D, options: VennOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, VennSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, VennSpec<Column<ChartRow<D>>>>(data, "venn", options);
}

export type VectorEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Required. Column name. The column holding each arrow's direction in degrees, counter-clockwise from east. */
  angle: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column that sizes bubbles on a scatter chart, or gives the length and colour of the arrows of a vector chart. */
  size?: C;
};
export type VectorSpec<C extends string = string> = ChartFields & { type: "vector"; encoding: VectorEncoding<C> };
export type VectorOptions<R extends object> = VectorEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw an arrow at each position pointing in the direction of its angle, optionally as long and as coloured as its value.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `angle`. Required. Column name. The column holding each arrow's direction in degrees, counter-clockwise from east.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `size`. Optional. Column name. The column that sizes bubbles on a scatter chart, or gives the length and colour of the arrows of a vector chart.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { vector } from "@richviewai/richview-charts";
 * const rows = [
 *   { direction: 322, east: 0, north: 0, speed: 15 },
 *   { direction: 333, east: 50, north: 0, speed: 18 },
 *   { direction: 351, east: 100, north: 0, speed: 19 },
 * ];
 * const chart = vector(rows, {
 *   x: "east",
 *   y: "north",
 *   angle: "direction",
 *   size: "speed",
 *   title: "The wind circles the low and blows hardest on its eastern side",
 * });
 * chart.spec();
 * ```
 */
export function vector<D extends ChartData>(data: D, options: VectorOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, VectorSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, VectorSpec<Column<ChartRow<D>>>>(data, "vector", options);
}

export type FlowEncoding<C extends string = string> = {
  /** Required. Column name. The column whose values label scatter points. */
  label: C;
  /** Optional. Column name. The column whose distinct values split the chart into panels. */
  facet?: C;
  /** Optional. Column name. The column naming the lane, drawn as a band, that each step sits in. */
  lane?: C;
  /** Optional. Column name. The column with the node each link starts at. */
  source?: C;
  /** Optional. Column name. The column with the node each link ends at. */
  target?: C;
  /** Optional. Column name. The column that gives the values. */
  y?: C;
};
export type FlowSpec<C extends string = string> = ChartFields & { type: "flow"; encoding: FlowEncoding<C> };
export type FlowOptions<R extends object> = FlowEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw cards in ranks along the flow, written as `nodes` and `edges` or drawn from data, joined by right-angled lines that never cross a card.
 *
 * - `label`. Required. Column name. The column whose values label scatter points.
 * - `facet`. Optional. Column name. The column whose distinct values split the chart into panels.
 * - `lane`. Optional. Column name. The column naming the lane, drawn as a band, that each step sits in.
 * - `source`. Optional. Column name. The column with the node each link starts at.
 * - `target`. Optional. Column name. The column with the node each link ends at.
 * - `y`. Optional. Column name. The column that gives the values.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { flow } from "@richviewai/richview-charts";
 * const rows = [
 *   { title: "Nightly run starts" },
 *   { title: "New files since the last run?" },
 *   { title: "Wait and look again" },
 * ];
 * const chart = flow(rows, {
 *   label: "title",
 *   title: "Nothing is written until every check passes",
 * });
 * chart.spec();
 * ```
 */
export function flow<D extends ChartData>(data: D, options: FlowOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, FlowSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, FlowSpec<Column<ChartRow<D>>>>(data, "flow", options);
}

export type PivotEncoding<C extends string = string> = {
  /** Required. Column name. The column whose values head the rows of the matrix. */
  rows: C;
  /** Required. Column name. The column whose values head the columns of the matrix. */
  columns: C;
  /** Required. Column name. The numeric column summed into each cell. */
  values: C;
};
export type PivotSpec<C extends string = string> = ChartFields & { type: "pivot"; encoding: PivotEncoding<C> };
export type PivotOptions<R extends object> = PivotEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw a matrix of sums with row, column and grand totals, as in a spreadsheet pivot table.
 *
 * - `rows`. Required. Column name. The column whose values head the rows of the matrix.
 * - `columns`. Required. Column name. The column whose values head the columns of the matrix.
 * - `values`. Required. Column name. The numeric column summed into each cell.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { pivot } from "@richviewai/richview-charts";
 * const rows = [
 *   { Bake: "Baguette", Day: "Mon", sold: 42 },
 *   { Bake: "Baguette", Day: "Wed", sold: 45 },
 *   { Bake: "Baguette", Day: "Fri", sold: 61 },
 * ];
 * const chart = pivot(rows, {
 *   rows: "Bake",
 *   columns: "Day",
 *   values: "sold",
 *   title: "Everything sells best on Saturday except rye, which peaks on Wednesday",
 * });
 * chart.spec();
 * ```
 */
export function pivot<D extends ChartData>(data: D, options: PivotOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, PivotSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, PivotSpec<Column<ChartRow<D>>>>(data, "pivot", options);
}

export type SurfaceEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Required. Column name. The numeric column drawn as iso-lines or as the third coordinate. */
  z: C;
};
export type SurfaceSpec<C extends string = string> = ChartFields & { type: "surface"; encoding: SurfaceEncoding<C> };
export type SurfaceOptions<R extends object> = SurfaceEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
};
/**
 * Draw a mesh of z over the x-y plane seen from a set angle, coloured by z.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `z`. Required. Column name. The numeric column drawn as iso-lines or as the third coordinate.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { surface } from "@richviewai/richview-charts";
 * const rows = [
 *   { nitrogen: 0, water: 100, yield: 2.2 },
 *   { nitrogen: 20, water: 100, yield: 2.5 },
 *   { nitrogen: 40, water: 100, yield: 2.8 },
 * ];
 * const chart = surface(rows, {
 *   x: "water",
 *   y: "nitrogen",
 *   z: "yield",
 *   title: "Yield peaks at moderate water and 80 kg of nitrogen",
 * });
 * chart.spec();
 * ```
 */
export function surface<D extends ChartData>(data: D, options: SurfaceOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, SurfaceSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, SurfaceSpec<Column<ChartRow<D>>>>(data, "surface", options);
}

export type Scatter3dEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Required. Column name. */
  z: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
  /** Optional. Column name. The column whose values label scatter points. */
  label?: C;
  /** Optional. Column name. The column that sizes bubbles on a scatter chart, or gives the length and colour of the arrows of a vector chart. */
  size?: C;
};
export type Scatter3dSpec<C extends string = string> = ChartFields & { type: "scatter3d"; encoding: Scatter3dEncoding<C> };
export type Scatter3dOptions<R extends object> = Scatter3dEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw points in a box seen from a set angle, nearer dots larger, coloured by group and sized by a value.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `z`. Required. Column name.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * - `label`. Optional. Column name. The column whose values label scatter points.
 * - `size`. Optional. Column name. The column that sizes bubbles on a scatter chart, or gives the length and colour of the arrows of a vector chart.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { scatter3d } from "@richviewai/richview-charts";
 * const rows = [
 *   { bill_depth: 18.8, bill_length: 38.3, flipper: 189, species: "Adelie" },
 *   { bill_depth: 18.1, bill_length: 36.9, flipper: 196, species: "Adelie" },
 *   { bill_depth: 18.5, bill_length: 40.9, flipper: 192, species: "Adelie" },
 * ];
 * const chart = scatter3d(rows, {
 *   x: "bill_length",
 *   y: "bill_depth",
 *   z: "flipper",
 *   color: "species",
 *   title: "Gentoo penguins stand apart in bill depth and flipper length",
 * });
 * chart.spec();
 * ```
 */
export function scatter3d<D extends ChartData>(data: D, options: Scatter3dOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, Scatter3dSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, Scatter3dSpec<Column<ChartRow<D>>>>(data, "scatter3d", options);
}

export type Bar3dEncoding<C extends string = string> = {
  /** Required. Column name. The column on the x axis or the categories. */
  x: C;
  /** Required. Column name. The column that gives the values. */
  y: C;
  /** Optional. Column name. The column whose distinct values become series. */
  color?: C;
};
export type Bar3dSpec<C extends string = string> = ChartFields & { type: "bar3d"; encoding: Bar3dEncoding<C> };
export type Bar3dOptions<R extends object> = Bar3dEncoding<Column<R>> & {
  /** The title that states the claim; it is the caption heading and the chart's accessible name. */
  title?: string;
  /** One or more values from the bound color column to emphasize. */
  highlight?: HighlightValue | readonly HighlightValue[];
};
/**
 * Draw bars as boxes on a grid of two categories, seen from a set angle, with the height as the value.
 *
 * - `x`. Required. Column name. The column on the x axis or the categories.
 * - `y`. Required. Column name. The column that gives the values.
 * - `color`. Optional. Column name. The column whose distinct values become series.
 * @param data - Rows or named columns that supply the chart.
 * @param options - Bind the chart's channels to columns in the data.
 * @example
 * ```ts
 * import { bar3d } from "@richviewai/richview-charts";
 * const rows = [
 *   { rain: 310, season: "Winter", station: "Coast" },
 *   { rain: 170, season: "Spring", station: "Coast" },
 *   { rain: 60, season: "Summer", station: "Coast" },
 * ];
 * const chart = bar3d(rows, {
 *   x: "station",
 *   y: "rain",
 *   color: "season",
 *   title: "The coast gets its rain in winter, the mountains in summer",
 * });
 * chart.spec();
 * ```
 */
export function bar3d<D extends ChartData>(data: D, options: Bar3dOptions<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, Bar3dSpec<Column<ChartRow<D>>>> {
  return new Chart<ChartRow<D>, Bar3dSpec<Column<ChartRow<D>>>>(data, "bar3d", options);
}

export type ChartSpec<C extends string = string> =
  | LineSpec<C>
  | BarSpec<C>
  | ScatterSpec<C>
  | AreaSpec<C>
  | PieSpec<C>
  | HeatmapSpec<C>
  | HistogramSpec<C>
  | BoxplotSpec<C>
  | IntervalSpec<C>
  | WaterfallSpec<C>
  | TreemapSpec<C>
  | FunnelSpec<C>
  | DumbbellSpec<C>
  | BandSpec<C>
  | BulletSpec<C>
  | CandlestickSpec<C>
  | IcicleSpec<C>
  | MapSpec<C>
  | OhlcSpec<C>
  | RadarSpec<C>
  | SunburstSpec<C>
  | ParetoSpec<C>
  | TreeSpec<C>
  | ComboSpec<C>
  | RoseSpec<C>
  | WaffleSpec<C>
  | GaugeSpec<C>
  | CalendarSpec<C>
  | StreamgraphSpec<C>
  | RibbonSpec<C>
  | SankeySpec<C>
  | AlluvialSpec<C>
  | ChordSpec<C>
  | NetworkSpec<C>
  | LollipopSpec<C>
  | ViolinSpec<C>
  | DotplotSpec<C>
  | Bin2dSpec<C>
  | HexbinSpec<C>
  | DensitySpec<C>
  | EcdfSpec<C>
  | QqSpec<C>
  | StripSpec<C>
  | SplomSpec<C>
  | ParallelSpec<C>
  | GanttSpec<C>
  | ContourSpec<C>
  | PackedBubbleSpec<C>
  | WordcloudSpec<C>
  | VennSpec<C>
  | VectorSpec<C>
  | FlowSpec<C>
  | PivotSpec<C>
  | SurfaceSpec<C>
  | Scatter3dSpec<C>
  | Bar3dSpec<C>;
