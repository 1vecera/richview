//! What a hovered or selected mark keeps at full strength while the rest of its chart steps
//! back (FEA-CH-52). Charts where every mark is being read keep everything: lines and areas
//! at the nearest x, and tiles, bins and glyphs that share one series.
//!
//! Where keyboard focus shows (STY-38): the frame's ring on arrival, kept 3 px from the chart's
//! text, which the outline of the mark an arrow key selected replaces (`richview_chart::outline`: one
//! outline for the pointer, a finger and the keyboard alike).

#[cfg(target_arch = "wasm32")]
use super::View;
use crate::mesh::{DIM_FLOOR, FLOW_DIM_FLOOR, Focus, POINT_DIM_FLOOR, layer_at};
use richview_chart::geometry::{Geometry, Item, Rect, Role};
use richview_chart::hit::Target;

/// The frame ring's width, the room it keeps from text, and where it sits by default: its
/// outer edge 6 px outside the frame, so it starts 4 px out.
const FRAME_RING: f64 = 2.0;
const TEXT_ROOM: f64 = 3.0;
const FRAME_RING_INSET: f64 = -6.0;

/// Place the frame ring on keyboard arrival, and mark the frame while an arrow key has a mark
/// selected: the mark's outline replaces the frame's ring then (`data-rv-selected`).
#[cfg(target_arch = "wasm32")]
pub(super) fn frame_ring(v: &View) {
    place_frame_ring(v);
    let selected = v.target.is_some() && v.keyed;
    if v.frame.has_attribute("data-rv-selected") != selected {
        let _ = if selected {
            v.frame.set_attribute("data-rv-selected", "")
        } else {
            v.frame.remove_attribute("data-rv-selected")
        };
    }
}

/// Set the frame ring's four insets, once per layout: the geometry's text and the size are the
/// key, so a redraw that moves nothing measures nothing.
#[cfg(target_arch = "wasm32")]
fn place_frame_ring(v: &View) {
    let margins = text_margins(&v.geometry);
    let key = format!(
        "{:.1} {:.1} {}",
        v.geometry.width,
        v.geometry.height,
        margins.map(|m| format!("{m:.1}")).join(" ")
    );
    if v.frame.get_attribute("data-rv-ring").as_deref() == Some(key.as_str()) {
        return;
    }
    let room = page_text_room(&v.figure, &v.frame);
    let style = v.frame.style();
    for (side, inset) in ["top", "right", "bottom", "left"]
        .into_iter()
        .zip(frame_ring_insets(margins, room))
    {
        let _ = style.set_property(&format!("--rv-ring-{side}"), &format!("{inset:.1}px"));
    }
    let _ = v.frame.set_attribute("data-rv-ring", &key);
}

