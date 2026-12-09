//! The `sketch` block: rows of labelled cells, braces and lines, rendered as a plain HTML table
//! that reads without scripts, and the diagnostics that name each mistake and its fix.
use richview_core::document::{Diagnostic, Output, RenderOptions, ReportFolder, check, render};

fn report(block: &str) -> String {
    format!("---\ntitle: Report\n---\n\n## Part\n\n```sketch\n{block}```\n")
}

fn options(output: Output) -> RenderOptions {
    RenderOptions {
        output,
        report_folder: Some(ReportFolder {
            root: "report".into(),
            source: "report.rmd".into(),
            files: vec!["report.rmd".into()],
        }),
        ..Default::default()
    }
}

fn html(block: &str, output: Output) -> String {
    let rendered = render(&report(block), &options(output))
        .unwrap_or_else(|e| panic!("report renders: {e:?}"));
    assert!(
        rendered.diagnostics.iter().all(|d| d.level != "error"),
        "{:?}",
        rendered.diagnostics
    );
    rendered.html
}

/// What `check` says of a report holding `block`, errors included.
fn diagnostics(block: &str) -> Vec<Diagnostic> {
    match check(&report(block), &options(Output::Report)) {
        Ok(report) => report.diagnostics,
        Err(diagnostics) => diagnostics,
    }
}

/// The one diagnostic of `code`, with the line of the fence it belongs to.
fn only(block: &str, code: &str) -> Diagnostic {
    let found: Vec<_> = diagnostics(block)
        .into_iter()
        .filter(|d| d.code == code)
        .collect();
    assert_eq!(found.len(), 1, "one {code}: {found:?}");
    let d = found.into_iter().next().unwrap();
    // The fence opens on line 7; a finding points at the line of the part it is about.
    assert!(
        d.line.is_some_and(|line| line >= 7),
        "{code} has a line: {d:?}"
    );
    assert_eq!(d.tag.as_deref(), Some("sketch"));
    assert!(d.fix.is_some(), "{code} says how to fix it");
    d
}

const ATTENTION: &str = "title: How “it” gathers\nrows:\n  - { id: tok, label: token, kind: token, cells: [The, animal, { text: it, tone: accent }] }\n  - { id: share, label: share, kind: shade, cells: [0.20, \"0.70\", \"0.10\"] }\n  - { id: value, label: value, op: \"+\", cells: [\"-0.4\", \"0.9\", \"0.2\"] }\n  - { id: out, label: new it, cells: [~, ~, \"0.50\"] }\ngroups:\n  - { id: rest, label: the others, over: tok.1-2, tone: muted }\nlinks:\n  - { link: \"value.1 -> out.3\", weight: 0.20 }\n  - \"value.2 -> out.3\"\n";

#[test]
fn a_sketch_is_a_table_a_screen_reader_can_walk() {
    let page = html(ATTENTION, Output::Report);
    let start = page
        .find("<figure class=\"rv-sketch\"")
        .expect("a sketch figure");
    let end = page[start..].find("</figure>").unwrap() + start;
    let sketch = &page[start..end];
    // The title names the table; the first token row heads the columns, the labels head rows.
    assert!(sketch.contains(
        "<figcaption class=\"rv-sketch__title\" id=\"rv-sketch-7-t\">How “it” gathers</figcaption>"
    ));
    assert!(sketch.contains("aria-labelledby=\"rv-sketch-7-t\""));
    assert!(sketch.contains("<thead>"));
    assert_eq!(sketch.matches("scope=\"col\"").count(), 3);
    assert!(sketch.contains("scope=\"row\""));
    // A brace heads its run of columns; a muted brace is drawn as such.
    assert!(sketch.contains("colspan=\"2\" scope=\"colgroup\""));
    assert!(sketch.contains("rv-sketch__group--muted"));
    // The sign is drawn for the eye and spoken as a word.
    assert!(sketch.contains("aria-hidden=\"true\">+</span>"));
    assert!(sketch.contains("<span class=\"rv-sketch__sr\">plus </span>value</th>"));
    // The lines are listed for a screen reader with their weights; the drawing is hidden.
    assert!(sketch.contains("<tr class=\"rv-sketch__links\" aria-hidden=\"true\""));
    assert_eq!(sketch.matches("<path ").count(), 2);
    // A weight keeps the digits its author wrote.
    assert!(sketch.contains("value of “The” to new it of “it”, weight 0.20</li>"));
    // Static: no control, no script, no inline handler.
    for forbidden in ["<script", "<button", "tabindex", "onclick", "<input"] {
        assert!(!sketch.contains(forbidden), "{forbidden}");
    }
    // The block's stylesheet travels only with a report that holds a sketch.
    assert!(page.contains(".rv-sketch__cell"));
    let plain = render("---\ntitle: R\n---\n\nText.\n", &options(Output::Report)).unwrap();
    assert!(!plain.html.contains(".rv-sketch__cell"));
}

