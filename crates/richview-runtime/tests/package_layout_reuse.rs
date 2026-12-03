//! The measured mount and the ordinary runtime agree on the docs cohort and textual bindings.
use richview_chart::geometry::Geometry;
use richview_chart::{hit, layout::canvas_draw_scale};
use richview_chart_spec::{PrepareOptions, Table, check_mount, draw_mount, prepare};
use richview_core::CHART_TYPES;
use richview_runtime::{data, payload::Chart};
use serde_json::{Value, json};

#[path = "../examples/support/package_docs.rs"]
mod package_docs;

fn reader(chart: &Chart, geometry: &Geometry, pointer: Option<[f64; 2]>) -> Value {
    let hover = pointer
        .and_then(|point| hit::at(geometry, point))
        .and_then(|target| geometry.observation(target.panel, target.observation))
        .map(|observation| json!(&*observation.readout));
    let keys: Vec<_> = hit::order(geometry)
        .into_iter()
        .map(|target| hit::announce(geometry, target))
        .collect();
    let series: Vec<_> = geometry
        .series
        .iter()
        .map(|series| (&series.key, &series.name))
        .collect();
    let legend: Vec<_> = geometry
        .legend
        .iter()
        .flat_map(|legend| legend.entries.iter())
        .map(|&index| &geometry.series[index].name)
        .collect();
    json!({"hover": hover, "keys": keys, "series": series, "legend": legend,
        "accessibleName": chart.accessible_name(geometry)})
}

fn compare_mount(
    spec: &Value,
    table: &Table,
    options: &PrepareOptions,
    dpr: f64,
    case: &str,
) -> bool {
    let width = 800.0;
    let checked = check_mount(spec, Some(table), options).unwrap();
    let ordinary = prepare(
        spec,
        Some(table),
        &PrepareOptions {
            width: width + 2.0 * checked.inset(),
            ..options.clone()
        },
    )
    .unwrap();
    let scale = canvas_draw_scale(width, dpr);
    let candidate = draw_mount(checked, options, width, scale).unwrap();
    let seeded = candidate.layout.is_some();
    let (ordinary_payload, ordinary_diagnostics) = ordinary.prepared.into_parts().unwrap();
    let (candidate_payload, candidate_diagnostics) = candidate.prepared.into_parts().unwrap();
    assert_eq!(ordinary_diagnostics, candidate_diagnostics, "{case}");
    let mut before = Chart::from_package_columns(ordinary_payload, None).unwrap();
    let mut after = Chart::from_package_columns(candidate_payload, candidate.columns).unwrap();
    before.set_canvas_dpr(dpr);
    after.set_canvas_dpr(dpr);
    after.set_mount_layout(candidate.layout, scale);
    assert_eq!(before.shown_rows(), after.shown_rows(), "{case}");
    let expected_table = data::table(&before);
    let actual_table = data::table(&after);
    assert_eq!(expected_table.header, actual_table.header, "{case}");
    assert_eq!(expected_table.numeric, actual_table.numeric, "{case}");
    assert_eq!(expected_table.rows, actual_table.rows, "{case}");
    assert_eq!(data::csv(&before), data::csv(&after), "{case}");

    for view_width in [width, 673.0] {
        let expected = before.geometry(view_width, &[], None);
        let actual = after.geometry(view_width, &[], None);
        let pointer = hit::order(&expected).into_iter().find_map(|target| {
            let at = expected.observation(target.panel, target.observation)?.at;
            hit::at(&expected, at).map(|_| at)
        });
        assert_eq!(
            reader(&before, &expected, pointer),
            reader(&after, &actual, pointer),
            "{case} / {view_width}px"
        );
        assert!(expected == actual, "{case} / {view_width}px geometry");
    }
    seeded
}

#[test]
fn measured_mount_reuse_matches_the_docs_in_each_preset() {
    for &kind in CHART_TYPES {
        let (_, fixture) = package_docs::load(kind).unwrap();
        let rows = serde_json::from_value(fixture["rows"].clone()).unwrap();
        let table = Table::from_rows(rows).unwrap();
        let fallback = matches!(
            kind,
            "line"
                | "band"
                | "candlestick"
                | "ohlc"
                | "sunburst"
                | "dotplot"
                | "hexbin"
                | "strip"
                | "splom"
                | "contour"
                | "surface"
                | "scatter3d"
        );
        for preset in [
            "sleek",
            "air",
            "scientific",
            "brutalist",
            "hand-drawn",
            "midnight",
            "ledger",
            "meadow",
            "signal",
            "chalk",
        ] {
            let options = PrepareOptions {
                theme: Some(json!({"preset":preset})),
                ..PrepareOptions::default()
            };
            for dpr in [1.0, 1.25, 2.0] {
                let case = format!("{kind} / {preset} / {dpr}×");
                assert_eq!(
                    compare_mount(&fixture["spec"], &table, &options, dpr, &case),
                    !fallback,
                    "{case} seed eligibility"
                );
            }
        }
    }
}

#[test]
fn measured_mount_reuse_preserves_integer_keys_and_control_state() {
    let table = Table::from_rows(vec![
        json!({"x":1,"v":1,"name":"A"}),
        json!({"x":2,"v":2,"name":"B"}),
    ])
    .unwrap();
    let options = PrepareOptions::default();
    for (name, spec) in [
        (
            "scatter numeric color",
            json!({"type":"scatter", "title":"Integer keys", "encoding":{"x":"x","y":"v","color":"v"}}),
        ),
        (
            "scatter same measured field and color",
            json!({"type":"scatter", "title":"Integer keys", "encoding":{"x":"v","y":"v","color":"v"}}),
        ),
        (
            "scatter numeric facet",
            json!({"type":"scatter", "title":"Integer keys", "encoding":{"x":"x","y":"v","facet":"v"}}),
        ),
        (
            "bar numeric category",
            json!({"type":"bar", "title":"Integer keys", "encoding":{"x":"v","y":"v"}}),
        ),
        (
            "controlled scatter",
            json!({"type":"scatter", "title":"Filtered", "encoding":{"x":"x","y":"v"},
            "controls":[{"id":"name","kind":"filter","field":"name","options":["A","B"]}]}),
        ),
    ] {
        assert!(
            !compare_mount(&spec, &table, &options, 1.25, name),
            "{name} used a seed"
        );
    }
}
