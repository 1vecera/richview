//! The outline a highlighted mark takes (FEA-CH-53 as DRAFT-37 amends it): one ink line from the
//! mark's visible edge outward over one paper line that shows past it, the same on every chart type
//! and every style, for the pointer, the touch and the keyboard alike. The engine's
//! `interaction::outline` rule names its widths; this module follows the marks' own shapes with it,
//! a bar's box grown, a point's ring widened, a line's casing and a filled shape's edge offset
//! outward, and draws nothing else: no ring in the mark's colour, band, edge or border. Every
//! highlighted mark shares one outline: every paper line is drawn before any ink line, and the
//! highlighted lines and points come back over the ink, so two outlines never cross.

use crate::color::parse;
use crate::geometry::{Cap, Cmd, Fill, Geometry, Item, Panel, Path, Rect, Rgba, Role, Shape, Stroke};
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
/// the two lines' middles) outside the paper ring's. For a circle it is 0: the ink starts at the
/// dot's edge.
fn ink_gap(shape: Shape) -> f64 {
    rule::PAPER_MIDDLE - rule::INK_MIDDLE + (rule::INK_MIDDLE - rule::PAPER_MIDDLE) * inradius(shape)
}

/// Whether `color` is the paper, or nothing on it.
fn is_paper(color: Rgba, paper: Rgba) -> bool {
    color.alpha() < 0.05 || (0..3).all(|k| (color.0[k] - paper.0[k]).abs() < 0.02)
}