#[test]
fn numbers_keep_their_digits_a_true_minus_and_a_tint_on_one_scale() {
    let page = html(ATTENTION, Output::Report);
    // A bare YAML 0.20 prints as written, not as 0.2.
    assert!(page.contains(">0.20</span>"));
    // A hyphen before a figure is set as a minus.
    assert!(page.contains(">−0.4</span>"));
    assert!(!page.contains(">-0.4<"));
    // The largest share is the full tint; the others are their part of it.
    assert!(page.contains("style=\"--rv-heat:100%\">0.70</span>"));
    assert!(page.contains("style=\"--rv-heat:29%\">0.20</span>"));
    // An accent cell and an empty place.
    assert!(page.contains("rv-sketch__cell--accent"));
    assert_eq!(
        page.matches("<td class=\"rv-sketch__empty\"></td>").count(),
        2
    );
}

#[test]
fn cell_text_is_text_and_math_is_converted() {
    let page = html(
        "title: Hostile <b>title</b>\nrows:\n  - { id: a, label: \"<img src=x onerror=alert(1)>\", cells: [\"<script>alert(1)</script>\", \"$x_1$\"] }\n",
        Output::Report,
    );
    assert!(page.contains("Hostile &lt;b&gt;title&lt;/b&gt;"));
    assert!(page.contains("&lt;img src=x onerror=alert(1)&gt;"));
    assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    assert!(!page.contains("<img src=x"));
    assert!(page.contains("<math"), "inline math becomes MathML");
    // An operator the converter writes raw stays text, so the page is strict HTML.
    let math = html(
        "title: T\nrows:\n  - { id: a, label: \"$a<b$\", cells: [\"$c > d$\", \"$x<script>y$\"] }\n",
        Output::Report,
    );
    assert!(math.contains("<mo>&lt;</mo>") && math.contains("<mo>&gt;</mo>"));
    assert!(!math.contains("<mo><") && !math.contains("<mo>></mo>"));
}

#[test]
fn a_sketch_prints_whole_with_its_tints() {
    let page = html(ATTENTION, Output::Pdf);
    assert!(page.contains("break-inside: avoid") || page.contains("break-inside:avoid"));
    assert!(page.contains("print-color-adjust: exact"));
}

#[test]
fn an_address_that_names_nothing_suggests_the_nearest_row() {
    let d = only(
        "title: T\nrows:\n  - { id: value, cells: [\"1\", \"2\"] }\n  - { id: out, cells: [\"3\", \"4\"] }\nlinks: [\"valu.2 -> out.2\"]\n",
        "sketch.address",
    );
    assert_eq!(d.level, "error");
    assert_eq!(d.path, "sketch.links[0]");
    assert_eq!(d.line, Some(12), "the line of the link");
    assert_eq!(
        d.message,
        "`valu.2` names no row `valu`; did you mean `value`? The rows are `value`, `out`"
    );
    let past = only(
        "title: T\nrows:\n  - { id: item, cells: [a, b, c] }\ngroups:\n  - { label: L, over: item.2-9 }\n",
        "sketch.address",
    );
    assert_eq!(past.path, "sketch.groups[0].over");
    assert_eq!(
        past.message,
        "`over: item.2-9` names cell 9, but row `item` has 3 cells"
    );
    let zero = only(
        "title: T\nrows:\n  - { id: item, cells: [a, b] }\ngroups:\n  - { label: L, over: item.0 }\n",
        "sketch.address",
    );
    assert_eq!(
        zero.message,
        "`over: item.0` names cell 0; cells count from 1"
    );
}

