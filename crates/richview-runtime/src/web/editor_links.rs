//! Relay clicks from the hosted editor's opaque preview to its parent.
use super::{document, on, window};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use web_sys::{Element, MouseEvent};

pub(super) fn start() {
    if document()
        .query_selector("meta[name='richview-editor-preview']")
        .ok()
        .flatten()
        .is_none()
    {
        return;
    }
    let target: web_sys::EventTarget = document().into();
    on(&target, "click", |event| {
        let Some(mouse) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        if !event.is_trusted() || event.default_prevented() || mouse.button() != 0 {
            return;
        }
        let Some(anchor) = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|element| element.closest("a[href]").ok().flatten())
        else {
            return;
        };
        let Some(href) = anchor.get_attribute("href") else {
            return;
        };
        let lower = href.to_ascii_lowercase();
        if href.is_empty()
            || href.starts_with('#')
            || lower.starts_with("mailto:")
            || lower.starts_with("tel:")
        {
            return;
        }
        if let Ok(Some(parent)) = window().parent()
            && parent.post_message(&JsValue::from_str(&href), "*").is_ok()
        {
            event.prevent_default();
        }
    });
}
