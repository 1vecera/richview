//! Write a line chart as self-contained interactive HTML or PNG.
use richview_charts::{Diagnostic, Format, Table, line};
use serde_json::json;
use std::io::{self, Write};

fn main() -> Result<(), Vec<Diagnostic>> {
    let shares = Table::from_rows(vec![
        json!({"month": "2026-02", "share": 0.201234567}),
        json!({"month": "2026-03", "share": 0.287654321}),
        json!({"month": "2026-04", "share": 0.31}),
    ])?;
    let chart = line(&shares)
        .x("month")
        .y("share")
        .y_axis(|axis| axis.format(Format::Percent))
        .title("Ticket share rose through April");
    if std::env::args().nth(1).as_deref() == Some("--png") {
        io::stdout()
            .write_all(&chart.to_png(800.0)?)
            .map_err(|error| {
                vec![Diagnostic::new(
                    "error",
                    "chart.failed",
                    error.to_string(),
                    "chart",
                )]
            })?;
    } else {
        print!("{}", chart.to_html()?);
    }
    Ok(())
}