#[test]
fn two_parts_with_one_id_are_an_error() {
    let d = only(
        "title: T\nrows:\n  - { id: a, cells: [\"1\"] }\n  - { id: b, cells: [\"2\"] }\ngroups:\n  - { id: a, label: L, over: b }\n",
        "sketch.id-duplicate",
    );
    assert_eq!(d.path, "sketch.groups[0].id");
    assert_eq!(
        d.message,
        "The id `a` names row 1 and brace 1; an id names one row or brace"
    );
}

#[test]
fn a_sketch_has_room_for_eight_rows_of_twelve_cells() {
    let rows: String = (1..=9)
        .map(|n| format!("  - {{ id: r{n}, cells: [\"1\"] }}\n"))
        .collect();
    let d = only(&format!("title: T\nrows:\n{rows}"), "sketch.size");
    assert_eq!(d.message, "The sketch has 9 rows; a sketch holds at most 8");
    let cells = ["\"1\""; 13].join(", ");
    let d = only(
        &format!("title: T\nrows:\n  - {{ id: long, cells: [{cells}] }}\n"),
        "sketch.size",
    );
    assert_eq!(d.path, "sketch.rows[0].cells");
    assert_eq!(d.message, "Row `long` has 13 cells; a row holds at most 12");
    let d = only(
        "title: T\nrows:\n  - { id: none, cells: [] }\n",
        "sketch.size",
    );
    assert_eq!(d.message, "Row `none` has no cells");
}

#[test]
fn check_says_where_a_sketch_scrolls_on_a_phone() {
    let wide = ["\"123456.789\""; 12].join(", ");
    let d = only(
        &format!("title: T\nrows:\n  - {{ id: long, label: a long label, cells: [{wide}] }}\n"),
        "sketch.phone-fit",
    );
    assert_eq!(d.level, "info");
    assert!(
        d.message.starts_with("On a phone this sketch is about ")
            && d.message.ends_with(
                " px wide even with its cells at their narrowest, wider than the 358 px column, so it scrolls sideways there with its row labels pinned"
            ),
        "{}",
        d.message
    );
    // Four short cells fit a phone.
    assert!(
        diagnostics(
            "title: T\nrows:\n  - { id: a, label: a, cells: [\"1\", \"2\", \"3\", \"4\"] }\n"
        )
        .iter()
        .all(|d| d.code != "sketch.phone-fit")
    );
}

#[test]
fn a_line_joins_drawn_cells_of_neighbouring_rows() {
    let block = |link: &str| {
        format!(
            "title: T\nrows:\n  - {{ id: a, cells: [\"1\", \"2\"] }}\n  - {{ id: b, cells: [\"3\", ~] }}\n  - {{ id: c, cells: [\"5\", \"6\"] }}\nlinks: [\"{link}\"]\n"
        )
    };
    let same = only(&block("a.1 -> a.2"), "sketch.link-rows");
    assert_eq!(
        same.message,
        "`a.1 -> a.2` joins two cells of one row; a line runs between neighbouring rows"
    );
    let far = only(&block("a.1 -> c.1"), "sketch.link-rows");
    assert_eq!(
        far.message,
        "`a.1 -> c.1` joins rows 1 and 3, which are not neighbours, so it would cross the rows between them"
    );
    let empty = only(&block("a.2 -> b.2"), "sketch.link-rows");
    assert_eq!(
        empty.message,
        "`a.2 -> b.2` ends at `b.2`, an empty place; a line joins two drawn cells"
    );
}

/// A drawn line: where it leaves its upper cell and lands on its lower one, in columns, its width
/// in px and its tone in percent of the ink.
#[derive(Debug, Clone, Copy)]
struct Drawn {
    top: f64,
    bottom: f64,
    width: f64,
    tone: f64,
}

