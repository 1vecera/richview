---
title: Rust
description: Draw a chart from Rust and export SVG, PNG or interactive HTML.
styles: [scientific]
---

RichView Charts is a Rust library that draws charts from a table and a chart spec. Use the Rust builder to choose the chart and bind columns, or load a spec from another language. [RichView Charts overview](https://richview.ai/docs/charts-library).

## Install

Install Rust and Cargo. Create a project and add the chart library and `serde_json` for the data in this example.

```sh
cargo new --bin first-chart
cd first-chart
cargo add richview-charts serde_json
```

## Draw a first chart

Replace `src/main.rs` with this program. `Table::from_rows` reads one JSON object per observation. The builder uses the object's keys as column names.

```rust
use richview_charts::{Table, line};
use serde_json::json;
use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let rows = vec![
        json!({"month": "2026-02", "orders": 135}),
        json!({"month": "2026-03", "orders": 151}),
        json!({"month": "2026-04", "orders": 180}),
    ];
    let table = Table::from_rows(rows).map_err(|diagnostics| format!("{diagnostics:?}"))?;

    let chart = line(&table)
        .x("month")
        .y("orders")
        .title("Orders reached 180 in April");
    let svg = chart.to_svg(800.0)
        .map_err(|diagnostics| format!("{diagnostics:?}"))?;
    fs::write("orders.svg", svg)?;
    Ok(())
}
```

```sh
cargo run
```

Open `orders.svg` from the project directory. The SVG lays out the chart at 800 CSS pixels and embeds the chart's fonts.

## Use your own data

`Table::from_columns` takes named, typed columns with the same number of entries. Use it when your application already stores one array per column. Pass a borrowed table to a builder such as `line(&table)`.

`chart.spec()` gives you the versioned JSON definition. Keep the table alongside it if you want to draw the chart again. To draw a spec you received, pass the parsed JSON and a table to `Chart::from_spec(spec, table)`. [Chart spec reference](https://richview.ai/docs/charts-spec).

## Check a chart

`chart.validate()` returns diagnostics, including findings on a chart that can still draw. Use a diagnostic's `code` to identify the problem and its `path` to locate the setting or observation. The drawing methods return the diagnostics in `Err` when an error prevents rendering.

## Choose an export

| Method | Output |
| --- | --- |
| `to_svg(width)` | An SVG string. Call `embed_fonts(false)` when the destination supplies the chart's fonts. |
| `to_png(width)` | PNG bytes at twice the CSS width. An 800 CSS-pixel chart produces a 1,600-pixel-wide image. |
| `to_png_scaled(width, scale)` | PNG bytes at the given density. Scale must be positive and finite. The scaled image can contain up to 16,777,216 pixels. |
| `to_html()` | A self-contained interactive HTML page. The browser needs WebGL 2 to draw it. |

SVG and PNG render in the Rust process. The crate embeds the browser renderer in interactive HTML. If you build the crate from the repository, run `bash scripts/stage-charts.sh` from the repository root before compiling it for HTML export.

**Browser row limit.** A browser mount with more than 507,904 rows returns a `chart.failed` diagnostic giving the limit. [Browser requirements](https://richview.ai/docs/charts-javascript).
