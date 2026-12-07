//! What the three-dimensional types share (`surface`, `scatter3d`, `bar3d`): an orthographic
//! projection of the unit cube onto the page, the box with its walls, grid and tick labels, and the
//! fit of the whole box with its labels into a frame. A painter maps its data into the cube
//! (each coordinate from -0.5 to 0.5), projects it with [`Scene::at`] and draws far marks first
//! (painter's algorithm), so the 3-D chart is plain 2-D items and every renderer and check works
//! on it unchanged (FEA-CH-75). The view comes from `style.azimuth` and `style.elevation`, or from
//! the reader's own angles in [`Options::view`](super::Options::view); a host turns the chart by
//! laying it out again with new angles from [`turn_by_pixels`] and [`turn_by_degrees`], so every
//! angle goes through this one projection.

use super::{Ctx, GRID_WIDTH, MIN_PLOT, Style};
use crate::axis::{self, ValueSpec, Zero};
use crate::block::ChartBlock;
use crate::color::{self, Oklch};
use crate::det::{hypot, sin_cos};
use crate::geometry::{Anchor, DropReason, Face, Fill, Item, Path, Rect, Role, Stroke, Text};
use crate::numbers::Format;
use std::cell::RefCell;

/// Degrees the view turns round the vertical axis when the author gives none.
pub(super) const DEFAULT_AZIMUTH: f64 = 35.0;
/// Degrees the view looks down when the author gives none.
pub(super) const DEFAULT_ELEVATION: f64 = 28.0;
/// The lowest view, in degrees: lower and the floor would flatten to a line.
pub const MIN_ELEVATION: f64 = 5.0;
/// The highest view, in degrees: higher and the box would look straight down.
pub const MAX_ELEVATION: f64 = 85.0;
/// Degrees the view turns for each pixel a pointer is dragged: a drag across 720 px is one full
/// turn round the vertical axis, and 160 px take the view from its lowest to its highest.
const DEGREES_PER_PIXEL: f64 = 0.5;
/// Degrees one key press turns the view.
pub const KEY_TURN: f64 = 5.0;
/// Gap between a box edge and its tick labels.
const TICK_GAP: f64 = 7.0;
/// Length of a tick mark.
const TICK_LEN: f64 = 4.0;
/// The space between the two rows of a floor edge's staggered tick labels.
const STAGGER_GAP: f64 = 2.0;
/// How far out, in lines, the second row of staggered tick labels may stand: the least that clears.
const STAGGER_STEPS: [f64; 5] = [1.0, 1.5, 2.0, 2.5, 3.0];
/// How much further from the vertical axis its tick labels stand when the view looks straight
/// down: there the axis is short and the surface's corner meets it, so the labels need the room.
const HIGH_VIEW_GAP: f64 = 6.0;
/// The tick mark stops this far short of its label.
const TICK_TO_LABEL: f64 = 3.0;
/// The elevations the fit tries, in degrees; see [`fit_views`] for the azimuths.
const FIT_ELEVATIONS: [f64; 5] = [MIN_ELEVATION, 20.0, 40.0, 62.0, MAX_ELEVATION];
/// How far the unit cube's silhouette reaches from its centre at any angle, in cube edges: across
/// (a corner turned square to the viewer, half the floor's diagonal) and up or down (the corner
/// reached at an elevation of about 55 degrees, half the cube's diagonal).
const HALF_ACROSS: f64 = std::f64::consts::FRAC_1_SQRT_2;
const HALF_HIGH: f64 = 0.866_025_403_784_438_6;
/// How much of its tight size the fit gives the box: the angles it tries are a sample, and a view
/// between them may need a little more room.
const FIT_MARGIN: f64 = 0.98;
/// The smallest cube edge, in pixels, the fit gives a box.
const MIN_SCALE: f64 = 12.0;
/// A frame narrower than this is a phone's column, where the chart's frame is as tall as it is
/// wide (see [`frame_height`]).
const NARROW: f64 = 480.0;
/// Px between the lowest tick label and the row of titles under the box.
const ROW_GAP: f64 = 6.0;
/// Px between two titles that share the row under the box.
const ROW_BETWEEN: f64 = 16.0;
/// The titles move into rows only where that makes the box at least this many times as large: next
/// to its axis a title says most plainly which axis it names.
const ROWS_GAIN: f64 = 1.2;

/// The direction the chart is seen from.
#[derive(Debug, Clone, Copy)]
pub(super) struct View {
    sin_a: f64,
    cos_a: f64,
    sin_e: f64,
    cos_e: f64,
    elevation: f64,
}

/// The view a block asks for as `[azimuth, elevation]` in degrees, the azimuth within 0 and 360 and
/// the elevation within [`MIN_ELEVATION`] and [`MAX_ELEVATION`]: where a reader's turning starts,
/// and where the reset returns to.
pub fn authored_view(block: &ChartBlock) -> [f64; 2] {
    let finite = |v: Option<f64>, default: f64| v.filter(|x| x.is_finite()).unwrap_or(default);
    clamp_view([
        finite(block.style_number("azimuth"), DEFAULT_AZIMUTH),
        finite(block.style_number("elevation"), DEFAULT_ELEVATION),
    ])
}

/// `view` as the projection takes it: the azimuth wrapped into 0 to 360, the elevation held
/// between [`MIN_ELEVATION`] and [`MAX_ELEVATION`], a number that is not finite as the default.
fn clamp_view(view: [f64; 2]) -> [f64; 2] {
    let [azimuth, elevation] = view;
    [
        if azimuth.is_finite() {
            azimuth.rem_euclid(360.0)
        } else {
            DEFAULT_AZIMUTH
        },
        if elevation.is_finite() {
            elevation.clamp(MIN_ELEVATION, MAX_ELEVATION)
        } else {
            DEFAULT_ELEVATION
        },
    ]
}

/// `view` turned by `degrees` as `[azimuth, elevation]`: a positive azimuth brings the near side
/// of the box to the right, a positive elevation looks down from higher. The elevation stops at
/// its limits; the azimuth goes round.
pub fn turn_by_degrees(view: [f64; 2], degrees: [f64; 2]) -> [f64; 2] {
    clamp_view([view[0] + degrees[0], view[1] + degrees[1]])
}

