//! The checked-in schema follows the chart registry.
#[test]
fn schema_matches_registry() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../packages/charts-js/schema/chart.v1.schema.json");
    let mut expected = serde_json::to_string_pretty(&richview_chart_spec::json_schema()).unwrap();
    expected.push('\n');
    if std::env::var_os("RICHVIEW_BLESS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, expected).unwrap();
    } else {
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            expected,
            "chart schema is stale; run with RICHVIEW_BLESS=1"
        );
    }
}
