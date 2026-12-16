//! Mount an isolated chart in an element the caller owns.
use super::{
    FONT_LOADS, FramePoll, PNG_WAITING, VIEWS, View, canvas_dpr, chart_parse_error, close_expanded,
    controls, document, draw, el, layout, listen, mount_chart, now, package_fonts, printing,
    readout_fading, reduced_motion, renderer_pending, slide, surface_changed, window,
    with_renderer,
};
use crate::package_api as api;
use crate::payload::Chart;
use richview_chart::layout::canvas_draw_scale;
use richview_chart::payload::Payload;
use richview_chart_spec::css::NOTICE;
use richview_chart_spec::theme::chart_dom_css;
use richview_chart_spec::{
    Diagnostic, MountDrawing, Prepared, Table, check_mount, draw_mount, figure_inset,
};
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{Element, HtmlDialogElement, HtmlElement};

pub(super) type ViewObserver = (web_sys::ResizeObserver, Closure<dyn FnMut(js_sys::Array)>);

type ViewRef = Rc<RefCell<View>>;
type Source = (Value, Option<Table>);

struct Shell {
    root: Option<HtmlElement>,
    previous: Option<HtmlElement>,
    focus: Option<HtmlElement>,
    modal: Option<HtmlDialogElement>,
    figure: HtmlElement,
    frame: HtmlElement,
}

impl Drop for Shell {
    fn drop(&mut self) {
        let Some(root) = &self.root else { return };
        // A failed preparation or mount restores the chart it replaced.
        if let Some(previous) = &self.previous
            && let Some(parent) = root.parent_node()
            && parent.replace_child(previous, root).is_ok()
        {
            if let Some(modal) = &self.modal
                && !modal.matches(":modal").unwrap_or(false)
            {
                let _ = modal.remove_attribute("open");
                let _ = modal.show_modal();
            }
            if let Some(focus) = &self.focus {
                let _ = focus.focus();
            }
        } else {
            root.remove();
        }
    }
}

#[path = "../../chart_css.rs"]
mod chart_css;

const TABLE_CSS: &str = include_str!("chart-table.css");
const FIGURE_CSS: &str = include_str!("chart-figure.css");

thread_local! {
    static NEXT_ID: Cell<u32> = const { Cell::new(0) };
    static SETTLING: RefCell<Vec<SettleWait>> = const { RefCell::new(Vec::new()) };
    static SETTLE_POLL: Cell<Option<FramePoll>> = const { Cell::new(None) };
    static SETTLE_CALLBACK: Closure<dyn Fn()> = Closure::new(poll_settling);
}

pub(super) fn chart_error(reason: &str) -> JsValue {
    api::error(&[
        Diagnostic::new("error", "chart.failed", reason, "chart").with_location(None, "chart")
    ])
}

fn mount_error(failure: JsValue) -> JsValue {
    if let Some(diagnostic) = api::value(&failure, "chart")
        .ok()
        .and_then(|value| serde_json::from_value::<Diagnostic>(value).ok())
    {
        api::error(&[diagnostic])
    } else {
        chart_error("The browser could not mount the chart")
    }
}

fn browser_element(element: JsValue) -> Result<Element, JsValue> {
    if web_sys::window()
        .and_then(|window| window.document())
        .is_none()
    {
        return Err(chart_error(
            "Mounting the chart requires a browser document",
        ));
    }
    element
        .dyn_into::<Element>()
        .map_err(|_| chart_error("Mounting the chart requires an element"))
}

fn option_error(path: &str, message: impl Into<String>) -> JsValue {
    api::error(&[
        Diagnostic::new("error", "block.schema", message, path).with_location(None, "chart")
    ])
}

fn checked_options(input: &JsValue, prepared: bool) -> Result<Value, JsValue> {
    let options = api::input(input, "options")?;
    if options.is_null() {
        return Ok(options);
    }
    let Some(fields) = options.as_object() else {
        return Err(option_error("options", "Expected an options object"));
    };
    for (name, value) in fields {
        let path = format!("options.{name}");
        match name.as_str() {
            "actions" => {}
            "motion" if value.is_boolean() => {}
            "motion" => return Err(option_error(&path, "Expected true or false")),
            "locale" if !prepared && value.is_string() => {}
            "locale" if !prepared => return Err(option_error(&path, "Expected a language tag")),
            "theme" if !prepared => {}
            _ => return Err(option_error(&path, format!("{path}: unknown option"))),
        }
    }
    Ok(options)
}

