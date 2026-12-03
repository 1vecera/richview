//! A preview frame that fits its report. The playground shows its report in a frame whose origin is
//! opaque, so the page around it cannot read how tall the report is. The playground marks the report
//! with `<meta name="richview-fit-preview">`; a marked report tells its parent its height whenever
//! that changes, and the parent sizes the frame to it, so a chart is never cut under its plot. A
//! report without the mark, or outside a frame, sends nothing.

use super::{document, window};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

/// The key of the message, and of the number in it.
const KEY: &str = "richview-preview-height";

/// The height the report stands, from the top of the page to the bottom of its last block and the
/// room under it.
fn height() -> Option<f64> {
    let root = document().query_selector(".rv-report").ok().flatten()?;
    let below = window()
        .get_computed_style(&root)
        .ok()
        .flatten()
        .and_then(|style| style.get_property_value("margin-bottom").ok())
        .and_then(|margin| margin.trim_end_matches("px").parse::<f64>().ok())
        .unwrap_or(0.0);
    let top = window().page_y_offset().unwrap_or(0.0);
    let bottom = root.get_bounding_client_rect().bottom() + top + below;
    (bottom.is_finite() && bottom > 0.0).then(|| bottom.ceil())
}

pub(super) fn start() {
    let marked = document()
        .query_selector("meta[name='richview-fit-preview']")
        .ok()
        .flatten()
        .is_some();
    let Some(parent) = window().parent().ok().flatten() else {
        return;
    };
    let Some(body) = document().body() else {
        return;
    };
    if !marked || js_sys::Object::is(parent.as_ref(), window().as_ref()) {
        return;
    }
    let last = std::cell::Cell::new(0.0f64);
    let callback = Closure::<dyn FnMut(js_sys::Array)>::new(move |_| {
        let Some(now) = height() else { return };
        if (now - last.get()).abs() < 1.0 {
            return;
        }
        last.set(now);
        let message = js_sys::Object::new();
        if js_sys::Reflect::set(&message, &KEY.into(), &now.into()).is_ok() {
            let _ = parent.post_message(&message, "*");
        }
    });
    if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
        observer.observe(&body);
        if let Some(report) = document().query_selector(".rv-report").ok().flatten() {
            observer.observe(&report);
        }
        std::mem::forget(observer);
    }
    callback.forget();
}
