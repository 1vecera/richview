//! Sortable report tables (FEA-RP-22). A header button cycles its column through ascending,
//! descending and back to the author's order, announced through `aria-sort`. Rows reorder in
//! place, so focus stays on the header and an opened overflow stays open. Numbers sort by the
//! value each cell shows, which core puts on each numeric cell of its typed tables at the
//! precision the cell displays (FEA-CH-37), compared as decimal text; other text sorts by the
//! page's language, and empty cells stay last in both directions. Equal cells, including numbers
//! that show the same value, keep the author's order. A table cut at `max_rows` sorts every row
//! and keeps the first ones in view.
//!
//! A table marked for it gets a filter box (FEA-RP-70): a search field above its rows that keeps
//! the rows whose shown text holds every typed word, whatever the case or accents, and says how
//! many it kept. The static page has no field, so no control is dead before the runtime starts.
//! Sorting and filtering arrange the rows through one function, so each keeps the other.
//!
//! Every table block gets two tools (DRAFT-33): Expand, which opens the table in a dialog that
//! covers the window, its title, tools and headings standing at the top while the rows of a table
//! that fills it scroll, and a shorter table standing in the window's middle with room around its
//! rows (`compose_view`), and returns it to its place on Close, Escape or the browser's Back, and
//! Download, which saves
//! every row the author's data has, in the author's order, as a CSV or an Excel workbook. The
//! rows are read from the page and written by `richview_chart::sheet`, which is pure.

use super::{document, el, on, query_all, window};
use richview_chart::data::compare_decimal_text;
use richview_chart::sheet::{Cell, Sheet, file_stem};
use std::cmp::Ordering;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, HtmlElement};

/// A cell's sort key: empty, a number (as decimal text) or text.
#[derive(Debug, Clone, PartialEq)]
enum Key {
    Empty,
    Number(String),
    Text(String),
}

fn key(cell: Option<Element>) -> Key {
    let Some(cell) = cell else {
        return Key::Empty;
    };
    // Core marks every numeric cell with the value it shows; in its typed tables any other cell
    // is text, whatever it looks like (`"2"` from JSON, `45%` as written).
    if let Some(value) = cell.get_attribute("data-rv-sort-value") {
        return Key::Number(value.trim().to_owned());
    }
    let typed = cell
        .closest("table[data-rv-typed]")
        .ok()
        .flatten()
        .is_some();
    let raw = cell.text_content().unwrap_or_default();
    let raw = raw.trim();
    if raw.is_empty() || raw == "–" || raw == "—" || richview_chart::rows::is_missing_text(raw)
    {
        return Key::Empty;
    }
    if typed {
        return Key::Text(raw.to_owned());
    }
    // Grouped figures (9,007,199,254,740,993 or 9 007 199,5) read as the number they show, in
    // the page's language.
    let bare: String = raw
        .chars()
        .filter(|c| !matches!(c, '\u{202f}' | '\u{a0}' | ' '))
        .map(|c| if c == '\u{2212}' { '-' } else { c })
        .collect();
    let number = |t: &str| compare_decimal_text(t, t).is_some();
    if number(&bare) {
        return Key::Number(bare);
    }
    let comma = decimal_comma();
    let localized: String = bare
        .chars()
        .filter(|c| *c != if comma { '.' } else { ',' })
        .map(|c| if comma && c == ',' { '.' } else { c })
        .collect();
    if number(&localized) {
        Key::Number(localized)
    } else {
        Key::Text(raw.to_owned())
    }
}

/// The page's language, `en` when it names none.
fn lang() -> String {
    let lang = document()
        .document_element()
        .map(|e| e.get_attribute("lang").unwrap_or_default())
        .unwrap_or_default();
    if lang.is_empty() {
        "en".to_owned()
    } else {
        lang
    }
}

/// The page's language as `localeCompare`'s locales argument, so text sorts by the report's
/// language and not the browser's (cs: `ch` after `h`).
fn page_locale() -> js_sys::Array {
    js_sys::Array::of1(&lang().into())
}

/// Whether the page's language writes decimals with a comma (cs: 1,5).
fn decimal_comma() -> bool {
    let lang = lang();
    js_sys::Number::from(1.5)
        .to_locale_string(&lang)
        .as_string()
        .is_some_and(|s| s.contains(','))
}

/// Ascending order of two keys: numbers, then text, then empty cells.
fn compare(a: &Key, b: &Key) -> Ordering {
    match (a, b) {
        (Key::Number(x), Key::Number(y)) => compare_decimal_text(x, y).unwrap_or(Ordering::Equal),
        (Key::Text(x), Key::Text(y)) => js_sys::JsString::from(x.as_str())
            .locale_compare(y, &page_locale(), &js_sys::Object::new())
            .cmp(&0),
        (Key::Number(_), _) | (Key::Text(_), Key::Empty) => Ordering::Less,
        (_, Key::Number(_)) | (Key::Empty, Key::Text(_)) => Ordering::Greater,
        (Key::Empty, Key::Empty) => Ordering::Equal,
    }
}

/// The order a column moves to next: ascending, descending, then the author's.
fn next(current: Option<&str>) -> Option<bool> {
    match current {
        Some("ascending") => Some(true),
        Some("descending") => None,
        _ => Some(false),
    }
}

/// The static HTML has plain headers, so no button is dead before the runtime starts. Once it
/// runs, each header of a table's main head becomes a sort button (FEA-RP-22).
fn upgrade_headers() {
    for th in query_all(".rv-table th[data-rv-key]") {
        if th.query_selector("button").ok().flatten().is_some() {
            continue;
        }
        let Ok(button) = document().create_element("button") else {
            continue;
        };
        let label = th.text_content().unwrap_or_default();
        let _ = button.set_attribute("type", "button");
        let _ = button.set_attribute(
            "data-rv-sort",
            &th.get_attribute("data-rv-key").unwrap_or_default(),
        );
        let _ = button.set_attribute("aria-label", &format!("Sort by {}", label.trim()));
        while let Some(child) = th.first_child() {
            let _ = button.append_child(&child);
        }
        let _ = th.append_child(&button);
        if !th.has_attribute("aria-sort") {
            let _ = th.set_attribute("aria-sort", "none");
        }
    }
}

/// Folded rows, transcripts and every other disclosure print in full: open each for the print and close the
/// ones that were closed afterwards.
fn open_for_print() {
    const FOLDS: &str = ".rv-report details";
    let target: web_sys::EventTarget = window().into();
    on(&target, "beforeprint", |_| {
        for details in query_all(FOLDS) {
            if !details.has_attribute("open") {
                let _ = details.set_attribute("open", "");
                let _ = details.set_attribute("data-rv-print-opened", "");
            }
        }
    });
    on(&target, "afterprint", |_| {
        for details in query_all("details[data-rv-print-opened]") {
            let _ = details.remove_attribute("open");
            let _ = details.remove_attribute("data-rv-print-opened");
        }
    });
}

/// "Table" in the page's language, the name of a scroll box that overflows.
fn table_name() -> &'static str {
    match lang().split('-').next().unwrap_or("en") {
        "cs" | "sk" => "Tabulka",
        "de" => "Tabelle",
        "fr" => "Tableau",
        "es" => "Tabla",
        _ => "Table",
    }
}

/// "Equation" in the page's language, the name of a display formula that overflows.
fn equation_name() -> &'static str {
    match lang().split('-').next().unwrap_or("en") {
        "cs" => "Rovnice",
        "sk" => "Rovnica",
        "de" => "Gleichung",
        "fr" => "Équation",
        "es" => "Ecuación",
        _ => "Equation",
    }
}

/// "Code" in the page's language, the name of a code block that overflows.
fn code_name() -> &'static str {
    match lang().split('-').next().unwrap_or("en") {
        "cs" | "sk" => "Kód",
        "de" => "Code",
        "fr" => "Code",
        "es" => "Código",
        _ => "Code",
    }
}

/// A scroll box that overflows becomes a keyboard-reachable named region; one that fits is plain
/// markup, so it adds no tab stop (WCAG 2.1.1, 4.1.2). Tables, display formulas and code blocks
/// scroll; a table's region takes its caption as its name, as a chart's Table does ("Data for"
/// its title), and a table box shows on each side that has more that it scrolls.
fn mark_scrollers() {
    for (selector, name) in [
        (
            ".rv-table-scroll, div.rv-table, .rv-chart__table",
            table_name(),
        ),
        (".rv-report__body .rv-math", equation_name()),
        (".rv-report__body pre", code_name()),
    ] {
        for node in super::query_all(selector) {
            mark_scroller(&node, name);
        }
    }
}

/// A chart's Table, once it is on the page or rebuilt: a named region while it scrolls, with its
/// edge cues.
pub fn mark_table(node: &Element) {
    mark_scroller(node, table_name());
    watch(node);
}

/// The verdict on a table block's short labels, `line` or `wrap`.
const LABELS: &str = "data-rv-labels";
const FOLDED_TABLES: &str = "div.rv-table:has(> details.rv-table__overflow)";

/// Every table block that holds a short label (`td.label`, such as `Store 40`).
fn label_tables() -> Vec<Element> {
    query_all("div.rv-table")
        .into_iter()
        .filter(|t| t.query_selector("td.label").ok().flatten().is_some())
        .collect()
}

