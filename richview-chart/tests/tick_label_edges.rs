//! Tick labels under the plot at the figure's right edge: a label whose tick stands on the edge
//! leans inward and keeps 4 px off it, since a label flush on the edge reads as cut off (chart
//! design, 28 Nov 2026), and it is measured in the face that draws it, so a style whose numeric
//! face is wider than its data face gets the same room.

use richview_chart::block::ChartBlock;
use richview_chart::geometry::{Geometry, Item, Role, Text};
use richview_chart::layout::{ChartTheme, Options, layout};
use serde_json::{Value, json};

/// The room a tick label keeps from the figure's right edge.
const EDGE: f64 = 4.0;

/// The figure widths of a report column on a desktop and on a phone, and the page widths the
/// docs are captured at.
const WIDTHS: [f64; 5] = [1280.0, 672.0, 390.0, 358.0, 320.0];

/// The default style, whose ticks share the data face, and a style whose numeric face is wider
/// than its data face.
fn themes() -> [(&'static str, ChartTheme); 2] {
    [
        ("one face", ChartTheme::default()),
        (
            "a wider numeric face",
            ChartTheme {
                data_font: "Geist, sans-serif".into(),
                figures_font: Some("Space Mono, monospace".into()),
                ..ChartTheme::default()
            },
        ),
    ]
}

fn draw(theme: &ChartTheme, spec: &Value, rows: &[Value], width: f64) -> Geometry {
    let block = ChartBlock::from_value(spec).expect("a chart block");
    layout(
        &block,
        rows,
        theme,
        &Options {
            width,
            ..Options::default()
        },
    )
}

/// The tick labels under the first panel's plot.
fn tick_labels(g: &Geometry) -> Vec<&Text> {
    let panel = &g.panels[0];
    panel
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text(t) if t.role == Role::AxisLabel && t.bounds.y >= panel.plot.bottom() => Some(t),
            _ => None,
        })
        .collect()
}

/// Every tick label under the plot stands inside the figure and `EDGE` off its right edge.
/// Returns the right end of the label that reaches furthest.
fn keeps_off_the_edge(g: &Geometry, width: f64, what: &str) -> f64 {
    let labels = tick_labels(g);
    assert!(!labels.is_empty(), "{what}: the axis prints tick labels");
    for label in &labels {
        assert!(
            label.bounds.x >= -1e-6 && label.bounds.right() <= width - EDGE + 1e-6,
            "{what}: '{}' spans {:.2} to {:.2} of a {width} px figure",
            label.text,
            label.bounds.x,
            label.bounds.right()
        );
    }
    labels
        .iter()
        .map(|l| l.bounds.right())
        .fold(f64::NEG_INFINITY, f64::max)
}

/// Monthly values from November to July: the calendar ticks include the last month, so its
/// label's tick stands on the plot's right edge.
fn snowpack() -> (Value, Vec<Value>) {
    let spec = json!({
        "type": "area", "title": "The snowpack peaked a month early and was gone by June",
        "encoding": {"x": "month", "y": "mm", "color": "season"},
        "axes": {"y": {"label": "Snow water equivalent", "unit": "mm"}},
    });
    let months = [
        "2024-11", "2024-12", "2025-01", "2025-02", "2025-03", "2025-04", "2025-05", "2025-06", "2025-07",
    ];
    let median = [40, 130, 240, 340, 420, 450, 330, 140, 10];
    let winter = [55, 170, 290, 380, 400, 310, 120, 0, 0];
    let rows = months
        .iter()
        .zip(median)
        .map(|(month, mm)| json!({"month": month, "season": "Median", "mm": mm}))
        .chain(
            months
                .iter()
                .zip(winter)
                .map(|(month, mm)| json!({"month": month, "season": "This winter", "mm": mm})),
        )
        .collect();
    (spec, rows)
}

#[test]
fn the_last_calendar_tick_label_leans_in_and_keeps_off_the_figures_edge() {
    let (spec, rows) = snowpack();
    for (name, theme) in themes() {
        for width in WIDTHS {
            let what = format!("area, {name}, {width} px");
            let g = draw(&theme, &spec, &rows, width);
            let furthest = keeps_off_the_edge(&g, width, &what);
            // The last month is labelled, and its label leans exactly as far as the rule asks:
            // the label is neither dropped nor pulled further off its tick than needed.
            let last = tick_labels(&g)
                .into_iter()
                .max_by(|a, b| a.bounds.right().total_cmp(&b.bounds.right()))
                .expect("a label");
            assert!(
                last.text.starts_with("Jul"),
                "{what}: the last label is '{}'",
                last.text
            );
            assert!(
                (furthest - (width - EDGE)).abs() < 0.5,
                "{what}: '{}' ends at {furthest:.2}",
                last.text
            );
        }
    }
}

#[test]
fn the_last_value_tick_label_of_horizontal_bars_keeps_off_the_figures_edge() {
    // The author's maximum ends the value axis on a labelled tick, at the plot's right edge.
    let spec = json!({
        "type": "bar", "title": "Gate C kept passengers waiting twice the promised time",
        "encoding": {"x": "gate", "y": "minutes"},
        "style": {"orientation": "horizontal"},
        "axes": {"y": {"label": "Wait", "unit": "min", "min": 0, "max": 40}},
    });
    let rows = vec![
        json!({"gate": "A", "minutes": 9}),
        json!({"gate": "B", "minutes": 15}),
        json!({"gate": "C", "minutes": 31}),
        json!({"gate": "D", "minutes": 12}),
    ];
    for (name, theme) in themes() {
        for width in WIDTHS {
            let g = draw(&theme, &spec, &rows, width);
            keeps_off_the_edge(&g, width, &format!("horizontal bars, {name}, {width} px"));
        }
    }
}

#[test]
fn the_last_tick_label_of_a_band_chart_keeps_off_the_figures_edge() {
    let v: Value = serde_json::from_str(include_str!("fixtures/types/band.json")).unwrap();
    let rows = v["rows"].as_array().unwrap().clone();
    for (name, theme) in themes() {
        for width in WIDTHS {
            let g = draw(&theme, &v["spec"], &rows, width);
            keeps_off_the_edge(&g, width, &format!("band, {name}, {width} px"));
        }
    }
}
