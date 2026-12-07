//! Packed bubbles: circles whose area is the value, packed without overlap, names inside the
//! circles that fit, and the contract every type shares (FEA-CH-75).

use super::common;

use common::*;
use richview_chart::Level;
use richview_chart::block::ChartBlock;
use richview_chart::geometry::{Geometry, Item, Role};
use richview_chart::layout::{ChartTheme, Options, layout};
use serde_json::{Value, json};

fn fixture() -> (Value, Vec<Value>) {
    let v: Value = serde_json::from_str(include_str!("fixtures/types/packed-bubble.json")).unwrap();
    (v["spec"].clone(), v["rows"].as_array().unwrap().clone())
}

fn spec() -> Value {
    json!({"type":"packed-bubble","title":"T","encoding":{"label":"n","y":"v"}})
}

fn parts(vs: &[f64]) -> Vec<Value> {
    vs.iter()
        .enumerate()
        .map(|(i, v)| json!({"n": format!("P{i}"), "v": v}))
        .collect()
}

/// The circles as (centre, radius, observation index).
fn circles(g: &Geometry) -> Vec<([f64; 2], f64, usize)> {
    g.panels
        .iter()
        .flat_map(|p| &p.items)
        .filter_map(|i| match i {
            Item::Point {
                center,
                radius,
                role: Role::Mark,
                obs: Some(o),
                ..
            } => Some((*center, *radius, *o)),
            _ => None,
        })
        .collect()
}

fn labels(g: &Geometry) -> Vec<&richview_chart::geometry::Text> {
    g.panels
        .iter()
        .flat_map(|p| &p.items)
        .filter_map(|i| match i {
            Item::Text(t) if t.role == Role::Label => Some(t),
            _ => None,
        })
        .collect()
}

/// Whether `t` stands outside every circle: a name beside its bubble.
fn outside_every_circle(g: &Geometry, t: &richview_chart::geometry::Text) -> bool {
    let middle = t.bounds.center();
    circles(g)
        .iter()
        .all(|(c, r, _)| (middle[0] - c[0]).hypot(middle[1] - c[1]) >= *r)
}

/// The lines written inside the circle at `centre`, from the top down.
fn lines_in(g: &Geometry, centre: [f64; 2], radius: f64) -> Vec<&richview_chart::geometry::Text> {
    let mut lines: Vec<_> = labels(g)
        .into_iter()
        .filter(|t| {
            let middle = t.bounds.center();
            (middle[0] - centre[0]).hypot(middle[1] - centre[1]) < radius
        })
        .collect();
    lines.sort_by(|a, b| a.y.total_cmp(&b.y));
    lines
}

/// The names written inside the circles, a name on two lines joined by a space.
fn names(g: &Geometry) -> Vec<String> {
    circles(g)
        .iter()
        .map(|(centre, radius, _)| lines_in(g, *centre, *radius))
        .filter(|lines| !lines.is_empty())
        .map(|lines| lines.iter().map(|t| t.text.as_str()).collect::<Vec<_>>().join(" "))
        .collect()
}

#[test]
fn the_golden_chart_meets_the_shared_contract() {
    let (spec, rows) = fixture();
    contract(&spec, &rows);
    gallery("packed-bubble", &spec, &rows);
}

#[test]
fn area_is_proportional_to_the_value_and_circles_never_overlap() {
    let (spec, rows) = fixture();
    for width in WIDTHS {
        let g = draw_at(&spec, &rows, width);
        let cs = circles(&g);
        assert_eq!(cs.len(), rows.len());
        let panel = &g.panels[0];
        let k: Vec<f64> = cs
            .iter()
            .map(|(_, r, o)| {
                let row = panel.observations[*o].row.unwrap();
                r * r / rows[row]["spend"].as_f64().unwrap()
            })
            .collect();
        for v in &k {
            // A derived radius keeps six significant digits.
            assert!((v - k[0]).abs() < k[0] * 1e-4, "{k:?}");
        }
        for (i, a) in cs.iter().enumerate() {
            for b in &cs[i + 1..] {
                let d = (a.0[0] - b.0[0]).hypot(a.0[1] - b.0[1]);
                assert!(d >= a.1 + b.1 - 1e-6, "{width}: circles overlap");
            }
        }
    }
}