fn action_names(value: Option<&Value>) -> Result<String, JsValue> {
    let invalid = || {
        api::error(&[Diagnostic::new(
            "error",
            "block.schema",
            "options.actions: expected true, false or a list of table, png, csv, expand and reset",
            "options.actions",
        )
        .with_location(None, "chart")])
    };
    match value {
        None | Some(Value::Bool(true)) => Ok("all".to_owned()),
        Some(Value::Bool(false)) => Ok(String::new()),
        Some(Value::Array(values)) => values
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .filter(|name| super::action_ids().any(|id| id == *name))
                    .ok_or_else(invalid)
            })
            .collect::<Result<Vec<_>, _>>()
            .map(|names| names.join(" ")),
        _ => Err(invalid()),
    }
}

/// A mounted chart. Changes are confined to its own figure.
#[wasm_bindgen]
pub struct ChartHandle {
    element: Element,
    root: Option<HtmlElement>,
    view: Option<ViewRef>,
    source: Option<Source>,
    options: Value,
    actions: String,
    diagnostics: Vec<Diagnostic>,
    id: String,
}

impl ChartHandle {
    fn new(element: Element, options: Value) -> Result<Self, JsValue> {
        let actions = action_names(options.get("actions"))?;
        // Submit the shared programs before preparing geometry or installing the figure.
        with_renderer(|_| ());
        let id = NEXT_ID.with(|next| {
            let at = next.get();
            next.set(at.wrapping_add(1));
            format!("rv-mounted-chart-{at}")
        });
        Ok(Self {
            element,
            root: None,
            view: None,
            source: None,
            options,
            actions,
            diagnostics: Vec::new(),
            id,
        })
    }

    fn width(&self) -> f64 {
        (self.element.client_width() as f64).max(240.0)
    }

    fn install_spec(&mut self, spec: &Value, table: Option<&Table>) -> Result<(), JsValue> {
        let mut options = api::options(&self.options);
        options.width = self.width();
        let checked =
            check_mount(spec, table, &options).map_err(|diagnostics| api::error(&diagnostics))?;
        let shell = self.attach_shell(checked.shell())?;
        let width = f64::from(shell.frame.client_width());
        let draw_scale = canvas_draw_scale(width.max(240.0), canvas_dpr(printing()));
        let MountDrawing {
            prepared,
            columns,
            layout,
        } = draw_mount(checked, &options, width, draw_scale)
            .map_err(|diagnostics| api::error(&diagnostics))?;
        let (mut payload, diagnostics) = prepared.into_parts().map_err(|d| api::error(&d))?;
        self.configure_payload(&mut payload);
        let line = payload.source_line;
        let mut chart = Chart::from_package_columns(payload, columns)
            .map_err(|error| mount_error(chart_parse_error(error, line)))?;
        chart.set_mount_layout(layout, draw_scale);
        self.install(shell, chart, diagnostics)
    }

    fn install_prepared(&mut self, prepared: Prepared) -> Result<(), JsValue> {
        let (mut payload, diagnostics) = prepared.into_parts().map_err(|d| api::error(&d))?;
        self.configure_payload(&mut payload);
        let shell = self.attach_shell(&payload)?;
        let line = payload.source_line;
        let chart = Chart::from_payload(payload)
            .map_err(|error| mount_error(chart_parse_error(error, line)))?;
        self.install(shell, chart, diagnostics)
    }

    fn configure_payload(&self, payload: &mut Payload) {
        payload.id.clone_from(&self.id);
        if self.options["motion"].as_bool() == Some(false) {
            payload.theme.motion = false;
        }
    }

