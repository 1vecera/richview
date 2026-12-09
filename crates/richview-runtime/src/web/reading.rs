//! The contents mark the section being read (FEA-RP-63): the link to the last heading above the
//! reading line carries `aria-current`. It is set once per animation frame after a scroll or
//! resize; nothing else on the page changes.

use super::{document, on, query_all, window};
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::Element;

/// A section is being read once its heading is above this share of the window's height.
const READ_LINE: f64 = 0.3;

pub(super) fn start() {
    let links = query_all(".rv-toc a[href^='#'], .rv-toc-fold a[href^='#']");
    let mut headings: Vec<(String, Element)> = Vec::new();
    for link in &links {
        let Some(id) = link
            .get_attribute("href")
            .and_then(|h| h.strip_prefix('#').map(str::to_owned))
        else {
            continue;
        };
        if headings.iter().any(|(seen, _)| *seen == id) {
            continue;
        }
        if let Some(heading) = document().get_element_by_id(&id) {
            headings.push((id, heading));
        }
    }
    if headings.is_empty() {
        return;
    }
    let state = Rc::new(Reading {
        links,
        headings,
        current: Cell::new(None),
        queued: Cell::new(false),
    });
    state.update();
    let target: web_sys::EventTarget = window().into();
    for event in ["scroll", "resize"] {
        let state = state.clone();
        on(&target, event, move |_| state.clone().queue());
    }
}

struct Reading {
    links: Vec<Element>,
    headings: Vec<(String, Element)>,
    current: Cell<Option<usize>>,
    queued: Cell<bool>,
}

impl Reading {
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
        let window = window();
        let height = window
            .inner_height()
            .ok()
            .and_then(|h| h.as_f64())
            .unwrap_or(0.0);
        let top = window.scroll_y().unwrap_or(0.0);
        let page = document()
            .document_element()
            .map_or(0.0, |e| f64::from(e.scroll_height()));
        let room = page - height;
        let at_end = room > 1.0 && top / room >= 0.999;
        // The last heading above the reading line; at the end of the page, the last section,
        // which may be too short for its heading to reach the line.
        let current = if at_end {
            Some(self.headings.len() - 1)
        } else {
            self.headings
                .iter()
                .rposition(|(_, h)| h.get_bounding_client_rect().top() <= height * READ_LINE)
        };
        if self.current.replace(current) == current {
            return;
        }
        let id = current.map(|i| self.headings[i].0.as_str());
        for link in &self.links {
            let href = link.get_attribute("href").unwrap_or_default();
            if id.is_some_and(|id| href.strip_prefix('#') == Some(id)) {
                let _ = link.set_attribute("aria-current", "location");
            } else {
                let _ = link.remove_attribute("aria-current");
            }
        }
    }
}