#[test]
fn a_name_is_written_inside_its_circle_or_clear_of_every_circle_or_reported() {
    let (spec, rows) = fixture();
    for width in WIDTHS {
        let g = draw_at(&spec, &rows, width);
        let drawn = labels(&g);
        for t in &drawn {
            let b = t.bounds;
            let inside = circles(&g).iter().any(|(c, r, _)| {
                b.inside(
                    &richview_chart::geometry::Rect::new(c[0] - r, c[1] - r, 2.0 * r, 2.0 * r),
                    0.5,
                )
            });
            // A name that does not fit its bubble stands beside it, over no circle.
            let crosses = circles(&g).iter().any(|(c, r, _)| {
                let near = [c[0].clamp(b.x, b.right()), c[1].clamp(b.y, b.bottom())];
                (near[0] - c[0]).hypot(near[1] - c[1]) < r - 0.5
            });
            assert!(inside || !crosses, "{width}: '{}' lies half over a circle", t.text);
        }
        let written = names(&g);
        for name in &written {
            assert!(
                rows.iter().any(|r| r["item"] == name.as_str()),
                "{width}: '{name}' is a part's whole name"
            );
        }
        // A name that stands beside its bubble is written too, outside every circle.
        let beside = drawn.iter().filter(|t| outside_every_circle(&g, t)).count();
        assert_eq!(
            written.len() + beside + g.dropped.iter().filter(|d| d.kind.as_deref() == Some("bubble")).count(),
            rows.len(),
            "{width}: every name is drawn or reported"
        );
        if !g.dropped.is_empty() {
            assert!(check(&g, "label-dropped").is_some());
        }
    }
    let wide = draw_at(&spec, &rows, 1440.0);
    assert!(labels(&wide).iter().any(|t| t.text == "Cloud hosting"));
    let narrow = draw_at(&spec, &rows, 320.0);
    assert!(names(&narrow).len() < names(&wide).len());
}

/// A name too long for one line inside its circle stands on two when both fit, as a category
/// name does on its axis (FEA-CH-26): a phone left the example's largest part unnamed.
#[test]
fn a_name_too_long_for_one_line_takes_two_inside_its_circle() {
    let (spec, rows) = fixture();
    for width in [320.0, 390.0] {
        let g = draw_at(&spec, &rows, width);
        let all = circles(&g);
        let (centre, radius, _) = *all.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        let lines = lines_in(&g, centre, radius);
        let texts: Vec<&str> = lines.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(
            texts,
            ["Cloud", "hosting"],
            "{width}: the largest part's name on two lines"
        );
        assert!(
            !g.dropped.iter().any(|d| d.text == "Cloud hosting"),
            "{width}: a drawn name is not reported"
        );
        for t in &lines {
            // The corner of the line's box farthest from the circle's middle is inside the circle.
            let b = t.bounds;
            let across = (b.x - centre[0]).abs().max((b.right() - centre[0]).abs());
            let along = (b.y - centre[1]).abs().max((b.bottom() - centre[1]).abs());
            assert!(
                across.hypot(along) <= radius,
                "{width}: '{}' leaves its circle of {radius} px",
                t.text
            );
            let off = (b.center()[0] - centre[0]).abs();
            assert!(off < 0.01, "{width}: '{}' is {off} px off the middle", t.text);
        }
        assert!(
            lines[0].bounds.bottom() <= lines[1].bounds.y + 0.01,
            "{width}: the lines do not overlap"
        );
    }
    // With room on one line the name stays whole.
    let wide = draw_at(&spec, &rows, 1440.0);
    assert!(labels(&wide).iter().any(|t| t.text == "Cloud hosting"));
}