/// Decide whether each table block's short labels stand on one line (FEA-RP-19). One line when
/// the table then fits its box and is no taller than with them wrapped, or when it scrolls
/// sideways either way and is no taller. Wrapped at their words otherwise: when that is what
/// makes the table fit, so a table that fits never starts to scroll sideways for its labels,
/// and when whole labels would squeeze another column onto more lines than they save. The
/// verdict is `data-rv-labels` on the block.
///
/// The tables are tried together: each is measured as it stands, all are set the other way
/// and measured again, and only those whose verdict is the first way are set back. So a pass
/// lays the page out twice however many tables it measures.
fn fit_labels(tables: &[Element]) {
    /// A block's height and whether its table is wider than it.
    fn measure(t: &Element) -> (f64, bool) {
        (
            t.get_bounding_client_rect().height(),
            t.scroll_width() > t.client_width() + 1,
        )
    }
    let tables: Vec<&Element> = tables
        .iter()
        .filter(|t| t.is_connected() && t.query_selector("td.label").ok().flatten().is_some())
        .collect();
    // A table the runtime has not judged starts on one line.
    for t in &tables {
        if !matches!(t.get_attribute(LABELS).as_deref(), Some("line" | "wrap")) {
            let _ = t.set_attribute(LABELS, "line");
        }
    }
    let first: Vec<(bool, (f64, bool))> = tables
        .iter()
        .map(|t| {
            (
                t.get_attribute(LABELS).as_deref() == Some("line"),
                measure(t),
            )
        })
        .collect();
    for (t, (line, _)) in tables.iter().zip(&first) {
        let _ = t.set_attribute(LABELS, if *line { "wrap" } else { "line" });
    }
    let second: Vec<(f64, bool)> = tables.iter().map(|t| measure(t)).collect();
    for ((t, (was_line, one)), other) in tables.iter().zip(first).zip(second) {
        let ((line_height, line_over), (wrap_height, wrap_over)) =
            if was_line { (one, other) } else { (other, one) };
        let line = line_height <= wrap_height + 0.5 && (!line_over || wrap_over);
        // The table stands the other way now: set it back when the verdict is the first way.
        if line == was_line {
            let _ = t.set_attribute(LABELS, if line { "line" } else { "wrap" });
        }
    }
}

/// Copy the visible table's used column widths into its fold, even while it is closed.
/// Read every header before writing any of the measured widths.
fn fit_folds(tables: &[Element]) {
    let measured: Vec<_> = tables
        .iter()
        .filter_map(|wrap| {
            if wrap.has_attribute("data-rv-expanded") {
                return None;
            }
            let fold: HtmlElement = wrap
                .query_selector(":scope > details.rv-table__overflow > table.rv-table__part")
                .ok()??
                .dyn_into()
                .ok()?;
            let main = wrap
                .query_selector(":scope > table.rv-table__part")
                .ok()??;
            let width = main.get_bounding_client_rect().width();
            let headers = main.query_selector_all("thead th").ok()?;
            let cols = fold.query_selector_all("colgroup col").ok()?;
            if width <= 0.0 || headers.length() == 0 || headers.length() != cols.length() {
                return None;
            }
            let columns = (0..cols.length())
                .map(|i| {
                    let header: Element = headers.item(i)?.dyn_into().ok()?;
                    let col: HtmlElement = cols.item(i)?.dyn_into().ok()?;
                    Some((col, header.get_bounding_client_rect().width()))
                })
                .collect::<Option<Vec<_>>>()?;
            Some((fold, width, columns))
        })
        .collect();
    let set_width = |element: &HtmlElement, property: &str, width: f64| {
        let style = element.style();
        let value = format!("{width}px");
        if style.get_property_value(property).ok().as_deref() != Some(value.as_str()) {
            let _ = style.set_property(property, &value);
        }
    };
    for (fold, width, columns) in measured {
        set_width(&fold, "--rv-fold-width", width);
        // The disclosure is as wide as the table. A box that scrolls moves it with the table, and
        // its summary, stuck to the box's left edge, stays in view only inside it: left as wide
        // as the box, it scrolled away with the folded rows at the end of a wide table.
        if let Some(details) = fold
            .parent_element()
            .and_then(|parent| parent.dyn_into::<HtmlElement>().ok())
        {
            set_width(&details, "min-width", width);
        }
        for (column, width) in columns {
            set_width(&column, "--rv-fold-column", width);
        }
        if !fold.has_attribute("data-rv-fold-fit") {
            let _ = fold.set_attribute("data-rv-fold-fit", "");
        }
    }
}

fn mark_scroller(node: &Element, name: &str) {
    let table = node
        .matches(".rv-table-scroll, div.rv-table, .rv-chart__table")
        .unwrap_or(false);
    // A chart's Table scrolls down as well as across (24rem high).
    let overflows = node.scroll_width() > node.client_width() + 1
        || (node.class_list().contains("rv-chart__table")
            && node.scroll_height() > node.client_height() + 1);
    let name = if table {
        node.query_selector("caption, .rv-table__title")
            .ok()
            .flatten()
            .and_then(|c| c.text_content())
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| name.to_owned())
    } else {
        name.to_owned()
    };
    if overflows {
        let _ = node.set_attribute("tabindex", "0");
        let _ = node.set_attribute("role", "region");
        if !node.has_attribute("aria-label") {
            let _ = node.set_attribute("aria-label", &name);
        }
    } else {
        let _ = node.remove_attribute("tabindex");
        let _ = node.remove_attribute("role");
        if node.get_attribute("aria-label").as_deref() == Some(name.as_str()) {
            let _ = node.remove_attribute("aria-label");
        }
    }
    if table {
        cue(node);
    }
}

/// A table box whose content is wider than it shows so: on each side that has more, an
/// edge cue fades the content into the surface the box sits on, and leaves when the reader reaches
/// that end, so a value the box cuts is never read as whole. The box is marked while it is too
/// narrow (`data-rv-cues`, which makes it a grid whose cues stick to its sides) and with the sides
/// that have more (`data-rv-more`), kept as the reader scrolls. What stands with the table (a
/// chart Table's status line, Show all) stays in place while only the columns scroll, as wide as
/// the box at most (`--rv-box-w`).
fn cue(node: &Element) {
    if node.scroll_width() <= node.client_width() + 1 {
        let _ = node.remove_attribute("data-rv-cues");
        let _ = node.remove_attribute("data-rv-more");
        return;
    }
    if !node.has_attribute("data-rv-cues") {
        let _ = node.set_attribute("data-rv-cues", "");
    }
    if let Some(html) = node.dyn_ref::<web_sys::HtmlElement>() {
        // The cue fades into the surface the box sits on: the page, a chart's card, the dialog.
        if let Some(surface) = surface(node) {
            let _ = html.style().set_property("--rv-cue-surface", &surface);
        }
        let width = format!("{}px", node.client_width());
        let _ = html.style().set_property("--rv-box-w", &width);
    }
    if !node.has_attribute("data-rv-cue-wired") {
        let _ = node.set_attribute("data-rv-cue-wired", "");
        let box_ = node.clone();
        let target: web_sys::EventTarget = node.clone().into();
        on(&target, "scroll", move |_| sides(&box_));
    }
    sides(node);
}

/// The colour of the nearest surface under `node`, its own background included.
fn surface(node: &Element) -> Option<String> {
    let mut at = Some(node.clone());
    while let Some(e) = at {
        let colour = window()
            .get_computed_style(&e)
            .ok()
            .flatten()
            .and_then(|s| s.get_property_value("background-color").ok())
            .unwrap_or_default();
        let clear = colour.is_empty()
            || colour == "transparent"
            || colour.ends_with(", 0)")
            || colour.ends_with("/ 0)");
        if !clear {
            return Some(colour);
        }
        at = e.parent_element();
    }
    None
}

/// Mark the sides of a cued box that have more: left and right as the reader sees them, in either
/// writing direction.
fn sides(node: &Element) {
    if !node.has_attribute("data-rv-cues") {
        return;
    }
    let more = more_sides(node);
    if node.get_attribute("data-rv-more").as_deref() != Some(more) {
        let _ = node.set_attribute("data-rv-more", more);
    }
}

/// The sides of a box that scrolls sideways with more to show, as the reader sees them.
fn more_sides(node: &Element) -> &'static str {
    let max = f64::from(node.scroll_width() - node.client_width());
    // Every engine counts a right-to-left box's scroll from 0 at its start down to -max.
    let at = f64::from(node.scroll_left()).abs();
    let rtl = window()
        .get_computed_style(node)
        .ok()
        .flatten()
        .and_then(|s| s.get_property_value("direction").ok())
        .is_some_and(|d| d == "rtl");
    let (behind, ahead) = (at > 1.0, at < max - 1.0);
    let (left, right) = if rtl {
        (ahead, behind)
    } else {
        (behind, ahead)
    };
    match (left, right) {
        (true, true) => "left right",
        (true, false) => "left",
        (false, true) => "right",
        (false, false) => "",
    }
}

thread_local! {
    /// Watches table boxes and their tables: when one grows or shrinks (its fonts arrive, a fold
    /// opens, the window narrows, a dialog opens), its labels and every box's marks are measured
    /// again on the next frame.
    static WATCHER: std::cell::RefCell<Option<web_sys::ResizeObserver>> = const { std::cell::RefCell::new(None) };
    /// What the next frame measures again.
    static PENDING: std::cell::RefCell<Pending> = const {
        std::cell::RefCell::new(Pending { scheduled: false, all: false, tables: Vec::new() })
    };
}

/// The label tables the next frame measures again: all of them, or the ones named.
struct Pending {
    scheduled: bool,
    all: bool,
    tables: Vec<Element>,
}

/// Which tables' labels a change can have moved.
enum Changed<'a> {
    /// The window, the fonts: any table.
    Any,
    /// One table block: its rows, its headings or its box.
    Table(&'a Element),
    /// A box that holds no label table: only the scroll marks follow.
    Marks,
}

