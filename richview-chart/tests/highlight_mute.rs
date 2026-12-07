//! `highlight.mute` (TYP-78): the marks `include` matches keep their colour, names and values;
//! the rest take the style's quiet ink, lose the values the chart adds by itself, and paint
//! first. A muted line or area keeps a quiet name where room is left, since its one shared ink
//! cannot tell it from the others; a muted bar, lollipop or point keeps none. On by default for line, area, bar and lollipop charts, off for a scatter. The
//! marks `include` matches also take the outline every highlight takes, at rest, muted or not
//! (FEA-CH-53).
use super::common;

use common::*;
use richview_chart::color;
use richview_chart::geometry::{Cmd, Face, Geometry, Item, Rect, Rgba, Role, Text};
use richview_chart::interaction::outline as rule;
use richview_chart::layout::ChartTheme;
use serde_json::{Value, json};

fn quiet() -> Rgba {
    Rgba::from_oklch(color::parse(&ChartTheme::default().ink_faint).expect("quiet ink"), 1.0)
}

/// The colour a mark is drawn in: a line's stroke, an area's, bar's or point's fill.
fn ink(i: &Item) -> Option<Rgba> {
    match i {
        Item::Line { stroke, .. } => Some(stroke.color),
        Item::Rect { fill, .. } | Item::Area { fill, .. } => Some(fill.color),
        Item::Point { fill, stroke, .. } => fill.as_ref().map(|f| f.color).or(stroke.as_ref().map(|s| s.color)),
        _ => None,
    }
}

/// Texts the chart adds itself: values (figures) and names (data face) that belong to a series.
fn labels(g: &Geometry) -> Vec<&Text> {
    g.panels
        .iter()
        .flat_map(|p| &p.items)
        .filter_map(|i| match i {
            Item::Text(t) if t.role == Role::Label && matches!(t.face, Face::Figures | Face::Data) => Some(t),
            _ => None,
        })
        .collect()
}

/// The rects the outline draws round marks: unfilled annotations stroked with the paper line's or
/// the ink line's width, as the rectangle, the width and the share of the colour the stroke keeps.
fn outline_rects(g: &Geometry) -> Vec<(Rect, f64, f64)> {
    g.panels
        .iter()
        .flat_map(|p| &p.items)
        .filter_map(|i| match i {
            Item::Rect {
                rect,
                stroke: Some(s),
                role: Role::Annotation,
                ..
            } if s.width == rule::PAPER_WIDTH || s.width == rule::INK_WIDTH => Some((*rect, s.width, s.color.alpha())),
            _ => None,
        })
        .collect()
}

/// How many lines the outline draws at `width`: the casing of a line is its own width plus an extra.
fn annotation_lines(g: &Geometry, width: f64) -> usize {
    g.panels
        .iter()
        .flat_map(|p| &p.items)
        .filter(
            |i| matches!(i, Item::Line { stroke, role: Role::Annotation, .. } if (stroke.width - width).abs() < 1e-9),
        )
        .count()
}

fn three_lines() -> Vec<Value> {
    let mut rows = Vec::new();
    for (s, base) in [("North", 10.0), ("South", 20.0), ("West", 30.0)] {
        for x in 0..6 {
            rows.push(json!({"x": x, "v": base + (x as f64 * 1.7).sin() * 3.0, "region": s}));
        }
    }
    rows
}

