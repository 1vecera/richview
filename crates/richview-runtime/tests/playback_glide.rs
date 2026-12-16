//! A chart that plays keeps one look from frame to frame: no outline, value or other drawing comes
//! and goes once a frame, whatever the chart type (FEA-BR-02). The charts are built by core, as
//! the browser gets them, and played through the glide the host runs: each frame's glide sets off
//! from the last frame of the one before it, at `tween::WAIT` while playback runs on.

use richview_chart::geometry::{Cmd, Face, Geometry, Item, Role};
use richview_core::document::{RenderOptions, ReportFolder, render};
use richview_runtime::{payload::Chart, tween};
use serde_json::{Value, json};

fn chart_of(block: &Value) -> Chart {
    let source = format!("```chart\n{block}\n```\n");
    let options = RenderOptions {
        report_folder: Some(ReportFolder {
            root: "playback".into(),
            source: "report.rmd".into(),
            files: vec!["report.rmd".into()],
        }),
        ..Default::default()
    };
    let html = render(&source, &options).expect("renders").html;
    let at = html.find("data-rv-payload>").expect("payload") + "data-rv-payload>".len();
    let json = &html[at..at + html[at..].find("</script>").unwrap()];
    Chart::parse(json).expect("payload parses")
}

/// How much of its first frame's measures each frame shows: two frames the same, a jump, two
/// frames the same again, and so on, so a value's words repeat in some frames and not in others.
const SCALE: [f64; 8] = [1.0, 1.0, 1.35, 1.35, 0.8, 1.1, 1.1, 0.9];

/// A chart that plays `SCALE.len()` frames of `rows`, their `measures` scaled, one geometry for
/// each frame. `block` holds everything but the data and the playback.
fn frames(block: Value, rows: &[Value], measures: &[&str]) -> Vec<Geometry> {
    let data: Vec<Value> = SCALE
        .iter()
        .enumerate()
        .flat_map(|(frame, scale)| {
            rows.iter().map(move |row| {
                let mut row = row.clone();
                for measure in measures {
                    if let Some(v) = row.get(*measure).and_then(Value::as_f64) {
                        row[*measure] = json!((v * scale).round());
                    }
                }
                row["frame"] = json!(frame + 1);
                row
            })
        })
        .collect();
    let mut block = block;
    block["data"] = json!({ "inline": data });
    block["controls"] =
        json!([{"kind": "playback", "id": "frame", "field": "frame", "speed": 180}]);
    let mut chart = chart_of(&block);
    (0..SCALE.len())
        .map(|frame| {
            chart.set_state(vec![frame]);
            chart.geometry(832.0, &[], None)
        })
        .collect()
}

/// Every geometry a playback from frame `start` draws, one entry for each of `steps` + 1 moments
/// of each glide: (the glide, the moment, what is drawn).
fn played(frames: &[Geometry], start: usize, steps: usize) -> Vec<(usize, f64, Geometry)> {
    let mut from = frames[start].clone();
    let mut out = Vec::new();
    for (glide, to) in frames[start + 1..].iter().enumerate() {
        let last = start + 1 + glide + 1 == frames.len();
        let arrive = if last { tween::ARRIVE } else { tween::WAIT };
        for step in 0..=steps {
            let t = step as f64 / steps as f64;
            out.push((glide, t, tween::between_arriving(&from, to, t, arrive)));
        }
        from = tween::between_arriving(&from, to, 1.0, arrive);
    }
    out
}

fn alpha(item: &Item) -> f64 {
    let of = |c: richview_chart::geometry::Rgba| f64::from(c.0[3]);
    match item {
        Item::Text(t) => of(t.color),
        Item::Line { stroke, .. } => of(stroke.color),
        Item::Area { fill, .. } => of(fill.color),
        Item::Rect { fill, stroke, .. } => {
            of(fill.color).max(stroke.as_ref().map_or(0.0, |s| of(s.color)))
        }
        Item::Point { fill, stroke, .. } => fill
            .as_ref()
            .map_or(0.0, |f| of(f.color))
            .max(stroke.as_ref().map_or(0.0, |s| of(s.color))),
    }
}

