---
title: Chart spec reference
description: Read the version 1 chart schema and map source columns to a chart.
styles: [scientific]
---

A chart spec is a versioned JSON object that describes what a RichView chart draws and how readers see it. Pass the observations alongside the spec when you call a package. The same definition works in JavaScript, Python and Rust. [Version 1 JSON Schema](https://richview.ai/docs/chart.v1.schema.json).

## Describe a chart

This spec draws monthly orders from a table with a `month` and an `orders` column. Each encoding names the source column that supplies a visual channel, such as a position on an axis.

```json
{
  "v": 1,
  "type": "line",
  "title": "Orders reached 180 in April",
  "encoding": {
    "x": "month",
    "y": "orders"
  }
}
```

Choose a title that states what readers should notice. Column names in the spec must match the input table. Use the chart type pages to choose a form, see an example and learn how readers can interact with it. [Chart gallery](https://richview.ai/docs/charts).

## Validate and share a spec

Write `"v": 1` when you store or exchange a spec. The package uses version 1 when you omit the version and reports an error for an unsupported major version. Keep the observations with the spec so another host can draw the same chart.

Use the JSON Schema to check the definition's shape. The package also checks the actual table and the drawing. For example, a valid encoding can still point to a missing column. A diagnostic gives the level, code, message and field or row path, such as `chart.encoding.y`.

The spec travels with the chart's labels, annotations and theme. Use the host's display options for choices about one mount, such as its available actions or display language. If you copy an example from a RichView report, pass its observations to the package as data. [JavaScript and React](https://richview.ai/docs/charts-javascript) · [Python and notebooks](https://richview.ai/docs/charts-python) · [Rust](https://richview.ai/docs/charts-rust).

## Set precision

Use `digits` for significant digits on the chart and `readout_digits` for significant digits in reader values. Readout precision must be at least as fine as the chart's. For a percentage, supply a fraction such as `0.31` for 31%.

A dense chart can draw representative points. Readers can still inspect the source observations at the author's precision in readouts, Table and CSV. The chart discloses the reduction in its diagnostics.

## Encodings by chart type

The table gives the required and optional channels for each chart type. The JSON Schema also describes the accepted shapes for chart settings and each channel.

<!-- richview:chart-package-types -->
