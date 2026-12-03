//! Extract the chart package fixtures and report checks from the docs gallery's primary examples.
use richview_core::{
    CHART_TYPES,
    document::{RenderOptions, ReportFolder, check, render},
};
use serde_json::{Value, json};
use std::{env, fs, path::Path};

#[path = "support/package_docs.rs"]
mod package_docs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let output = args.next().ok_or("Pass a fixture directory")?;
    let output = Path::new(&output);
    let width: u32 = args.next().map_or(Ok(800), |value| value.parse())?;
    if !(240..=32_768).contains(&width) {
        return Err("The fixture width must be between 240 and 32768 CSS pixels".into());
    }
    let mut themes: Vec<String> = args.collect();
    if themes.is_empty() {
        themes = vec!["sleek".into(), "air".into()];
    }
    fs::create_dir_all(output)?;
    for &kind in CHART_TYPES {
        let (body, mut fixture) = package_docs::load(kind)?;
        let report =
            format!("---\ntitle: Chart example\nversion: \"1\"\n---\n\n```chart\n{body}\n```\n");
        let mut baseline = serde_json::Map::new();
        for theme in &themes {
            let options = RenderOptions {
                styles: vec![theme.clone()],
                report_folder: Some(ReportFolder {
                    root: format!("chart-example-{kind}"),
                    source: "report.rmd".into(),
                    files: vec!["report.rmd".into()],
                }),
                width: f64::from(width),
                chart_widths: vec![f64::from(width)],
                ..RenderOptions::default()
            };
            let mut checked = match check(&report, &options) {
                Ok(result) => {
                    json!({"checked": true, "diagnostics": result.diagnostics, "charts": result.charts.len()})
                }
                Err(diagnostics) => {
                    json!({"checked": false, "diagnostics": diagnostics, "charts": 0})
                }
            };
            if checked["checked"] == true {
                let rendered = render(&report, &options)
                    .map_err(|diagnostics| format!("{kind}/{theme}: {diagnostics:?}"))?;
                checked["reset"] =
                    json!(["zoom", "view"].into_iter().find(|mode| {
                        rendered.html.contains(&format!("data-rv-place=\"{mode}\""))
                    }));
                if let Some(payload) = rendered.charts.into_iter().next() {
                    let directory = output.join("report").join(theme);
                    fs::create_dir_all(&directory)?;
                    fs::write(
                        directory.join(format!("{kind}-payload.json")),
                        serde_json::to_vec(&payload)?,
                    )?;
                }
            }
            baseline.insert(theme.clone(), checked);
        }
        fixture["report"] = Value::Object(baseline);
        fs::write(
            output.join(format!("{kind}.json")),
            serde_json::to_vec_pretty(&fixture)?,
        )?;
    }
    fs::write(output.join("types.json"), serde_json::to_vec(CHART_TYPES)?)?;
    fs::write(
        output.join("matrix.json"),
        serde_json::to_vec(&json!({"width": width, "themes": themes}))?,
    )?;
    Ok(())
}
