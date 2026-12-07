//! Chart interaction policy that every host shares: where a measured readout sits beside its
//! mark (FEA-CH-42), the one outline a highlighted mark takes (FEA-CH-53), when the expanded
//! chart turns on a phone (FEA-CH-68), and the chart actions' order, icons and markup (FEA-CH-43).

/// The side of its observation a tooltip sits on. Remembering it lets the host keep the
/// tooltip on one side while datum widths vary under the pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TooltipSide {
    pub right: bool,
    pub below: bool,
}

const TIP_GAP: f64 = 12.0;
/// The least distance between a readout and the chart's edges (FEA-CH-42).
pub const TIP_EDGE: f64 = 8.0;

/// The media query for a phone held upright, where the expanded chart is laid out in landscape
/// and turned a quarter (FEA-CH-68): a portrait screen with a coarse pointer, at most 600 px wide
/// and 1024 px tall, so tablets, including narrow split views, stay upright. Below 360 px the
/// turned dialog's height could not hold a plot's least height under its title and actions, so
/// the narrowest phones stay upright too. Paper never turns. A macro, so the figure styles can
/// `concat!` it.
#[macro_export]
macro_rules! turn_query {
    () => {
        "screen and (orientation:portrait) and (pointer:coarse) and (min-width:360px) and (max-width:600px) and (max-height:1024px)"
    };
}

/// [`turn_query!`] for hosts that test it at run time.
pub const TURN_QUERY: &str = turn_query!();

/// The media query for a short, wide window, whose expanded dialog is already the shape a turned
/// one takes (FEA-CH-68): landscape, at most 600 px tall and at most 1024 px wide in CSS pixels,
/// whatever the pointer, so a phone held sideways and a laptop zoomed to 200 % both match
///. Its dialog takes the turned one's layout without the turn.
pub const SHORT_WIDE_QUERY: &str = "screen and (orientation:landscape) and (max-height:600px) and (max-width:1024px)";

/// Pick the positive (right or below) or negative side along one axis. The previous side is kept
/// while it still fits; the other side is taken only when the previous one does not fit and it
/// does. When neither fits, the previous side stays, or the roomier side is chosen at first.
fn tooltip_axis_side(anchor: f64, reach: [f64; 2], size: f64, bound: f64, previous: Option<bool>) -> bool {
    let fits_positive = anchor + reach[1] + TIP_GAP + size <= bound - TIP_EDGE;
    let fits_negative = anchor - reach[0] - TIP_GAP - size >= TIP_EDGE;
    let fits = |positive: bool| if positive { fits_positive } else { fits_negative };
    let preferred = previous.unwrap_or(true);
    if fits(preferred) {
        preferred
    } else if fits(!preferred) {
        !preferred
    } else {
        previous.unwrap_or(bound - TIP_EDGE - (anchor + reach[1] + TIP_GAP) >= anchor - reach[0] - TIP_GAP - TIP_EDGE)
    }
}

/// Place a measured tooltip beside a mark that reaches `reach[0]` left and `reach[1]` right of
/// its anchor, such as a bar: the tooltip starts past the mark's edge, so it never covers the
/// mark it describes (FEA-CH-42).
pub fn tooltip_beside(
    anchor: [f64; 2],
    reach: [f64; 2],
    size: [f64; 2],
    bounds: [f64; 2],
    previous: Option<TooltipSide>,
) -> ([f64; 2], TooltipSide) {
    let reach = [reach[0].max(0.0), reach[1].max(0.0)];
    let right = tooltip_axis_side(anchor[0], reach, size[0], bounds[0], previous.map(|side| side.right));
    let below = tooltip_axis_side(
        anchor[1],
        [0.0, 0.0],
        size[1],
        bounds[1],
        previous.map(|side| side.below),
    );
    let x = if right {
        anchor[0] + reach[1] + TIP_GAP
    } else {
        anchor[0] - reach[0] - TIP_GAP - size[0]
    };
    let y = if below {
        anchor[1] + TIP_GAP
    } else {
        anchor[1] - TIP_GAP - size[1]
    };
    (
        [
            x.clamp(TIP_EDGE, (bounds[0] - size[0] - TIP_EDGE).max(TIP_EDGE)),
            y.clamp(TIP_EDGE, (bounds[1] - size[1] - TIP_EDGE).max(TIP_EDGE)),
        ],
        TooltipSide { right, below },
    )
}