/// What the chart draws of each kind of thing that is not its marks or axes, as the sum of the
/// alphas: the shapes of a note, such as an outline, and the texts of values, names and notes.
fn drawn(g: &Geometry) -> (f64, f64) {
    let (mut shapes, mut texts) = (0.0, 0.0);
    for item in g.panels.iter().flat_map(|p| &p.items) {
        match (item.role(), matches!(item, Item::Text(_))) {
            (Role::Annotation | Role::Leader, false) => shapes += alpha(item),
            (Role::Annotation | Role::Leader | Role::Label, true) => texts += alpha(item),
            _ => {}
        }
    }
    (shapes, texts)
}

/// How often `seen` crosses half its largest value: a drawing that is there in some moments of
/// a glide and not in others crosses it, and one that stays or stays away never does.
fn crossings(seen: &[f64]) -> usize {
    let most = seen.iter().cloned().fold(0.0, f64::max);
    if most <= 0.0 {
        return 0;
    }
    seen.windows(2)
        .filter(|w| (w[0] >= most / 2.0) != (w[1] >= most / 2.0))
        .count()
}

fn rows(of: &[&[(&str, Value)]]) -> Vec<Value> {
    of.iter()
        .map(|row| {
            Value::Object(
                row.iter()
                    .map(|(k, v)| ((*k).to_owned(), v.clone()))
                    .collect(),
            )
        })
        .collect()
}

