//! The outline a highlighted mark takes (FEA-CH-53 as DRAFT-37 amends it): one paper line under
//! one ink line, the same on every chart type and every style, for the pointer, the touch and the
//! keyboard alike. The engine's `interaction::outline` rule names its widths; this module follows
//! the marks' own paths with it and draws nothing else: no ring in the mark's colour, band, edge
//! or border.

use crate::color::parse;
use crate::geometry::{Cmd, Fill, Geometry, Item, Panel, Path, Rect, Rgba, Role, Shape, Stroke};
use crate::interaction::outline as rule;
use crate::layout::ChartTheme;

/// The filled data mark may be drawn whole at a plot axis.
pub fn dot(center: [f64; 2], level: f64, color: Rgba) -> Item {
    Item::Point {
        center,
        radius: 6.0 * (0.4 + 0.6 * level),
        shape: Shape::Circle,
        fill: Some(Fill::solid(color.with_alpha(color.alpha() * level))),
        stroke: None,
        role: Role::Annotation,
        series: None,
        obs: None,
    }
}

pub fn point_growth(kind: &str, sized: bool) -> f64 {
    match kind {
        "scatter" | "scatter3d" if sized => 0.25,
        "scatter" | "scatter3d" | "strip" | "qq" => 0.6,
        _ => 0.0,
    }
}

/// The style's two inks of the outline, resolved when laying out the chart: its text ink and its
/// paper.
pub struct OutlineInks {
    pub paper: Rgba,
    pub ink: Rgba,
}

impl OutlineInks {
    /// The inks of a chart drawn with `theme` on `geometry`'s background.
    pub fn new(theme: &ChartTheme, geometry: &Geometry) -> Self {
        Self {
            paper: geometry.background,
            ink: parse(&theme.ink).map_or(Rgba([0.5, 0.5, 0.5, 1.0]), |c| Rgba::from_oklch(c, 1.0)),
        }
    }

    /// The inks of a style's surface and text.
    pub fn of(paper: Rgba, ink: Rgba) -> Self {
        Self { paper, ink }
    }

    pub fn refresh(&mut self, theme: &ChartTheme, geometry: &Geometry) {
        *self = Self::new(theme, geometry);
    }
}

/// The ink line as it shows over the paper line under it: `INK_ALPHA` of the ink and the rest of
/// the paper, as one opaque colour. A stroke is drawn as quads and round joins that overlap, so a
/// translucent line would take its colour twice where they do; this one cannot. The paper line
/// under the ink line is opaque and holds it whole (`ink_gap` keeps the corners of a polygon
/// ring inside it, too), so the colour is the same wherever the ink lies.
pub fn baked_ink(inks: &OutlineInks) -> Rgba {
    let share = rule::INK_ALPHA as f32;
    let [ir, ig, ib, _] = inks.ink.0;
    let [pr, pg, pb, _] = inks.paper.0;
    Rgba([
        ir * share + pr * (1.0 - share),
        ig * share + pg * (1.0 - share),
        ib * share + pb * (1.0 - share),
        1.0,
    ])
}

/// How far the ring of a polygon mark's perpendicular offset reaches per unit of its circumradius.
fn inradius(shape: Shape) -> f64 {
    match shape {
        Shape::Circle | Shape::Plus | Shape::Cross => 1.0,
        Shape::Square => 0.85,
        Shape::Triangle => 0.48,
        Shape::Diamond => std::f64::consts::FRAC_1_SQRT_2,
    }
}

/// The gap at which the ink ring round a point of `shape` starts. The rings are the mark's shape
/// scaled out from its centre, so at a corner the ink ring's round join reaches further than the
/// paper ring's unless the ink ring's circumradius is no more than one step (the distance between
/// the two lines' middles) outside the paper ring's. For a circle this is `DOT_INK_GAP`.
fn ink_gap(shape: Shape) -> f64 {
    let paper_middle = rule::DOT_PAPER_GAP + rule::PAPER_WIDTH / 2.0;
    let ink_middle = rule::DOT_INK_GAP + rule::INK_WIDTH / 2.0;
    paper_middle - rule::INK_WIDTH / 2.0 + (ink_middle - paper_middle) * inradius(shape)
}

/// Where the paper between a hollow mark's own outline and the dark line ends.
const SEPARATOR: f64 = 1.75;

/// How far outside its edge a hollow mark takes its lines and band: a bar that is an outline
/// in its colour round a fill of paper, as a rising candle's body is. That outline is all the
/// colour the mark has, so the dark line goes round it, a paper line apart, and not over it.
fn hollow(mark: &Item, paper: Rgba) -> f64 {
    match mark {
        Item::Rect {
            fill,
            stroke: Some(stroke),
            ..
        } if fill.color.alpha() < 0.05 || (0..3).all(|k| (fill.color.0[k] - paper.0[k]).abs() < 0.02) => {
            stroke.width / 2.0 + SEPARATOR
        }
        _ => 0.0,
    }
}

/// The kinds whose marks are tiles that touch their neighbours or are set apart by thin gaps,
/// and the gauge's band: the outline follows the tiles the observation owns.
const TILED: [&str; 12] = [
    "icicle",
    "map",
    "heatmap",
    "calendar",
    "bin2d",
    "hexbin",
    "pivot",
    "surface",
    "histogram",
    "venn",
    "gauge",
    "bar3d",
];

/// The tiles a tiled chart outlines for `observation`: the bars and areas it owns, or a gauge's
/// band at the needle. None for an observation that is a point among the tiles, as a map's spot
/// is, which takes the outline of a point.
fn tiles<'a>(kind: &str, panel: &'a Panel, observation: usize) -> Option<Vec<&'a Item>> {
    if !TILED.contains(&kind) {
        return None;
    }
    if kind == "gauge" {
        return gauge_band(panel, observation).map(|band| vec![band]);
    }
    let owns = |obs: &Option<usize>, role: &Role| *role == Role::Mark && *obs == Some(observation);
    if panel
        .items
        .iter()
        .any(|item| matches!(item, Item::Point { obs, role, .. } if owns(obs, role)))
    {
        return None;
    }
    let tiles: Vec<&Item> = panel
        .items
        .iter()
        .filter(|item| {
            matches!(item,
                Item::Rect { obs, role, .. } | Item::Area { obs, role, .. } if owns(obs, role))
        })
        .collect();
    (!tiles.is_empty()).then_some(tiles)
}