/// The chart types that zoom along x (FEA-CH-49): those drawn over a continuous or ordered x
/// axis whose marks keep their meaning and the chart its shape in a window. The binned types
/// (histogram, 2D bins, hexbin) stay whole: their bins are the data, and a window would stretch
/// or split them. A contour and a dot plot draw x and y to one scale, so a window along x
/// changes the chart's shape under the reader's fingers; they wait for a zoom along both axes.
pub const ZOOMS_ALONG_X: [&str; 10] = [
    "line",
    "area",
    "scatter",
    "band",
    "density",
    "ecdf",
    "gantt",
    "qq",
    "streamgraph",
    "vector",
];

/// The chart types that zoom each axis on a window of its own (FEA-CH-49): those whose two axes
/// both read numbers and whose marks keep their meaning when either window narrows, so a reader
/// zooms a rectangle, around the pointer and along either axis alone. The plot draws exactly the
/// two windows asked for, as a window along x alone is drawn. A map zooms along both axes too, but
/// draws one scale and fits its two windows whole; it is not in this list.
pub const ZOOMS_EACH_AXIS: [&str; 2] = ["scatter", "vector"];

/// Whether a chart of type `kind` zooms each axis on a window of its own (see
/// [`ZOOMS_EACH_AXIS`]), when its layout gives a second axis (`XScale::y`).
pub fn zooms_each_axis(kind: &str) -> bool {
    ZOOMS_EACH_AXIS.contains(&kind)
}

/// Whether a chart of type `kind` laid out as `geometry` zooms (FEA-CH-49): one of
/// [`ZOOMS_ALONG_X`] whose layout gives an x axis to zoom along, or any chart whose layout gives
/// a second axis, as a map does. Core reserves Reset zoom's place by it and the runtime zooms
/// by it, so the page does not move when the runtime starts.
pub fn zooms(kind: &str, geometry: &crate::geometry::Geometry) -> bool {
    geometry
        .panels
        .first()
        .and_then(|p| p.x.as_ref())
        .is_some_and(|x| x.y.is_some() || ZOOMS_ALONG_X.contains(&kind))
}

/// The chart types whose marks are lines, curves or filled layers over x, read at the nearest x
/// (FEA-CH-53): a guide at the observation and, on each series' own mark, a filled dot with the
/// [`outline`] around it. They answer the pointer, the keyboard and the legend as a line does; what a fill
/// adds (an area's, a band's, a density's) stays at its own strength and follows its series
/// when the legend or a layer picks it out.
pub const LINE_BASED: [&str; 6] = ["line", "area", "band", "density", "ecdf", "streamgraph"];

/// Whether `kind` is one of [`LINE_BASED`].
pub fn is_line_based(kind: &str) -> bool {
    LINE_BASED.contains(&kind)
}

/// Whether a chart of type `kind` picks out one layer of its stack: a streamgraph and a stacked
/// area (`stacked`). The pointer's layer keeps full strength while the others recede, and the
/// dot sits on that layer's upper edge; over no layer, and from the keyboard of a stacked area,
/// every layer keeps full strength and takes a dot on its edge.
pub fn layered(kind: &str, stacked: bool) -> bool {
    kind == "streamgraph" || (kind == "area" && stacked)
}

/// The chart types a reader turns with the pointer, the touch and Shift with the arrow keys: the
/// three-dimensional ones, whose author's `style.azimuth` and `style.elevation` are only where
/// the view starts. A host lays the chart out again with the reader's angles in
/// [`Options::view`](crate::layout::Options::view); the angles come from
/// [`turn_by_pixels`](crate::layout::turn_by_pixels) and
/// [`turn_by_degrees`](crate::layout::turn_by_degrees).
pub const ROTATES: [&str; 3] = ["surface", "scatter3d", "bar3d"];

