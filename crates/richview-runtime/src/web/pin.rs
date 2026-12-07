//! The bar above a report, pinned: the host's slim bar (FEA-SF-66) on a hosted or docs report, else
//! the report's own bar with its company mark and name (FEA-RP-03). It stays at the top of the
//! window the whole time the reader scrolls, in both directions, so a live site's header is always
//! there. Once the report's own title has scrolled away, the host's bar names the report instead of
//! its access message. Copy link puts the page's address on the clipboard.
//!
//! The pinning itself is CSS (`position: sticky`, set by the `data-live` mark this module puts on the
//! bar once it has checked the page); the module decides only whether the bar shows at all. Without
//! the runtime the host's bar is static at the top and scrolls away with the page, as before, and the
//! report's own bar stays hidden. In a frame (a docs preview, an embed) the bar is removed: the page
//! around the frame has its own header. A deck keeps the host's static bar, as its slides fill the
//! window, and has no bar of its own.

use super::{document, on, window};
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Element, HtmlElement};

/// How long Copy link says "Copied", in milliseconds.
const COPIED_FOR: i32 = 1600;

pub(super) fn start() {
    // A host's bar stands in for the report's own (FEA-SF-66, FEA-RP-03): one bar, never two.
    let host = document()
        .query_selector(".rv-host-bar[data-rv-pin]")
        .ok()
        .flatten();
    let report = host.is_none();
    let Some(bar) = host
        .or_else(|| {
            document()
                .query_selector(".rv-report__bar[data-rv-pin]")
                .ok()
                .flatten()
        })
        .and_then(|e| e.dyn_into::<HtmlElement>().ok())
    else {
        return;
    };
    let window = window();
    let framed = window
        .parent()
        .ok()
        .flatten()
        .is_some_and(|parent| !js_sys::Object::is(&parent, &window));
    if framed {
        // The bar goes, and the report's own header mark, which the bar would have carried, stays.
        let _ = bar.set_attribute("data-rv-framed", "");
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-rv-framed", "");
        }
        return;
    }
    // A docs report's bar and the report's own bar wait for this check, so a preview frame never
    // flashes them; their room is kept meanwhile, so nothing below moves as they appear.
    bar.set_hidden(false);
    if report {
        show_mark(&bar);
    }
    for button in super::query_all(".rv-host-bar [data-rv-copy]") {
        copy_link(&button);
    }
    if document()
        .query_selector(".rv-slides")
        .ok()
        .flatten()
        .is_some()
    {
        return;
    }
    // Pinned: the bar sticks to the top of the window, and the report's own sticky parts and its
    // anchors keep clear of it.
    let _ = bar.set_attribute("data-live", "");
    if let Some(root) = document().document_element() {
        let _ = root.set_attribute("data-rv-bar", "");
    }
    follow_title(&bar);
}

/// The host's bar shows the report's title, copied as text from its heading, in place of its access
/// message once the heading has scrolled behind the bar. The report's own bar names the report from
/// the start and has no such slot.
fn follow_title(bar: &HtmlElement) {
    let (Some(slot), Some(title)) = (
        bar.query_selector(".rv-title").ok().flatten(),
        document()
            .query_selector(".rv-report__title")
            .ok()
            .flatten(),
    ) else {
        return;
    };
    let text = title.text_content().unwrap_or_default();
    slot.set_text_content(Some(
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .as_str(),
    ));
    let state = Rc::new(Follow {
        bar: bar.clone(),
        title,
        titled: Cell::new(None),
        queued: Cell::new(false),
    });
    state.update();
    let target: web_sys::EventTarget = window().into();
    for event in ["scroll", "resize"] {
        let state = state.clone();
        on(&target, event, move |_| state.clone().queue());
    }
}

struct Follow {
    bar: HtmlElement,
    title: Element,
    titled: Cell<Option<bool>>,
    queued: Cell<bool>,
}

impl Follow {
    fn queue(self: Rc<Self>) {
        if self.queued.replace(true) {
            return;
        }
        let state = self.clone();
        let frame = Closure::once_into_js(move || {
            state.queued.set(false);
            state.update();
        });
        let _ = window().request_animation_frame(frame.unchecked_ref());
    }

    fn update(&self) {
        let height = f64::from(self.bar.offset_height());
        let titled = self.title.get_bounding_client_rect().bottom() < height;
        if self.titled.replace(Some(titled)) != Some(titled) {
            toggle(&self.bar, "data-titled", titled);
        }
    }
}

/// The report's own bar shows the header's validated mark (STY-72): a copy of the element in the
/// page, so the file holds the image once; the header's own mark then stays for print.
fn show_mark(bar: &HtmlElement) {
    let (Some(slot), Some(mark)) = (
        bar.query_selector(".rv-report__bar-mark").ok().flatten(),
        document()
            .query_selector(".rv-report__header > .rv-report__logo")
            .ok()
            .flatten(),
    ) else {
        return;
    };
    let Ok(copy) = mark.clone_node_with_deep(true) else {
        return;
    };
    if let Ok(copy) = copy.dyn_into::<Element>() {
        // The name beside it is the mark's text; the copy is decoration.
        for image in copy
            .query_selector_all("img")
            .ok()
            .into_iter()
            .flat_map(|list| (0..list.length()).filter_map(move |i| list.item(i)))
        {
            if let Ok(image) = image.dyn_into::<Element>() {
                let _ = image.set_attribute("alt", "");
            }
        }
        let _ = slot.append_child(&copy);
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-rv-brand", "");
        }
    }
}

fn toggle(element: &Element, name: &str, on: bool) {
    if on {
        let _ = element.set_attribute(name, "");
    } else {
        let _ = element.remove_attribute(name);
    }
}

/// The page's address without its fragment, as the reader would share it.
fn address() -> String {
    let location = window().location();
    let href = location.href().unwrap_or_default();
    href.split('#').next().unwrap_or_default().to_owned()
}

/// Copy link writes the address to the clipboard and says "Copied" for a moment; where the browser
/// refuses, it says nothing, and the address bar still has the link.
fn copy_link(button: &Element) {
    let _ = button.remove_attribute("hidden");
    let target: web_sys::EventTarget = button.clone().into();
    let button = button.clone();
    on(&target, "click", move |_| {
        let Ok(navigator) = js_sys::Reflect::get(&window(), &"navigator".into()) else {
            return;
        };
        let Ok(clipboard) = js_sys::Reflect::get(&navigator, &"clipboard".into()) else {
            return;
        };
        let Ok(write) = js_sys::Reflect::get(&clipboard, &"writeText".into()) else {
            return;
        };
        let Some(write) = write.dyn_ref::<js_sys::Function>() else {
            return;
        };
        let Ok(promise) = write.call1(&clipboard, &address().into()) else {
            return;
        };
        let Ok(promise) = promise.dyn_into::<js_sys::Promise>() else {
            return;
        };
        let shown = button.clone();
        let done = Closure::once(move |_: JsValue| {
            let label = shown.query_selector("span").ok().flatten();
            let before = label.as_ref().and_then(|label| label.text_content());
            if let Some(label) = &label {
                label.set_text_content(Some("Copied"));
            }
            let _ = shown.set_attribute("data-copied", "");
            let later = shown.clone();
            let clear = Closure::once_into_js(move || {
                let _ = later.remove_attribute("data-copied");
                if let Some(label) = &label {
                    label.set_text_content(before.as_deref());
                }
            });
            let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(
                clear.unchecked_ref(),
                COPIED_FOR,
            );
        });
        let _ = promise.then(&done);
        done.forget();
    });
}