/// `view` turned by a pointer dragged `pixels` as `[right, down]`: the box follows the pointer, as
/// if its near face and its top were held and pulled along.
pub fn turn_by_pixels(view: [f64; 2], pixels: [f64; 2]) -> [f64; 2] {
    turn_by_degrees(view, [pixels[0] * DEGREES_PER_PIXEL, pixels[1] * DEGREES_PER_PIXEL])
}

/// The view `t` of the way (0 to 1) from `from` to `to`: the azimuth the shorter way round, the
/// elevation straight. A host glides a reset back to the author's view by it.
pub fn between_views(from: [f64; 2], to: [f64; 2], t: f64) -> [f64; 2] {
    let (from, to) = (clamp_view(from), clamp_view(to));
    let mut round = (to[0] - from[0]).rem_euclid(360.0);
    if round > 180.0 {
        round -= 360.0;
    }
    let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 1.0 };
    clamp_view([from[0] + round * t, from[1] + (to[1] - from[1]) * t])
}

/// A projected point: page offsets (y down) and how near the viewer it is (larger is nearer).
#[derive(Debug, Clone, Copy)]
pub(super) struct Pt {
    pub x: f64,
    pub y: f64,
    pub depth: f64,
}

impl View {
    /// The view from `azimuth` and `elevation` in degrees; the elevation stays between 5 and 85
    /// so the floor never flattens to a line and the box never looks straight down.
    pub fn new(azimuth: f64, elevation: f64) -> View {
        let elevation = elevation.clamp(MIN_ELEVATION, MAX_ELEVATION);
        // The same projection lays out the chart and its diagnostic regions on native and Wasm.
        let (sin_a, cos_a) = sin_cos(azimuth.rem_euclid(360.0).to_radians());
        let (sin_e, cos_e) = sin_cos(elevation.to_radians());
        View {
            sin_a,
            cos_a,
            sin_e,
            cos_e,
            elevation,
        }
    }

    /// The view the reader has turned the chart to, or else the one the block asks for.
    pub fn of(ctx: &Ctx) -> View {
        let [azimuth, elevation] = ctx
            .opts
            .view
            .filter(|v| v.iter().all(|a| a.is_finite()))
            .unwrap_or_else(|| authored_view(ctx.block));
        View::new(azimuth, elevation)
    }

    /// `p` in the unit cube on the page at unit scale.
    pub fn project(&self, p: [f64; 3]) -> Pt {
        let across = p[0] * self.cos_a - p[1] * self.sin_a;
        let away = p[0] * self.sin_a + p[1] * self.cos_a;
        Pt {
            x: across,
            y: -(p[2] * self.cos_e + away * self.sin_e),
            depth: -away * self.cos_e + p[2] * self.sin_e,
        }
    }

    /// The direction from the cube to the viewer: a face is seen when its outward normal points
    /// along it.
    pub fn toward_viewer(&self) -> [f64; 3] {
        [-self.sin_a * self.cos_e, -self.cos_a * self.cos_e, self.sin_e]
    }
}

/// Where the axis titles of a box stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Titles {
    /// Beside their axes: the x and y titles out past the tick labels of their floor edges, and
    /// the vertical axis's over its axis.
    Beside,
    /// In rows over and under the box, where a narrow frame has no room for them at the box's
    /// sides: the vertical axis's over the box, the x and y titles under it on `lines` lines,
    /// each under its edge as far as the frame's `sides` (its left and right, in px) let it.
    Rows { lines: u8, sides: [f64; 2] },
}

/// A view placed on the page: the cube's edge in pixels, where its centre lands and where its axis
/// titles stand.
#[derive(Debug, Clone, Copy)]
pub(super) struct Scene {
    pub view: View,
    pub s: f64,
    pub c: [f64; 2],
    pub titles: Titles,
}

impl Scene {
    pub fn at(&self, p: [f64; 3]) -> Pt {
        let q = self.view.project(p);
        Pt {
            x: self.c[0] + self.s * q.x,
            y: self.c[1] + self.s * q.y,
            depth: q.depth,
        }
    }
}

/// One axis of the box: labelled ticks at positions in the cube and a title.
#[derive(Debug, Clone)]
pub(super) struct Axis3 {
    pub ticks: Vec<(f64, String)>,
    pub title: String,
    /// Whether the ticks name categories, each of which a reader needs, rather than round
    /// numbers, of which every other one is enough.
    pub names: bool,
}

/// A numeric axis from `lo` to `hi` mapped onto the cube.
#[derive(Debug, Clone, Copy)]
pub(super) struct Lin {
    pub lo: f64,
    pub hi: f64,
}

impl Lin {
    /// Cube coordinate of `v`.
    pub fn t(&self, v: f64) -> f64 {
        let t = crate::scale::position(v, self.lo, self.hi);
        if t.is_finite() { t.clamp(0.0, 1.0) - 0.5 } else { 0.0 }
    }
}

/// The height of the frame a 3-D chart `width` px wide draws in: the author's ratio, or else
/// `ratio` on a wide frame and a square on a phone's column. A box seen from an angle is taller
/// than it is wide ([`HALF_HIGH`] against [`HALF_ACROSS`]), so in a frame flatter than a square
/// its height, and not the column's width, would set its size.
pub(super) fn frame_height(width: f64, authored: Option<f64>, ratio: f64) -> f64 {
    let height = match authored {
        Some(ratio) => width / ratio,
        None if width < NARROW => width,
        None => width / ratio,
    };
    height.max(MIN_PLOT)
}

/// About how long a cube edge is on the page in `frame`, which sets how many ticks an axis gets.
pub(super) fn edge_estimate(frame: Rect) -> f64 {
    (frame.w.min(frame.h * 1.5) * 0.6).max(60.0)
}

