//! Rasterise a prepared chart with the fonts its preset embeds.
use base64::{Engine, engine::general_purpose::STANDARD};
use resvg::{tiny_skia, usvg, usvg::fontdb};
use richview_chart_spec::{Drawing, fonts};
use std::{io::Read, sync::Arc};

// The render target holds one RGBA pixel for each of these positions (64 MiB).
const MAX_PIXELS: u64 = 4096 * 4096;

pub(crate) fn render(drawing: &Drawing, scale: f64) -> Result<Vec<u8>, String> {
    let payload = drawing.prepared.payload();
    let mut db = fontdb::Database::new();
    for asset in fonts::chart_fonts(payload) {
        let woff = STANDARD.decode(asset.data).map_err(|error| {
            format!("Could not read the bundled {} font: {error}", asset.family)
        })?;
        let bytes = wuff::decompress_woff2_with_custom_brotli(&woff, &mut |input, length| {
            let mut decoded = Vec::new();
            // Read one extra byte so the WOFF2 parser can reject overlong tables.
            brotli_decompressor::Decompressor::new(input, 4096)
                .take(length as u64 + 1)
                .read_to_end(&mut decoded)?;
            Ok(decoded)
        })
        .map_err(|error| {
            format!(
                "Could not decode the bundled {} font: {error:?}",
                asset.family
            )
        })?;
        let ids = db.load_font_source(fontdb::Source::Binary(Arc::new(bytes)));
        if ids.is_empty() {
            return Err(format!("Could not load the bundled {} font", asset.family));
        }
        // Use the CSS family and weight. A glyph subset may have a different font name.
        for id in ids {
            let Some(mut face) = db.face(id).cloned() else {
                return Err(format!("Could not find the bundled {} font", asset.family));
            };
            face.families.insert(
                0,
                (asset.family.into(), fontdb::Language::English_UnitedStates),
            );
            face.weight = fontdb::Weight(asset.weight);
            db.remove_face(id);
            db.push_face_info(face);
        }
    }
    let (_, body) = fonts::caption_fonts(payload);
    let primary = |stack: &'static str| {
        stack
            .split(',')
            .next()
            .unwrap_or(stack)
            .trim_matches([' ', '\'', '"'])
    };
    let body = primary(body);
    db.set_serif_family(body);
    db.set_sans_serif_family(body);
    let options = usvg::Options {
        fontdb: Arc::new(db),
        font_family: body.into(),
        ..usvg::Options::default()
    };

    let tree = usvg::Tree::from_str(&drawing.svg_for_raster(), &options)
        .map_err(|error| format!("Could not read the chart drawing: {error}"))?;
    let size = tree.size();
    let width = (f64::from(size.width()) * scale).round();
    let height = (f64::from(size.height()) * scale).round();
    if width < 1.0 || height < 1.0 {
        return Err("The scaled chart PNG must be at least one pixel wide and high.".into());
    }
    let pixels = width * height;
    if pixels > MAX_PIXELS as f64 {
        return Err(format!(
            "The scaled chart PNG needs {pixels} pixels. The PNG limit is {MAX_PIXELS} pixels."
        ));
    }
    let target = tiny_skia::IntSize::from_wh(width as u32, height as u32)
        .ok_or("Invalid chart PNG dimensions")?;
    let len = pixels as usize * 4;
    let mut data = Vec::new();
    data.try_reserve_exact(len)
        .map_err(|error| format!("Could not allocate the chart PNG: {error}"))?;
    data.resize(len, 0);
    let mut pixmap =
        tiny_skia::Pixmap::from_vec(data, target).ok_or("Invalid chart PNG dimensions")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(
            target.width() as f32 / size.width(),
            target.height() as f32 / size.height(),
        ),
        &mut pixmap.as_mut(),
    );
    pixmap
        .encode_png()
        .map_err(|error| format!("Could not encode the chart PNG: {error}"))
}
