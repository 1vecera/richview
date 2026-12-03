# RichView Charts for TypeScript

Build a chart from named columns and draw it with the RichView renderer.

```ts
import { line } from "@richviewai/richview-charts";

const observations = [
  { date: "2026-02-01", share: 0.21, country: "CZ" },
  { date: "2026-03-01", share: 0.31, country: "CZ" },
  { date: "2026-02-01", share: 0.24, country: "SK" },
  { date: "2026-03-01", share: 0.22, country: "SK" },
];

const chart = line(observations, {
  x: "date", y: "share", color: "country", title: "CZ leads since March",
})
  .subtitle("Monthly market share by country")
  .y({ format: "percent", label: "Share" })
  .highlight("CZ")
  .note("Price cut", { date: "2026-03-01", share: 0.31 })
  .rule({ y: 0.25 }, "Target")
  .band({ x: ["2026-06-01", "2026-08-31"] }, "Summer")
  .theme("midnight", { brand: "#0b5fff", textSize: "large" });

const view = await chart.mount("#chart");
await view.settled();
console.log(view.diagnostics());
```

The chart function offers the channels available for its chart type. TypeScript checks that each channel names a column of the supplied rows. The renderer resolves annotation anchors, formats values, and places labels. Use `view.update(newRows)` to change the data and `view.dispose()` when removing the chart.

Call `chart.spec()` to get the chart definition as an object. It excludes the data and follows the chart JSON Schema at `schema/chart.v1.schema.json` in the package. A browser can draw a spec produced elsewhere using `mount(element, spec, rows, { theme: "air" })`. Use `await validate(spec, rows)` to read diagnostics without mounting. The package loads its Wasm when a renderer call first needs it.

Pass named columns when the source already has buffers. Chart builders check the column names against the encoding, just as they do with rows.

```ts
const columns = {
  date: { kind: "timestamp-ms", values: new Float64Array([Date.UTC(2026, 1, 1), Date.UTC(2026, 2, 1)]) },
  share: new Float64Array([0.21, 0.31]),
} satisfies ChartColumns;
const chart = line(columns, { x: "date", y: "share" });
```

Import `ChartColumns` from `@richviewai/richview-charts`. Each column has the same length. Numeric columns accept `Float64Array`, `Int32Array` and `BigInt64Array`. Mark a numeric buffer with `kind: "timestamp-ms"` for UTC timestamps. Text columns accept strings and nulls. The same data works with `mount`, `validate`, `renderSvg` and the mounted view's `update`.

For static rendering in Node, import `renderSvg` from `@richviewai/richview-charts/svg` and call `await renderSvg(chart.spec(), observations, { width: 800 })`. In React, import `Chart` from `@richviewai/richview-charts/react` and render `<Chart spec={chart.spec()} data={observations} theme="air" />`.

The browser and React display options include locale, motion and actions. Actions are enabled by default. Pass `actions: false` to hide them or `actions: ["table", "png"]` to show a selection. The browser loads preset fonts from the package. Standalone SVG embeds its fonts by default. Pass `embedFonts: false` to `renderSvg` if the destination provides them.

From the source checkout, `npm ci` and `npm test` verify generated types, the builder and the loader contract. Run `npm run rehearse` to build the renderer and package, then check the packed archive with publint and Are the Types Wrong and list its contents.

MIT