#[test]
fn groups_get_colours_and_a_legend_and_a_hidden_group_leaves() {
    let (spec, rows) = fixture();
    let g = draw(&spec, &rows);
    assert_eq!(g.series.len(), 5);
    assert!(g.legend.is_some());
    let block = ChartBlock::from_value(&spec).unwrap();
    let hidden = layout(
        &block,
        &rows,
        &ChartTheme::default(),
        &Options {
            width: 640.0,
            hidden: vec!["Operations".into()],
            ..Options::default()
        },
    );
    assert_eq!(circles(&hidden).len(), rows.len() - 4);
    assert!(hidden.failure.is_none());
}

#[test]
fn readouts_name_the_part_its_group_its_value_and_a_derived_share() {
    let (spec, rows) = fixture();
    let g = draw(&spec, &rows);
    let o = observations(&g)
        .into_iter()
        .find(|o| o.readout.heading == "Cloud hosting")
        .unwrap();
    assert_eq!(line(o, "Area"), Some("Operations"));
    assert_eq!(line(o, "Spend (k EUR)"), Some("420"));
    let share = o.readout.lines.iter().find(|l| l.name == "Share").unwrap();
    assert!(share.derived && share.value.ends_with('%'));
}

#[test]
fn one_part_is_one_circle_and_equal_parts_are_equal_circles() {
    let g = draw(&spec(), &parts(&[5.0]));
    assert_eq!(circles(&g).len(), 1);
    contract(&spec(), &parts(&[5.0]));
    let g = draw(&spec(), &parts(&[3.0, 3.0, 3.0, 3.0, 3.0]));
    let cs = circles(&g);
    assert!(cs.iter().all(|c| (c.1 - cs[0].1).abs() < 1e-9));
}

#[test]
fn a_panel_over_the_bubble_limit_is_not_drawn_and_names_the_limit() {
    let vs: Vec<f64> = (0..201).map(|i| 1.0 + (i * 7 % 40) as f64).collect();
    let g = draw(&spec(), &parts(&vs));
    assert!(g.failure.is_some());
    let c = check(&g, "limit-exceeded").expect("limit-exceeded");
    assert_eq!(c.level, Level::Error);
    assert_eq!(c.details["count"], 201);
    assert_eq!(c.details["limit"], 200);
    assert_eq!(c.details["what"], "bubbles per panel");
    assert!(observations(&g).is_empty());
}

#[test]
fn a_panel_at_the_bubble_limit_draws_every_part() {
    let vs: Vec<f64> = (0..200).map(|i| 1.0 + (i * 7 % 40) as f64).collect();
    let rows = parts(&vs);
    let g = draw(&spec(), &rows);
    assert!(g.failure.is_none());
    assert!(check(&g, "limit-exceeded").is_none());
    assert_eq!(observations(&g).len(), 200);
    assert!(nonfinite(&g).is_none());
    contract(&spec(), &parts(&vs[..120]));
}

#[test]
fn zero_negative_and_missing_values_are_left_out_and_bad_text_fails() {
    let mut rows = parts(&[4.0, 2.0, 0.0, -3.0]);
    rows.push(json!({"n": "Gap", "v": null}));
    rows.push(json!({"v": 5.0}));
    let g = draw(&spec(), &rows);
    assert!(g.failure.is_none());
    assert_eq!(circles(&g).len(), 2);
    assert!(check(&g, "excluded-observations").is_some());
    rows.push(json!({"n": "Bad", "v": "lots"}));
    let g = draw(&spec(), &rows);
    assert!(g.failure.is_some());
    assert!(check(&g, "non-numeric").is_some());
    stays_visible(&spec(), &[]);
    stays_visible(&spec(), &parts(&[0.0, -1.0]));
}

#[test]
fn a_missing_channel_fails_with_a_source_error() {
    let s = json!({"type":"packed-bubble","title":"T","encoding":{"label":"n"}});
    let g = draw(&s, &parts(&[1.0, 2.0]));
    assert!(g.failure.is_some());
    assert!(check(&g, "source-error").is_some());
}

