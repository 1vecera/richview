//! Build, compare and validate the primary docs example of every registered chart type.
use richview_charts::{Table, interval};
use serde_json::json;

#[path = "support/docs.rs"]
mod docs;
#[path = "../examples/support/builder_examples.rs"]
mod examples;

#[test]
fn every_builder_matches_its_docs_spec() {
    let schema = richview_chart_spec::json_schema();
    let fixtures = docs::load_all();
    for item in schema["oneOf"].as_array().unwrap() {
        let kind = item["properties"]["type"]["const"].as_str().unwrap();
        let expected = &fixtures[kind]["spec"];
        let rows = serde_json::from_value(fixtures[kind]["rows"].clone()).unwrap();
        let table = Table::from_rows(rows).unwrap_or_else(|d| panic!("{kind}: {d:?}"));
        let chart = examples::build(kind, &table);
        assert_eq!(&chart.spec(), expected, "{kind}");
        chart.validate().unwrap_or_else(|d| panic!("{kind}: {d:?}"));
    }
}

#[test]
fn required_channels_are_validated_at_runtime() {
    let table = Table::from_rows(vec![json!({"when": "April", "low": 1})]).unwrap();
    let diagnostics = interval(&table)
        .title("An incomplete interval")
        .x("when")
        .lower("low")
        .validate()
        .unwrap_err();
    assert!(diagnostics.iter().any(|d| {
        d.path == "chart.encoding.upper" && d.level == "error" && d.tag.as_deref() == Some("chart")
    }));
}