/// Measure again on the next frame: table labels, scroll marks, then folded columns.
/// Window resizes, the size observer's notes, fonts that finish
/// loading and a filter or sort that changes a table's rows all ask here, and one frame answers
/// however many asked, so a burst of resize events costs one pass.
fn refit(changed: Changed) {
    let first = PENDING.with(|pending| {
        let mut pending = pending.borrow_mut();
        match changed {
            Changed::Any => pending.all = true,
            Changed::Table(table) => {
                if !pending.all && !pending.tables.iter().any(|t| t == table) {
                    pending.tables.push(table.clone());
                }
            }
            Changed::Marks => {}
        }
        !std::mem::replace(&mut pending.scheduled, true)
    });
    if !first {
        return;
    }
    let next = wasm_bindgen::closure::Closure::once_into_js(|| {
        let (all, tables) = PENDING.with(|pending| {
            let mut pending = pending.borrow_mut();
            pending.scheduled = false;
            (
                std::mem::take(&mut pending.all),
                std::mem::take(&mut pending.tables),
            )
        });
        let folds = if all {
            fit_labels(&label_tables());
            query_all(FOLDED_TABLES)
        } else {
            fit_labels(&tables);
            tables
        };
        mark_scrollers();
        fit_folds(&folds);
        for view in query_all("dialog.rv-table-dialog[open]") {
            fit_view(&view);
        }
    });
    let _ = window().request_animation_frame(next.unchecked_ref());
}

/// Watch a table box and its tables.
fn watch(node: &Element) {
    WATCHER.with(|w| {
        let mut w = w.borrow_mut();
        if w.is_none() {
            let callback = wasm_bindgen::closure::Closure::<dyn FnMut(js_sys::Array)>::new(
                |entries: js_sys::Array| {
                    // Measure on the next frame, not while the observer delivers its notes: the
                    // table blocks whose box or table changed size, and every box's marks.
                    for entry in entries.iter() {
                        let block = js_sys::Reflect::get(&entry, &"target".into())
                            .ok()
                            .and_then(|target| target.dyn_into::<Element>().ok())
                            .and_then(|target| target.closest("div.rv-table").ok().flatten());
                        match block {
                            Some(block) => refit(Changed::Table(&block)),
                            None => refit(Changed::Marks),
                        }
                    }
                },
            );
            *w = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()).ok();
            callback.forget();
        }
        if let Some(observer) = w.as_ref()
            && let Ok(tables) = node.query_selector_all("table")
        {
            observer.observe(node);
            for i in 0..tables.length() {
                if let Some(t) = tables.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                    observer.observe(&t);
                }
            }
        }
    });
}

/// The filter box's words in the page's language: its label, "{n} of {m} rows", the line when
/// no row matches, and the note that a total row still sums every row.
struct Words {
    label: &'static str,
    count: fn(usize, usize) -> String,
    none: &'static str,
    total: fn(usize) -> String,
}

fn words() -> Words {
    match lang().split('-').next().unwrap_or("en") {
        "cs" => Words {
            label: "Filtrovat řádky",
            count: |n, m| format!("{n} z {m} řádků"),
            none: "Žádný řádek neodpovídá",
            total: |m| format!("součet je ze všech {m}"),
        },
        "sk" => Words {
            label: "Filtrovať riadky",
            count: |n, m| format!("{n} z {m} riadkov"),
            none: "Žiadny riadok nezodpovedá",
            total: |m| format!("súčet je zo všetkých {m}"),
        },
        "de" => Words {
            label: "Zeilen filtern",
            count: |n, m| format!("{n} von {m} Zeilen"),
            none: "Keine Zeile passt",
            total: |m| format!("die Summe gilt für alle {m}"),
        },
        "fr" => Words {
            label: "Filtrer les lignes",
            count: |n, m| format!("{n} sur {m} lignes"),
            none: "Aucune ligne ne correspond",
            total: |m| format!("le total porte sur les {m}"),
        },
        "es" => Words {
            label: "Filtrar filas",
            count: |n, m| format!("{n} de {m} filas"),
            none: "Ninguna fila coincide",
            total: |m| format!("el total es de las {m}"),
        },
        _ => Words {
            label: "Filter rows",
            count: |n, m| format!("{n} of {m} rows"),
            none: "No rows match",
            total: |m| format!("the total is of all {m}"),
        },
    }
}

/// Text as the filter compares it: lower case, without accents, so `cafe` finds `Café`.
fn fold(text: &str) -> String {
    let decomposed = String::from(js_sys::JsString::from(text).normalize("NFD"));
    decomposed
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .flat_map(char::to_lowercase)
        .collect()
}

/// A row's text for the filter: what its cells show, one per line, folded.
fn row_text(tr: &Element) -> String {
    let cells = tr.children();
    (0..cells.length())
        .filter_map(|i| cells.item(i))
        .map(|cell| fold(cell.text_content().unwrap_or_default().trim()))
        .collect::<Vec<_>>()
        .join("\n")
}

/// One row of a table block, kept so that a keystroke reads nothing back from the page.
struct Row {
    tr: Element,
    /// The row's text as the filter compares it, folded the first time a filter needs it.
    text: Option<String>,
    hidden: bool,
    /// A section's band row, by section.
    band: Option<u32>,
    /// The section the row stands in, after its band.
    section: u32,
    /// The row's group of a dense table (`data-rv-g`): its section and outer stubs.
    group: Option<u32>,
    /// A pivot's subtotal, which stays last in its group and leaves a flattened sort.
    fixed: bool,
}

/// A table block's rows in the author's order, and where they stand now.
struct Rows {
    main: Element,
    rows: Vec<Row>,
    /// The places of the main table: the rows it held before any moved.
    places: usize,
    /// The reader's sort that `order` was computed for, and the rows in that order.
    sorted: Option<(u32, bool)>,
    /// Whether that order flattened the sections and groups.
    flat: bool,
    order: Vec<usize>,
    /// The rows the main table and the folded part hold now, in order.
    body: Vec<usize>,
    rest: Vec<usize>,
}