#[test]
fn extreme_ranges_stay_finite_and_tiny_parts_are_reported() {
    let g = draw(&spec(), &parts(&[1e300, 1e-300, 5e299]));
    assert!(nonfinite(&g).is_none());
    assert_eq!(circles(&g).len(), 2);
    assert_eq!(observations(&g).len(), 3);
    assert!(g.note.as_deref().unwrap_or_default().contains("too small"));
    let g = draw(&spec(), &parts(&[1e-300, 3e-300]));
    assert!(nonfinite(&g).is_none());
    let g = draw(&spec(), &parts(&[1.0, 1e6, 3.0, 40.0]));
    assert!(nonfinite(&g).is_none());
}

#[test]
fn an_omitted_part_uses_a_packed_edge_with_room_for_its_selection_ring() {
    let rows = parts(&[1e6, 1.0]);
    for width in WIDTHS {
        let g = draw_at(&spec(), &rows, width);
        let panel = &g.panels[0];
        let (center, radius, _) = circles(&g)[0];
        let omitted = &panel.observations[1];
        assert_eq!(omitted.radius, 0.0);
        let [x, y] = omitted.at;
        assert!(((x - center[0]).hypot(y - center[1]) - radius).abs() < 1e-6);
        assert!(panel.plot.inflate(-19.0).contains(omitted.at));
        assert_eq!(omitted.x, x);
    }
}

#[test]
fn facets_share_one_scale_so_equal_values_are_equal_areas() {
    let mut s = spec();
    s["encoding"]["facet"] = json!("f");
    let mut rows = Vec::new();
    for (f, vs) in [("p", [9.0, 4.0, 1.0]), ("q", [4.0, 4.0, 2.0])] {
        for (i, v) in vs.iter().enumerate() {
            rows.push(json!({"n": format!("{f}{i}"), "v": v, "f": f}));
        }
    }
    let g = draw_at(&s, &rows, 1440.0);
    assert_eq!(g.panels.len(), 2);
    let radius = |panel: usize, name: &str| {
        let p = &g.panels[panel];
        let o = p.observations.iter().position(|o| o.readout.heading == name).unwrap();
        p.observations[o].radius
    };
    assert!((radius(0, "p1") - radius(1, "q0")).abs() < 1e-9);
    contract(&s, &rows);
}

#[test]
fn the_runtime_packs_the_parts_the_exact_rows_packed() {
    // 0.05 beside 1000 is zero on the grid, and 100.01 against 100.04 swap places in the order.
    let rows = parts(&[1000.0, 0.05, 100.01, 100.04, 300.5, 7.0]);
    runtime_matches_native(&spec(), &rows);
}

/// A name too long for its bubble stands just outside it, on the surface and clear of every
/// circle, rather than leaving the bubble unnamed (the docs example on a phone).
#[test]
fn a_name_that_does_not_fit_its_bubble_stands_beside_it() {
    let parts = [
        ("Coffee", 480, "Farming"),
        ("Flowers", 310, "Farming"),
        ("Tea", 190, "Farming"),
        ("Fruit", 90, "Farming"),
        ("Tourism", 420, "Services"),
        ("Shipping", 150, "Services"),
        ("Textiles", 120, "Industry"),
        ("Cement", 70, "Industry"),
    ];
    let rows: Vec<serde_json::Value> = parts
        .iter()
        .map(|(p, v, s)| serde_json::json!({"product": p, "usd": v, "sector": s}))
        .collect();
    let spec = serde_json::json!({"type": "packed-bubble", "title": "T",
        "encoding": {"label": "product", "y": "usd", "color": "sector"}});
    for width in [328.0, 390.0, 672.0] {
        let g = draw_at(&spec, &rows, width);
        let named: Vec<&str> = g.panels[0]
            .items
            .iter()
            .filter_map(|i| match i {
                richview_chart::geometry::Item::Text(t) => Some(t.text.as_str()),
                _ => None,
            })
            .collect();
        let missing: Vec<_> = parts.iter().filter(|(p, ..)| !named.contains(p)).collect();
        assert!(missing.is_empty(), "unnamed at {width} px: {missing:?}");
        assert_eq!(joined_names(&g), None, "at {width} px");
    }
}