    fn attach_shell(&self, payload: &Payload) -> Result<Shell, JsValue> {
        let (figure, frame) = figure(payload, &self.actions, &self.id).map_err(mount_error)?;
        let root = chart_scope(payload, &figure, &self.id).map_err(mount_error)?;
        let previous = self
            .root
            .as_ref()
            .filter(|root| root.parent_element().as_ref() == Some(&self.element))
            .cloned();
        let focus = previous.as_ref().and_then(|root| {
            document()
                .active_element()
                .filter(|active| root.contains(Some(active)))
                .and_then(|active| active.dyn_into().ok())
        });
        let modal = previous.as_ref().and_then(|root| {
            root.query_selector("dialog:modal")
                .ok()
                .flatten()
                .and_then(|dialog| dialog.dyn_into().ok())
        });
        // Replace the same child so auto-fit grids and child selectors see the final shell.
        if let Some(previous) = &previous {
            self.element
                .replace_child(&root, previous)
                .map_err(mount_error)?;
        } else {
            self.element.append_child(&root).map_err(mount_error)?;
        }
        Ok(Shell {
            root: Some(root),
            previous,
            focus,
            modal,
            figure,
            frame,
        })
    }

    fn install(
        &mut self,
        mut shell: Shell,
        chart: Chart,
        diagnostics: Vec<Diagnostic>,
    ) -> Result<(), JsValue> {
        let from = self.view.as_ref().map(|view| {
            let v = view.borrow();
            v.glide.as_ref().map_or_else(
                || v.geometry.clone(),
                |(from, start, duration, pace)| {
                    super::glide_frame(from, &v.geometry, *start, *duration, *pace)
                },
            )
        });
        let allow_motion = chart.payload.theme.motion && !reduced_motion();
        let duration = chart.payload.theme.motion_profile.duration_ms;
        if !chart.controls.is_empty() {
            let row = el("div", "");
            row.set_inner_html(&chart.controls.html(&chart.controls.initial(), &self.id));
            shell
                .figure
                .insert_before(&row, Some(&shell.frame))
                .map_err(mount_error)?;
        }
        listen();
        package_fonts::load(&chart.payload);
        let view = mount_chart(&shell.figure, false, Some(chart)).map_err(mount_error)?;
        self.clear();
        self.root = shell.root.take();
        self.view = view;
        if allow_motion
            && duration > 0.0
            && let (Some(from), Some(view)) = (from, &self.view)
        {
            view.borrow_mut().glide = Some((from, now(), duration, super::Pace::Eased));
            animate(Rc::downgrade(view));
        }
        self.diagnostics = diagnostics;
        if self.view.is_none() {
            self.diagnostics.push(
                Diagnostic::new(
                    "error",
                    "chart.failed",
                    "This browser could not draw the WebGL chart",
                    "chart",
                )
                .with_location(None, "chart"),
            );
        }
        Ok(())
    }

    fn clear(&mut self) {
        if let Some(view) = self.view.take() {
            discard_waits(&view);
            if view.borrow().dialog.is_some() {
                close_expanded(&view);
            }
            VIEWS.with(|views| views.borrow_mut().retain(|v| !Rc::ptr_eq(v, &view)));
            controls::pause(&view);
            let mut view = view.borrow_mut();
            if let Some((observer, _callback)) = view.observer.take() {
                observer.disconnect();
            }
            if let Some(upload) = view.uploaded.take() {
                with_renderer(|renderer| renderer.release(upload));
            }
        }
        if let Some(root) = self.root.take() {
            root.remove();
        }
    }
}

impl Drop for ChartHandle {
    fn drop(&mut self) {
        self.clear();
    }
}

#[wasm_bindgen]
impl ChartHandle {
    /// Update the chart with a new spec or a new array of rows.
    pub fn update(&mut self, input: JsValue) -> Result<(), JsValue> {
        if self.root.is_none() {
            return Err(chart_error("The chart has been disposed"));
        }
        let Some((source_spec, _)) = &self.source else {
            // A prepared chart does not contain its original spec or unprojected data.
            api::check_row_list(&input, &["payload", "rows"], "chart.update.payload.rows")
                .map_err(|d| api::error(&d))?;
            return self.install_prepared(
                serde_json::from_value(api::input(&input, "chart.update")?)
                    .map_err(|_| chart_error("A prepared chart needs a new prepared payload"))?,
            );
        };
        if api::is_data_update(&input).map_err(|d| api::error(&d))? {
            let data = api::table(&input).map_err(|d| api::error(&d))?;
            let spec = source_spec.clone();
            self.install_spec(&spec, data.as_ref())?;
            self.source = Some((spec, data));
        } else {
            let spec = api::chart_input(&input, "chart.update")?;
            let (previous_spec, source_data) = self.source.take().expect("chart input is present");
            let result = self.install_spec(&spec, source_data.as_ref());
            self.source = Some((
                if result.is_ok() { spec } else { previous_spec },
                source_data,
            ));
            result?;
        }
        Ok(())
    }