/// A numeric axis whose limits are round values, with ticks for an edge about `length` px long.
pub(super) fn linear_axis(
    ctx: &Ctx,
    data: [f64; 2],
    zero: Zero,
    length: f64,
    format: &Format,
    title: String,
) -> (Axis3, Lin) {
    let a = axis::value_axis(&ValueSpec {
        data,
        zero,
        min: None,
        max: None,
        length,
        horizontal: false,
        format,
        font: &ctx.style.figures,
        size: ctx.size(),
    });
    let lin = Lin { lo: a.lo, hi: a.hi };
    let ticks = a
        .ticks
        .iter()
        .zip(&a.labels)
        .map(|(v, l)| (lin.t(*v), l.clone()))
        .collect();
    (
        Axis3 {
            ticks,
            title,
            names: false,
        },
        lin,
    )
}

/// A category axis: the names at the centres of equal cells.
pub(super) fn category_axis(names: &[String], title: String) -> Axis3 {
    let n = names.len().max(1) as f64;
    Axis3 {
        ticks: names
            .iter()
            .enumerate()
            .map(|(i, name)| ((i as f64 + 0.5) / n - 0.5, name.clone()))
            .collect(),
        title,
        names: true,
    }
}

/// The box as drawn: its items and the labels that did not fit.
pub(super) struct Boxed {
    pub items: Vec<Item>,
    pub dropped: Vec<(String, DropReason, Rect)>,
}

/// Keeps the labels that fit the frame and do not touch one already kept.
struct Placer {
    frame: Option<Rect>,
    kept: Vec<Rect>,
    items: Vec<Item>,
    dropped: Vec<(String, DropReason, Rect)>,
}

impl Placer {
    /// Whether a label at `b` would be kept.
    fn fits(&self, b: &Rect) -> bool {
        self.frame.is_none_or(|f| b.inside(&f, 0.5)) && !self.kept.iter().any(|k| k.overlaps(b, -2.0))
    }

    fn put(&mut self, text: Text) -> bool {
        let b = text.bounds;
        if self.frame.is_some_and(|f| !b.inside(&f, 0.5)) {
            self.dropped.push((text.text.clone(), DropReason::OutOfBounds, b));
            return false;
        }
        if self.kept.iter().any(|k| k.overlaps(&b, -2.0)) {
            self.dropped.push((text.text.clone(), DropReason::Collision, b));
            return false;
        }
        self.kept.push(b);
        self.items.push(Item::Text(text));
        true
    }
}

/// Unit normal of the edge `a`-`b` on the page that points away from the box's centre.
fn outward(scene: &Scene, a: [f64; 3], b: [f64; 3]) -> [f64; 2] {
    let (p, q) = (scene.at(a), scene.at(b));
    let (ex, ey) = (q.x - p.x, q.y - p.y);
    let len = hypot(ex, ey);
    let mid = [(p.x + q.x) / 2.0 - scene.c[0], (p.y + q.y) / 2.0 - scene.c[1]];
    if len < 1e-9 {
        let m = hypot(mid[0], mid[1]);
        return if m < 1e-9 { [0.0, 1.0] } else { [mid[0] / m, mid[1] / m] };
    }
    let mut n = [-ey / len, ex / len];
    if n[0] * mid[0] + n[1] * mid[1] < 0.0 {
        n = [-n[0], -n[1]];
    }
    n
}

/// A label centred beside `at`, pushed out along `n` by `gap` and by half its own extent along `n`.
#[allow(clippy::too_many_arguments)]
fn beside(ctx: &Ctx, text: &str, at: [f64; 2], n: [f64; 2], gap: f64, role: Role, face: Face, color: Oklch) -> Text {
    let probe = ctx.text(text, 0.0, 0.0, Anchor::Middle, face, role, color);
    let off = gap + n[0].abs() * probe.bounds.w / 2.0 + n[1].abs() * probe.bounds.h / 2.0;
    ctx.text_mid(
        text,
        at[0] + n[0] * off,
        at[1] + n[1] * off,
        Anchor::Middle,
        face,
        role,
        color,
    )
}

/// The space two tick labels on one floor edge keep between them side by side, and above and below.
const LABEL_SPACE: [f64; 2] = [8.0, 2.0];

/// Whether no two of `labels` come closer than `LABEL_SPACE`.
fn clear_of_each_other(labels: &[&Rect]) -> bool {
    let [sx, sy] = LABEL_SPACE;
    labels.iter().enumerate().all(|(i, a)| {
        labels[i + 1..]
            .iter()
            .all(|b| !(a.x < b.right() + sx && b.x < a.right() + sx && a.y < b.bottom() + sy && b.y < a.bottom() + sy))
    })
}

/// Which of an edge's tick labels, each already placed beside its tick, there is room for: every
/// `k`th from the first, for the least `k` whose labels keep `LABEL_SPACE` apart. Placed boxes,
/// not the widest name, decide.
fn thin(labels: &[Rect]) -> usize {
    (1..labels.len().max(1))
        .find(|&k| clear_of_each_other(&labels.iter().step_by(k).collect::<Vec<_>>()))
        .unwrap_or(labels.len().max(1))
}

fn line(scene: &Scene, a: [f64; 3], b: [f64; 3], stroke: &Stroke, role: Role) -> Item {
    let (p, q) = (scene.at(a), scene.at(b));
    Item::Line {
        path: Path::polyline(&[[p.x, p.y], [q.x, q.y]]),
        stroke: stroke.clone(),
        role,
        series: None,
        obs: None,
    }
}

/// The floor corners that place the labels, as `[x, y]` in the cube: the one nearest the viewer
/// (the walls stand behind it) and the one furthest to the left, where the vertical axis stands.
/// Where two are equally near, the one on the right is the front, so the x and y labels leave the
/// left to the vertical axis; where two are equally far left, the one further away has the axis, so
/// its title stands over the box's back and not over the floor.
fn front_and_left(scene: &Scene) -> ([f64; 2], [f64; 2]) {
    const SAME: f64 = 1e-9;
    let corners = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]];
    let at = |c: [f64; 2]| scene.view.project([c[0], c[1], -0.5]);
    let mut front = corners[0];
    for c in corners {
        let (p, best) = (at(c), at(front));
        if p.depth > best.depth + SAME || (p.depth > best.depth - SAME && p.x > best.x) {
            front = c;
        }
    }
    let mut left = corners[0];
    for c in corners {
        let (p, best) = (at(c), at(left));
        if p.x < best.x - SAME || (p.x < best.x + SAME && p.depth < best.depth) {
            left = c;
        }
    }
    (front, left)
}