thread_local! {
    /// The table blocks arranged so far. A sort reads its column once; typing in the filter box
    /// then reads nothing and writes only what changed, so a long table keeps up with the keys.
    static TABLES: std::cell::RefCell<Vec<Rows>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// A table block's rows as the page holds them before the first sort or filter.
fn read_rows(main: &Element, body: &Element, rest: Option<&Element>) -> Rows {
    let mut rows = Vec::new();
    let mut places = 0;
    for (part, in_main) in std::iter::once((body, true)).chain(rest.map(|r| (r, false))) {
        let mut next = part.first_element_child();
        let mut section = 0;
        while let Some(tr) = next {
            next = tr.next_element_sibling();
            // A table read again while it is filtered keeps what the page shows.
            let hidden = tr.has_attribute("hidden");
            let band = tr
                .get_attribute("data-rv-band")
                .and_then(|b| b.parse::<u32>().ok());
            if let Some(b) = band {
                section = b;
            }
            let group = tr
                .get_attribute("data-rv-g")
                .and_then(|g| g.parse::<u32>().ok());
            let fixed = tr.has_attribute("data-rv-fixed");
            rows.push(Row {
                tr,
                text: None,
                hidden,
                band,
                section,
                group,
                fixed,
            });
            if in_main {
                places += 1;
            }
        }
    }
    let count = rows.len();
    Rows {
        main: main.clone(),
        rows,
        places,
        sorted: None,
        flat: false,
        order: (0..count).collect(),
        body: (0..places).collect(),
        rest: (places..count).collect(),
    }
}

/// Make `order` the children of `parent`, in one call where the browser has `replaceChildren`.
fn place(parent: &Element, rows: &[Row], order: &[usize]) {
    let nodes = js_sys::Array::new_with_length(order.len() as u32);
    for (k, &i) in order.iter().enumerate() {
        nodes.set(k as u32, rows[i].tr.clone().into());
    }
    let placed = js_sys::Reflect::get(parent, &"replaceChildren".into())
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        .is_some_and(|f| f.apply(parent, &nodes).is_ok());
    if !placed {
        // Every row belongs to one of the two parts, so appending in order leaves each part
        // with its rows once both are placed.
        for &i in order {
            let _ = parent.append_child(&rows[i].tr);
        }
    }
}

/// Arrange a table block's rows by the reader's sort (`data-rv-sorted` on the main table) and
/// its filter box. The rows that match stand in order: in a table with a fold they fill the main
/// table's places and then the folded part, with the others hidden after them; in a table
/// without one every row keeps its sorted place and the others hide there. Hidden rows leave the
/// tab order and the accessibility tree. The status line and the fold's summary say what is
/// shown.
fn arrange(main: &Element) {
    let wrap = main.closest(".rv-table").ok().flatten();
    let Ok(Some(body)) = main.query_selector("tbody") else {
        return;
    };
    let rest = wrap
        .as_ref()
        .and_then(|w| w.query_selector(".rv-table__overflow tbody").ok().flatten());
    let want = main.get_attribute("data-rv-sorted").and_then(|state| {
        let (column, direction) = state.split_once(':')?;
        Some((column.parse::<u32>().ok()?, direction == "desc"))
    });
    let input = wrap.as_ref().and_then(|w| {
        w.query_selector(".rv-table__filter input")
            .ok()
            .flatten()
            .and_then(|i| i.dyn_into::<web_sys::HtmlInputElement>().ok())
    });
    let typed = input.as_ref().map(|i| fold(&i.value())).unwrap_or_default();
    let needles: Vec<&str> = typed.split_whitespace().collect();
    let flat = wrap
        .as_ref()
        .is_some_and(|w| w.get_attribute("data-rv-groups").as_deref() == Some("flatten"));
    let (all, places, matching) = TABLES.with(|tables| {
        let mut tables = tables.borrow_mut();
        // A table the page no longer holds (a re-render replaced it) is forgotten.
        tables.retain(|t| t.main.is_connected());
        let at = match tables.iter().position(|t| t.main == *main) {
            Some(at) => at,
            None => {
                tables.push(read_rows(main, &body, rest.as_ref()));
                tables.len() - 1
            }
        };
        let table = &mut tables[at];
        if table.sorted != want || table.flat != flat {
            table.order = (0..table.rows.len()).collect();
            if let Some((column, descending)) = want {
                let keys: Vec<Key> = table
                    .rows
                    .iter()
                    .map(|row| key(row.tr.children().item(column)))
                    .collect();
                // A dense table keeps its sections and stub groups together, in the author's
                // order of them, its subtotals last in each; flattened, every row competes.
                let rows = &table.rows;
                let first: Vec<usize> = {
                    let mut seen: Vec<(u32, u32)> = Vec::new();
                    rows.iter()
                        .map(|r| {
                            let id = (r.section, r.group.unwrap_or(0));
                            seen.iter().position(|s| *s == id).unwrap_or_else(|| {
                                seen.push(id);
                                seen.len() - 1
                            })
                        })
                        .collect()
                };
                let grouped = rows.iter().any(|r| r.group.is_some());
                table.order.retain(|&i| rows[i].band.is_none());
                table.order.sort_by(|&a, &b| {
                    let by_group = if grouped && !flat {
                        first[a]
                            .cmp(&first[b])
                            .then(rows[a].fixed.cmp(&rows[b].fixed))
                    } else {
                        Ordering::Equal
                    };
                    let by_value = match (&keys[a], &keys[b]) {
                        // Empty cells stay last in both directions.
                        (Key::Empty, Key::Empty) => Ordering::Equal,
                        (Key::Empty, _) => Ordering::Greater,
                        (_, Key::Empty) => Ordering::Less,
                        (x, y) if descending => compare(y, x),
                        (x, y) => compare(x, y),
                    };
                    // Equal cells keep the author's order.
                    by_group.then(by_value).then(a.cmp(&b))
                });
                // Each band leads its section's rows again.
                let mut placed = Vec::with_capacity(rows.len());
                let mut last: Option<u32> = None;
                for &i in &table.order {
                    if last != Some(rows[i].section) {
                        if let Some(band) =
                            rows.iter().position(|r| r.band == Some(rows[i].section))
                        {
                            placed.push(band);
                        }
                        last = Some(rows[i].section);
                    }
                    placed.push(i);
                }
                table.order = placed;
            }
            table.sorted = want;
            table.flat = flat;
        }
        // While flattened, a sort sets bands and subtotals aside.
        let aside = |row: &Row| flat && want.is_some() && (row.band.is_some() || row.fixed);
        // A band stays while a row of its section does.
        let sections_kept: Vec<u32> = if needles.is_empty() {
            Vec::new()
        } else {
            table
                .rows
                .iter_mut()
                .filter(|row| row.band.is_none())
                .filter_map(|row| {
                    let text = row.text.get_or_insert_with(|| row_text(&row.tr));
                    needles
                        .iter()
                        .all(|needle| text.contains(needle))
                        .then_some(row.section)
                })
                .collect()
        };
        let (mut kept, mut dropped) = (Vec::new(), Vec::new());
        for &i in &table.order {
            let row = &mut table.rows[i];
            let keep = !aside(row)
                && (needles.is_empty()
                    || match row.band {
                        Some(section) => sections_kept.contains(&section),
                        None => {
                            let text = row.text.get_or_insert_with(|| row_text(&row.tr));
                            needles.iter().all(|needle| text.contains(needle))
                        }
                    });
            if row.hidden == keep {
                if keep {
                    let _ = row.tr.remove_attribute("hidden");
                } else {
                    let _ = row.tr.set_attribute("hidden", "");
                }
                row.hidden = !keep;
            }
            (if keep { &mut kept } else { &mut dropped }).push(i);
        }
        // Rows a sort set aside (bands of empty sections) still belong to the table.
        for i in 0..table.rows.len() {
            if !table.order.contains(&i) {
                let row = &mut table.rows[i];
                if !row.hidden {
                    let _ = row.tr.set_attribute("hidden", "");
                    row.hidden = true;
                }
                dropped.push(i);
            }
        }
        let matching = kept
            .iter()
            .filter(|&&i| table.rows[i].band.is_none())
            .count();
        // An expanded block is one table: every row in its main body, the fold empty and out of sight.
        let merged = wrap
            .as_ref()
            .is_some_and(|w| w.has_attribute("data-rv-expanded"));
        let (body_now, rest_now) = if rest.is_some() && !merged {
            let split = matching.min(table.places);
            let folded: Vec<usize> = kept[split..].iter().chain(&dropped).copied().collect();
            kept.truncate(split);
            (kept, folded)
        } else {
            let mut all = table.order.clone();
            all.extend(dropped.iter().filter(|i| !table.order.contains(i)));
            (all, Vec::new())
        };
        if body_now != table.body {
            place(&body, &table.rows, &body_now);
            table.body = body_now;
        }
        if let Some(rest) = &rest
            && rest_now != table.rest
        {
            place(rest, &table.rows, &rest_now);
            table.rest = rest_now;
        }
        let all = table.rows.iter().filter(|r| r.band.is_none()).count();
        (all, table.places, matching)
    });
    let Some(wrap) = wrap else {
        return;
    };
    // The author's own flattened sort stays flat until a reader sorts.
    let shown_flat = match want {
        Some(_) => flat,
        None => wrap.has_attribute("data-rv-author-flat"),
    };
    if shown_flat {
        let _ = wrap.set_attribute("data-rv-flat", "");
    } else {
        let _ = wrap.remove_attribute("data-rv-flat");
    }
    restub(&wrap);
    sort_line(&wrap, want);
    // Other rows or headings in the same box can fit differently: measure the labels again.
    refit(Changed::Table(&wrap));
    let filtering = !needles.is_empty();
    let words = words();
    // The fold says how many of the matching rows are in view, and leaves when all are.
    if let Ok(Some(overflow)) = wrap.query_selector(".rv-table__overflow") {
        if let Ok(Some(summary)) = overflow.query_selector("summary") {
            let author = match summary.get_attribute("data-rv-summary") {
                Some(text) => text,
                None => {
                    let text = summary.text_content().unwrap_or_default();
                    let _ = summary.set_attribute("data-rv-summary", &text);
                    text
                }
            };
            // A fold that leaves (every matching row is in view) keeps its own line.
            let text = if !filtering || matching <= places {
                author
            } else if lang().starts_with("en") {
                format!("Showing {places} of {matching} matching rows")
            } else {
                (words.count)(places, matching)
            };
            if summary.text_content().unwrap_or_default() != text {
                summary.set_text_content(Some(&text));
            }
        }
        if filtering && matching <= places {
            let _ = overflow.set_attribute("hidden", "");
        } else {
            let _ = overflow.remove_attribute("hidden");
        }
    }
    if let Ok(Some(status)) = wrap.query_selector(".rv-table__status") {
        let kept = if matching == 0 {
            words.none.to_owned()
        } else {
            (words.count)(matching, all)
        };
        let total = wrap
            .query_selector("tfoot, .rv-table__total")
            .ok()
            .flatten()
            .is_some();
        // A total row stays the total of every row, also when no row matches.
        let text = if !filtering {
            String::new()
        } else if total {
            format!("{kept} · {}", (words.total)(all))
        } else {
            kept
        };
        if status.text_content().unwrap_or_default() != text {
            status.set_text_content(Some(&text));
        }
    }
    // Paper shows the box only while it filters.
    if let Ok(Some(line)) = wrap.query_selector(".rv-table__filter") {
        if filtering {
            let _ = line.set_attribute("data-rv-on", "");
        } else {
            let _ = line.remove_attribute("data-rv-on");
        }
    }
}

/// A table's caption becomes a paragraph above the table that still names it, so the line under
/// the title (the filter box, the tools) can stand between the title and the headings.
fn lift_title(wrap: &Element, main: &Element, id: &str) {
    if let Ok(Some(caption)) = main.query_selector(":scope > caption")
        && let Ok(title) = document().create_element("p")
    {
        let _ = title.set_attribute("id", id);
        let _ = title.set_attribute("class", "rv-table__title");
        while let Some(child) = caption.first_child() {
            let _ = title.append_child(&child);
        }
        let _ = wrap.insert_before(&title, Some(main));
        caption.remove();
        let _ = main.set_attribute("aria-labelledby", id);
    }
}

/// Give each table marked for it (`data-rv-filter`) its filter box (FEA-RP-70): a labelled search
/// field and a status line that screen readers hear politely, above the rows and under the
/// table's title. The title leaves the caption for a paragraph that still names the table, so the
/// box stands between the title and the headings.
fn add_filters() {
    let words = words();
    for (n, wrap) in query_all("div.rv-table[data-rv-filter]")
        .into_iter()
        .enumerate()
    {
        if wrap.get_attribute("data-rv-filter").as_deref() == Some("ready") {
            continue;
        }
        let Ok(Some(main)) = wrap.query_selector(":scope > table") else {
            continue;
        };
        let doc = document();
        let (Ok(line), Ok(field), Ok(label), Ok(input), Ok(status)) = (
            doc.create_element("p"),
            doc.create_element("span"),
            doc.create_element("label"),
            doc.create_element("input"),
            doc.create_element("span"),
        ) else {
            continue;
        };
        lift_title(&wrap, &main, &format!("rv-table-title-{n}"));
        let id = format!("rv-table-filter-{n}");
        let _ = line.set_attribute("class", "rv-table__filter");
        let _ = label.set_attribute("for", &id);
        label.set_text_content(Some(words.label));
        let _ = input.set_attribute("id", &id);
        let _ = input.set_attribute("type", "search");
        let _ = input.set_attribute("autocomplete", "off");
        let _ = input.set_attribute("spellcheck", "false");
        let _ = input.set_attribute("enterkeyhint", "search");
        let _ = status.set_attribute("class", "rv-table__status");
        let _ = status.set_attribute("role", "status");
        let _ = status.set_attribute("aria-live", "polite");
        // The label and its field are one item of the line: in a narrow table the field
        // shrinks beside its label, so the empty box keeps to the one line its room holds.
        let _ = field.set_attribute("class", "rv-table__field");
        let _ = field.append_child(&label);
        let _ = field.append_child(&input);
        let _ = line.append_child(&field);
        let _ = line.append_child(&status);
        let _ = wrap.insert_before(&line, Some(&main));
        let _ = wrap.set_attribute("data-rv-filter", "ready");
    }
    let target: web_sys::EventTarget = document().into();
    let filter_of = |event: &web_sys::Event| {
        let input = event.target()?.dyn_into::<Element>().ok()?;
        if !input.matches(".rv-table__filter input").unwrap_or(false) {
            return None;
        }
        let main = input
            .closest(".rv-table")
            .ok()
            .flatten()?
            .query_selector(":scope > table")
            .ok()
            .flatten()?;
        Some((input, main))
    };
    on(&target, "input", move |event| {
        if let Some((_, main)) = filter_of(&event) {
            arrange(&main);
        }
    });
    // Escape empties the box, as the field's own clear button does.
    on(&target, "keydown", move |event| {
        let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>() else {
            return;
        };
        if key.key() != "Escape" {
            return;
        }
        if let Some((input, main)) = filter_of(&event)
            && let Some(input) = input.dyn_ref::<web_sys::HtmlInputElement>()
            && !input.value().is_empty()
        {
            input.set_value("");
            event.prevent_default();
            arrange(&main);
        }
    });
}

/// The words of a table's tools in the page's language.
struct ActionWords {
    group: &'static str,
    expand: &'static str,
    close: &'static str,
    download: &'static str,
}

fn action_words() -> ActionWords {
    match lang().split('-').next().unwrap_or("en") {
        "cs" => ActionWords {
            group: "Akce tabulky",
            expand: "Zvětšit tabulku",
            close: "Zavřít zvětšenou tabulku",
            download: "Stáhnout tabulku",
        },
        "sk" => ActionWords {
            group: "Akcie tabuľky",
            expand: "Zväčšiť tabuľku",
            close: "Zavrieť zväčšenú tabuľku",
            download: "Stiahnuť tabuľku",
        },
        "de" => ActionWords {
            group: "Tabellenaktionen",
            expand: "Tabelle vergrößern",
            close: "Vergrößerte Tabelle schließen",
            download: "Tabelle herunterladen",
        },
        "fr" => ActionWords {
            group: "Actions du tableau",
            expand: "Agrandir le tableau",
            close: "Fermer le tableau agrandi",
            download: "Télécharger le tableau",
        },
        "es" => ActionWords {
            group: "Acciones de la tabla",
            expand: "Ampliar la tabla",
            close: "Cerrar la tabla ampliada",
            download: "Descargar la tabla",
        },
        _ => ActionWords {
            group: "Table actions",
            expand: "Expand table",
            close: "Close expanded table",
            download: "Download table",
        },
    }
}

/// One of the chart actions' icons, drawn in the text colour.
fn icon(kind: &str, class: &str) -> String {
    format!(
        "<svg class=\"rv-table__icon {class}\" viewBox=\"0 0 16 16\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"{}\"/></svg>",
        richview_chart::interaction::action_icon(kind)
    )
}

/// The group of a table's tools: Download, which opens the two formats beside it, and Expand,
/// which is Close while the table is expanded. Icons alone, as the chart's actions are; the
/// label is the name (FEA-CH-43).
fn actions_html(n: usize) -> String {
    let words = action_words();
    format!(
        concat!(
            "<span class=\"rv-table__actions\" role=\"group\" aria-label=\"{group}\">",
            "<span class=\"rv-table__download\">",
            "<button type=\"button\" class=\"rv-table__action rv-table__action--download\" aria-label=\"{download}\" title=\"{download}\" aria-expanded=\"false\" aria-controls=\"rv-table-formats-{n}\">{download_icon}</button>",
            "<span class=\"rv-table__formats\" id=\"rv-table-formats-{n}\" hidden>",
            "<button type=\"button\" class=\"rv-table__format\" data-rv-format=\"csv\">CSV</button>",
            "<button type=\"button\" class=\"rv-table__format\" data-rv-format=\"xlsx\">Excel</button>",
            "</span></span>",
            "<button type=\"button\" class=\"rv-table__action rv-table__action--expand\" aria-label=\"{expand}\" title=\"{expand}\" aria-haspopup=\"dialog\">{expand_icon}{close_icon}</button>",
            "</span>"
        ),
        group = words.group,
        download = words.download,
        expand = words.expand,
        n = n,
        download_icon = icon("download", "rv-table__icon--download"),
        expand_icon = icon("expand", "rv-table__icon--expand"),
        close_icon = icon("close", "rv-table__icon--close"),
    )
}

/// The cell's value as the author's data has it: a number at the precision the cell shows, the
/// address a link stands for, the text, or nothing for a missing value (TYP-91).
fn cell_of(td: &Element, comma: bool) -> Cell {
    // A sparkline cell carries every value it draws, as the author's precision shows them.
    if let Some(values) = td.get_attribute("data-rv-csv") {
        return Cell::Text(values);
    }
    let text = td.text_content().unwrap_or_default();
    let shown = text.trim();
    if let Some(value) = td
        .get_attribute("data-rv-sort-value")
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite())
    {
        return Cell::shown(value, shown, comma);
    }
    if let Ok(Some(link)) = td.query_selector("a[href]")
        && let Some(address) = link.get_attribute("href")
    {
        return Cell::Text(address);
    }
    if shown == "–" || shown == "—" || richview_chart::rows::is_missing_text(shown) {
        return Cell::Empty;
    }
    Cell::Text(shown.to_owned())
}