#[test]
fn a_line_chart_mutes_the_series_the_highlight_leaves_out() {
    let rows = three_lines();
    let spec = json!({"type":"line","title":"Sales by region","encoding":{"x":"x","y":"v","color":"region"},
        "highlight":{"by":"region","include":["south"]}});
    for width in [390.0, 1100.0] {
        let g = draw_at(&spec, &rows, width);
        let south = g.series.iter().position(|s| s.key == "South").expect("South");
        for (s, series) in g.series.iter().enumerate() {
            assert_eq!(series.color == quiet(), s != south, "{width}: {} colour", series.key);
        }
        let panel = &g.panels[0];
        let lines: Vec<(usize, usize, Rgba)> = panel
            .items
            .iter()
            .enumerate()
            .filter(|(_, i)| i.role() == Role::Mark && matches!(i, Item::Line { .. }))
            .filter_map(|(k, i)| Some((k, i.series()?, ink(i)?)))
            .collect();
        assert_eq!(lines.len(), 3, "{width}: three lines");
        for &(_, s, c) in &lines {
            assert_eq!(c == quiet(), s != south, "{width}: series {s} ink");
        }
        // The quiet lines paint first: the highlighted line is never under one.
        let last_muted = lines.iter().filter(|l| l.1 != south).map(|l| l.0).max().expect("muted");
        let highlighted = lines.iter().find(|l| l.1 == south).expect("South line").0;
        assert!(last_muted < highlighted, "{width}: South paints last");
        // Only the highlighted series is valued; a muted series has at most its quiet name, and
        // the legend lists only South.
        let texts = labels(&g);
        assert!(
            texts.iter().any(|t| t.series == Some(south)),
            "{width}: South keeps its name or values"
        );
        for t in texts.iter().filter(|t| t.series != Some(south)) {
            assert_eq!(t.face, Face::Data, "{width}: '{}' is a muted series' value", t.text);
            assert_eq!(Some(t.text.as_str()), t.series.map(|s| g.series[s].name.as_str()));
        }
        if let Some(legend) = &g.legend {
            assert_eq!(legend.entries, [south], "{width}: legend");
        }
        assert!(
            g.dropped.iter().all(|d| d.series.is_none_or(|s| s == south)),
            "{width}: a muted series' values are the author's choice, not drops: {:?}",
            g.dropped
        );
        // The readout still lists every series.
        assert!(
            observations(&g).iter().any(|o| line(o, "North").is_some()),
            "{width}: readout"
        );
    }
    contract(&spec, &rows);
}

#[test]
fn a_highlighted_bar_takes_the_outline_at_rest_muted_or_not() {
    let rows: Vec<Value> = [("Alpha", 12.0), ("Beta", 30.0), ("Gamma", 21.0), ("Delta", 8.0)]
        .iter()
        .map(|(x, v)| json!({"team": x, "v": v}))
        .collect();
    let plain = json!({"type":"bar","title":"Tickets closed","encoding":{"x":"team","y":"v"}});
    for mute in [json!(null), json!(false)] {
        let mut spec = plain.clone();
        spec["highlight"] = json!({"by":"team","include":["Gamma"]});
        if !mute.is_null() {
            spec["highlight"]["mute"] = mute.clone();
        }
        for width in [390.0, 1100.0] {
            let g = draw_at(&spec, &rows, width);
            assert!(
                outline_rects(&draw_at(&plain, &rows, width)).is_empty(),
                "{width}: a chart with no highlight takes none"
            );
            let obs = observations(&g);
            let gamma = g.panels[0]
                .items
                .iter()
                .find_map(|i| match i {
                    Item::Rect {
                        rect,
                        role: Role::Mark,
                        obs: Some(k),
                        ..
                    } if obs.get(*k).and_then(|o| o.row) == Some(2) => Some(*rect),
                    _ => None,
                })
                .expect("Gamma's bar");
            // The ink line is a box, and the paper line under it is that box's other three sides: along the
            // bar's base, on the plot's edge, there is no paper line to cross the bar's fill.
            let drawn = outline_rects(&g);
            let [(ink_rect, ink_width, ink_alpha)] = drawn.as_slice() else {
                panic!("{width} {mute}: an ink line, on Gamma alone: {drawn:?}")
            };
            assert_eq!(*ink_width, rule::INK_WIDTH, "{width} {mute}: the ink line");
            // The ink runs from Gamma's edge outward, and along the base just inside the plot, where the clip keeps it.
            let plot = g.panels[0].plot;
            let grown = gamma.inflate(rule::INK_MIDDLE);
            let bottom = grown.bottom().min(plot.bottom() - rule::INK_WIDTH / 2.0);
            let expected = Rect::new(grown.x, grown.y, grown.w, bottom - grown.y);
            assert!(
                (ink_rect.x - expected.x).abs() < 1e-9
                    && (ink_rect.y - expected.y).abs() < 1e-9
                    && (ink_rect.w - expected.w).abs() < 1e-9
                    && (ink_rect.h - expected.h).abs() < 1e-9,
                "{width} {mute}: along Gamma's bar: {ink_rect:?}, expected {expected:?}"
            );
            assert!(
                ink_rect.bottom() + ink_width / 2.0 <= plot.bottom() + 1e-9,
                "{width} {mute}: inside the plot"
            );
            // The ink line is one opaque colour that already holds its share of ink over the paper line under it.
            assert!(
                (ink_alpha - 1.0).abs() < 1e-6,
                "{width} {mute}: the ink line is whole, not {ink_alpha}"
            );
            // The paper line goes up Gamma's left, along its top and down its right, a pixel and a half out, and
            // ends at the plot's edge: no paper along the base, which would lie across the fill.
            let annotations: Vec<&Item> = g.panels[0]
                .items
                .iter()
                .filter(|i| {
                    matches!(
                        i,
                        Item::Rect {
                            role: Role::Annotation,
                            ..
                        } | Item::Line {
                            role: Role::Annotation,
                            ..
                        }
                    )
                })
                .collect();
            let [Item::Line { path, stroke, .. }, Item::Rect { .. }] = annotations.as_slice() else {
                panic!("{width} {mute}: a paper line, then an ink line: {annotations:?}")
            };
            assert_eq!(stroke.width, rule::PAPER_WIDTH, "{width} {mute}: the paper line");
            assert!(
                (stroke.color.alpha() - 1.0).abs() < 1e-6,
                "{width} {mute}: the paper line is whole, not {}",
                stroke.color.alpha()
            );
            // Its ends lie on the bar's two sides at the plot's edge, and it reaches Gamma's top between them
            // (the bar's top corners are rounded, so the path bends there).
            let points: Vec<[f64; 2]> = path
                .cmds
                .iter()
                .map(|c| match c {
                    Cmd::M { p } | Cmd::L { p } | Cmd::C { p, .. } => *p,
                    Cmd::Z => panic!("{width} {mute}: the paper line is open"),
                })
                .collect();
            let (left, right) = (gamma.x - rule::PAPER_MIDDLE, gamma.right() + rule::PAPER_MIDDLE);
            let (top, base) = (gamma.y - rule::PAPER_MIDDLE, plot.bottom() - rule::PAPER_WIDTH / 2.0);
            let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
            let (first, last) = (points[0], points[points.len() - 1]);
            assert!(
                near(first[0], left) && near(first[1], base) && near(last[0], right) && near(last[1], base),
                "{width} {mute}: up the left side and down the right: {points:?}"
            );
            let reach = |pick: fn(&[f64; 2]) -> f64, high: bool| {
                points
                    .iter()
                    .map(pick)
                    .fold(if high { f64::MIN } else { f64::MAX }, |a, b| {
                        if high { a.max(b) } else { a.min(b) }
                    })
            };
            assert!(
                near(reach(|p| p[0], false), left)
                    && near(reach(|p| p[0], true), right)
                    && near(reach(|p| p[1], false), top)
                    && near(reach(|p| p[1], true), base),
                "{width} {mute}: round Gamma's sides and top, a pixel and a half out: {points:?}"
            );
            assert!(
                base + stroke.width / 2.0 <= plot.bottom() + 1e-9,
                "{width} {mute}: the paper's ends stay inside the plot"
            );
        }
    }
}

