//! Dense analytics tables (FEA-RP-19, FEA-RP-22, FEA-RP-69, FEA-CH-76): a pivot from long rows,
//! column groups, stubs, sections, formats per row, signs and arrows, marks, every heat scale
//! with its legend, the description and compact density.

use richview_core::document::{RenderOptions, RenderedReport, ReportFolder};

fn render(source: &str) -> RenderedReport {
    let options = RenderOptions {
        report_folder: Some(ReportFolder {
            root: "dense-fixture".into(),
            source: "report.rmd".into(),
            files: vec!["report.rmd".into()],
        }),
        ..RenderOptions::default()
    };
    richview_core::document::render(source, &options).unwrap()
}

fn body(report: &RenderedReport) -> &str {
    let html = &report.html;
    &html[html.find("<main").unwrap()..html.find("</main>").unwrap()]
}

fn codes(report: &RenderedReport) -> Vec<&str> {
    report.diagnostics.iter().map(|d| d.code.as_str()).collect()
}

/// The visible text of each body cell, row by row (bands as one cell).
fn grid(body: &str) -> Vec<Vec<String>> {
    let tbody = &body[body.find("<tbody>").unwrap() + 7..body.find("</tbody>").unwrap()];
    tbody
        .split("<tr")
        .skip(1)
        .map(|row| {
            let mut out = Vec::new();
            let mut rest = row;
            while let Some(at) = rest.find(['<']) {
                rest = &rest[at..];
                let cell = rest.starts_with("<td") || rest.starts_with("<th");
                let close = rest.find('>').unwrap();
                if cell {
                    let end = rest
                        .find(if rest.starts_with("<td") {
                            "</td>"
                        } else {
                            "</th>"
                        })
                        .unwrap();
                    let inner = &rest[close + 1..end];
                    out.push(strip(inner));
                    rest = &rest[end..];
                }
                rest = &rest[1..];
                if rest.starts_with("/tr>") {
                    break;
                }
            }
            out
        })
        .collect()
}

/// Text without tags and without the words said only to screen readers.
fn strip(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        if rest[at..].starts_with("<span class=\"rv-visually-hidden\">") {
            let end = rest[at..].find("</span>").unwrap();
            rest = &rest[at + end + 7..];
        } else {
            rest = &rest[at + rest[at..].find('>').unwrap() + 1..];
        }
    }
    out.push_str(rest);
    out.replace("&amp;", "&")
}

const LONG: &str = "data:\n  inline:\n    - {m: NDCG, d: top 10, s: new, k: a, v: 0.10}\n    - {m: NDCG, d: top 10, s: new, k: a, v: 0.20}\n    - {m: NDCG, d: top 10, s: new, k: b, v: 0.40}\n    - {m: NDCG, d: top 10, s: all, k: a, v: 0.50}\n    - {m: NDCG, d: top 10, s: all, k: b, v: 0.30}\n    - {m: NDCG, d: top 100, s: new, k: a, v: 0.12}\n    - {m: NDCG, d: top 100, s: new, k: b, v: 0.42}\n    - {m: NDCG, d: top 100, s: all, k: a, v: 0.52}\n    - {m: NDCG, d: top 100, s: all, k: b, v: 0.32}\n    - {m: hit rate, d: top 10, s: new, k: a, v: 0.25}\n    - {m: hit rate, d: top 10, s: new, k: b, v: 0.45}\n    - {m: hit rate, d: top 10, s: all, k: a, v: 0.65}\n    - {m: hit rate, d: top 10, s: all, k: b, v: 0.60}\n";

#[test]
fn a_pivot_lays_long_rows_out_under_column_groups_with_stubs_printed_once() {
    let r = render(&format!(
        "```table\ntitle: Accuracy\n{LONG}pivot: {{rows: [m, d], columns: [s, k], value: v, aggregate: mean}}\ncolumns:\n  - {{key: m, label: Measure}}\n  - {{key: v, decimals: 2}}\n```\n"
    ));
    let b = body(&r);
    assert!(
        codes(&r).iter().all(|c| !c.starts_with("table.")),
        "{:?}",
        codes(&r)
    );
    // One heading over each scope's two models, in the order the members first appear.
    assert!(b.contains("<th scope=\"colgroup\" class=\"rv-table__group rv-table__gs\" colspan=\"2\">new</th><th scope=\"colgroup\" class=\"rv-table__group rv-table__gs\" colspan=\"2\">all</th>"), "{b}");
    assert!(b.contains("data-rv-name=\"new · a\""));
    let rows = grid(b);
    // The mean of the two NDCG · top 10 · new · a rows; the outer stub prints once.
    assert_eq!(rows[0], ["NDCG", "top 10", "0.15", "0.40", "0.50", "0.30"]);
    assert_eq!(rows[1][..3], ["NDCG", "top 100", "0.12"]);
    assert!(b.contains("rv-table__stub rv-table__repeat rv-table__outer"));
    assert_eq!(rows[2][..2], ["hit rate", "top 10"]);
    // The readout says how the number was made, at the cell's precision.
    assert!(b.contains("data-rv-tip=\"the mean of 2 rows; lowest 0.10, highest 0.20\""));
    // Compact by default, with the phone's outer label on the inner stub.
    assert!(b.contains("rv-table--compact"));
    assert!(b.contains("data-rv-label=\"NDCG\""));
    assert!(r.html.contains("--rv-mark:"));
}

#[test]
fn a_pivot_cell_with_two_rows_and_no_aggregate_is_an_error_that_names_it() {
    let r = render(&format!(
        "```table\ntitle: Accuracy\n{LONG}pivot: {{rows: [m, d], columns: [s, k], value: v}}\n```\n"
    ));
    let d = r
        .diagnostics
        .iter()
        .find(|d| d.code == "table.pivot-duplicate")
        .expect("the duplicate is reported");
    assert!(
        d.message.contains("NDCG · top 10 · new · a"),
        "{}",
        d.message
    );
    assert_eq!(d.level, "error");
}

