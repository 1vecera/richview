//! Glides between two states of a chart (FEA-BR-02, FEA-CH-52). Marks keep their identity and
//! move between real positions: a point or bar is the same mark in both states when it has the
//! same series and the same place among that series' marks of its kind. A mark without a partner
//! fades out or in. Lines and areas with the same shape morph point by point; a line that gains
//! observations, as playback reveals a series, grows to its new end. A label with the same words
//! in both states, such as a country's name in every frame of a playback, travels with its mark
//! at full strength; the others belong to one state only, so a label leaving fades as the marks
//! set off and one arriving appears as they land, and no label ever shows a value between the two.
//! While playback runs on, the arriving labels wait ([`WAIT`]): a value that changes with every
//! frame would otherwise blink once a frame, so it appears when playback stops, and a name that
//! stays fades in over the frame after its first. The outline of a highlighted mark (FEA-CH-53)
//! is part of its mark: it travels, grows and fades with it, so the mark looks the same on its way
//! as at rest. Any other shape of a note stays where both states draw it alike and arrives with
//! the labels otherwise.
//! The axes' chrome (tick labels, gridlines, ticks, baselines and axis titles) cross-fades from
//! the old state's to the new one's while the marks travel, except what both states draw alike,
//! which stays; the plot itself stands still, since a chart with controls keeps the room its widest
//! state needs (`Controls::room`).

use richview_chart::geometry::{Cmd, Face, Geometry, Item, Path, Rect, Rgba, Role};
use std::collections::HashMap;

fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

fn mix2(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    [mix(a[0], b[0], t), mix(a[1], b[1], t)]
}

/// `a` as it turns into `b` a fraction `t` of the way.
fn mix_color(a: Rgba, b: Rgba, t: f64) -> Rgba {
    Rgba(std::array::from_fn(|k| {
        mix(f64::from(a.0[k]), f64::from(b.0[k]), t) as f32
    }))
}

fn faded(c: Rgba, k: f64) -> Rgba {
    let [r, g, b, a] = c.0;
    Rgba([r, g, b, a * k as f32])
}

/// `item` with every colour's alpha scaled by `k`.
pub fn fade(item: &Item, k: f64) -> Item {
    let mut item = item.clone();
    match &mut item {
        Item::Rect { fill, stroke, .. } => {
            fill.color = faded(fill.color, k);
            if let Some(s) = stroke {
                s.color = faded(s.color, k);
            }
        }
        Item::Line { stroke, .. } => stroke.color = faded(stroke.color, k),
        Item::Area { fill, .. } => fill.color = faded(fill.color, k),
        Item::Point { fill, stroke, .. } => {
            if let Some(f) = fill {
                f.color = faded(f.color, k);
            }
            if let Some(s) = stroke {
                s.color = faded(s.color, k);
            }
        }
        Item::Text(t) => t.color = faded(t.color, k),
    }
    item
}

/// Whether an item is drawn by the data and moves with it: a mark, or the band that fills the
/// space between two of them.
fn is_mark(item: &Item) -> bool {
    matches!(item.role(), Role::Mark | Role::Band)
}

/// Which mark this is across states: its kind, series and place among that series' marks.
fn keys(items: &[Item]) -> Vec<Option<(u8, Option<usize>, usize)>> {
    let mut seen: HashMap<(u8, Option<usize>), usize> = HashMap::new();
    items
        .iter()
        .map(|item| {
            if !is_mark(item) {
                return None;
            }
            let kind = match item {
                Item::Rect { .. } => 0,
                Item::Point { .. } => 1,
                Item::Line { .. } => 2,
                Item::Area { .. } => 3,
                Item::Text(_) => return None,
            };
            let n = seen.entry((kind, item.series())).or_default();
            *n += 1;
            Some((kind, item.series(), *n - 1))
        })
        .collect()
}

/// A curve with the point it starts from.
type Curve = ([f64; 2], [f64; 2], [f64; 2], [f64; 2]);

/// One curve cut `t` of the way along: the same curve drawn as two.
fn split((p0, c1, c2, p3): Curve, t: f64) -> [Curve; 2] {
    let at = |a: [f64; 2], b: [f64; 2]| mix2(a, b, t);
    let (p01, p12, p23) = (at(p0, c1), at(c1, c2), at(c2, p3));
    let (p012, p123) = (at(p01, p12), at(p12, p23));
    let cut = at(p012, p123);
    [(p0, p01, p012, cut), (cut, p123, p23, p3)]
}