/// A mark standing in for an observation that owns none, as a word's box or an arrow's place: the
/// box the layout gives it, or a disc at its position.
fn stand_in(panel: &Panel, observation: usize) -> Option<Item> {
    let o = panel.observations.get(observation)?;
    Some(match o.area {
        Some(area) => Item::Rect {
            rect: area,
            fill: Fill::solid(Rgba([0.0; 4])),
            stroke: None,
            radius: [0.0; 4],
            role: Role::Annotation,
            series: None,
            obs: None,
        },
        None => Item::Point {
            center: o.at,
            radius: o.radius.max(4.0),
            shape: Shape::Circle,
            fill: Some(Fill::solid(Rgba([0.0; 4]))),
            stroke: None,
            role: Role::Annotation,
            series: None,
            obs: None,
        },
    })
}

/// The outline of the marks `observation` owns at `level`, in drawing order: a paper line, then
/// an ink line over it. A tile that touches its neighbours takes it as a tile that gaps set apart
/// does; a line comes back in its own colour between its two lines as a casing; a hollow mark has
/// it a paper line apart. `None` only for an observation with no place on the chart, as a word
/// that found no room has none.
pub fn emphasised(kind: &str, panel: &Panel, observation: usize, inks: &OutlineInks, level: f64) -> Option<Vec<Item>> {
    dark_outline(kind, marks_of(kind, panel, observation)?, inks, level)
}

/// The marks the outline of `observation` follows: the tiles or marks it owns, or a stand-in.
fn marks_of(kind: &str, panel: &Panel, observation: usize) -> Option<Vec<Item>> {
    let mut marks: Vec<Item> = match tiles(kind, panel, observation) {
        Some(tiles) => tiles.into_iter().cloned().collect(),
        None => owned_marks(kind, panel, observation),
    };
    if marks.is_empty() {
        // A word that found no room has no box and no mark: the layout keeps it in the keyboard
        // order and its readout carries the focus, so nothing is outlined, not a disc in the
        // plot's corner where its position falls.
        if kind == "wordcloud" && panel.observations.get(observation)?.area.is_none() {
            return None;
        }
        marks.push(stand_in(panel, observation)?);
    }
    Some(marks)
}

/// The outline of the marks a chart's legend picks out, at `level`: every mark of `series`,
/// drawn as a hovered one is, or the line alone where the series is drawn as a line. A chart with more than `SERIES_MARKS` marks in the series keeps its
/// dimming alone, as a cloud of thousands of points would only turn to ink. `None` for a series
/// with no mark.
pub fn series_outlined(panel: &Panel, series: usize, inks: &OutlineInks, level: f64) -> Option<Vec<Item>> {
    let mut marks: Vec<Item> = panel
        .items
        .iter()
        .filter(|item| item.role() == Role::Mark && item.series() == Some(series) && !matches!(item, Item::Text(_)))
        .cloned()
        .collect();
    // A series drawn as a line is outlined along the line: its fill and the dots on its
    // observations would only crowd the casing.
    if marks.iter().any(|mark| matches!(mark, Item::Line { .. })) {
        marks.retain(|mark| matches!(mark, Item::Line { .. }));
    }
    if marks.is_empty() || marks.len() > SERIES_MARKS {
        return None;
    }
    dark_outline("", marks, inks, level)
}

/// The most marks a legend pick outlines; beyond it the series stands out by the others dimming.
const SERIES_MARKS: usize = 400;

/// The outline of one dot or mark the host draws itself, at `level`.
pub fn ring(mark: &Item, inks: &OutlineInks, level: f64, items: &mut Vec<Item>) {
    if let Some(drawn) = dark_outline("", vec![mark.clone()], inks, level) {
        items.extend(drawn);
    }
}

/// The paper line, then the ink line, along each of `marks` at `level`, in drawing order.
fn dark_outline(kind: &str, marks: Vec<Item>, inks: &OutlineInks, level: f64) -> Option<Vec<Item>> {
    if marks.is_empty() {
        return None;
    }
    if level <= 0.0 {
        return Some(Vec::new());
    }
    let (baked, paper) = (baked_ink(inks), inks.paper);
    let boxes = boxes(&marks);
    // A line inside the mark's own box, as a box plot's median is, takes nothing: its lines
    // would stripe the box's fill.
    let parts: Vec<(&Item, f64)> = marks
        .iter()
        .filter(|mark| !inside_box(kind, &boxes, mark))
        .map(|mark| (mark, hollow(mark, paper)))
        .collect();
    let mut items = Vec::new();
    // Paint each line across the whole mark before the next, so one part's paper line cannot
    // erase the ink line of the part it joins.
    for ink_line in [false, true] {
        let (color, dot_gap) = if ink_line {
            (baked.with_alpha(level), rule::DOT_INK_GAP)
        } else {
            (paper.with_alpha(level), rule::DOT_PAPER_GAP)
        };
        if one_path(kind, &parts) {
            let width = if ink_line { rule::INK_WIDTH } else { rule::PAPER_WIDTH };
            items.push(Item::Line {
                path: squares(&parts),
                stroke: Stroke::solid(color, width),
                role: Role::Annotation,
                series: None,
                obs: None,
            });
            continue;
        }
        for (mark, shift) in &parts {
            let width = match (mark, ink_line) {
                (Item::Line { stroke, .. }, true) => stroke.width + rule::LINE_INK_EXTRA,
                (Item::Line { stroke, .. }, false) => stroke.width + rule::LINE_PAPER_EXTRA,
                (_, true) => rule::INK_WIDTH,
                (_, false) => rule::PAPER_WIDTH,
            };
            let stroke = Stroke::solid(color, width);
            let gap = match mark {
                Item::Point { shape, .. } if ink_line => ink_gap(*shape),
                _ => dot_gap,
            };
            let mut drawn = match mark {
                Item::Rect { rect, .. } if *shift > 0.0 => {
                    let mut round = (*mark).clone();
                    if let Item::Rect { rect: moved, .. } = &mut round {
                        *moved = rect.inflate(*shift);
                    }
                    outline(&round, stroke, gap)
                }
                _ => outline(mark, stroke, gap),
            };
            // A casing is solid, whatever pattern the line it holds is drawn in: only the line's
            // own colour, drawn again over it, keeps the pattern.
            if let Item::Line { stroke, .. } = &mut drawn {
                stroke.dash.clear();
            }
            items.push(drawn);
        }
    }
    // A line part comes back in its own colour and width over its two lines.
    for (mark, _) in &parts {
        if let Item::Line { stroke, .. } = mark {
            items.push(outline(
                mark,
                Stroke {
                    color: stroke.color.with_alpha(stroke.color.alpha() * level),
                    ..stroke.clone()
                },
                0.0,
            ));
        }
    }
    Some(items)
}