#[test]
fn a_highlighted_line_takes_a_casing_at_rest_muted_or_not() {
    let rows = three_lines();
    let plain = json!({"type":"line","title":"Sales by region","encoding":{"x":"x","y":"v","color":"region"}});
    for highlight in [
        json!({"by":"region","include":["South"]}),
        json!({"by":"region","include":["South"],"mute":false}),
    ] {
        let mut spec = plain.clone();
        spec["highlight"] = highlight.clone();
        let g = draw_at(&spec, &rows, 1100.0);
        let south = g.series.iter().position(|s| s.key == "South").expect("South");
        let (lines, width) = g.panels[0].items.iter().fold((0, 0.0), |(n, w), i| match i {
            Item::Line {
                stroke,
                role: Role::Mark,
                series: Some(s),
                ..
            } if *s == south => (n + 1, stroke.width),
            _ => (n, w),
        });
        assert!(lines > 0, "South draws a line");
        let casing = |g: &Geometry, extra: f64| annotation_lines(g, width + extra);
        for extra in [rule::LINE_PAPER_EXTRA, rule::LINE_INK_EXTRA] {
            assert_eq!(
                casing(&g, extra),
                lines,
                "{highlight}: South's casing {extra} px wider, and no other series'"
            );
            assert_eq!(
                casing(&draw_at(&plain, &rows, 1100.0), extra),
                0,
                "{highlight}: no highlight, no casing"
            );
        }
    }
}

#[test]
fn mute_false_keeps_every_colour_and_name() {
    let rows = three_lines();
    let spec = json!({"type":"line","title":"Sales by region","encoding":{"x":"x","y":"v","color":"region"},
        "highlight":{"by":"region","include":["South"],"mute":false}});
    let plain = json!({"type":"line","title":"Sales by region","encoding":{"x":"x","y":"v","color":"region"}});
    let (g, before) = (draw_at(&spec, &rows, 1100.0), draw_at(&plain, &rows, 1100.0));
    assert!(g.series.iter().all(|s| s.color != quiet()));
    assert_eq!(g.series, before.series);
    assert_eq!(g.legend, before.legend);
    assert_eq!(labels(&g).len(), labels(&before).len());
}