/// How long a curve is, as the length of its control polygon: near enough for an arc.
fn reach((p0, c1, c2, p3): Curve) -> f64 {
    let step = |a: [f64; 2], b: [f64; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
    step(p0, c1) + step(c1, c2) + step(c2, p3)
}

/// How near two cuts of a run are to be one, as fractions of its length: only a rounding apart.
const SAME_CUT: f64 = 1e-9;

/// The fractions of a run's length at which each of its curves ends, the last at 1.
fn ends(run: &[Curve]) -> Vec<f64> {
    let total: f64 = run.iter().map(|c| reach(*c)).sum();
    let mut so_far = 0.0;
    run.iter()
        .map(|c| {
            so_far += reach(*c);
            so_far / total
        })
        .collect()
}

/// `run` with its curves cut where `fractions` of its length fall inside them.
fn cut_at(run: &[Curve], fractions: &[f64]) -> Vec<Curve> {
    let (mut out, mut from) = (Vec::new(), 0.0);
    for (curve, to) in run.iter().zip(ends(run)) {
        let (mut rest, mut lo) = (*curve, from);
        for &f in fractions
            .iter()
            .filter(|f| **f > from + SAME_CUT && **f < to - SAME_CUT)
        {
            let [head, tail] = split(rest, (f - lo) / (to - lo));
            out.push(head);
            (rest, lo) = (tail, f);
        }
        out.push(rest);
        from = to;
    }
    out
}

/// A path as its straight commands and its runs of curves: `Err` for a command that is not a
/// curve, `Ok` for the curves of a run.
fn runs(path: &Path) -> Vec<Result<Cmd, Vec<Curve>>> {
    let mut out: Vec<Result<Cmd, Vec<Curve>>> = Vec::new();
    let (mut at, mut start) = ([0.0; 2], [0.0; 2]);
    for cmd in &path.cmds {
        match cmd {
            Cmd::C { c1, c2, p } => {
                let curve = (at, *c1, *c2, *p);
                match out.last_mut() {
                    Some(Err(run)) => run.push(curve),
                    _ => out.push(Err(vec![curve])),
                }
                at = *p;
            }
            other => {
                match other {
                    Cmd::M { p } => (at, start) = (*p, *p),
                    Cmd::L { p } => at = *p,
                    _ => at = start,
                }
                out.push(Ok(*other));
            }
        }
    }
    out
}

/// `a` and `b` with each run of curves cut where either has a join, as a fraction of its length,
/// until both have the same curves in it, when they have the same commands but for that: a slice of
/// a pie that spans another quarter turn has another curve in its arc, and no more than that. A
/// curve of one then pairs with the stretch of the other's arc that lies as far along it, so
/// the arcs turn into each other instead of bulging.
fn matched(a: &Path, b: &Path) -> Option<(Path, Path)> {
    let (mut ra, mut rb) = (runs(a), runs(b));
    if ra.len() != rb.len() {
        return None;
    }
    for (x, y) in ra.iter_mut().zip(rb.iter_mut()) {
        match (x, y) {
            (Ok(x), Ok(y)) if std::mem::discriminant(&*x) == std::mem::discriminant(&*y) => {}
            (Err(x), Err(y)) => {
                if x.iter().chain(&*y).any(|c| reach(*c) <= 0.0) {
                    return None;
                }
                let mut at: Vec<f64> = ends(x).into_iter().chain(ends(y)).collect();
                at.sort_by(f64::total_cmp);
                at.dedup_by(|a, b| (*a - *b).abs() < SAME_CUT);
                (*x, *y) = (cut_at(x, &at), cut_at(y, &at));
                if x.len() != y.len() {
                    return None;
                }
            }
            _ => return None,
        }
    }
    let path = |runs: Vec<Result<Cmd, Vec<Curve>>>| Path {
        cmds: runs
            .into_iter()
            .flat_map(|run| match run {
                Ok(cmd) => vec![cmd],
                Err(curves) => curves
                    .into_iter()
                    .map(|(_, c1, c2, p)| Cmd::C { c1, c2, p })
                    .collect(),
            })
            .collect(),
    };
    Some((path(ra), path(rb)))
}

/// The same path with every point moved toward `b`'s, when both have the same commands. With
/// `cut`, so are two paths that differ only in how many curves their arcs have: the curves of the
/// one with fewer are cut until the two match.
fn morph(a: &Path, b: &Path, t: f64, cut: bool) -> Option<Path> {
    if a.cmds.len() != b.cmds.len() {
        if !cut {
            return None;
        }
        let (a, b) = matched(a, b)?;
        return morph(&a, &b, t, false);
    }
    let cmds = a
        .cmds
        .iter()
        .zip(&b.cmds)
        .map(|(x, y)| match (x, y) {
            (Cmd::M { p: p0 }, Cmd::M { p }) => Some(Cmd::M {
                p: mix2(*p0, *p, t),
            }),
            (Cmd::L { p: p0 }, Cmd::L { p }) => Some(Cmd::L {
                p: mix2(*p0, *p, t),
            }),
            (
                Cmd::C {
                    c1: a1,
                    c2: a2,
                    p: p0,
                },
                Cmd::C { c1, c2, p },
            ) => Some(Cmd::C {
                c1: mix2(*a1, *c1, t),
                c2: mix2(*a2, *c2, t),
                p: mix2(*p0, *p, t),
            }),
            (Cmd::Z, Cmd::Z) => Some(Cmd::Z),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Path { cmds })
}

/// Which mark an item is across states (`keys`).
type Key = (u8, Option<usize>, usize);

/// How far past its mark's box the outline of a bar may reach: the paper line's reach, and a bit.
const OUTLINE_REACH: f64 = 4.0;

/// Whether `outline` lies round `mark`: it holds the box to within a pixel, as a bar's ink line
/// does that leaves the baseline edge on the baseline, and reaches no more than the outline's
/// own width past it.
fn holds(outline: &Rect, mark: &Rect) -> bool {
    let (left, top) = (mark.x - outline.x, mark.y - outline.y);
    let (right, bottom) = (
        outline.right() - mark.right(),
        outline.bottom() - mark.bottom(),
    );
    [left, top, right, bottom]
        .iter()
        .all(|reach| (-1.0..=OUTLINE_REACH).contains(reach))
}

/// Whether `shape` is drawn along `mark`: a line on the mark's own path, a ring round its centre,
/// a box round its box, or the paper line that follows a bar's top and sides, as the lines of a
/// highlighted mark's outline are.
fn traces(shape: &Item, mark: &Item) -> bool {
    match (shape, mark) {
        (Item::Line { path, .. }, Item::Line { path: of, .. }) => path == of,
        (Item::Line { .. }, Item::Rect { rect: of, .. }) => {
            shape.bounds().is_some_and(|b| holds(&b, of))
        }
        (
            Item::Point { center, shape, .. },
            Item::Point {
                center: of,
                shape: same,
                ..
            },
        ) => center == of && shape == same,
        (Item::Rect { rect, .. }, Item::Rect { rect: of, .. }) => holds(rect, of),
        _ => false,
    }
}

/// Where a line starts or a point sits, exactly: what an outline shares with its mark.
fn anchor(item: &Item) -> Option<(u8, [u64; 2])> {
    match item {
        Item::Point { center, .. } => Some((1, center.map(f64::to_bits))),
        Item::Line { path, .. } => match path.cmds.first() {
            Some(Cmd::M { p }) => Some((2, p.map(f64::to_bits))),
            _ => None,
        },
        _ => None,
    }
}

/// For each item, the mark it outlines and its place among that mark's outlines: `None` for
/// everything but a note's shape drawn along a mark (`traces`). `keys` are the items' own.
fn outlines(items: &[Item], keys: &[Option<Key>]) -> Vec<Option<(Key, usize)>> {
    let shape = |item: &Item| item.role() == Role::Annotation && !matches!(item, Item::Text(_));
    if !items.iter().any(shape) {
        return vec![None; items.len()];
    }
    let mut anchored: HashMap<(u8, [u64; 2]), Vec<usize>> = HashMap::new();
    let mut boxes = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if keys[i].is_none() {
            continue;
        }
        if let Some(at) = anchor(item) {
            anchored.entry(at).or_default().push(i);
        } else if matches!(item, Item::Rect { .. }) {
            boxes.push(i);
        }
    }
    let mut seen: HashMap<Key, usize> = HashMap::new();
    items
        .iter()
        .map(|item| {
            if !shape(item) {
                return None;
            }
            // A line that starts where no mark's line does may still follow a bar.
            let candidates = match anchor(item).and_then(|at| anchored.get(&at)) {
                Some(marks) => marks.as_slice(),
                None => &boxes,
            };
            let key = candidates
                .iter()
                .find(|&&i| traces(item, &items[i]))
                .and_then(|&i| keys[i])?;
            let n = seen.entry(key).or_default();
            *n += 1;
            Some((key, *n - 1))
        })
        .collect()
}

/// The part of `path` left of `edge`, as polylines: how far a line that gained observations has
/// grown. The plot's clip reveals the marks, but holds neither an outline drawn over them nor a
/// round cap, so a growing line and its outline are cut alike and stay one mark, also in the
/// frame a later glide sets off from.
fn cut(path: &Path, edge: f64) -> Path {
    let mut out = Path::new();
    for line in path.flatten(0.05) {
        let mut drawing = false;
        for pair in line.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            let (p_in, q_in) = (p[0] <= edge, q[0] <= edge);
            if !p_in && !q_in {
                drawing = false;
                continue;
            }
            // Only a pair that crosses the edge is cut, so its ends differ in x.
            let crossing = || [edge, mix(p[1], q[1], (edge - p[0]) / (q[0] - p[0]))];
            if !drawing {
                out.move_to(if p_in { p } else { crossing() });
            }
            out.line_to(if q_in { q } else { crossing() });
            drawing = q_in;
        }
    }
    out
}