/// Whether the outline of these marks is drawn as one path a line. A waffle's category owns up to
/// a hundred squares, and a stroke each costs a draw each in the renderer, for a mark that is one
/// outline to a reader: the squares come in one path with a closed subpath each.
fn one_path(kind: &str, parts: &[(&Item, f64)]) -> bool {
    kind == "waffle"
        && parts.len() > 1
        && parts
            .iter()
            .all(|(mark, shift)| matches!(mark, Item::Rect { .. }) && *shift == 0.0)
}

/// The squares of `parts` as one path, a closed subpath to a square with its rounded corners.
fn squares(parts: &[(&Item, f64)]) -> Path {
    let mut path = Path::new();
    for (mark, _) in parts {
        if let Item::Rect { rect, radius, .. } = mark {
            path.extend(&rounded_rect(*rect, *radius));
        }
    }
    path
}

/// The closed path round `rect`, its corners rounded by `radius`: top left, top right, bottom
/// right, bottom left.
fn rounded_rect(rect: Rect, [top_left, top_right, bottom_right, bottom_left]: [f64; 4]) -> Path {
    // How far a quarter circle's control points lie from its corner, as a share of its radius.
    const CONTROL: f64 = 1.0 - 0.552_284_749_830_793_4;
    let (left, top, right, bottom) = (rect.x, rect.y, rect.right(), rect.bottom());
    let mut path = Path::new();
    path.move_to([left + top_left, top]);
    path.line_to([right - top_right, top]);
    if top_right > 0.0 {
        path.curve_to(
            [right - CONTROL * top_right, top],
            [right, top + CONTROL * top_right],
            [right, top + top_right],
        );
    }
    path.line_to([right, bottom - bottom_right]);
    if bottom_right > 0.0 {
        path.curve_to(
            [right, bottom - CONTROL * bottom_right],
            [right - CONTROL * bottom_right, bottom],
            [right - bottom_right, bottom],
        );
    }
    path.line_to([left + bottom_left, bottom]);
    if bottom_left > 0.0 {
        path.curve_to(
            [left + CONTROL * bottom_left, bottom],
            [left, bottom - CONTROL * bottom_left],
            [left, bottom - bottom_left],
        );
    }
    path.line_to([left, top + top_left]);
    if top_left > 0.0 {
        path.curve_to(
            [left, top + CONTROL * top_left],
            [left + CONTROL * top_left, top],
            [left + top_left, top],
        );
    }
    path.close();
    path
}

/// What a hovered scatter point or its kin does: it grows while its outline follows the resized
/// mark, a disc of paper below it so its translucent fill does not double over the original.
/// Nothing for a type whose points keep their size.
pub fn grown_points(
    kind: &str,
    panel: &Panel,
    observation: usize,
    surface: Rgba,
    level: f64,
    sized: bool,
) -> Vec<Item> {
    let growth = point_growth(kind, sized);
    if growth <= 0.0 || level <= 0.0 {
        return Vec::new();
    }
    let mut grown = Vec::new();
    for mut mark in owned_marks(kind, panel, observation) {
        if let Item::Point { center, radius, .. } = &mut mark {
            *radius *= 1.0 + growth * level;
            grown.push(Item::Point {
                center: *center,
                radius: *radius,
                shape: Shape::Circle,
                fill: Some(Fill::solid(surface.with_alpha(surface.alpha() * level))),
                stroke: None,
                role: Role::Annotation,
                series: None,
                obs: None,
            });
            let mut copy = mark.clone();
            if let Item::Point { role, .. } = &mut copy {
                *role = Role::Annotation;
            }
            grown.push(copy);
        }
    }
    grown
}

/// The marks that an observation's feedback follows, a candlestick's wick cut to its ends.
fn owned_marks(kind: &str, panel: &Panel, observation: usize) -> Vec<Item> {
    let line = if matches!(kind, "network" | "parallel" | "flow") {
        panel.items.iter().find(|item| {
            matches!(item,
                Item::Line { role: Role::Mark, obs: Some(index), .. } if *index == observation
            )
        })
    } else {
        None
    };
    let mut marks: Vec<Item> = panel
        .items
        .iter()
        .filter(|mark| match mark {
            Item::Rect { obs, role, .. }
            | Item::Line { obs, role, .. }
            | Item::Area { obs, role, .. }
            | Item::Point { obs, role, .. } => *role == Role::Mark && *obs == Some(observation),
            Item::Text(_) => false,
        })
        .filter(|mark| line.is_none_or(|line| std::ptr::eq(*mark, line)))
        // Grouped observations can own many shapes; existing single-shape families keep
        // their established selection, including the three components of an OHLC glyph.
        .take(match kind {
            "bar" | "combo" | "dumbbell" | "waffle" | "lollipop" | "boxplot" | "candlestick" | "interval"
            | "pareto" | "dotplot" => usize::MAX,
            "ohlc" => 3,
            _ => 1,
        })
        .cloned()
        .collect();
    // The body is painted over the middle of a candlestick's wick. Keep its feedback
    // on the exposed ends too, so the overlay does not draw through the body's fill.
    if kind == "candlestick"
        && let Some(body) = marks.iter().find_map(|mark| match mark {
            Item::Rect { rect, .. } => Some(*rect),
            _ => None,
        })
    {
        for mark in &mut marks {
            if let Item::Line { path, .. } = mark {
                *path = exposed_wick(path, body);
            }
        }
    }
    marks
}

/// The boxes among `marks` that may enclose a line of the same mark.
fn boxes(marks: &[Item]) -> Vec<Rect> {
    marks
        .iter()
        .filter_map(|m| match m {
            Item::Rect { rect, .. } => Some(rect.inflate(0.5)),
            _ => None,
        })
        .collect()
}

/// Whether `mark` is a line inside its own mark's box, as a boxplot's median is.
fn inside_box(kind: &str, boxes: &[Rect], mark: &Item) -> bool {
    match mark {
        Item::Line { path, .. } if matches!(kind, "boxplot" | "candlestick" | "interval") => {
            path.bounds().is_some_and(|b| {
                boxes
                    .iter()
                    .any(|r| r.contains([b.x, b.y]) && r.contains([b.right(), b.bottom()]))
            })
        }
        _ => false,
    }
}