/// The elements a node holds directly.
fn children(node: &Element) -> Vec<Element> {
    let list = node.children();
    (0..list.length()).filter_map(|i| list.item(i)).collect()
}

/// A table block's rows in the author's order, every one: the rows the sorts and the filter
/// moved or hid, and the folded rows past `max_rows`, but not the total row, which is derived.
fn author_rows(wrap: &Element, main: &Element) -> Vec<Element> {
    let known = TABLES.with(|tables| {
        tables
            .borrow()
            .iter()
            .find(|t| t.main == *main)
            .map(|t| t.rows.iter().map(|r| r.tr.clone()).collect::<Vec<_>>())
    });
    if let Some(rows) = known {
        return rows;
    }
    let mut rows = Vec::new();
    for part in [
        main.query_selector("tbody"),
        wrap.query_selector(".rv-table__overflow tbody"),
    ] {
        if let Ok(Some(body)) = part {
            rows.extend(children(&body));
        }
    }
    rows
}

/// A table block as the sheet that both downloads are written from.
fn sheet_of(wrap: &Element) -> Option<Sheet> {
    let main = wrap.query_selector(":scope > table").ok().flatten()?;
    // The headings row, under any row of column groups; a sub-column is named with its group.
    let head = main.query_selector("thead tr:last-child").ok().flatten()?;
    let comma = decimal_comma();
    let name = wrap
        .query_selector(".rv-table__title")
        .ok()
        .flatten()
        .and_then(|t| t.text_content())
        .map(|t| t.trim().to_owned())
        .unwrap_or_default();
    Some(Sheet {
        name,
        header: children(&head)
            .iter()
            .map(|th| {
                th.get_attribute("data-rv-name")
                    .unwrap_or_else(|| th.text_content().unwrap_or_default())
                    .trim()
                    .to_owned()
            })
            .collect(),
        rows: author_rows(wrap, &main)
            .iter()
            .filter(|tr| !tr.has_attribute("data-rv-band"))
            .map(|tr| children(tr).iter().map(|td| cell_of(td, comma)).collect())
            .collect(),
    })
}

/// Save a table block as `csv` or `xlsx`, named after its title.
fn save(wrap: &Element, format: &str) {
    let Some(sheet) = sheet_of(wrap) else {
        return;
    };
    let options = web_sys::BlobPropertyBag::new();
    let blob = if format == "xlsx" {
        options.set_type("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet");
        let bytes = js_sys::Uint8Array::from(sheet.xlsx().as_slice());
        web_sys::Blob::new_with_u8_array_sequence_and_options(&js_sys::Array::of1(&bytes), &options)
    } else {
        options.set_type("text/csv;charset=utf-8");
        web_sys::Blob::new_with_str_sequence_and_options(
            &js_sys::Array::of1(&JsValue::from_str(&sheet.csv())),
            &options,
        )
    };
    if let Ok(blob) = blob {
        super::host::download(&format!("{}.{format}", file_stem(&sheet.name)), &blob);
    }
}

/// Open or fold the formats beside a Download button.
fn set_formats(button: &Element, open: bool) {
    let _ = button.set_attribute("aria-expanded", if open { "true" } else { "false" });
    if let Some(formats) = button.next_element_sibling() {
        if open {
            let _ = formats.remove_attribute("hidden");
        } else {
            let _ = formats.set_attribute("hidden", "");
        }
    }
}

/// Name a block's Expand button for what it does now: expand, or close the expanded table.
fn name_expand(wrap: &Element, expanded: bool) {
    let words = action_words();
    let label = if expanded { words.close } else { words.expand };
    if let Ok(Some(button)) = wrap.query_selector(".rv-table__action--expand") {
        let _ = button.set_attribute("aria-label", label);
        let _ = button.set_attribute("title", label);
    }
}

/// Focus an element without scrolling to it.
fn focus(node: &Element) {
    if let Some(node) = node.dyn_ref::<web_sys::HtmlElement>() {
        let options = web_sys::FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = node.focus_with_options(&options);
    }
}

/// Arrange a table block's rows again, as its state asks: the folded rows join the main body while it is expanded.
fn arrange_block(wrap: &Element) {
    if let Ok(Some(main)) = wrap.query_selector(":scope > table") {
        arrange(&main);
    }
}

/// The mark on the history entry an expanded table adds, so that the browser's Back closes it.
const VIEW_ENTRY: &str = "rvTableView";

thread_local! {
    /// Steps back the runtime took itself, over the entry of a view closed by Close or Escape:
    /// the `popstate` each of them brings closes nothing.
    static OWN_BACKS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// Where the page stood when a table was expanded, to stand there again when it closes.
    static RETURN_TO: std::cell::Cell<(f64, f64)> = const { std::cell::Cell::new((0.0, 0.0)) };
}