#[test]
fn pivot_totals_aggregate_the_underlying_rows_not_the_cells() {
    let r = render(&format!(
        "```table\ntitle: Accuracy\n{LONG}pivot: {{rows: [m, d], columns: [s, k], value: v, aggregate: mean, totals: both, subtotals: true}}\ncolumns:\n  - {{key: v, decimals: 3}}\n```\n"
    ));
    let rows = grid(body(&r));
    // NDCG subtotal for new · a: the mean of 0.10, 0.20 and 0.12, not of the cells 0.15 and 0.12.
    let sub = rows
        .iter()
        .find(|r| r[1] == "Subtotal")
        .expect("a subtotal row");
    assert_eq!(sub[2], "0.140");
    // The total column of NDCG · top 10: the mean of its five rows.
    assert_eq!(rows[0].last().unwrap(), "0.300");
    let b = body(&r);
    assert!(b.contains("class=\"rv-table__subtotal\" data-rv-fixed"));
    let foot = &b[b.find("<tfoot>").unwrap()..];
    assert!(foot.contains(">Total<"));
}

const GAINS: &str = "data:\n  inline:\n    - {sec: Tenure, g: short, ndcg: 0.06, hit: 15.5}\n    - {sec: Tenure, g: long, ndcg: 0.03, hit: 22.1}\n    - {sec: Plan, g: Basic, ndcg: 0.05, hit: -1.3}\n    - {sec: Tenure, g: mid, ndcg: 0.04, hit: 18.0}\n    - {sec: Plan, g: Plus, ndcg: 0.02, hit: 9.0}\n";

#[test]
fn sections_become_bands_and_an_authors_sort_keeps_or_flattens_them() {
    let kept = render(&format!(
        "```table\ntitle: Gains\n{GAINS}sections: sec\ncolumns:\n  - {{key: g, stub: true}}\n  - {{key: ndcg, decimals: 2}}\n  - {{key: hit, decimals: 1, sign: always}}\nsort: {{key: hit, dir: desc}}\n```\n"
    ));
    let rows = grid(body(&kept));
    let names: Vec<&str> = rows
        .iter()
        .map(|r| r[r.len().min(2) - 1].as_str())
        .collect();
    // Each row opens with its section cell (out of sight); the band is one cell.
    assert_eq!(rows[0], ["Tenure"]);
    assert_eq!(names[1..4], ["long", "mid", "short"]);
    assert_eq!(rows[4], ["Plan"]);
    assert_eq!(names[5..], ["Plus", "Basic"]);
    assert_eq!(rows[1].last().unwrap(), "+22.1");
    assert_eq!(rows[6].last().unwrap(), "−1.3");
    let b = body(&kept);
    assert!(b.contains("data-rv-groups=\"keep\" data-rv-group-words=\"sections\""));
    let flat = render(&format!(
        "```table\ntitle: Gains\n{GAINS}sections: sec\nsort: {{key: hit, dir: desc, sections: flatten}}\n```\n"
    ));
    let order: Vec<String> = grid(body(&flat))
        .into_iter()
        .filter(|r| r.len() > 1)
        .map(|r| r[1].clone())
        .collect();
    assert_eq!(order, ["long", "mid", "short", "Plus", "Basic"]);
}

#[test]
fn a_table_with_sections_shows_every_row_and_says_max_rows_does_not_fold_it() {
    let r = render(&format!(
        "```table\ntitle: Gains\n{GAINS}sections: sec\nmax_rows: 2\n```\n"
    ));
    assert!(codes(&r).contains(&"table.sections-fold"));
    assert!(!body(&r).contains("rv-table__overflow"));
}

const DESC: &str = "data:\n  inline:\n    - {measure: reach, a: 524241.4, b: 49993.2}\n    - {measure: rating, a: 2.58912, b: 9.6331}\n    - {measure: coverage, a: 0.026, b: 1.0}\n";

#[test]
fn a_row_rule_formats_the_numbers_of_the_rows_it_matches() {
    let r = render(&format!(
        "```table\ntitle: Descriptive\n{DESC}rows:\n  - {{match: {{measure: reach}}, decimals: 0}}\n  - {{match: {{measure: rating}}, decimals: 3}}\n  - {{match: {{measure: [coverage]}}, format: percent, decimals: 1}}\n```\n"
    ));
    let rows = grid(body(&r));
    assert_eq!(rows[0], ["reach", "524,241", "49,993"]);
    assert_eq!(rows[1], ["rating", "2.589", "9.633"]);
    assert_eq!(rows[2], ["coverage", "2.6%", "100.0%"]);
    let twice = render(&format!(
        "```table\ntitle: Descriptive\n{DESC}rows:\n  - {{match: {{measure: reach}}, decimals: 0}}\n  - {{match: {{measure: reach}}, decimals: 2}}\n```\n"
    ));
    assert!(codes(&twice).contains(&"table.row-format"));
}

#[test]
fn best_values_are_marked_within_each_column_group_with_ties_and_a_legend() {
    let r = render(&format!(
        "```table\ntitle: Accuracy\n{LONG}pivot: {{rows: [m, d], columns: [s, k], value: v, aggregate: max}}\nmark:\n  - {{best: max, scale: [row, group], label: \"best in the row, per list\"}}\n```\n"
    ));
    let b = body(&r);
    // NDCG · top 10: b (0.40) in new, a (0.50) in all.
    let first = &b[b.find("data-rv-start").unwrap()..];
    let first = &first[..first.find("</tr>").unwrap()];
    assert_eq!(first.matches("rv-table__mark").count(), 2, "{first}");
    assert!(
        first.contains("<span class=\"rv-visually-hidden\">, best in the row, per list</span>")
    );
    assert!(b.contains("<p class=\"rv-table__legend\">"));
    assert!(b.contains("best in the row, per list</span></span></p>"));
    let ties = render(
        "```table\ntitle: Ties\ndata:\n  inline:\n    - {n: a, x: 1.04, y: 1.01}\nmark:\n  - {best: max}\ncolumns:\n  - {key: n}\n  - {key: x, decimals: 1}\n  - {key: y, decimals: 1}\n```\n",
    );
    // Both show 1.0, so both are the best at the shown precision.
    assert_eq!(body(&ties).matches("rv-table__mark").count(), 2);
    let none = render(
        "```table\ntitle: None\ndata:\n  inline:\n    - {n: a, x: 1}\nmark:\n  - {where: {n: z}}\n```\n",
    );
    assert!(codes(&none).contains(&"table.mark-nothing"));
}