    /// Recompute the chart at its element's width.
    pub fn resize(&self) {
        if let Some(view) = &self.view {
            let moved = {
                let v = view.borrow();
                surface_changed(&v, canvas_dpr(printing())) || slide::moved(&v)
            };
            if moved {
                layout(view, false);
            }
        }
    }

    /// Remove this chart's figure and release its view.
    pub fn dispose(&mut self) {
        self.clear();
        self.source = None;
    }

    /// Wait for this chart's draw, fonts and active motion.
    pub fn settled(&self) -> js_sys::Promise {
        let Some(view) = self.view.as_ref() else {
            return js_sys::Promise::reject(&chart_error("The chart has no drawable view"));
        };
        let painted_at_rest = {
            let mut v = view.borrow_mut();
            let painted_at_rest = v.settled && v.painted;
            v.settled = true;
            painted_at_rest
        };
        if !painted_at_rest {
            draw(view);
        }
        let weak = Rc::downgrade(view);
        js_sys::Promise::new(&mut |resolve, reject| {
            let wait = SettleWait {
                view: weak.clone(),
                start: now(),
                resolve,
                reject,
            };
            if let Some(wait) = wait.poll() {
                SETTLING.with(|settling| settling.borrow_mut().push(wait));
                schedule_settling();
            }
        })
    }

    /// Return the findings for this chart's most recent successful preparation.
    pub fn diagnostics(&self) -> Result<JsValue, JsValue> {
        api::json(&self.diagnostics)
    }
}

fn animate(view: Weak<RefCell<View>>) {
    let Some(active) = view.upgrade() else { return };
    let done = active
        .borrow()
        .glide
        .as_ref()
        .is_none_or(|(_, start, duration, _)| now() - start >= *duration);
    if done {
        active.borrow_mut().glide = None;
    }
    draw(&active);
    if !done {
        let callback = Closure::once_into_js(move || animate(view));
        let _ = window().request_animation_frame(callback.unchecked_ref());
    }
}

struct SettleWait {
    view: Weak<RefCell<View>>,
    start: f64,
    resolve: js_sys::Function,
    reject: js_sys::Function,
}

impl SettleWait {
    fn poll(self) -> Option<Self> {
        let Some(active) = self.view.upgrade() else {
            self.finish(Ok(()));
            return None;
        };
        let v = active.borrow();
        let pending = renderer_pending()
            || v.relayout
            || (v.fonts_due && FONT_LOADS.with(Cell::get) > 0)
            || v.glide.is_some()
            || v.animating
            || readout_fading(&v)
            || package_fonts::pending(&v.chart.payload);
        let result = if package_fonts::failed(&v.chart.payload) {
            Err("The chart font assets could not be loaded")
        } else if !pending {
            Ok(())
        } else if now() - self.start > 30_000.0 {
            Err("The chart did not settle")
        } else {
            return Some(self);
        };
        drop(v);
        self.finish(result);
        None
    }

    fn finish(self, result: Result<(), &str>) {
        match result {
            Ok(()) => {
                let _ = self.resolve.call0(&JsValue::NULL);
            }
            Err(message) => {
                let _ = self.reject.call1(&JsValue::NULL, &chart_error(message));
            }
        }
    }
}

fn schedule_settling() {
    if SETTLING.with(|settling| settling.borrow().is_empty())
        || SETTLE_POLL.with(|poll| poll.get().is_some())
    {
        return;
    }
    let scheduled =
        SETTLE_CALLBACK.with(|callback| FramePoll::schedule(callback.as_ref().unchecked_ref()));
    if let Some(scheduled) = scheduled {
        SETTLE_POLL.with(|poll| poll.set(Some(scheduled)));
    } else {
        for wait in SETTLING.with(RefCell::take) {
            wait.finish(Err("The chart did not settle"));
        }
    }
}

fn cancel_settle_poll() {
    if let Some(scheduled) = SETTLE_POLL.with(Cell::take) {
        scheduled.cancel();
    }
}