#[test]
fn bars_mute_row_by_row_and_keep_the_highlighted_value() {
    let rows: Vec<Value> = [("Alpha", 12.0), ("Beta", 30.0), ("Gamma", 21.0), ("Delta", 8.0)]
        .iter()
        .map(|(x, v)| json!({"team": x, "v": v}))
        .collect();
    let spec = json!({"type":"bar","title":"Tickets closed","encoding":{"x":"team","y":"v"},
        "highlight":{"by":"team","include":["Gamma"]}});
    for width in [390.0, 1100.0] {
        let g = draw_at(&spec, &rows, width);
        let obs = observations(&g);
        let bars: Vec<(Option<usize>, Rgba)> = g.panels[0]
            .items
            .iter()
            .filter(|i| i.role() == Role::Mark && matches!(i, Item::Rect { .. }))
            .filter_map(|i| match i {
                Item::Rect { obs: k, fill, .. } => Some((k.and_then(|k| obs.get(k)?.row), fill.color)),
                _ => None,
            })
            .collect();
        assert_eq!(bars.len(), 4, "{width}: four bars");
        for (row, c) in &bars {
            assert_eq!(*c == quiet(), *row != Some(2), "{width}: row {row:?} ink");
        }
        let values: Vec<&str> = labels(&g)
            .iter()
            .filter(|t| t.face == Face::Figures)
            .map(|t| t.text.as_str())
            .collect();
        assert_eq!(values, ["21"], "{width}: only Gamma's value");
        assert!(
            g.dropped.iter().all(|d| d.kind.as_deref() != Some("value")),
            "{width}: no drops"
        );
    }
    contract(&spec, &rows);
}

#[test]
fn a_lollipop_mutes_row_by_row() {
    let rows: Vec<Value> = [("Alpha", 12.0), ("Beta", 30.0), ("Gamma", 21.0)]
        .iter()
        .map(|(x, v)| json!({"team": x, "v": v}))
        .collect();
    let spec = json!({"type":"lollipop","title":"Tickets closed","encoding":{"x":"team","y":"v"},
        "highlight":{"by":"team","include":["Beta"]}});
    let g = draw_at(&spec, &rows, 1100.0);
    let dots: Vec<Rgba> = g.panels[0]
        .items
        .iter()
        .filter(|i| i.role() == Role::Mark && matches!(i, Item::Point { .. }))
        .filter_map(ink)
        .collect();
    assert_eq!(dots.iter().filter(|c| **c == quiet()).count(), 2, "two quiet dots");
    let values: Vec<&str> = labels(&g)
        .iter()
        .filter(|t| t.face == Face::Figures)
        .map(|t| t.text.as_str())
        .collect();
    assert_eq!(values, ["30"], "only Beta's value");
    contract(&spec, &rows);
}

#[test]
fn a_highlighted_lollipop_near_the_axis_end_keeps_its_value() {
    // Team's −18 sits a few pixels above the axis' −20: its value cannot go below the dot and
    // moves beside it, held inside the plot.
    let rows: Vec<Value> = [
        ("Solo", 42.0),
        ("Team", -18.0),
        ("Business", 65.0),
        ("Scale", -7.0),
        ("Enterprise", 23.0),
    ]
    .iter()
    .map(|(x, v)| json!({"plan": x, "accounts": v}))
    .collect();
    let spec = json!({"type":"lollipop","title":"Net accounts","encoding":{"x":"plan","y":"accounts"},
        "highlight":{"by":"plan","include":["Team","Scale"]}});
    for width in (320..=1300).step_by(4).map(f64::from) {
        let g = draw_at(&spec, &rows, width);
        let plot = g.panels[0].plot;
        let values: Vec<&Text> = labels(&g).into_iter().filter(|t| t.face == Face::Figures).collect();
        let mut texts: Vec<&str> = values.iter().map(|t| t.text.as_str()).collect();
        texts.sort_unstable();
        assert_eq!(texts, ["−18", "−7"], "{width}: both highlighted values");
        for t in &values {
            assert!(
                t.bounds.inside(&plot, 0.5),
                "{width}: '{}' {:?} leaves the plot {plot:?}",
                t.text,
                t.bounds
            );
        }
        assert!(g.dropped.is_empty(), "{width}: drops {:?}", g.dropped);
    }
    contract(&spec, &rows);
}