/// The two floor edges that carry the x and y labels: those that meet at the `front` corner.
fn floor_edges(front: [f64; 2]) -> [([f64; 3], [f64; 3]); 2] {
    let (fx, fy) = (front[0], front[1]);
    [([-0.5, fy, -0.5], [0.5, fy, -0.5]), ([fx, -0.5, -0.5], [fx, 0.5, -0.5])]
}

/// The axis titles and tick labels of the box seen as `scene` has it, and the tick marks that go
/// with the labels kept. With a `frame`, labels that would leave it are dropped. Without one, as
/// the fit measures the box, titles that stand in rows are left out: [`extent`] gives them their
/// room.
fn labels(
    ctx: &Ctx,
    scene: &Scene,
    axes: &[Axis3; 3],
    frame: Option<Rect>,
    front: [f64; 2],
    left: [f64; 2],
) -> (Vec<Item>, Placer) {
    let mut placer = Placer {
        frame,
        kept: Vec::new(),
        items: Vec::new(),
        dropped: Vec::new(),
    };
    // Titles beside their axes first, so a tick label gives way to them and not the reverse.
    if scene.titles == Titles::Beside {
        titles_beside(ctx, scene, axes, front, left, &mut placer);
    }
    let tick_ink = tick_labels(ctx, scene, axes, front, left, &mut placer);
    // Titles in rows last: they stand clear of the tick labels the box kept.
    if let (Titles::Rows { lines, sides }, Some(_)) = (scene.titles, frame) {
        titles_in_rows(ctx, scene, axes, front, left, lines, sides, &mut placer);
    }
    (tick_ink, placer)
}

/// The axis titles beside their axes ([`Titles::Beside`]).
fn titles_beside(ctx: &Ctx, scene: &Scene, axes: &[Axis3; 3], front: [f64; 2], left: [f64; 2], placer: &mut Placer) {
    let soft = ctx.style.ink_soft;
    let lh = ctx.line_height();
    // The vertical axis's title first: it stands over the axis, and the x and y titles give way to it.
    if !axes[2].title.is_empty() {
        let top = scene.at([left[0], left[1], 0.5]);
        let title = ctx.text_mid(
            &axes[2].title,
            top.x,
            top.y - lh * 1.3,
            Anchor::End,
            Face::Data,
            Role::AxisTitle,
            soft,
        );
        placer.put(title);
    }
    for (k, (a, b)) in floor_edges(front).into_iter().enumerate() {
        let axis = &axes[k];
        if axis.title.is_empty() {
            continue;
        }
        let n = outward(scene, a, b);
        let reach = axis
            .ticks
            .iter()
            .map(|(_, l)| {
                let w = ctx.style.figures.width(l, ctx.size());
                n[0].abs() * w + n[1].abs() * lh
            })
            .fold(0.0, f64::max);
        let mid = scene.at([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, -0.5]);
        let gap = TICK_GAP + reach + 4.0;
        let mut title = beside(
            ctx,
            &axis.title,
            [mid.x, mid.y],
            n,
            gap,
            Role::AxisTitle,
            Face::Data,
            soft,
        );
        if !placer.fits(&title.bounds) {
            // Where the edge is seen nearly end-on both titles stand in one place, and at a narrow
            // width a title can reach the frame's side: it slides along its edge, by its own
            // width, to where it fits.
            let along = [n[1], -n[0]];
            let width = title.bounds.w;
            for shift in [0.6, -0.6, 1.2, -1.2] {
                let at = [mid.x + along[0] * shift * width, mid.y + along[1] * shift * width];
                let moved = beside(ctx, &axis.title, at, n, gap, Role::AxisTitle, Face::Data, soft);
                if placer.fits(&moved.bounds) {
                    title = moved;
                    break;
                }
            }
        }
        placer.put(title);
    }
}

/// The centre line of the vertical axis's title where titles stand in rows: over the box, whose
/// top is at `top`, clear of the axis's highest tick label.
fn row_over(ctx: &Ctx, top: f64) -> f64 {
    top - ctx.line_height() * 1.3
}

/// The centre line of the first row of titles under a box that reaches down to `bottom` with its
/// tick labels.
fn row_under(ctx: &Ctx, bottom: f64) -> f64 {
    bottom + ROW_GAP + ctx.line_height() / 2.0
}

/// From one line of titles under the box to the next: a line and the clear space the placer asks
/// between two labels.
fn row_pitch(ctx: &Ctx) -> f64 {
    ctx.line_height() + 3.0
}

