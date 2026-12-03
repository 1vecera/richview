// Host reason (ARC-03): Expose the chart package's TypeScript entry points.
export { Chart } from "./builder.js";
export type { Anchor, Column, HighlightValue, Scalar } from "./builder.js";
export * from "./charts.js";
export { mount, validate } from "./runtime.js";
export type {
  ChartAction, ChartActions, ChartColumn, ChartColumns, ChartData, ChartHandle, ChartNumericColumn,
  ChartRow, ChartTimeColumn, Diagnostic, MountOptions,
} from "./runtime.js";