#[test]
fn a_mark_can_draw_an_icon_and_arrows_follow_the_sign() {
    let r = render(&format!(
        "```table\ntitle: Gains\n{GAINS}columns:\n  - {{key: g}}\n  - {{key: hit, arrows: true}}\n  - {{key: ndcg, arrows: inverse}}\nmark:\n  - {{where: {{g: Basic}}, icon: flag, emphasis: [], label: watch}}\n```\n"
    ));
    let b = body(&r);
    assert!(b.contains("rv-table__icon rv-table__icon--good"));
    assert!(b.contains("rv-table__icon rv-table__icon--bad"));
    assert!(b.contains("<span class=\"rv-visually-hidden\"> down</span>"));
    assert!(b.contains("rv-table__icon rv-table__icon--mark"));
    let g1 = &b[b.find(">Basic<").unwrap()..];
    assert!(!g1[..g1.find("</tr>").unwrap()].contains("rv-table__em--"));
}

fn shades(body: &str) -> Vec<String> {
    body.split("--rv-heat:")
        .skip(1)
        .map(|s| s[..s.find('%').unwrap()].to_owned())
        .collect()
}

#[test]
fn every_heat_scale_shades_the_cells_it_compares_and_the_legend_says_which() {
    let table = |scale: &str| {
        render(&format!(
            "```table\ntitle: Heat\ndata:\n  inline:\n    - {{n: a, x: 1, y: 3}}\n    - {{n: b, x: 2, y: 5}}\nheat: true\nheat_scale: {scale}\n```\n"
        ))
    };
    // Column: each column from its lowest (unshaded) to its highest.
    assert_eq!(shades(body(&table("column"))), ["100", "100"]);
    // Row: each row across its cells.
    assert_eq!(shades(body(&table("row"))), ["100", "100"]);
    // Table: one range, 1 to 5.
    assert_eq!(shades(body(&table("table"))), ["50", "25", "100"]);
    // The key is one short phrase unless the author asks for the full ramp.
    assert!(body(&table("row")).contains("A stronger shade is higher, in each row</span>"));
    assert!(!body(&table("row")).contains("rv-table__ramp"));
    assert!(
        body(&table("table")).contains("A stronger shade is higher, one scale for the whole table")
    );
    let groups = render(
        "```table\ntitle: Heat\ndata:\n  inline:\n    - {n: a, x: 1, y: 3, z: 10}\n    - {n: b, x: 2, y: 5, z: 30}\ncolumns:\n  - {key: n}\n  - {key: x, group: P}\n  - {key: y, group: P}\n  - {key: z, group: Q}\nheat: diverging\nheat_scale: group\n```\n",
    );
    // Group P spans 0 to 5 by distance from zero; group Q 0 to 30.
    assert_eq!(
        shades(body(&groups)),
        ["20", "60", "33", "40", "100", "100"]
    );
    assert!(
        body(&groups).contains("A stronger shade is further from zero, in each column group (")
    );
    assert!(body(&groups).contains("rv-table__dot rv-table__dot--down"));
    // A list compares within each of its scopes at once: each row within each column group.
    let rows_in_groups = render(
        "```table\ntitle: Heat\ndata:\n  inline:\n    - {n: a, x: 1, y: 3, z: 10}\n    - {n: b, x: 2, y: 5, z: 30}\ncolumns:\n  - {key: n}\n  - {key: x, group: P}\n  - {key: y, group: P}\n  - {key: z, group: Q}\nheat: true\nheat_scale: [row, group]\n```\n",
    );
    // P in each row runs from x (unshaded) to y; Q has one cell a row, so nothing to compare.
    assert_eq!(shades(body(&rows_in_groups)), ["100", "100"]);
    assert!(body(&rows_in_groups).contains("in each row of each column group"));
    let sections = render(&format!(
        "```table\ntitle: Gains\n{GAINS}sections: sec\ncolumns:\n  - {{key: g}}\n  - {{key: ndcg, heat: true}}\nheat_scale: section\n```\n"
    ));
    // Tenure: 0.03 to 0.06; Plan: 0.02 to 0.05, each its own range.
    assert_eq!(shades(body(&sections)), ["100", "33", "100"]);
}

#[test]
fn a_description_sits_under_the_title_and_plain_tables_are_unchanged() {
    let r = render(
        "```table\ntitle: Sales\ndescription: Mean over four dates.\ndata:\n  inline:\n    - {n: a, x: 1}\n```\n",
    );
    let b = body(&r);
    assert!(b.contains("<caption class=\"rv-table__title\">Sales<span class=\"rv-table__desc\">Mean over four dates.</span></caption>"));
    assert!(b.contains("rv-table--dense"));
    let plain = render("```table\ntitle: Sales\ndata:\n  inline:\n    - {n: a, x: 1}\n```\n");
    assert!(!body(&plain).contains("rv-table--"));
    assert!(!plain.html.contains("--rv-mark:"));
}

#[test]
fn entity_headings_take_the_palette_in_the_order_they_first_appear() {
    let r = render(&format!(
        "```table\ntitle: Accuracy\n{LONG}pivot: {{rows: [m, d], columns: [s, k], value: v, aggregate: mean}}\nentities: k\n```\n"
    ));
    let b = body(&r);
    assert_eq!(b.matches("--rv-entity:var(--rv-entity-0)").count(), 2);
    assert_eq!(b.matches("--rv-entity:var(--rv-entity-1)").count(), 2);
    assert!(r.html.contains("--rv-entity-0:"));
    // `entities: true` colours the number columns' headings, never a text column's.
    let named = render(
        "```table\ntitle: Models\ndata:\n  inline:\n    - {measure: hit rate, a: 1, b: 2}\nentities: true\n```\n",
    );
    let b = body(&named);
    assert_eq!(b.matches("rv-table__entity").count(), 2);
}

#[test]
fn every_new_column_reference_names_a_column_of_the_data() {
    let r = render(&format!(
        "```table\ntitle: Accuracy\n{LONG}pivot: {{rows: [measure], columns: [s], value: v, aggregate: mean}}\nsections: section\nmark:\n  - {{where: {{model: a}}}}\n```\n"
    ));
    let fields: Vec<&str> = r
        .diagnostics
        .iter()
        .filter(|d| d.code == "block.field")
        .map(|d| d.path.as_str())
        .collect();
    assert!(fields.contains(&"table.pivot.rows[0]"), "{fields:?}");
    assert!(fields.contains(&"table.sections"), "{fields:?}");
    assert!(fields.contains(&"table.mark[0].where.model"), "{fields:?}");
}

