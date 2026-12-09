//! Moving through slides (FEA-RP-65, FEA-RP-73). The slides are one vertical sequence that
//! the page's stylesheet snaps to each slide, so the wheel, a swipe and the browser's own keys
//! work without this module. It adds what makes the sequence a deck: the keys a presenter
//! expects, a click on the stage (its left half goes back, its right half goes on), the previous
//! and next buttons (shown once as a hint, then reachable by keyboard and screen reader only),
//! the phone's counter, full screen and the slide in the address. How a step looks (a cut on a
//! stage, a glide down a phone's cards) is the stylesheet's (`scroll-behavior`), so reduced
//! motion jumps without a word here.

use super::{document, el, on, query_all, window};
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Element, HtmlElement, KeyboardEvent, MouseEvent};

/// What a key press asks for.
#[derive(Clone, Copy)]
enum Step {
    On,
    Back,
    First,
    Last,
}

/// The share of the window a slide taller than it moves by, so a line is read twice at most.
const PAGE: f64 = 0.9;

/// How long the two buttons show as a hint when the deck opens, in milliseconds.
const HINT_MS: i32 = 2200;

struct Deck {
    slides: Vec<Element>,
    count: HtmlElement,
    previous: HtmlElement,
    next: HtmlElement,
    current: Cell<usize>,
    queued: Cell<bool>,
    /// The address carries the slide only once the reader has moved.
    moved: Cell<bool>,
}

pub(super) fn start() {
    let slides = query_all("html[data-rv-slides] .rv-slide");
    if slides.is_empty() {
        return;
    }
    // The slides announce their own place ("Slide 4 of 12"); the counter is for the eye. The
    // counter and the two buttons stand in one layer over the window. A stage's count is in each
    // slide's foot and its buttons show for a moment as a hint; a phone's cards have a counter
    // and no buttons.
    let ui = el("div", "rv-slides__ui");
    let _ = ui.set_attribute("role", "group");
    let _ = ui.set_attribute("aria-label", "Slide controls");
    let count = el("div", "rv-slides__count");
    let _ = count.set_attribute("aria-hidden", "true");
    let previous = button("rv-slides__nav rv-slides__nav--previous", "Previous slide");
    let next = button("rv-slides__nav rv-slides__nav--next", "Next slide");
    for part in [&previous, &count, &next] {
        let _ = ui.append_child(part);
    }
    if let Some(body) = document().body() {
        let _ = body.append_child(&ui);
    }
    // The buttons show for a moment as a hint, as a class the stylesheet fades out (and a reader
    // who asks for reduced motion gets without a fade); nothing brings it back.
    let _ = ui.class_list().add_1("rv-slides__ui--hint");
    {
        let ui = ui.clone();
        let done = Closure::once_into_js(move || {
            let _ = ui.class_list().remove_1("rv-slides__ui--hint");
        });
        let _ = window()
            .set_timeout_with_callback_and_timeout_and_arguments_0(done.unchecked_ref(), HINT_MS);
    }
    let deck = Rc::new(Deck {
        slides,
        count,
        previous: previous.clone(),
        next: next.clone(),
        current: Cell::new(0),
        queued: Cell::new(false),
        moved: Cell::new(false),
    });
    if let Some(at) = addressed(deck.slides.len()) {
        deck.go(at, true);
    }
    deck.update();
    for (part, step) in [(previous, Step::Back), (next, Step::On)] {
        let deck = deck.clone();
        let this = part.clone();
        on(&part.into(), "click", move |event| {
            deck.step(step);
            // A click leaves the focus with the page, so the arrow keys go on moving the deck;
            // a key press on the button keeps it there.
            if event
                .dyn_ref::<MouseEvent>()
                .is_some_and(|click| click.detail() > 0)
            {
                let _ = this.blur();
            }
        });
    }
    let target: web_sys::EventTarget = window().into();
    for event in ["scroll", "resize"] {
        let deck = deck.clone();
        on(&target, event, move |_| deck.clone().queue());
    }
    {
        let deck = deck.clone();
        on(&target, "hashchange", move |_| {
            if let Some(at) = addressed(deck.slides.len())
                && at != deck.current.get()
            {
                deck.go(at, false);
            }
        });
    }
    let target: web_sys::EventTarget = document().into();
    {
        let deck = deck.clone();
        on(&target, "click", move |event| {
            if let Ok(event) = event.dyn_into::<MouseEvent>() {
                deck.click(&event);
            }
        });
    }
    on(&target, "keydown", move |event| {
        let Ok(event) = event.dyn_into::<KeyboardEvent>() else {
            return;
        };
        deck.key(&event);
    });
}

