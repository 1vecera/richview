//! The native HTML host writes only projected data and trusted runtime assets.
use base64::{Engine, engine::general_purpose::STANDARD};
use richview_chart_spec::{Diagnostic, Prepared};
use serde_json::json;

const MODULE: &str = include_str!(concat!(env!("OUT_DIR"), "/richview_charts.js"));
const WASM: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/richview_charts_bg.wasm"));

pub(crate) fn render(prepared: &Prepared) -> Result<String, Vec<Diagnostic>> {
    if MODULE.is_empty() || WASM.is_empty() {
        return Err(vec![
            Diagnostic::new(
                "error",
                "chart.failed",
                "The chart-only runtime assets must be staged before building richview-charts",
                "chart",
            )
            .with_location(None, "chart"),
        ]);
    }
    // Diagnostics are for the author. The browser only needs the projected data and theme.
    let payload = json!({"v": 1, "payload": prepared.payload(), "diagnostics": []});
    let payload = payload.to_string().replace('<', "\\u003c");
    let wasm = STANDARD.encode(WASM);
    let lang = &prepared.payload().lang;
    let (font_css, font_notices) = prepared.embedded_fonts();
    let font_notices = json!(font_notices).to_string().replace('<', "\\u003c");
    Ok(format!(
        "<!doctype html><html lang=\"{lang}\"><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>RichView chart</title><style>{font_css}</style>\
         <script type=\"application/json\" id=\"rv-font-notices\">{font_notices}</script>\
         <div id=\"chart\"></div>\
         <script id=\"prepared\" type=\"application/json\">{payload}</script>\
         <script type=\"module\">\n{MODULE}\n\
         const bytes = Uint8Array.from(atob('{wasm}'), c => c.charCodeAt(0));\n\
         initSync({{module: bytes}});\n\
         const chart = mountPrepared(document.getElementById('chart'), JSON.parse(document.getElementById('prepared').textContent));\n\
         window.addEventListener('pagehide', event => {{ if (!event.persisted) chart.dispose(); }});\n\
         </script></html>"
    ))
}