#[test]
fn the_best_values_of_any_scope_take_the_emphasis_the_author_chose() {
    // The two highest values of the whole table, set in italics only.
    let r = render(
        "```table\ntitle: Top\ndata:\n  inline:\n    - {n: a, x: 1, y: 6}\n    - {n: b, x: 5, y: 2}\n    - {n: c, x: 4, y: 3}\nmark:\n  - {best: max, scale: table, top: 2, emphasis: italic, label: top two}\n```\n",
    );
    let b = body(&r);
    assert_eq!(
        b.matches("rv-table__mark rv-table__em--italic").count(),
        2,
        "{b}"
    );
    assert!(!b.contains("<td class=\"num rv-table__mark rv-table__em--background"));
    assert!(b.contains("rv-table__chip rv-table__em--italic"));
    // The lowest in each column, in bold by default and with no tint (DRAFT-54).
    let low = render(
        "```table\ntitle: Low\ndata:\n  inline:\n    - {n: a, x: 1, y: 6}\n    - {n: b, x: 5, y: 2}\nmark:\n  - {best: min, scale: column}\n```\n",
    );
    let b = body(&low);
    assert_eq!(b.matches("rv-table__mark rv-table__em--bold\"").count(), 2);
    assert!(!b.contains("rv-table__em--background"), "{b}");
    assert!(b.contains("lowest in each column"));
}

#[test]
fn a_band_runs_behind_whole_columns_and_rows() {
    let r = render(
        "```table\ntitle: Bands\ndata:\n  inline:\n    - {n: a, x: 1, y: 6, z: 2}\n    - {n: b, x: 5, y: 2, z: 3}\ncolumns:\n  - {key: n}\n  - {key: x, group: P}\n  - {key: y, group: Q}\n  - {key: z, group: Q}\nhighlight:\n  - {columns: [x], emphasis: background, label: the candidate}\n  - {where: {n: b}, emphasis: background}\n```\n",
    );
    let b = body(&r);
    // The group heading P holds only x, so the band runs up through it; Q holds two columns.
    assert!(
        b.contains("rv-table__group rv-table__gs rv-table__hl\">P</th>"),
        "{b}"
    );
    assert!(b.contains("rv-table__group rv-table__gs\" colspan=\"2\">Q</th>"));
    assert_eq!(
        b.matches("rv-table__hl\"").count() + b.matches("rv-table__hl ").count(),
        4,
        "{b}"
    );
    assert_eq!(b.matches("<tr class=\"rv-table__hl-row\">").count(), 1);
    assert!(b.contains("rv-table__band-chip"));
    assert!(b.contains(">the candidate</span>"));
    assert!(r.html.contains("--rv-hl:"));
}

#[test]
fn a_sparkline_draws_the_row_and_says_and_exports_its_numbers() {
    let r = render(
        "```table\ntitle: Trend\ndata:\n  inline:\n    - {n: a, jan: 1, feb: 3, mar: 10}\n    - {n: b, jan: 4, feb: 2, mar: 1}\ncolumns:\n  - {key: n}\n  - {key: trend, label: Trend, spark: {from: [jan, feb, mar], dots: [min, max, last]}}\n```\n",
    );
    assert!(
        r.diagnostics.iter().all(|d| d.level != "error"),
        "{:?}",
        r.diagnostics
    );
    let b = body(&r);
    assert_eq!(b.matches("<polyline").count(), 2);
    // Each row's lowest, highest and last values: two points in each row, one dot each.
    assert_eq!(b.matches("<circle").count(), 4);
    assert!(b.contains("data-rv-sort-value=\"10\" data-rv-csv=\"1 3 10\""));
    assert!(b.contains("<span class=\"rv-visually-hidden\">1 to 10, low 1, high 10</span>"));
    let bars = render(&format!(
        "```table\ntitle: Accuracy\n{LONG}pivot: {{rows: [m], columns: [k], value: v, aggregate: mean, spark: {{type: bar}}}}\n```\n"
    ));
    let b = body(&bars);
    assert!(b.contains(">Trend</th>"), "{b}");
    assert!(b.contains("rv-table__spark rv-table__spark--bars"));
    assert!(b.contains("<rect"));
    let missing = render(
        "```table\ntitle: Trend\ndata:\n  inline:\n    - {n: a, jan: 1}\ncolumns:\n  - {key: n}\n  - {key: trend, spark: {from: [jan, dec]}}\n```\n",
    );
    assert!(
        missing
            .diagnostics
            .iter()
            .any(|d| d.code == "block.field" && d.path == "table.columns[1].spark.from[1]"),
        "{:?}",
        missing.diagnostics
    );
}

#[test]
fn heat_can_show_as_a_bar_or_coloured_numbers_and_the_key_can_go() {
    let table = |extra: &str| {
        render(&format!(
            "```table\ntitle: Heat\ndata:\n  inline:\n    - {{n: a, x: 1}}\n    - {{n: b, x: 5}}\ncolumns:\n  - {{key: n}}\n  - {{key: x, heat: true}}\n{extra}```\n"
        ))
    };
    let bar = table("heat_style: bar\n");
    assert!(body(&bar).contains("rv-heat rv-heat--bar"));
    assert!(body(&bar).contains("A longer bar is further from zero, in each column"));
    // A bar's length runs from zero: 1 and 5 draw a fifth and the whole of the cell.
    assert_eq!(shades(body(&bar)), ["20", "100"]);
    assert!(body(&bar).contains("--rv-bar-from:0%;--rv-bar-to:100%"));
    assert!(bar.html.contains("--rv-heat-dot-up:"));
    // In a column with both signs zero sits at its place in the span from -1 to 9, a tenth of
    // the way in: -1 grows leftwards from it to the cell's start, 9 rightwards to its end.
    let mixed = render(
        "```table\ntitle: Heat\ndata:\n  inline:\n    - {n: a, x: -1}\n    - {n: b, x: 9}\n    - {n: c, x: 4}\ncolumns:\n  - {key: n}\n  - {key: x, heat: diverging, heat_style: bar}\n```\n",
    );
    let b = body(&mixed);
    assert!(b.contains("rv-heat rv-heat--neg rv-heat--bar\" style=\"--rv-heat:10%;--rv-bar-from:0%;--rv-bar-to:10%\""), "{b}");
    assert!(b.contains("--rv-heat:90%;--rv-bar-from:10%;--rv-bar-to:100%"));
    assert!(b.contains("--rv-heat:40%;--rv-bar-from:10%;--rv-bar-to:50%"));
    let text = table("heat_style: text\n");
    assert!(body(&text).contains("rv-heat rv-heat--text"));
    assert!(text.html.contains("--rv-heat-text-up:"));
    assert!(body(&table("legend: full\n")).contains("rv-table__ramp"));
    assert!(!body(&table("legend: none\n")).contains("rv-table__legend"));
}