/// One of the two buttons: real, labelled and focusable; its arrow is the stylesheet's.
fn button(class: &str, label: &str) -> HtmlElement {
    let button = el("button", class);
    let _ = button.set_attribute("type", "button");
    let _ = button.set_attribute("aria-label", label);
    button
}

/// The slide the address names (`#slide=4`, counted from 1), as an index.
fn addressed(slides: usize) -> Option<usize> {
    let hash = window().location().hash().unwrap_or_default();
    let number: usize = hash
        .trim_start_matches('#')
        .strip_prefix("slide=")?
        .parse()
        .ok()?;
    (1..=slides).contains(&number).then(|| number - 1)
}

fn window_width() -> f64 {
    window()
        .inner_width()
        .ok()
        .and_then(|w| w.as_f64())
        .unwrap_or(0.0)
}

fn window_height() -> f64 {
    window()
        .inner_height()
        .ok()
        .and_then(|h| h.as_f64())
        .unwrap_or(0.0)
}

/// Whether the keys belong to what has focus: a chart, table or control reads the arrows and
/// Space itself, and a field takes every key.
fn held(target: Option<&Element>, key: &str) -> bool {
    let Some(target) = target else {
        return false;
    };
    let within = |selector: &str| target.closest(selector).ok().flatten().is_some();
    if within("input, select, textarea, [contenteditable], dialog[open]") {
        return true;
    }
    // The deck's own buttons are not a control that reads the arrows: only Space is theirs.
    if within(".rv-slides__nav") {
        return key == " ";
    }
    let paging = matches!(key, "PageDown" | "PageUp" | "Home" | "End");
    !paging && within("a[href], button, summary, [tabindex]")
}

/// What keeps its own click on a stage: a link, a control, a chart (which opens on the whole
/// stage), a table (it sorts and scrolls), anything with a focus of its own, and the page while
/// a chart is open.
fn owns_click(target: Option<&Element>) -> bool {
    let Some(target) = target else {
        return true;
    };
    let within = |selector: &str| target.closest(selector).ok().flatten().is_some();
    within(
        "a, button, input, select, textarea, label, summary, details, dialog, [tabindex], \
         [role='button'], [role='link'], [contenteditable], .rv-chart, .rv-table, \
         .rv-table-scroll, table, .rv-slides__ui",
    ) || document()
        .query_selector(".rv-chart--expanded")
        .ok()
        .flatten()
        .is_some()
}

impl Deck {
    /// A click on the stage: its left half goes back and its right half goes on. A stage is
    /// told by its buttons having a box (a phone's cards hide them); a drag that selected text,
    /// a double click, a modified click and what owns its click (see `owns_click`) are not steps.
    fn click(&self, event: &MouseEvent) {
        if event.default_prevented()
            || event.button() != 0
            || event.detail() != 1
            || event.ctrl_key()
            || event.meta_key()
            || event.alt_key()
            || event.shift_key()
            || self.next.get_client_rects().length() == 0
        {
            return;
        }
        if window()
            .get_selection()
            .ok()
            .flatten()
            .is_some_and(|selection| !selection.is_collapsed())
        {
            return;
        }
        let target = event.target().and_then(|t| t.dyn_into::<Element>().ok());
        if owns_click(target.as_ref()) {
            return;
        }
        let step = if f64::from(event.client_x()) < window_width() / 2.0 {
            Step::Back
        } else {
            Step::On
        };
        self.step(step);
    }

    fn queue(self: Rc<Self>) {
        if self.queued.replace(true) {
            return;
        }
        let deck = self.clone();
        let frame = Closure::once_into_js(move || {
            deck.queued.set(false);
            deck.update();
        });
        let _ = window().request_animation_frame(frame.unchecked_ref());
    }

