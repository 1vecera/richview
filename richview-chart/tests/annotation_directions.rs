//! The author's annotations on the charts that do not share the upright cartesian painter:
//! horizontal bars, interval and box plots either way up, and bands. An anchor keeps the
//! upright chart's meaning (`x` a category or an x value, `y` a value) and marks the data it
//! names (FEA-CH-32); one that names nothing is reported, never dropped in silence.

use super::common;

use common::*;
use richview_chart::diag::Level;
use richview_chart::geometry::{Cmd, Geometry, Item, Role};
use serde_json::{Value, json};

/// Every straight annotation rule of the first panel as its fixed coordinate: `(true, x)` for a
/// vertical rule and `(false, y)` for a horizontal one. A rule may be broken round text, so
/// every stretch of it has to stand on the same line.
fn rules(g: &Geometry) -> Vec<(bool, f64)> {
    g.panels[0]
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Line {
                path,
                role: Role::Annotation,
                ..
            } => {
                let points: Vec<[f64; 2]> = path
                    .cmds
                    .iter()
                    .filter_map(|cmd| match cmd {
                        Cmd::M { p } | Cmd::L { p } => Some(*p),
                        _ => None,
                    })
                    .collect();
                let first = *points.first()?;
                if points.iter().all(|p| p[0] == first[0]) {
                    Some((true, first[0]))
                } else if points.iter().all(|p| p[1] == first[1]) {
                    Some((false, first[1]))
                } else {
                    None
                }
            }
            _ => None,
        })
        .collect()
}

/// The centres of the first panel's annotation rings.
fn rings(g: &Geometry) -> Vec<[f64; 2]> {
    g.panels[0]
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Point {
                center,
                role: Role::Annotation,
                ..
            } => Some(*center),
            _ => None,
        })
        .collect()
}