/// Whether a chart of type `kind` turns.
pub fn rotates(kind: &str) -> bool {
    ROTATES.contains(&kind)
}

/// The outline every highlighted mark takes, in every chart type and every style, light and
/// dark (FEA-CH-53, as the draft card DRAFT-37 amends it; Daniel, 28 November 2026: "every
/// highlight gets the black outline"; 4 December 2026: the outline "at the edge of the point
/// instead of having a wide gap in between"). It is one treatment and nothing else: an ink line,
/// the style's own text ink, that starts at the mark's visible edge and runs outward, over a
/// paper line that lies under it and shows past it. No paper lies between the mark and the ink,
/// and no ring in the mark's colour, band, glow, edge or border marks a highlight.
pub mod outline {
    /// The ink line's width in CSS pixels, from the mark's edge outward, and the share of the ink
    /// it keeps over the paper line under it (the engine draws it as one opaque colour that
    /// already holds that share).
    pub const INK_WIDTH: f64 = 1.5;
    pub const INK_ALPHA: f64 = 0.85;
    /// Where the paper line starts past the mark's edge, under the ink line so its soft inner edge
    /// never shows between the ink and the mark, and its width: it reaches 1 px past the ink, so
    /// the outline reads against any neighbour.
    pub const PAPER_GAP: f64 = 0.5;
    pub const PAPER_WIDTH: f64 = 2.0;
    /// How far past the mark's edge each line's middle lies: the ink line's, then the paper line's.
    pub const INK_MIDDLE: f64 = INK_WIDTH / 2.0;
    pub const PAPER_MIDDLE: f64 = PAPER_GAP + PAPER_WIDTH / 2.0;
    /// Where a mark's own colour is nearly the ink (within `DARK_CONTRAST`:1 of it, as Hand-drawn's
    /// marks and the darkest series are), an outline flush with it would only read as the mark
    /// grown: the ink line starts `DARK_GAP` past its edge instead, the paper showing between
    /// (Daniel, 4 December 2026).
    pub const DARK_CONTRAST: f64 = 1.5;
    pub const DARK_GAP: f64 = 1.0;
    /// Along a line, how much wider than the line the ink line and the paper line are drawn, so
    /// the outline is a casing on both sides of it with the same reach as round any other mark.
    pub const LINE_INK_EXTRA: f64 = 2.0 * INK_WIDTH;
    pub const LINE_PAPER_EXTRA: f64 = 2.0 * (PAPER_GAP + PAPER_WIDTH);
}

/// Where a hovered, tapped or keyboard-selected mark takes the [`outline`], by the chart's type,
/// so every chart of a type answers alike, whatever its data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emphasis {
    /// A mark read by where it stands: the hover dot of a line-based chart, a point of a cloud.
    /// The host draws the dot (grown, for a cloud) and the outline stands around it.
    Dot,
    /// Any other mark: the outline follows the mark's own shape, a bar, a wedge, a cell, a
    /// ribbon, a node, an arrow or a word.
    Mark,
}

/// The chart types whose marks are read by where they stand: [`LINE_BASED`] ones answer with a
/// hover dot, the others with a point that grows (FEA-CH-53).
pub const DOT_TYPES: [&str; 5] = ["scatter", "strip", "qq", "splom", "scatter3d"];

/// The emphasis of a hovered mark on a chart of type `kind`: every type takes the outline, around
/// a dot where the mark is read by its position, along the mark's shape on every other. A type's
/// hover may also dim or grow marks (FEA-CH-52), which is not a highlight.
pub fn emphasis(kind: &str) -> Emphasis {
    if is_line_based(kind) || DOT_TYPES.contains(&kind) {
        Emphasis::Dot
    } else {
        Emphasis::Mark
    }
}