/// How far the figure's visible text outside the frame (title, legend, method note) keeps
/// from each side of the frame, top, right, bottom and left; a side with no text is unbounded.
#[cfg(target_arch = "wasm32")]
fn page_text_room(figure: &web_sys::Element, frame: &web_sys::HtmlElement) -> [f64; 4] {
    use wasm_bindgen::JsCast;
    let mut room = [f64::INFINITY; 4];
    let Ok(nodes) = figure.query_selector_all("*") else {
        return room;
    };
    let f = frame.get_bounding_client_rect();
    let style_of = |e: &web_sys::Element| {
        web_sys::window().and_then(|w| w.get_computed_style(e).ok().flatten())
    };
    // Text nobody sees, such as an action's tooltip before its button is hovered.
    let hidden = |element: &web_sys::Element| {
        let mut at = Some(element.clone());
        while let Some(e) = at {
            if let Some(style) = style_of(&e)
                && (style.get_property_value("opacity").as_deref() == Ok("0")
                    || style.get_property_value("visibility").as_deref() == Ok("hidden"))
            {
                return true;
            }
            if &e == figure {
                break;
            }
            at = e.parent_element();
        }
        false
    };
    for i in 0..nodes.length() {
        let Some(element) = nodes
            .item(i)
            .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
        else {
            continue;
        };
        // A script, style or template draws no text; the chart's payload script holds all its
        // rows, and reading it on every zoom step copied them into Wasm each time.
        if frame.contains(Some(element.as_ref()))
            || matches!(
                element.local_name().as_str(),
                "script" | "style" | "template"
            )
        {
            continue;
        }
        let children = element.child_nodes();
        let has_text = (0..children.length()).any(|k| {
            children.item(k).is_some_and(|n| {
                n.node_type() == web_sys::Node::TEXT_NODE
                    && n.text_content().is_some_and(|t| !t.trim().is_empty())
            })
        });
        if !has_text || hidden(&element) {
            continue;
        }
        let rects = element.get_client_rects();
        for k in 0..rects.length() {
            let Some(r) = rects.item(k) else { continue };
            if r.width() <= 0.0 || r.height() <= 0.0 {
                continue;
            }
            let across = r.right() > f.left() && r.left() < f.right();
            let along = r.bottom() > f.top() && r.top() < f.bottom();
            for (side, beside, gap) in [
                (0, across, f.top() - r.bottom()),
                (1, along, r.left() - f.right()),
                (2, across, r.top() - f.bottom()),
                (3, along, f.left() - r.right()),
            ] {
                if beside && gap >= -0.5 {
                    room[side] = room[side].min(gap.max(0.0));
                }
            }
        }
    }
    room
}

/// How far the geometry's text keeps from each canvas edge, top, right, bottom and left; a
/// side without text is unbounded. Text past an edge is cut there, so it counts as at the edge.
fn text_margins(geometry: &Geometry) -> [f64; 4] {
    let mut margins = [f64::INFINITY; 4];
    for item in geometry.items() {
        let Item::Text(t) = item else { continue };
        let b = turned(t.bounds, [t.x, t.y], t.rotate);
        for (side, room) in [
            b.y,
            geometry.width - b.right(),
            geometry.height - b.bottom(),
            b.x,
        ]
        .into_iter()
        .enumerate()
        {
            margins[side] = margins[side].min(room.max(0.0));
        }
    }
    margins
}

