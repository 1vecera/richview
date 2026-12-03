//! Pixel-aligned geometry shared by the browser host and native tests.

use richview_chart::geometry::{Item, Rect, Rgba, Role, Stroke};

/// Keep the full one-CSS-pixel crosshair inside the plot and its inward-rounded clip.
pub(crate) fn crosshair_x(plot: Rect, x: f64, scale_x: f64) -> Option<f64> {
    if !plot.x.is_finite()
        || !plot.w.is_finite()
        || !x.is_finite()
        || !scale_x.is_finite()
        || scale_x <= 0.0
    {
        return None;
    }
    let first = (plot.x * scale_x).ceil();
    let last = ((plot.right() * scale_x).floor() - scale_x).floor();
    if !first.is_finite() || !last.is_finite() || first > last {
        return None;
    }
    let leading = (x * scale_x - scale_x / 2.0).round().clamp(first, last);
    Some((leading + scale_x / 2.0) / scale_x)
}

pub(crate) fn crosshair_line(plot: Rect, x: f64, scale_x: f64, ink: Rgba) -> Option<Item> {
    let x = crosshair_x(plot, x, scale_x)?;
    Some(Item::Line {
        path: crate::mesh::polyline(&[[x, plot.y], [x, plot.bottom()]]),
        stroke: Stroke {
            dash: vec![3.0, 3.0],
            ..Stroke::solid(ink.with_alpha(0.7), 1.0)
        },
        role: Role::Annotation,
        series: None,
        obs: None,
    })
}

/// Return the integer GL scissor rectangle using the plot's actual horizontal backing scale.
pub(crate) fn scissor_rect(
    clip: Rect,
    canvas_height: f64,
    scale: [f64; 2],
    strict: bool,
) -> [i32; 4] {
    let [scale_x, dpr] = scale;
    let left = clip.x * scale_x;
    let right = clip.right() * scale_x;
    let bottom = canvas_height - clip.bottom() * dpr;
    let (x, y, width, height) = if strict {
        let x = left.ceil();
        let y = bottom.ceil();
        (
            x,
            y,
            right.floor() - x,
            (canvas_height - clip.y * dpr).floor() - y,
        )
    } else {
        let x = left.floor();
        let width = if scale_x == dpr {
            (clip.w * dpr).ceil()
        } else {
            right.ceil() - x
        };
        (x, bottom.floor(), width, (clip.h * dpr).ceil())
    };
    [
        x as i32,
        y as i32,
        width.max(0.0) as i32,
        height.max(0.0) as i32,
    ]
}

#[cfg(test)]
mod tests {
    use super::{crosshair_line, crosshair_x, scissor_rect};
    use richview_chart::geometry::{Cmd, Item, Rect, Rgba, Role};

    #[test]
    fn fractional_ratio_scissor_uses_the_rounded_canvas_scale() {
        let clip = Rect::new(10.3, 20.2, 15.2, 31.4);
        let raster_dpr = 1.25;
        let effective_x = 1001.0 / 801.0;
        assert_eq!(
            scissor_rect(clip, 120.0, [effective_x, raster_dpr], false),
            [12, 55, 20, 40]
        );
        assert_eq!(
            scissor_rect(clip, 120.0, [effective_x, raster_dpr], true),
            [13, 56, 18, 38]
        );
        assert_ne!(
            scissor_rect(clip, 120.0, [raster_dpr, raster_dpr], false),
            scissor_rect(clip, 120.0, [effective_x, raster_dpr], false),
            "801 CSS px at 1.25× rasterizes to 1001 columns, so its horizontal clip uses 1001/801"
        );
    }