/// Whether the annotation text was drawn, or left out with a recorded reason.
fn printed_or_reported(g: &Geometry, text: &str) -> bool {
    let drawn = g.panels[0]
        .items
        .iter()
        .any(|item| matches!(item, Item::Text(t) if t.role == Role::Annotation && t.text == text));
    drawn || g.dropped.iter().any(|d| d.text == text)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn waits() -> (Value, Vec<Value>) {
    let spec = json!({
        "type": "bar", "title": "Gate C kept passengers waiting twice the promised time",
        "encoding": {"x": "gate", "y": "minutes"},
        "style": {"orientation": "horizontal"},
        "annotations": [
            {"kind": "line", "at": {"y": 15}, "text": "Promise"},
            {"kind": "point", "at": {"gate": "C", "minutes": 31}, "text": "Worst"},
        ],
    });
    let rows = vec![
        json!({"gate": "A", "minutes": 9}),
        json!({"gate": "B", "minutes": 15}),
        json!({"gate": "C", "minutes": 31}),
        json!({"gate": "D", "minutes": 12}),
    ];
    (spec, rows)
}

#[test]
fn a_value_rule_and_a_marked_bar_stand_on_horizontal_bars() {
    let (spec, rows) = waits();
    for width in WIDTHS.into_iter().chain([640.0]) {
        let g = draw_at(&spec, &rows, width);
        let obs = observations(&g);
        // A bar ends at its value, so the rule at 15 stands at the end of B's bar.
        assert_eq!(rules(&g).len(), 1, "{width}: one rule");
        let (vertical, x) = rules(&g)[0];
        assert!(
            vertical,
            "{width}: a value is a place across the page on horizontal bars"
        );
        assert!(
            close(x, obs[1].at[0]),
            "{width}: rule at {x}, B ends at {}",
            obs[1].at[0]
        );
        // The ring marks the end of C's bar, at the middle of its thickness.
        assert_eq!(rings(&g).len(), 1, "{width}: one ring");
        let ring = rings(&g)[0];
        assert!(
            close(ring[0], obs[2].at[0]) && close(ring[1], obs[2].at[1]),
            "{width}: ring at {ring:?}, C ends at {:?}",
            obs[2].at
        );
        for text in ["Promise", "Worst"] {
            assert!(printed_or_reported(&g, text), "{width}: '{text}' is drawn or reported");
        }
        assert!(check(&g, "unresolved-annotation").is_none(), "{width}");
    }
    // With room to spare both texts are printed.
    let g = draw_at(&spec, &rows, 1440.0);
    assert!(
        g.dropped.iter().all(|d| d.kind.as_deref() != Some("annotation")),
        "{:?}",
        g.dropped
    );
}

#[test]
fn horizontal_bars_report_an_annotation_that_names_no_bar() {
    let (mut spec, rows) = waits();
    spec["annotations"] = json!([{"kind": "point", "at": {"x": "Z", "y": 10}, "text": "Nowhere"}]);
    let g = draw(&spec, &rows);
    let unresolved = check(&g, "unresolved-annotation").expect("the annotation is reported");
    assert_eq!(unresolved.level, Level::Warning);
    assert_eq!(unresolved.path.as_deref(), Some("chart.annotations[0]"));
    assert!(rings(&g).is_empty());
}

fn estimates(orientation: &str) -> (Value, Vec<Value>) {
    let spec = json!({
        "type": "interval", "title": "Inflation fell back inside the target range",
        "encoding": {"x": "year", "y": "cpi", "lower": "low", "upper": "high"},
        "style": {"orientation": orientation},
        "annotations": [
            {"kind": "line", "at": {"y": 2.9}, "text": "Target"},
            {"kind": "point", "at": {"x": "2023", "y": 4.1}, "text": "Peak"},
        ],
    });
    let rows = vec![
        json!({"year": "2023", "cpi": 4.1, "low": 3.2, "high": 5.3}),
        json!({"year": "2024", "cpi": 2.9, "low": 2.4, "high": 3.6}),
        json!({"year": "2025", "cpi": 2.5, "low": 1.8, "high": 3.1}),
    ];
    (spec, rows)
}

#[test]
fn an_interval_chart_draws_its_annotations_either_way_up() {
    for (orientation, value_axis) in [("vertical", 1), ("horizontal", 0)] {
        let (spec, rows) = estimates(orientation);
        for width in WIDTHS.into_iter().chain([640.0]) {
            let g = draw_at(&spec, &rows, width);
            let obs = observations(&g);
            // Each estimate's mark stands at its value, so the rule at 2.9 passes through 2024's.
            assert_eq!(rules(&g).len(), 1, "{orientation} {width}: one rule");
            let (vertical, at) = rules(&g)[0];
            assert_eq!(
                vertical,
                value_axis == 0,
                "{orientation} {width}: the rule crosses the value axis"
            );
            assert!(
                close(at, obs[1].at[value_axis]),
                "{orientation} {width}: rule at {at}, the 2024 estimate at {:?}",
                obs[1].at
            );
            assert_eq!(rings(&g).len(), 1, "{orientation} {width}: one ring");
            let ring = rings(&g)[0];
            assert!(
                close(ring[0], obs[0].at[0]) && close(ring[1], obs[0].at[1]),
                "{orientation} {width}: ring at {ring:?}, the 2023 estimate at {:?}",
                obs[0].at
            );
            for text in ["Target", "Peak"] {
                assert!(printed_or_reported(&g, text), "{orientation} {width}: '{text}'");
            }
        }
    }
}

#[test]
fn a_box_plot_draws_its_annotations_either_way_up() {
    // Group a holds 1 to 9 and an outlier of 30, which the box plot draws as its own point.
    let a = (1..=9).chain([30]).map(|v| json!({"k": "a", "v": v}));
    let b = (2..=6).map(|v| json!({"k": "b", "v": v}));
    let rows: Vec<Value> = a.chain(b).collect();
    for (orientation, value_axis) in [("vertical", 1), ("horizontal", 0)] {
        let spec = json!({
            "type": "boxplot", "title": "One response took three times the slowest of the rest",
            "encoding": {"x": "k", "y": "v"},
            "style": {"orientation": orientation},
            "annotations": [
                {"kind": "line", "at": {"v": 30}, "text": "Timeout"},
                {"kind": "point", "at": {"k": "a", "v": 30}, "text": "Retry storm"},
            ],
        });
        let g = draw(&spec, &rows);
        let outlier = g.panels[0]
            .items
            .iter()
            .find_map(|item| match item {
                Item::Point {
                    center,
                    role: Role::Mark,
                    ..
                } => Some(*center),
                _ => None,
            })
            .expect("the outlier's point");
        assert_eq!(rules(&g).len(), 1, "{orientation}: one rule");
        let (vertical, at) = rules(&g)[0];
        assert_eq!(
            vertical,
            value_axis == 0,
            "{orientation}: the rule crosses the value axis"
        );
        assert!(
            close(at, outlier[value_axis]),
            "{orientation}: rule at {at}, outlier at {outlier:?}"
        );
        assert_eq!(rings(&g).len(), 1, "{orientation}: one ring");
        let ring = rings(&g)[0];
        assert!(
            close(ring[0], outlier[0]) && close(ring[1], outlier[1]),
            "{orientation}: ring at {ring:?}, outlier at {outlier:?}"
        );
        for text in ["Timeout", "Retry storm"] {
            assert!(printed_or_reported(&g, text), "{orientation}: '{text}'");
        }
    }
}

#[test]
fn a_band_chart_draws_rules_and_shaded_ranges_on_its_own_axes() {
    let v: Value = serde_json::from_str(include_str!("fixtures/types/band.json")).unwrap();
    let rows = v["rows"].as_array().unwrap().clone();
    let mut spec = v["spec"].clone();
    // Row 0 has the mean 12.0 and row 9 is 10 March; rows 4 to 7 are 5 to 8 March.
    spec["annotations"] = json!([
        {"kind": "line", "at": {"x": "2025-03-10"}, "text": "Front arrives"},
        {"kind": "line", "at": {"mean": 12.0}, "text": "Normal"},
        {"kind": "band", "from": {"x": "2025-03-05"}, "to": {"x": "2025-03-08"}, "text": "Cold snap"},
    ]);
    for width in WIDTHS.into_iter().chain([640.0]) {
        let g = draw_at(&spec, &rows, width);
        let obs = observations(&g);
        let drawn = rules(&g);
        assert!(
            drawn.iter().any(|(vertical, x)| *vertical && close(*x, obs[9].x)),
            "{width}: the dated rule stands on 10 March at {}: {drawn:?}",
            obs[9].x
        );
        assert!(
            drawn.iter().any(|(vertical, y)| !*vertical && close(*y, obs[0].at[1])),
            "{width}: the value rule passes through the first mean at {}: {drawn:?}",
            obs[0].at[1]
        );
        let shaded = g.panels[0]
            .items
            .iter()
            .find_map(|item| match item {
                Item::Rect {
                    rect,
                    role: Role::Annotation,
                    ..
                } => Some(*rect),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{width}: the shaded range is drawn"));
        assert!(
            close(shaded.x, obs[4].x) && close(shaded.right(), obs[7].x),
            "{width}: shaded {shaded:?}, 5 March at {} and 8 March at {}",
            obs[4].x,
            obs[7].x
        );
        for text in ["Front arrives", "Normal", "Cold snap"] {
            assert!(printed_or_reported(&g, text), "{width}: '{text}'");
        }
        assert!(check(&g, "unresolved-annotation").is_none(), "{width}");
    }
}

#[test]
fn an_ecdf_chart_draws_a_rule_at_a_value_and_at_a_share() {
    let spec = json!({
        "type": "ecdf", "title": "Four in five trips end within 15 minutes",
        "encoding": {"x": "minutes"},
        "annotations": [
            {"kind": "line", "at": {"x": 15}, "text": "15 minutes"},
            {"kind": "line", "at": {"y": 0.8}, "text": "Four in five"},
        ],
    });
    // Ten trips: the eighth is 15 minutes long, where the share at or below reaches 0.8.
    let rows: Vec<Value> = [4, 6, 8, 9, 11, 12, 13, 15, 22, 31]
        .iter()
        .map(|minutes| json!({"minutes": minutes}))
        .collect();
    for width in WIDTHS.into_iter().chain([640.0]) {
        let g = draw_at(&spec, &rows, width);
        let obs = observations(&g);
        let drawn = rules(&g);
        assert!(
            drawn.iter().any(|(vertical, x)| *vertical && close(*x, obs[7].x)),
            "{width}: the rule at 15 stands on the eighth value at {}: {drawn:?}",
            obs[7].x
        );
        assert!(
            drawn.iter().any(|(vertical, y)| !*vertical && close(*y, obs[7].at[1])),
            "{width}: the rule at 0.8 passes through the eighth step at {}: {drawn:?}",
            obs[7].at[1]
        );
        for text in ["15 minutes", "Four in five"] {
            assert!(printed_or_reported(&g, text), "{width}: '{text}'");
        }
        assert!(check(&g, "unresolved-annotation").is_none(), "{width}");
    }
}

#[test]
fn a_price_chart_marks_an_event_on_its_period_and_a_price() {
    let rows = vec![
        json!({"day": "Mon", "open": 10.0, "high": 11.0, "low": 9.5, "close": 10.5}),
        json!({"day": "Tue", "open": 10.5, "high": 10.8, "low": 8.0, "close": 8.4}),
        json!({"day": "Wed", "open": 8.4, "high": 9.2, "low": 8.1, "close": 9.0}),
        json!({"day": "Thu", "open": 9.0, "high": 9.6, "low": 8.8, "close": 9.4}),
    ];
    for kind in ["candlestick", "ohlc"] {
        let spec = json!({
            "type": kind, "title": "Shares fell on the profit warning", "digits": 3,
            "encoding": {"x": "day", "open": "open", "high": "high", "low": "low", "close": "close"},
            "annotations": [
                {"kind": "line", "at": {"x": "Tue"}, "text": "Profit warning"},
                {"kind": "line", "at": {"y": 10.8}, "text": "Tuesday's high"},
            ],
        });
        for width in WIDTHS.into_iter().chain([640.0]) {
            let g = draw_at(&spec, &rows, width);
            let obs = observations(&g);
            let drawn = rules(&g);
            // A period's observation stands at the top of its wick, in the middle of its mark.
            assert!(
                drawn.iter().any(|(vertical, x)| *vertical && close(*x, obs[1].x)),
                "{kind} {width}: the dated rule stands on Tuesday at {}: {drawn:?}",
                obs[1].x
            );
            assert!(
                drawn.iter().any(|(vertical, y)| !*vertical && close(*y, obs[1].at[1])),
                "{kind} {width}: the price rule passes Tuesday's high at {}: {drawn:?}",
                obs[1].at[1]
            );
            for text in ["Profit warning", "Tuesday's high"] {
                assert!(printed_or_reported(&g, text), "{kind} {width}: '{text}'");
            }
            assert!(check(&g, "unresolved-annotation").is_none(), "{kind} {width}");
        }
        // A period the rows do not hold is reported, never dropped in silence.
        let mut spec = spec;
        spec["annotations"] = json!([{"kind": "line", "at": {"x": "Sun"}, "text": "Closed"}]);
        let g = draw(&spec, &rows);
        assert!(
            check(&g, "unresolved-annotation").is_some(),
            "{kind}: Sunday is not a period"
        );
    }
}

#[test]
fn a_waterfall_marks_a_level_and_the_end_of_a_step() {
    let rows = vec![
        json!({"step": "January", "amount": 2000, "kind": "start"}),
        json!({"step": "Referrals", "amount": 900}),
        json!({"step": "Unsubscribed", "amount": -300}),
        json!({"step": "December", "amount": 2600, "kind": "total"}),
    ];
    for automatic in [false, true] {
        let spec = json!({
            "type": "waterfall", "title": "Referrals more than made up for every reader lost",
            "encoding": {"x": "step", "y": "amount", "measure": "kind"},
            "auto_annotations": automatic,
            "annotations": [
                {"kind": "line", "at": {"y": 2000}, "text": "January's level"},
                {"kind": "point", "at": {"x": "Referrals", "y": 2900}, "text": "Peak"},
            ],
        });
        for width in WIDTHS.into_iter().chain([640.0]) {
            let g = draw_at(&spec, &rows, width);
            let obs = observations(&g);
            // A step's observation stands at the level it ends on, so the rule at 2,000 passes the
            // end of January's bar whichever way the chart lies at this width.
            assert_eq!(rules(&g).len(), 1, "{automatic} {width}: one rule");
            let (vertical, at) = rules(&g)[0];
            let value_axis = usize::from(!vertical);
            assert!(
                close(at, obs[0].at[value_axis]),
                "{automatic} {width}: rule at {at}, January ends at {:?}",
                obs[0].at
            );
            assert_eq!(rings(&g).len(), 1, "{automatic} {width}: one ring");
            let ring = rings(&g)[0];
            assert!(
                close(ring[0], obs[1].at[0]) && close(ring[1], obs[1].at[1]),
                "{automatic} {width}: ring at {ring:?}, Referrals ends at {:?}",
                obs[1].at
            );
            for text in ["January's level", "Peak"] {
                assert!(printed_or_reported(&g, text), "{automatic} {width}: '{text}'");
            }
            assert!(check(&g, "unresolved-annotation").is_none(), "{automatic} {width}");
        }
    }
}

#[test]
fn a_pareto_chart_marks_a_bar_and_the_end_of_another() {
    let rows = vec![
        json!({"cause": "Passwords", "tickets": 410}),
        json!({"cause": "Printers", "tickets": 260}),
        json!({"cause": "VPN", "tickets": 190}),
        json!({"cause": "Email", "tickets": 110}),
        json!({"cause": "Other", "tickets": 90}),
    ];
    let spec = json!({
        "type": "pareto", "title": "Three causes explain four in five tickets",
        "encoding": {"x": "cause", "y": "tickets"},
        "auto_annotations": false,
        "annotations": [
            {"kind": "line", "at": {"x": "VPN"}, "text": "81% so far"},
            {"kind": "point", "at": {"cause": "Printers", "tickets": 260}, "text": "Second"},
        ],
    });
    for width in WIDTHS.into_iter().chain([640.0]) {
        let g = draw_at(&spec, &rows, width);
        let obs = observations(&g);
        // A bar's observation stands at its end, in the middle of its thickness: the rule on the
        // third bar runs along its middle, whichever way the chart lies at this width.
        assert_eq!(rules(&g).len(), 1, "{width}: one rule");
        let (vertical, at) = rules(&g)[0];
        let category_axis = usize::from(vertical);
        assert!(
            close(at, obs[2].at[1 - category_axis]),
            "{width}: rule at {at}, the third bar at {:?}",
            obs[2].at
        );
        assert_eq!(rings(&g).len(), 1, "{width}: one ring");
        let ring = rings(&g)[0];
        assert!(
            close(ring[0], obs[1].at[0]) && close(ring[1], obs[1].at[1]),
            "{width}: ring at {ring:?}, the second bar ends at {:?}",
            obs[1].at
        );
        for text in ["81% so far", "Second"] {
            assert!(printed_or_reported(&g, text), "{width}: '{text}'");
        }
        assert!(check(&g, "unresolved-annotation").is_none(), "{width}");
    }
    // A bar the rows do not hold is reported.
    let mut spec = spec;
    spec["annotations"] = json!([{"kind": "line", "at": {"x": "Fax"}, "text": "None"}]);
    assert!(check(&draw(&spec, &rows), "unresolved-annotation").is_some());
}
