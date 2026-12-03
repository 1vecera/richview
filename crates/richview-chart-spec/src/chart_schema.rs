//! JSON Schema for the standalone chart block, derived from the registry.
use crate::registry::{self, Ty};
use serde_json::{Value, json};

fn value_schema(ty: Ty) -> Value {
    match ty {
        Ty::Text | Ty::Markdown | Ty::Column | Ty::Color | Ty::File | Ty::Url | Ty::Date => {
            json!({"type":"string"})
        }
        Ty::Number => json!({"type":"number"}),
        Ty::Integer => json!({"type":"integer"}),
        Ty::Digits => json!({"type":"integer", "minimum":2, "maximum":6}),
        Ty::Decimals => json!({"type":"integer", "minimum":0, "maximum":6}),
        Ty::Bool => json!({"type":"boolean"}),
        Ty::OneOf(words) => json!({"type":"string", "enum":words}),
        Ty::List(item) => json!({"type":"array", "items":value_schema(*item)}),
        Ty::Map | Ty::Data => json!({"type":"object"}),
        Ty::Scalar => json!({"type":["string", "number", "boolean"]}),
        Ty::NumberOrText => json!({"type":["number", "string"]}),
        Ty::Ratio => json!({"type":["number", "string"]}),
        Ty::ChartType => {
            json!({"type":"string", "enum":registry::CHART_TYPES.iter().map(|t| t.name).collect::<Vec<_>>()})
        }
        Ty::Any => json!({}),
        Ty::Either(a, b) => json!({"anyOf":[value_schema(*a), value_schema(*b)]}),
    }
}

fn insert_field(root: &mut Value, path: &str, ty: Ty, required: bool, summary: &str) {
    let (part, rest) = path
        .split_once('.')
        .map_or((path, None), |(a, b)| (a, Some(b)));
    let (name, array) = part
        .strip_suffix("[n]")
        .map_or((part, false), |n| (n, true));
    let object = root.as_object_mut().expect("schema object");
    let properties = object
        .entry("properties")
        .or_insert_with(|| json!({}))
        .as_object_mut()
        .unwrap();
    let child = properties.entry(name).or_insert_with(|| {
        if array {
            json!({"type":"array", "items":{"type":"object"}})
        } else {
            json!({"type":"object"})
        }
    });
    if let Some(rest) = rest {
        let parent = if array { &mut child["items"] } else { child };
        insert_field(parent, rest, ty, required, summary);
    } else {
        let mut schema = value_schema(ty);
        schema["description"] = json!(summary);
        *child = schema;
        if required {
            let required = object
                .entry("required")
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .unwrap();
            required.push(json!(name));
        }
    }
}

/// The package's version 1 chart schema, generated from the chart registry.
pub fn json_schema() -> Value {
    let mut schema = json!({"$schema":"https://json-schema.org/draft/2020-12/schema", "title":"RichView chart", "type":"object"});
    let chart = registry::CHART;
    for field in chart.fields {
        // Package data is supplied separately and a missing title gets an info diagnostic.
        let required = field.required && field.path != "title" && field.path != "data";
        insert_field(&mut schema, field.path, field.ty, required, field.summary);
    }
    let encodings = &schema["properties"]["encoding"]["properties"];
    let branches: Vec<Value> = registry::CHART_TYPES
        .iter()
        .map(|chart| {
            let properties: serde_json::Map<String, Value> = chart
                .encodings
                .iter()
                .map(|&channel| {
                    let field = encodings
                        .get(channel)
                        .unwrap_or_else(|| panic!("missing schema for encoding.{channel}"));
                    (channel.to_owned(), field.clone())
                })
                .collect();
            json!({
                "required": ["type"],
                "properties": {
                    "type": {"const": chart.name},
                    "encoding": {
                        "type": "object",
                        "properties": properties,
                        "required": chart.required,
                        "additionalProperties": false
                    }
                }
            })
        })
        .collect();
    schema["oneOf"] = json!(branches);
    let presets = crate::theme::preset_names();
    let step = json!({"enum":crate::theme::STEPS});
    let mut properties = serde_json::Map::new();
    properties.insert("preset".into(), json!({"enum":presets}));
    properties.insert("colors".into(), json!({"type":"object", "properties":{"brand":{"type":"string"}, "secondary":{"type":"string"}, "background":{"type":"string"}}, "additionalProperties":false}));
    for key in crate::theme::SETTINGS {
        properties.insert(key.into(), step.clone());
    }
    schema["properties"]["v"] = json!({"const":1});
    schema["properties"]["theme"] = json!({"oneOf":[{"enum":presets}, {"type":"object", "properties":properties, "additionalProperties":false}]});
    schema
}
