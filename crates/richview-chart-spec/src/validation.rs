//! Cross-field checks shared by report charts and the standalone chart spec.
use crate::Diagnostic;
use serde_json::Value;

/// A JSON pointer from the chart engine's option checks in the path grammar (TYP-53):
/// `/data/inline/3/lower` is `data.inline[3].lower`.
pub fn pointer_path(pointer: &str) -> String {
    let mut path = String::new();
    for part in pointer.split('/').filter(|part| !part.is_empty()) {
        let part = part.replace("~1", "/").replace("~0", "~");
        if part.bytes().all(|b| b.is_ascii_digit()) {
            path.push_str(&format!("[{part}]"));
        } else {
            if !path.is_empty() {
                path.push('.');
            }
            path.push_str(&part);
        }
    }
    path
}

/// Problems with `highlight` as `(path, message)` pairs. Only the shape is checked here:
/// the column must exist when inline rows are present (CSV/JSON columns are known only to the
/// host), and values that match no row highlight nothing; the chart warns for them
/// (`chart.unresolved-highlight`). Line, area, bar, lollipop and scatter charts take a
/// highlight (TYP-78).
/// The chart types that draw a `highlight` (TYP-78).
const HIGHLIGHT_TYPES: [&str; 5] = ["line", "area", "bar", "lollipop", "scatter"];

fn highlight_issues(
    highlight: &Value,
    chart_type: Option<&str>,
    inline: Option<&[Value]>,
) -> Vec<(String, String)> {
    let mut issues = vec![];
    let mut add = |key: &str, message: String| {
        let path = if key.is_empty() {
            "highlight".to_owned()
        } else {
            format!("highlight.{key}")
        };
        issues.push((path, message));
    };
    let Some(map) = highlight.as_object() else {
        add(
            "",
            "expected a mapping such as {by: field, include: [value], priority: [value]}".into(),
        );
        return issues;
    };
    if let Some(kind) = chart_type
        && !HIGHLIGHT_TYPES.contains(&kind)
    {
        add(
            "",
            "highlights require type: line, area, bar, lollipop or scatter".into(),
        );
    }
    for key in map
        .keys()
        .filter(|key| !["by", "include", "priority", "mute"].contains(&key.as_str()))
    {
        add(
            key,
            "unknown key; expected by, include, priority or mute".into(),
        );
    }
    if map.get("mute").is_some_and(|mute| !mute.is_boolean()) {
        add("mute", "expected true or false".into());
    }
    match map.get("by") {
        None => add(
            "by",
            "required: name the column whose values `include` matches".into(),
        ),
        Some(Value::String(field)) if !field.is_empty() => {
            if let Some(rows) = inline.filter(|rows| !rows.is_empty()) {
                let mut columns: Vec<&str> = rows
                    .iter()
                    .filter_map(Value::as_object)
                    .flat_map(|row| row.keys().map(String::as_str))
                    .collect();
                columns.sort_unstable();
                columns.dedup();
                if !columns.contains(&field.as_str()) {
                    let shown = columns
                        .iter()
                        .take(8)
                        .copied()
                        .collect::<Vec<_>>()
                        .join(", ");
                    add(
                        "by",
                        format!(
                            "no column '{field}' in the inline data; columns: {shown}{}",
                            if columns.len() > 8 { ", ..." } else { "" }
                        ),
                    );
                }
            }
        }
        Some(_) => add("by", "expected a non-empty field-name string".into()),
    }
    for key in ["include", "priority"] {
        match map.get(key) {
            None if key == "include" => add(
                key,
                "required: list the values to label, for example [\"Alpha\", \"Beta\"]".into(),
            ),
            None => {}
            Some(Value::Array(values)) => {
                if values.iter().any(|value| {
                    !matches!(value, Value::String(_) | Value::Number(_) | Value::Bool(_))
                }) {
                    add(key, "expected an array of strings or numbers".into());
                } else if key == "include" && values.is_empty() {
                    add(key, "expected at least one value to highlight".into());
                }
            }
            Some(_) => add(key, "expected an array of strings or numbers".into()),
        }
    }
    issues
}

/// The encoding a flow written as `nodes` and `edges` reads its Table rows by.
fn flow_encoding(rows: &[Value]) -> Value {
    let has = |key: &str| rows.iter().any(|r| r.get(key).is_some());
    let mut encoding = serde_json::Map::new();
    encoding.insert("label".into(), "step".into());
    if has("from") {
        encoding.insert("source".into(), "from".into());
        encoding.insert("target".into(), "to".into());
    }
    if has("label") {
        encoding.insert("y".into(), "label".into());
    }
    Value::Object(encoding)
}

