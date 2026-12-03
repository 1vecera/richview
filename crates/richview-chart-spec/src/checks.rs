//! Geometry findings in the public diagnostic format.
use crate::Diagnostic;
use richview_chart::{Level, geometry::Geometry};
use serde_json::json;

pub fn level_name(level: Level) -> &'static str {
    match level {
        Level::Error => "error",
        Level::Warning => "warning",
        Level::Info => "info",
    }
}

/// The engine's `rows[N].field` as the JSON pointer `/data/inline/N/field` (RFC 6901), the
/// row as the chart's data holds it once resolved.
fn row_pointer(path: &str) -> Option<String> {
    let rest = path.strip_prefix("rows[")?;
    let (row, field) = rest.split_once("].")?;
    let row: usize = row.parse().ok()?;
    Some(format!(
        "/data/inline/{row}/{}",
        field.replace('~', "~0").replace('/', "~1")
    ))
}

pub fn diagnostics_of(g: &Geometry, id: &str, line: Option<usize>, out: &mut Vec<Diagnostic>) {
    for c in &g.checks {
        let mut d = Diagnostic::new(
            level_name(c.level),
            &format!("chart.{}", c.kind),
            c.message.clone(),
            // A check about the chart as a whole sits at the block's root, as the path
            // grammar says; `details.chartId` names which chart (TYP-53).
            c.path.clone().unwrap_or_else(|| "chart".to_owned()),
        )
        .with_location(line, "chart");
        if let Some(fix) = &c.fix {
            d = d.fix(fix.clone());
        }
        let mut details = json!({"chartId": id, "width": g.width, "check": c});
        // A check on one source row points at that row as written, for editors (ARC-08).
        if let Some(pointer) = c.path.as_deref().and_then(row_pointer) {
            details["path"] = json!(pointer);
        }
        d.details = Some(details);
        if !out
            .iter()
            .any(|e| e.code == d.code && e.message == d.message)
        {
            out.push(d);
        }
    }
    if let Some(reason) = &g.failure
        && !out.iter().any(|e| e.code == "chart.failed")
    {
        let mut d = Diagnostic::new("error", "chart.failed", reason.clone(), "chart")
            .with_location(line, "chart");
        d.details = Some(json!({"chartId": id}));
        out.push(d);
    }
}
