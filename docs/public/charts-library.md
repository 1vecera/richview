---
title: RichView Charts
description: Draw the same versioned chart from JavaScript, Python or Rust.
styles: [scientific]
---

RichView Charts is a chart library for JavaScript, Python and Rust. Each language sends chart settings and observations to the same Rust engine, so validation, geometry and diagnostics follow one implementation. The chart definition is versioned JSON; the observations travel separately.

Use these pages to [start in JavaScript](https://richview.ai/docs/charts-javascript), [Python](https://richview.ai/docs/charts-python) or [Rust](https://richview.ai/docs/charts-rust). The [chart spec reference](https://richview.ai/docs/charts-spec) explains the portable definition. The existing [RichView chart gallery](https://richview.ai/docs/charts) covers charts in RichView reports.

## Install

Install the package for the language you use:

```sh
npm install @richviewai/richview-charts
```

```sh
python -m pip install richview-charts
```

```sh
cargo add richview-charts
```

Python requires CPython 3.11 or newer. See the [JavaScript and browser requirements](https://richview.ai/docs/charts-javascript#browser-requirements), [Python wheel support](https://richview.ai/docs/charts-python#installation-and-supported-platforms), and [Rust setup](https://richview.ai/docs/charts-rust#install).

## See a chart

A small bar chart shows tickets sold in February, March and April. It requires JavaScript and WebGL 2.

{{charts-demo}}

## One chart across languages

A chart consists of a spec and its data. Builders in each language help create the spec, and the engine checks the channel names against the data. Use the same spec with another binding when you want to move a chart between applications; keep the observations alongside it.

The browser mount needs WebGL 2. JavaScript server rendering, Python and Rust can produce static SVG without a browser. Python and Rust can also produce static PNG. Browser mounts refuse data above the 507,904-row workspace limit with a `chart.failed` diagnostic.

## Documentation

- [JavaScript and React](https://richview.ai/docs/charts-javascript)
- [Python and notebooks](https://richview.ai/docs/charts-python)
- [Rust](https://richview.ai/docs/charts-rust)
- [Chart spec reference](https://richview.ai/docs/charts-spec)
- [Half a million points](https://richview.ai/docs/charts-half-million): draw a 500,000-point line chart on your own device