/// The axis titles in rows ([`Titles::Rows`]). The vertical axis's ends at its axis, or where the
/// frame's left side stops it. The x and y titles stand under the middles of their edges, as far
/// as the frame's sides let them; where the two would touch they stand side by side about the
/// point between them, or on a narrower frame the y title takes the line under the x title's.
#[allow(clippy::too_many_arguments)]
fn titles_in_rows(
    ctx: &Ctx,
    scene: &Scene,
    axes: &[Axis3; 3],
    front: [f64; 2],
    left: [f64; 2],
    lines: u8,
    sides: [f64; 2],
    placer: &mut Placer,
) {
    let soft = ctx.style.ink_soft;
    let cube = cube_bounds(scene);
    if !axes[2].title.is_empty() {
        let top = scene.at([left[0], left[1], 0.5]);
        let width = ctx.text_width(&axes[2].title);
        let end = top.x.max(sides[0] + width).min(sides[1]);
        let title = ctx.text_mid(
            &axes[2].title,
            end,
            row_over(ctx, cube.y),
            Anchor::End,
            Face::Data,
            Role::AxisTitle,
            soft,
        );
        placer.put(title);
    }
    // Each title's axis, the x of its middle and its width.
    let mut wanted: Vec<(usize, f64, f64)> = Vec::new();
    for (k, (a, b)) in floor_edges(front).into_iter().enumerate() {
        if axes[k].title.is_empty() {
            continue;
        }
        let mid = scene.at([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, -0.5]);
        let width = ctx.text_width(&axes[k].title);
        let middle = mid.x.max(sides[0] + width / 2.0).min(sides[1] - width / 2.0);
        wanted.push((k, middle, width));
    }
    let mut stacked = false;
    if let [first, second] = wanted.as_mut_slice() {
        let (near, far) = if first.1 <= second.1 {
            (first, second)
        } else {
            (second, first)
        };
        if near.1 + near.2 / 2.0 + ROW_BETWEEN > far.1 - far.2 / 2.0 {
            if lines > 1 {
                stacked = true;
            } else {
                let both = near.2 + ROW_BETWEEN + far.2;
                let start = ((near.1 + far.1 - both) / 2.0).max(sides[0]).min(sides[1] - both);
                near.1 = start + near.2 / 2.0;
                far.1 = start + near.2 + ROW_BETWEEN + far.2 / 2.0;
            }
        }
    }
    let bottom = placer.kept.iter().map(Rect::bottom).fold(cube.bottom(), f64::max);
    let line = row_under(ctx, bottom);
    for (k, middle, _) in wanted {
        let lower = if stacked && k == 1 { row_pitch(ctx) } else { 0.0 };
        let title = ctx.text_mid(
            &axes[k].title,
            middle,
            line + lower,
            Anchor::Middle,
            Face::Data,
            Role::AxisTitle,
            soft,
        );
        placer.put(title);
    }
}

/// The tick labels of the three axes that `placer` has room for, and the tick marks that go with
/// them.
fn tick_labels(
    ctx: &Ctx,
    scene: &Scene,
    axes: &[Axis3; 3],
    front: [f64; 2],
    left: [f64; 2],
    placer: &mut Placer,
) -> Vec<Item> {
    let edge = Stroke::solid(Style::rgba(ctx.style.ink_faint), 1.0);
    let ink = ctx.style.ink;
    let mut tick_ink: Vec<Item> = Vec::new();
    // Tick labels. Seen from high above, the vertical axis is short and the surface's corner meets
    // its foot, so its labels stand further out the higher the view.
    let z_axis = &axes[2];
    let z_gap = TICK_GAP + HIGH_VIEW_GAP * ((scene.view.elevation - 35.0) / 40.0).clamp(0.0, 1.0);
    for (t, label) in &z_axis.ticks {
        let p = scene.at([left[0], left[1], *t]);
        let text = ctx.text_mid(
            label,
            p.x - z_gap,
            p.y,
            Anchor::End,
            Face::Figures,
            Role::AxisLabel,
            ink,
        );
        if placer.put(text) {
            tick_ink.push(Item::Line {
                path: Path::polyline(&[[p.x - (z_gap - TICK_TO_LABEL).max(TICK_LEN), p.y], [p.x, p.y]]),
                stroke: edge.clone(),
                role: Role::Tick,
                series: None,
                obs: None,
            });
        }
    }
    for (k, (a, b)) in floor_edges(front).into_iter().enumerate() {
        let axis = &axes[k];
        let n = outward(scene, a, b);
        // `out` pushes every other name that much further from the edge.
        let place = |out: f64| -> Vec<([f64; 2], Text, f64)> {
            axis.ticks
                .iter()
                .enumerate()
                .map(|(i, (t, label))| {
                    let at = if k == 0 { [*t, a[1], -0.5] } else { [a[0], *t, -0.5] };
                    let p = scene.at(at);
                    let extra = if i % 2 == 1 { out } else { 0.0 };
                    let text = beside(
                        ctx,
                        label,
                        [p.x, p.y],
                        n,
                        TICK_GAP + extra,
                        Role::AxisLabel,
                        Face::Figures,
                        ink,
                    );
                    ([p.x, p.y], text, extra)
                })
                .collect()
        };
        let boxes = |placed: &[([f64; 2], Text, f64)]| placed.iter().map(|(_, t, _)| t.bounds).collect::<Vec<_>>();
        // Names too close to stand in one row stand in two when that keeps them all: every other
        // one pushed out from the edge, as little as clears its neighbours, on a longer tick.
        // Round numbers are only thinned: every other value still reads the scale.
        let mut placed = place(0.0);
        let mut every = thin(&boxes(&placed));
        if every > 1 && axis.names {
            let lh = ctx.line_height();
            if let Some(staggered) = STAGGER_STEPS
                .iter()
                .map(|step| place(step * lh + STAGGER_GAP))
                .find(|p| clear_of_each_other(&boxes(p).iter().collect::<Vec<_>>()))
            {
                (placed, every) = (staggered, 1);
            }
        }
        for (i, (p, text, extra)) in placed.into_iter().enumerate() {
            if !i.is_multiple_of(every) {
                continue;
            }
            if placer.put(text) {
                tick_ink.push(Item::Line {
                    path: Path::polyline(&[p, [p[0] + n[0] * (TICK_LEN + extra), p[1] + n[1] * (TICK_LEN + extra)]]),
                    stroke: edge.clone(),
                    role: Role::Tick,
                    series: None,
                    obs: None,
                });
            }
        }
    }
    tick_ink
}