    /// The slide across the middle of the window is the current one.
    fn update(&self) {
        let middle = window_height() / 2.0;
        let at = self
            .slides
            .iter()
            .position(|slide| slide.get_bounding_client_rect().bottom() > middle)
            .unwrap_or(self.slides.len() - 1);
        let previous = self.current.get();
        if at != previous {
            self.current.set(at);
            self.moved.set(true);
            let _ = self.slides[previous].remove_attribute("data-rv-current");
        }
        // The stage reads it, as the counter's colour over a slide set on a field.
        if !self.slides[at].has_attribute("data-rv-current") {
            let _ = self.slides[at].set_attribute("data-rv-current", "");
        }
        // The ends have nothing to step to.
        for (button, stops) in [
            (&self.previous, at == 0),
            (&self.next, at + 1 == self.slides.len()),
        ] {
            if stops {
                let _ = button.set_attribute("disabled", "");
            } else {
                let _ = button.remove_attribute("disabled");
            }
        }
        let label = format!("{} / {}", at + 1, self.slides.len());
        if self.count.text_content().as_deref() != Some(&label) {
            self.count.set_text_content(Some(&label));
        }
        if self.moved.get() {
            self.address(at);
        }
    }

    /// Replace-state, as the tabs do, so the back button leaves the slides in one step.
    fn address(&self, at: usize) {
        let hash = format!("#slide={}", at + 1);
        if window().location().hash().unwrap_or_default() == hash {
            return;
        }
        let Ok(history) = window().history() else {
            return;
        };
        let href = window().location().href().unwrap_or_default();
        let base = href.split('#').next().unwrap_or("");
        let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&format!("{base}{hash}")));
    }

    /// Bring a slide to the top of the window; `at_once` skips the stylesheet's glide, as for
    /// the slide the address opens on.
    fn go(&self, at: usize, at_once: bool) {
        let Some(slide) = self.slides.get(at) else {
            return;
        };
        let root = document()
            .document_element()
            .and_then(|root| root.dyn_into::<HtmlElement>().ok());
        if at_once && let Some(root) = &root {
            let _ = root.style().set_property("scroll-behavior", "auto");
        }
        slide.scroll_into_view();
        if at_once && let Some(root) = &root {
            let _ = root.style().remove_property("scroll-behavior");
        }
    }

    fn key(&self, event: &KeyboardEvent) {
        if event.default_prevented() || event.ctrl_key() || event.meta_key() || event.alt_key() {
            return;
        }
        let key = event.key();
        let target = event.target().and_then(|t| t.dyn_into::<Element>().ok());
        if held(target.as_ref(), &key) {
            return;
        }
        let step = match (key.as_str(), event.shift_key()) {
            (" ", false) | ("PageDown" | "ArrowRight" | "ArrowDown", _) => Step::On,
            (" ", true) | ("PageUp" | "ArrowLeft" | "ArrowUp", _) => Step::Back,
            ("Home", _) => Step::First,
            ("End", _) => Step::Last,
            ("f" | "F", _) => {
                event.prevent_default();
                full_screen();
                return;
            }
            _ => return,
        };
        event.prevent_default();
        self.step(step);
    }

    fn step(&self, step: Step) {
        let at = self.current.get();
        let last = self.slides.len() - 1;
        let height = window_height();
        let rect = self.slides[at].get_bounding_client_rect();
        match step {
            // A slide taller than the window (a phone, or one that grew) is read to its end
            // before the next one comes.
            Step::On if rect.bottom() > height + 1.0 => {
                window().scroll_by_with_x_and_y(0.0, (rect.bottom() - height).min(height * PAGE));
            }
            Step::Back if rect.top() < -1.0 => {
                window().scroll_by_with_x_and_y(0.0, rect.top().max(-height * PAGE));
            }
            Step::On if at < last => self.go(at + 1, false),
            Step::Back if at > 0 => self.go(at - 1, false),
            Step::First => self.go(0, false),
            Step::Last => self.go(last, false),
            _ => {}
        }
    }
}

/// Toggle full screen for the whole page; a browser that refuses (an embedded frame without the
/// permission) leaves the page as it is.
fn full_screen() {
    if document().fullscreen_element().is_some() {
        document().exit_fullscreen();
    } else if document().fullscreen_enabled()
        && let Some(root) = document().document_element()
    {
        let _ = root.request_fullscreen();
    }
}
