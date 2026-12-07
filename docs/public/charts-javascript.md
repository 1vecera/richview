---
title: JavaScript & React
description: Build an interactive RichView chart in a browser or render SVG in Node.
styles: [scientific]
---

The JavaScript package builds typed chart specs and mounts them in a browser. Its browser renderer uses WebAssembly and WebGL 2. In Node, the separate SVG entry renders a static chart without a browser.

## Install

```sh
npm install @richviewai/richview-charts
```

The package is ECMAScript modules. Use a JavaScript bundler or TypeScript project that resolves package exports and serves the package's Wasm and font assets. React is an optional peer dependency; install React 18 or newer to use the React entry.

## Draw a first chart

Create a browser element and pass rows to a builder. The builder checks channel names against the row type.

```html
<div id="chart"></div>
```

```ts
import { line } from "@richviewai/richview-charts";

const rows = [
  { date: "2026-02-01", share: 0.21, country: "CZ" },
  { date: "2026-03-01", share: 0.31, country: "CZ" },
  { date: "2026-02-01", share: 0.24, country: "SK" },
  { date: "2026-03-01", share: 0.22, country: "SK" },
];

const chart = line(rows, {
  x: "date", y: "share", color: "country", title: "CZ leads since March",
})
  .subtitle("Monthly market share by country")
  .y({ format: "percent", label: "Share" })
  .highlight("CZ")
  .note("Price cut", { date: "2026-03-01", share: 0.31 })
  .rule({ y: 0.25 }, "Target")
  .theme("air");

const view = await chart.mount("#chart");
await view.settled();
console.log(view.diagnostics());
```

`settled()` resolves when the chart's current draw, required fonts and active motion have finished. Read `diagnostics()` for findings from the mounted view. Call `view.update(rows)` when the data changes, `view.resize()` after changing its available size, and `view.dispose()` when removing it.

## React

The React entry exports a component that mounts the same browser chart. Pass the chart spec and data separately.

```tsx
import { Chart } from "@richviewai/richview-charts/react";
import { line } from "@richviewai/richview-charts";

const chart = line(rows, { x: "date", y: "share", title: "Share over time" });

export function ShareChart() {
  return <Chart spec={chart.spec()} data={rows} theme="air" actions={["table", "png"]} />;
}
```

## Options and data

`chart.spec()` returns the portable JSON definition without observations. Named columns can avoid building row objects when data already uses buffers. Numeric columns accept `Float64Array`, `Int32Array` or `BigInt64Array`; mark a time column with `kind: "timestamp-ms"` and UTC millisecond values. Text columns accept strings and nulls. All columns must have the same length.

To see typed columns draw 500,000 points on your own device, open [Half a million points](https://richview.ai/docs/charts-half-million).

Mount options include `theme`, `locale`, `motion` and `actions`. Actions are enabled by default; pass `false` to hide them or an array to choose actions such as `table`, `png`, `csv`, `expand` and `reset`. Reset appears when the chart has a view to reset. The browser's Download PNG action renders a raster image at 2× density from the current chart data. Call `await validate(spec, data)` to get diagnostics without mounting.

## Render SVG in Node

Import `renderSvg` from the SVG entry. It loads the DOM-free Wasm renderer and returns an SVG string.

```ts
import { renderSvg } from "@richviewai/richview-charts/svg";

const svg = await renderSvg(chart.spec(), rows, { width: 800 });
```

The SVG embeds the chart fonts by default. Pass `embedFonts: false` when the destination already supplies them. The package does not provide a Node PNG renderer.

## Browser requirements

Interactive charts require WebGL 2. The package is supported in Chromium 111 or newer, Safari 16.2 or newer, and Firefox 113 or newer, with WebGL 2 enabled. A browser without a usable WebGL 2 context cannot draw the chart; its view reports `chart.failed` in diagnostics.

A browser mount accepts at most 507,904 rows in the row-backed Wasm workspace. Larger data returns a `chart.failed` diagnostic that states the attempted row count and workspace limit. For static output, render SVG in Node or use Python or Rust for PNG as well.