/// Draw the box of `axes` (x, y, z): grid on the floor and the two back walls, the edges, tick
/// labels along the two front floor edges and the left vertical edge, and the axis titles. With a
/// `frame`, labels that would leave it are dropped.
pub(super) fn draw_box(ctx: &Ctx, scene: &Scene, axes: &[Axis3; 3], frame: Option<Rect>) -> Boxed {
    let edge = Stroke::solid(Style::rgba(ctx.style.ink_faint), 1.0);
    let grid = Stroke::solid(Style::rgba(ctx.style.rule_soft), GRID_WIDTH);
    let (front, left) = front_and_left(scene);
    // The walls stand behind the front corner.
    let (fx, fy) = (front[0], front[1]);
    let (bx, by) = (-fx, -fy);
    let inner = |t: f64| t.abs() < 0.5 - 1e-9;
    let mut items: Vec<Item> = Vec::new();
    for (t, _) in axes[0].ticks.iter().filter(|(t, _)| inner(*t)) {
        items.push(line(scene, [*t, -0.5, -0.5], [*t, 0.5, -0.5], &grid, Role::Grid));
        items.push(line(scene, [*t, by, -0.5], [*t, by, 0.5], &grid, Role::Grid));
    }
    for (t, _) in axes[1].ticks.iter().filter(|(t, _)| inner(*t)) {
        items.push(line(scene, [-0.5, *t, -0.5], [0.5, *t, -0.5], &grid, Role::Grid));
        items.push(line(scene, [bx, *t, -0.5], [bx, *t, 0.5], &grid, Role::Grid));
    }
    for (t, _) in axes[2].ticks.iter().filter(|(t, _)| inner(*t)) {
        items.push(line(scene, [bx, -0.5, *t], [bx, 0.5, *t], &grid, Role::Grid));
        items.push(line(scene, [-0.5, by, *t], [0.5, by, *t], &grid, Role::Grid));
    }
    let corners = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]];
    for (i, a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % 4];
        items.push(line(
            scene,
            [a[0], a[1], -0.5],
            [b[0], b[1], -0.5],
            &edge,
            Role::Baseline,
        ));
    }
    for (a, b) in [([bx, by], [fx, by]), ([bx, by], [bx, fy])] {
        items.push(line(
            scene,
            [a[0], a[1], -0.5],
            [a[0], a[1], 0.5],
            &edge,
            Role::Baseline,
        ));
        items.push(line(scene, [a[0], a[1], 0.5], [b[0], b[1], 0.5], &edge, Role::Baseline));
        items.push(line(
            scene,
            [b[0], b[1], -0.5],
            [b[0], b[1], 0.5],
            &edge,
            Role::Baseline,
        ));
    }
    // The vertical axis stands on the floor corner furthest to the left.
    items.push(line(
        scene,
        [left[0], left[1], -0.5],
        [left[0], left[1], 0.5],
        &edge,
        Role::Baseline,
    ));

    let (tick_ink, placer) = labels(ctx, scene, axes, frame, front, left);
    items.extend(tick_ink);
    items.extend(placer.items);
    Boxed {
        items,
        dropped: placer.dropped,
    }
}

/// The views the fit tries, so that one size holds at every angle: round the vertical axis at each
/// of [`FIT_ELEVATIONS`]. The labels jump where another floor corner becomes the front or the left
/// one, every 45 degrees, so each stretch between two jumps is tried just inside both its ends and
/// at two places between.
fn fit_views() -> Vec<View> {
    let mut views = Vec::new();
    for step in 0..8 {
        for inside in [0.25, 15.0, 30.0, 44.75] {
            for elevation in FIT_ELEVATIONS {
                views.push(View::new(f64::from(step) * 45.0 + inside, elevation));
            }
        }
    }
    views
}

/// Where the cube's eight corners reach on the page.
fn cube_bounds(scene: &Scene) -> Rect {
    let mut corners = Vec::with_capacity(8);
    for x in [-0.5, 0.5] {
        for y in [-0.5, 0.5] {
            for z in [-0.5, 0.5] {
                corners.push(scene.at([x, y, z]));
            }
        }
    }
    bounds_of(&corners)
}

/// Where the box seen from `view`, with its tick labels and titles, reaches when its edge is `s`
/// px and its centre is at the origin. Titles in rows take their lines over and under the box and
/// nothing at its sides, where the frame holds them.
fn extent(ctx: &Ctx, view: View, axes: &[Axis3; 3], s: f64, titles: Titles) -> Rect {
    let scene = Scene {
        view,
        s,
        c: [0.0, 0.0],
        titles,
    };
    let cube = cube_bounds(&scene);
    let mut all = cube;
    let (front, left) = front_and_left(&scene);
    let (ink, placer) = labels(ctx, &scene, axes, None, front, left);
    for b in ink.iter().chain(&placer.items).filter_map(Item::bounds) {
        all = all.union(&b);
    }
    if let Titles::Rows { lines, .. } = titles {
        let lh = ctx.line_height();
        let top = if axes[2].title.is_empty() {
            all.y
        } else {
            all.y.min(row_over(ctx, cube.y) - lh / 2.0)
        };
        let bottom = if axes[0].title.is_empty() && axes[1].title.is_empty() {
            all.bottom()
        } else {
            row_under(ctx, all.bottom()) + lh / 2.0 + row_pitch(ctx) * f64::from(lines - 1)
        };
        all = Rect::new(all.x, top, all.w, bottom - top);
    }
    all
}

/// The sizes the last fits settled on, each with what it was fitted to. A chart that turns is laid
/// out again at every frame with the same frame and axes, and its size does not depend on the angle,
/// so only the first layout searches: [`size_for`] returns the same for the same key, and this just
/// keeps its answers.
const FITTED_KEPT: usize = 32;

thread_local! {
    static FITTED: RefCell<Vec<(String, (f64, Titles))>> = const { RefCell::new(Vec::new()) };
}

/// Everything the size of a box depends on, as text: the frame and padding, the text size, how wide
/// each face sets a sample line, and the axes with their ticks and titles.
fn fit_key(ctx: &Ctx, axes: &[Axis3; 3], frame: Rect, pad: f64) -> String {
    const SAMPLE: &str = "Wi0123456789 (mm/kg/ha)";
    let size = ctx.size();
    format!(
        "{frame:?} {pad:?} {size:?} {:?} {:?} {:?} {axes:?}",
        ctx.line_height(),
        ctx.style.font.width(SAMPLE, size),
        ctx.style.figures.width(SAMPLE, size),
    )
}

