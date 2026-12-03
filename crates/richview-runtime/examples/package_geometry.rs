//! Check the mounted layout using the runtime's geometry at the measured canvas width.
use richview_chart::geometry::{Geometry, Item, Rect, Role, Text};
use richview_runtime::payload::Chart;
use serde_json::{Value, json};
use std::{env, fs, path::Path};

struct Label<'a> {
    item: &'a Text,
    corners: [[f64; 2]; 4],
}

impl<'a> Label<'a> {
    fn new(item: &'a Text) -> Self {
        let b = item.bounds;
        let (sin, cos) = item.rotate.to_radians().sin_cos();
        let corners = [
            [b.x, b.y],
            [b.right(), b.y],
            [b.right(), b.bottom()],
            [b.x, b.bottom()],
        ]
        .map(|[x, y]| {
            let dx = x - item.x;
            let dy = y - item.y;
            [item.x + dx * cos - dy * sin, item.y + dx * sin + dy * cos]
        });
        Self { item, corners }
    }

    fn details(&self) -> Value {
        json!({"text": self.item.text, "role": self.item.role, "corners": self.corners})
    }

    fn axis(&self) -> bool {
        matches!(self.item.role, Role::AxisLabel | Role::AxisTitle)
    }

    fn overlaps(&self, other: &Self) -> bool {
        // Project both boxes on each box's perpendicular axes so rotated labels
        // are tested as rectangles, without counting empty corners of their AABBs.
        [self, other].into_iter().all(|label| {
            let (sin, cos) = label.item.rotate.to_radians().sin_cos();
            [[cos, sin], [-sin, cos]].into_iter().all(|[x, y]| {
                let extent = |corners: &[[f64; 2]; 4]| {
                    corners
                        .iter()
                        .map(|p| p[0] * x + p[1] * y)
                        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), at| {
                            (lo.min(at), hi.max(at))
                        })
                };
                let (lo, hi) = extent(&self.corners);
                let (other_lo, other_hi) = extent(&other.corners);
                hi.min(other_hi) - lo.max(other_lo) > 1.0
            })
        })
    }
}

fn inspect(geometry: &Geometry) -> (Vec<Value>, Vec<Value>) {
    let labels: Vec<_> = geometry
        .items()
        .filter_map(|item| match item {
            Item::Text(text) => Some(Label::new(text)),
            _ => None,
        })
        .collect();
    let frame = Rect::new(-0.5, -0.5, geometry.width + 1.0, geometry.height + 1.0);
    let outside = labels
        .iter()
        .filter(|label| label.corners.iter().any(|corner| !frame.contains(*corner)))
        .map(Label::details)
        .collect();
    let axis: Vec<_> = labels.iter().filter(|label| label.axis()).collect();
    let mut overlaps = Vec::new();
    for (i, label) in axis.iter().enumerate() {
        for other in &axis[i + 1..] {
            if label.overlaps(other) {
                overlaps.push(json!([label.details(), other.details()]));
            }
        }
    }
    (outside, overlaps)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = env::args_os().nth(1).ok_or("Pass a fixture directory")?;
    let directory = Path::new(&directory);
    let results: Value = serde_json::from_slice(&fs::read(directory.join("results.json"))?)?;
    let rows = results["rows"].as_array().ok_or("Missing matrix results")?;
    let mut checks = Vec::new();
    let mut failures = 0;
    for row in rows {
        let kind = row["kind"].as_str().ok_or("Missing chart type")?;
        let theme = row["theme"].as_str().ok_or("Missing preset")?;
        let browser = &row["browser"];
        let mut receipt = json!({"kind": kind, "theme": theme, "pass": false});
        if let Some(width) = browser["frameWidth"].as_f64() {
            let path = directory
                .join("native")
                .join(theme)
                .join(format!("{kind}-payload.json"));
            let chart = Chart::parse(&fs::read_to_string(path)?)?;
            let geometry = chart.geometry(width.max(240.0), &[], None);
            let height = geometry.height.round() as u64;
            let dimensions_match = geometry.width == width.max(240.0)
                && browser["width"].as_f64() == Some(geometry.width)
                && browser["height"].as_u64() == Some(height);
            let (outside, overlaps) = inspect(&geometry);
            let report_path = directory
                .join("report")
                .join(theme)
                .join(format!("{kind}-payload.json"));
            let report_chart = Chart::parse(&fs::read_to_string(report_path)?)?;
            let report_geometry = report_chart.geometry(width.max(240.0), &[], None);
            let (report_outside, report_overlaps) = inspect(&report_geometry);
            let passed = dimensions_match
                && geometry.failure.is_none()
                && outside.is_empty()
                && overlaps.is_empty()
                && browser["domTextOutside"]
                    .as_array()
                    .is_some_and(Vec::is_empty);
            receipt = json!({
                "kind": kind, "theme": theme, "pass": passed, "dimensionsMatch": dimensions_match,
                "frame": [geometry.width, geometry.height], "canvas": [browser["width"], browser["height"]],
                "outside": outside, "axisOverlaps": overlaps, "dropped": geometry.dropped,
                "failure": geometry.failure, "domTextOutside": browser["domTextOutside"],
                "reportReplay": {
                    "outside": report_outside, "axisOverlaps": report_overlaps,
                    "dropped": report_geometry.dropped, "checks": report_geometry.checks,
                    "failure": report_geometry.failure,
                },
            });
        }
        if receipt["pass"] != true {
            failures += 1;
            eprintln!("{kind}/{theme}: {}", serde_json::to_string(&receipt)?);
        }
        checks.push(receipt);
    }
    fs::write(
        directory.join("geometry.json"),
        serde_json::to_vec_pretty(&checks)?,
    )?;
    println!(
        "{} / {} mounted layouts passed the text bounds and axis-overlap checks",
        checks.len() - failures,
        checks.len()
    );
    if failures > 0 {
        return Err("Mounted layouts have findings; see geometry.json".into());
    }
    Ok(())
}
