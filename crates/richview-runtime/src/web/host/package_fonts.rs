//! Register the package's report faces once per document before drawing the plot.
use super::{document, refresh_fonts};
use crate::package_api as api;
use richview_chart::payload::Payload;
use richview_chart_spec::fonts::{FontAsset, chart_fonts};
use std::{cell::RefCell, collections::BTreeMap};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{FontFace, FontFaceDescriptors, FontFaceLoadStatus};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Load {
    Pending,
    Ready,
    Failed,
}

type FaceKey = (&'static str, u16, &'static str);

thread_local! {
    static ASSETS: RefCell<BTreeMap<String, String>> = const { RefCell::new(BTreeMap::new()) };
    static LOADS: RefCell<BTreeMap<FaceKey, Load>> = const { RefCell::new(BTreeMap::new()) };
    static PRELOADED: RefCell<BTreeMap<String, FontFace>> = const { RefCell::new(BTreeMap::new()) };
}

/// Give the renderer the URLs of staged assets. The package hosts call this at startup.
#[wasm_bindgen(js_name = configureChartFonts)]
pub fn configure_chart_fonts(input: JsValue) -> Result<(), JsValue> {
    let value = api::input(&input, "fonts")?;
    let sources: BTreeMap<String, String> = serde_json::from_value(value)
        .map_err(|_| super::package::chart_error("The chart font assets could not be read"))?;
    ASSETS.with(|assets| assets.borrow_mut().extend(sources));
    Ok(())
}

/// Offer a detached font face that the package loader already started.
#[wasm_bindgen(js_name = adoptPreloadedChartFont)]
pub fn adopt_preloaded_chart_font(id: String, face: FontFace) {
    PRELOADED.with(|faces| faces.borrow_mut().insert(id, face));
}

fn key(font: &FontAsset) -> FaceKey {
    (font.family, font.weight, font.range)
}

fn load_face(font: &FontAsset, url: &str) -> Result<js_sys::Promise, JsValue> {
    let descriptors = FontFaceDescriptors::new();
    descriptors.set_weight(&font.weight.to_string());
    descriptors.set_unicode_range(font.range);
    descriptors.set_display("block");
    let url = serde_json::to_string(url).map_err(|_| JsValue::UNDEFINED)?;
    let face = FontFace::new_with_str_and_descriptors(
        font.family,
        &format!("url({url}) format(\"woff2\")"),
        &descriptors,
    )?;
    document().fonts().add(&face)?;
    face.load()
}

pub(super) fn load(payload: &Payload) {
    // Use the early faces only as a complete set. Otherwise keep the normal font load.
    let adopt_ready_set = PRELOADED.with(|faces| {
        let faces = faces.borrow();
        LOADS.with(|loads| {
            let loads = loads.borrow();
            !faces.is_empty()
                && chart_fonts(payload).all(|font| {
                    loads.get(&key(font)) == Some(&Load::Ready)
                        || faces
                            .get(font.id)
                            .is_some_and(|face| face.status() == FontFaceLoadStatus::Loaded)
                })
        })
    });
    for font in chart_fonts(payload) {
        let key = key(font);
        if LOADS.with(|loads| loads.borrow().contains_key(&key)) {
            continue;
        }
        let url = ASSETS.with(|assets| assets.borrow().get(font.id).cloned());
        // Native HTML installs the same faces in its inline style before it mounts the chart.
        let Some(url) = url else { continue };
        let preload = PRELOADED.with(|faces| faces.borrow_mut().remove(font.id));
        if adopt_ready_set
            && let Some(face) = preload
            && document().fonts().add(&face).is_ok()
        {
            LOADS.with(|loads| loads.borrow_mut().insert(key, Load::Ready));
            continue;
        }
        let Ok(loading) = load_face(font, &url) else {
            LOADS.with(|loads| loads.borrow_mut().insert(key, Load::Failed));
            continue;
        };
        LOADS.with(|loads| loads.borrow_mut().insert(key, Load::Pending));
        spawn_local(async move {
            let result = if JsFuture::from(loading).await.is_ok() {
                Load::Ready
            } else {
                Load::Failed
            };
            let complete = LOADS.with(|loads| {
                let mut loads = loads.borrow_mut();
                loads.insert(key, result);
                !loads.values().any(|state| *state == Load::Pending)
            });
            if complete {
                refresh_fonts();
            }
        });
    }
}

pub(super) fn pending(payload: &Payload) -> bool {
    has_status(payload, Load::Pending)
}

pub(super) fn failed(payload: &Payload) -> bool {
    has_status(payload, Load::Failed)
}

fn has_status(payload: &Payload, status: Load) -> bool {
    LOADS.with(|loads| {
        let loads = loads.borrow();
        chart_fonts(payload).any(|font| loads.get(&key(font)) == Some(&status))
    })
}