/// The value of a custom property the page's CSS declares, as the text up to its `;`.
fn token(html: &str, name: &str) -> String {
    let at = html
        .find(&format!("{name}:"))
        .unwrap_or_else(|| panic!("{name} is declared"))
        + name.len()
        + 1;
    html[at..at + html[at..].find(';').unwrap()].to_owned()
}

/// Every tint a table's rules can take, in one style: the first and the three after it.
fn tints(html: &str, name: &str) -> Vec<String> {
    let mut all = vec![token(html, &format!("--rv-{name}"))];
    all.extend((1..4).map(|n| token(html, &format!("--rv-{name}-{n}"))));
    all
}

const SCORES: &str = "data:\n  inline:\n    - {team: Ajax, pts: 91, zone: top}\n    - {team: Brno, pts: 40, zone: mid}\n    - {team: Cork, pts: 9, zone: bottom}\n";

/// Three teams with points and goal difference, and the zone each finished in.
const LEAGUE: &str = "data:\n  inline:\n    - {team: Ajax, pts: 91, gd: 62, zone: top}\n    - {team: Brno, pts: 40, gd: -11, zone: mid}\n    - {team: Cork, pts: 9, gd: -40, zone: bottom}\n";

/// The part of a folded table's markup that sets its column widths: the `colgroup` and the
/// table's minimum width.
fn layout(html: &str) -> String {
    let cols = &html[html.find("<colgroup>").unwrap()..html.find("</colgroup>").unwrap()];
    let at = html.find("style=\"min-width:").unwrap();
    let min = &html[at..at + html[at + 7..].find('"').unwrap() + 8];
    format!("{cols}{min}")
}

#[test]
fn a_data_bar_stays_behind_its_number_and_asks_its_column_for_no_width() {
    let rows: String = (1..=6)
        .map(|n| format!("    - {{team: T{n}, pts: {}}}\n", n * 15))
        .collect();
    let table = |style: &str| {
        render(&format!(
            "```table\ntitle: Bars\nmax_rows: 3\ndata:\n  inline:\n{rows}columns:\n  - {{key: team}}\n  - {{key: pts, unit: $, heat: true, heat_style: {style}}}\n```\n"
        ))
    };
    let (bar, shade) = (table("bar"), table("background"));
    // The bar is one layer behind the figure, as a spreadsheet draws it (FEA-RP-69): no room is
    // kept beside the number, so the column is as wide as a shaded one and the table no wider.
    assert!(!bar.html.contains("--rv-bar-num"), "{}", body(&bar));
    assert!(!bar.html.contains("min-inline-size:calc(var(--rv-bar"));
    assert_eq!(layout(body(&bar)), layout(body(&shade)));
}

#[test]
fn a_data_bar_keeps_the_height_of_one_line_where_a_wrapped_stub_makes_its_cell_taller() {
    let r = render(&format!(
        "```table\ntitle: Bars\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts, unit: $, heat: true, heat_style: bar}}\n```\n"
    ));
    let css = &r.html;
    // The bar is the height of the cell's content, as it has always been, and never more than a
    // line and a fifth: a one-line row can be a pixel or two taller than its text when a
    // neighbour's icon sets the row's height, and keeps its whole bar, while a cell a wrapped
    // stub made taller keeps a bar on the line the figure is on. A browser without the `lh` unit
    // drops the second declaration and keeps the first.
    assert!(css.contains(
        "background-origin:content-box;background-clip:content-box;background-size:100% 100%;background-size:100% min(100%,1.2lh)}"
    ));
}

#[test]
fn a_data_bar_keeps_the_ink_at_seven_to_one_in_every_bundled_style() {
    use richview_chart::color;
    /// A colour at `alpha` over the page, blended the way a browser does, in sRGB.
    fn over(top: color::Oklch, alpha: f64, page: color::Oklch) -> color::Oklch {
        let (t, p) = (top.srgb(), page.srgb());
        let [r, g, b] =
            [0, 1, 2].map(|i| ((alpha * t[i] + (1.0 - alpha) * p[i]) * 255.0).round() as u8);
        color::parse(&format!("#{r:02x}{g:02x}{b:02x}")).unwrap()
    }
    let mut short = Vec::new();
    for style in [
        "scientific",
        "air",
        "sleek",
        "brutalist",
        "hand-drawn",
        "midnight",
        "ledger",
        "meadow",
        "signal",
        "chalk",
    ] {
        let r = render(&format!(
            "---\ntitle: Bars\nstyles: [{style}]\n---\n\n```table\ntitle: Bars\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts, heat: diverging, heat_style: bar}}\n```\n"
        ));
        assert!(
            r.html.contains("var(--rv-heat-up) 62%,transparent"),
            "{style}"
        );
        let tone = |name: &str| color::parse(&token(&r.html, name)).unwrap();
        let (ink, page) = (tone("--rv-ink"), tone("--rv-bg"));
        // The strongest shade holds the card's 7:1 against the ink, and so does the bar, which is
        // that shade at 62 % over the page. Where the page itself falls short the page is the limit.
        let floor = 7.0_f64.min(color::contrast(ink, page));
        for name in ["--rv-heat-up", "--rv-heat-down"] {
            let shade = tone(name);
            for (what, ratio) in [
                ("strongest shade", color::contrast(ink, shade)),
                ("bar", color::contrast(ink, over(shade, 0.62, page))),
            ] {
                if ratio < floor - 0.02 {
                    short.push(format!("{style} {name} {what}: {ratio:.2}"));
                }
            }
        }
    }
    assert!(short.is_empty(), "{short:?}");
}

