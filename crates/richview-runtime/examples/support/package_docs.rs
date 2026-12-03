//! Read the primary chart examples against the report's YAML profile.
use richview_core::yaml;
use serde_json::{Value, json};
use std::{fs, path::Path};

pub fn load(kind: &str) -> Result<(String, Value), Box<dyn std::error::Error>> {
    let source = format!("docs/public/charts/{kind}.md");
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(&source);
    let doc = fs::read_to_string(path)?;
    let (before, code) = doc
        .split_once("\n```chart\n")
        .ok_or("missing chart example")?;
    let (body, _) = code.split_once("\n```").ok_or("unclosed chart example")?;
    let Value::Object(mut spec) =
        yaml::from_str(body).map_err(|error| format!("{kind}: {error}"))?
    else {
        return Err(format!("{kind}: chart is not a mapping").into());
    };
    if spec["type"].as_str() != Some(kind) {
        return Err(format!("{kind}: primary example has type {}", spec["type"]).into());
    }
    let rows = match spec.remove("data") {
        Some(data) => data["inline"]
            .as_array()
            .ok_or_else(|| format!("{kind}: chart example does not use inline data"))?
            .clone(),
        None if spec.contains_key("nodes") => Vec::new(),
        None => return Err(format!("{kind}: primary example has no data").into()),
    };
    spec.insert("v".into(), json!(1));
    let fixture = json!({
        "kind": kind,
        "source": source,
        "line": before.lines().count() + 2,
        "spec": spec,
        "rows": rows,
    });
    Ok((body.to_owned(), fixture))
}