#[test]
fn a_scatter_keeps_its_colours_unless_the_author_mutes_it() {
    let rows: Vec<Value> = [("Ada", 1, 9), ("Bo", 4, 2), ("Cy", 7, 6), ("Di", 9, 1)]
        .iter()
        .map(|(n, x, y)| json!({"n":n,"x":x,"y":y}))
        .collect();
    let mut spec = json!({"type":"scatter","title":"Points","encoding":{"x":"x","y":"y","label":"n"},
        "highlight":{"by":"n","include":["Cy"]}});
    // A scatter fills its points at the points' opacity: compare the colour, not the alpha.
    let points = |g: &Geometry| -> Vec<Rgba> {
        marks(g)
            .into_iter()
            .filter(|i| matches!(i, Item::Point { .. }))
            .filter_map(ink)
            .map(|c| c.with_alpha(1.0))
            .collect()
    };
    let names = |g: &Geometry| -> Vec<String> {
        labels(g)
            .iter()
            .filter(|t| t.face == Face::Data)
            .map(|t| t.text.clone())
            .collect()
    };
    let g = draw_at(&spec, &rows, 1100.0);
    assert!(points(&g).iter().all(|c| *c != quiet()), "scatter default: no mute");
    assert_eq!(names(&g).len(), 4, "scatter default: highlights and automatic names");
    spec["highlight"]["mute"] = json!(true);
    let g = draw_at(&spec, &rows, 1100.0);
    let quiet_points = points(&g).iter().filter(|c| **c == quiet()).count();
    assert_eq!(quiet_points, 3, "three quiet points");
    assert_eq!(names(&g), ["Cy"], "only the highlight is named");
    // The highlighted point paints last.
    let last = marks(&g)
        .into_iter()
        .rfind(|i| matches!(i, Item::Point { .. }))
        .and_then(ink)
        .map(|c| c.with_alpha(1.0));
    assert!(last.is_some_and(|c| c != quiet()), "Cy on top");
    contract(&spec, &rows);
}

#[test]
fn a_highlight_that_matches_nothing_warns_and_mutes_nothing() {
    let rows: Vec<Value> = [("Alpha", 12.0), ("Beta", 30.0)]
        .iter()
        .map(|(x, v)| json!({"team": x, "v": v}))
        .collect();
    let spec = json!({"type":"bar","title":"Tickets closed","encoding":{"x":"team","y":"v"},
        "highlight":{"by":"team","include":["Omega"]}});
    let g = draw_at(&spec, &rows, 1100.0);
    let warning = check(&g, "unresolved-highlight").expect("a warning");
    assert_eq!(warning.path.as_deref(), Some("chart.highlight.include"));
    assert!(
        marks(&g).into_iter().filter_map(ink).all(|c| c != quiet()),
        "nothing muted"
    );
    assert!(outline_rects(&g).is_empty(), "nothing outlined");
    assert_eq!(
        labels(&g).iter().filter(|t| t.face == Face::Figures).count(),
        2,
        "both values stay"
    );
}

#[test]
fn with_decals_the_highlighted_line_draws_solid_and_the_muted_ones_keep_their_dashes() {
    let rows = three_lines();
    // South takes slot 1, whose decal is a dash.
    let spec = json!({"type":"line","title":"Sales by region","encoding":{"x":"x","y":"v","color":"region"},
        "highlight":{"by":"region","include":["South"]}});
    let block = richview_chart::block::ChartBlock::from_value(&spec).expect("a chart block");
    let theme: ChartTheme = serde_json::from_value(json!({"decals": true})).expect("theme");
    let g = richview_chart::layout::layout(&block, &rows, &theme, &richview_chart::layout::Options::default());
    let south = g.series.iter().position(|s| s.key == "South").expect("South");
    assert!(g.series[south].slot > 0, "South is not the solid slot by itself");
    assert!(g.series[south].dash.is_empty(), "the highlighted line is solid");
    let dashed = g.panels[0]
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Line {
                stroke,
                role: Role::Mark,
                series: Some(s),
                ..
            } => Some((*s, !stroke.dash.is_empty())),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(
        dashed.iter().any(|&(s, d)| s == south && !d),
        "South's stroke is solid: {dashed:?}"
    );
    assert!(
        dashed.iter().any(|&(s, d)| s != south && d),
        "a muted line keeps its dash: {dashed:?}"
    );
}