fn poll_settling() {
    cancel_settle_poll();
    let waits = SETTLING.with(RefCell::take);
    let pending: Vec<_> = waits.into_iter().filter_map(SettleWait::poll).collect();
    SETTLING.with(|settling| settling.borrow_mut().extend(pending));
    schedule_settling();
}

fn discard_waits(view: &ViewRef) {
    let view = Rc::downgrade(view);
    PNG_WAITING.with(|waiting| crate::png_queue::remove(&mut waiting.borrow_mut(), &view));
    let discarded: Vec<_> = SETTLING.with(|settling| {
        settling
            .borrow_mut()
            .extract_if(.., |wait| wait.view.ptr_eq(&view))
            .collect()
    });
    if SETTLING.with(|settling| settling.borrow().is_empty()) {
        cancel_settle_poll();
    }
    // A caller waiting on an installed view may finish once that view is disposed.
    for wait in discarded {
        wait.finish(Ok(()));
    }
}

fn chart_scope(payload: &Payload, figure: &HtmlElement, id: &str) -> Result<HtmlElement, JsValue> {
    let root = el("div", "");
    root.set_attribute("data-rv-chart-scope", id)?;
    root.style()
        .set_property("--rv-chart-inset", &format!("{}px", figure_inset(payload)))?;
    let style = el("style", "");
    let tokens =
        chart_css::scoped(&chart_dom_css(&payload.block), chart_css::ROOT).map_err(chart_error)?;
    let css = format!("{TABLE_CSS}{tokens}{FIGURE_CSS}").replace(chart_css::ROOT_ID, id);
    style.set_text_content(Some(&css));
    root.append_child(&style)?;
    root.append_child(figure)?;
    Ok(root)
}

fn figure(
    payload: &Payload,
    actions: &str,
    id: &str,
) -> Result<(HtmlElement, HtmlElement), JsValue> {
    let figure = el("figure", "rv-chart");
    figure.set_id(id);
    figure.set_attribute("data-rv-standalone", actions)?;
    figure.set_attribute("data-rv-chart", "")?;
    let head = el("figcaption", "rv-chart__head");
    let title_row = el("div", "rv-chart__titlerow");
    let title = payload.block["title"].as_str().unwrap_or_default();
    if !title.is_empty() {
        let heading = el("div", "rv-chart__title");
        heading.set_text_content(Some(title));
        title_row.append_child(&heading)?;
    }
    head.append_child(&title_row)?;
    if let Some(subtitle) = payload.block["subtitle"].as_str() {
        let line = el("div", "rv-chart__subtitle");
        line.set_text_content(Some(subtitle));
        head.append_child(&line)?;
    }
    figure.append_child(&head)?;
    let frame = el("div", "rv-chart__frame");
    let notice = el("p", "rv-chart__notice");
    notice.set_text_content(Some(NOTICE));
    frame.append_child(&notice)?;
    frame.set_attribute("aria-label", if title.is_empty() { "Chart" } else { title })?;
    figure.append_child(&frame)?;
    Ok((figure, frame))
}

/// Prepare and mount a spec and its data.
#[wasm_bindgen]
pub fn mount(
    element: JsValue,
    spec: JsValue,
    data: JsValue,
    options: JsValue,
) -> Result<ChartHandle, JsValue> {
    let spec = api::chart_input(&spec, "chart")?;
    let data = api::table(&data).map_err(|d| api::error(&d))?;
    let mut handle =
        ChartHandle::new(browser_element(element)?, checked_options(&options, false)?)?;
    handle.install_spec(&spec, data.as_ref())?;
    handle.source = Some((spec, data));
    Ok(handle)
}

/// Mount an opaque payload that the same Rust renderer already prepared.
#[wasm_bindgen(js_name = mountPrepared)]
pub fn mount_prepared(
    element: JsValue,
    prepared: JsValue,
    options: JsValue,
) -> Result<ChartHandle, JsValue> {
    api::check_row_list(&prepared, &["payload", "rows"], "prepared.payload.rows")
        .map_err(|d| api::error(&d))?;
    let prepared = serde_json::from_value(api::input(&prepared, "prepared")?)
        .map_err(|_| chart_error("The prepared chart could not be read"))?;
    let mut handle = ChartHandle::new(browser_element(element)?, checked_options(&options, true)?)?;
    handle.install_prepared(prepared)?;
    Ok(handle)
}