/// The lines of a sketch's bands in the order they are painted, each checked to leave and land
/// square to its cells: the curve's first control point straight below its start, the second
/// straight above its end. Also the sideways run each band is told.
fn drawn(page: &str) -> (Vec<Drawn>, Vec<f64>) {
    let path = regex::Regex::new(
        r#"<path d="M([\d.]+) 0C([\d.]+) \.5 ([\d.]+) \.5 ([\d.]+) 1" stroke-width="([\d.]+)" style="--rv-sk-t:([\d.]+)%"/>"#,
    )
    .unwrap();
    let lines = path
        .captures_iter(page)
        .map(|c| {
            let n = |i: usize| c[i].parse::<f64>().unwrap();
            assert_eq!(n(1), n(2), "a line leaves straight down: {}", &c[0]);
            assert_eq!(n(3), n(4), "a line lands straight down: {}", &c[0]);
            Drawn {
                top: n(1),
                bottom: n(4),
                width: n(5),
                tone: n(6),
            }
        })
        .collect();
    let run = regex::Regex::new(
        r#"class="rv-sketch__links" aria-hidden="true" style="--rv-sk-run:([\d.]+)""#,
    )
    .unwrap();
    let runs = run
        .captures_iter(page)
        .map(|c| c[1].parse::<f64>().unwrap())
        .collect();
    (lines, runs)
}

const FAN: &str = "title: T\nrows:\n  - { id: value, cells: [\"0.1\", \"0.9\", \"0.0\", \"0.2\", \"0.3\"] }\n  - { id: out, cells: [~, ~, ~, ~, \"0.50\"] }\nlinks:\n  - { link: \"value.1 -> out.5\", weight: 0.14 }\n  - { link: \"value.2 -> out.5\", weight: 0.45 }\n  - { link: \"value.3 -> out.5\", weight: 0.09 }\n  - { link: \"value.4 -> out.5\", weight: 0.12 }\n  - { link: \"value.5 -> out.5\", weight: 0.20 }\n";

#[test]
fn lines_into_one_cell_land_side_by_side_in_the_order_they_come_from() {
    let (mut lines, runs) = drawn(&html(FAN, Output::Report));
    assert_eq!(lines.len(), 5);
    // Each value has one line, which leaves the middle of its cell.
    lines.sort_by(|a, b| a.top.total_cmp(&b.top));
    let tops: Vec<f64> = lines.iter().map(|l| l.top).collect();
    assert_eq!(tops, [0.5, 1.5, 2.5, 3.5, 4.5]);
    // They land apart on the middle of the one result cell, left to right as they come, never on
    // one point: centre to centre at least half of each width and a clear gap of 3.5 px, in a
    // column of 64 px.
    for pair in lines.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let clear = (b.bottom - a.bottom) * 64.0 - (a.width + b.width) / 2.0;
        assert!(clear >= 3.3, "{a:?} and {b:?} stand {clear} px apart");
    }
    assert!(
        lines.iter().all(|l| (4.2..=4.8).contains(&l.bottom)),
        "within reach of the cell's centre: {lines:?}"
    );
    // The line from straight above stays nearly straight; the others lean in from the left.
    let last = lines[4];
    assert!((last.bottom - 4.5).abs() < 0.2, "{last:?}");
    assert!(lines[0].bottom < 4.5, "{lines:?}");
    // The band is told the longest sideways run, the first value's.
    let longest = lines
        .iter()
        .map(|l| (l.bottom - l.top).abs())
        .fold(0.0, f64::max);
    assert_eq!(runs.len(), 1);
    assert!((runs[0] - longest).abs() < 0.01, "{runs:?} {longest}");
}

#[test]
fn a_line_shows_its_weight_in_width_and_tone_and_the_strongest_is_painted_last() {
    let (lines, _) = drawn(&html(
        "title: T\nrows:\n  - { id: a, cells: [\"1\", \"2\", \"3\", \"4\"] }\n  - { id: b, cells: [\"5\", \"6\", \"7\", \"8\"] }\nlinks:\n  - { link: \"a.1 -> b.1\", weight: 1 }\n  - { link: \"a.2 -> b.2\", weight: 0 }\n  - a.3 -> b.3\n  - { link: \"a.4 -> b.4\", weight: 0.4 }\n",
        Output::Report,
    ));
    let look: Vec<(f64, f64, f64)> = lines.iter().map(|l| (l.top, l.width, l.tone)).collect();
    // Weight 0 is still a line (1.25 px, 55% of the ink); weight 1 is 5.5 px in the full ink; a line
    // without a weight is fine and nearly full. Painted from the thinnest up.
    assert_eq!(
        look,
        [
            (1.5, 1.25, 55.0),
            (2.5, 1.5, 80.0),
            (3.5, 2.95, 73.0),
            (0.5, 5.5, 100.0)
        ]
    );
    // One line to each cell, straight down, in a band of the least height.
    assert!(lines.iter().all(|l| l.top == l.bottom));
    assert!(html(
        "title: T\nrows:\n  - { id: a, cells: [\"1\"] }\n  - { id: b, cells: [\"2\"] }\nlinks: [a.1 -> b.1]\n",
        Output::Report
    )
    .contains("style=\"--rv-sk-run:0\""));
}