/// How far `rect` lies from `at`: zero when it covers the point.
fn distance(at: [f64; 2], rect: &Rect) -> f64 {
    let dx = (rect.x - at[0]).max(at[0] - rect.right()).max(0.0);
    let dy = (rect.y - at[1]).max(at[1] - rect.bottom()).max(0.0);
    dx.hypot(dy)
}

/// How far the rest outline round the point at `at` reaches: its outermost circle, stroke
/// included.
fn outline_reach(g: &Geometry, at: [f64; 2]) -> f64 {
    g.panels[0]
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Point {
                center,
                radius,
                stroke: Some(s),
                fill: None,
                role: Role::Annotation,
                ..
            } if (center[0] - at[0]).abs() < 0.01
                && (center[1] - at[1]).abs() < 0.01
                && (s.width == rule::PAPER_WIDTH || s.width == rule::INK_WIDTH) =>
            {
                Some(radius + s.width / 2.0)
            }
            _ => None,
        })
        .reduce(f64::max)
        .expect("an outline round the point")
}

fn seven_lines() -> Vec<Value> {
    let mut rows = Vec::new();
    for (k, s) in ["CZ", "SK", "PL", "HU", "AT", "DE", "SI"].iter().enumerate() {
        for x in 0..12 {
            let v = 8.0 + 4.0 * k as f64 + (x as f64 * 0.9 + k as f64).sin() * 0.6;
            rows.push(json!({"month": x, "share": v, "country": s}));
        }
    }
    rows
}

#[test]
fn a_muted_line_is_named_in_quiet_ink_within_the_label_budget() {
    // Seven countries, one highlighted: every muted line is drawn in the one quiet ink, so only a
    // name tells it from the others. At most five muted names, three on a plot under 480 px, all
    // in the quiet ink held legible, none over another text, and no value for any of them. At
    // 360 px the lines stand closer than a name and its clearances, so a name there could be
    // read as its neighbour's: the budget holds and no name is forced in.
    let rows = seven_lines();
    let spec = json!({"type":"line","title":"CZ climbs","encoding":{"x":"month","y":"share","color":"country"},
        "highlight":{"by":"country","include":["CZ"]}});
    let theme = ChartTheme::default();
    let surface = color::parse(&theme.surface).expect("surface");
    for width in [360.0, 800.0, 1100.0] {
        let g = draw_at(&spec, &rows, width);
        let cz = g.series.iter().position(|s| s.key == "CZ").expect("CZ");
        let plot = g.panels[0].plot;
        let texts = labels(&g);
        let muted: Vec<&&Text> = texts.iter().filter(|t| t.series.is_some_and(|s| s != cz)).collect();
        let budget = if plot.w < 480.0 { 3 } else { 5 };
        assert!(width < 480.0 || !muted.is_empty(), "{width}: some muted line is named");
        assert!(
            muted.len() <= budget,
            "{width}: {} muted names over {budget}",
            muted.len()
        );
        for t in &muted {
            assert_eq!(t.face, Face::Data, "{width}: '{}' is a value", t.text);
            assert!(t.bounds.inside(&plot, 0.5), "{width}: '{}' inside the plot", t.text);
            assert!(t.color != g.series[cz].color, "{width}: '{}' in CZ's colour", t.text);
            assert!(
                color::contrast(t.color.oklch(), surface) >= 4.5 - 1e-6,
                "{width}: '{}' legible",
                t.text
            );
            for other in texts.iter().filter(|o| !std::ptr::eq(**o, **t)) {
                assert!(
                    !t.bounds.overlaps(&other.bounds, 0.0),
                    "{width}: '{}' over '{}'",
                    t.text,
                    other.text
                );
            }
        }
        assert!(
            g.dropped.iter().all(|d| d.series.is_none_or(|s| s == cz)),
            "{width}: a muted name with no room is the author's choice, not a drop: {:?}",
            g.dropped
        );
    }
    contract(&spec, &rows);
    // Three lines a plot's height apart leave room even at 360 px: both muted lines are named.
    let rows = three_lines();
    let spec = json!({"type":"line","title":"Sales by region","encoding":{"x":"x","y":"v","color":"region"},
        "highlight":{"by":"region","include":["South"]}});
    let g = draw_at(&spec, &rows, 360.0);
    let mut named: Vec<&str> = labels(&g)
        .iter()
        .filter(|t| t.face == Face::Data && t.series.is_some_and(|s| g.series[s].key != "South"))
        .map(|t| t.text.as_str())
        .collect();
    named.sort_unstable();
    assert_eq!(named, ["North", "West"], "360: both muted lines named");
}