/// How far outside its shape a filled mark's visible edge lies, by its own stroke: a stroke in a
/// colour, as a hollow candle's body or a bubble's rim, is part of the mark, so the outline starts
/// past it; a stroke in the paper colour, as the thin gap between treemap tiles, is not, so the
/// outline starts where the fill shows, inside it.
fn edge_shift(mark: &Item, paper: Rgba) -> f64 {
    let stroke = match mark {
        Item::Rect { stroke, .. } | Item::Point { stroke, .. } => stroke.as_ref(),
        _ => None,
    };
    match stroke {
        Some(stroke) if is_paper(stroke.color, paper) => -stroke.width / 2.0,
        Some(stroke) => stroke.width / 2.0,
        None => 0.0,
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
    traced(
        kind,
        marks_of(kind, panel, observation)?,
        inks,
        level,
        true,
        Some(panel.plot),
    )
}

/// The sides of a box, top, right, bottom and left, that something holds: here the ones
/// [`within_sides`] moves in.
type Sides = [bool; 4];

/// `line`, the middle of a line `half` wide on each side, moved in where it would cross `plot`'s
/// edge; as it was where the plot leaves it no room. And the sides it moved in: the ones that lie
/// on the plot's edge.
fn within_sides(line: Rect, plot: Rect, half: f64) -> (Rect, Sides) {
    let (left, top) = (line.x.max(plot.x + half), line.y.max(plot.y + half));
    let (right, bottom) = (
        line.right().min(plot.right() - half),
        line.bottom().min(plot.bottom() - half),
    );
    let sides = [
        top != line.y,
        right != line.right(),
        bottom != line.bottom(),
        left != line.x,
    ];
    if sides.contains(&true) && right > left && bottom > top {
        (Rect::new(left, top, right - left, bottom - top), sides)
    } else {
        (line, [false; 4])
    }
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
    traced("", marks, inks, level, true, Some(panel.plot))
}

/// The most marks a legend pick outlines; beyond it the series stands out by the others dimming.
const SERIES_MARKS: usize = 400;

/// The outline of one dot or mark the host draws itself, at `level`.
pub fn ring(mark: &Item, inks: &OutlineInks, level: f64, items: &mut Vec<Item>) {
    if let Some(drawn) = dark_outline("", vec![mark.clone()], inks, level) {
        items.extend(drawn);
    }
}

/// The one outline round several dots the host draws, at `level`, and the dots themselves, such as
/// the hover dots of every series at one x: every paper ring, then every ink ring, then the dots
/// over them, so where two dots touch or overlap their rings join round both instead of crossing.
pub fn rings(marks: &[Item], inks: &OutlineInks, level: f64, items: &mut Vec<Item>) {
    if let Some(drawn) = traced("", marks.to_vec(), inks, level, false, None) {
        items.extend(drawn);
        items.extend(marks.iter().cloned());
    }
}

/// How far from its centre the outline round a point mark reaches, its strokes included: the
/// edge text beside a highlighted point keeps its gap from, since the outline is what the reader
/// sees as the point's ring. `None` for a mark that is not a point.
pub fn point_reach(mark: &Item) -> Option<f64> {
    let Item::Point { center, .. } = mark else {
        return None;
    };
    let inks = OutlineInks::of(Rgba([1.0; 4]), Rgba([0.0, 0.0, 0.0, 1.0]));
    dark_outline("", vec![mark.clone()], &inks, 1.0)?
        .iter()
        .filter_map(Item::bounds)
        .map(|b| {
            (b.right() - center[0])
                .max(center[0] - b.x)
                .max(b.bottom() - center[1])
                .max(center[1] - b.y)
        })
        .reduce(f64::max)
}

/// The paper line, then the ink line, along each of `marks` at `level`, in drawing order.
fn dark_outline(kind: &str, marks: Vec<Item>, inks: &OutlineInks, level: f64) -> Option<Vec<Item>> {
    traced(kind, marks, inks, level, true, None)
}

/// [`dark_outline`], with the points of several marks drawn again over the ink only when
/// `points_over` holds; a host that draws its own dots over the outline passes false.
/// `plot`, where given, is the clip the outline is drawn in. Where a box meets the plot's edge, as
/// a treemap's outer tiles do, the clip would cut away the lines along that side and leave the
/// outline open there: the ink line runs just inside the edge instead, over the box, and closes
/// the outline. The paper line is left out along that side where the ink reads on the box; for a
/// box nearly the ink's colour it runs just inside the ink, so the paper still shows between them.
fn traced(
    kind: &str,
    marks: Vec<Item>,
    inks: &OutlineInks,
    level: f64,
    points_over: bool,
    plot: Option<Rect>,
) -> Option<Vec<Item>> {
    if marks.is_empty() {
        return None;
    }
    if level <= 0.0 {
        return Some(Vec::new());
    }
    let (baked, paper) = (baked_ink(inks), inks.paper);
    let boxes = boxes(&marks);
    // A line inside the mark's own box, as a box plot's median is, takes nothing: its lines
    // would stripe the box's fill. A line so near the box that its casing would meet the box's
    // outline, as a short box plot's whiskers and caps are, takes none either: the two would fill
    // the gap to the box with ink. The box is outlined round it instead, as one box with its whiskers.
    let held: Vec<&Item> = marks
        .iter()
        .filter(|mark| !inside_box(kind, &boxes, mark) && inside_box(kind, &reach(&boxes), mark))
        .collect();
    let originals: Vec<&Item> = marks
        .iter()
        .filter(|mark| !inside_box(kind, &reach(&boxes), mark))
        .collect();
    let joined: Vec<Item> = originals.iter().map(|mark| with_held(mark, &held)).collect();
    let parts: Vec<(&Item, f64)> = originals
        .iter()
        .zip(&joined)
        .map(|(mark, outlined)| (outlined, edge_shift(mark, paper)))
        .collect();
    let mut items = Vec::new();
    // Paint each line across the whole mark before the next, so one part's paper line cannot
    // erase the ink line of the part it joins.
    for ink_line in [false, true] {
        let color = if ink_line {
            baked.with_alpha(level)
        } else {
            paper.with_alpha(level)
        };
        if one_path(kind, &parts) {
            let lines = Lines::of(parts.first().map_or(0.0, |(mark, _)| dark_gap(mark, inks)));
            let (middle, width) = lines.line(ink_line);
            let (path, open) = squares(
                &parts,
                middle,
                held_in(ink_line, lines.gap, width),
                plot,
                leaves_the_edge(ink_line, lines.gap),
            );
            items.push(Item::Line {
                path,
                stroke: Stroke {
                    cap: if open { Cap::Round } else { Cap::Butt },
                    ..Stroke::solid(color, width)
                },
                role: Role::Annotation,
                series: None,
                obs: None,
            });
            continue;
        }
        for (mark, shift) in &parts {
            let lines = Lines::of(dark_gap(mark, inks));
            let (middle, width) = lines.line(ink_line);
            let width = match mark {
                // A casing reaches as far past each side of the line as the outline does past an edge.
                Item::Line { stroke, .. } => stroke.width + 2.0 * (middle + width / 2.0),
                _ => width,
            };
            let stroke = Stroke::solid(color, width);
            let gap = match mark {
                Item::Point { shape, .. } if ink_line => ink_gap(*shape) + lines.gap,
                _ => middle - width / 2.0,
            };
            let mut drawn = outline(mark, stroke, *shift, middle, gap);
            if let (Some(plot), Item::Rect { rect, radius, .. }) = (plot, &mut drawn) {
                let (moved, sides) = within_sides(*rect, plot, held_in(ink_line, lines.gap, width));
                *rect = moved;
                // Where the ink line reads on the mark, the paper line is left out along a side that does not
                // fit inside the plot: moved in, it would lie across the mark's fill, a white line inside the ink.
                // The other sides keep theirs, and the ends of the open line are round, as the corner they leave.
                if leaves_the_edge(ink_line, lines.gap) && sides.contains(&true) {
                    let path = rounded_sides(moved, *radius, sides);
                    if !path.is_empty() {
                        items.push(Item::Line {
                            path,
                            stroke: Stroke {
                                cap: Cap::Round,
                                ..Stroke::solid(color, width)
                            },
                            role: Role::Annotation,
                            series: None,
                            obs: None,
                        });
                    }
                    continue;
                }
            }
            // A casing is solid, whatever pattern the line it holds is drawn in: only the line's
            // own colour, drawn again over it, keeps the pattern.
            if let Item::Line { stroke, .. } = &mut drawn {
                stroke.dash.clear();
            }
            items.push(drawn);
        }
    }
    // A line part comes back in its own colour and width over its two lines, and where the marks
    // are several, each point and each box's own coloured outline comes back too, in their order: where two highlighted marks touch
    // or overlap, as an estimate's dot on its interval or two dots of a legend pick do, their
    // outlines join round both and no ink crosses either.
    let several = points_over && parts.len() > 1;
    for mark in &originals {
        match mark {
            Item::Line { stroke, .. } => {
                // A line nearly the ink's colour keeps its paper gap: a paper casing as wide as
                // the gap on each side goes over the ink casing, under the line.
                let gap = dark_gap(mark, inks);
                if gap > 0.0 {
                    let mut casing = outline(
                        mark,
                        Stroke::solid(paper.with_alpha(level), stroke.width + 2.0 * gap),
                        0.0,
                        0.0,
                        0.0,
                    );
                    if let Item::Line { stroke, .. } = &mut casing {
                        stroke.dash.clear();
                    }
                    items.push(casing);
                }
                items.push(outline(
                    mark,
                    Stroke {
                        color: stroke.color.with_alpha(stroke.color.alpha() * level),
                        ..stroke.clone()
                    },
                    0.0,
                    0.0,
                    0.0,
                ));
            }
            Item::Point {
                center,
                radius,
                fill,
                stroke,
                ..
            } if several => {
                // A translucent point stands on a disc of paper, so the ink under it does not show
                // through.
                if fill.is_some_and(|f| f.color.alpha() < 1.0) {
                    items.push(Item::Point {
                        center: *center,
                        radius: *radius + stroke.as_ref().map_or(0.0, |s| s.width / 2.0),
                        shape: Shape::Circle,
                        fill: Some(Fill::solid(paper.with_alpha(level))),
                        stroke: None,
                        role: Role::Annotation,
                        series: None,
                        obs: None,
                    });
                }
                let mut copy = (*mark).clone();
                if let Item::Point { role, fill, stroke, .. } = &mut copy {
                    *role = Role::Annotation;
                    if let Some(f) = fill {
                        f.color = f.color.with_alpha(f.color.alpha() * level);
                    }
                    if let Some(s) = stroke {
                        s.color = s.color.with_alpha(s.color.alpha() * level);
                    }
                }
                items.push(copy);
            }
            // A box's own outline in its colour comes back too, so the casing of a whisker that
            // meets it does not cut it; its fill stays as it is under the lines.
            Item::Rect {
                rect,
                stroke: Some(stroke),
                radius,
                ..
            } if several && !is_paper(stroke.color, paper) => items.push(Item::Rect {
                rect: *rect,
                fill: Fill::solid(Rgba([0.0; 4])),
                stroke: Some(Stroke {
                    color: stroke.color.with_alpha(stroke.color.alpha() * level),
                    ..stroke.clone()
                }),
                radius: *radius,
                role: Role::Annotation,
                series: None,
                obs: None,
            }),
            _ => {}
        }
    }
    Some(items)
}

/// The boxes of `boxes` grown by where a line's casing would meet their outline: twice the reach
/// of an outline (the paper line's outer edge, past the widest gap a nearly ink-coloured mark
/// keeps), once for the box's and once for the line's.
fn reach(boxes: &[Rect]) -> Vec<Rect> {
    boxes
        .iter()
        .map(|b| b.inflate(2.0 * (rule::DARK_GAP + rule::PAPER_GAP + rule::PAPER_WIDTH)))
        .collect()
}

/// How far inside the plot's edge the middle of a box's line lies where the box meets the edge:
/// half its width for the ink line, at the edge; for the paper line, the ink line's width more, so
/// it lies just inside the ink.
fn inset(ink_line: bool, width: f64) -> f64 {
    if ink_line {
        width / 2.0
    } else {
        width / 2.0 + rule::INK_WIDTH
    }
}

/// Whether a box's line is left out along a side that does not fit inside the plot, not moved in:
/// the paper line, where the ink line reads on the mark (`gap`, the paper between the mark and the
/// ink, is none). Moved in, that paper would lie across the mark's own fill, inside the ink line.
/// A mark so dark that the ink alone would not show keeps its paper line there, moved in under the
/// ink line, since the paper on its fill is the gap the design gives it.
fn leaves_the_edge(ink_line: bool, gap: f64) -> bool {
    !ink_line && gap == 0.0
}

/// How far inside the plot's edge the middle of a box's line must lie to stay: [`inset`] for a line
/// that is moved in; for the paper line that is left out instead, only its own half width, so a line
/// that fits where it is stays there.
fn held_in(ink_line: bool, gap: f64, width: f64) -> f64 {
    if leaves_the_edge(ink_line, gap) {
        width / 2.0
    } else {
        inset(ink_line, width)
    }
}

/// `mark`, a box grown to take in the lines of `held` within the reach of its outline, so its
/// outline goes round the box and those lines as one; any other mark as it is.
fn with_held(mark: &Item, held: &[&Item]) -> Item {
    let mut joined = mark.clone();
    if let Item::Rect { rect, .. } = &mut joined {
        let reach = reach(&[rect.inflate(0.5)]);
        for line in held {
            if let Item::Line { path, stroke, .. } = line
                && let Some(bounds) = path.bounds()
                && reach[0].contains([bounds.x, bounds.y])
                && reach[0].contains([bounds.right(), bounds.bottom()])
            {
                *rect = rect.union(&bounds.inflate(stroke.width / 2.0));
            }
        }
    }
    joined
}

/// Where the two lines of one mark's outline lie past its edge: with no gap the ink starts at the
/// edge and the paper half a pixel out, under it; with a gap (a mark nearly the ink's colour) the
/// paper starts at the edge and the ink `gap` out, so the paper shows between them.
struct Lines {
    gap: f64,
}

impl Lines {
    fn of(gap: f64) -> Self {
        Self { gap }
    }

    /// The middle and the width of the ink line or the paper line, past the mark's edge.
    fn line(&self, ink_line: bool) -> (f64, f64) {
        if ink_line {
            (self.gap + rule::INK_MIDDLE, rule::INK_WIDTH)
        } else {
            let start = if self.gap > 0.0 { 0.0 } else { rule::PAPER_GAP };
            let end = self.gap + rule::PAPER_GAP + rule::PAPER_WIDTH;
            ((start + end) / 2.0, end - start)
        }
    }
}

/// The colour a mark shows on the paper: its fill, or the outline of a hollow mark, a translucent
/// one blended over the paper.
fn shown_colour(mark: &Item, paper: Rgba) -> Option<Rgba> {
    let colour = match mark {
        Item::Rect {
            fill, stroke: Some(s), ..
        } if is_paper(fill.color, paper) => s.color,
        Item::Rect { fill, .. } | Item::Area { fill, .. } => fill.color,
        Item::Point { fill: Some(f), .. } if !is_paper(f.color, paper) => f.color,
        Item::Point { stroke: Some(s), .. } => s.color,
        Item::Point { fill: Some(f), .. } => f.color,
        Item::Line { stroke, .. } => stroke.color,
        _ => return None,
    };
    let a = colour.alpha() as f32;
    let [r, g, b, _] = colour.0;
    let [pr, pg, pb, _] = paper.0;
    Some(Rgba([
        r * a + pr * (1.0 - a),
        g * a + pg * (1.0 - a),
        b * a + pb * (1.0 - a),
        1.0,
    ]))
}

/// The relative luminance of an sRGB colour (WCAG 2).
fn luminance(colour: Rgba) -> f64 {
    let channel = |c: f32| {
        let c = f64::from(c);
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let [r, g, b, _] = colour.0;
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

/// The contrast ratio of two colours (WCAG 2), 1 to 21.
fn contrast(a: Rgba, b: Rgba) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// The paper gap between a mark and its ink line: `DARK_GAP` where the mark's colour is within
/// `DARK_CONTRAST`:1 of the ink, so the outline still reads as an outline, and none elsewhere.
fn dark_gap(mark: &Item, inks: &OutlineInks) -> f64 {
    match shown_colour(mark, inks.paper) {
        Some(colour) if contrast(colour, inks.ink) <= rule::DARK_CONTRAST => rule::DARK_GAP,
        _ => 0.0,
    }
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

/// The squares of `parts` as one path, a closed subpath to a square with its rounded corners, each
/// grown by `middle` so the line lies past the square's edge. Along the plot's edge a square's line
/// is moved in, or, with `leave`, left out there as `traced` does a box's paper line, so the square
/// takes an open run of its other sides; the answer's second part says whether any square did.
fn squares(parts: &[(&Item, f64)], middle: f64, half: f64, plot: Option<Rect>, leave: bool) -> (Path, bool) {
    let mut path = Path::new();
    let mut open = false;
    for (mark, _) in parts {
        if let Item::Rect { rect, radius, .. } = mark {
            let (grown, sides) = plot.map_or((rect.inflate(middle), [false; 4]), |plot| {
                within_sides(rect.inflate(middle), plot, half)
            });
            let radius = grown_radius(*radius, middle);
            if leave && sides.contains(&true) {
                path.extend(&rounded_sides(grown, radius, sides));
                open = true;
            } else {
                path.extend(&rounded_rect(grown, radius));
            }
        }
    }
    (path, open)
}

/// A box's corner radii when the box grows by `by`: a rounded corner stays concentric, a square
/// one stays square.
fn grown_radius(radius: [f64; 4], by: f64) -> [f64; 4] {
    radius.map(|r| if r > 0.0 { (r + by).max(0.0) } else { 0.0 })
}

/// The closed path round `rect`, its corners rounded by `radius`: top left, top right, bottom
/// right, bottom left.
fn rounded_rect(rect: Rect, radius: [f64; 4]) -> Path {
    rounded_sides(rect, radius, [false; 4])
}

/// A side of a rounded box, from where the corner before it ends to where the one after begins,
/// and the quarter circle that turns into the next side, as two control points and its end, where
/// the corner is rounded.
struct Side {
    from: [f64; 2],
    to: [f64; 2],
    corner: Option<[[f64; 2]; 3]>,
}

/// The path round `rect`, its corners rounded by `radius` as [`rounded_rect`] says, without the
/// sides `left_out` names and the corners that join one of them: a run of the sides that stay for
/// each stretch of them, open, ending where its last side does. Empty when every side is left out.
fn rounded_sides(rect: Rect, [top_left, top_right, bottom_right, bottom_left]: [f64; 4], left_out: Sides) -> Path {
    // How far a quarter circle's control points lie from its corner, as a share of its radius.
    const CONTROL: f64 = 1.0 - 0.552_284_749_830_793_4;
    let (left, top, right, bottom) = (rect.x, rect.y, rect.right(), rect.bottom());
    let side = |from: [f64; 2], to: [f64; 2], radius: f64, c1: [f64; 2], c2: [f64; 2], end: [f64; 2]| Side {
        from,
        to,
        corner: (radius > 0.0).then_some([c1, c2, end]),
    };
    let sides = [
        side(
            [left + top_left, top],
            [right - top_right, top],
            top_right,
            [right - CONTROL * top_right, top],
            [right, top + CONTROL * top_right],
            [right, top + top_right],
        ),
        side(
            [right, top + top_right],
            [right, bottom - bottom_right],
            bottom_right,
            [right, bottom - CONTROL * bottom_right],
            [right - CONTROL * bottom_right, bottom],
            [right - bottom_right, bottom],
        ),
        side(
            [right - bottom_right, bottom],
            [left + bottom_left, bottom],
            bottom_left,
            [left + CONTROL * bottom_left, bottom],
            [left, bottom - CONTROL * bottom_left],
            [left, bottom - bottom_left],
        ),
        side(
            [left, bottom - bottom_left],
            [left, top + top_left],
            top_left,
            [left, top + CONTROL * top_left],
            [left + CONTROL * top_left, top],
            [left + top_left, top],
        ),
    ];
    let mut path = Path::new();
    // Start at the side after a left-out one, so no run wraps past the start; at the top where none is.
    let start = left_out.iter().position(|out| *out).map_or(0, |first| first + 1);
    let mut joined = false;
    for k in 0..4 {
        let at = (start + k) % 4;
        if left_out[at] {
            joined = false;
            continue;
        }
        let Side { from, to, corner } = &sides[at];
        if !joined {
            path.move_to(*from);
        }
        path.line_to(*to);
        joined = !left_out[(at + 1) % 4];
        if let (true, Some([c1, c2, end])) = (joined, corner) {
            path.curve_to(*c1, *c2, *end);
        }
    }
    if !left_out.contains(&true) {
        path.close();
    }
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

/// One line of the outline along `mark`, its middle `middle` past the mark's visible edge, which
/// lies `shift` outside the mark's shape (`edge_shift`): a box grown, a filled shape's edge offset
/// outward, a point's ring widened (from `point_gap` past its edge, as `ink_gap` corrects a
/// corner), or a line's own path, which `stroke` is wider than for a casing.
fn outline(mark: &Item, mut stroke: Stroke, shift: f64, middle: f64, point_gap: f64) -> Item {
    match mark {
        Item::Rect { rect, radius, .. } => Item::Rect {
            rect: rect.inflate(shift + middle),
            fill: Fill::solid(Rgba([0.0; 4])),
            stroke: Some(stroke),
            radius: grown_radius(*radius, shift + middle),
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
            path: offset(path, middle),
            stroke,
            role: Role::Annotation,
            series: None,
            obs: None,
        },
        Item::Point {
            center, radius, shape, ..
        } => {
            // Leave the original mark and its stroke untouched.
            if matches!(shape, Shape::Plus | Shape::Cross) {
                return cross_ring(*center, *radius, *shape, shift, point_gap, stroke);
            }
            let inradius = inradius(*shape);
            Item::Point {
                center: *center,
                radius: radius + (shift + point_gap + stroke.width / 2.0) / inradius,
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

/// The edge of a filled path moved `by` pixels outward: each closed ring flattened, each vertex
/// moved along its edges' outward normals, a convex corner rounded and a concave one mitred (cut
/// back where it would reach far into a narrow notch). A ring inside an odd number of the path's
/// others is a hole, and moves into the hole. A ring of fewer than three points stays as it is.
fn offset(path: &Path, by: f64) -> Path {
    let rings: Vec<Vec<[f64; 2]>> = path
        .flatten(0.25)
        .into_iter()
        .map(|mut ring| {
            ring.dedup_by(|b, a| (b[0] - a[0]).hypot(b[1] - a[1]) < 1e-6);
            if ring.len() > 1
                && (ring[0][0] - ring[ring.len() - 1][0]).hypot(ring[0][1] - ring[ring.len() - 1][1]) < 1e-6
            {
                ring.pop();
            }
            ring
        })
        .collect();
    let mut out = Path::new();
    for (k, ring) in rings.iter().enumerate() {
        let n = ring.len();
        if n < 3 {
            if let Some((first, rest)) = ring.split_first() {
                out.move_to(*first);
                for p in rest {
                    out.line_to(*p);
                }
            }
            continue;
        }
        let area: f64 = (0..n)
            .map(|i| {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                a[0] * b[1] - b[0] * a[1]
            })
            .sum();
        let holes = rings
            .iter()
            .enumerate()
            .filter(|(j, other)| *j != k && other.len() > 2 && encloses(other, ring[0]))
            .count();
        // The side a ring's normals point to: outward from a ring, into a hole.
        let side = area.signum() * if holes % 2 == 1 { -1.0 } else { 1.0 };
        let normal = |a: [f64; 2], b: [f64; 2]| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let length = dx.hypot(dy).max(1e-12);
            [side * dy / length, -side * dx / length]
        };
        let mut points: Vec<[f64; 2]> = Vec::with_capacity(n * 2);
        for i in 0..n {
            let (before, at, after) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let (n0, n1) = (normal(before, at), normal(at, after));
            let turn = (at[0] - before[0]) * (after[1] - at[1]) - (at[1] - before[1]) * (after[0] - at[0]);
            if turn * side >= 0.0 {
                // Convex: round the corner in steps of at most 45 degrees.
                let (a0, a1) = (n0[1].atan2(n0[0]), n1[1].atan2(n1[0]));
                let mut sweep = a1 - a0;
                while sweep > std::f64::consts::PI {
                    sweep -= 2.0 * std::f64::consts::PI;
                }
                while sweep < -std::f64::consts::PI {
                    sweep += 2.0 * std::f64::consts::PI;
                }
                let steps = (sweep.abs() / std::f64::consts::FRAC_PI_4).ceil().max(1.0) as usize;
                for s in 0..=steps {
                    let angle = a0 + sweep * s as f64 / steps as f64;
                    points.push([at[0] + by * angle.cos(), at[1] + by * angle.sin()]);
                }
            } else {
                // Concave: the mitre, no further than twice the offset from the corner.
                let (mx, my) = (n0[0] + n1[0], n0[1] + n1[1]);
                let length = mx.hypot(my);
                if length < 1e-9 {
                    points.push(at);
                    continue;
                }
                let (ux, uy) = (mx / length, my / length);
                let reach = (by / (ux * n0[0] + uy * n0[1]).max(1e-9)).min(2.0 * by);
                points.push([at[0] + ux * reach, at[1] + uy * reach]);
            }
        }
        out.move_to(points[0]);
        for p in &points[1..] {
            out.line_to(*p);
        }
        out.close();
    }
    out
}

/// Whether `point` lies inside the closed ring `ring`, by the even-odd rule.
fn encloses(ring: &[[f64; 2]], point: [f64; 2]) -> bool {
    let mut inside = false;
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        if (a[1] > point[1]) != (b[1] > point[1]) && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            inside = !inside;
        }
    }
    inside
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
            Item::Area { fill, .. } | Item::Point { fill: Some(fill), .. } => fill.color,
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
                    // A line comes back in its own colour between its lines, and the points of a
                    // mark of several parts over the ink; nothing else is in a colour of the
                    // mark's: no ring, band, edge or glow.
                    let marks = owned_marks(kind, panel, index);
                    let several = marks.len() > 1;
                    let own: Vec<Rgba> = marks
                        .iter()
                        .flat_map(|mark| match mark {
                            Item::Line { stroke, .. } => vec![stroke.color],
                            Item::Point { fill, stroke, .. } if several => fill
                                .iter()
                                .map(|f| f.color)
                                .chain(stroke.iter().map(|s| s.color))
                                .collect(),
                            _ => vec![],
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
        // The ink line starts at the stage's edge and the paper line half a pixel out, under it.
        for (line, stroke, middle) in [
            (paper, Stroke::solid(inks.paper, rule::PAPER_WIDTH), rule::PAPER_MIDDLE),
            (ink, Stroke::solid(baked_ink(&inks), rule::INK_WIDTH), rule::INK_MIDDLE),
        ] {
            assert!(
                matches!(line, Item::Rect { rect: r, stroke: Some(s), .. } if *r == rect.inflate(middle) && *s == stroke),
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
                // Where a square lies on the plot's edge the paper line is open there, and its ends are round.
                let ends = if std::ptr::eq(line, paper) {
                    [Cap::Butt, Cap::Round]
                } else {
                    [Cap::Butt; 2]
                };
                assert!(ends.contains(&s.cap), "observation {index}: {s:?}");
                assert_eq!(
                    Stroke {
                        cap: stroke.cap,
                        ..s.clone()
                    },
                    stroke,
                    "observation {index}"
                );
                // A subpath to a square, closed or, along the plot's edge, a run of its sides, and every
                // square within the ink line's reach.
                let subpaths = path.cmds.iter().filter(|c| matches!(c, Cmd::M { .. })).count();
                assert_eq!(subpaths, squares.len(), "observation {index}");
                if std::ptr::eq(line, ink) {
                    let reach = path.bounds().unwrap();
                    for square in &squares {
                        let Item::Rect { rect, .. } = square else {
                            panic!("a square: {square:?}")
                        };
                        assert!(reach.contains([rect.x, rect.y]) && reach.contains([rect.right(), rect.bottom()]));
                    }
                }
            }
            checked += 1;
        }
        assert!(checked > 0, "the fixture has a category of several squares");
    }

    #[test]
    fn a_dots_ink_ring_starts_at_its_edge_over_the_paper_ring() {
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
        assert_eq!((paper_gap, paper_width), (rule::PAPER_GAP, rule::PAPER_WIDTH));
        assert_eq!((ink_gap, ink_width), (0.0, rule::INK_WIDTH));
        // The ink ring touches the dot; the paper ring starts under it and shows past it.
        assert!(paper_gap > ink_gap && paper_gap < ink_width && ink_width < paper_gap + paper_width);
    }

    #[test]
    fn a_mark_nearly_the_inks_colour_keeps_a_paper_gap_before_its_ink_line() {
        let inks = OutlineInks::of(Rgba([0.98, 0.97, 0.95, 1.0]), Rgba([0.12, 0.11, 0.10, 1.0]));
        let bar = |color: Rgba| Item::Rect {
            rect: Rect::new(10.0, 10.0, 40.0, 20.0),
            fill: Fill::solid(color),
            stroke: None,
            radius: [0.0; 4],
            role: Role::Mark,
            series: None,
            obs: Some(0),
        };
        let lines = |mark: Item| -> Vec<Rect> {
            dark_outline("", vec![mark], &inks, 1.0)
                .unwrap()
                .iter()
                .filter_map(|item| match item {
                    Item::Rect { rect, .. } => Some(*rect),
                    _ => None,
                })
                .collect()
        };
        let edge = Rect::new(10.0, 10.0, 40.0, 20.0);
        // A blue bar: the ink from its edge, the paper half a pixel out.
        assert_eq!(
            lines(bar(Rgba([0.1, 0.4, 0.8, 1.0]))),
            [edge.inflate(rule::PAPER_MIDDLE), edge.inflate(rule::INK_MIDDLE)]
        );
        // A bar in nearly the ink: the paper from its edge, the ink a pixel out.
        let dark = lines(bar(Rgba([0.2, 0.19, 0.18, 1.0])));
        let paper_end = rule::DARK_GAP + rule::PAPER_GAP + rule::PAPER_WIDTH;
        assert_eq!(
            dark,
            [
                edge.inflate(paper_end / 2.0),
                edge.inflate(rule::DARK_GAP + rule::INK_MIDDLE)
            ]
        );
        // A dot in nearly the ink: its ink ring starts a pixel past it.
        let mut items = Vec::new();
        ring(
            &dot([40.0, 50.0], 1.0, Rgba([0.15, 0.15, 0.15, 1.0])),
            &inks,
            1.0,
            &mut items,
        );
        let Item::Point {
            radius,
            stroke: Some(s),
            ..
        } = &items[1]
        else {
            panic!("a paper ring then an ink ring: {items:?}")
        };
        assert!((radius - s.width / 2.0 - 6.0 - rule::DARK_GAP).abs() < 1e-9);
    }

    #[test]
    fn a_box_outline_stays_inside_its_plot_where_the_tile_meets_the_plot_edge() {
        let mut clamped = 0;
        for (kind, fixture) in every_fixture() {
            let geometry = laid_out(fixture);
            let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
            for panel in &geometry.panels {
                let plot = panel.plot.inflate(1e-9);
                for index in 0..panel.observations.len() {
                    for item in &emphasised(kind, panel, index, &inks, 1.0).unwrap_or_default() {
                        if let Item::Rect {
                            rect,
                            stroke: Some(s),
                            role: Role::Annotation,
                            ..
                        } = item
                        {
                            let reach = rect.inflate(s.width / 2.0);
                            assert!(
                                reach.x >= plot.x
                                    && reach.y >= plot.y
                                    && reach.right() <= plot.right()
                                    && reach.bottom() <= plot.bottom(),
                                "{kind} observation {index}: {reach:?} leaves {plot:?}"
                            );
                            clamped += usize::from(
                                (reach.x - panel.plot.x).abs() < 1e-6
                                    || (reach.right() - panel.plot.right()).abs() < 1e-6
                                    || (reach.y - panel.plot.y).abs() < 1e-6
                                    || (reach.bottom() - panel.plot.bottom()).abs() < 1e-6,
                            );
                        }
                        // A box's paper line open along the plot's edge, round ends included, stays inside it too.
                        if let Item::Line {
                            path,
                            stroke: s,
                            role: Role::Annotation,
                            ..
                        } = item
                            && s.color == inks.paper
                            && s.width == rule::PAPER_WIDTH
                            && s.cap == Cap::Round
                            && let Some(bounds) = path.bounds()
                        {
                            let reach = bounds.inflate(s.width / 2.0);
                            assert!(
                                reach.x >= plot.x
                                    && reach.y >= plot.y
                                    && reach.right() <= plot.right()
                                    && reach.bottom() <= plot.bottom(),
                                "{kind} observation {index}: {reach:?} leaves {plot:?}"
                            );
                        }
                    }
                }
            }
        }
        assert!(clamped > 0, "some fixture has a tile at the plot's edge");
    }

    /// The straight pieces of every paper line of `width` among `items`, as two ends and the line's width: a
    /// box's four sides, or the segments of a path. A line's casing is wider than the paper line
    /// of a box, so only the box's width counts.
    fn paper_pieces(items: &[Item], paper: Rgba, width: f64) -> Vec<([f64; 2], [f64; 2], f64)> {
        let mut pieces = Vec::new();
        for item in items {
            match item {
                Item::Rect {
                    rect, stroke: Some(s), ..
                } if s.color == paper && s.width == width => {
                    let [a, b, c, d] = [
                        [rect.x, rect.y],
                        [rect.right(), rect.y],
                        [rect.right(), rect.bottom()],
                        [rect.x, rect.bottom()],
                    ];
                    pieces.extend([(a, b, s.width), (b, c, s.width), (c, d, s.width), (d, a, s.width)]);
                }
                Item::Line { path, stroke: s, .. } if s.color == paper && s.width == width => {
                    for ring in path.flatten(0.05) {
                        pieces.extend(ring.windows(2).map(|w| (w[0], w[1], s.width)));
                    }
                }
                _ => {}
            }
        }
        pieces
    }

    /// Where `piece` lies over the inside of `fill`: its stroke's area is grown by half its width on
    /// every side, round ends included.
    fn lies_over(piece: ([f64; 2], [f64; 2], f64), fill: Rect) -> bool {
        let (a, b, width) = piece;
        let band = Rect::new(
            a[0].min(b[0]) - width / 2.0,
            a[1].min(b[1]) - width / 2.0,
            (a[0] - b[0]).abs() + width,
            (a[1] - b[1]).abs() + width,
        );
        let inner = fill.inflate(-1e-6);
        band.x < inner.right() && inner.x < band.right() && band.y < inner.bottom() && inner.y < band.bottom()
    }

    #[test]
    fn no_paper_line_lies_across_the_fill_of_a_mark_at_the_plots_edge() {
        let inks = OutlineInks::of(Rgba([0.98, 0.97, 0.95, 1.0]), Rgba([0.12, 0.11, 0.10, 1.0]));
        let paper = inks.paper;
        let plot = Rect::new(20.0, 10.0, 200.0, 100.0);
        // A bar on the plot's bottom edge, and another on its left edge, with the plot to spare above and aside.
        let bars = [Rect::new(60.0, 40.0, 40.0, 70.0), Rect::new(20.0, 30.0, 70.0, 20.0)];
        let bar = |rect: Rect, color: Rgba| Item::Rect {
            rect,
            fill: Fill::solid(color),
            stroke: None,
            radius: [0.0; 4],
            role: Role::Mark,
            series: None,
            obs: Some(0),
        };
        for rect in bars {
            // A blue bar: its ink line reads on it, so no paper line crosses its fill.
            let blue = traced(
                "",
                vec![bar(rect, Rgba([0.1, 0.4, 0.8, 1.0]))],
                &inks,
                1.0,
                true,
                Some(plot),
            )
            .unwrap();
            let pieces = paper_pieces(&blue, paper, rule::PAPER_WIDTH);
            assert!(
                pieces.len() >= 3,
                "the paper line still goes round the other sides: {blue:?}"
            );
            for piece in &pieces {
                assert!(
                    !lies_over(*piece, rect),
                    "{rect:?}: the paper lies over the fill: {piece:?}"
                );
            }
            // The ink line closes the outline along the edge, inside the plot.
            let ink = blue.last().expect("the ink line");
            let Item::Rect {
                rect: line,
                stroke: Some(s),
                ..
            } = ink
            else {
                panic!("the ink line is a box: {ink:?}")
            };
            assert!(line.inflate(s.width / 2.0).bottom() <= plot.bottom() + 1e-9);
            assert!(line.inflate(s.width / 2.0).x >= plot.x - 1e-9);
            // A bar in nearly the ink: the ink alone would not show on it, so the paper line stays, between the ink and the bar.
            let dark = traced(
                "",
                vec![bar(rect, Rgba([0.2, 0.19, 0.18, 1.0]))],
                &inks,
                1.0,
                true,
                Some(plot),
            )
            .unwrap();
            assert!(
                paper_pieces(&dark, paper, rule::DARK_GAP + rule::PAPER_GAP + rule::PAPER_WIDTH)
                    .iter()
                    .any(|piece| lies_over(*piece, rect)),
                "{rect:?}: a dark bar keeps its paper line along the edge: {dark:?}"
            );
        }
    }

    #[test]
    fn a_marks_paper_line_leaves_the_fill_at_the_plots_edge_on_every_type() {
        let mut touching = std::collections::BTreeMap::<&str, usize>::new();
        for (kind, fixture) in every_fixture() {
            let geometry = laid_out(fixture);
            let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
            for panel in &geometry.panels {
                let plot = panel.plot;
                for index in 0..panel.observations.len() {
                    let Some(marks) = marks_of(kind, panel, index) else {
                        continue;
                    };
                    let drawn = emphasised(kind, panel, index, &inks, 1.0).unwrap_or_default();
                    let pieces = paper_pieces(&drawn, inks.paper, rule::PAPER_WIDTH);
                    for mark in &marks {
                        let Item::Rect { rect: r, .. } = mark else { continue };
                        if dark_gap(mark, &inks) > 0.0 {
                            continue;
                        }
                        // Within the reach of the paper line of the plot's edge: a side the paper line cannot
                        // lie past without leaving the plot, or lying across the fill.
                        let near = |inside: f64, edge: f64| (-1e-6..4.0).contains(&(inside - edge));
                        let same = |a: f64, b: f64| (a - b).abs() < 1e-6;
                        // Each such side of the mark, with the strip of the fill along it and whether it runs up and
                        // down: a neighbour's paper line may lie across the rest of the fill, as one waffle square's
                        // does across the next, but none runs along this side.
                        let (w, h) = (r.w.min(4.0), r.h.min(4.0));
                        let sides = [
                            (near(r.x, plot.x), Rect::new(r.x, r.y, w, r.h), true),
                            (
                                near(plot.right(), r.right()),
                                Rect::new(r.right() - w, r.y, w, r.h),
                                true,
                            ),
                            (near(r.y, plot.y), Rect::new(r.x, r.y, r.w, h), false),
                            (
                                near(plot.bottom(), r.bottom()),
                                Rect::new(r.x, r.bottom() - h, r.w, h),
                                false,
                            ),
                        ];
                        for (at_edge, strip, vertical) in sides {
                            if !at_edge {
                                continue;
                            }
                            *touching.entry(kind).or_default() += 1;
                            for piece in pieces
                                .iter()
                                .filter(|(a, b, _)| if vertical { same(a[0], b[0]) } else { same(a[1], b[1]) })
                            {
                                assert!(
                                    !lies_over(*piece, strip),
                                    "{kind} observation {index}: a paper line runs along the fill at the plot's edge: {piece:?} over {strip:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
        for kind in ["bar", "pareto", "funnel", "treemap", "icicle", "waffle"] {
            assert!(
                touching.get(kind).copied().unwrap_or(0) > 0,
                "{kind} has a mark at the plot's edge: {touching:?}"
            );
        }
    }

    #[test]
    fn a_short_box_plot_is_outlined_as_one_box_round_its_whiskers() {
        let geometry = laid_out(
            r#"{"spec":{"type":"boxplot","title":"T","encoding":{"x":"k","y":"v"}},"rows":[{"k":"a","v":10},{"k":"a","v":11},{"k":"a","v":12},{"k":"a","v":13},{"k":"a","v":14},{"k":"b","v":0},{"k":"b","v":25},{"k":"b","v":50},{"k":"b","v":75},{"k":"b","v":100}]}"#,
        );
        let inks = OutlineInks::new(&ChartTheme::default(), &geometry);
        let panel = &geometry.panels[0];
        let marks = owned_marks("boxplot", panel, 0);
        let boxes = boxes(&marks);
        let whiskers: Vec<&Item> = marks
            .iter()
            .filter(|mark| matches!(mark, Item::Line { .. }) && !inside_box("boxplot", &boxes, mark))
            .collect();
        assert!(!whiskers.is_empty(), "the short box plot draws whiskers");
        assert!(
            whiskers.iter().all(|mark| inside_box("boxplot", &reach(&boxes), mark)),
            "its whiskers lie within the reach of the box's outline"
        );
        let lined = emphasised("boxplot", panel, 0, &inks, 1.0).unwrap();
        // A paper line and an ink line, each one box: no casing along any whisker.
        assert_eq!(lined.len(), 2, "{lined:?}");
        let Item::Rect {
            rect: ink,
            stroke: Some(s),
            ..
        } = &lined[1]
        else {
            panic!("the ink line is a box: {lined:?}")
        };
        let inner = Rect::new(
            ink.x + s.width / 2.0,
            ink.y + s.width / 2.0,
            ink.w - s.width,
            ink.h - s.width,
        );
        for whisker in &whiskers {
            let Item::Line { path, stroke, .. } = whisker else {
                unreachable!()
            };
            let b = path.bounds().unwrap().inflate(stroke.width / 2.0 - 1e-9);
            assert!(
                inner.contains([b.x, b.y]) && inner.contains([b.right(), b.bottom()]),
                "the ink goes round the whisker {b:?}, inside {inner:?}"
            );
        }
    }

    #[test]
    fn a_whisker_comes_back_in_its_own_colour_and_the_median_takes_nothing() {
        // Whiskers long enough that their casings stay clear of the box's outline.
        let geometry = laid_out(
            r#"{"spec":{"type":"boxplot","title":"T","encoding":{"x":"k","y":"v"}},"rows":[{"k":"a","v":0},{"k":"a","v":25},{"k":"a","v":50},{"k":"a","v":75},{"k":"a","v":100},{"k":"b","v":10},{"k":"b","v":30},{"k":"b","v":50},{"k":"b","v":70},{"k":"b","v":90}]}"#,
        );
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
        // The box's own coloured outline comes back over the lines, as the whiskers do.
        let stroked_boxes = parts
            .iter()
            .filter(|mark| matches!(mark, Item::Rect { stroke: Some(s), .. } if !is_paper(s.color, inks.paper)))
            .count();
        assert_eq!(lined.len(), 2 * parts.len() + whiskers + stroked_boxes);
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
    fn a_hollow_candles_ink_line_starts_at_its_own_outline() {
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
            let shift = edge_shift(body, inks.paper);
            // A rising candle is an outline in its colour round paper, and the outline starts at
            // that outline's outer edge, with no paper between; a falling one is filled.
            assert_eq!(shift > 0.0, stroke.is_some(), "candle {index}");
            if let Some(own) = stroke {
                assert!((shift - own.width / 2.0).abs() < 1e-9);
            }
            seen[usize::from(shift > 0.0)] = true;
            let drawn = emphasised("candlestick", panel, index, &inks, 1.0).unwrap();
            let lines: Vec<Rect> = drawn
                .iter()
                .filter_map(|item| match item {
                    Item::Rect {
                        rect, stroke: Some(_), ..
                    } => Some(*rect),
                    _ => None,
                })
                .collect();
            // The paper line, the ink line, then a hollow body's own outline again over the wick's
            // casing, on the body itself.
            let mut want = vec![
                rect.inflate(shift + rule::PAPER_MIDDLE),
                rect.inflate(shift + rule::INK_MIDDLE),
            ];
            if stroke.is_some() {
                want.push(*rect);
            }
            assert_eq!(lines, want, "candle {index}");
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
            // Each line is the cell's own box, grown to put the line just past its edge.
            let rects: Vec<Rect> = own
                .iter()
                .flat_map(|tile| match tile {
                    // Along the plot's edge, a line runs just inside it.
                    Item::Rect { rect, .. } => [
                        within_sides(rect.inflate(rule::PAPER_MIDDLE), panel.plot, rule::PAPER_WIDTH / 2.0).0,
                        within_sides(rect.inflate(rule::INK_MIDDLE), panel.plot, inset(true, rule::INK_WIDTH)).0,
                    ],
                    other => panic!("a cell is a rectangle: {other:?}"),
                })
                .collect();
            for item in &drawn {
                assert!(
                    rects.iter().any(|rect| runs_along(item, *rect)),
                    "cell {index} outlines only itself: {item:?}"
                );
            }
        }
    }

    /// Whether `item` is the line `line` of a box, whole, or, where the box meets the plot's edge,
    /// its paper line's open run of the sides that stay inside it.
    fn runs_along(item: &Item, line: Rect) -> bool {
        match item {
            Item::Rect { rect, .. } => *rect == line,
            Item::Line { path, .. } => path.bounds().is_some_and(|b| {
                let line = line.inflate(1e-6);
                line.contains([b.x, b.y]) && line.contains([b.right(), b.bottom()])
            }),
            _ => false,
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
                        runs_along(
                            &drawn[0],
                            within_sides(area.inflate(rule::PAPER_MIDDLE), panel.plot, rule::PAPER_WIDTH / 2.0).0
                        ),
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
    /// Whether the paper line `paper` starts under the ink line `ink`, no nearer the mark than the
    /// ink starts, and reaches past it: so the ink touches the mark and the paper shows only
    /// beyond it.
    fn inside(paper: &Item, ink: &Item) -> bool {
        const EPS: f64 = 1e-9;
        // How far past the ink line's middle the paper line starts and ends, against the ink's half width.
        // (Under a mark nearly the ink's colour the paper starts at the edge, before the ink.)
        let bands = |offset: f64, p: f64, i: f64| {
            let (start, end) = (offset - p / 2.0, offset + p / 2.0);
            start < i / 2.0 && end >= i / 2.0 - EPS
        };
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
            ) => bands(b.x - a.x, p.width, i.width) && (b.y - a.y - (b.x - a.x)).abs() < 1e-6,
            (Item::Line { path: a, stroke: p, .. }, Item::Line { path: b, stroke: i, .. }) if a == b => {
                i.width <= p.width + EPS
            }
            // A filled shape's edge is offset outward for each line, the paper's further.
            (Item::Line { path: a, stroke: p, .. }, Item::Line { path: b, stroke: i, .. }) => {
                match (a.bounds(), b.bounds()) {
                    // A concave corner's mitre can reach a little further than the offset, so the
                    // paper's edge is checked by its nominal offset and its box by containment.
                    (Some(a), Some(b)) => {
                        a.inflate(EPS).contains([b.x, b.y])
                            && a.inflate(EPS).contains([b.right(), b.bottom()])
                            && bands(rule::PAPER_MIDDLE - rule::INK_MIDDLE, p.width, i.width)
                    }
                    _ => false,
                }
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
                    && bands((ra - rb) * side, p.width, i.width)
            }
            // A plus or a cross is traced as a band between two offsets of its outline, by the same constants.
            (Item::Area { .. }, Item::Area { .. }) => true,
            _ => false,
        }
    }

    #[test]
    fn the_ink_line_lies_inside_its_paper_line_on_every_mark_of_every_type() {
        // The ink line touches the mark and the opaque paper line lies under the rest of it and past it.
        const {
            assert!(rule::INK_WIDTH <= rule::PAPER_WIDTH);
            assert!(rule::LINE_INK_EXTRA <= rule::LINE_PAPER_EXTRA);
            assert!(rule::PAPER_GAP < rule::INK_WIDTH);
            assert!(rule::INK_WIDTH <= rule::PAPER_GAP + rule::PAPER_WIDTH);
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
                    let parts = marks
                        .iter()
                        .filter(|mark| !inside_box(kind, &reach(&boxes), mark))
                        .count();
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
                outline(&mark, Stroke::solid(Rgba([0.0, 0.0, 0.0, 1.0]), width), 0.0, 0.0, gap)
            };
            if matches!(shape, Shape::Plus | Shape::Cross) {
                continue;
            }
            let paper = ring(rule::PAPER_GAP, rule::PAPER_WIDTH);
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
                        if *paper == offset(path, rule::PAPER_MIDDLE) && *ink == offset(path, rule::INK_MIDDLE)),
                "{value}: {outlines:?}"
            );
        }
    }
}