/// Find the band at the needle without changing the gauge's larger pointer target.
fn gauge_band(panel: &Panel, observation: usize) -> Option<&Item> {
    let point = panel.observations.get(observation)?.at;
    let mut track = None;
    let mut best: Option<(&Item, bool, f64)> = None;
    for item in &panel.items {
        match item {
            Item::Area { role: Role::Band, .. } if track.is_none() => track = Some(item),
            Item::Area {
                path, role: Role::Mark, ..
            } if track.is_some() => {
                let (inside, distance) = path_distance(path, point);
                let replace = best.is_none_or(|(_, was_inside, old)| {
                    (inside && !was_inside) || (inside == was_inside && distance <= old + 0.1)
                });
                if replace {
                    best = Some((item, inside, distance));
                }
            }
            Item::Line { role: Role::Mark, .. } if track.is_some() => break,
            _ => {}
        }
    }
    best.map(|(item, _, _)| item).or(track)
}

/// Whether a point lies in a filled path and its distance to the path's boundary.
fn path_distance(path: &Path, point: [f64; 2]) -> (bool, f64) {
    let mut inside = false;
    let mut distance = f64::INFINITY;
    for ring in path.flatten(0.25) {
        for pair in ring.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let edge = [b[0] - a[0], b[1] - a[1]];
            let length = edge[0] * edge[0] + edge[1] * edge[1];
            let t = if length > 0.0 {
                (((point[0] - a[0]) * edge[0] + (point[1] - a[1]) * edge[1]) / length).clamp(0.0, 1.0)
            } else {
                0.0
            };
            distance = distance.min((a[0] + t * edge[0] - point[0]).hypot(a[1] + t * edge[1] - point[1]));
            if (a[1] > point[1]) != (b[1] > point[1])
                && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0]
            {
                inside = !inside;
            }
        }
    }
    (inside, distance)
}

/// Keep only the two ends of an axis-aligned wick that are outside the candle body.
fn exposed_wick(path: &Path, body: Rect) -> Path {
    let [Cmd::M { p: a }, Cmd::L { p: b }] = path.cmds.as_slice() else {
        return path.clone();
    };
    let vertical = (a[0] - b[0]).abs() < 1e-9;
    let horizontal = (a[1] - b[1]).abs() < 1e-9;
    if !vertical && !horizontal {
        return path.clone();
    }
    let (axis, low_edge, high_edge) = if vertical {
        (1, body.y, body.bottom())
    } else {
        (0, body.x, body.right())
    };
    let low = a[axis].min(b[axis]);
    let high = a[axis].max(b[axis]);
    let point = |value| {
        let mut p = *a;
        p[axis] = value;
        p
    };
    let mut result = Path::new();
    if low < low_edge {
        result.move_to(point(low));
        result.line_to(point(high.min(low_edge)));
    }
    if high > high_edge {
        result.move_to(point(low.max(high_edge)));
        result.line_to(point(high));
    }
    result
}

/// Trace a mark’s shape, keeping point contours beyond the original marker.
fn outline(mark: &Item, mut stroke: Stroke, point_gap: f64) -> Item {
    match mark {
        Item::Rect { rect, radius, .. } => Item::Rect {
            rect: *rect,
            fill: Fill::solid(Rgba([0.0; 4])),
            stroke: Some(stroke),
            radius: *radius,
            role: Role::Annotation,
            series: None,
            obs: None,
        },
        Item::Line {
            path, stroke: original, ..
        } => {
            stroke.cap = original.cap;
            stroke.dash = original.dash.clone();
            Item::Line {
                path: path.clone(),
                stroke,
                role: Role::Annotation,
                series: None,
                obs: None,
            }
        }
        Item::Area { path, .. } => Item::Line {
            path: path.clone(),
            stroke,
            role: Role::Annotation,
            series: None,
            obs: None,
        },
        Item::Point {
            center,
            radius,
            shape,
            stroke: original,
            ..
        } => {
            let original_half = original.as_ref().map_or(0.0, |s| s.width / 2.0);
            // Leave the original mark and its stroke untouched.
            if matches!(shape, Shape::Plus | Shape::Cross) {
                return cross_ring(*center, *radius, *shape, original_half, point_gap, stroke);
            }
            let inradius = inradius(*shape);
            Item::Point {
                center: *center,
                radius: radius + (original_half + point_gap + stroke.width / 2.0) / inradius,
                shape: *shape,
                fill: None,
                stroke: Some(stroke),
                role: Role::Annotation,
                series: None,
                obs: None,
            }
        }
        Item::Text(_) => unreachable!("only owned marks have contours"),
    }
}