#[test]
fn a_point_notes_ring_draws_over_the_highlighted_lines_casing() {
    let rows = three_lines();
    let south_at_two = rows
        .iter()
        .find(|r| r["region"] == "South" && r["x"] == 2)
        .map(|r| r["v"].clone())
        .expect("South at 2");
    let spec = json!({"type":"line","title":"Sales by region","encoding":{"x":"x","y":"v","color":"region"},
        "highlight":{"by":"region","include":["South"]},
        "annotations":[{"kind":"point","at":{"x":2,"v":south_at_two},"text":"Launch"}]});
    for width in [360.0, 800.0] {
        let g = draw_at(&spec, &rows, width);
        let items = &g.panels[0].items;
        let ring = items
            .iter()
            .position(|i| {
                matches!(
                    i,
                    Item::Point {
                        role: Role::Annotation,
                        fill: None,
                        ..
                    }
                )
            })
            .expect("the note's ring");
        let last_line = items
            .iter()
            .rposition(|i| {
                matches!(
                    i,
                    Item::Line {
                        role: Role::Mark | Role::Annotation,
                        ..
                    }
                )
            })
            .expect("lines and their casing");
        assert!(
            ring > last_line,
            "{width}: the ring ({ring}) paints after every line and casing ({last_line})"
        );
    }
}

#[test]
fn a_note_on_a_highlighted_point_keeps_clear_of_its_outline_and_of_its_names_row() {
    // The charts package's parity scatter: North is highlighted and carries a point note, so its
    // outline is the ring the reader sees. The note keeps a gap from it, and North's name never
    // stands level with the note across the point, where "North ◯ Airport surcharge" read as one
    // line.
    let rows: Vec<Value> = [
        ("West", 20, 100),
        ("East", 50, 190),
        ("North", 80, 350),
        ("South", 100, 430),
    ]
    .iter()
    .map(|(n, km, cost)| json!({"route": n, "km": km, "cost": cost}))
    .collect();
    let spec = json!({"type":"scatter","title":"Longer trips cost more","encoding":{"x":"km","y":"cost","label":"route"},
        "highlight":{"by":"route","include":["North"]},
        "annotations":[{"kind":"point","at":{"km":80,"cost":350},"text":"Airport surcharge"}]});
    for width in [360.0, 800.0, 1100.0] {
        let g = draw_at(&spec, &rows, width);
        let north = observations(&g)
            .iter()
            .find(|o| o.row == Some(2))
            .map(|o| o.at)
            .expect("North");
        let reach = outline_reach(&g, north);
        let texts: Vec<&Text> = g.panels[0]
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Text(t) => Some(t),
                _ => None,
            })
            .collect();
        let note = texts.iter().find(|t| t.text == "Airport surcharge").expect("the note");
        let name = texts.iter().find(|t| t.text == "North").expect("North's name");
        for t in [note, name] {
            assert!(
                distance(north, &t.bounds) >= reach + 2.9,
                "{width}: '{}' {:.2} px from the outline",
                t.text,
                distance(north, &t.bounds) - reach
            );
        }
        let level = name.bounds.y < note.bounds.bottom() && note.bounds.y < name.bounds.bottom();
        let across = (name.bounds.right() <= north[0]) != (note.bounds.right() <= north[0]);
        assert!(
            !(level && across),
            "{width}: North {:?} level with the note {:?}",
            name.bounds,
            note.bounds
        );
        // The outline is the note's ring: no second ring inside it.
        let rings = g.panels[0]
            .items
            .iter()
            .filter(|i| {
                matches!(i, Item::Point { center, radius, role: Role::Annotation, .. }
                    if (center[0] - north[0]).abs() < 0.01 && (center[1] - north[1]).abs() < 0.01 && *radius < reach - 2.0)
            })
            .count();
        assert_eq!(rings, 0, "{width}: one ring round North");
    }
}