#[test]
fn a_band_runs_behind_a_data_bar_and_a_coloured_number_as_behind_any_cell() {
    let r = render(&format!(
        "```table\ntitle: Bars\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts, heat: true, heat_style: bar}}\nhighlight:\n  - {{where: {{zone: top}}, emphasis: background, label: top}}\n```\n"
    ));
    let css = &r.html;
    // The bar and the band are two layers of one cell, the bar over the band.
    assert!(css.contains("tr.rv-table__hl-row>td.rv-heat--bar:not(.rv-table__em--background){background-image:var(--rv-bar-image),linear-gradient(var(--rv-hl),var(--rv-hl))"));
    assert!(css.contains("tr.rv-table__hl-row>td.rv-heat--text:not(.rv-table__em--background){background-image:linear-gradient(var(--rv-hl),var(--rv-hl))"));
    let b = body(&r);
    assert!(
        b.contains("<tr class=\"rv-table__hl-row\"><th")
            || b.contains("<tr class=\"rv-table__hl-row\"><td")
    );
}

#[test]
fn rules_with_different_labels_take_different_tints_in_the_table_and_in_the_key() {
    let r = render(&format!(
        "```table\ntitle: Zones\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts}}\nhighlight:\n  - {{where: {{zone: top}}, label: Champions League}}\n  - {{where: {{zone: bottom}}, label: relegated}}\n  - {{where: {{zone: mid}}, label: relegated}}\n```\n"
    ));
    let b = body(&r);
    // The first rule looks as a lone rule always has; the second takes the next tint; the third
    // carries the second's label and so its tint.
    assert_eq!(
        b.matches("<tr class=\"rv-table__hl-row\">").count(),
        1,
        "{b}"
    );
    assert_eq!(
        b.matches("<tr class=\"rv-table__hl-row rv-table__hs1\">")
            .count(),
        2,
        "{b}"
    );
    // Two swatches in the key, told apart, the first without a tint class.
    assert!(
        b.contains("rv-table__band-chip rv-table__swatch\" aria-hidden"),
        "{b}"
    );
    assert_eq!(
        b.matches("rv-table__band-chip rv-table__swatch rv-table__hs1")
            .count(),
        1,
        "{b}"
    );
    let bands = tints(&r.html, "hl");
    assert_ne!(bands[0], bands[1]);
    // One rule alone, and the rules of one label, draw the one tint of every table before.
    let lone = render(&format!(
        "```table\ntitle: Zones\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts}}\nhighlight:\n  - {{where: {{zone: top}}, label: a}}\n  - {{where: {{zone: mid}}, label: a}}\n```\n"
    ));
    assert!(!body(&lone).contains("rv-table__hs"));
}

#[test]
fn marks_with_different_labels_take_different_tints_in_the_table_and_in_the_key() {
    let r = render(&format!(
        "```table\ntitle: Marks\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts}}\nmark:\n  - {{best: max, scale: column, columns: [pts], label: most points}}\n  - {{best: min, scale: column, columns: [pts], label: fewest points}}\n  - {{where: {{team: Brno}}, icon: flag, emphasis: [], label: watch}}\n```\n"
    ));
    let b = body(&r);
    // Two labels left at the default would look alike in bold, so each takes a tint instead.
    assert!(
        b.contains("class=\"num rv-table__mark rv-table__em--background\""),
        "{b}"
    );
    assert!(
        b.contains("class=\"num rv-table__mark rv-table__em--background rv-table__ms1\""),
        "{b}"
    );
    // The chips of the key carry the tints the cells do; the rule that draws no tint takes none.
    assert!(
        b.contains("rv-table__chip rv-table__em--background rv-table__ms1 rv-table__swatch"),
        "{b}"
    );
    assert!(!b.contains("rv-table__ms2"), "{b}");
    let marks = tints(&r.html, "mark");
    assert_ne!(marks[0], marks[1]);
}

#[test]
fn every_bundled_style_gives_each_label_a_tint_the_others_can_be_told_from() {
    use richview_chart::color;
    for style in [
        "scientific",
        "air",
        "sleek",
        "brutalist",
        "hand-drawn",
        "midnight",
        "ledger",
        "meadow",
        "signal",
        "chalk",
    ] {
        let r = render(&format!(
            "---\ntitle: Zones\nstyles: [{style}]\n---\n\n```table\ntitle: Zones\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts}}\nhighlight:\n  - {{where: {{zone: top}}, label: one}}\n  - {{where: {{zone: mid}}, label: two}}\nmark:\n  - {{best: max, scale: column, columns: [pts], label: most}}\n```\n"
        ));
        for name in ["hl", "mark"] {
            let all: Vec<_> = tints(&r.html, name)
                .iter()
                .map(|css| color::parse(css).unwrap_or_else(|| panic!("{style}: {css}")))
                .collect();
            for (i, a) in all.iter().enumerate() {
                for (j, b) in all.iter().enumerate().skip(i + 1) {
                    assert!(
                        color::delta_e(*a, *b) > 0.015,
                        "{style} {name}: tints {i} and {j} are {} apart",
                        color::delta_e(*a, *b)
                    );
                }
            }
        }
    }
}

#[test]
fn a_pivots_total_row_folds_its_stubs_on_a_phone_as_every_other_row_does() {
    let r = render(&format!(
        "```table\ntitle: Accuracy\n{LONG}pivot: {{rows: [m, d], columns: [s, k], value: v, aggregate: mean, totals: both}}\n```\n"
    ));
    let b = body(&r);
    let foot = &b[b.find("<tfoot>").unwrap()..b.find("</tfoot>").unwrap()];
    // As many cells as the headings, the outer stub one the phone hides and the inner one
    // naming the row there.
    assert!(foot.starts_with("<tfoot><tr><th scope=\"row\" class=\"rv-table__stub rv-table__outer\">Total</th><th scope=\"row\" class=\"rv-table__stub\" data-rv-label=\"Total\"></th><td"), "{foot}");
    let head = &b[b.find("<thead").unwrap()..b.find("</thead>").unwrap()];
    let last_head = &head[head.rfind("<tr>").unwrap()..];
    assert_eq!(
        foot.matches("<td").count() + foot.matches("<th").count(),
        last_head.matches("<th").count(),
        "{foot}\n{last_head}"
    );
    // The phone's rule puts that label above the inner stub's, and keeps the stub in view.
    assert!(
        r.html
            .contains("tfoot tr,.rv-table__total tr) th.rv-table__stub[data-rv-label]::before")
    );
    // One stub has nothing to fold: its cell is a stub, with no outer.
    let one = render(&format!(
        "```table\ntitle: Accuracy\n{LONG}pivot: {{rows: [m], columns: [s], value: v, aggregate: mean, totals: rows}}\n```\n"
    ));
    let b = body(&one);
    let foot = &b[b.find("<tfoot>").unwrap()..b.find("</tfoot>").unwrap()];
    assert!(
        foot.starts_with("<tfoot><tr><th scope=\"row\" class=\"rv-table__stub\">Total</th><td"),
        "{foot}"
    );
    assert!(!foot.contains("rv-table__outer"));
}