fn right_end(items: &[Item]) -> Option<f64> {
    items
        .iter()
        .filter(|i| i.role() == Role::Mark && matches!(i, Item::Line { .. } | Item::Area { .. }))
        .filter_map(|i| i.bounds())
        .map(|r| r.right())
        .reduce(f64::max)
}

/// Whether an item is text that names or values a mark, as opposed to the chart's chrome.
fn is_label(item: &Item) -> bool {
    matches!(item, Item::Text(_)) && matches!(item.role(), Role::Label | Role::Annotation)
}

/// Whether an item is the axes' chrome, which a new scale redraws: tick labels, gridlines, ticks,
/// baselines and axis titles.
fn is_chrome(item: &Item) -> bool {
    matches!(
        item.role(),
        Role::AxisLabel | Role::AxisTitle | Role::Grid | Role::Tick | Role::Baseline
    )
}

/// Whether two chrome items draw alike: the same words in the same place, or the same line.
fn same_chrome(a: &Item, b: &Item) -> bool {
    match (a, b) {
        (Item::Text(a), Item::Text(b)) => {
            a.text == b.text
                && a.role == b.role
                && (a.x - b.x).abs() < 0.01
                && (a.y - b.y).abs() < 0.01
        }
        (
            Item::Line {
                path: pa,
                stroke: sa,
                role: ra,
                ..
            },
            Item::Line {
                path: pb,
                stroke: sb,
                role: rb,
                ..
            },
        ) => ra == rb && sa == sb && pa == pb,
        (
            Item::Rect {
                rect: a, role: ra, ..
            },
            Item::Rect {
                rect: b, role: rb, ..
            },
        ) => ra == rb && a == b,
        _ => false,
    }
}

/// Whether a label has a number the data decides in it, a value and not a name: one set in the
/// figures face, or one with a digit in it, as a pie's `Enterprise 20%` has in the data face. A
/// name with a digit, such as `Q1`, counts too: it waits with the values, where a value let in
/// as a name would show for one glide and go.
fn is_value(item: &Item) -> bool {
    matches!(item, Item::Text(t) if t.face == Face::Figures || t.text.chars().any(|c| c.is_ascii_digit()))
}

/// For each label of `new`, the label of `old` with the same words and role, paired in order
/// of appearance: the same name in two states. With `values` a number pairs too, as one
/// unchanged by a switch stays where it is; while playback runs it does not, for a value that
/// repeats in two frames and not in the others would show for one glide and then go.
fn same_labels(old: &[Item], new: &[Item], values: bool) -> Vec<Option<usize>> {
    let mut by_words: HashMap<(&str, bool), Vec<usize>> = HashMap::new();
    for (i, item) in old.iter().enumerate().rev() {
        if let Item::Text(t) = item
            && is_label(item)
            && (values || !is_value(item))
        {
            by_words
                .entry((t.text.as_str(), t.role == Role::Label))
                .or_default()
                .push(i);
        }
    }
    new.iter()
        .map(|item| match item {
            Item::Text(t) if is_label(item) && (values || !is_value(item)) => by_words
                .get_mut(&(t.text.as_str(), t.role == Role::Label))
                .and_then(Vec::pop),
            _ => None,
        })
        .collect()
}