/// A flow chart written as `nodes` and `edges` brings its own data: one Table row per card and
/// per edge, read through a fixed encoding (FEA-CH-76). A block that also gives `data` or
/// `encoding` is left as written, and validation names the clash.
pub fn flow_rows(value: &mut Value) {
    let Some(map) = value.as_object() else {
        return;
    };
    if map.get("type").and_then(Value::as_str) != Some("flow")
        || !map.contains_key("nodes")
        || map.contains_key("data")
        || map.contains_key("encoding")
    {
        return;
    }
    let Some(rows) = richview_chart::layout::flow_table_rows(value) else {
        return;
    };
    let encoding = flow_encoding(&rows);
    if let Some(map) = value.as_object_mut() {
        map.insert("data".into(), serde_json::json!({ "inline": rows }));
        map.insert("encoding".into(), encoding);
    }
}

/// `a` or `an` before a chart type's name: "an interval chart".
fn article(name: &str) -> &'static str {
    if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// Whether a row set holds only flat rows, as the index of the first row that is not and the
/// message to show. A row is a mapping of text, finite numbers, `true`/`false` and null; a nested
/// mapping or list is not data a table or chart can read (TYP-38).
pub fn flat_rows_problem(rows: &[Value]) -> Option<(usize, String)> {
    for (index, row) in rows.iter().enumerate() {
        let number = index + 1;
        let Value::Object(row) = row else {
            return Some((
                index,
                format!(
                    "Row {number} is not a mapping of column names to values. Write each row as key: value pairs."
                ),
            ));
        };
        for (key, value) in row {
            let kind = match value {
                Value::Array(_) => "a list",
                Value::Object(_) => "a mapping",
                _ => continue,
            };
            return Some((
                index,
                format!(
                    "Row {number}, key '{key}' holds {kind}. Rows hold only text, numbers, true, false or null; flatten it into separate columns."
                ),
            ));
        }
    }
    None
}

