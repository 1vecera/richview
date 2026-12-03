//! Native charts produce the shared binding fixtures exactly at 800 CSS pixels.
use richview_charts::{Chart, Column, ColumnValues, Format, Step, Table, Theme, line};
use serde_json::{Value, json};
use std::path::PathBuf;

fn fixture(name: &str, file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/charts")
        .join(name)
        .join(file)
}

fn read(name: &str, file: &str) -> Value {
    serde_json::from_slice(&std::fs::read(fixture(name, file)).unwrap()).unwrap()
}

fn chart(name: &str) -> Chart<'static> {
    let rows = serde_json::from_value(read(name, "data.json")).unwrap();
    Chart::from_spec(read(name, "spec.json"), Table::from_rows(rows).unwrap())
}

fn check(name: &str, file: &str, bytes: &str) {
    let path = fixture(name, file);
    if std::env::var_os("RICHVIEW_BLESS").is_some() {
        std::fs::write(path, bytes).unwrap();
    } else {
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            bytes,
            "{name}/{file}"
        );
    }
}

#[test]
fn shared_fixtures() {
    for name in ["line", "bar", "scatter"] {
        let chart = chart(name);
        let diagnostics = chart.validate().unwrap_or_else(|d| panic!("{name}: {d:?}"));
        let svg = chart.to_svg(800.0).unwrap();
        assert!(svg.starts_with("<svg"));
        check(
            name,
            "diagnostics.json",
            &(serde_json::to_string_pretty(&diagnostics).unwrap() + "\n"),
        );
        check(name, "chart.svg", &svg);
    }
}

#[test]
fn builder_matches_the_versioned_spec() {
    let rows = serde_json::from_value(read("line", "data.json")).unwrap();
    let table = Table::from_rows(rows).unwrap();
    let chart = line(&table)
        .x("date")
        .y("share")
        .color("country")
        .title("CZ leads since March")
        .y_axis(|y| y.format(Format::Percent).label("Share"))
        .highlight(["CZ"])
        .note(
            "Price cut",
            [("date", json!("2026-03-01")), ("share", json!(0.288))],
        )
        .rule_y(0.25, "Target")
        .theme(
            Theme::preset("midnight")
                .brand("oklch(0.55 0.24 264)")
                .text_size(Step::Large),
        );
    assert_eq!(chart.spec(), read("line", "spec.json"));
}

#[test]
fn prepared_data_uses_reader_precision_and_has_no_preformatted_readouts() {
    let prepared = serde_json::to_value(chart("line").prepared().unwrap()).unwrap();
    assert_eq!(prepared["v"], 1);
    let at = &prepared["payload"]["block"]["annotations"][0]["at"];
    assert_eq!(at["date"], "2026-03-01");
    assert_eq!(at["share"], json!(0.288));
    assert!(prepared["payload"].get("text").is_none());
    assert!(!prepared.to_string().contains("0.287654321"));
    assert!(!prepared.to_string().contains("0.201234567"));

    let mut spec = read("line", "spec.json");
    spec["annotations"][0]["at"]["date"] = json!("2020-01-01");
    let rows = serde_json::from_value(read("line", "data.json")).unwrap();
    let chart = Chart::from_spec(spec, Table::from_rows(rows).unwrap());
    assert!(chart.validate().unwrap().iter().any(|d| {
        d.code == "chart.unresolved-annotation"
            && d.path == "chart.annotations[0]"
            && d.message == "Annotation 1 matches no position on this chart"
    }));
}

#[test]
fn typed_timestamps_use_the_calendar_axis() {
    let table = Table::from_columns(vec![
        Column {
            name: "instant".to_owned(),
            values: ColumnValues::TimestampMillis(vec![Some(-1), Some(3_600_000)]),
        },
        Column {
            name: "score".to_owned(),
            values: ColumnValues::Integer(vec![Some(12), Some(44)]),
        },
    ])
    .unwrap();
    let chart = line(&table).title("Two hours").x("instant").y("score");
    let prepared = serde_json::to_value(chart.prepared().unwrap()).unwrap();
    assert_eq!(
        prepared["payload"]["rows"][0][0],
        "1969-12-31T23:59:59.999Z"
    );
    assert_eq!(
        prepared["payload"]["rows"][1][0],
        "1970-01-01T01:00:00.000Z"
    );
    assert!(
        !prepared["payload"]["quant"]
            .as_object()
            .unwrap()
            .contains_key("instant")
    );
}

#[test]
fn display_locale_flows_into_the_projected_chart() {
    let chart = chart("line").locale("cs-CZ");
    let payload = serde_json::to_value(chart.prepared().unwrap()).unwrap();
    assert_eq!(payload["payload"]["lang"], "cs-CZ");
    assert!(chart.to_svg(800.0).unwrap().contains("20,1"));
    let invalid = chart.locale("en-US<");
    assert!(
        invalid
            .prepared()
            .unwrap_err()
            .iter()
            .any(|d| d.path == "options.locale")
    );
}

#[test]
fn svg_fits_the_outer_width_and_draws_the_caption() {
    let svg = chart("line")
        .theme(Theme::preset("sleek"))
        .title("Sales < forecast")
        .subtitle("CZ & SK")
        .to_svg(800.0)
        .unwrap();
    assert!(svg.contains(" width=\"800.00\""));
    assert!(svg.contains("<svg x=\"15\""));
    assert!(svg.contains(">Sales &lt; forecast</text>"));
    assert!(svg.contains(">CZ &amp; SK</text>"));
    assert!(svg.contains("data:font/woff2;base64,"));
    assert!(svg.contains("SIL OPEN FONT LICENSE"));
    let external = chart("line").embed_fonts(false).to_svg(800.0).unwrap();
    assert!(!external.contains("@font-face"));
}

#[test]
fn png_draws_the_caption_with_the_bundled_face() {
    let bytes = chart("line").embed_fonts(false).to_png(800.0).unwrap();
    let image = resvg::tiny_skia::Pixmap::decode_png(&bytes).unwrap();
    let background = image.pixel(0, 0).unwrap();
    assert!(
        image.pixels()[..1600 * 64]
            .iter()
            .any(|pixel| *pixel != background)
    );
}

#[test]
fn png_scales_both_dimensions_after_layout() {
    let chart = chart("line");
    let default = chart.to_png(800.0).unwrap();
    let scaled = chart.to_png_scaled(800.0, 1.5).unwrap();
    for (bytes, expected) in [(default, (1600, 901)), (scaled, (1200, 676))] {
        let image = resvg::tiny_skia::Pixmap::decode_png(&bytes).unwrap();
        assert_eq!((image.width(), image.height()), expected);
    }
}

#[test]
fn png_reports_the_raster_size_limit() {
    let mut spec = read("line", "spec.json");
    spec["style"]["ratio"] = json!(0.5);
    let rows = serde_json::from_value(read("line", "data.json")).unwrap();
    let chart = Chart::from_spec(spec, Table::from_rows(rows).unwrap());
    let Err(diagnostics) = chart.to_png_scaled(800.0, 5.0) else {
        panic!("Scaling the chart should exceed the raster size limit");
    };
    assert!(diagnostics.iter().any(|d| d.code == "chart.failed"
        && d.message.contains("The PNG limit is 16777216 pixels")
        && d.tag.as_deref() == Some("chart")));
    let diagnostics = chart.to_png_scaled(800.0, f64::NAN).unwrap_err();
    assert!(
        diagnostics
            .iter()
            .any(|d| d.code == "block.schema" && d.path == "options.scale")
    );
}
