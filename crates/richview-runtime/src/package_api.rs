//! Shared JS boundary for the chart-only browser and DOM-free server modules.
use richview_chart_spec::{Diagnostic, PrepareOptions};
use serde::Serialize;
use serde_json::Value;
use wasm_bindgen::prelude::*;

mod data;
mod workspace;
#[cfg(feature = "chart")]
pub(crate) use data::check_row_list;
#[cfg(feature = "chart")]
pub(crate) use data::is_data_update;
pub(crate) use data::table;

pub(crate) fn value(input: &JsValue, path: &str) -> Result<Value, Vec<Diagnostic>> {
    if input.is_null() || input.is_undefined() {
        return Ok(Value::Null);
    }
    let text = json_source(input, path)?;
    serde_json::from_str(&text).map_err(|_| invalid_json(path))
}

fn invalid_json(path: &str) -> Vec<Diagnostic> {
    vec![
        Diagnostic::new(
            "error",
            "block.schema",
            format!("{path}: expected a JSON value"),
            path,
        )
        .with_location(None, "chart"),
    ]
}

fn json_source(input: &JsValue, path: &str) -> Result<String, Vec<Diagnostic>> {
    js_sys::JSON::stringify(input)
        .map(String::from)
        .map_err(|_| invalid_json(path))
}

pub(crate) fn input(input: &JsValue, path: &str) -> Result<Value, JsValue> {
    value(input, path).map_err(|d| error(&d))
}

fn chart_value(input: &JsValue, path: &str) -> Result<Value, Vec<Diagnostic>> {
    data::check_row_list(input, &["data", "inline"], "chart.data.inline")?;
    value(input, path)
}

pub(crate) fn chart_input(input: &JsValue, path: &str) -> Result<Value, JsValue> {
    chart_value(input, path).map_err(|d| error(&d))
}

pub(crate) fn json(input: &impl Serialize) -> Result<JsValue, JsValue> {
    let text =
        serde_json::to_string(input).map_err(|error| JsValue::from_str(&error.to_string()))?;
    js_sys::JSON::parse(&text)
}

pub(crate) fn error(diagnostics: &[Diagnostic]) -> JsValue {
    json(&diagnostics).unwrap_or_else(|_| JsValue::from_str("Chart validation failed"))
}

pub(crate) fn options(options: &Value) -> PrepareOptions {
    let defaults = PrepareOptions::default();
    PrepareOptions {
        width: options["width"].as_f64().unwrap_or(defaults.width),
        theme: options.get("theme").cloned(),
        locale: options["locale"]
            .as_str()
            .map_or(defaults.locale, str::to_owned),
        motion: options["motion"].as_bool(),
        embed_fonts: options["embedFonts"]
            .as_bool()
            .unwrap_or(defaults.embed_fonts),
    }
}

/// Validate a spec and its optional rows.
#[wasm_bindgen]
pub fn validate(spec: JsValue, data: JsValue) -> Result<JsValue, JsValue> {
    let spec = match chart_value(&spec, "chart") {
        Ok(spec) => spec,
        Err(d) => return json(&d),
    };
    let table = match table(&data) {
        Ok(table) => table,
        Err(diagnostics) => return json(&diagnostics),
    };
    json(&richview_chart_spec::validate(&spec, table.as_ref()))
}

/// Draw a chart without reading a window or document.
#[cfg(feature = "svg")]
#[wasm_bindgen(js_name = renderSvg)]
pub fn render_svg(spec: JsValue, data: JsValue, opts: JsValue) -> Result<String, JsValue> {
    let spec = chart_input(&spec, "chart")?;
    let table = table(&data).map_err(|d| error(&d))?;
    let options = options(&input(&opts, "options")?);
    let drawing =
        richview_chart_spec::prepare(&spec, table.as_ref(), &options).map_err(|d| error(&d))?;
    Ok(drawing.svg())
}