/// Draw the outside of a stroked plus or cross without painting either original bar.
fn cross_ring(center: [f64; 2], radius: f64, shape: Shape, original_half: f64, gap: f64, stroke: Stroke) -> Item {
    let rotated = shape == Shape::Cross;
    let reach = if rotated {
        radius * 0.75 * std::f64::consts::SQRT_2
    } else {
        radius
    };
    let mut path = Path::new();
    for offset in [gap + stroke.width, gap] {
        let half = original_half + offset;
        let end = reach + offset;
        let points = [
            [-half, -end],
            [half, -end],
            [half, -half],
            [end, -half],
            [end, half],
            [half, half],
            [half, end],
            [-half, end],
            [-half, half],
            [-end, half],
            [-end, -half],
            [-half, -half],
        ];
        for (i, [x, y]) in points.into_iter().enumerate() {
            let [x, y] = if rotated {
                [
                    (x - y) * std::f64::consts::FRAC_1_SQRT_2,
                    (x + y) * std::f64::consts::FRAC_1_SQRT_2,
                ]
            } else {
                [x, y]
            };
            let point = [center[0] + x, center[1] + y];
            if i == 0 {
                path.move_to(point);
            } else {
                path.line_to(point);
            }
        }
        path.close();
    }
    Item::Area {
        path,
        fill: Fill::solid(stroke.color),
        role: Role::Annotation,
        series: None,
        obs: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::ChartBlock;
    use crate::layout::{ChartTheme, Options, layout};

    macro_rules! fixtures {
        ($($name:literal),* $(,)?) => {
            [$(($name, include_str!(concat!(
                "../tests/fixtures/types/", $name, ".json"
            )))),*]
        };
    }

    /// One fixture of every chart type that has one; the others are written below.
    const TYPES: [(&str, &str); 47] = fixtures![
        "alluvial",
        "band",
        "bar3d",
        "bin2d",
        "bullet",
        "calendar",
        "candlestick",
        "chord",
        "combo",
        "contour",
        "density",
        "dotplot",
        "dumbbell",
        "ecdf",
        "flow",
        "funnel",
        "gantt",
        "gauge",
        "hexbin",
        "icicle",
        "lollipop",
        "map",
        "network",
        "ohlc",
        "packed-bubble",
        "parallel",
        "pareto",
        "pivot",
        "qq",
        "radar",
        "ribbon",
        "rose",
        "sankey",
        "scatter3d",
        "splom",
        "streamgraph",
        "strip",
        "sunburst",
        "surface",
        "tree",
        "treemap",
        "vector",
        "venn",
        "violin",
        "waffle",
        "waterfall",
        "wordcloud",
    ];
    const BOXPLOT: &str = r#"{"spec":{"type":"boxplot","title":"T","encoding":{"x":"k","y":"v"}},"rows":[{"k":"a","v":1},{"k":"a","v":2},{"k":"a","v":3},{"k":"a","v":4},{"k":"a","v":50},{"k":"b","v":2},{"k":"b","v":3}]}"#;
    const INTERVAL: &str = r#"{"spec":{"type":"interval","title":"T","encoding":{"x":"k","y":"v","lower":"lo","upper":"hi"}},"rows":[{"k":"a","v":2,"lo":1,"hi":3},{"k":"b","v":4,"lo":3,"hi":5}]}"#;
    const PIE: &str = r#"{"spec":{"type":"pie","title":"T","encoding":{"x":"c","y":"v"}},"rows":[{"c":"a","v":2},{"c":"b","v":3},{"c":"c","v":5}]}"#;
    const HEATMAP: &str = r#"{"spec":{"type":"heatmap","title":"T","encoding":{"x":"hour","y":"day","color":"value"}},"rows":[{"hour":"9","day":"Mon","value":2},{"hour":"12","day":"Mon","value":4},{"hour":"9","day":"Tue","value":3}]}"#;
    const HISTOGRAM: &str = r#"{"spec":{"type":"histogram","title":"T","encoding":{"x":"v"}},"rows":[{"v":1},{"v":2},{"v":2},{"v":3},{"v":3},{"v":3},{"v":7},{"v":8},{"v":9}]}"#;
    const BARS: &str = r#"{"spec":{"type":"bar","title":"T","encoding":{"x":"k","y":"v","color":"g"}},"rows":[{"k":"a","g":"x","v":2},{"k":"a","g":"y","v":3},{"k":"b","g":"x","v":4},{"k":"b","g":"y","v":1}]}"#;
    const LINES: &str = r#"{"spec":{"type":"line","title":"T","encoding":{"x":"k","y":"v","color":"g"}},"rows":[{"k":"a","g":"x","v":2},{"k":"b","g":"x","v":3},{"k":"a","g":"y","v":4},{"k":"b","g":"y","v":1}]}"#;
    const SCATTER: &str = r#"{"spec":{"type":"scatter","title":"T","encoding":{"x":"a","y":"b"}},"rows":[{"a":1,"b":2},{"a":2,"b":3},{"a":3,"b":1}]}"#;

    fn every_fixture() -> Vec<(&'static str, &'static str)> {
        let mut all = TYPES.to_vec();
        all.extend([
            ("boxplot", BOXPLOT),
            ("interval", INTERVAL),
            ("pie", PIE),
            ("heatmap", HEATMAP),
            ("histogram", HISTOGRAM),
            ("bar", BARS),
            ("line", LINES),
            ("scatter", SCATTER),
        ]);
        all
    }

    fn laid_out(fixture: &str) -> Geometry {
        let input: serde_json::Value = serde_json::from_str(fixture).unwrap();
        layout(
            &ChartBlock::from_value(&input["spec"]).unwrap(),
            input["rows"].as_array().unwrap(),
            &ChartTheme::default(),
            &Options::default(),
        )
    }

    /// The colour a drawn item paints in.
    fn colour(item: &Item) -> Rgba {
        match item {
            Item::Rect { stroke: Some(s), .. } | Item::Point { stroke: Some(s), .. } | Item::Line { stroke: s, .. } => {
                s.color
            }
            Item::Area { fill, .. } => fill.color,
            other => panic!("an outline draws strokes and fills only: {other:?}"),
        }
    }

    #[test]
    fn every_type_outlines_every_observation_with_the_paper_line_and_the_ink_line_only() {
        for (kind, fixture) in every_fixture() {
            let geometry = laid_out(fixture);
            let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
            let (paper, ink) = (inks.paper, baked_ink(&inks));
            let mut answered = 0;
            for panel in &geometry.panels {
                for index in 0..panel.observations.len() {
                    let drawn = emphasised(kind, panel, index, &inks, 1.0)
                        .unwrap_or_else(|| panic!("{kind} observation {index} has no outline"));
                    assert!(!drawn.is_empty(), "{kind} observation {index}");
                    // A line comes back in its own colour between its lines; nothing else is
                    // in a colour of the mark's: no ring, band, edge or glow.
                    let own: Vec<Rgba> = owned_marks(kind, panel, index)
                        .iter()
                        .filter_map(|mark| match mark {
                            Item::Line { stroke, .. } => Some(stroke.color),
                            _ => None,
                        })
                        .collect();
                    for item in &drawn {
                        let painted = colour(item);
                        assert!(
                            painted == paper || painted == ink || own.contains(&painted),
                            "{kind} observation {index} draws {painted:?}: {item:?}"
                        );
                    }
                    assert_eq!(
                        emphasised(kind, panel, index, &inks, 0.0),
                        Some(Vec::new()),
                        "{kind} observation {index} leaves nothing at rest"
                    );
                    answered += 1;
                }
            }
            assert!(answered > 0, "{kind} has no observation to outline");
        }
    }

    #[test]
    fn a_mark_takes_a_paper_line_then_an_ink_line_and_no_band() {
        let geometry = laid_out(include_str!("../tests/fixtures/types/funnel.json"));
        let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
        let panel = &geometry.panels[0];
        let Item::Rect { rect, .. } = &owned_marks("funnel", panel, 1)[0] else {
            panic!("a funnel stage is a bar")
        };
        let lined = emphasised("funnel", panel, 1, &inks, 1.0).unwrap();
        let [paper, ink] = lined.as_slice() else {
            panic!("a paper line and an ink line: {lined:?}")
        };
        for (line, stroke) in [
            (paper, Stroke::solid(inks.paper, rule::PAPER_WIDTH)),
            (ink, Stroke::solid(baked_ink(&inks), rule::INK_WIDTH)),
        ] {
            assert!(
                matches!(line, Item::Rect { rect: r, stroke: Some(s), .. } if r == rect && *s == stroke),
                "{line:?}"
            );
        }
    }

    #[test]
    fn a_waffles_category_outlines_as_one_path_a_line() {
        let geometry = laid_out(include_str!("../tests/fixtures/types/waffle.json"));
        let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
        let panel = &geometry.panels[0];
        let mut checked = 0;
        for index in 0..panel.observations.len() {
            let squares = owned_marks("waffle", panel, index);
            let lined = emphasised("waffle", panel, index, &inks, 1.0).unwrap();
            if squares.len() < 2 {
                continue;
            }
            // A paper line, then an ink line: one item each, whatever the squares.
            let [paper, ink] = lined.as_slice() else {
                panic!(
                    "observation {index} owns {} squares and draws {} items",
                    squares.len(),
                    lined.len()
                )
            };
            for (line, stroke) in [
                (paper, Stroke::solid(inks.paper, rule::PAPER_WIDTH)),
                (ink, Stroke::solid(baked_ink(&inks), rule::INK_WIDTH)),
            ] {
                let Item::Line { path, stroke: s, .. } = line else {
                    panic!("a path: {line:?}")
                };
                assert_eq!(*s, stroke, "observation {index}");
                // A closed subpath to a square, and every square within the path's reach.
                let subpaths = path.cmds.iter().filter(|c| matches!(c, Cmd::M { .. })).count();
                assert_eq!(subpaths, squares.len(), "observation {index}");
                let reach = path.bounds().unwrap();
                for square in &squares {
                    let Item::Rect { rect, .. } = square else {
                        panic!("a square: {square:?}")
                    };
                    assert!(reach.contains([rect.x, rect.y]) && reach.contains([rect.right(), rect.bottom()]));
                }
            }
            checked += 1;
        }
        assert!(checked > 0, "the fixture has a category of several squares");
    }

    #[test]
    fn a_dot_keeps_a_paper_gap_inside_its_ink_ring() {
        let geometry = laid_out(SCATTER);
        let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
        let mut items = Vec::new();
        ring(
            &dot([40.0, 50.0], 1.0, Rgba([0.2, 0.4, 0.9, 1.0])),
            &inks,
            1.0,
            &mut items,
        );
        let [paper, ink] = items.as_slice() else {
            panic!("a paper ring and an ink ring: {items:?}")
        };
        let reach = |item: &Item| match item {
            Item::Point {
                radius,
                stroke: Some(s),
                ..
            } => (radius - 6.0 - s.width / 2.0, s.width),
            other => panic!("a ring: {other:?}"),
        };
        let (paper_gap, paper_width) = reach(paper);
        let (ink_gap, ink_width) = reach(ink);
        assert_eq!((paper_gap, paper_width), (rule::DOT_PAPER_GAP, rule::PAPER_WIDTH));
        assert_eq!((ink_gap, ink_width), (rule::DOT_INK_GAP, rule::INK_WIDTH));
        // The ink ring lies on the paper line's outer part, with a paper gap to the dot.
        assert!(ink_gap > paper_gap && ink_gap + ink_width <= paper_gap + paper_width + 1e-9);
    }

    #[test]
    fn a_whisker_comes_back_in_its_own_colour_and_the_median_takes_nothing() {
        let geometry = laid_out(BOXPLOT);
        let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
        let panel = &geometry.panels[0];
        let marks = owned_marks("boxplot", panel, 0);
        let boxes = boxes(&marks);
        let median = marks
            .iter()
            .find_map(|mark| match mark {
                Item::Line { path, .. } if inside_box("boxplot", &boxes, mark) => Some(path.clone()),
                _ => None,
            })
            .expect("a boxplot draws its median inside the box");
        let parts: Vec<&Item> = marks
            .iter()
            .filter(|mark| !inside_box("boxplot", &boxes, mark))
            .collect();
        let whiskers = parts.iter().filter(|mark| matches!(mark, Item::Line { .. })).count();
        let lined = emphasised("boxplot", panel, 0, &inks, 1.0).unwrap();
        assert_eq!(lined.len(), 2 * parts.len() + whiskers);
        assert!(
            !lined
                .iter()
                .any(|item| matches!(item, Item::Line { path, .. } if *path == median)),
            "the median takes nothing inside its own box"
        );
        for (mark, redrawn) in parts
            .iter()
            .filter(|mark| matches!(mark, Item::Line { .. }))
            .zip(&lined[2 * parts.len()..])
        {
            let (
                Item::Line {
                    path: a, stroke: own, ..
                },
                Item::Line { path: b, stroke, .. },
            ) = (mark, redrawn)
            else {
                panic!("a whisker is a line")
            };
            assert!(a == b && stroke == own);
        }
        // Its paper line and its ink line are wider than the whisker, as a casing is.
        let widths: Vec<(f64, f64, f64)> = parts
            .iter()
            .zip(0..)
            .filter_map(|(mark, i)| match (mark, &lined[i], &lined[parts.len() + i]) {
                (Item::Line { stroke: own, .. }, Item::Line { stroke: paper, .. }, Item::Line { stroke: ink, .. }) => {
                    Some((own.width, paper.width, ink.width))
                }
                _ => None,
            })
            .collect();
        assert!(!widths.is_empty());
        for (own, paper, ink) in widths {
            assert_eq!(paper, own + rule::LINE_PAPER_EXTRA);
            assert_eq!(ink, own + rule::LINE_INK_EXTRA);
        }
    }

    #[test]
    fn a_hollow_candle_keeps_its_own_outline_inside_the_ink_line() {
        let geometry = laid_out(include_str!("../tests/fixtures/types/candlestick.json"));
        let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
        let panel = &geometry.panels[0];
        let mut seen = [false; 2];
        for index in 0..panel.observations.len() {
            let marks = owned_marks("candlestick", panel, index);
            let Some(body) = marks.iter().find(|mark| matches!(mark, Item::Rect { .. })) else {
                continue;
            };
            let Item::Rect { rect, stroke, .. } = body else {
                unreachable!()
            };
            let shift = hollow(body, inks.paper);
            // A rising candle is an outline round paper; a falling one is filled.
            assert_eq!(shift > 0.0, stroke.is_some(), "candle {index}");
            if let Some(own) = stroke {
                assert!((shift - own.width / 2.0 - SEPARATOR).abs() < 1e-9);
            }
            seen[usize::from(shift > 0.0)] = true;
            let drawn = emphasised("candlestick", panel, index, &inks, 1.0).unwrap();
            let lines: Vec<&Rect> = drawn
                .iter()
                .filter_map(|item| match item {
                    Item::Rect {
                        rect, stroke: Some(_), ..
                    } => Some(rect),
                    _ => None,
                })
                .collect();
            assert_eq!(lines, [&rect.inflate(shift), &rect.inflate(shift)]);
        }
        assert_eq!(seen, [true, true], "the fixture has a candle of each kind");
    }

    #[test]
    fn candlestick_wick_feedback_stays_outside_the_body() {
        let body = Rect::new(10.0, 20.0, 8.0, 12.0);
        for (wick, expected) in [
            (
                Path::polyline(&[[14.0, 10.0], [14.0, 40.0]]),
                vec![vec![[14.0, 10.0], [14.0, 20.0]], vec![[14.0, 32.0], [14.0, 40.0]]],
            ),
            (
                Path::polyline(&[[0.0, 26.0], [25.0, 26.0]]),
                vec![vec![[0.0, 26.0], [10.0, 26.0]], vec![[18.0, 26.0], [25.0, 26.0]]],
            ),
        ] {
            assert_eq!(exposed_wick(&wick, body).flatten(0.5), expected);
        }
    }

    #[test]
    fn tiles_that_touch_take_the_paper_line_too_and_only_their_own() {
        let geometry = laid_out(HEATMAP);
        let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
        let panel = &geometry.panels[0];
        for index in 0..panel.observations.len() {
            let own = tiles("heatmap", panel, index).expect("a heatmap cell is a tile");
            let drawn = emphasised("heatmap", panel, index, &inks, 1.0).unwrap();
            assert_eq!(drawn.len(), 2 * own.len(), "cell {index}");
            let rects: Vec<&Rect> = own
                .iter()
                .map(|tile| match tile {
                    Item::Rect { rect, .. } => rect,
                    other => panic!("a cell is a rectangle: {other:?}"),
                })
                .collect();
            for item in &drawn {
                assert!(
                    matches!(item, Item::Rect { rect, .. } if rects.contains(&rect)),
                    "cell {index} outlines only itself: {item:?}"
                );
            }
        }
    }

    #[test]
    fn a_word_or_an_arrow_with_no_mark_takes_the_outline_of_its_box_or_place() {
        for kind in ["wordcloud", "vector", "radar", "contour"] {
            let fixture = TYPES.iter().find(|(name, _)| *name == kind).unwrap().1;
            let geometry = laid_out(fixture);
            let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
            let panel = &geometry.panels[0];
            let bare: Vec<usize> = (0..panel.observations.len())
                .filter(|index| owned_marks(kind, panel, *index).is_empty())
                .collect();
            for index in bare {
                let drawn = emphasised(kind, panel, index, &inks, 1.0).unwrap();
                match panel.observations[index].area {
                    Some(area) => assert!(
                        matches!(&drawn[0], Item::Rect { rect, .. } if *rect == area),
                        "{kind} {index}"
                    ),
                    None => assert!(matches!(&drawn[0], Item::Point { .. }), "{kind} {index}"),
                }
            }
        }
    }

    #[test]
    fn a_word_that_found_no_room_takes_no_outline_and_a_placed_one_does() {
        // The fixture's twenty words all find room on a phone (they shrink to), so a crowd of 120
        // is what leaves some of them out.
        let rows: Vec<serde_json::Value> = (0..120)
            .map(|i| serde_json::json!({"w": format!("w{i}"), "v": 1.0 + (i * 13 % 50) as f64}))
            .collect();
        let spec = serde_json::json!({"type": "wordcloud", "title": "T", "encoding": {"label": "w", "y": "v"}});
        let geometry = layout(
            &ChartBlock::from_value(&spec).unwrap(),
            &rows,
            &ChartTheme::default(),
            &Options {
                width: 300.0,
                ..Options::default()
            },
        );
        let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
        let panel = &geometry.panels[0];
        let (placed, unplaced): (Vec<usize>, Vec<usize>) =
            (0..panel.observations.len()).partition(|index| panel.observations[*index].area.is_some());
        assert!(!placed.is_empty() && !unplaced.is_empty(), "{placed:?} {unplaced:?}");
        for index in unplaced {
            assert_eq!(emphasised("wordcloud", panel, index, &inks, 1.0), None, "{index}");
        }
        for index in placed {
            assert!(emphasised("wordcloud", panel, index, &inks, 1.0).is_some(), "{index}");
        }
    }

    /// Whether the ink line `ink` lies inside the paper line `paper` drawn under it, edges included:
    /// the same path, and no wider (a rectangle or a line), or, round a point, a ring whose corners
    /// and sides are no further out and no further in.
    fn inside(paper: &Item, ink: &Item) -> bool {
        const EPS: f64 = 1e-9;
        match (paper, ink) {
            (
                Item::Rect {
                    rect: a,
                    stroke: Some(p),
                    ..
                },
                Item::Rect {
                    rect: b,
                    stroke: Some(i),
                    ..
                },
            ) => a == b && i.width <= p.width + EPS,
            (Item::Line { path: a, stroke: p, .. }, Item::Line { path: b, stroke: i, .. }) => {
                a == b && i.width <= p.width + EPS
            }
            (
                Item::Point {
                    center: ca,
                    radius: ra,
                    shape: sa,
                    stroke: Some(p),
                    ..
                },
                Item::Point {
                    center: cb,
                    radius: rb,
                    shape: sb,
                    stroke: Some(i),
                    ..
                },
            ) => {
                let side = inradius(*sa);
                ca == cb
                    && sa == sb
                    && rb + i.width / 2.0 <= ra + p.width / 2.0 + EPS
                    && rb * side - i.width / 2.0 >= ra * side - p.width / 2.0 - EPS
            }
            // A plus or a cross is traced as a band between two offsets of its outline, by the same constants.
            (Item::Area { .. }, Item::Area { .. }) => true,
            _ => false,
        }
    }

    #[test]
    fn the_ink_line_lies_inside_its_paper_line_on_every_mark_of_every_type() {
        // The baked ink colour holds only where the opaque paper line is under every pixel of the ink line.
        const {
            assert!(rule::INK_WIDTH <= rule::PAPER_WIDTH);
            assert!(rule::LINE_INK_EXTRA <= rule::LINE_PAPER_EXTRA);
            assert!(rule::DOT_INK_GAP >= rule::DOT_PAPER_GAP);
            assert!(rule::DOT_INK_GAP + rule::INK_WIDTH <= rule::DOT_PAPER_GAP + rule::PAPER_WIDTH);
        }
        let mut checked = 0;
        for (kind, fixture) in every_fixture() {
            let geometry = laid_out(fixture);
            let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
            for panel in &geometry.panels {
                for index in 0..panel.observations.len() {
                    let Some(marks) = marks_of(kind, panel, index) else {
                        continue;
                    };
                    let boxes = boxes(&marks);
                    let parts = marks.iter().filter(|mark| !inside_box(kind, &boxes, mark)).count();
                    let drawn = dark_outline(kind, marks, &inks, 1.0).unwrap();
                    // A waffle category's squares come as one path a line, not one stroke a square.
                    let lines = if kind == "waffle" && parts > 1 { 1 } else { parts };
                    for k in 0..lines {
                        let (paper, ink) = (&drawn[k], &drawn[lines + k]);
                        assert!(
                            inside(paper, ink),
                            "{kind} observation {index}: {ink:?} is not inside {paper:?}"
                        );
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 0);
        // Every shape a point is drawn in keeps its ink ring's corners inside its paper ring's.
        for shape in [
            Shape::Circle,
            Shape::Square,
            Shape::Triangle,
            Shape::Diamond,
            Shape::Plus,
            Shape::Cross,
        ] {
            let ring = |gap: f64, width: f64| {
                let mark = Item::Point {
                    center: [10.0, 10.0],
                    radius: 6.0,
                    shape,
                    fill: Some(Fill::solid(Rgba([1.0, 0.0, 0.0, 1.0]))),
                    stroke: None,
                    role: Role::Mark,
                    series: None,
                    obs: None,
                };
                outline(&mark, Stroke::solid(Rgba([0.0, 0.0, 0.0, 1.0]), width), gap)
            };
            if matches!(shape, Shape::Plus | Shape::Cross) {
                continue;
            }
            let paper = ring(rule::DOT_PAPER_GAP, rule::PAPER_WIDTH);
            let ink = ring(ink_gap(shape), rule::INK_WIDTH);
            assert!(inside(&paper, &ink), "{shape:?}: {ink:?} is not inside {paper:?}");
        }
    }

    /// Every mark of one series, as the legend outlines them: its lines where it is drawn as a line.
    fn series_marks(panel: &Panel, series: usize) -> usize {
        let marks: Vec<&Item> = panel
            .items
            .iter()
            .filter(|item| item.role() == Role::Mark && item.series() == Some(series) && !matches!(item, Item::Text(_)))
            .collect();
        let lines = marks.iter().filter(|m| matches!(m, Item::Line { .. })).count();
        if lines > 0 { lines } else { marks.len() }
    }

    #[test]
    fn a_legend_outlines_every_mark_of_one_series_and_no_other() {
        for (kind, fixture) in [
            ("sankey", TYPES.iter().find(|(n, _)| *n == "sankey").unwrap().1),
            ("alluvial", TYPES.iter().find(|(n, _)| *n == "alluvial").unwrap().1),
            ("bar", BARS),
            ("line", LINES),
        ] {
            let geometry = laid_out(fixture);
            let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
            assert!(geometry.series.len() > 1, "{kind} has series to pick from");
            let mut outlined = 0;
            for panel in &geometry.panels {
                for series in 0..geometry.series.len() {
                    let marks = series_marks(panel, series);
                    let drawn = series_outlined(panel, series, &inks, 1.0);
                    if marks == 0 {
                        assert_eq!(drawn, None, "{kind} series {series} has no mark here");
                        continue;
                    }
                    let drawn = drawn.expect("a series with marks is outlined");
                    // The paper line and the ink line of each mark, and of no other series'.
                    let ink = baked_ink(&inks);
                    let lines = drawn.iter().filter(|item| colour(item) == ink).count();
                    assert_eq!(lines, marks, "{kind} series {series}");
                    outlined += marks;
                    assert_eq!(
                        series_outlined(panel, series, &inks, 0.0),
                        Some(Vec::new()),
                        "{kind} series {series} leaves nothing at rest"
                    );
                }
            }
            let all: usize = geometry
                .panels
                .iter()
                .map(|p| (0..geometry.series.len()).map(|s| series_marks(p, s)).sum::<usize>())
                .sum();
            assert_eq!(outlined, all, "{kind}: every series mark is outlined once");
        }
    }

    #[test]
    fn a_dashed_line_has_a_solid_casing_and_keeps_its_dashes_in_its_own_colour() {
        let geometry = laid_out(LINES);
        let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
        let mut path = Path::new();
        path.move_to([10.0, 10.0]);
        path.line_to([90.0, 40.0]);
        let mut stroke = Stroke::solid(Rgba([0.2, 0.4, 0.9, 1.0]), 2.0);
        stroke.dash = vec![4.0, 3.0];
        let line = Item::Line {
            path,
            stroke: stroke.clone(),
            role: Role::Mark,
            series: Some(0),
            obs: Some(0),
        };
        let mut drawn = Vec::new();
        ring(&line, &inks, 1.0, &mut drawn);
        let dashes: Vec<&Vec<f64>> = drawn
            .iter()
            .map(|item| match item {
                Item::Line { stroke, .. } => &stroke.dash,
                other => panic!("a line's casing is lines: {other:?}"),
            })
            .collect();
        assert_eq!(dashes, [&Vec::new(), &Vec::new(), &stroke.dash]);
    }

    #[test]
    fn a_series_of_thousands_of_marks_is_left_to_the_dimming() {
        let geometry = laid_out(SCATTER);
        let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
        let mut panel = geometry.panels[0].clone();
        let point = panel
            .items
            .iter()
            .find(|item| matches!(item, Item::Point { role: Role::Mark, .. }))
            .cloned()
            .expect("a scatter draws points");
        let series = point.series();
        panel.items = std::iter::repeat_n(point, SERIES_MARKS + 1).collect();
        assert_eq!(series_outlined(&panel, series.unwrap_or(0), &inks, 1.0), None);
    }

    #[test]
    fn gauge_outlines_the_band_named_by_the_needle() {
        let mut input: serde_json::Value =
            serde_json::from_str(include_str!("../tests/fixtures/types/gauge.json")).unwrap();
        for (value, expected) in [(25, 0), (50, 1), (72, 1), (100, 2)] {
            input["rows"][0]["score"] = serde_json::json!(value);
            let geometry = layout(
                &ChartBlock::from_value(&input["spec"]).unwrap(),
                input["rows"].as_array().unwrap(),
                &ChartTheme::default(),
                &Options::default(),
            );
            let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
            let panel = &geometry.panels[0];
            assert!(
                crate::hit::at(&geometry, panel.observations[0].at).is_some(),
                "the gauge needle stays reachable at {value}"
            );
            let bands: Vec<_> = panel
                .items
                .iter()
                .filter(|item| matches!(item, Item::Area { role: Role::Mark, .. }))
                .take(3)
                .collect();
            assert_eq!(bands.len(), 3);
            let outlines = emphasised("gauge", panel, 0, &inks, 1.0).unwrap();
            assert!(
                matches!((bands[expected], outlines.as_slice()),
                    (Item::Area { path, .. }, [Item::Line { path: paper, .. }, Item::Line { path: ink, .. }])
                        if path == paper && path == ink),
                "{value}: {outlines:?}"
            );
        }
    }
}