/// The chart types whose legend dims nothing when a reader picks a series: a flow chart's
/// ribbons and nodes answer with the outline alone (FEA-CH-33, FEA-CH-52). Every other type
/// dims the other series to 20% and outlines the picked series as well.
pub const OUTLINES_FROM_LEGEND: [&str; 2] = ["sankey", "alluvial"];

/// Whether the legend of a chart of type `kind` dims nothing and only outlines the series a
/// reader picks, where the legend of every other type dims the rest and outlines it too. This
/// is the one place that decides it: a host asks here, and draws the [`outline`].
pub fn outlines_from_legend(kind: &str) -> bool {
    OUTLINES_FROM_LEGEND.contains(&kind)
}

/// The chart actions in their order, as `(kind, label)` (FEA-CH-43). Reset zoom joins only while
/// the chart is zoomed.
pub const ACTIONS: [(&str, &str); 4] = [
    ("table", "Table"),
    ("png", "Download PNG"),
    ("csv", "CSV"),
    ("expand", "Expand"),
];

/// A 16-unit stroke icon for an action, drawn in the text colour beside its label.
pub fn action_icon(kind: &str) -> &'static str {
    match kind {
        "table" => "M2 3h12v10H2zM2 6.5h12M2 10h12M6.5 3v10",
        "png" | "download" => "M8 2v8M4.5 6.5 8 10l3.5-3.5M2.5 13.5h11",
        "csv" => "M4 2h5l3 3v9H4zM9 2v3h3M6 8.5h4M6 11h4",
        "expand" => "M9.5 2.5h4v4M13.5 2.5 9 7M6.5 13.5h-4v-4M2.5 13.5 7 9",
        "close" => "M3.5 3.5l9 9M12.5 3.5l-9 9",
        _ => "M3 8a5 5 0 1 0 1.5-3.5M3 2.5v2.5h2.5",
    }
}