/// Chart block rules that cannot be expressed as a field type.
pub fn block_issues(
    value: &Value,
    line: Option<usize>,
    require_data: bool,
    inline: Option<&[Value]>,
) -> Vec<Diagnostic> {
    let Some(map) = value.as_object() else {
        return vec![
            Diagnostic::new(
                "error",
                "block.type",
                "chart block must be a YAML mapping",
                "chart",
            )
            .with_location(line, "chart"),
        ];
    };
    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    let mut issue = |key: &str, msg: &str| {
        let path = format!("chart.{key}");
        if !diagnostics.iter().any(|d| d.path == path) {
            diagnostics.push(
                Diagnostic::new("error", "block.schema", format!("{path}: {msg}"), path)
                    .with_location(line, "chart"),
            );
        }
    };
    for key in ["title", "subtitle"] {
        if map.get(key).is_some_and(|value| !value.is_string()) {
            issue(key, "expected a string");
        }
    }
    if !map
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|kind| crate::registry::chart_type(kind).is_some())
    {
        let types: Vec<_> = crate::registry::CHART_TYPES
            .iter()
            .map(|chart| chart.name)
            .collect();
        let (last, rest) = types.split_last().expect("chart types");
        issue("type", &format!("expected {} or {last}", rest.join(", ")));
    }
    let flow = map.get("type").and_then(Value::as_str) == Some("flow");
    for key in ["nodes", "edges", "groups", "direction"] {
        if map.contains_key(key) && !flow {
            issue(key, &format!("only a flow chart takes {key}"));
        }
    }
    if flow && map.contains_key("nodes") {
        let rows = map
            .get("data")
            .and_then(|d| d.get("inline"))
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        if map.get("encoding") != Some(&flow_encoding(rows)) {
            issue(
                "nodes",
                "a flow is written as nodes and edges or drawn from data through encoding; keep one",
            );
        }
    } else if flow && map.contains_key("edges") {
        issue("edges", "edges join nodes; write the cards under nodes");
    }
    if require_data && !map.get("data").is_some_and(Value::is_object) {
        issue("data", "expected an inline or referenced data mapping");
    }
    if !map.get("encoding").is_some_and(Value::is_object) {
        issue("encoding", "expected data-channel mapping");
    }
    if let (Some(encoding), Some(kind)) = (
        map.get("encoding").and_then(Value::as_object),
        map.get("type")
            .and_then(Value::as_str)
            .and_then(crate::registry::chart_type),
    ) {
        // The channel matrix of the type (TYP-14): required channels, and no others.
        for channel in kind.required {
            if !encoding.contains_key(*channel) {
                issue(
                    &format!("encoding.{channel}"),
                    &format!(
                        "{} {} chart needs this channel",
                        article(kind.name),
                        kind.name
                    ),
                );
            }
        }
        for channel in encoding.keys() {
            if !kind.encodings.contains(&channel.as_str()) {
                // A channel few types read names them, so the author can pick the type
                // the data asks for (`lower` belongs to an interval, not a line).
                let readers: Vec<&str> = crate::registry::CHART_TYPES
                    .iter()
                    .filter(|t| t.encodings.contains(&channel.as_str()))
                    .map(|t| t.name)
                    .collect();
                let read_by = match readers.as_slice() {
                    [] => String::new(),
                    [one] => format!("; {channel} is read by {one} charts"),
                    [init @ .., last] if readers.len() <= 5 => {
                        format!(
                            "; {channel} is read by {} and {last} charts",
                            init.join(", ")
                        )
                    }
                    _ => String::new(),
                };
                issue(
                    &format!("encoding.{channel}"),
                    &format!(
                        "{} {} chart takes {}{read_by}",
                        article(kind.name),
                        kind.name,
                        kind.encodings.join(", ")
                    ),
                );
            }
        }
    }
    if let Some(encoding) = map.get("encoding").and_then(Value::as_object) {
        for channel in [
            "x", "y", "lower", "upper", "color", "size", "label", "facet",
        ] {
            if encoding
                .get(channel)
                .is_some_and(|value| !value.is_string())
            {
                issue(
                    &format!("encoding.{channel}"),
                    "expected a field-name string",
                );
            }
        }
    }
    if let Some(highlight) = map.get("highlight") {
        for (path, message) in highlight_issues(
            highlight,
            map.get("type").and_then(Value::as_str),
            inline.or_else(|| {
                value
                    .pointer("/data/inline")
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
            }),
        ) {
            issue(&path, &message);
        }
    }
    if map.get("stack").and_then(Value::as_bool) == Some(true) {
        let kind = map.get("type").and_then(Value::as_str);
        if !matches!(kind, Some("bar" | "area")) {
            issue("stack", "stacking needs type: bar or area");
        } else if !map["encoding"].get("color").is_some_and(Value::is_string) {
            issue("stack", "stacking needs encoding.color to name the series");
        }
    }
    if map.get("type").and_then(Value::as_str) == Some("histogram") {
        if let Err(error) = richview_chart::rmd_render::histogram_options(value) {
            issue(&pointer_path(&error.path), &error.message);
        }
    } else if map.contains_key("binning") {
        issue("binning", "binning options require type: histogram");
    }
    if map.get("type").and_then(Value::as_str) == Some("boxplot")
        && let Err(error) = richview_chart::rmd_render::boxplot_options(value)
    {
        issue(&pointer_path(&error.path), &error.message);
    }
    // Bounds on a type that reads none are the channel matrix's finding, which names
    // the types that read them.
    if map.get("type").and_then(Value::as_str) == Some("interval")
        && let Err(error) = richview_chart::rmd_render::interval_options(value)
    {
        issue(&pointer_path(&error.path), &error.message);
    }
    if let Some(axes) = map.get("axes") {
        if !axes.is_object() {
            issue("axes", "expected axis mapping");
        }
        for axis in ["x", "y", "color"] {
            if let Some(axis_spec) = axes.get(axis) {
                if !axis_spec.is_object() {
                    issue(&format!("axes.{axis}"), "expected axis options mapping");
                }
                if let Some(locale) = axis_spec.get("locale").and_then(Value::as_str)
                    && !["en-US", "en-GB", "cs-CZ", "de-DE", "ja-JP"].contains(&locale)
                {
                    issue(
                        &format!("axes.{axis}.locale"),
                        "supported locales: en-US, en-GB, cs-CZ, de-DE, ja-JP",
                    );
                }
                for key in ["label", "format", "unit", "locale"] {
                    if axis_spec.get(key).is_some_and(|v| !v.is_string()) {
                        issue(&format!("axes.{axis}.{key}"), "expected a string");
                    }
                }
            }
        }
        if let Some(y) = axes.get("y") {
            for key in ["min", "max"] {
                if y.get(key)
                    .is_some_and(|v| !v.as_f64().is_some_and(f64::is_finite))
                {
                    issue(&format!("axes.y.{key}"), "expected a number");
                }
            }
            if let (Some(lo), Some(hi)) = (
                y.get("min").and_then(Value::as_f64),
                y.get("max").and_then(Value::as_f64),
            ) && lo >= hi
            {
                issue("axes.y.min", "expected a value below axes.y.max");
            }
        }
    }
    if let Some(style) = map.get("style") {
        if let Some(points) = style.get("points") {
            let kind = map.get("type").and_then(Value::as_str);
            // The registry checks the mode vocabulary; this rule checks eligibility.
            if !matches!(kind, Some("line" | "area" | "scatter")) {
                issue(
                    "style.points",
                    "point modes require type: line, area or scatter",
                );
            } else if kind == Some("scatter") && points.as_str() != Some("all") {
                issue(
                    "style.points",
                    "scatter accepts all; omit points for the automatic policy",
                );
            }
        }
        if style.get("curve").is_some_and(|v| {
            !matches!(
                v.as_str(),
                Some("linear" | "monotone" | "step" | "step_before" | "step_after")
            )
        }) {
            issue(
                "style.curve",
                "expected linear, monotone, step, step_before or step_after",
            );
        }
        if style.get("curvature").is_some_and(|v| {
            !v.as_f64()
                .is_some_and(|n| n.is_finite() && (0.0..=1.0).contains(&n))
        }) {
            issue("style.curvature", "expected a number between 0 and 1");
        }
        if !style.is_object() {
            issue("style", "expected chart style mapping");
        }
        if style.get("palette").is_some_and(|v| {
            !matches!(
                v.as_str(),
                Some("sleek" | "air" | "scientific" | "brutalist" | "hand-drawn")
            )
        }) {
            issue(
                "style.palette",
                "expected sleek, air, scientific, brutalist or hand-drawn",
            );
        }
        if style
            .get("orientation")
            .is_some_and(|v| !matches!(v.as_str(), Some("auto" | "vertical" | "horizontal")))
        {
            issue("style.orientation", "expected auto, vertical or horizontal");
        }
        if style.get("ratio").is_some_and(|v| {
            !v.is_string() && !v.as_f64().is_some_and(|n| n > 0.0 && n.is_finite())
        }) {
            issue("style.ratio", "expected a positive number or W:H string");
        }
    }
    if let Some(annotations) = map.get("annotations") {
        if !annotations.as_array().is_some_and(|a| {
            a.iter().all(|a| {
                matches!(
                    a.get("kind").and_then(Value::as_str),
                    Some("point" | "range" | "line" | "band" | "text")
                )
            })
        }) {
            issue(
                "annotations",
                "expected point, range, line, band or text annotations",
            );
        }
        if let Some(annotations) = annotations.as_array() {
            for (index, annotation) in annotations.iter().enumerate() {
                let kind = annotation.get("kind").and_then(Value::as_str).unwrap_or("");
                let required: &[&str] = if matches!(kind, "range" | "band") {
                    &["from", "to"]
                } else {
                    &["at"]
                };
                for coordinate in required {
                    if !annotation
                        .get(*coordinate)
                        .and_then(Value::as_object)
                        .is_some_and(|m| m.values().all(|v| v.is_string() || v.is_number()))
                    {
                        issue(
                            &format!("annotations[{index}].{coordinate}"),
                            "expected a string/number coordinate mapping",
                        );
                    }
                }
                if annotation.get("text").is_some_and(|v| !v.is_string())
                    || matches!(kind, "point" | "text")
                        && !annotation.get("text").is_some_and(Value::is_string)
                {
                    issue(
                        &format!("annotations[{index}].text"),
                        "expected annotation text string",
                    );
                }
                if annotation.get("rotate").is_some() && kind != "text" {
                    issue(
                        &format!("annotations[{index}].rotate"),
                        "rotate applies to text annotations only",
                    );
                }
                if annotation.get("rotate").is_some_and(|v| !v.is_number()) {
                    issue(
                        &format!("annotations[{index}].rotate"),
                        "expected rotation number",
                    );
                }
            }
        }
    }
    diagnostics
}
