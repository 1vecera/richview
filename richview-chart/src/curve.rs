//! Line geometry: curves, steps, breaks and dense-series reduction (FEA-CH-03, FEA-CH-17,
//! FEA-CH-38).

use crate::block::Curve;
use crate::geometry::Path;

/// Append one run of points (sorted by x) to `path` as the curve asks. Monotone curves use
/// Fritsch–Butland slopes with bounded handles, so each segment stays between its two
/// observations and never overshoots; `strength` (0–1) scales the handles.
pub fn append_run(path: &mut Path, points: &[[f64; 2]], curve: Curve, strength: f64, continue_from: bool) {
    let Some(&first) = points.first() else {
        return;
    };
    if continue_from {
        path.line_to(first)
    } else {
        path.move_to(first)
    }
    match curve {
        Curve::Step | Curve::StepBefore | Curve::StepAfter => {
            for pair in points.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                match curve {
                    Curve::StepBefore => path.line_to([a[0], b[1]]),
                    Curve::StepAfter => path.line_to([b[0], a[1]]),
                    _ => {
                        let middle = (a[0] + b[0]) / 2.0;
                        path.line_to([middle, a[1]]);
                        path.line_to([middle, b[1]]);
                    }
                }
                path.line_to(b);
            }
        }
        Curve::Linear => {
            for p in &points[1..] {
                path.line_to(*p);
            }
        }
        Curve::Monotone => {
            let curved = strength > 0.0 && points.len() > 2 && points.windows(2).all(|p| p[1][0] > p[0][0]);
            if !curved {
                for p in &points[1..] {
                    path.line_to(*p);
                }
                return;
            }
            for (pair, [a, b]) in points.windows(2).zip(controls(points, strength.clamp(0.0, 1.0))) {
                path.curve_to(a, b, pair[1]);
            }
        }
    }
}

/// The run's points in reverse, for closing an area back along its lower edge.
pub fn reversed(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    points.iter().rev().copied().collect()
}

fn controls(points: &[[f64; 2]], strength: f64) -> Vec<[[f64; 2]; 2]> {
    let widths: Vec<f64> = points.windows(2).map(|p| p[1][0] - p[0][0]).collect();
    let slopes: Vec<f64> = points
        .windows(2)
        .zip(&widths)
        .map(|(p, h)| (p[1][1] - p[0][1]) / h)
        .collect();
    let mut tangents = vec![0.0; points.len()];
    tangents[0] = slopes[0];
    tangents[points.len() - 1] = slopes[slopes.len() - 1];
    for i in 1..points.len() - 1 {
        let (a, b) = (slopes[i - 1], slopes[i]);
        if a * b > 0.0 {
            let (w1, w2) = (2.0 * widths[i] + widths[i - 1], widths[i] + 2.0 * widths[i - 1]);
            tangents[i] = (w1 + w2) / (w1 / a + w2 / b);
        }
    }
    points
        .windows(2)
        .enumerate()
        .map(|(i, p)| {
            let h = widths[i] * strength / 3.0;
            let (lo, hi) = (p[0][1].min(p[1][1]), p[0][1].max(p[1][1]));
            [
                [p[0][0] + h, (p[0][1] + tangents[i] * h).clamp(lo, hi)],
                [p[1][0] - h, (p[1][1] - tangents[i + 1] * h).clamp(lo, hi)],
            ]
        })
        .collect()
}

/// M4 reduction of one run in pixel space: per pixel column keep the first, lowest, highest and
/// last point, which draws identically to the full run (FEA-CH-17).
pub fn m4(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    m4_at_scale(points, 1.0, 0.0)
}

pub(crate) fn m4_at_scale(points: &[[f64; 2]], scale: f64, backing_width: f64) -> Vec<[f64; 2]> {
    m4_stream(points.iter().copied(), scale, backing_width)
}

/// The backing column in the renderer's canvas coordinates. Plot x is already in chart space,
/// and the viewport starts at backing column zero.
pub(crate) fn backing_column(x: f64, scale: f64) -> f64 {
    (x * scale).floor()
}