/// Whether the current history entry is an expanded table's.
fn on_view_entry() -> bool {
    window()
        .history()
        .ok()
        .and_then(|h| h.state().ok())
        .filter(|state| state.is_object())
        .and_then(|state| js_sys::Reflect::get(&state, &VIEW_ENTRY.into()).ok())
        .is_some_and(|mark| mark.is_truthy())
}

/// Gather an expanded block's title and line of tools (with the filter box, where it has one)
/// into the head that stands at the top of the view, in their order.
fn gather_head(wrap: &Element) {
    let title = wrap
        .query_selector(":scope > p.rv-table__title")
        .ok()
        .flatten();
    let line = wrap
        .query_selector(":scope > .rv-table__bar, :scope > .rv-table__filter")
        .ok()
        .flatten();
    let Some(first) = title.clone().or_else(|| line.clone()) else {
        return;
    };
    let head = el("div", "rv-table__head");
    let _ = wrap.insert_before(&head, Some(&first));
    for part in [title, line].into_iter().flatten() {
        let _ = head.append_child(&part);
    }
}

/// Put the head's parts back where they stood in the block, in their order.
fn scatter_head(wrap: &Element) {
    let Ok(Some(head)) = wrap.query_selector(":scope > .rv-table__head") else {
        return;
    };
    while let Some(part) = head.first_element_child() {
        let _ = wrap.insert_before(&part, Some(&head));
    }
    head.remove();
}

/// Mark an expanded view as it scrolls: `data-rv-scrolled` once its rows have moved under the
/// headings, and the sides with more to show (`data-rv-more`) while its table is wider than the
/// window.
fn mark_view(dialog: &Element) {
    if dialog.scroll_top() > 0 {
        if !dialog.has_attribute("data-rv-scrolled") {
            let _ = dialog.set_attribute("data-rv-scrolled", "");
        }
    } else {
        let _ = dialog.remove_attribute("data-rv-scrolled");
    }
    if dialog.scroll_width() <= dialog.client_width() + 1 {
        let _ = dialog.remove_attribute("data-rv-more");
        return;
    }
    let more = more_sides(dialog);
    if dialog.get_attribute("data-rv-more").as_deref() != Some(more) {
        let _ = dialog.set_attribute("data-rv-more", more);
    }
}

/// The share of a window's free height a table that does not fill it grows into; the rest is the
/// margin it stands in.
const VIEW_GROWS: f64 = 0.5;
/// The most the rows' padding grows: 2.2 times the page's (`--rv-density`), so a row of one line
/// at the page's density is at most about 1.6 times as tall as on the page.
const VIEW_ROWS_MAX: f64 = 2.2;
/// The most the block's type grows, once its rows have all the room they take: an eighth, which
/// keeps a table's text under the page's own text size.
const VIEW_TYPE_MAX: f64 = 1.125;
/// The most room each column gains beside its neighbours, in the table's own em, reached together
/// with the rows' most.
const VIEW_COLUMN_EM: f64 = 1.25;
/// Where a table that does not fill the window stands: 42 % of the room left over above it and 58 %
/// under it, the optical middle, a little above the geometric one.
const VIEW_ABOVE: f64 = 0.42;

/// A length the browser computed, in pixels.
fn computed_px(node: &Element, property: &str) -> f64 {
    window()
        .get_computed_style(node)
        .ok()
        .flatten()
        .and_then(|s| s.get_property_value(property).ok())
        .and_then(|v| v.trim_end_matches("px").parse::<f64>().ok())
        .unwrap_or(0.0)
}

/// How many columns a table has, read from its last heading row, or its first row without one.
fn columns(main: &Element) -> f64 {
    let mut cells = query_all_in(main, ":scope > thead > tr:last-child > *");
    if cells.is_empty() {
        cells = query_all_in(main, ":scope > tbody > tr:first-child > *");
    }
    cells
        .iter()
        .map(|c| {
            c.get_attribute("colspan")
                .and_then(|n| n.parse::<f64>().ok())
                .unwrap_or(1.0)
        })
        .sum::<f64>()
        .max(1.0)
}

/// Compose an expanded table for the window it stands in. A table that fills the window keeps the
/// page's rows and stands at the top, its head and headings standing while the rows scroll. One
/// that does not fill it grows into half the height it leaves free: first its rows (their padding,
/// up to `VIEW_ROWS_MAX`), then its type (up to `VIEW_TYPE_MAX`, and only as far as its widest
/// line still fits the window), and its columns gain room in step with its rows (up to
/// `VIEW_COLUMN_EM` each); the rest of the free height is the margin it stands in, 42 % above
/// (`VIEW_ABOVE`). Each of these grows from nothing with the free height, so the table does not
/// jump as the window resizes between the two cases.
///
/// The table is measured with every row, the ones a filter hides too, so the view is composed for
/// the whole table: a filter takes rows away under the head and the headings, which stand where
/// they stood while the reader types. Measuring sets the rows' padding to the page's and twice
/// it, read the growth from the difference, and sets the chosen values before the frame is drawn.
fn compose_view(dialog: &HtmlElement, wrap: &Element, main: &Element) {
    let style = dialog.style();
    let set = |rows: f64, type_scale: f64| {
        let _ = style.set_property("--rv-view-k", &format!("{rows}"));
        let _ = style.set_property("--rv-view-t", &format!("{type_scale}"));
    };
    let height = |node: &Element| node.get_bounding_client_rect().height();
    let width = |node: &Element| node.get_bounding_client_rect().width();
    let window_height = f64::from(dialog.client_height());
    let _ = dialog.set_attribute("data-rv-measure", "");
    let _ = style.remove_property("--rv-view-table-w");
    set(1.0, 1.0);
    let tight = height(wrap);
    let free = window_height - tight;
    if free > 0.5 {
        let table = height(main);
        let natural = width(main);
        set(2.0, 1.0);
        let grow = (height(wrap) - tight).max(1.0);
        let grow_table = (height(main) - table).max(1.0);
        let room_w = f64::from(dialog.client_width()) - 2.0 * computed_px(wrap, "padding-left");
        let room = VIEW_GROWS * free;
        let rows = 1.0 + (VIEW_ROWS_MAX - 1.0).min(room / grow);
        let rest = room - grow * (rows - 1.0);
        // Type grows only while the widest line still fits, with a margin for the few pixels a
        // larger size's glyphs do not scale by.
        let mut type_scale = 1.0
            + (VIEW_TYPE_MAX - 1.0)
                .min(rest / (table + grow_table * (rows - 1.0)))
                .min(0.97 * room_w / natural.max(1.0) - 1.0)
                .max(0.0);
        set(rows, type_scale);
        let mut wide = width(main);
        if type_scale > 1.0 && wide >= room_w - 1.0 {
            // It met the window's edge after all, where its text would wrap: half the step.
            type_scale = 1.0 + (type_scale - 1.0) / 2.0;
            set(rows, type_scale);
            wide = width(main);
        }
        let em = computed_px(main, "font-size");
        let extra = (room_w - 8.0 - wide)
            .min(columns(main) * VIEW_COLUMN_EM * em * (rows - 1.0) / (VIEW_ROWS_MAX - 1.0));
        if extra > 0.5 {
            let _ = style.set_property("--rv-view-table-w", &format!("{}px", wide + extra));
        }
    }
    let block = height(wrap);
    let _ = dialog.remove_attribute("data-rv-measure");
    let above = ((window_height - block) * VIEW_ABOVE).max(0.0);
    let _ = style.set_property("--rv-view-top", &format!("{above}px"));
}

/// Measure what an expanded view's rules take from its layout, once it is composed for its
/// window (`compose_view`): the table's width, which the head and the lines under the table share
/// (`--rv-view-w`); the head's height, under which the headings stand (`--rv-head-h`); and the
/// style's rule under the headings, which the view draws under the standing headings once the
/// rows move, read from the last heading cell (`data-rv-head-rule`, absent where the style draws
/// no such border).
fn fit_view(dialog: &Element) {
    let Some(html) = dialog.dyn_ref::<HtmlElement>() else {
        return;
    };
    let Ok(Some(wrap)) = dialog.query_selector(":scope > .rv-table") else {
        return;
    };
    let style = html.style();
    if let Ok(Some(main)) = wrap.query_selector(":scope > table") {
        compose_view(html, &wrap, &main);
        let width = main.get_bounding_client_rect().width();
        let _ = style.set_property("--rv-view-w", &format!("{width}px"));
        let rule = main
            .query_selector("thead > tr:last-child > :last-child")
            .ok()
            .flatten()
            .and_then(|cell| window().get_computed_style(&cell).ok().flatten())
            .and_then(|s| {
                Some((
                    s.get_property_value("border-bottom-style").ok()?,
                    s.get_property_value("border-bottom-width").ok()?,
                    s.get_property_value("border-bottom-color").ok()?,
                ))
            })
            .filter(|(kind, width, _)| {
                !matches!(kind.as_str(), "none" | "hidden") && width.as_str() != "0px"
            });
        match rule {
            Some((_, width, colour)) => {
                let _ = style.set_property("--rv-head-rule-w", &width);
                let _ = style.set_property("--rv-head-rule-colour", &colour);
                let _ = dialog.set_attribute("data-rv-head-rule", "");
            }
            None => {
                let _ = dialog.remove_attribute("data-rv-head-rule");
            }
        }
    }
    if let Ok(Some(head)) = wrap.query_selector(":scope > .rv-table__head") {
        let height = head.get_bounding_client_rect().height();
        let _ = style.set_property("--rv-head-h", &format!("{height}px"));
    }
    mark_view(dialog);
}