    #[test]
    fn crosshair_snaps_inside_fractional_ratio_clip() {
        let ink = Rgba([0.2, 0.3, 0.4, 1.0]);
        let plot = Rect::new(10.3, 20.0, 100.2, 80.0);
        let scale_x = 1001.0 / 801.0;
        let Some(Item::Line {
            path, stroke, role, ..
        }) = crosshair_line(plot, plot.right(), scale_x, ink)
        else {
            panic!("a usable plot has a crosshair");
        };
        let [Cmd::M { p: start }, Cmd::L { p: end }] = path.cmds.as_slice() else {
            panic!("the crosshair spans the plot");
        };
        assert_eq!(role, Role::Annotation);
        assert_eq!(start[1], plot.y);
        assert_eq!(end[1], plot.bottom());
        assert_eq!(start[0], end[0]);
        assert_eq!(stroke.width, 1.0);
        let leading = (start[0] - stroke.width / 2.0) * scale_x;
        let trailing = (start[0] + stroke.width / 2.0) * scale_x;
        let first = (plot.x * scale_x).ceil();
        let last = ((plot.right() * scale_x).floor() - scale_x).floor();
        assert!((leading - leading.round()).abs() < 1e-9);
        assert!(leading >= first);
        assert!(leading <= last + 1e-9, "leading {leading}, last {last}");
        assert!(trailing <= plot.right() * scale_x);
        assert_eq!(crosshair_x(plot, plot.right(), scale_x), Some(start[0]));
    }

    #[test]
    fn crosshair_snaps_its_leading_edge_without_changing_css_width() {
        let soft = Rgba([0.2, 0.3, 0.4, 1.0]);
        for plot in [
            Rect::new(10.0, 20.0, 100.0, 80.0),
            Rect::new(10.3, 20.0, 100.2, 80.0),
            Rect::new(10.8, 20.0, 100.1, 80.0),
        ] {
            for dpr in [1.0, 1.5, 2.0, 3.0] {
                for target in [plot.x, plot.x + plot.w * 0.41, plot.right()] {
                    let Some(Item::Line { path, stroke, .. }) =
                        crosshair_line(plot, target, dpr, soft)
                    else {
                        panic!("normal plot has a crosshair line");
                    };
                    assert_eq!(stroke.width, 1.0);
                    assert_eq!(stroke.dash, [3.0, 3.0]);
                    assert!((stroke.color.0[3] - 0.7).abs() < 1e-6);
                    assert_eq!(&stroke.color.0[..3], &soft.0[..3]);
                    let [Cmd::M { p: start }, Cmd::L { p: end }] = path.cmds.as_slice() else {
                        panic!("crosshair spans the plot");
                    };
                    assert_eq!(start[1], plot.y);
                    assert_eq!(end[1], plot.bottom());
                    assert_eq!(start[0], end[0]);
                    let leading = (start[0] - stroke.width / 2.0) * dpr;
                    let trailing = (start[0] + stroke.width / 2.0) * dpr;
                    let strict_left = (plot.x * dpr).ceil();
                    let strict_right = (plot.right() * dpr).floor();
                    assert!((leading - leading.round()).abs() < 1e-9);
                    assert!(leading + 1e-9 >= plot.x * dpr);
                    assert!(trailing <= plot.right() * dpr + 1e-9);
                    assert!(leading + 1e-9 >= strict_left);
                    assert!(trailing <= strict_right + 1e-9);
                    let desired = (target * dpr - dpr / 2.0).round();
                    let column = leading.round();
                    for neighbor in [column - 1.0, column + 1.0] {
                        if neighbor >= strict_left && neighbor + dpr <= strict_right {
                            assert!(
                                (column - desired).abs() <= (neighbor - desired).abs() + 1e-9,
                                "column {column} is not nearest to {desired} among legal neighbors"
                            );
                        }
                    }
                    if target == plot.right() {
                        assert!(
                            column + 1.0 + dpr > strict_right,
                            "one column further toward the right-edge pointer must leave the strict clip"
                        );
                    }
                }
            }
        }
        let plot = Rect::new(10.0, 20.0, 100.0, 80.0);
        assert_eq!(crosshair_x(plot, 110.0, 1.0), Some(109.5));
        assert_eq!(crosshair_x(plot, 10.0, 1.0), Some(10.5));
        assert!((crosshair_x(plot, 110.0, 1.5).unwrap() - (163.0 / 1.5 + 0.5)).abs() < 1e-9);
        for dpr in [1.0, 1.5, 2.0, 3.0] {
            assert!(crosshair_line(Rect::new(10.0, 20.0, 0.5, 80.0), 10.0, dpr, soft).is_none());
            assert!(crosshair_line(Rect::new(10.3, 20.0, 1.0, 80.0), 10.3, dpr, soft).is_none());
        }
    }
}
