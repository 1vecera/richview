//! Select the same bundled faces and glyph subsets that reports draw with.

use crate::theme;
use richview_chart::{layout::ChartTheme, payload::Payload};

pub mod report;

#[doc(hidden)]
pub struct FontAsset {
    pub id: &'static str,
    pub family: &'static str,
    pub weight: u16,
    pub range: &'static str,
    #[cfg(any(not(target_arch = "wasm32"), feature = "svg-fonts"))]
    pub data: &'static str,
    #[cfg(any(not(target_arch = "wasm32"), feature = "svg-fonts"))]
    pub license: &'static str,
    #[cfg(any(not(target_arch = "wasm32"), feature = "svg-fonts"))]
    pub notice: &'static str,
}

#[cfg(any(not(target_arch = "wasm32"), feature = "svg-fonts"))]
const fn font_bytes<const N: usize>(catalog: &str, offset: usize) -> [u8; N] {
    let (_, rest) = catalog.as_bytes().split_at(offset);
    match rest.first_chunk::<N>() {
        Some(bytes) => *bytes,
        None => panic!("invalid font catalog range"),
    }
}

macro_rules! face {
    ($family:literal, $weight:literal, $range:literal, $id:literal, $catalog:literal,
     $offset:literal, $length:literal, $license:literal) => {
        FontAsset {
            family: $family,
            weight: $weight,
            range: $range,
            id: $id,
            #[cfg(any(not(target_arch = "wasm32"), feature = "svg-fonts"))]
            data: {
                // Embed the face alone so the SVG Wasm need not carry the full report catalog.
                const BYTES: [u8; $length] =
                    font_bytes(include_str!(concat!("../assets/", $catalog)), $offset);
                match str::from_utf8(&BYTES) {
                    Ok(data) => data,
                    Err(_) => panic!("invalid font catalog encoding"),
                }
            },
            #[cfg(any(not(target_arch = "wasm32"), feature = "svg-fonts"))]
            license: $license,
            #[cfg(any(not(target_arch = "wasm32"), feature = "svg-fonts"))]
            notice: include_str!(concat!("../assets/font-licenses/", $license, ".txt")),
        }
    };
}

include!("../assets/chart-fonts.rs");

pub(crate) const PRESET: &str = "_rvPackagePreset";

#[doc(hidden)]
pub fn caption_fonts(payload: &Payload) -> (&'static str, &'static str) {
    let preset = payload.block[PRESET].as_str().unwrap_or("sleek");
    caption_fonts_for(preset)
}

fn caption_fonts_for(preset: &str) -> (&'static str, &'static str) {
    let tokens = theme::preset_tokens(preset);
    let body = tokens["font-text"].as_str().unwrap_or("system-ui");
    (tokens["font-display"].as_str().unwrap_or(body), body)
}

#[doc(hidden)]
pub fn font_assets() -> &'static [FontAsset] {
    FACES
}

fn first_family(stack: &str) -> &str {
    stack
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .trim_matches(['\'', '"'])
}

fn nearest_weight(family: &str, weight: u16) -> Option<u16> {
    FACES
        .iter()
        .filter(|face| face.family == family)
        .min_by_key(|face| face.weight.abs_diff(weight))
        .map(|face| face.weight)
}

#[doc(hidden)]
pub fn chart_fonts(payload: &Payload) -> impl Iterator<Item = &'static FontAsset> {
    let preset = payload.block[PRESET].as_str().unwrap_or("sleek");
    select_fonts(preset, &payload.theme)
}

/// Return the staged faces a chart in this preset requests at mount.
#[doc(hidden)]
pub fn preset_fonts(preset: &str) -> Vec<&'static FontAsset> {
    let chart = theme::theme(&serde_json::Value::from(preset)).screen;
    select_fonts(preset, &chart).collect()
}

fn select_fonts<'a>(
    preset: &str,
    chart: &'a ChartTheme,
) -> impl Iterator<Item = &'static FontAsset> + use<'a> {
    let (title, subtitle) = caption_fonts_for(preset);
    let title = first_family(title);
    let subtitle = first_family(subtitle);
    let title_weight = nearest_weight(title, 600);
    let subtitle_weight = nearest_weight(subtitle, 400);
    let chart_families = [
        first_family(&chart.data_font),
        first_family(chart.figures_font.as_deref().unwrap_or_default()),
        first_family(&chart.ui_font),
    ];
    FACES.iter().filter(move |face| {
        chart_families.contains(&face.family)
            || (face.family == title && Some(face.weight) == title_weight)
            || (face.family == subtitle && Some(face.weight) == subtitle_weight)
    })
}

#[cfg(any(not(target_arch = "wasm32"), feature = "svg-fonts"))]
pub(crate) fn embedded_fonts(payload: &Payload) -> (String, String) {
    use std::{collections::BTreeMap, fmt::Write};
    let mut css = String::new();
    let mut licenses = BTreeMap::new();
    for face in chart_fonts(payload) {
        let _ = writeln!(
            css,
            "@font-face{{font-family:\"{}\";font-weight:{};font-display:block;unicode-range:{};src:url(data:font/woff2;base64,{}) format(\"woff2\")}}",
            face.family, face.weight, face.range, face.data,
        );
        licenses.insert(face.license, face.notice);
    }
    let notices = licenses.values().copied().collect::<Vec<_>>().join("\n");
    (css, notices)
}

pub(crate) fn svg_fonts(_payload: &Payload) -> String {
    #[cfg(any(not(target_arch = "wasm32"), feature = "svg-fonts"))]
    {
        use richview_chart::svg::escape;
        let (css, notices) = embedded_fonts(_payload);
        let notices = escape(&notices)
            .replace('\r', "&#13;")
            .replace('\n', "&#10;");
        format!(
            "<metadata>{notices}</metadata><style>{}</style>",
            escape(&css)
        )
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "svg-fonts")))]
    String::new()
}