/// Open a table block in a view that covers the window. The block itself moves into a modal
/// dialog that sits in its own parent, so the report's table styles still reach it, and a
/// placeholder of its height keeps its place on the page. Sorting and filtering are the block's
/// own, so they work as they did and the block comes back as it was left. The page stops
/// scrolling, keeping its scrollbar's room, and the view has an entry in the history, so the
/// browser's Back closes it.
fn expand(wrap: &Element) {
    let Some(parent) = wrap.parent_node() else {
        return;
    };
    RETURN_TO.with(|at| {
        at.set((
            window().scroll_x().unwrap_or(0.0),
            window().scroll_y().unwrap_or(0.0),
        ))
    });
    let hold = el("div", "rv-table-hold");
    let _ = hold.set_attribute("aria-hidden", "true");
    let _ = hold.style().set_property(
        "height",
        &format!("{}px", wrap.get_bounding_client_rect().height()),
    );
    let dialog: web_sys::HtmlDialogElement = el("dialog", "rv-table-dialog").unchecked_into();
    match wrap
        .query_selector(".rv-table__title[id]")
        .ok()
        .flatten()
        .and_then(|t| t.get_attribute("id"))
    {
        Some(id) => {
            let _ = dialog.set_attribute("aria-labelledby", &id);
        }
        None => {
            let _ = dialog.set_attribute("aria-label", table_name());
        }
    }
    let _ = parent.insert_before(&hold, Some(wrap));
    let _ = parent.insert_before(&dialog, Some(wrap));
    let _ = dialog.append_child(wrap);
    let _ = wrap.set_attribute("data-rv-expanded", "");
    // The author's max_rows sets the view on the page; a reader who expands the table asked for
    // all of it, as one table: the folded rows join the main body and the fold goes (arrange).
    arrange_block(wrap);
    name_expand(wrap, true);
    gather_head(wrap);
    // A window that shows a scrollbar keeps its room while the page stops scrolling, so nothing
    // on the page moves; an overlay scrollbar takes none.
    if let Some(root) = document().document_element() {
        let window_width = window()
            .inner_width()
            .ok()
            .and_then(|w| w.as_f64())
            .unwrap_or(0.0);
        if window_width - f64::from(root.client_width()) > 0.5 {
            let _ = root.class_list().add_1("rv-scroll-gutter");
        }
    }
    let _ = dialog.show_modal();
    let _ = document()
        .body()
        .map(|b| b.class_list().add_1("rv-scroll-locked"));
    if let Ok(history) = window().history() {
        let entry = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&entry, &VIEW_ENTRY.into(), &JsValue::TRUE);
        let _ = history.push_state(&entry, "");
    }
    let element: Element = dialog.clone().into();
    let view = element.clone();
    on(&element.clone().into(), "cancel", move |event| {
        event.prevent_default();
        collapse(&element);
    });
    let scrolled = view.clone();
    on(&view.into(), "scroll", move |_| mark_view(&scrolled));
    // Measured now, so the first frame of the view already has its head and headings in place.
    fit_view(&dialog.clone().into());
    refit(Changed::Table(wrap));
    if let Ok(Some(button)) = wrap.query_selector(".rv-table__action--expand") {
        focus(&button);
    }
}

/// Close an expanded table by Close or Escape: the view closes and its history entry goes, so
/// the reader's Back leads where it led before the table was expanded.
fn collapse(dialog: &Element) {
    close_view(dialog);
    if on_view_entry()
        && let Ok(history) = window().history()
    {
        OWN_BACKS.with(|n| n.set(n.get() + 1));
        if history.back().is_err() {
            OWN_BACKS.with(|n| n.set(n.get().saturating_sub(1)));
        }
    }
}

/// Close an expanded table: the block returns to its place and the page is as it was, standing
/// where it stood when the table was expanded.
fn close_view(dialog: &Element) {
    let wrap = dialog.query_selector(":scope > .rv-table").ok().flatten();
    if let Some(wrap) = &wrap {
        scatter_head(wrap);
    }
    let hold = dialog
        .previous_element_sibling()
        .filter(|h| h.class_list().contains("rv-table-hold"));
    if let (Some(wrap), Some(hold)) = (&wrap, &hold)
        && let Some(parent) = hold.parent_node()
    {
        let _ = parent.insert_before(wrap, Some(hold));
    }
    if let Some(wrap) = &wrap {
        let _ = wrap.remove_attribute("data-rv-expanded");
        // The rows past the author's max_rows fold again, in the order the reader left them.
        arrange_block(wrap);
        name_expand(wrap, false);
        for open in query_all(".rv-table__download button[aria-expanded=true]") {
            set_formats(&open, false);
        }
    }
    if let Some(hold) = hold {
        hold.remove();
    }
    if let Ok(d) = dialog.clone().dyn_into::<web_sys::HtmlDialogElement>() {
        d.close();
    }
    dialog.remove();
    let _ = document()
        .body()
        .map(|b| b.class_list().remove_1("rv-scroll-locked"));
    if let Some(root) = document().document_element() {
        let _ = root.class_list().remove_1("rv-scroll-gutter");
    }
    // The block comes back as wide as the view left its labels until the next frame measures them
    // again, and a browser that anchors its scroll would move the page for that frame's change:
    // the page stands where it stood, now and after that frame.
    let (x, y) = RETURN_TO.with(std::cell::Cell::get);
    window().scroll_to_with_x_and_y(x, y);
    if let Some(wrap) = wrap {
        refit(Changed::Table(&wrap));
        let again = wasm_bindgen::closure::Closure::once_into_js(move || {
            window().scroll_to_with_x_and_y(x, y);
        });
        let _ = window().request_animation_frame(again.unchecked_ref());
        if let Ok(Some(button)) = wrap.query_selector(".rv-table__action--expand") {
            focus(&button);
        }
    }
}

/// Give every table block its tools: the line under its title holds Download and Expand, beside
/// the filter box where there is one. A table without a filter gets the line as a paragraph of
/// its own, with its title lifted out of the caption as the filtered tables' is. The static page
/// has none of it, so no control is dead before the runtime starts. Slides and the authoring
/// view's tables keep to their own tools.
fn add_actions() {
    for (n, wrap) in query_all("div.rv-table").into_iter().enumerate() {
        if wrap.has_attribute("data-rv-actions")
            || wrap
                .closest(".rv-slot, .rv-slide, dialog")
                .ok()
                .flatten()
                .is_some()
            || wrap
                .query_selector(":scope > script[data-rv-table]")
                .ok()
                .flatten()
                .is_some()
        {
            continue;
        }
        let Ok(Some(main)) = wrap.query_selector(":scope > table[data-rv-typed]") else {
            continue;
        };
        let line = match wrap.query_selector(":scope > .rv-table__filter") {
            Ok(Some(line)) => line,
            _ => {
                lift_title(&wrap, &main, &format!("rv-table-head-{n}"));
                let Ok(line) = document().create_element("p") else {
                    continue;
                };
                let _ = line.set_attribute("class", "rv-table__bar");
                let _ = wrap.insert_before(&line, Some(&main));
                line
            }
        };
        let holder = el("span", "");
        holder.set_inner_html(&actions_html(n));
        if let Some(group) = holder.first_element_child() {
            let _ = line.append_child(&group);
        }
        let _ = wrap.set_attribute("data-rv-actions", "ready");
    }
    let target: web_sys::EventTarget = document().into();
    on(&target, "click", |event| {
        let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        let menu = target.closest(".rv-table__download").ok().flatten();
        // A click anywhere else folds the formats.
        for open in query_all(".rv-table__download button[aria-expanded=true]") {
            if open.closest(".rv-table__download").ok().flatten() != menu {
                set_formats(&open, false);
            }
        }
        if let Ok(Some(button)) = target.closest(".rv-table__action--download") {
            let open = button.get_attribute("aria-expanded").as_deref() != Some("true");
            set_formats(&button, open);
        } else if let Ok(Some(format)) = target.closest(".rv-table__format") {
            let Ok(Some(wrap)) = format.closest(".rv-table") else {
                return;
            };
            save(
                &wrap,
                &format.get_attribute("data-rv-format").unwrap_or_default(),
            );
            if let Ok(Some(button)) = wrap.query_selector(".rv-table__action--download") {
                set_formats(&button, false);
                focus(&button);
            }
        } else if let Ok(Some(button)) = target.closest(".rv-table__action--expand") {
            let Ok(Some(wrap)) = button.closest(".rv-table") else {
                return;
            };
            match wrap.closest("dialog.rv-table-dialog").ok().flatten() {
                Some(dialog) => collapse(&dialog),
                None => expand(&wrap),
            }
        }
    });
    // Escape folds the formats first, and a second one closes an expanded table. It folds the
    // open menu wherever the key arrives from: Safari does not focus a button on a click, so a
    // menu the pointer opened has no focus in it and the key arrives from the page. A text field
    // keeps its own Escape (the filter box empties first).
    on(&target, "keydown", |event| {
        let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>() else {
            return;
        };
        if key.key() != "Escape" {
            return;
        }
        let in_field = event
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .and_then(|t| {
                t.closest("input, textarea, select, [contenteditable]")
                    .ok()
                    .flatten()
            })
            .is_some();
        if !in_field
            && let Some(button) =
                query_all(".rv-table__download button[aria-expanded=true]").first()
        {
            event.prevent_default();
            set_formats(button, false);
            focus(button);
        }
    });
    // The browser's Back closes an expanded table; a step back the runtime took itself, after
    // Close or Escape, closes nothing.
    on(&window().into(), "popstate", |_| {
        let own = OWN_BACKS.with(|n| {
            let k = n.get();
            n.set(k.saturating_sub(1));
            k > 0
        });
        if own {
            return;
        }
        if let Ok(Some(view)) = document().query_selector("dialog.rv-table-dialog[open]") {
            close_view(&view);
        }
    });
}