/// The largest edge from [`MIN_SCALE`] to `ceiling` px that `used` gives at most 1, the share of
/// the frame a box of that edge takes with its labels.
fn largest_fit(used: impl Fn(f64) -> f64, ceiling: f64) -> f64 {
    let top_use = used(ceiling);
    if top_use <= 1.0 {
        return ceiling;
    }
    let low_use = used(MIN_SCALE);
    if low_use > 1.0 {
        // Nothing fits: the labels that leave the frame are dropped.
        return MIN_SCALE;
    }
    // The use grows with the size almost in a line, so a few steps between the smallest size and
    // the ceiling find the largest size that fits.
    let (mut fits, mut over) = ((MIN_SCALE, low_use), (ceiling, top_use));
    for _ in 0..6 {
        let s = fits.0 + (1.0 - fits.1) / (over.1 - fits.1) * (over.0 - fits.0);
        let r = used(s);
        if r <= 1.0 {
            fits = (s, r);
            if r > 0.985 {
                break;
            }
        } else {
            over = (s, r);
        }
    }
    // Where the labels take most of the frame the use bends, and every one of those steps can
    // land just over: the rest is halved, so a box that fits is never left at its smallest.
    if fits.0 <= MIN_SCALE {
        for _ in 0..8 {
            let s = (fits.0 + over.0) / 2.0;
            let r = used(s);
            if r <= 1.0 {
                fits = (s, r);
            } else {
                over = (s, r);
            }
        }
    }
    fits.0
}

/// The largest edge, in pixels, at which every angle the fit tries fits `frame` with its labels and
/// `pad` px round them, with a little to spare for the angles between, and where the titles stand
/// at that size. The box alone, without its labels, is the ceiling; the labels' room comes off it.
/// Titles beside their axes cost their whole width at the angles that turn them to the box's
/// sides, which on a phone's column leaves the box a fraction of the frame: there the titles stand
/// in rows ([`Titles::Rows`]).
fn size_for(ctx: &Ctx, axes: &[Axis3; 3], frame: Rect, pad: f64) -> (f64, Titles) {
    let views = fit_views();
    let ceiling = ((frame.w - 2.0 * pad) / (2.0 * HALF_ACROSS))
        .min((frame.h - 2.0 * pad) / (2.0 * HALF_HIGH))
        .max(MIN_SCALE);
    let largest = |titles: Titles| {
        // How much of the frame the worst of the views takes at edge `s`; at most 1 fits.
        let used = |s: f64| {
            views
                .iter()
                .map(|v| {
                    let r = extent(ctx, *v, axes, s, titles).inflate(pad);
                    (r.w / frame.w.max(1e-9)).max(r.h / frame.h.max(1e-9))
                })
                .fold(0.0, f64::max)
        };
        (largest_fit(used, ceiling) * FIT_MARGIN).max(MIN_SCALE)
    };
    let beside = largest(Titles::Beside);
    // The largest box there is would not be that much larger: the titles stay beside their axes.
    if beside * ROWS_GAIN > ceiling * FIT_MARGIN {
        return (beside, Titles::Beside);
    }
    let pair = ctx.text_width(&axes[0].title) + ROW_BETWEEN + ctx.text_width(&axes[1].title);
    let rows = Titles::Rows {
        lines: if pair <= frame.w { 1 } else { 2 },
        sides: [frame.x, frame.right()],
    };
    let in_rows = largest(rows);
    if in_rows >= beside * ROWS_GAIN {
        (in_rows, rows)
    } else {
        (beside, Titles::Beside)
    }
}

/// The scene that shows the box with its labels, with `pad` px round them, in `frame` at every
/// angle a reader can turn it to. The box has one size whatever the view, so turning does not make
/// it grow or shrink: the largest size at which every angle the fit tries fits the frame, each
/// centred in it, so the box moves a little as its labels move from side to side and never leaves.
pub(super) fn fit(ctx: &Ctx, view: View, axes: &[Axis3; 3], frame: Rect, pad: f64) -> Scene {
    let key = fit_key(ctx, axes, frame, pad);
    let known = FITTED.with(|kept| kept.borrow().iter().find(|(k, _)| *k == key).map(|(_, fit)| *fit));
    let (s, titles) = known.unwrap_or_else(|| {
        let fitted = size_for(ctx, axes, frame, pad);
        FITTED.with(|kept| {
            let mut kept = kept.borrow_mut();
            if kept.len() >= FITTED_KEPT {
                kept.remove(0);
            }
            kept.push((key, fitted));
        });
        fitted
    });
    let r = extent(ctx, view, axes, s, titles).inflate(pad);
    let (centre, mid) = (frame.center(), r.center());
    Scene {
        view,
        s,
        c: [centre[0] - mid[0], centre[1] - mid[1]],
        titles,
    }
}

/// `base` darkened towards the ink by `amount` (0 to 1).
pub(super) fn darker(ctx: &Ctx, base: Oklch, amount: f64) -> Oklch {
    color::mix(base, ctx.style.ink, amount)
}

/// `base` lightened towards the surface by `amount` (0 to 1).
pub(super) fn lighter(ctx: &Ctx, base: Oklch, amount: f64) -> Oklch {
    color::mix(base, ctx.style.surface, amount)
}

/// The colour of position `t` (0 to 1) along the style's ramp, from just after its start so the
/// lowest value is still visible on the surface.
pub(super) fn ramp_at(ctx: &Ctx, t: f64) -> Oklch {
    color::ramp(&ctx.style.ramp, 0.2 + 0.8 * t.clamp(0.0, 1.0))
}

/// A filled polygon through page points.
pub(super) fn polygon(points: &[Pt], fill: Fill, series: Option<usize>, obs: Option<usize>) -> Item {
    let mut path = Path::new();
    for (i, p) in points.iter().enumerate() {
        if i == 0 {
            path.move_to([p.x, p.y]);
        } else {
            path.line_to([p.x, p.y]);
        }
    }
    path.close();
    Item::Area {
        path,
        fill,
        role: Role::Mark,
        series,
        obs,
    }
}