#[test]
fn a_pivots_total_row_shows_the_sign_of_the_cells_above_it() {
    let pivot = render(&format!(
        "```table\ntitle: Accuracy\n{LONG}pivot: {{rows: [m, d], columns: [s, k], value: v, aggregate: mean, totals: both, subtotals: true}}\ncolumns:\n  - {{key: v, decimals: 2, sign: always}}\n```\n"
    ));
    let b = body(&pivot);
    let foot = &b[b.find("<tfoot>").unwrap()..];
    let foot = &foot[..foot.find("</tfoot>").unwrap()];
    // Every number of the row is positive and prints its sign, the total column's too.
    assert_eq!(foot.matches("<td class=\"num\">+0.").count(), 5, "{foot}");
    assert_eq!(foot.matches("<td class=\"num\">0.").count(), 0, "{foot}");
}

#[test]
fn a_tables_own_total_row_shows_the_sign_of_the_sums_it_adds() {
    // A sum that is positive and one that is not.
    let plain = render(
        "```table\ntitle: Net\ndata:\n  inline:\n    - {n: a, up: 1, down: -3}\n    - {n: b, up: 2, down: 1}\ncolumns:\n  - {key: n}\n  - {key: up, sign: always}\n  - {key: down, sign: always}\ntotal: [up, down]\n```\n",
    );
    let b = body(&plain);
    let foot = &b[b.find("<tfoot>").unwrap()..b.find("</tfoot>").unwrap()];
    assert!(foot.contains(">+3<") && foot.contains(">−2<"), "{foot}");
}

#[test]
fn only_a_max_rows_the_author_wrote_warns_that_sections_and_subtotals_do_not_fold() {
    let rows: String = (0..25)
        .map(|n| format!("    - {{region: R{}, name: N{n}, y: a, v: {n}}}\n", n % 3))
        .collect();
    let table = |extra: &str| {
        render(&format!(
            "```table\ntitle: Many\ndata:\n  inline:\n{rows}sections: region\n{extra}```\n"
        ))
    };
    // 25 rows in sections and no `max_rows` of the author's: nothing to warn about.
    assert!(!codes(&table("")).contains(&"table.sections-fold"));
    // A `max_rows` the author wrote, whatever its number, is one the table does not keep.
    assert!(codes(&table("max_rows: 10\n")).contains(&"table.sections-fold"));
    assert!(codes(&table("max_rows: 20\n")).contains(&"table.sections-fold"));
    // And the same for a pivot's subtotals, whose rows are banded too.
    let pivot = |extra: &str| {
        render(&format!(
            "```table\ntitle: Many\ndata:\n  inline:\n{rows}pivot: {{rows: [region, name], columns: [y], value: v, aggregate: sum, subtotals: true}}\n{extra}```\n"
        ))
    };
    assert!(!codes(&pivot("")).contains(&"table.sections-fold"));
    assert!(codes(&pivot("max_rows: 10\n")).contains(&"table.sections-fold"));
}

/// The markup of the first row whose cells hold `text`, from its `<tr` to its `</tr>`.
fn row_of<'a>(body: &'a str, text: &str) -> &'a str {
    let at = body
        .find(text)
        .unwrap_or_else(|| panic!("{text} is in the table"));
    let start = body[..at].rfind("<tr").unwrap();
    &body[start..at + body[at..].find("</tr>").unwrap()]
}

#[test]
fn a_band_of_several_rows_reads_as_one_block() {
    let r = render(&format!(
        "```table\ntitle: Zones\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts, heat: true, heat_style: bar}}\nhighlight:\n  - {{where: {{zone: [top, mid]}}, emphasis: background, label: in the top two}}\n```\n"
    ));
    let css = &r.html;
    // A band fills its cells to their edges, in the heading and the body, behind a bar too: no
    // strip of the page is left at the foot of a banded cell.
    assert!(
        !css.contains("calc(100% - 2px)"),
        "a band stops short of its cell"
    );
    assert!(
        !css.contains("calc(100% - 6px)"),
        "a band stops short of its heading"
    );
    assert!(css.contains(
        "background-size:100% 100%,100% 100%;background-size:100% min(100%,1.2lh),100% 100%}"
    ));
    // Between two rows of one band the rule takes the band's colour, for each of the four tints,
    // so the band is one block; the rule after its last row is the table's own.
    assert!(css.contains("tr.rv-table__hl-row:not(.rv-table__hs1,.rv-table__hs2,.rv-table__hs3):has(+tr.rv-table__hl-row:not(.rv-table__hs1,.rv-table__hs2,.rv-table__hs3))>*{border-bottom-color:var(--rv-hl)}"));
    for n in 1..=3 {
        assert!(css.contains(&format!(
            "tr.rv-table__hl-row.rv-table__hs{n}:has(+tr.rv-table__hl-row.rv-table__hs{n})>*{{border-bottom-color:var(--rv-hl)}}"
        )));
    }
    assert_eq!(
        body(&r).matches("<tr class=\"rv-table__hl-row\">").count(),
        2
    );
}

