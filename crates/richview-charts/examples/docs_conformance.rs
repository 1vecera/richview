//! Produce the native results for the same docs fixtures consumed by the chart Wasm tests.
use resvg::tiny_skia::Pixmap;
use richview_chart_spec::{PrepareOptions, prepare};
use richview_charts::{Chart, Table, Theme};
use serde_json::{Value, json};
use std::{env, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = env::args_os().nth(1).ok_or("Pass a fixture directory")?;
    let input = Path::new(&input);
    let kinds: Vec<String> = serde_json::from_slice(&fs::read(input.join("types.json"))?)?;
    let matrix: Value = serde_json::from_slice(&fs::read(input.join("matrix.json"))?)?;
    let css_width: u32 = serde_json::from_value(matrix["width"].clone())?;
    let themes: Vec<String> = serde_json::from_value(matrix["themes"].clone())?;
    let width = f64::from(css_width);
    for kind in kinds {
        let fixture: Value =
            serde_json::from_slice(&fs::read(input.join(format!("{kind}.json")))?)?;
        for theme in &themes {
            let output = input.join("native").join(theme);
            fs::create_dir_all(&output)?;
            let svg_path = output.join(format!("{kind}.svg"));
            let rows = serde_json::from_value(fixture["rows"].clone())?;
            let table = match Table::from_rows(rows) {
                Ok(table) => table,
                Err(diagnostics) => {
                    fs::write(
                        output.join(format!("{kind}.json")),
                        serde_json::to_vec(&json!({"table": diagnostics}))?,
                    )?;
                    continue;
                }
            };
            let chart = Chart::from_spec(fixture["spec"].clone(), table.clone())
                .theme(Theme::preset(theme));
            let (valid, diagnostics) = match chart.validate() {
                Ok(ok) => (true, ok),
                Err(errors) => (false, errors),
            };
            let options = PrepareOptions {
                width,
                ..PrepareOptions::default()
            };
            let drawing = prepare(&chart.spec(), Some(&table), &options);
            let matrix_diagnostics = match &drawing {
                Ok(drawing) => drawing.prepared.diagnostics(),
                Err(diagnostics) => diagnostics.as_slice(),
            };
            let svg = match chart.to_svg(width) {
                Ok(svg) => {
                    fs::write(svg_path, svg)?;
                    json!({"ok": true})
                }
                Err(diagnostics) => json!({"ok": false, "diagnostics": diagnostics}),
            };
            let png = match chart.to_png(width) {
                Ok(bytes) => {
                    // Inspect the SVG that resvg rasterises as well as the decoded image.
                    let drawing = drawing
                        .as_ref()
                        .map_err(|diagnostics| format!("{kind}/{theme}: {diagnostics:?}"))?;
                    fs::write(
                        output.join(format!("{kind}-raster.svg")),
                        drawing.svg_for_raster(),
                    )?;
                    fs::write(
                        output.join(format!("{kind}-payload.json")),
                        serde_json::to_vec(drawing.prepared.payload())?,
                    )?;
                    let image = Pixmap::decode_png(&bytes)?;
                    let background = image.pixel(0, 0).ok_or("PNG has no pixels")?;
                    let caption = image
                        .pixels()
                        .iter()
                        .take(image.width() as usize * 64)
                        .any(|pixel| *pixel != background);
                    let plot = image
                        .pixels()
                        .iter()
                        .skip(image.width() as usize * 128)
                        .any(|pixel| *pixel != background);
                    fs::write(output.join(format!("{kind}.png")), &bytes)?;
                    json!({
                        "ok": image.width() == css_width * 2 && caption && plot,
                        "width": image.width(),
                        "height": image.height(),
                        "caption": caption,
                        "plot": plot,
                        "bytes": bytes.len(),
                    })
                }
                Err(diagnostics) => json!({"ok": false, "diagnostics": diagnostics}),
            };
            let receipt = json!({
                "valid": valid,
                "diagnostics": diagnostics,
                "matrixDiagnostics": matrix_diagnostics,
                "svg": svg,
                "png": png,
            });
            fs::write(
                output.join(format!("{kind}.json")),
                serde_json::to_vec(&receipt)?,
            )?;
        }
    }
    Ok(())
}
