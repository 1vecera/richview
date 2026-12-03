---
title: Python & notebooks
description: Draw RichView charts in Python and Jupyter, or export SVG and PNG.
styles: [scientific]
---

The Python package uses the RichView Rust engine to validate chart settings, draw SVG and PNG, and prepare an interactive Jupyter view. Give it rows or a dataframe from an optional adapter.

## Install

```sh
python -m pip install richview-charts
```

The package requires Python 3.11 or newer. Jupyter display support uses AnyWidget. Pandas, Polars and PyArrow adapters are optional; install the dataframe library you use separately.

## Draw a first chart

Create a chart from a list of dictionaries. Each dictionary is one observation and each key is a column name.

```python
import richview_charts as rv

rows = [
    {"date": "2026-02-01", "share": 0.21, "country": "CZ"},
    {"date": "2026-03-01", "share": 0.31, "country": "CZ"},
    {"date": "2026-02-01", "share": 0.24, "country": "SK"},
    {"date": "2026-03-01", "share": 0.22, "country": "SK"},
]

chart = (
    rv.line(rows, x="date", y="share", color="country", title="CZ leads since March")
    .subtitle("Monthly market share by country")
    .y(format="percent", label="Share")
    .highlight("CZ")
    .note("Price cut", date="2026-03-01", share=0.31)
    .rule(y=0.25, text="Target")
    .theme("air")
)
chart
```

In Jupyter, evaluate the chart as the final expression in a cell to display it. Call `chart.show(actions=["table", "png"], locale="cs-CZ", motion=False)` to choose actions, language and motion. `chart.validate()` returns engine diagnostics before display; `chart.diagnostics()` includes findings from the mounted notebook view.

## Export a file

```python
svg = chart.to_svg("share.svg", width=800)
png = chart.to_png("share.png", width=800, scale=2)
```

Both methods write the named file and return its text or bytes. The 2× PNG is 1,600 pixels wide. `chart.to_html("share.html")` writes a self-contained interactive document. HTML needs a browser with WebGL 2; SVG and PNG render in Python without a browser.

The exports embed the selected fonts. Pass `embed_fonts=False` to `to_svg` if the destination supplies them. Raster dimensions above 16,777,216 pixels produce a `ChartError` with the engine diagnostic.

## Dataframe adapters

Pass a pandas, Polars or PyArrow table instead of a list of dictionaries. These libraries are optional and can be installed independently. Use `chart.spec()` to share the versioned chart definition with JavaScript or Rust; keep the data with it because the spec names columns but does not contain observations.

## Installation and supported platforms

The package targets CPython 3.11 and newer through the stable ABI. Linux wheels are built for x86_64 and aarch64. The release rehearsal also covers macOS arm64, macOS x86_64 and Windows x86_64; confirm an appropriate wheel is published for your platform before installing. If pip cannot find a compatible wheel, use the source distribution with the Rust toolchain required by the package build.

Interactive notebook and HTML charts require WebGL 2. Browser mounts accept up to 507,904 rows in the Wasm workspace. A larger input reports `chart.failed` with the row count and limit. Static Python SVG and PNG export do not use that browser mount path.