#[test]
fn a_highlighted_lollipops_value_keeps_clear_of_its_outline() {
    let rows: Vec<Value> = [
        ("Blackcap", 38.0),
        ("Goldfinch", 27.0),
        ("Wood pigeon", 19.0),
        ("Robin", 6.0),
        ("Blackbird", -4.0),
        ("House sparrow", -12.0),
        ("Starling", -23.0),
        ("Greenfinch", -31.0),
        ("Swift", -41.0),
    ]
    .iter()
    .map(|(x, v)| json!({"species": x, "change": v}))
    .collect();
    let spec = json!({"type":"lollipop","title":"Swifts fell furthest","encoding":{"x":"species","y":"change"},
        "highlight":{"by":"species","include":["Swift"]}});
    // Swift's dot ends near the plot's left edge: on a narrow plot its value has no place past the
    // outline and is dropped, as one past the dot alone was; from 500 px it is shown.
    for width in (320..=1300).step_by(20).map(f64::from) {
        let g = draw_at(&spec, &rows, width);
        let swift = observations(&g)
            .iter()
            .find(|o| o.row == Some(8))
            .map(|o| o.at)
            .expect("Swift");
        let reach = outline_reach(&g, swift);
        let Some(value) = labels(&g).into_iter().find(|t| t.face == Face::Figures) else {
            assert!(width < 500.0, "{width}: Swift's value shown");
            assert!(g.dropped.iter().any(|d| d.text == "−41"), "{width}: the drop recorded");
            continue;
        };
        assert_eq!(value.text, "−41");
        assert!(
            distance(swift, &value.bounds) >= reach + 2.9,
            "{width}: the value {:.2} px from the outline",
            distance(swift, &value.bounds) - reach
        );
    }
    contract(&spec, &rows);
}

#[test]
fn a_muted_line_an_authors_note_names_takes_no_second_name() {
    let rows = three_lines();
    let spec = json!({"type":"line","title":"Sales by region","encoding":{"x":"x","y":"v","color":"region"},
        "highlight":{"by":"region","include":["South"]},
        "annotations":[{"kind":"text","at":{"x":1,"v":12},"text":"North"}]});
    for width in [360.0, 1100.0] {
        let g = draw_at(&spec, &rows, width);
        let norths: Vec<Role> = g.panels[0]
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Text(t) if t.text == "North" => Some(t.role),
                _ => None,
            })
            .collect();
        assert_eq!(norths, [Role::Annotation], "{width}: North named once, by its note");
    }
    // A note reading the series' first words names it too ("Median" for "Median 2005-2024"); one
    // that only shares the start of a word does not.
    let rows: Vec<Value> = three_lines()
        .into_iter()
        .map(|mut r| {
            if r["region"] == "North" {
                r["region"] = json!("North 2005-2024");
            }
            r
        })
        .collect();
    for (note, second) in [("North", false), ("Nor", true)] {
        let spec = json!({"type":"line","title":"Sales by region","encoding":{"x":"x","y":"v","color":"region"},
            "highlight":{"by":"region","include":["South"]},
            "annotations":[{"kind":"text","at":{"x":1,"v":12},"text":note}]});
        let g = draw_at(&spec, &rows, 1100.0);
        let named = labels(&g).iter().any(|t| t.text == "North 2005-2024");
        assert_eq!(named, second, "note '{note}': a second name {second}");
    }
}

#[test]
fn a_muted_name_keeps_off_the_authors_rules() {
    // The charts package's parity line: SK runs just under the 25% target rule.
    let rows: Vec<Value> = [
        ("2026-02-01", "CZ", 0.201),
        ("2026-03-01", "CZ", 0.288),
        ("2026-04-01", "CZ", 0.31),
        ("2026-02-01", "SK", 0.23),
        ("2026-03-01", "SK", 0.22),
        ("2026-04-01", "SK", 0.24),
    ]
    .iter()
    .map(|(d, c, v)| json!({"date": d, "country": c, "share": v}))
    .collect();
    let spec = json!({"type":"line","title":"CZ leads since March","encoding":{"x":"date","y":"share","color":"country"},
        "highlight":{"by":"country","include":["CZ"]},"axes":{"y":{"label":"Share","format":"percent"}},
        "annotations":[{"kind":"point","at":{"date":"2026-03-01","share":0.288},"text":"Price cut"},
            {"kind":"line","at":{"y":0.25},"text":"Target"}]});
    for width in [360.0, 800.0] {
        let g = draw_at(&spec, &rows, width);
        let sk = g.series.iter().position(|s| s.key == "SK").expect("SK");
        let rule = g.panels[0]
            .items
            .iter()
            .find_map(|i| match i {
                Item::Line {
                    path,
                    role: Role::Annotation,
                    stroke,
                    ..
                } if !stroke.dash.is_empty() => path.bounds(),
                _ => None,
            })
            .expect("the target rule");
        for t in labels(&g).into_iter().filter(|t| t.series == Some(sk)) {
            assert!(
                !t.bounds.overlaps(&rule.inflate(2.0), 0.0),
                "{width}: SK's name {:?} on the rule {rule:?}",
                t.bounds
            );
        }
    }
    contract(&spec, &rows);
}