#[test]
fn an_icon_in_a_column_of_bars_stands_after_the_figure_and_never_on_the_bar() {
    let r = render(&format!(
        "```table\ntitle: Bars\n{LEAGUE}columns:\n  - {{key: team, stub: true}}\n  - {{key: pts, heat: true, heat_style: bar, arrows: true}}\n  - {{key: gd, arrows: true}}\nmark:\n  - {{where: {{team: Brno}}, icon: warning, emphasis: [], label: points deducted}}\n```\n"
    ));
    let b = body(&r);
    let brno = row_of(b, ">Brno<");
    let bar = &brno[brno.find("rv-heat--bar").unwrap()..];
    let bar = &bar[..bar.find("</td>").unwrap()];
    // The figure comes first and the arrow and the mark's icon after it, as one note mark; the
    // bar is drawn in the content box, so nothing of the note lies on it.
    let figure = bar
        .find(">40<span class=\"rv-table__note\">")
        .unwrap_or_else(|| panic!("{bar}"));
    assert!(!bar[..figure].contains("<svg"), "{bar}");
    assert_eq!(bar.matches("<svg").count(), 2, "{bar}");
    assert!(bar.contains("rv-table__icon--mark"), "{bar}");
    // A column without bars keeps its icon before the figure, as an arrow always stood.
    let plain = &brno[brno.rfind("<td").unwrap()..];
    assert!(
        plain.starts_with("<td class=\"num rv-table__mark\""),
        "{plain}"
    );
    assert!(
        plain.contains("</svg>") && !plain.contains("rv-table__note"),
        "{plain}"
    );
    // The note takes no room in the line, so the figure keeps its place and its column its width.
    assert!(
        r.html
            .contains(".rv-table--dense .rv-table__note{display:inline-block;inline-size:0;")
    );
    // It hangs in the cell's end padding and the next cell's start; a column of bars that ends
    // the table has no next cell, so it keeps room for the most icons one note holds.
    assert!(!b.contains("rv-table--note-end"), "{b}");
    let last = render(&format!(
        "```table\ntitle: Bars\n{LEAGUE}columns:\n  - {{key: team, stub: true}}\n  - {{key: gd, arrows: true}}\n  - {{key: pts, heat: true, heat_style: bar, arrows: true}}\nmark:\n  - {{where: {{team: Brno}}, columns: [pts], icon: warning, emphasis: [], label: points deducted}}\n```\n"
    ));
    let wrapper = &body(&last)[..body(&last).find("<table").unwrap()];
    assert!(
        wrapper.contains(" rv-table--note-end") && wrapper.contains(" style=\"--rv-notes:2\""),
        "{wrapper}"
    );
    assert!(last.html.contains(".rv-table--compact.rv-table--note-end :is(th,td):last-child{padding-inline-end:calc(.06em + .74em * var(--rv-notes,1))}"));
}

#[test]
fn emphasis_starts_with_weight_and_takes_a_background_only_where_weight_cannot_carry_it() {
    let chip = |class: &str| {
        format!("<span class=\"rv-table__chip {class}\" aria-hidden=\"true\">Ab</span>")
    };
    // A lone mark and a lone band are bold, with no tint, and so are their keys.
    let lone = render(&format!(
        "```table\ntitle: Lone\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts}}\nmark:\n  - {{best: min, scale: column, columns: [pts], label: fewest}}\nhighlight:\n  - {{where: {{zone: top}}, label: champions}}\n```\n"
    ));
    let b = body(&lone);
    assert!(
        b.contains("<td class=\"num rv-table__mark rv-table__em--bold\""),
        "{b}"
    );
    assert!(
        row_of(b, ">Ajax<").starts_with("<tr class=\"rv-table__em--bold\">"),
        "{b}"
    );
    assert!(
        !b.contains("em--background") && !b.contains("rv-table__hl"),
        "{b}"
    );
    assert_eq!(b.matches(&chip("rv-table__em--bold")).count(), 2, "{b}");
    // Two labels in bold could not be told apart, so each takes a tint of its own and keeps the
    // regular weight; marks with different icons are told apart by them and stay bold.
    let two = render(&format!(
        "```table\ntitle: Two\n{LEAGUE}columns:\n  - {{key: team}}\n  - {{key: pts}}\n  - {{key: gd}}\nhighlight:\n  - {{where: {{zone: top}}, label: champions}}\n  - {{where: {{zone: bottom}}, label: relegated}}\nmark:\n  - {{best: max, scale: column, columns: [gd], label: best difference}}\n  - {{best: min, scale: column, columns: [gd], label: worst difference}}\n  - {{where: {{team: Brno}}, columns: [pts], icon: flag, label: watch}}\n  - {{where: {{team: Brno}}, columns: [gd], icon: star, label: star}}\n```\n"
    ));
    let b = body(&two);
    assert!(
        row_of(b, ">Ajax<").starts_with("<tr class=\"rv-table__hl-row\">"),
        "{b}"
    );
    assert!(
        row_of(b, ">Cork<").starts_with("<tr class=\"rv-table__hl-row rv-table__hs1\">"),
        "{b}"
    );
    assert!(!b.contains("<tr class=\"rv-table__em--bold"), "{b}");
    assert!(
        b.contains("<td class=\"num rv-table__mark rv-table__em--background\""),
        "{b}"
    );
    assert!(
        b.contains("<td class=\"num rv-table__mark rv-table__em--background rv-table__ms1\""),
        "{b}"
    );
    assert!(
        row_of(b, ">Brno<")
            .matches("rv-table__mark rv-table__em--bold\"")
            .count()
            == 2,
        "{b}"
    );
    // A mark in a bold band cannot be set apart by weight, so it takes its tint.
    let inside = render(&format!(
        "```table\ntitle: Inside\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts}}\nmark:\n  - {{best: max, scale: column, columns: [pts], label: most}}\nhighlight:\n  - {{where: {{zone: top}}, label: champions}}\n```\n"
    ));
    let ajax = row_of(body(&inside), ">Ajax<");
    assert!(
        ajax.starts_with("<tr class=\"rv-table__em--bold\">"),
        "{ajax}"
    );
    assert!(
        ajax.contains("<td class=\"num rv-table__mark rv-table__em--background\""),
        "{ajax}"
    );
    // What the author writes stands: the stronger form on one band, bold on two labels.
    let written = render(&format!(
        "```table\ntitle: Written\n{SCORES}columns:\n  - {{key: team}}\n  - {{key: pts}}\nhighlight:\n  - {{where: {{zone: top}}, emphasis: background, label: champions}}\n  - {{where: {{zone: mid}}, emphasis: bold, label: middle}}\n  - {{where: {{zone: bottom}}, emphasis: bold, label: relegated}}\n```\n"
    ));
    let b = body(&written);
    assert!(
        row_of(b, ">Ajax<").starts_with("<tr class=\"rv-table__hl-row\">"),
        "{b}"
    );
    assert!(
        row_of(b, ">Brno<").starts_with("<tr class=\"rv-table__em--bold\">"),
        "{b}"
    );
    assert!(
        row_of(b, ">Cork<").starts_with("<tr class=\"rv-table__em--bold\">"),
        "{b}"
    );
}