/// The fraction of a glide from which the labels of the new state only fade in: its last fifth.
pub const ARRIVE: f64 = 0.8;

/// The labels of the new state only do not arrive in this glide: playback runs on into the next
/// frame, where a value that came in now would leave again at once.
pub const WAIT: f64 = 1.0;

/// `b` as it appears a fraction `t` of the way from `a`: matched marks and the labels they share
/// in between, unmatched ones fading. At `t = 1` this is `b`.
pub fn between(a: &Geometry, b: &Geometry, t: f64) -> Geometry {
    glide(a, b, t, ARRIVE, false)
}

/// [`between`], with the labels of `b` only fading in from the fraction `arrive` of the glide to
/// its end. From [`WAIT`] on they stay out, at `t = 1` too: that frame is `b` without them, and
/// the next glide sets off from it.
pub fn between_arriving(a: &Geometry, b: &Geometry, t: f64, arrive: f64) -> Geometry {
    glide(a, b, t, arrive, true)
}

/// A glide between two states; `playing` when it is one frame of a playback.
fn glide(a: &Geometry, b: &Geometry, t: f64, arrive: f64, playing: bool) -> Geometry {
    let t = t.clamp(0.0, 1.0);
    let mut out = b.clone();
    if t >= 1.0 && arrive < WAIT {
        return out;
    }
    // A label of one state only arrives with the marks, or leaves as they set off.
    let late = if arrive < WAIT {
        ((t - arrive) / (1.0 - arrive)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let early = (1.0 - t / 0.2).clamp(0.0, 1.0);
    // The axes' chrome cross-fades over the middle quarter of the glide (about 150 ms of a
    // 600 ms switch, docs/MOTION.md), while the marks are on their way.
    let swap = ((t - 0.375) / 0.25).clamp(0.0, 1.0);
    for (k, panel) in out.panels.iter_mut().enumerate() {
        let Some(before) = a.panels.get(k) else {
            continue;
        };
        let old = keys(&before.items);
        let new = keys(&panel.items);
        let named = same_labels(&before.items, &panel.items, !playing);
        let mut kept = vec![false; before.items.len()];
        let partner: HashMap<_, usize> = old
            .iter()
            .enumerate()
            .filter_map(|(i, key)| key.map(|key| (key, i)))
            .collect();
        // An outline belongs to its mark: it has the partner its mark has.
        let old_outlines = outlines(&before.items, &old);
        let new_outlines = outlines(&panel.items, &new);
        let outline_partner: HashMap<_, usize> = old_outlines
            .iter()
            .enumerate()
            .filter_map(|(i, own)| own.map(|own| (own, i)))
            .collect();
        // The lines that gained observations and their outlines, as places in `items`.
        let mut revealed = Vec::new();
        let mut matched = vec![false; before.items.len()];
        // The old state's chrome that the new state draws alike stays; the rest fades out.
        let mut chrome_kept = vec![false; before.items.len()];
        let mut grows = false;
        let cartesian = panel.x.is_some();
        let mut items = Vec::with_capacity(panel.items.len());
        for (((item, key), same), outline) in
            panel.items.iter().zip(&new).zip(&named).zip(&new_outlines)
        {
            if let (Item::Text(text), Some(i)) = (item, *same)
                && let Item::Text(was) = &before.items[i]
            {
                kept[i] = true;
                let (dx, dy) = (
                    mix(was.x, text.x, t) - text.x,
                    mix(was.y, text.y, t) - text.y,
                );
                let mut moved = text.clone();
                moved.x += dx;
                moved.y += dy;
                moved.bounds.x += dx;
                moved.bounds.y += dy;
                // A name that waited through the glide before this one (`WAIT`) comes in with
                // this one; any other keeps the strength both states give it.
                moved.color.0[3] = mix(was.color.0[3].into(), text.color.0[3].into(), t) as f32;
                items.push(Item::Text(moved));
                continue;
            }
            let from = match outline {
                Some(own) => outline_partner.get(own).copied(),
                None => key.and_then(|key| partner.get(&key).copied()),
            };
            if let Some(i) = from {
                matched[i] = true;
            }
            let next = match (item, from.map(|i| &before.items[i])) {
                (
                    Item::Point { center, radius, .. },
                    Some(Item::Point {
                        center: c0,
                        radius: r0,
                        ..
                    }),
                ) => {
                    let mut moved = item.clone();
                    if let (
                        Item::Point {
                            center: c,
                            radius: r,
                            fill,
                            ..
                        },
                        Some(Item::Point { fill: was, .. }),
                    ) = (&mut moved, from.map(|i| &before.items[i]))
                    {
                        *c = mix2(*c0, *center, t);
                        *r = mix(*r0, *radius, t);
                        if let (Some(fill), Some(was)) = (fill, was) {
                            fill.color = mix_color(was.color, fill.color, t);
                        }
                    }
                    moved
                }
                (Item::Rect { rect, .. }, Some(Item::Rect { rect: r0, .. })) => {
                    let mut moved = item.clone();
                    if let (Item::Rect { rect: r, fill, .. }, Some(Item::Rect { fill: was, .. })) =
                        (&mut moved, from.map(|i| &before.items[i]))
                    {
                        *r = Rect::new(
                            mix(r0.x, rect.x, t),
                            mix(r0.y, rect.y, t),
                            mix(r0.w, rect.w, t),
                            mix(r0.h, rect.h, t),
                        );
                        fill.color = mix_color(was.color, fill.color, t);
                    }
                    moved
                }
                (Item::Line { path, .. }, Some(Item::Line { path: p0, .. }))
                | (Item::Area { path, .. }, Some(Item::Area { path: p0, .. })) => {
                    match morph(p0, path, t, !cartesian) {
                        Some(p) => {
                            let mut moved = item.clone();
                            if let Item::Line { path, .. } | Item::Area { path, .. } = &mut moved {
                                *path = p;
                            }
                            moved
                        }
                        None => {
                            // Only a chart with an x axis reveals its lines left to right: a
                            // pie's wedge or a sankey's ribbon with another shape in the next
                            // frame is no line that gained observations.
                            if cartesian {
                                grows = true;
                                if matches!(item, Item::Line { .. }) {
                                    revealed.push(items.len());
                                }
                            }
                            item.clone()
                        }
                    }
                }
                _ if is_mark(item) || outline.is_some() => fade(item, t),
                _ if matches!(item.role(), Role::Annotation | Role::Leader)
                    && !matches!(item, Item::Text(_))
                    && before.items.contains(item) =>
                {
                    item.clone()
                }
                _ if matches!(item.role(), Role::Label | Role::Annotation | Role::Leader) => {
                    fade(item, late)
                }
                _ if is_chrome(item) => {
                    let alike = before.items.iter().enumerate().position(|(i, was)| {
                        !chrome_kept[i] && is_chrome(was) && same_chrome(was, item)
                    });
                    match alike {
                        Some(i) => {
                            chrome_kept[i] = true;
                            item.clone()
                        }
                        None => fade(item, swap),
                    }
                }
                _ => item.clone(),
            };
            items.push(next);
        }
        // Marks the new state no longer has fade out where they were, and so do its labels,
        // quickly, so a name never lingers away from its mark.
        // The old chrome fades under everything, as the chrome is drawn first.
        let mut leaving: Vec<Item> = Vec::new();
        for (i, item) in before.items.iter().enumerate() {
            if is_chrome(item) && !chrome_kept[i] {
                if swap < 1.0 {
                    leaving.push(fade(item, 1.0 - swap));
                }
            } else if (old[i].is_some() || old_outlines[i].is_some()) && !matched[i] {
                // Nothing that has left stays in the frame a glide ends on (`WAIT`): the next
                // glide would take it for a mark of the state it sets off from.
                if t < 1.0 {
                    items.push(fade(item, 1.0 - t));
                }
            } else if is_label(item) && !kept[i] && early > 0.0 {
                items.push(fade(item, early));
            }
        }
        // A line that gained observations grows from its old end to its new one; the plot's
        // clip does the revealing, and the line and its outline end where the clip does.
        if grows
            && t < 1.0
            && let (Some(from), Some(to)) = (right_end(&before.items), right_end(&panel.items))
            && to > from
        {
            let edge = mix(from, to, t);
            panel.plot.w = (edge - panel.plot.x).max(0.0);
            for i in revealed {
                if let Item::Line { path, .. } = &mut items[i] {
                    *path = cut(path, edge);
                }
            }
        }
        leaving.extend(items);
        panel.items = leaving;
        // Readouts belong to the new state only once it has arrived.
        panel.observations.clear();
        if let Some(indexed) = out.indexed.get_mut(k) {
            *indexed = None;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use richview_chart::block::ChartBlock;

    #[test]
    fn indexed_readouts_wait_until_the_transition_arrives() {
        use crate::payload::{Chart, Payload};
        use richview_chart::hit::{self, Step};
        let rows: Vec<_> = (0..600).map(|i| serde_json::json!(i)).collect();
        let values: Vec<_> = (0..600).map(|i| serde_json::json!(i % 17)).collect();
        let payload = Payload {
            block: serde_json::json!({"type":"line", "title":"T", "encoding":{"x":"x", "y":"y"}}),
            columns: vec!["x".into(), "y".into()],
            compact: richview_chart::columns::encode(&[rows, values]),
            ..Payload::default()
        };
        let chart = Chart::from_payload(payload).unwrap();
        let from = chart.geometry(600.0, &[], None);
        let to = chart.geometry(640.0, &[], None);
        assert!(to.indexed.first().is_some_and(Option::is_some));
        let halfway = between(&from, &to, 0.5);
        assert!(hit::step(&halfway, None, Step::First).is_none());
        let arrived = between(&from, &to, 1.0);
        let target =
            hit::step(&arrived, None, Step::First).expect("the arrived chart has readouts");
        assert!(hit::announce(&arrived, target).is_some());
    }
    use richview_chart::layout::{ChartTheme, Options, layout};
    use serde_json::{Value, json};

    fn draw(rows: &[Value], kind: &str) -> Geometry {
        let block = ChartBlock::from_value(
            &json!({"type": kind, "title": "T", "encoding": {"x": "x", "y": "y", "color": "s"}}),
        )
        .unwrap();
        layout(
            &block,
            rows,
            &ChartTheme::default(),
            &Options {
                width: 640.0,
                ..Options::default()
            },
        )
    }

    fn points(g: &Geometry) -> Vec<[f64; 2]> {
        g.panels[0]
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Point {
                    center,
                    role: Role::Mark,
                    ..
                } => Some(*center),
                _ => None,
            })
            .collect()
    }

    /// Every text of `role` in `g`'s first panel, as (words, alpha).
    fn texts_of(g: &Geometry, role: Role) -> Vec<(String, f32)> {
        g.panels[0]
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Text(t) if t.role == role => Some((t.text.clone(), t.color.0[3])),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_axes_cross_fade_in_the_middle_of_a_glide_and_what_both_draw_stays() {
        // Two states of one chart with controls: the plot keeps the room the wider axis needs.
        let small_rows = [
            json!({"x": "a", "y": 1, "s": "A"}),
            json!({"x": "b", "y": 2, "s": "A"}),
        ];
        let large_rows = [
            json!({"x": "a", "y": 1000, "s": "A"}),
            json!({"x": "b", "y": 2000, "s": "A"}),
        ];
        let room = richview_chart::layout::Room::widest([
            draw(&small_rows, "bar"),
            draw(&large_rows, "bar"),
        ]);
        let block = ChartBlock::from_value(
            &json!({"type": "bar", "title": "T", "encoding": {"x": "x", "y": "y", "color": "s"}}),
        )
        .unwrap();
        let opts = Options {
            width: 640.0,
            room,
            ..Options::default()
        };
        let small = layout(&block, &small_rows, &ChartTheme::default(), &opts);
        let large = layout(&block, &large_rows, &ChartTheme::default(), &opts);
        assert_eq!(
            small.panels[0].plot, large.panels[0].plot,
            "one plot in both states"
        );
        let full = |g: &Geometry| -> f32 {
            texts_of(g, Role::AxisLabel)
                .iter()
                .map(|(_, a)| *a)
                .fold(0.0, f32::max)
        };
        let words = |g: &Geometry| -> Vec<String> {
            texts_of(g, Role::AxisLabel)
                .into_iter()
                .map(|(w, _)| w)
                .collect()
        };
        let (old, new) = (words(&small), words(&large));
        let alpha = |g: &Geometry, w: &str| -> f32 {
            texts_of(g, Role::AxisLabel)
                .iter()
                .filter(|(x, _)| x == w)
                .map(|(_, a)| *a)
                .fold(0.0, f32::max)
        };
        let only_old = old
            .iter()
            .find(|w| !new.contains(w))
            .expect("a tick only the small axis has");
        let only_new = new
            .iter()
            .find(|w| !old.contains(w))
            .expect("a tick only the large axis has");
        let shared = old.iter().find(|w| new.contains(w));
        // Early on the old axis holds; the new one has not appeared.
        let early = between(&small, &large, 0.2);
        assert_eq!(alpha(&early, only_old), full(&small));
        assert_eq!(alpha(&early, only_new), 0.0);
        // Halfway they cross; late on only the new one is left.
        let half = between(&small, &large, 0.5);
        assert!(alpha(&half, only_old) > 0.0 && alpha(&half, only_new) > 0.0);
        let late = between(&small, &large, 0.8);
        assert_eq!(alpha(&late, only_old), 0.0);
        assert_eq!(alpha(&late, only_new), full(&large));
        // What both states draw alike (the category names under the bars, a zero tick) never fades.
        let shared = shared.expect("both axes start at zero");
        assert_eq!(alpha(&half, shared), full(&large));
        for name in ["a", "b"] {
            assert_eq!(alpha(&half, name), full(&large), "{name}");
        }
        // The leaving chrome lies under the marks.
        let first_mark = half.panels[0]
            .items
            .iter()
            .position(|i| i.role() == Role::Mark)
            .unwrap();
        let leaving = half.panels[0]
            .items
            .iter()
            .position(|i| matches!(i, Item::Text(t) if t.text == *only_old))
            .unwrap();
        assert!(leaving < first_mark);
    }

    #[test]
    fn matched_points_travel_and_arrive_exactly() {
        let a = draw(
            &[
                json!({"x": 1, "y": 1, "s": "A"}),
                json!({"x": 2, "y": 2, "s": "B"}),
            ],
            "scatter",
        );
        let b = draw(
            &[
                json!({"x": 3, "y": 3, "s": "A"}),
                json!({"x": 2, "y": 2, "s": "B"}),
            ],
            "scatter",
        );
        let half = between(&a, &b, 0.5);
        let (pa, pb, ph) = (points(&a), points(&b), points(&half));
        assert_eq!(ph.len(), 2, "no mark doubles while matched");
        for k in 0..2 {
            assert!((ph[k][0] - (pa[k][0] + pb[k][0]) / 2.0).abs() < 1e-9);
        }
        assert_eq!(between(&a, &b, 1.0), b, "the glide ends on the new state");
        assert!(
            half.panels[0].observations.is_empty(),
            "no readout between states"
        );
    }

    fn labels(g: &Geometry) -> Vec<(String, [f64; 2], f32)> {
        g.panels[0]
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Text(t) if t.role == Role::Label => {
                    Some((t.text.clone(), [t.x, t.y], t.color.0[3]))
                }
                _ => None,
            })
            .collect()
    }

    fn named(rows: &[Value]) -> Geometry {
        let block = ChartBlock::from_value(&json!({"type": "scatter", "title": "T",
            "encoding": {"x": "x", "y": "y", "label": "name"}}))
        .unwrap();
        layout(
            &block,
            rows,
            &ChartTheme::default(),
            &Options {
                width: 640.0,
                ..Options::default()
            },
        )
    }

    #[test]
    fn a_name_in_both_states_travels_with_its_mark_at_full_strength() {
        let frame = |shift: f64| {
            named(&[
                json!({"x": 1.0 + shift, "y": 1, "name": "Andorra"}),
                json!({"x": 5.0 + shift, "y": 4, "name": "Latvia"}),
                json!({"x": 9.0, "y": 2, "name": "Gabon"}),
            ])
        };
        let (a, b) = (frame(0.0), frame(2.0));
        let (la, lb) = (labels(&a), labels(&b));
        assert!(!la.is_empty() && la.len() == lb.len(), "{la:?} {lb:?}");
        for t in [0.1, 0.5, 0.9] {
            let lh = labels(&between(&a, &b, t));
            assert_eq!(lh.len(), lb.len(), "each name shows once at {t}: {lh:?}");
            for ((name, at, alpha), (_, end, full)) in lh.iter().zip(&lb) {
                let start = la.iter().find(|l| &l.0 == name).unwrap().1;
                assert_eq!(alpha, full, "{name} keeps its strength at {t}");
                assert!(
                    (at[0] - (start[0] + (end[0] - start[0]) * t)).abs() < 1e-9,
                    "{name} at {t}"
                );
            }
        }
    }

    #[test]
    fn a_name_of_one_state_only_leaves_early_and_arrives_late() {
        let a = named(&[json!({"x": 1, "y": 1, "name": "Andorra"})]);
        let b = named(&[json!({"x": 1, "y": 1, "name": "Latvia"})]);
        let start = labels(&between(&a, &b, 0.05));
        assert!(
            start.iter().any(|l| l.0 == "Andorra" && l.2 > 0.0),
            "{start:?}"
        );
        let middle = labels(&between(&a, &b, 0.5));
        assert!(
            middle.iter().all(|l| l.2 == 0.0),
            "no name between: {middle:?}"
        );
        let end = labels(&between(&a, &b, 0.95));
        assert!(end.iter().any(|l| l.0 == "Latvia" && l.2 > 0.0), "{end:?}");
        assert!(!end.iter().any(|l| l.0 == "Andorra"), "{end:?}");
    }

    #[test]
    fn a_mark_without_partner_fades_and_a_growing_line_is_revealed() {
        let a = draw(&[json!({"x": 1, "y": 1, "s": "A"})], "scatter");
        let b = draw(
            &[
                json!({"x": 1, "y": 1, "s": "A"}),
                json!({"x": 2, "y": 2, "s": "A"}),
            ],
            "scatter",
        );
        let half = between(&a, &b, 0.25);
        let alphas: Vec<f32> = half.panels[0]
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Point {
                    fill: Some(f),
                    role: Role::Mark,
                    ..
                } => Some(f.color.0[3]),
                _ => None,
            })
            .collect();
        assert_eq!(alphas.len(), 2);
        assert!(
            alphas[1] < alphas[0] * 0.5,
            "the newcomer is still faint: {alphas:?}"
        );
        let rows = |n: usize| {
            (1..=n)
                .map(|i| json!({"x": format!("2024-{i:02}-01"), "y": i, "s": "A"}))
                .collect::<Vec<_>>()
        };
        // Playback fits the axes to every frame, so the short line ends inside the plot.
        let long = draw(&rows(6), "line");
        let block = ChartBlock::from_value(
            &json!({"type": "line", "title": "T", "encoding": {"x": "x", "y": "y", "color": "s"}}),
        )
        .unwrap();
        let opts = Options {
            width: 640.0,
            fit: Some(long.fit.clone()),
            ..Options::default()
        };
        let short = layout(&block, &rows(3), &ChartTheme::default(), &opts);
        let mid = between(&short, &long, 0.5);
        assert!(
            mid.panels[0].plot.w < long.panels[0].plot.w,
            "the clip reveals the new end"
        );
    }

    /// The frames of a playback over a line chart that highlights three of its seven series
    /// (invented values): the chart at each of `frames`, as the host lays it out.
    fn highlighted_playback(frames: &[usize]) -> Vec<Geometry> {
        use crate::payload::{Chart, Payload};
        let names = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta"];
        let mut rows = Vec::new();
        for (s, name) in names.iter().enumerate() {
            for day in 1..=12u32 {
                let value = (8 - s as u32) * 1000 * day * (60 - day);
                rows.push(vec![json!(day), json!(name), json!(value)]);
            }
        }
        let mut chart = Chart::from_payload(Payload {
            id: "c".into(),
            block: json!({"type": "line", "title": "T",
                "encoding": {"x": "day", "y": "value", "color": "show"},
                "highlight": {"by": "show", "include": ["Alpha", "Beta", "Gamma"]},
                "controls": [{"kind": "playback", "id": "day", "field": "day", "speed": 180}]}),
            columns: vec!["day".into(), "show".into(), "value".into()],
            rows,
            ..Payload::default()
        })
        .unwrap();
        frames
            .iter()
            .map(|&frame| {
                chart.set_state(vec![frame]);
                chart.geometry(832.0, &[], None)
            })
            .collect()
    }

    /// The lines of `role` in `g`'s first panel, as (width, alpha, the right end of the path):
    /// with `Role::Annotation` the lines drawn over the marks for a note, such as a highlighted
    /// line's outline.
    fn lines_of(g: &Geometry, role: Role) -> Vec<(f64, f32, f64)> {
        g.panels[0]
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Line {
                    path,
                    stroke,
                    role: of,
                    ..
                } if *of == role => Some((
                    stroke.width,
                    stroke.color.0[3],
                    path.bounds().map_or(f64::NAN, |b| b.right()),
                )),
                _ => None,
            })
            .collect()
    }

    fn outline_lines(g: &Geometry) -> Vec<(f64, f32, f64)> {
        lines_of(g, Role::Annotation)
    }

    #[test]
    fn a_highlighted_line_keeps_its_outline_all_the_way_through_a_glide() {
        let frames = highlighted_playback(&[5, 6]);
        let (a, b) = (&frames[0], &frames[1]);
        let rest = outline_lines(b);
        assert_eq!(rest.len(), 9, "three lines round each highlighted line");
        let (from, to) = (outline_lines(a)[0].2, rest[0].2);
        assert!(to > from, "the lines gain a day");
        let mut last = from;
        for t in [0.02, 0.3, 0.5, 0.7, 0.98] {
            let frame = between(a, b, t);
            let drawn = outline_lines(&frame);
            assert_eq!(
                drawn.len(),
                rest.len(),
                "no outline doubles or leaves at {t}"
            );
            let grown = lines_of(&frame, Role::Mark)[0].2;
            assert!(grown > last && grown < to, "the lines grow at {t}: {grown}");
            last = grown;
            for ((width, alpha, end), (rest_width, rest_alpha, _)) in drawn.iter().zip(&rest) {
                assert_eq!(
                    (width, alpha),
                    (rest_width, rest_alpha),
                    "the outline is drawn as at rest at {t}"
                );
                assert_eq!(
                    *end, grown,
                    "the outline ends where its line has grown to at {t}"
                );
            }
            // The outline lies along its line in every frame, the one a later glide leaves too.
            let outlined = outlines(&frame.panels[0].items, &keys(&frame.panels[0].items));
            assert_eq!(outlined.iter().flatten().count(), 9, "at {t}");
        }
    }

    #[test]
    fn a_glide_that_sets_off_from_a_frame_on_its_way_keeps_the_outline() {
        // The reader steps on before the first glide has landed, as when dragging the scrubber.
        let frames = highlighted_playback(&[5, 6, 7]);
        let on_its_way = between(&frames[0], &frames[1], 0.4);
        for t in [0.02, 0.5, 0.98] {
            let drawn = outline_lines(&between(&on_its_way, &frames[2], t));
            assert_eq!(drawn.len(), 9, "at {t}: {drawn:?}");
            assert!(drawn.iter().all(|(_, alpha, _)| *alpha == 1.0), "at {t}");
        }
    }

    #[test]
    fn while_playback_runs_on_the_values_wait_and_the_outline_and_names_stay() {
        let frames = highlighted_playback(&[5, 6, 7, 8]);
        let values = |g: &Geometry| -> Vec<(String, f32)> {
            texts_of(g, Role::Label)
                .into_iter()
                .filter(|(words, _)| words.contains("million"))
                .collect()
        };
        let names = |g: &Geometry| -> Vec<(String, f32)> {
            texts_of(g, Role::Label)
                .into_iter()
                .filter(|(words, _)| ["Alpha", "Beta", "Gamma"].contains(&words.as_str()))
                .collect()
        };
        assert_eq!(values(&frames[1]).len(), 3, "{:?}", values(&frames[1]));
        assert_eq!(names(&frames[1]).len(), 3);
        // Playback sets off from the chart at rest and runs through two frames into a third,
        // each glide leaving the last frame of the one before.
        let mut from = frames[0].clone();
        for (step, to) in frames[1..3].iter().enumerate() {
            for t in [0.02, 0.1, 0.5, 0.85, 0.95, 1.0] {
                let frame = between_arriving(&from, to, t, WAIT);
                let shown: Vec<_> = values(&frame).into_iter().filter(|v| v.1 > 0.0).collect();
                // The values the chart rested on leave as the marks set off, once.
                if step == 0 && t < 0.2 {
                    assert_eq!(shown.len(), 3, "step {step} at {t}: {shown:?}");
                    assert!(
                        shown
                            .iter()
                            .all(|v| values(&frames[0]).iter().any(|w| w.0 == v.0))
                    );
                } else {
                    assert!(
                        shown.is_empty(),
                        "no value comes or goes at step {step}, {t}: {shown:?}"
                    );
                }
                assert!(
                    names(&frame).iter().all(|(_, alpha)| *alpha == 1.0),
                    "the names travel at full strength at step {step}, {t}"
                );
                let lines = outline_lines(&frame);
                assert_eq!(lines.len(), 9, "step {step} at {t}");
                assert!(
                    lines.iter().all(|(_, alpha, _)| *alpha == 1.0),
                    "step {step} at {t}"
                );
            }
            from = between_arriving(&from, to, 1.0, WAIT);
            assert_eq!(
                from.panels[0].plot, to.panels[0].plot,
                "the frame a glide ends on has the whole plot"
            );
        }
        // The frame playback stops on brings its values in as its marks land, and is the chart
        // at rest in the end.
        let last = &frames[3];
        let landing = between_arriving(&from, last, 0.9, ARRIVE);
        let arriving = values(&landing);
        assert_eq!(arriving.len(), 3, "{arriving:?}");
        assert!(
            arriving
                .iter()
                .all(|(_, alpha)| *alpha > 0.0 && *alpha < 1.0),
            "{arriving:?}"
        );
        assert_eq!(&between_arriving(&from, last, 1.0, ARRIVE), last);
    }

    #[test]
    fn a_name_that_waited_through_one_playback_frame_comes_in_with_the_next() {
        let a = named(&[json!({"x": 1, "y": 1, "name": "Andorra"})]);
        let b = named(&[json!({"x": 2, "y": 1, "name": "Latvia"})]);
        let c = named(&[json!({"x": 3, "y": 1, "name": "Latvia"})]);
        let waited = between_arriving(&a, &b, 1.0, WAIT);
        assert!(
            labels(&waited).iter().all(|l| l.2 == 0.0),
            "{:?}",
            labels(&waited)
        );
        let full = labels(&c)[0].2;
        let half = labels(&between_arriving(&waited, &c, 0.5, WAIT));
        assert_eq!(half.len(), 1, "{half:?}");
        assert!((half[0].2 - full / 2.0).abs() < 1e-6, "{half:?}");
        let there = labels(&between_arriving(&waited, &c, 1.0, WAIT));
        assert_eq!(there[0].2, full);
    }

    #[test]
    fn a_shape_of_a_note_that_both_states_draw_alike_stays() {
        let note = |g: &mut Geometry| {
            g.panels[0].items.push(Item::Line {
                path: Path::polyline(&[[10.0, 20.0], [200.0, 20.0]]),
                stroke: richview_chart::geometry::Stroke::solid(Rgba([0.0, 0.0, 0.0, 1.0]), 1.0),
                role: Role::Annotation,
                series: None,
                obs: None,
            });
        };
        let mut a = draw(&[json!({"x": 1, "y": 1, "s": "A"})], "scatter");
        let mut b = draw(&[json!({"x": 2, "y": 2, "s": "A"})], "scatter");
        note(&mut a);
        note(&mut b);
        for (arrive, t) in [(ARRIVE, 0.5), (WAIT, 0.5), (WAIT, 1.0)] {
            let lines = outline_lines(&between_arriving(&a, &b, t, arrive));
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].1, 1.0, "the note's line holds at {t}");
        }
    }
}