pub(crate) fn m4_stream(
    points: impl ExactSizeIterator<Item = [f64; 2]>,
    scale: f64,
    backing_width: f64,
) -> Vec<[f64; 2]> {
    if points.len() <= 4 {
        return points.collect();
    }
    let column = |x: f64| {
        let pixel = x * scale;
        // Bound f32 vertex and width conversion, division, and clip-space normalization.
        // Subtracting the clip origin can affect columns near the left edge too.
        let error = f64::from(f32::EPSILON) * (2.0 * pixel.abs() + backing_width);
        (backing_width == 0.0 || (pixel - pixel.round()).abs() > error).then(|| pixel.floor())
    };
    let mut out = Vec::new();
    let mut points = points.enumerate().peekable();
    while let Some(first) = points.next() {
        let Some(bucket) = column(first.1[0]) else {
            // An uncertain point can witness either adjacent column. Retain it independently
            // so it cannot displace the certain first, last or extreme in either column.
            if out.last() != Some(&first.1) {
                out.push(first.1);
            }
            continue;
        };
        let (mut lo, mut hi, mut last) = (first, first, first);
        while let Some(&next) = points.peek().filter(|(_, point)| column(point[0]) == Some(bucket)) {
            if next.1[1] < lo.1[1] {
                lo = next;
            }
            if next.1[1] > hi.1[1] {
                hi = next;
            }
            last = next;
            points.next();
        }
        let mut picks = [first, lo, hi, last];
        picks.sort_unstable_by_key(|(index, _)| *index);
        for (_, point) in picks {
            if out.last() != Some(&point) {
                out.push(point);
            }
        }
    }
    out
}

/// One pixel column of a dense run: its mean and range (FEA-CH-17).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Column {
    pub x: f64,
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    pub count: usize,
}