/// The box `rect` covers once turned `degrees` clockwise around `anchor`.
fn turned(rect: Rect, anchor: [f64; 2], degrees: f64) -> Rect {
    if degrees == 0.0 {
        return rect;
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let corners = [
        [rect.x, rect.y],
        [rect.right(), rect.y],
        [rect.right(), rect.bottom()],
        [rect.x, rect.bottom()],
    ]
    .map(|[x, y]| {
        let (dx, dy) = (x - anchor[0], y - anchor[1]);
        [
            anchor[0] + dx * cos - dy * sin,
            anchor[1] + dx * sin + dy * cos,
        ]
    });
    let min = |axis: usize| {
        corners
            .iter()
            .map(|c| c[axis])
            .fold(f64::INFINITY, f64::min)
    };
    let max = |axis: usize| {
        corners
            .iter()
            .map(|c| c[axis])
            .fold(f64::NEG_INFINITY, f64::max)
    };
    Rect::new(min(0), min(1), max(0) - min(0), max(1) - min(1))
}

/// Where the frame ring's outer edge sits on each side, inward from the frame's edge (negative
/// is outside), given how far the canvas text keeps inside each edge (`margins`) and how far
/// the page's text keeps outside it (`room`). It stays 4 px outside where both allow, and
/// otherwise moves just far enough to keep 3 px from both; with no such place it splits the
/// difference.
fn frame_ring_insets(margins: [f64; 4], room: [f64; 4]) -> [f64; 4] {
    std::array::from_fn(|side| {
        let outermost = TEXT_ROOM - room[side];
        let innermost = margins[side] - TEXT_ROOM - FRAME_RING;
        if outermost <= innermost {
            FRAME_RING_INSET.clamp(outermost, innermost)
        } else {
            (outermost + innermost) / 2.0
        }
    })
}

/// The emphasis `target` asks for and what the rest keeps of its strength.
#[cfg(target_arch = "wasm32")]
pub(super) fn of(v: &View, target: Option<Target>) -> Option<(Focus, f32)> {
    if v.keyed && v.chart.block.kind.name() == "streamgraph" {
        return keyboard_series(&v.geometry, target?, v.pointer?)
            .map(|s| (Focus::Series(s), DIM_FLOOR));
    }
    let kind = v.chart.block.kind.name();
    if v.chart.block.stack
        && let Some(focus) = stacked(kind, &v.geometry, v.pointer, target)
    {
        return Some(focus);
    }
    select(kind, &v.geometry, v.pointer, target)
}

/// Whether the pointer picks a layer of this chart as it moves within one observation: a
/// streamgraph and a stacked area.
#[cfg(target_arch = "wasm32")]
pub(super) fn layered(v: &View) -> bool {
    richview_chart::interaction::layered(v.chart.block.kind.name(), v.chart.block.stack)
}

/// A stacked chart picks out a whole series, which a reader follows across the stacks: the
/// series of the hovered or selected segment of a bar, the layer under the pointer of an area.
fn stacked(
    kind: &str,
    geometry: &Geometry,
    pointer: Option<[f64; 2]>,
    target: Option<Target>,
) -> Option<(Focus, f32)> {
    let t = target?;
    let panel = geometry.panels.get(t.panel)?;
    if geometry.series.len() < 2 {
        return None;
    }
    match kind {
        "bar" => {
            let series = panel.observations.get(t.observation)?.series?;
            Some((
                Focus::SeriesOf {
                    series,
                    panel: t.panel,
                    observation: t.observation,
                },
                DIM_FLOOR,
            ))
        }
        "area" => layer_at(panel, pointer?).map(|series| (Focus::Series(series), DIM_FLOOR)),
        _ => None,
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn keyboard_series(geometry: &Geometry, target: Target, point: [f64; 2]) -> Option<usize> {
    geometry
        .panels
        .get(target.panel)?
        .observations
        .get(target.observation)?
        .dots
        .iter()
        .find(|dot| dot.at == point)
        .map(|dot| dot.series)
}

fn select(
    kind: &str,
    geometry: &Geometry,
    pointer: Option<[f64; 2]>,
    target: Option<Target>,
) -> Option<(Focus, f32)> {
    let t = target?;
    let panel = geometry.panels.get(t.panel)?;
    let o = geometry.observation(t.panel, t.observation)?;
    match kind {
        // A Sankey or alluvial ribbon or node takes the dark outline and the rest stays as
        // it is (`interaction::emphasis`); a flow chart keeps its hovered card.
        "flow"
            if !panel.items.iter().any(|item| {
                matches!(item,
                    Item::Area { role: Role::Mark, obs: Some(i), .. }
                        | Item::Rect { role: Role::Mark, obs: Some(i), .. } if *i == t.observation
                )
            }) =>
        {
            Some((
                Focus::Marks {
                    panel: t.panel,
                    keep: vec![t.observation],
                },
                FLOW_DIM_FLOOR,
            ))
        }
        // Keep the selected parallel-coordinate line while its neighbours step back.
        "parallel" => Some((
            Focus::Marks {
                panel: t.panel,
                keep: vec![t.observation],
            },
            DIM_FLOOR,
        )),
        // The mark's series among the others; marks of its own series stay, or every pointer
        // move along a series would flash the chart.
        "combo" if geometry.series.len() > 1 => {
            let mut series: Vec<_> = o
                .readout
                .lines
                .iter()
                .filter_map(|line| line.series)
                .collect();
            if let Some(own) = o.series
                && !series.contains(&own)
            {
                series.push(own);
            }
            (!series.is_empty()).then_some((Focus::SeriesSet(series), DIM_FLOOR))
        }
        // A 3-D bar's row is its series: the rows in front turn translucent and the selected
        // bar shows through them.
        kind @ ("scatter" | "bar3d" | "ribbon" | "chord" | "lollipop" | "waffle") => {
            let series = o.series?;
            let floor = if kind == "scatter" {
                POINT_DIM_FLOOR
            } else {
                DIM_FLOOR
            };
            if geometry.series.len() > 1 {
                Some((
                    Focus::SeriesOf {
                        series,
                        panel: t.panel,
                        observation: t.observation,
                    },
                    floor,
                ))
            } else {
                None
            }
        }
        // The layer under the pointer or keyboard's selected dot among the others.
        "streamgraph" => {
            let series = layer_at(panel, pointer?)?;
            Some((Focus::Series(series), DIM_FLOOR))
        }
        _ => None,
    }
}

/// Pick a streamgraph layer at `target`, starting at the top and retaining the nearest y when
/// moving across x. Up/down move through layers at that x.
#[cfg(any(target_arch = "wasm32", test))]
pub(super) fn keyboard_layer(
    geometry: &Geometry,
    target: Target,
    previous: Option<[f64; 2]>,
    direction: i32,
) -> Option<[f64; 2]> {
    let observation = geometry
        .panels
        .get(target.panel)?
        .observations
        .get(target.observation)?;
    let mut dots: Vec<_> = observation.dots.iter().map(|dot| dot.at).collect();
    dots.sort_by(|a, b| a[1].total_cmp(&b[1]));
    let nearest = previous.map_or(0, |point| {
        dots.iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| (a[1] - point[1]).abs().total_cmp(&(b[1] - point[1]).abs()))
            .map_or(0, |(index, _)| index)
    });
    let index = (nearest as i32 + direction).clamp(0, dots.len().saturating_sub(1) as i32) as usize;
    dots.get(index).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use richview_chart::block::ChartBlock;
    use richview_chart::geometry::{Item, Role, Targeting};
    use richview_chart::layout::{ChartTheme, Options, layout};

    fn chart(fixture: &str) -> Geometry {
        let input: serde_json::Value = serde_json::from_str(fixture).unwrap();
        layout(
            &ChartBlock::from_value(&input["spec"]).unwrap(),
            input["rows"].as_array().unwrap(),
            &ChartTheme::default(),
            &Options::default(),
        )
    }

    #[test]
    fn parallel_keeps_the_selected_line_and_dims_other_lines() {
        let g = chart(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../richview-chart/tests/fixtures/types/parallel.json"
        )));
        let (focus, floor) = select(
            "parallel",
            &g,
            None,
            Some(Target {
                panel: 0,
                observation: 0,
            }),
        )
        .expect("parallel has emphasis");
        assert_eq!(floor, DIM_FLOOR);
        let lines: Vec<_> = g.panels[0]
            .items
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    Item::Line {
                        role: Role::Mark,
                        obs: Some(_),
                        ..
                    }
                )
            })
            .collect();
        assert!(lines.len() > 1);
        assert!(lines.iter().any(|line| focus.keeps(0, line)));
        assert!(lines.iter().any(|line| !focus.keeps(0, line)));
        for line in lines {
            assert_eq!(
                focus.keeps(0, line),
                matches!(line, Item::Line { obs: Some(0), .. })
            );
        }
    }

    #[test]
    fn a_stacked_bar_segment_keeps_its_series_across_the_stacks() {
        let g = chart(
            r#"{"spec":{"type":"bar","title":"T","stack":true,"encoding":{"x":"m","y":"v","color":"s"}},"rows":[{"m":"Jul","v":28,"s":"Enterprise"},{"m":"Jul","v":11,"s":"Mid-market"},{"m":"Aug","v":34,"s":"Enterprise"},{"m":"Aug","v":16,"s":"Mid-market"}]}"#,
        );
        let panel = &g.panels[0];
        let observation = panel
            .observations
            .iter()
            .position(|o| o.series == Some(1))
            .expect("a segment of the second series");
        let target = Some(Target {
            panel: 0,
            observation,
        });
        let (focus, floor) =
            stacked("bar", &g, None, target).expect("a stacked bar follows its series");
        assert_eq!(floor, DIM_FLOOR);
        let segments: Vec<_> = panel
            .items
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    Item::Rect {
                        role: Role::Mark,
                        obs: Some(_),
                        ..
                    }
                )
            })
            .collect();
        assert_eq!(segments.len(), 4);
        for segment in segments {
            let Item::Rect { series, .. } = segment else {
                unreachable!()
            };
            assert_eq!(focus.keeps(0, segment), *series == Some(1));
        }
        // Bars that are not stacked take the ring alone, and one series has nothing to follow.
        assert_eq!(select("bar", &g, None, target), None);
        let alone = chart(
            r#"{"spec":{"type":"bar","title":"T","stack":true,"encoding":{"x":"m","y":"v"}},"rows":[{"m":"Jul","v":28},{"m":"Aug","v":34}]}"#,
        );
        assert_eq!(stacked("bar", &alone, None, target), None);
    }

    #[test]
    fn a_stacked_area_keeps_the_layer_under_the_pointer() {
        let g = chart(
            r#"{"spec":{"type":"area","title":"T","stack":true,"encoding":{"x":"d","y":"v","color":"s"}},"rows":[{"d":1,"v":30,"s":"free"},{"d":2,"v":10,"s":"free"},{"d":3,"v":30,"s":"free"},{"d":1,"v":20,"s":"paid"},{"d":2,"v":10,"s":"paid"},{"d":3,"v":25,"s":"paid"}]}"#,
        );
        let panel = &g.panels[0];
        let target = Some(Target {
            panel: 0,
            observation: 1,
        });
        let x = panel.observations[1].at[0];
        for series in 0..2 {
            let top = crate::mesh::layer_top(panel, series, x).expect("the layer's edge");
            assert_eq!(
                stacked("area", &g, Some([x, top + 3.0]), target),
                Some((Focus::Series(series), DIM_FLOOR))
            );
        }
        // Over no layer, and from the keyboard, every layer keeps its strength.
        assert_eq!(
            stacked("area", &g, Some([x, panel.plot.y + 2.0]), target),
            None
        );
        assert_eq!(stacked("area", &g, None, target), None);
    }

    #[test]
    fn streamgraph_keyboard_changes_layers_and_keeps_the_nearest_at_the_next_x() {
        let g = chart(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../richview-chart/tests/fixtures/types/streamgraph.json"
        )));
        let first = Target {
            panel: 0,
            observation: 5,
        };
        let next = Target {
            panel: 0,
            observation: 6,
        };
        let top = keyboard_layer(&g, first, None, 0).unwrap();
        let edge = Target {
            panel: 0,
            observation: 0,
        };
        let edge_point = keyboard_layer(&g, edge, None, 0).unwrap();
        assert!(
            keyboard_series(&g, edge, edge_point).is_some(),
            "the first x selects its layer even on the polygon edge"
        );
        assert_eq!(
            top[1],
            g.panels[0].observations[5]
                .dots
                .iter()
                .map(|d| d.at[1])
                .min_by(f64::total_cmp)
                .unwrap()
        );
        let lower = keyboard_layer(&g, first, Some(top), 1).unwrap();
        assert!(lower[1] > top[1]);
        assert_eq!(keyboard_layer(&g, first, Some(lower), -1), Some(top));
        let across = keyboard_layer(&g, next, Some(lower), 0).unwrap();
        assert!(
            g.panels[0].observations[6]
                .dots
                .iter()
                .all(|d| (across[1] - lower[1]).abs() <= (d.at[1] - lower[1]).abs())
        );
        assert!(select("streamgraph", &g, Some(top), Some(first)).is_some());
        assert_ne!(
            select("streamgraph", &g, Some(top), Some(first)),
            select("streamgraph", &g, Some(lower), Some(first))
        );
    }

    #[test]
    fn ribbon_keeps_its_group_and_dims_other_groups_to_twenty_percent() {
        let g = chart(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../richview-chart/tests/fixtures/types/ribbon.json"
        )));
        let panel = &g.panels[0];
        let target = Target {
            panel: 0,
            observation: 0,
        };
        let group = panel.observations[0].series.unwrap();
        let (focus, floor) =
            select("ribbon", &g, None, Some(target)).expect("ribbon emphasizes a group");
        assert_eq!(floor, 0.2);
        let marks: Vec<_> = panel
            .items
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    Item::Rect {
                        role: Role::Mark,
                        ..
                    } | Item::Area {
                        role: Role::Band,
                        ..
                    }
                )
            })
            .filter(|i| i.series().is_some())
            .collect();
        assert!(
            marks
                .iter()
                .any(|i| matches!(i, Item::Area { .. }) && i.series() == Some(group))
        );
        assert!(marks.iter().any(|i| i.series() != Some(group)));
        for item in marks {
            assert_eq!(focus.keeps(0, item), item.series() == Some(group));
        }
    }

    #[test]
    fn combo_keeps_every_readout_series_including_the_line() {
        let g = chart(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../richview-chart/tests/fixtures/types/combo.json"
        )));
        let panel = &g.panels[0];
        let target = Target {
            panel: 0,
            observation: 0,
        };
        let listed: Vec<_> = panel.observations[0]
            .readout
            .lines
            .iter()
            .filter_map(|l| l.series)
            .collect();
        assert!(listed.len() >= 2);
        let (focus, _) = select("combo", &g, None, Some(target)).unwrap();
        let line = panel.items.iter().find(|item| matches!(item, Item::Line { role: Role::Mark, series: Some(s), .. } if listed.contains(s))).expect("listed line exists");
        assert!(
            focus.keeps(0, line),
            "a series named in the readout stays at full strength"
        );
    }
    #[test]
    fn the_frame_ring_sits_four_pixels_out_unless_text_needs_it_elsewhere() {
        // Tick labels flush with the left edge, a 12 px foot, a legend 20 px above, a method
        // note flush below.
        let insets = frame_ring_insets(
            [1.5, 40.0, 12.0, 0.0],
            [20.0, f64::INFINITY, 0.0, f64::INFINITY],
        );
        assert_eq!(
            insets[0], FRAME_RING_INSET,
            "room on both sides keeps the 4 px offset"
        );
        assert_eq!(insets[1], FRAME_RING_INSET);
        assert_eq!(insets[3], FRAME_RING_INSET);
        assert_eq!(
            insets[2], TEXT_ROOM,
            "text flush below moves the ring 3 px inside"
        );
        for (inset, margin, room) in [(insets[0], 1.5, 20.0), (insets[2], 12.0, 0.0)] {
            assert!(
                margin - (inset + FRAME_RING) >= TEXT_ROOM,
                "3 px from the canvas text"
            );
            assert!(room + inset >= TEXT_ROOM, "3 px from the page's text");
        }
        // Text too close on both sides: the ring splits the difference.
        let squeezed = frame_ring_insets([1.0; 4], [4.0; 4]);
        assert_eq!(
            squeezed[0],
            (TEXT_ROOM - 4.0 + 1.0 - TEXT_ROOM - FRAME_RING) / 2.0
        );
    }

    #[test]
    fn a_rotated_label_counts_by_the_box_it_covers() {
        let b = turned(Rect::new(10.0, -8.0, 40.0, 10.0), [10.0, 0.0], -90.0);
        assert!((b.x - 2.0).abs() < 1e-9 && (b.w - 10.0).abs() < 1e-9);
        assert!((b.y + 40.0).abs() < 1e-9 && (b.h - 40.0).abs() < 1e-9);
        let g = chart(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../richview-chart/tests/fixtures/types/band.json"
        )));
        let margins = text_margins(&g);
        assert!(margins.iter().all(|m| *m >= 0.0 && m.is_finite()));
    }

    /// The bar3d fixture with its three rows of bars, or as one row without `color`.
    fn bar3d(rows: bool) -> Geometry {
        let mut input: serde_json::Value = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../richview-chart/tests/fixtures/types/bar3d.json"
        )))
        .unwrap();
        if !rows {
            input["spec"]["encoding"]
                .as_object_mut()
                .unwrap()
                .remove("color");
        }
        layout(
            &ChartBlock::from_value(&input["spec"]).unwrap(),
            input["rows"].as_array().unwrap(),
            &ChartTheme::default(),
            &Options::default(),
        )
    }

    #[test]
    fn a_selected_bar3d_bar_dims_the_other_rows_and_one_row_dims_nothing() {
        let g = bar3d(true);
        let panel = &g.panels[0];
        for (observation, o) in panel.observations.iter().enumerate() {
            let t = Target {
                panel: 0,
                observation,
            };
            let (focus, floor) =
                select("bar3d", &g, None, Some(t)).expect("the other rows step back");
            assert_eq!(floor, DIM_FLOOR);
            assert!(
                matches!(focus, Focus::SeriesOf { series, .. } if Some(series) == o.series),
                "bar3d {observation}: {focus:?}"
            );
            // Faces and their hairlines step back with their row; the box, ticks and labels stay.
            for item in &panel.items {
                assert_eq!(
                    focus.keeps(0, item),
                    item.series().is_none_or(|s| Some(s) == o.series),
                    "bar3d {observation}: {item:?}"
                );
            }
            assert!(
                panel
                    .items
                    .iter()
                    .any(|item| item.role() == Role::Grid && !focus.keeps(0, item)),
                "bar3d {observation}: the other rows' hairlines step back with their faces"
            );
        }
        let one = bar3d(false);
        let t = Target {
            panel: 0,
            observation: 0,
        };
        assert_eq!(select("bar3d", &one, None, Some(t)), None);
    }

    #[test]
    fn nearest_x_targeting_belongs_to_the_line_based_types_alone() {
        // The overlay draws one dot and ring for every nearest-x chart by the engine's rule, so
        // a chart that reads at the nearest x and is no line-based type would take no answer.
        use richview_chart::interaction::{LINE_BASED, is_line_based};
        let dir = format!(
            "{}/../../richview-chart/tests/fixtures/types",
            env!("CARGO_MANIFEST_DIR")
        );
        let mut line_based = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let kind = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let g = chart(&std::fs::read_to_string(&path).unwrap());
            for panel in &g.panels {
                assert_eq!(
                    panel.targeting == Targeting::NearestX,
                    is_line_based(&kind),
                    "{kind}"
                );
            }
            if is_line_based(&kind) {
                line_based.push(kind);
            }
        }
        // A line and an area have no fixture of their own.
        let rows = r#"[{"d":1,"v":30,"s":"free"},{"d":2,"v":10,"s":"free"},{"d":1,"v":20,"s":"paid"},{"d":2,"v":10,"s":"paid"}]"#;
        for kind in ["line", "area"] {
            let g = chart(&format!(
                r#"{{"spec":{{"type":"{kind}","title":"T","encoding":{{"x":"d","y":"v","color":"s"}}}},"rows":{rows}}}"#
            ));
            assert_eq!(g.panels[0].targeting, Targeting::NearestX, "{kind}");
            line_based.push(kind.to_owned());
        }
        line_based.sort();
        let mut named = LINE_BASED.map(String::from).to_vec();
        named.sort();
        assert_eq!(line_based, named, "every line-based type was laid out");
    }

    #[test]
    fn chord_keeps_the_selected_group_and_dims_the_others() {
        let g = chart(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../richview-chart/tests/fixtures/types/chord.json"
        )));
        let panel = &g.panels[0];
        let target = Target {
            panel: 0,
            observation: 0,
        };
        let selected = panel.observations[0].series.unwrap();
        let (focus, floor) =
            select("chord", &g, None, Some(target)).expect("chord emphasizes its group");
        assert_eq!(floor, 0.2);
        let marks: Vec<_> = panel
            .items
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    Item::Area {
                        role: Role::Mark,
                        series: Some(_),
                        ..
                    }
                )
            })
            .collect();
        assert!(marks.iter().any(|item| item.series() == Some(selected)));
        assert!(marks.iter().any(|item| item.series() != Some(selected)));
        for item in marks {
            assert_eq!(focus.keeps(0, item), item.series() == Some(selected));
        }
    }
}