/// A chart of each type whose playback shows a different frame's rows, with the rows of the
/// first frame.
fn charts() -> Vec<(&'static str, Value, Vec<Value>, Vec<&'static str>)> {
    let cat = |names: &[&str], values: &[f64]| -> Vec<Value> {
        names
            .iter()
            .zip(values)
            .map(|(n, v)| json!({"name": n, "value": v}))
            .collect()
    };
    let grid = |cells: &[(&str, &str, f64)]| -> Vec<Value> {
        cells
            .iter()
            .map(|(a, b, v)| json!({"a": a, "b": b, "value": v}))
            .collect()
    };
    vec![
        (
            "bar",
            json!({"type": "bar", "title": "T", "encoding": {"x": "name", "y": "value"}}),
            cat(&["Jan", "Feb", "Mar"], &[100.0, 184.0, 90.0]),
            vec!["value"],
        ),
        (
            "bar highlighted",
            json!({"type": "bar", "title": "T", "encoding": {"x": "name", "y": "value"},
                "highlight": {"by": "name", "include": ["Jan", "Mar"]}}),
            cat(&["Jan", "Feb", "Mar"], &[100.0, 184.0, 90.0]),
            vec!["value"],
        ),
        (
            "lollipop highlighted",
            json!({"type": "lollipop", "title": "T", "encoding": {"x": "name", "y": "value"},
                "highlight": {"by": "name", "include": ["North"]}}),
            cat(&["North", "South", "East"], &[120.0, 83.0, 150.0]),
            vec!["value"],
        ),
        (
            "line",
            json!({"type": "line", "title": "T", "encoding": {"x": "name", "y": "value"}}),
            cat(&["Mon", "Tue", "Wed", "Thu"], &[180.0, 221.0, 133.0, 160.0]),
            vec!["value"],
        ),
        (
            "line highlighted",
            json!({"type": "line", "title": "T", "encoding": {"x": "name", "y": "value", "color": "group"},
                "highlight": {"by": "group", "include": ["A"]}}),
            vec![
                json!({"name": "Mon", "group": "A", "value": 180}),
                json!({"name": "Tue", "group": "A", "value": 221}),
                json!({"name": "Wed", "group": "A", "value": 133}),
                json!({"name": "Mon", "group": "B", "value": 60}),
                json!({"name": "Tue", "group": "B", "value": 90}),
                json!({"name": "Wed", "group": "B", "value": 75}),
            ],
            vec!["value"],
        ),
        (
            "area highlighted",
            json!({"type": "area", "title": "T", "encoding": {"x": "name", "y": "value", "color": "group"},
                "highlight": {"by": "group", "include": ["A"]}}),
            vec![
                json!({"name": "Mon", "group": "A", "value": 18}),
                json!({"name": "Tue", "group": "A", "value": 22}),
                json!({"name": "Wed", "group": "A", "value": 13}),
                json!({"name": "Mon", "group": "B", "value": 6}),
                json!({"name": "Tue", "group": "B", "value": 9}),
                json!({"name": "Wed", "group": "B", "value": 7}),
            ],
            vec!["value"],
        ),
        (
            "scatter highlighted",
            json!({"type": "scatter", "title": "T", "encoding": {"x": "x", "y": "y", "label": "name"},
                "highlight": {"by": "name", "include": ["Alder"]}}),
            rows(&[
                &[("name", json!("Alder")), ("x", json!(12)), ("y", json!(40))],
                &[("name", json!("Birch")), ("x", json!(33)), ("y", json!(79))],
                &[("name", json!("Cedar")), ("x", json!(37)), ("y", json!(82))],
                &[("name", json!("Larch")), ("x", json!(51)), ("y", json!(30))],
            ]),
            vec!["x", "y"],
        ),
        (
            "pareto",
            json!({"type": "pareto", "title": "T", "encoding": {"x": "name", "y": "value"}}),
            cat(
                &["Scratches", "Misfits", "Cracks", "Dents"],
                &[69.0, 40.0, 25.0, 12.0],
            ),
            vec!["value"],
        ),
        (
            "pie",
            json!({"type": "pie", "title": "T", "encoding": {"x": "name", "y": "value"}}),
            cat(&["Enterprise", "Mid-market", "Small"], &[22.0, 37.0, 51.0]),
            vec!["value"],
        ),
        (
            "funnel",
            json!({"type": "funnel", "title": "T", "encoding": {"x": "name", "y": "value"}}),
            cat(
                &["Visited", "Signed up", "Activated"],
                &[12000.0, 6300.0, 2600.0],
            ),
            vec!["value"],
        ),
        (
            "heatmap",
            json!({"type": "heatmap", "title": "T", "encoding": {"x": "a", "y": "b", "color": "value"}}),
            grid(&[
                ("08:00", "Mon", 2.0),
                ("10:00", "Mon", 14.0),
                ("08:00", "Tue", 9.0),
                ("10:00", "Tue", 31.0),
            ]),
            vec!["value"],
        ),
        (
            "pivot",
            json!({"type": "pivot", "title": "T", "encoding": {"rows": "a", "columns": "b", "values": "value"}}),
            grid(&[
                ("North", "Q1", 120.0),
                ("North", "Q2", 178.0),
                ("South", "Q1", 83.0),
                ("South", "Q2", 99.0),
            ]),
            vec!["value"],
        ),
        (
            "ribbon",
            json!({"type": "ribbon", "title": "T", "encoding": {"x": "a", "y": "value", "color": "b"}}),
            grid(&[
                ("Jan", "North", 50.0),
                ("Feb", "North", 63.0),
                ("Jan", "South", 41.0),
                ("Feb", "South", 52.0),
            ]),
            vec!["value"],
        ),
        (
            "dumbbell",
            json!({"type": "dumbbell", "title": "T", "encoding": {"x": "name", "lower": "before", "upper": "after"}}),
            rows(&[
                &[
                    ("name", json!("Alpha")),
                    ("before", json!(62)),
                    ("after", json!(78)),
                ],
                &[
                    ("name", json!("Beta")),
                    ("before", json!(72)),
                    ("after", json!(67)),
                ],
            ]),
            vec!["before", "after"],
        ),
        (
            "treemap",
            json!({"type": "treemap", "title": "T", "encoding": {"label": "name", "y": "value"}}),
            cat(
                &["Platform", "Product", "Data", "Sales"],
                &[420.0, 310.0, 150.0, 240.0],
            ),
            vec!["value"],
        ),
    ]
}

