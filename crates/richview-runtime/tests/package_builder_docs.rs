//! The native builder test fixtures are the report renderer's real docs inputs.
use richview_core::CHART_TYPES;
use std::{fs, path::Path};

#[path = "../examples/support/package_docs.rs"]
mod package_docs;

#[test]
fn rust_builder_fixtures_match_the_primary_docs() {
    let output = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../richview-charts/tests/fixtures/builder-docs.json");
    let entries = CHART_TYPES
        .iter()
        .map(|&kind| {
            let (_, fixture) = package_docs::load(kind).unwrap();
            format!("  {kind:?}: {fixture}")
        })
        .collect::<Vec<_>>();
    let fixtures = format!("{{\n{}\n}}\n", entries.join(",\n"));
    if std::env::var_os("RICHVIEW_BLESS").is_some() {
        fs::create_dir_all(output.parent().unwrap()).unwrap();
        fs::write(output, fixtures).unwrap();
    } else {
        assert_eq!(
            fs::read_to_string(output).unwrap(),
            fixtures,
            "Run RICHVIEW_BLESS=1 cargo test -p richview-runtime --test package_builder_docs"
        );
    }
}