#[test]
fn lines_cross_only_where_their_cells_do() {
    // Twelve lines, four inputs to three units, the far cells first so the author's order is not
    // the drawn one.
    let mut links = String::new();
    for unit in [4, 2, 3] {
        for input in [3, 1, 4, 2] {
            links.push_str(&format!(
                "  - {{ link: \"x.{input} -> h.{unit}\", weight: 0.{} }}\n",
                (input * unit) % 9 + 1
            ));
        }
    }
    let (lines, _) = drawn(&html(
        &format!(
            "title: T\nrows:\n  - {{ id: x, cells: [\"1\", \"2\", \"3\", \"4\"] }}\n  - {{ id: h, cells: [~, \"5\", \"6\", \"7\"] }}\nlinks:\n{links}"
        ),
        Output::Report,
    ));
    assert_eq!(lines.len(), 12);
    let cell = |x: f64| x.floor();
    for a in &lines {
        // Every end within reach of its cell's centre.
        for x in [a.top, a.bottom] {
            assert!((x - cell(x) - 0.5).abs() <= 0.3 + 1e-9, "{a:?}");
        }
        for b in &lines {
            let cells_cross = (cell(a.top) - cell(b.top)) * (cell(a.bottom) - cell(b.bottom)) < 0.0;
            let lines_cross = (a.top - b.top) * (a.bottom - b.bottom) < 0.0;
            assert_eq!(lines_cross, cells_cross, "{a:?} and {b:?}");
            // Two lines never share an end.
            if !std::ptr::eq(a, b) {
                assert!(a.top != b.top || a.bottom != b.bottom, "{a:?} {b:?}");
                if cell(a.top) == cell(b.top) {
                    assert!(a.top != b.top, "{a:?} and {b:?} leave one point");
                }
                if cell(a.bottom) == cell(b.bottom) {
                    assert!(a.bottom != b.bottom, "{a:?} and {b:?} land on one point");
                }
            }
        }
    }
}

#[test]
fn a_brace_spans_one_run_and_braces_do_not_overlap() {
    let backwards = only(
        "title: T\nrows:\n  - { id: a, cells: [\"1\", \"2\", \"3\"] }\ngroups:\n  - { label: L, over: a.3-1 }\n",
        "sketch.group-range",
    );
    assert_eq!(
        backwards.message,
        "`over: a.3-1` runs backwards; a brace spans a run of neighbouring cells from left to right"
    );
    let overlap = only(
        "title: T\nrows:\n  - { id: a, cells: [\"1\", \"2\", \"3\"] }\ngroups:\n  - { label: first, over: a.1-2 }\n  - { label: second, over: a.2-3 }\n",
        "sketch.group-range",
    );
    assert_eq!(overlap.path, "sketch.groups[1].over");
    assert_eq!(
        overlap.message,
        "`over: a.2-3` overlaps the brace “first” over the same row; braces over one row stand side by side"
    );
}

#[test]
fn a_shade_cell_that_is_not_a_number_is_drawn_without_a_tint() {
    let d = only(
        "title: T\nrows:\n  - { id: s, kind: shade, cells: [\"0.5\", high] }\n",
        "sketch.shade-value",
    );
    assert_eq!(d.level, "warning");
    assert_eq!(d.path, "sketch.rows[0].cells[1]");
    assert_eq!(
        d.message,
        "Cell 2 of the shade row `s` reads `high`, which is not a number, so it is drawn without a tint"
    );
}

#[test]
fn unknown_keys_and_kinds_are_schema_errors_from_the_registry() {
    let found =
        diagnostics("title: T\nrows:\n  - { id: a, kind: bar, colour: red, cells: [\"1\"] }\n");
    assert!(
        found
            .iter()
            .any(|d| d.code == "block.unknown-key" && d.path == "sketch.rows[0].colour"),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|d| d.level == "error" && d.path == "sketch.rows[0].kind"),
        "{found:?}"
    );
}
