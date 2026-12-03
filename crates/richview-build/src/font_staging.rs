//! Write browser font assets and bind their URLs into the chart Wasm glue.

use base64::{Engine, engine::general_purpose::STANDARD};
use richview_chart_spec::{
    fonts::{font_assets, preset_fonts},
    theme::preset_names,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::Path,
};

/// Stages the chart faces and their original notices beside the browser module.
pub(crate) fn stage_browser_fonts(output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let fonts = output.join("fonts");
    let notices = fonts.join("licenses");
    fs::create_dir_all(&notices)?;
    let mut ids = BTreeSet::new();
    let mut urls = String::new();
    for asset in font_assets() {
        fs::write(notices.join(format!("{}.txt", asset.license)), asset.notice)?;
        if ids.insert(asset.id) {
            let file = format!("{}.woff2", asset.id);
            fs::write(fonts.join(&file), STANDARD.decode(asset.data)?)?;
            writeln!(
                urls,
                "        {:?}: new URL(\"./fonts/{file}\", import.meta.url).href,",
                asset.id,
            )?;
        }
    }
    let plan: BTreeMap<_, BTreeSet<_>> = preset_names()
        .into_iter()
        .map(|name| {
            (
                name,
                preset_fonts(name).into_iter().map(|face| face.id).collect(),
            )
        })
        .collect();
    let plan = serde_json::to_string(&plan)?;
    let descriptors: BTreeMap<_, _> = font_assets()
        .iter()
        .map(|face| (face.id, (face.family, face.weight, face.range)))
        .collect();
    let descriptors = serde_json::to_string(&descriptors)?;

    // Keep bindgen's synchronous initializer available inside the inlined HTML module. The
    // staged module resolves literal URLs so JavaScript bundlers can copy and rewrite them.
    let glue_path = output.join("richview_charts.js");
    let glue = fs::read_to_string(&glue_path)?;
    let glue = glue
        .trim_end()
        .strip_suffix("export { initSync, __wbg_init as default };")
        .ok_or("chart font staging needs the pinned wasm-bindgen module footer")?;
    fs::write(
        glue_path,
        format!(
            r#"{glue}
const fontPlan = {plan};
const fontDescriptors = {descriptors};
const fontRequests = new Map();
const preparedFaces = new Map();
let fontSources;
let fontsConfigured = false;

function bundledFontSources() {{
    if (import.meta.url.startsWith("data:")) return;
    return fontSources ??= {{
{urls}    }};
}}

function requestFont(id, source) {{
    if (!fontRequests.has(id)) {{
        fontRequests.set(id, new Promise(resolve => {{
            const link = document.createElement("link");
            link.rel = "preload";
            link.as = "font";
            link.type = "font/woff2";
            link.crossOrigin = "anonymous";
            link.href = source;
            link.addEventListener("load", () => resolve(true), {{ once: true }});
            link.addEventListener("error", () => resolve(false), {{ once: true }});
            document.head.append(link);
        }}));
    }}
    return fontRequests.get(id);
}}

export function preloadChartFonts(spec, options) {{
    if (!globalThis.document?.head) return;
    const sources = bundledFontSources();
    if (!sources) return;
    const theme = options?.theme === undefined ? spec?.theme : options.theme;
    const fallback = theme && Object.hasOwn(theme, "colors") ? "air" : "sleek";
    const preset = typeof theme === "string" ? theme : theme?.preset ?? fallback;
    if (!Object.hasOwn(fontPlan, preset)) return;
    const ids = fontPlan[preset];
    const requests = ids.map(id => requestFont(id, sources[id]));
    if (fontsConfigured || !document.fonts || typeof FontFace !== "function") return;
    // Warm faces only when the entire preset has fetched during Wasm initialization.
    void Promise.all(requests).then(results => {{
        if (fontsConfigured || !results.every(Boolean)) return;
        for (const id of ids) {{
            if (preparedFaces.has(id)) continue;
            const [family, weight, unicodeRange] = fontDescriptors[id];
            const face = new FontFace(family, `url(${{JSON.stringify(sources[id])}}) format("woff2")`, {{
                weight: String(weight), unicodeRange, display: "block",
            }});
            preparedFaces.set(id, face);
            void face.load().catch(() => undefined);
        }}
    }}).catch(() => undefined);
}}

function configureBundledFonts() {{
    const fonts = bundledFontSources();
    if (!fonts) return;
    configureChartFonts(fonts);
    fontsConfigured = true;
    for (const [id, face] of preparedFaces) adoptPreloadedChartFont(id, face);
    preparedFaces.clear();
}}

async function initChart(input) {{
    const instance = await __wbg_init(input);
    configureBundledFonts();
    return instance;
}}

function initChartSync(input) {{
    const instance = initSync(input);
    configureBundledFonts();
    return instance;
}}

export {{ initChartSync as initSync, initChart as default }};
"#
        ),
    )?;
    Ok(())
}
