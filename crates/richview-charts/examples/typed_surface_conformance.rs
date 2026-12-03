//! Run the generated chart builders against their primary docs fixtures.
use richview_charts::Table;
use serde_json::Value;
use std::{env, fs, path::Path};

#[path = "support/builder_examples.rs"]
mod examples;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = env::args_os().nth(1).ok_or("Pass a fixture directory")?;
    let directory = Path::new(&directory);
    let kinds: Vec<String> = serde_json::from_slice(&fs::read(directory.join("types.json"))?)?;
    for kind in kinds {
        let fixture: Value =
            serde_json::from_slice(&fs::read(directory.join(format!("{kind}.json")))?)?;
        let table = Table::from_rows(serde_json::from_value(fixture["rows"].clone())?)
            .map_err(|diagnostics| format!("{kind}: {diagnostics:?}"))?;
        let chart = examples::build(&kind, &table);
        if chart.spec() != fixture["spec"] {
            return Err(format!("{kind}: produced a different spec from its docs example").into());
        }
        chart
            .validate()
            .map_err(|diagnostics| format!("{kind}: {diagnostics:?}"))?;
        println!("{kind}: compiled, matched the spec and validated");
    }
    Ok(())
}