/// One action button's markup. Core reserves the group with these same buttons, so the runtime
/// fills it without moving anything (FEA-CH-64); `label` must already be HTML-safe.
pub fn action_html(kind: &str, label: &str) -> String {
    format!(
        "<button type=\"button\" class=\"rv-chart__action rv-chart__action--{kind}\"><svg viewBox=\"0 0 16 16\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"{}\"/></svg><span>{label}</span></button>",
        action_icon(kind)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A readout beside a point mark, which reaches nowhere past its anchor.
    fn beside(
        anchor: [f64; 2],
        size: [f64; 2],
        bounds: [f64; 2],
        previous: Option<TooltipSide>,
    ) -> ([f64; 2], TooltipSide) {
        tooltip_beside(anchor, [0.0, 0.0], size, bounds, previous)
    }

    #[test]
    fn measured_tooltips_flip_and_stay_inside_narrow_charts() {
        for anchor in [[0.0, 0.0], [320.0, 250.0], [160.0, 125.0]] {
            let [x, y] = beside(anchor, [240.0, 110.0], [320.0, 250.0], None).0;
            assert!(x >= 8.0 && x + 240.0 <= 312.0);
            assert!(y >= 8.0 && y + 110.0 <= 242.0);
        }
        assert!(beside([300.0, 220.0], [90.0, 40.0], [320.0, 250.0], None).0[0] < 300.0);
    }
    #[test]
    fn a_tooltip_beside_a_bar_starts_past_its_edge_on_either_side() {
        // A 60 px bar centred at x = 200: the readout clears its right edge.
        let ([x, _], side) = tooltip_beside([200.0, 100.0], [30.0, 30.0], [150.0, 60.0], [600.0, 300.0], None);
        assert!(side.right && x >= 230.0 + 12.0, "{x}");
        // Near the right edge it flips and clears the bar's left edge instead.
        let ([x, _], side) = tooltip_beside([500.0, 100.0], [30.0, 30.0], [150.0, 60.0], [600.0, 300.0], None);
        assert!(!side.right && x + 150.0 <= 470.0 - 12.0, "{x}");
    }
    #[test]
    fn tooltips_keep_their_side_until_it_stops_fitting() {
        let bounds = [600.0, 300.0];
        let (_, first) = beside([100.0, 100.0], [200.0, 80.0], bounds, None);
        assert!(first.right && first.below);
        // Moving right then back left: it flips once when the right side runs out and then
        // stays on the left until the left side stops fitting, instead of jumping with each
        // datum's width.
        let mut side = Some(first);
        let mut flips = 0;
        for step in 0..=60 {
            let width = if step % 2 == 0 { 120.0 } else { 220.0 };
            let anchor = [100.0 + step as f64 * 7.0, 100.0];
            let (position, next) = beside(anchor, [width, 80.0], bounds, side);
            flips += usize::from(side.is_some_and(|s| s.right != next.right));
            assert!(position[0] >= 8.0 && position[0] + width <= 592.0);
            side = Some(next);
        }
        assert_eq!(flips, 1, "a rightward sweep flips once");
        for step in (0..=60).rev() {
            let width = if step % 2 == 0 { 120.0 } else { 220.0 };
            let anchor = [100.0 + step as f64 * 7.0, 100.0];
            let (_, next) = beside(anchor, [width, 80.0], bounds, side);
            flips += usize::from(side.is_some_and(|s| s.right != next.right));
            side = Some(next);
        }
        assert!(flips <= 2, "the sweep back does not flicker: {flips}");
    }
    #[test]
    fn a_tooltip_that_fits_nowhere_keeps_its_previous_side() {
        let bounds = [320.0, 250.0];
        let kept = TooltipSide {
            right: false,
            below: true,
        };
        let (position, side) = beside([160.0, 125.0], [240.0, 110.0], bounds, Some(kept));
        assert_eq!(side.right, kept.right);
        assert!(position[0] >= 8.0 && position[0] + 240.0 <= 312.0);
    }
}

/// The margin of a series name's button around the name the canvas draws (FEA-CH-27).
pub const NAME_MARGIN: f64 = 2.0;
/// The least width and height of a name button's target, in CSS pixels (WCAG 2.5.8).
pub const NAME_TARGET: f64 = 24.0;

/// How far a name's target keeps from the centre of a dot of its own line: a pointer on the dot
/// is off the target by more than the fraction of a pixel a browser rounds a pointer by.
const NAME_CLEAR: f64 = 3.0;
/// How far beside a name's text a dot can lie and still move the name's target. A moved target
/// still holds the name with its margin, so beside a name of no width it reaches the target's
/// width less the margin past the text, and it reads a dot the clearance beyond that; 7 px more
/// are spare.
const NAME_REACH: f64 = NAME_TARGET - NAME_MARGIN + NAME_CLEAR + 7.0;

/// The stretch of `points`, in rising order of `x`, that lies within a name target's reach of
/// `text`: the only points [`name_target`] can react to. A line of a hundred thousand points is
/// bisected, not walked, on every layout and zoom frame. Points in no rising order are all kept.
pub fn name_stretch<T>(points: &[T], x: impl Fn(&T) -> f64, text: crate::geometry::Rect) -> std::ops::Range<usize> {
    name_stretch_indices(points.len(), |i| x(&points[i]), text)
}

pub(crate) fn name_stretch_indices(
    count: usize,
    x: impl Fn(usize) -> f64,
    text: crate::geometry::Rect,
) -> std::ops::Range<usize> {
    if count == 0
        || !matches!(
            x(0).partial_cmp(&x(count - 1)),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        )
    {
        return 0..count;
    }
    let partition = |advance: &dyn Fn(f64) -> bool| {
        let mut low = 0;
        let mut high = count;
        while low < high {
            let mid = low + (high - low) / 2;
            if advance(x(mid)) {
                low = mid + 1;
            } else {
                high = mid;
            }
        }
        low
    };
    let from = partition(&|x| x < text.x - NAME_REACH);
    let to = partition(&|x| x <= text.right() + NAME_REACH);
    from..to.max(from)
}

/// A name button's target over the text at `text`: the name with its margin, and at least 24 by
/// 24 CSS pixels (WCAG 2.5.8). The hit area beyond the name is centred on it, except beside a
/// dot of the name's own line: a name stands 5 px from its line, so a centred target would take
/// the pointer on the dot it names, and whoever points at that value would get the series, not
/// the value. There the target starts 3 px past the dot, at the name's own edge at the latest,
/// and its extra area grows away from the line.
///
/// The layout keeps two names' targets apart by this box and the runtime lays the button over
/// it, so the two cannot disagree about where a target is.
pub fn name_target(text: crate::geometry::Rect, dots: &[[f64; 2]]) -> crate::geometry::Rect {
    use crate::geometry::Rect;
    const CLEAR: f64 = NAME_CLEAR;
    let name = text.inflate(NAME_MARGIN);
    let (w, h) = (name.w.max(NAME_TARGET), name.h.max(NAME_TARGET));
    let mut target = Rect::new(name.x + name.w / 2.0 - w / 2.0, name.y + name.h / 2.0 - h / 2.0, w, h);
    for dot in dots {
        if !target.inflate(CLEAR).contains(*dot) {
            continue;
        }
        if dot[1] <= name.y {
            target.y = target.y.max((dot[1] + CLEAR).min(name.y));
        } else if dot[1] >= name.bottom() {
            target.y = target.y.min((dot[1] - CLEAR).max(name.bottom()) - h);
        } else if dot[0] <= name.x {
            target.x = target.x.max((dot[0] + CLEAR).min(name.x));
        } else if dot[0] >= name.right() {
            target.x = target.x.min((dot[0] - CLEAR).max(name.right()) - w);
        }
    }
    target
}

#[cfg(test)]
mod emphasis_tests {
    use super::{DOT_TYPES, Emphasis, LINE_BASED, emphasis, is_line_based, layered, outline};
    use crate::block::ChartType;

    #[test]
    fn every_chart_type_takes_the_outline_and_only_the_point_types_stand_in_a_dot() {
        let mut dots = 0;
        for kind in ChartType::all().map(ChartType::name) {
            let dot = is_line_based(kind) || DOT_TYPES.contains(&kind);
            assert_eq!(
                emphasis(kind),
                if dot { Emphasis::Dot } else { Emphasis::Mark },
                "{kind}"
            );
            dots += usize::from(dot);
        }
        // A renamed type would fall out of the lists and leave this count short.
        assert_eq!(dots, LINE_BASED.len() + DOT_TYPES.len());
        assert!(DOT_TYPES.iter().all(|kind| ChartType::parse(kind).is_some()));
    }

    #[test]
    fn filled_marks_and_the_types_that_had_no_outline_answer_along_their_shape() {
        for kind in [
            "bar",
            "packed-bubble",
            "funnel",
            "treemap",
            "pie",
            "heatmap",
            "gauge",
            "sankey",
            "radar",
            "parallel",
            "ribbon",
            "chord",
            "waffle",
            "ohlc",
            "vector",
            "wordcloud",
            "contour",
            "flow",
        ] {
            assert_eq!(emphasis(kind), Emphasis::Mark, "{kind}");
        }
    }

    #[test]
    fn the_outline_starts_at_the_marks_edge_and_its_paper_reaches_past_the_ink() {
        assert_eq!(outline::INK_WIDTH, 1.5);
        assert_eq!(outline::PAPER_WIDTH, 2.0);
        const {
            // The paper line starts under the ink line and ends past it.
            assert!(outline::PAPER_GAP > 0.0 && outline::PAPER_GAP < outline::INK_WIDTH);
            assert!(outline::PAPER_GAP + outline::PAPER_WIDTH > outline::INK_WIDTH);
            // A casing reaches as far past a line as the outline does past any other mark.
            assert!(outline::LINE_INK_EXTRA == 2.0 * outline::INK_WIDTH);
            assert!(outline::LINE_PAPER_EXTRA > outline::LINE_INK_EXTRA);
        }
    }

    #[test]
    fn only_a_stacked_area_and_a_streamgraph_pick_a_layer() {
        assert!(layered("streamgraph", false) && layered("streamgraph", true));
        assert!(layered("area", true) && !layered("area", false));
        for kind in ["line", "band", "density", "ecdf", "bar"] {
            assert!(!layered(kind, true), "{kind}");
        }
    }

    #[test]
    fn every_line_based_type_answers_as_a_line_does() {
        for kind in LINE_BASED {
            assert!(ChartType::parse(kind).is_some(), "{kind} is a chart type");
            assert_eq!(emphasis(kind), emphasis("line"), "{kind}");
        }
        for kind in ["bar", "scatter", "radar", "parallel", "sankey", "pie", "combo"] {
            assert!(!is_line_based(kind), "{kind}");
        }
    }
}

#[cfg(test)]
mod legend_outline_tests {
    use super::{OUTLINES_FROM_LEGEND, outlines_from_legend};
    use crate::block::ChartType;

    #[test]
    fn only_the_flow_charts_dim_nothing_from_the_legend() {
        assert_eq!(OUTLINES_FROM_LEGEND, ["sankey", "alluvial"]);
        for kind in ChartType::all().map(ChartType::name) {
            assert_eq!(
                outlines_from_legend(kind),
                OUTLINES_FROM_LEGEND.contains(&kind),
                "{kind}"
            );
        }
        // Every other chart dims the rest from the legend and outlines the picked series too
        // (FEA-CH-33, FEA-CH-52).
        for kind in [
            "line", "bar", "scatter", "pie", "treemap", "sunburst", "heatmap", "chord", "ribbon", "flow",
        ] {
            assert!(!outlines_from_legend(kind), "{kind}");
        }
    }

    #[test]
    fn a_chart_that_dims_nothing_from_the_legend_is_a_chart_type() {
        for kind in OUTLINES_FROM_LEGEND {
            assert!(ChartType::parse(kind).is_some(), "{kind} is a chart type");
        }
    }
}

#[cfg(test)]
mod name_target_tests {
    use super::{NAME_MARGIN, name_target};
    use crate::geometry::Rect;

    #[test]
    fn a_name_under_its_line_keeps_its_target_off_the_dot_it_names() {
        // The flagship's Epoch chart: Anthropic stands 5 px under its line at April 2025.
        let name = Rect::new(299.9, 125.5, 64.8, 15.6);
        let dot = [299.1, 120.5];
        let centred = name_target(name, &[]);
        assert!((centred.y - 121.3).abs() < 1e-9 && centred.h == 24.0, "{centred:?}");
        assert!(centred.inflate(1.0).contains(dot), "the centred target reaches the dot");
        let target = name_target(name, &[dot, [316.8, 116.1]]);
        assert!(!target.inflate(2.9).contains(dot), "{target:?}");
        assert_eq!((target.w, target.h), (centred.w, 24.0));
        assert!(name.inflate(NAME_MARGIN).inside(&target, 1e-9), "{target:?}");
    }

    #[test]
    fn a_name_over_its_line_or_beside_its_end_grows_away_from_the_dot() {
        let name = Rect::new(100.0, 50.0, 12.0, 15.6);
        let over = name_target(name, &[[106.0, 71.0]]);
        assert!(over.bottom() <= 68.0 + 1e-9 && over.h == 24.0, "{over:?}");
        let beside = name_target(name, &[[95.0, 58.0]]);
        assert!(beside.x >= 98.0 - 1e-9 && beside.w == 24.0, "{beside:?}");
        assert!(name.inflate(NAME_MARGIN).inside(&beside, 1e-9), "{beside:?}");
        // A dot the centred target does not come near changes nothing.
        assert_eq!(name_target(name, &[[60.0, 58.0]]), name_target(name, &[]));
    }
}