/// No shape of a note and no text drawn on the marks is there in some moments of a playback
/// and not in others, in the glides between the first frame and the last.
#[test]
fn no_chart_type_draws_a_note_or_value_in_some_frames_of_a_playback_and_not_in_others() {
    let mut found = Vec::new();
    for (name, block, base, measures) in charts() {
        let frames = frames(block, &base, &measures);
        let glides = played(&frames, 0, 20);
        // From the second glide to the one before the last: the first lets the chart's resting
        // values go and the last brings the final frame's in.
        let last = glides.iter().map(|g| g.0).max().unwrap();
        let interior: Vec<_> = glides.iter().filter(|g| g.0 >= 1 && g.0 < last).collect();
        assert!(!interior.is_empty(), "{name}");
        let shapes: Vec<f64> = interior.iter().map(|g| drawn(&g.2).0).collect();
        let texts: Vec<f64> = interior.iter().map(|g| drawn(&g.2).1).collect();
        for (what, seen) in [("shapes", shapes), ("texts", texts)] {
            let flips = crossings(&seen);
            if flips > 0 {
                found.push(format!("{name}: its {what} come and go {flips} times"));
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// The values a chart prints are the same words in two frames and different in the others, as a
/// bar that stays put for two frames: none of them shows while the playback runs on.
#[test]
fn a_value_that_repeats_in_two_frames_waits_like_the_others() {
    let (_, block, base, measures) = charts().remove(0);
    let frames = frames(block, &base, &measures);
    // Frames 2 and 3 show the same values, 4 and 5 others.
    let glides = played(&frames, 2, 10);
    let last = glides.iter().map(|g| g.0).max().unwrap();
    for (glide, t, g) in &glides {
        if *glide == last {
            continue;
        }
        let values: Vec<_> = g
            .panels
            .iter()
            .flat_map(|p| &p.items)
            .filter_map(|i| match i {
                Item::Text(t)
                    if t.face == Face::Figures && t.role == Role::Label && t.color.0[3] > 0.0 =>
                {
                    Some((t.text.clone(), t.color.0[3]))
                }
                _ => None,
            })
            .collect();
        // The values the chart rested on fade out as the first glide sets off.
        if *glide == 0 && *t < 0.2 {
            continue;
        }
        assert!(
            values.is_empty(),
            "glide {glide} at {t}: {values:?} shows while playback runs on"
        );
    }
}

/// The outline of a highlighted bar, a box in ink and the paper line along its top and sides,
/// is drawn in every moment of a glide as it is at rest, and moves with its bar.
#[test]
fn the_outline_of_a_highlighted_bar_is_drawn_in_every_moment_of_a_glide() {
    let (_, block, base, measures) = charts().remove(1);
    let frames = frames(block, &base, &measures);
    let rest = drawn(&frames[3]).0;
    assert!(rest >= 4.0, "two lines and two boxes at rest: {rest}");
    for (glide, t, g) in played(&frames, 2, 10) {
        assert!(
            (drawn(&g).0 - rest).abs() < 1e-6,
            "glide {glide} at {t}: {} of {rest}",
            drawn(&g).0
        );
    }
}

/// The geometry of two frames of a chart that plays `first` and then `second`.
fn two_frames(block: Value, first: &[Value], second: &[Value]) -> (Geometry, Geometry) {
    let data: Vec<Value> = [first, second]
        .iter()
        .enumerate()
        .flat_map(|(frame, rows)| {
            rows.iter().map(move |row| {
                let mut row = row.clone();
                row["frame"] = json!(frame + 1);
                row
            })
        })
        .collect();
    let mut block = block;
    block["data"] = json!({ "inline": data });
    block["controls"] =
        json!([{"kind": "playback", "id": "frame", "field": "frame", "speed": 180}]);
    let mut chart = chart_of(&block);
    chart.set_state(vec![0]);
    let a = chart.geometry(832.0, &[], None);
    chart.set_state(vec![1]);
    (a, chart.geometry(832.0, &[], None))
}

/// A pie whose wedges take other shapes in the next frame is not cut off at the edge a growing
/// line would end at: only a chart with an x axis reveals its lines.
#[test]
fn a_pie_between_two_frames_is_drawn_whole() {
    let slices = |values: [f64; 3]| -> Vec<Value> {
        ["A", "B", "C"]
            .iter()
            .zip(values)
            .map(|(name, value)| json!({"name": name, "value": value}))
            .collect()
    };
    let (a, b) = two_frames(
        json!({"type": "pie", "title": "T", "encoding": {"x": "name", "y": "value"}}),
        &slices([20.0, 30.0, 50.0]),
        &slices([60.0, 10.0, 30.0]),
    );
    for t in [0.1, 0.4, 0.7] {
        let frame = tween::between_arriving(&a, &b, t, tween::WAIT);
        assert_eq!(
            frame.panels[0].plot, b.panels[0].plot,
            "the plot is whole at {t}"
        );
    }
}

/// A slice of a pie that spans another quarter turn in the next frame has another curve in its
/// arc. It glides with the other slices all the same, instead of taking its next shape at once and
/// drawing over the slices that are still on their way.
#[test]
fn a_pie_slice_that_crosses_a_quarter_turn_glides_with_the_others() {
    let slices = |values: &[f64]| -> Vec<Value> {
        ["A", "B", "C"]
            .iter()
            .zip(values)
            .map(|(name, value)| json!({"name": name, "value": value}))
            .collect()
    };
    let wedges = |g: &Geometry| -> Vec<Vec<Cmd>> {
        g.panels[0]
            .items
            .iter()
            .filter(|i| i.role() == Role::Mark)
            .filter_map(|i| match i {
                Item::Area { path, .. } => Some(path.cmds.clone()),
                _ => None,
            })
            .collect()
    };
    let point = |cmd: &Cmd| match cmd {
        Cmd::M { p } | Cmd::L { p } => vec![*p],
        Cmd::C { c1, c2, p } => vec![*c1, *c2, *p],
        Cmd::Z => vec![],
    };
    // Three slices that all move, and two that cross the quarter turns the way a playing pie does.
    for (from, to) in [
        (vec![20.0, 30.0, 50.0], vec![60.0, 10.0, 30.0]),
        (vec![20.0, 20.0], vec![16.0, 25.0]),
    ] {
        let (a, b) = two_frames(
            json!({"type": "pie", "title": "T", "encoding": {"x": "name", "y": "value"}}),
            &slices(&from),
            &slices(&to),
        );
        let (before, after) = (wedges(&a), wedges(&b));
        assert_eq!(before.len(), from.len(), "a slice for each value");
        assert!(
            before.iter().zip(&after).any(|(x, y)| x.len() != y.len()),
            "a slice has another number of curves in the next frame"
        );
        // How far a slice's points reach from its apex, in radii of the pie: an arc's own
        // handles reach a seventh past it, and a slice turning into another does not bulge
        // past that.
        let apex = point(&after[0][0])[0];
        let rim = point(&after[0][1])[0];
        let radius = (rim[0] - apex[0]).hypot(rim[1] - apex[1]);
        let reach = |slice: &[Cmd]| -> f64 {
            slice
                .iter()
                .flat_map(point)
                .map(|p| (p[0] - apex[0]).hypot(p[1] - apex[1]) / radius)
                .fold(0.0, f64::max)
        };
        for t in [0.25, 0.5, 0.75] {
            let now = wedges(&tween::between_arriving(&a, &b, t, tween::WAIT));
            assert_eq!(now.len(), from.len(), "a slice for each value at {t}");
            for (i, slice) in now.iter().enumerate() {
                assert!(
                    *slice != before[i] && *slice != after[i],
                    "slice {i} of {} is on its way at {t}",
                    from.len()
                );
                assert!(
                    reach(slice) < 1.2,
                    "slice {i} of {} bulges to {:.2} radii at {t}",
                    from.len(),
                    reach(slice)
                );
            }
        }
    }
}

/// The band between a chart's lines glides with them: at the start of a glide it is the old
/// frame's, not the new one's.
#[test]
fn the_band_between_two_lines_glides_with_them() {
    let days = |lo: [f64; 4], hi: [f64; 4]| -> Vec<Value> {
        (0..4)
            .map(|d| json!({"day": d + 1, "lo": lo[d], "hi": hi[d], "mid": (lo[d] + hi[d]) / 2.0}))
            .collect()
    };
    let (a, b) = two_frames(
        json!({"type": "band", "title": "T", "encoding": {"x": "day", "lower": "lo", "upper": "hi", "y": "mid"}}),
        &days([5.0, 8.0, 6.0, 9.0], [15.0, 20.0, 18.0, 22.0]),
        &days([10.0, 4.0, 12.0, 3.0], [30.0, 16.0, 35.0, 12.0]),
    );
    let bands = |g: &Geometry| -> Vec<Item> {
        g.panels[0]
            .items
            .iter()
            .filter(|i| i.role() == Role::Band)
            .cloned()
            .collect()
    };
    assert!(
        !bands(&a).is_empty() && bands(&a) != bands(&b),
        "the frames differ in their band"
    );
    assert_eq!(
        bands(&tween::between_arriving(&a, &b, 0.0, tween::WAIT)),
        bands(&a)
    );
    let halfway = bands(&tween::between_arriving(&a, &b, 0.5, tween::WAIT));
    assert!(
        halfway != bands(&a) && halfway != bands(&b),
        "and on the way it is between them"
    );
}

/// A cell that changes its colour from one frame to the next turns into it over the glide,
/// instead of showing the new colour from its first moment.
#[test]
fn a_heatmap_cell_turns_into_its_next_colour_over_the_glide() {
    let cells = |values: [f64; 4]| -> Vec<Value> {
        [("x", "p"), ("y", "p"), ("x", "q"), ("y", "q")]
            .iter()
            .zip(values)
            .map(|((a, b), value)| json!({"a": a, "b": b, "value": value}))
            .collect()
    };
    let (a, b) = two_frames(
        json!({"type": "heatmap", "title": "T", "encoding": {"x": "a", "y": "b", "color": "value"}}),
        &cells([1.0, 5.0, 9.0, 2.0]),
        &cells([9.0, 1.0, 2.0, 5.0]),
    );
    let fills = |g: &Geometry| -> Vec<[f32; 4]> {
        g.panels[0]
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Rect {
                    fill,
                    role: Role::Mark,
                    ..
                } => Some(fill.color.0),
                _ => None,
            })
            .collect()
    };
    let (from, to) = (fills(&a), fills(&b));
    assert_ne!(from, to);
    assert_eq!(
        fills(&tween::between_arriving(&a, &b, 0.0, tween::WAIT)),
        from
    );
    let halfway = fills(&tween::between_arriving(&a, &b, 0.5, tween::WAIT));
    for ((now, was), next) in halfway.iter().zip(&from).zip(&to) {
        for k in 0..3 {
            let (low, high) = (was[k].min(next[k]), was[k].max(next[k]));
            assert!(
                now[k] >= low - 1e-4 && now[k] <= high + 1e-4,
                "{now:?} lies between {was:?} and {next:?}"
            );
        }
    }
    assert_ne!(halfway, from);
    assert_ne!(halfway, to);
}
