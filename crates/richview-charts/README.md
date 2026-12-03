# RichView Charts for Rust

A chart pairs a versioned JSON spec with a table. Use the Rust builder for a chart written in Rust, or `Chart::from_spec` for JSON produced by another binding. Both use the same Rust engine as a chart in a RichView report.

```rust
use richview_charts::{Table, line};
use serde_json::json;

let table = Table::from_rows(vec![
    json!({"month": "2026-03", "share": 0.23}),
    json!({"month": "2026-04", "share": 0.31}),
])?;
let chart = line(&table)
    .x("month")
    .y("share")
    .title("Share rose in April")
    .note("New offer", [("month", json!("2026-04")), ("share", json!(0.31))]);

let svg = chart.to_svg(800.0)?;
let png = chart.to_png(800.0)?;
# Ok::<(), Vec<richview_charts::Diagnostic>>(())
```

Every chart type has a named constructor in the same fluent form. For example, `interval(&table).x("month").lower("lo").upper("hi")` binds an interval's three required channels. The list channels `dimensions` and `detail` take arrays or iterators of column names. Use `label_column` for the text channel and `label` for an annotation. The chart type's required and supported channels are checked by `validate()`.

The public constructors include compile-checked examples from the chart docs. After editing a primary example, refresh the fixtures with `RICHVIEW_BLESS=1 cargo test -p richview-runtime --test package_builder_docs`. Regenerate the Rust surface and full examples with `RICHVIEW_BLESS=1 cargo test -p richview-charts --test builder_generation`.

`validate` returns the findings. `prepared` gives the browser a serializable chart with rows projected to reader precision. Use `locale("cs-CZ")` to set the display language. SVG includes the selected fonts unless you call `embed_fonts(false)`.

SVG and PNG include the title, subtitle, categorical legend and method note when the chart draws them. The preset places the legend above or below the plot.

`to_png(width)` lays out the chart at `width` CSS pixels and uses the report's Download PNG density of 2×. `to_png_scaled(width, scale)` accepts a positive finite density in image pixels per CSS pixel. Both use the preset's bundled fonts and round the scaled dimensions to whole pixels. A raster above 16,777,216 pixels returns a diagnostic. Run `cargo run -p richview-charts --example standalone -- --png > chart.png` to export the example.

Run `bash scripts/stage-charts.sh` before building this crate for native HTML exports. Staging copies the interactive renderer into the crate's `assets/` directory, which travels with a local Cargo package.

From the source checkout, the same staging command copies `fixtures/charts/demo.html` to `dist/charts/demo.html`. Serve that directory on loopback and open the demo to see a chart mounted from its spec and rows. The DOM-free module under `dist/charts/svg` renders SVG on a server with no browser.