/// Aggregate a run in data space into pixel columns, given each point's pixel x.
pub fn columns(px: &[f64], values: &[f64]) -> Vec<Column> {
    let mut out: Vec<Column> = Vec::new();
    for (x, v) in px.iter().zip(values) {
        let column = x.floor();
        match out.last_mut() {
            Some(c) if c.x.floor() == column => {
                c.mean += (v - c.mean) / (c.count + 1) as f64;
                c.min = c.min.min(*v);
                c.max = c.max.max(*v);
                c.count += 1;
            }
            _ => out.push(Column {
                x: column + 0.5,
                mean: *v,
                min: *v,
                max: *v,
                count: 1,
            }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Cmd;

    #[test]
    fn monotone_segments_never_overshoot() {
        let points = [[0.0, 10.0], [10.0, 0.0], [20.0, 0.0], [30.0, 20.0], [40.0, 5.0]];
        let mut path = Path::new();
        append_run(&mut path, &points, Curve::Monotone, 1.0, false);
        let mut previous = points[0];
        for cmd in &path.cmds {
            if let Cmd::C { c1, c2, p } = cmd {
                let (lo, hi) = (previous[1].min(p[1]), previous[1].max(p[1]));
                assert!((lo..=hi).contains(&c1[1]) && (lo..=hi).contains(&c2[1]));
                previous = *p;
            }
        }
    }

    #[test]
    fn steps_hold_values() {
        let mut path = Path::new();
        append_run(&mut path, &[[0.0, 1.0], [10.0, 2.0]], Curve::StepAfter, 0.0, false);
        assert_eq!(
            path.cmds,
            vec![
                Cmd::M { p: [0.0, 1.0] },
                Cmd::L { p: [10.0, 1.0] },
                Cmd::L { p: [10.0, 2.0] }
            ]
        );
    }

    #[test]
    fn m4_keeps_every_spike() {
        let points: Vec<[f64; 2]> = (0..1000)
            .map(|i| [i as f64 / 100.0, if i == 517 { 99.0 } else { (i % 7) as f64 }])
            .collect();
        let reduced = m4(&points);
        assert!(reduced.len() <= 40);
        assert!(reduced.contains(&[5.17, 99.0]));
        let cols = columns(&[0.2, 0.7, 1.1], &[1.0, 3.0, 5.0]);
        assert_eq!(cols.len(), 2);
        assert_eq!((cols[0].mean, cols[0].min, cols[0].max), (2.0, 1.0, 3.0));
    }

    fn backing_witnesses(points: &[[f64; 2]], column: impl Fn(f64) -> i64) -> Vec<[f64; 2]> {
        let mut columns = std::collections::BTreeMap::<i64, Vec<usize>>::new();
        for (i, [x, _]) in points.iter().enumerate() {
            columns.entry(column(*x)).or_default().push(i);
        }
        let mut keep = vec![false; points.len()];
        for indices in columns.values() {
            let first = indices[0];
            let last = *indices.last().unwrap();
            let (mut low, mut high) = (first, first);
            for &i in indices {
                if points[i][1] < points[low][1] {
                    low = i;
                }
                if points[i][1] > points[high][1] {
                    high = i;
                }
            }
            for i in [first, low, high, last] {
                keep[i] = true;
            }
        }
        points
            .iter()
            .zip(keep)
            .filter_map(|(&point, keep)| keep.then_some(point))
            .collect()
    }

    #[test]
    fn fractional_canvas_width_keeps_the_last_peak_before_a_backing_boundary() {
        let points = [
            [400.01, 0.0],
            [400.05, 1.0],
            [400.12, -1.0],
            [400.14, 2.0],
            [400.18, 0.0],
        ];
        let scale = crate::layout::canvas_draw_scale(801.0, 1.25);
        assert_eq!(backing_column(points[1][0], scale), 499.0);
        assert_eq!(backing_column(points[1][0], 1.25), 500.0);
        assert_eq!(
            backing_witnesses(&points, |x| (x / 801.0 * 1001.0).floor() as i64),
            points
        );
        assert_eq!(m4_at_scale(&points, scale, 1001.0), points);
    }

    #[test]
    fn fractional_and_integer_canvas_scales_match_independent_backing_witnesses() {
        for width in 600..=1200 {
            let css = f64::from(width);
            for dpr in [1.25, 1.5, 1.75, 2.625, 3.0] {
                let pixels = (css * dpr).round() as u32;
                let mut points = Vec::new();
                let mut border = Vec::new();
                for boundary in [17, pixels / 3, pixels * 2 / 3, pixels - 2] {
                    for (offset, y) in [
                        (-0.46, 2.0),
                        (-0.36, -1.0),
                        (-0.28, 4.0),
                        (-0.18, 0.0),
                        (-0.08, -2.0),
                        (0.06, 3.0),
                        (0.17, 1.0),
                        (0.27, 7.0),
                        (0.39, -4.0),
                        (0.45, 6.0),
                    ] {
                        let x = (f64::from(boundary) + offset) / f64::from(pixels) * css;
                        points.push([x, y]);
                    }
                    let x = (f64::from(boundary) / f64::from(pixels) * css) as f32;
                    border.push([f64::from(x.next_down()), 1.5]);
                    border.push([f64::from(x.next_up()), 2.5]);
                    if boundary == 17 {
                        // Clip-space subtraction shifts a left-edge point by more than its x ULP.
                        // These interior witnesses disappear if the error bound omits canvas width.
                        for (offset, y) in [(-6e-5, 0.5), (-3e-5, 0.8), (-1e-5, 0.6)] {
                            let x = (f64::from(boundary) + offset) / f64::from(pixels) * css;
                            border.push([x, y]);
                        }
                    }
                }
                let scale = crate::layout::canvas_draw_scale(css, dpr);
                let ideal_column = |x: f64| (x / css * f64::from(pixels)).floor() as i64;
                assert_eq!(
                    m4_at_scale(&points, scale, f64::from(pixels)),
                    backing_witnesses(&points, ideal_column),
                    "{width}px at {dpr}",
                );
                points.extend(&border);
                points.sort_by(|a, b| a[0].total_cmp(&b[0]));
                let reduced = m4_at_scale(&points, scale, f64::from(pixels));
                let shader_column = |x: f64| {
                    let clip = x as f32 / css as f32 * 2.0 - 1.0;
                    ((f64::from(clip) + 1.0) * 0.5 * f64::from(pixels)).floor() as i64
                };
                let ideal = backing_witnesses(&points, ideal_column);
                let shader = backing_witnesses(&points, shader_column);
                for witness in border.iter().chain(&ideal).chain(&shader) {
                    assert!(reduced.contains(witness), "{width}px at {dpr} lost {witness:?}");
                }
            }
        }
    }
}