/// A dense table's stubs print once per group: after a sort or a filter, each stub prints where
/// it or a stub before it differs from the row above in view, and a row whose outer stub
/// changes starts a group (`data-rv-start`). A band starts again.
fn restub(wrap: &Element) {
    if wrap
        .query_selector("th.rv-table__stub")
        .ok()
        .flatten()
        .is_none()
    {
        return;
    }
    for body in query_all_in(wrap, "tbody") {
        let mut above: Option<Vec<String>> = None;
        for tr in children(&body) {
            if tr.has_attribute("hidden") {
                continue;
            }
            if tr.has_attribute("data-rv-band") {
                above = None;
                continue;
            }
            let stubs: Vec<Element> = children(&tr)
                .into_iter()
                .filter(|c| c.class_list().contains("rv-table__stub"))
                .collect();
            let texts: Vec<String> = stubs
                .iter()
                .map(|c| c.text_content().unwrap_or_default().trim().to_owned())
                .collect();
            for (depth, cell) in stubs.iter().enumerate() {
                let repeat = above
                    .as_ref()
                    .is_some_and(|a| a.len() == texts.len() && a[..=depth] == texts[..=depth]);
                let _ = cell
                    .class_list()
                    .toggle_with_force("rv-table__repeat", repeat);
            }
            let starts =
                stubs.len() > 1 && !above.as_ref().is_some_and(|a| a.first() == texts.first());
            if starts {
                let _ = tr.set_attribute("data-rv-start", "");
            } else {
                let _ = tr.remove_attribute("data-rv-start");
            }
            above = Some(texts);
        }
    }
}

fn query_all_in(node: &Element, selector: &str) -> Vec<Element> {
    node.query_selector_all(selector)
        .map(|list| {
            (0..list.length())
                .filter_map(|i| list.item(i).and_then(|n| n.dyn_into::<Element>().ok()))
                .collect()
        })
        .unwrap_or_default()
}

/// The words of a dense table's sort line in the page's language.
struct SortWords {
    sorted: &'static str,
    up: &'static str,
    down: &'static str,
    within_sections: &'static str,
    within_groups: &'static str,
    across: &'static str,
    keep_sections: &'static str,
    keep_groups: &'static str,
}

fn sort_words() -> SortWords {
    match lang().split('-').next().unwrap_or("en") {
        "cs" => SortWords {
            sorted: "Seřazeno podle",
            up: "od nejnižší",
            down: "od nejvyšší",
            within_sections: "v každém oddílu",
            within_groups: "v každé skupině",
            across: "napříč všemi řádky",
            keep_sections: "Ponechat oddíly",
            keep_groups: "Ponechat skupiny",
        },
        _ => SortWords {
            sorted: "Sorted by",
            up: "lowest first",
            down: "highest first",
            within_sections: "within each section",
            within_groups: "within each group",
            across: "across all rows",
            keep_sections: "Keep sections",
            keep_groups: "Keep groups",
        },
    }
}

/// A dense table with sections or stub groups gets a line under its tools while a reader sorts
/// it: what it is sorted by, and a switch that keeps the sections and groups or sorts across
/// them (FEA-RP-22). The author's order hides the line.
fn add_sorting() {
    let words = sort_words();
    for wrap in query_all("div.rv-table[data-rv-groups]") {
        if wrap
            .query_selector(":scope > .rv-table__sorting")
            .ok()
            .flatten()
            .is_some()
        {
            continue;
        }
        let Ok(Some(main)) = wrap.query_selector(":scope > table") else {
            continue;
        };
        let sections = wrap.get_attribute("data-rv-group-words").as_deref() == Some("sections");
        let keep = wrap.get_attribute("data-rv-groups").as_deref() != Some("flatten");
        let line = el("p", "");
        let _ = line.set_attribute("class", "rv-table__sorting");
        let _ = line.set_attribute("hidden", "");
        line.set_inner_html(&format!(
            "<span class=\"rv-table__sorted\" role=\"status\" aria-live=\"polite\"></span><label><input type=\"checkbox\" class=\"rv-table__keep\"{}> {}</label>",
            if keep { " checked" } else { "" },
            if sections { words.keep_sections } else { words.keep_groups }
        ));
        let _ = wrap.insert_before(&line, Some(&main));
    }
    let target: web_sys::EventTarget = document().into();
    on(&target, "change", |event| {
        let Some(input) = event
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
        else {
            return;
        };
        if !input.class_list().contains("rv-table__keep") {
            return;
        }
        let Ok(Some(wrap)) = input.closest(".rv-table") else {
            return;
        };
        let _ = wrap.set_attribute(
            "data-rv-groups",
            if input.checked() { "keep" } else { "flatten" },
        );
        if let Ok(Some(main)) = wrap.query_selector(":scope > table") {
            arrange(&main);
        }
    });
}

/// Say what the reader's sort is, or hide the line in the author's order.
fn sort_line(wrap: &Element, want: Option<(u32, bool)>) {
    let Ok(Some(line)) = wrap.query_selector(":scope > .rv-table__sorting") else {
        return;
    };
    let Some((column, descending)) = want else {
        let _ = line.set_attribute("hidden", "");
        return;
    };
    let words = sort_words();
    let name = wrap
        .query_selector("thead tr:last-child")
        .ok()
        .flatten()
        .and_then(|row| row.children().item(column))
        .map(|th| {
            th.get_attribute("data-rv-name")
                .unwrap_or_else(|| th.text_content().unwrap_or_default())
        })
        .unwrap_or_default();
    let sections = wrap.get_attribute("data-rv-group-words").as_deref() == Some("sections");
    let flat = wrap.get_attribute("data-rv-groups").as_deref() == Some("flatten");
    let scope = if flat {
        words.across
    } else if sections {
        words.within_sections
    } else {
        words.within_groups
    };
    if let Ok(Some(said)) = line.query_selector(".rv-table__sorted") {
        let holder = el("b", "");
        holder.set_text_content(Some(name.trim()));
        said.set_inner_html(&format!(
            "{} {}, {}, {scope}",
            words.sorted,
            holder.outer_html(),
            if descending { words.down } else { words.up }
        ));
    }
    let _ = line.remove_attribute("hidden");
}

pub fn start() {
    fit_labels(&label_tables());
    mark_scrollers();
    for node in query_all(".rv-table-scroll, div.rv-table") {
        watch(&node);
    }
    on(&super::window().into(), "resize", |_| refit(Changed::Any));
    // A face that arrives late changes what fits without changing a box's size: when the
    // first faces are in, and whenever more finish loading.
    let fonts = document().fonts();
    if let Ok(ready) = fonts.ready() {
        let again = wasm_bindgen::closure::Closure::once(|_: wasm_bindgen::JsValue| {
            refit(Changed::Any);
        });
        let _ = ready.then(&again);
        again.forget();
    }
    on(&fonts.into(), "loadingdone", |_| refit(Changed::Any));
    upgrade_headers();
    add_filters();
    add_actions();
    add_sorting();
    fit_folds(&query_all(FOLDED_TABLES));
    // Sort buttons, filter boxes and the tools' line change what fits.
    refit(Changed::Any);
    open_for_print();
    let target: web_sys::EventTarget = document().into();
    on(&target, "click", |event| {
        let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        let Ok(Some(button)) = target.closest("[data-rv-sort]") else {
            return;
        };
        let Ok(Some(th)) = button.closest("th") else {
            return;
        };
        let Ok(Some(table)) = th.closest("table") else {
            return;
        };
        // The block's main table and, past `max_rows`, the rows under "Show remaining rows":
        // a sort orders all of them, and the first rows stay in the main table.
        let wrap = table.closest(".rv-table").ok().flatten();
        let main = wrap
            .as_ref()
            .and_then(|w| w.query_selector(":scope > table").ok().flatten())
            .unwrap_or_else(|| table.clone());
        let Some(row) = th.parent_element() else {
            return;
        };
        let column = (0..row.children().length())
            .position(|i| row.children().item(i).as_ref() == Some(&th))
            .unwrap_or(0);
        // `Some(descending)` sorts; `None` returns to the author's order.
        let order = next(th.get_attribute("aria-sort").as_deref());
        let label = match order {
            Some(false) => Some("ascending"),
            Some(true) => Some("descending"),
            None => None,
        };
        let heads = wrap
            .as_ref()
            .and_then(|w| w.query_selector_all("thead tr").ok());
        if let Some(heads) = heads {
            for i in 0..heads.length() {
                let Some(head) = heads.item(i).and_then(|n| n.dyn_into::<Element>().ok()) else {
                    continue;
                };
                // Only the headings that sort: a row of column groups stays as it is.
                if head
                    .query_selector("[data-rv-sort]")
                    .ok()
                    .flatten()
                    .is_none()
                {
                    continue;
                }
                for k in 0..head.children().length() {
                    if let Some(h) = head.children().item(k) {
                        // The author's sort state, to come back to.
                        if !h.has_attribute("data-rv-author-sort") {
                            let initial = h
                                .get_attribute("aria-sort")
                                .unwrap_or_else(|| "none".into());
                            let _ = h.set_attribute("data-rv-author-sort", &initial);
                        }
                        let state = match label {
                            Some(label) if k as usize == column => label.to_owned(),
                            Some(_) => "none".to_owned(),
                            None => h
                                .get_attribute("data-rv-author-sort")
                                .unwrap_or_else(|| "none".into()),
                        };
                        let _ = h.set_attribute("aria-sort", &state);
                    }
                }
            }
        } else if let Some(label) = label {
            let _ = th.set_attribute("aria-sort", label);
        } else {
            let _ = th.remove_attribute("aria-sort");
        }
        // The reader's order, kept on the table for the filter to arrange by.
        match order {
            Some(descending) => {
                let _ = main.set_attribute(
                    "data-rv-sorted",
                    &format!("{column}:{}", if descending { "desc" } else { "asc" }),
                );
            }
            None => {
                let _ = main.remove_attribute("data-rv-sorted");
            }
        }
        arrange(&main);
        // Some browsers blur a clicked button before activation. Keep the sort header
        // focused on every activation, as on keyboard sorting, without moving the page.
        if let Some(button) = button.dyn_ref::<web_sys::HtmlElement>() {
            let options = web_sys::FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = button.focus_with_options(&options);
        }
    });
}