/// The bounding box of page points.
pub(super) fn bounds_of(points: &[Pt]) -> Rect {
    let (mut x0, mut x1, mut y0, mut y1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for p in points {
        x0 = x0.min(p.x);
        x1 = x1.max(p.x);
        y0 = y0.min(p.y);
        y1 = y1.max(p.y);
    }
    Rect::new(x0, y0, x1 - x0, y1 - y0)
}

/// A page point inside the polygon of `points`: their mean, or when a twisted quad puts the mean
/// outside, the mean of the first three corners or of the last three, whichever lies inside.
pub(super) fn centroid(points: &[Pt]) -> [f64; 2] {
    let mean = |ps: &[Pt]| {
        let n = ps.len().max(1) as f64;
        [
            ps.iter().map(|p| p.x).sum::<f64>() / n,
            ps.iter().map(|p| p.y).sum::<f64>() / n,
        ]
    };
    let inside = |at: [f64; 2]| {
        let mut odd = false;
        let mut j = points.len().wrapping_sub(1);
        for i in 0..points.len() {
            let (a, b) = (&points[i], &points[j]);
            if (a.y > at[1]) != (b.y > at[1]) && at[0] < (b.x - a.x) * (at[1] - a.y) / (b.y - a.y) + a.x {
                odd = !odd;
            }
            j = i;
        }
        odd
    };
    let all = mean(points);
    if points.len() < 4 || inside(all) {
        return all;
    }
    [mean(&points[..3]), mean(&points[1..])]
        .into_iter()
        .find(|&at| inside(at))
        .unwrap_or(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_higher_point_is_higher_on_the_page_and_a_nearer_one_is_nearer() {
        let v = View::new(0.0, 30.0);
        assert!(v.project([0.0, 0.0, 0.5]).y < v.project([0.0, 0.0, -0.5]).y);
        assert!(v.project([0.0, -0.5, 0.0]).depth > v.project([0.0, 0.5, 0.0]).depth);
        assert!(v.project([0.0, 0.5, 0.0]).y < v.project([0.0, -0.5, 0.0]).y);
    }

    #[test]
    fn the_azimuth_turns_the_cube_and_the_elevation_stays_inside_its_limits() {
        let side = View::new(90.0, 0.0);
        let p = side.project([0.5, 0.0, 0.0]);
        assert!(p.x.abs() < 1e-9, "the x axis points at the viewer");
        assert!(View::new(0.0, 200.0).project([0.0, 0.0, 1.0]).y < 0.0);
    }

    #[test]
    fn the_viewer_sees_the_faces_whose_normals_point_at_it() {
        let v = View::new(0.0, 30.0).toward_viewer();
        assert!(v[1] < 0.0 && v[2] > 0.0);
    }

    #[test]
    fn dragging_right_brings_the_near_side_right_and_dragging_down_brings_the_top_down() {
        let start = [35.0, 28.0];
        let from = View::new(start[0], start[1]);
        // A point on the floor's middle, towards the viewer, and the middle of the top.
        let toward = from.toward_viewer();
        let near = [toward[0] * 0.5, toward[1] * 0.5, 0.0];
        let top = [0.0, 0.0, 0.5];
        let right = turn_by_pixels(start, [30.0, 0.0]);
        let after = View::new(right[0], right[1]);
        assert!(
            after.project(near).x > from.project(near).x + 1e-6,
            "the near side follows the pointer right"
        );
        let left = turn_by_pixels(start, [-30.0, 0.0]);
        let after = View::new(left[0], left[1]);
        assert!(after.project(near).x < from.project(near).x - 1e-6, "and left");
        let down = turn_by_pixels(start, [0.0, 30.0]);
        let after = View::new(down[0], down[1]);
        assert!(
            after.project(top).y > from.project(top).y + 1e-6,
            "the top follows the pointer down"
        );
        let up = turn_by_pixels(start, [0.0, -30.0]);
        let after = View::new(up[0], up[1]);
        assert!(after.project(top).y < from.project(top).y - 1e-6, "and up");
    }

    #[test]
    fn a_view_is_wrapped_and_held_in_range_and_a_non_number_falls_back_to_the_defaults() {
        assert_eq!(clamp_view([725.0, 200.0]), [5.0, MAX_ELEVATION]);
        assert_eq!(clamp_view([-10.0, -3.0]), [350.0, MIN_ELEVATION]);
        assert_eq!(
            clamp_view([f64::NAN, f64::INFINITY]),
            [DEFAULT_AZIMUTH, DEFAULT_ELEVATION]
        );
        let held = turn_by_degrees([10.0, 84.0], [0.0, 30.0]);
        assert_eq!(held, [10.0, MAX_ELEVATION]);
        // Turning is a projection of the same cube at another angle: lengths along the vertical
        // axis keep their page length, whatever the azimuth.
        for a in [0.0, 77.0, 190.0] {
            let v = View::new(a, 40.0);
            let (p, q) = (v.project([0.1, 0.2, -0.5]), v.project([0.1, 0.2, 0.5]));
            assert!(((q.y - p.y).abs() - 40.0_f64.to_radians().cos()).abs() < 1e-9);
        }
    }

    #[test]
    fn a_glide_between_views_goes_the_short_way_round() {
        let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9;
        assert!(near(between_views([350.0, 20.0], [10.0, 40.0], 0.5), [0.0, 30.0]));
        assert!(near(between_views([10.0, 40.0], [350.0, 20.0], 0.5), [0.0, 30.0]));
        assert!(near(between_views([35.0, 28.0], [215.0, 60.0], 0.0), [35.0, 28.0]));
        let end = between_views([300.0, 80.0], [35.0, 28.0], 1.0);
        assert!(near(end, [35.0, 28.0]), "{end:?}");
        assert!(near(between_views([300.0, 80.0], [35.0, 28.0], f64::NAN), [35.0, 28.0]));
    }

    #[test]
    fn thinning_keeps_every_label_that_has_room() {
        // Four labels 100 px apart in a row have room; ten 20 px apart, each 60 wide, do not.
        let row = |n: usize, pitch: f64, w: f64| {
            (0..n)
                .map(|i| Rect::new(i as f64 * pitch, 0.0, w, 14.0))
                .collect::<Vec<_>>()
        };
        assert_eq!(thin(&row(4, 100.0, 20.0)), 1);
        assert_eq!(thin(&row(10, 20.0, 60.0)), 4);
    }
}
