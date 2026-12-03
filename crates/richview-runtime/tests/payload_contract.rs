//! Core's row/grid JSON contract as the runtime reads it. The checked-in values are calculated
//! independently: x has native unit steps; y spans 87 hundredths with 47 steps per hundredth.
//! The derived fixture fixes a normalized grid's wire shape and its selected-state replay;
//! the individual layout codecs retain their own mathematical contracts.

use richview_core::document::{RenderOptions, ReportFolder, render};
use richview_runtime::payload::Chart;
use serde_json::{Value, json};

const ROWS_V1: &str = include_str!("fixtures/payload-rows-v1.json");

fn native_payload() -> String {
    let source = r#"```chart
{
  "type": "scatter", "title": "Measured values", "digits": 3,
  "encoding": {"x": "x", "y": "y"},
  "data": {"inline": [
    {"x": 100, "y": 0.1234},
    {"x": 101, "y": null},
    {"x": 102, "y": 0.9876}
  ]}
}
```
"#;
    payload_from_source(source)
}

fn payload_from_source(source: &str) -> String {
    let options = RenderOptions {
        report_folder: Some(ReportFolder {
            root: "payload-contract".into(),
            source: "report.rmd".into(),
            files: vec!["report.rmd".into()],
        }),
        ..Default::default()
    };
    let result = render(source, &options).expect("report renders");
    let html = result.html;
    assert!(
        html.contains("data-rv-payload>"),
        "diagnostics: {:?}",
        result.diagnostics
    );
    let start = html.find("data-rv-payload>").expect("embedded payload") + "data-rv-payload>".len();
    html[start..].split_once("</script>").unwrap().0.to_owned()
}

#[test]
fn selected_state_derived_grids_keep_their_wire_shape_and_drive_runtime_geometry() {
    // Both cohorts have exact quarter/half shares, in different orders. Recomputing from the
    // three-digit shown rows changes those shares; the exact-state record must cross the wire.
    let block = json!({
        "type": "pie", "title": "Ratios by cohort", "digits": 3,
        "encoding": {"x": "name", "y": "v"},
        "data": {"inline": [
            {"cohort": "North", "name": "A", "v": 1.2344},
            {"cohort": "North", "name": "B", "v": 2.4688},
            {"cohort": "North", "name": "C", "v": 1.2344},
            {"cohort": "South", "name": "A", "v": 1.2344},
            {"cohort": "South", "name": "B", "v": 1.2344},
            {"cohort": "South", "name": "C", "v": 2.4688}
        ]},
        "controls": [{"kind": "filter", "id": "cohort", "field": "cohort", "options": ["North", "South"]}]
    });
    let expected = json!([
        {"state": [0], "derived": [{"panel": 0, "key": "pie.angles", "value": {
            "grid": {"min": 0.0, "max": 1.0, "steps": 4095},
            "edges": [[0, 1024], [1024, 3071], [3071, 4095]]
        }}]},
        {"state": [1], "derived": [{"panel": 0, "key": "pie.angles", "value": {
            "grid": {"min": 0.0, "max": 1.0, "steps": 4095},
            "edges": [[0, 1024], [1024, 2048], [2048, 4095]]
        }}]}
    ]);
    let wire = payload_from_source(&format!("```chart\n{block}\n```\n"));
    let encoded: Value = serde_json::from_str(&wire).unwrap();
    let states = expected.as_array().unwrap();
    let mut chart = Chart::parse(&wire).unwrap();
    for wanted in states.iter().chain(states.iter().take(1)) {
        let state = &wanted["state"];
        let container = encoded["derived"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| &d["state"] == state)
            .expect("one exact-state container crosses the wire");
        let records: Vec<_> = container["derived"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["panel"] == 0 && d["key"] == "pie.angles")
            .collect();
        assert_eq!(
            json!({"state": container["state"], "derived": records}),
            *wanted
        );
        chart.set_state(serde_json::from_value(state.clone()).unwrap());
        for width in [640.0, 390.0] {
            let geometry = chart.geometry(width, &[], None);
            assert!(
                geometry.failure.is_none(),
                "{state}@{width}: {:?}",
                geometry.failure
            );
            let observations: Vec<_> = geometry
                .panels
                .iter()
                .flat_map(|p| &p.observations)
                .collect();
            assert_eq!(observations.len(), 3);
            for observation in observations {
                let edges = &wanted["derived"][0]["value"]["edges"][observation.series.unwrap()];
                let angle =
                    |at| edges[at].as_u64().unwrap() as f64 / 4095.0 * std::f64::consts::TAU;
                let wedge = observation.wedge.unwrap();
                assert_eq!(
                    wedge.start,
                    angle(0),
                    "{state}@{width}: start comes from the selected record"
                );
                assert_eq!(
                    wedge.end,
                    angle(1),
                    "{state}@{width}: end comes from the selected record"
                );
            }
        }
    }
}

#[test]
fn native_encoding_keeps_the_row_grid_wire_contract() {
    let actual: Value = serde_json::from_str(&native_payload()).unwrap();
    let expected: Value = serde_json::from_str(ROWS_V1).unwrap();
    for (key, value) in expected.as_object().unwrap() {
        assert_eq!(&actual[key], value, "payload field {key}");
    }
}

#[test]
fn runtime_decodes_grid_positions_and_reads_shown_values_without_filling_missing_cells() {
    // The fixed wire fixture also exercises runtime defaults without producer-only themes or
    // readout caches. The full native payload must produce the same reader-visible values.
    for (name, wire) in [
        ("v1 fixture", ROWS_V1.to_owned()),
        ("native", native_payload()),
    ] {
        let chart = Chart::parse(&wire).expect("runtime reads payload");
        assert_eq!(
            chart.payload.shown_rows(),
            vec![
                vec![json!(100), json!(0.123)],
                vec![json!(101), Value::Null],
                vec![json!(102), json!(0.988)]
            ],
            "{name}: table/CSV values"
        );
        assert_eq!(chart.objects.len(), 3, "{name}: missing row keeps its slot");
        assert_eq!(chart.objects[1], json!({"x": 101.0, "y": null}));
        for (row, x, y) in [
            (0, 100.0, 0.12340425531914893),
            (2, 102.0, 0.9876595744680852),
        ] {
            assert_eq!(
                chart.objects[row]["x"],
                json!(x),
                "{name}: native x position"
            );
            assert!(
                (chart.objects[row]["y"].as_f64().unwrap() - y).abs() < 1e-14,
                "{name}: y position comes from the grid, not shown values"
            );
        }
        for width in [640.0, 390.0] {
            let geometry = chart.geometry(width, &[], None);
            assert!(
                geometry.failure.is_none(),
                "{name}@{width}: {:?}",
                geometry.failure
            );
            let values: Vec<_> = geometry
                .panels
                .iter()
                .flat_map(|p| &p.observations)
                .map(|o| {
                    let read = |field| {
                        o.readout
                            .lines
                            .iter()
                            .find(|line| line.name == field)
                            .unwrap()
                            .value
                            .as_str()
                    };
                    (read("X"), read("Y"))
                })
                .collect();
            assert_eq!(
                values,
                [("100", "0.123"), ("102", "0.988")],
                "{name}@{width}: two observed marks, no missing-value mark or grid readout"
            );
        }
    }
}

#[test]
fn series_name_flag_crosses_the_payload_and_defaults_for_older_reports() {
    let wire = payload_from_source(
        r#"```chart
{"type":"line","title":"T","encoding":{"x":"x","y":"v","color":"group"},"data":{"inline":[{"x":1,"v":12,"group":"North"},{"x":1,"v":14,"group":"South"},{"x":2,"v":13,"group":"North"},{"x":2,"v":15,"group":"South"}]}}
```
"#,
    );
    let value: Value = serde_json::from_str(&wire).unwrap();
    assert!(value.get("text").is_none());
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/payload-series-rows-v1.json")).unwrap();
    let chart = Chart::parse(&wire).unwrap();
    let geometry = chart.geometry(640.0, &[], None);
    let lines = &geometry.panels[0].observations[0].readout.lines;
    let rows: Vec<_> = lines
        .iter()
        .map(|line| {
            json!({
                "name":line.name, "value":line.value, "derived":line.derived,
                "series":line.series, "names_series":line.names_series
            })
        })
        .collect();
    assert_eq!(rows, *expected.as_array().unwrap());
    assert_eq!(lines.iter().filter(|line| line.names_series).count(), 2);
    let old: richview_chart::payload::TextLine =
        serde_json::from_value(json!({"name":"Value","value":"12","derived":false,"series":0}))
            .unwrap();
    assert!(!old.names_series);
}

#[test]
fn line_readouts_replay_without_embedded_text() {
    for stack in [false, true] {
        let mut block = json!({
            "type":if stack { "area" } else { "line" }, "title":"Values", "digits":3,
            "encoding":{"x":"x", "y":"v", "color":"series", "detail":["detail"]},
            "data":{"inline":[
                {"x":1,"v":1.234,"series":"A","detail":2.345},
                {"x":1,"v":1.234,"series":"B","detail":3.456},
                {"x":1,"v":1.234,"series":"C","detail":4.567},
                {"x":2,"v":2.345,"series":"A","detail":5.678},
                {"x":2,"v":3.456,"series":"B","detail":6.789},
                {"x":2,"v":null,"series":"C","detail":7.891}
            ]}
        });
        if stack {
            block["stack"] = json!(true);
        }
        let wire = payload_from_source(&format!("```chart\n{block}\n```\n"));
        let mut payload: Value = serde_json::from_str(&wire).unwrap();
        assert_eq!(payload.get("text").is_some(), stack);
        let original = Chart::parse(&wire).unwrap();
        payload.as_object_mut().unwrap().remove("text");
        let replay = Chart::parse(&payload.to_string()).unwrap();
        for width in [390.0, 640.0] {
            let readouts = |chart: &Chart| {
                chart
                    .geometry(width, &[], None)
                    .panels
                    .into_iter()
                    .flat_map(|panel| panel.observations.into_iter().map(|o| (*o.readout).clone()))
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                readouts(&replay),
                readouts(&original),
                "stack={stack}, width={width}"
            );
            let actual = readouts(&replay);
            assert_eq!(actual[0].heading, "X 1");
            assert_eq!(
                actual[0]
                    .lines
                    .iter()
                    .map(|l| l.value.as_str())
                    .collect::<Vec<_>>(),
                if stack {
                    vec!["1.23", "1.23", "1.23", "3.7"]
                } else {
                    vec!["1.23", "1.23", "1.23"]
                }
            );
            assert_eq!(
                actual[1]
                    .lines
                    .iter()
                    .map(|l| l.value.as_str())
                    .collect::<Vec<_>>(),
                if stack {
                    vec!["2.35", "3.46", "No observation", "5.8"]
                } else {
                    vec!["2.35", "3.46", "No observation"]
                }
            );
        }
    }
}

#[test]
fn line_readout_and_table_use_the_authors_readout_precision() {
    let wire = payload_from_source(
        r#"```chart
{"type":"line","title":"T","digits":3,"readout_digits":6,"encoding":{"x":"x","y":"v"},"data":{"inline":[{"x":1,"v":1234.56789},{"x":2,"v":2345.67891}]}}
```
"#,
    );
    let chart = Chart::parse(&wire).unwrap();
    assert!(chart.payload.text.is_empty());
    let value_index = chart
        .payload
        .columns
        .iter()
        .position(|name| name == "v")
        .unwrap();
    let shown = chart.payload.shown_rows();
    assert_eq!(shown[0][value_index], json!(1234.57));
    assert_eq!(shown[1][value_index], json!(2345.68));
    let geometry = chart.geometry(640.0, &[], None);
    let values: Vec<_> = geometry.panels[0]
        .observations
        .iter()
        .map(|o| o.readout.lines[0].value.as_str())
        .collect();
    assert_eq!(values, ["1,234.57", "2,345.68"]);
    let table = richview_runtime::data::table(&chart);
    let value_column = table.header.iter().position(|name| name == "v").unwrap();
    assert_eq!(table.rows[0][value_column], "1,234.57");
    assert_eq!(table.rows[1][value_column], "2,345.68");
    let csv = richview_runtime::data::csv(&chart);
    assert!(csv.contains("1234.57") && csv.contains("2345.68"), "{csv}");
    assert!(!csv.contains("1234.56789") && !csv.contains("2345.67891"));
}

#[test]
fn a_lines_automatic_values_print_the_shown_value_not_the_grids() {
    // Two digits of a percent: row 1 holds the maximum, 0.214999, which the author's precision
    // shows as 21% and the position grid holds as a number that prints 22%. Row 0, 0.206, also
    // shows as 21%, so the shown-rows layout names its highest value at another mark than the
    // grid layout does. The value at row 1 must still print the shown 21%, as its readout and
    // the Table do; no value may print a number the author's precision does not contain
    // (FEA-CH-37).
    let rows: Vec<Value> = (0..512)
        .map(|row| {
            let hour = format!("2026-01-{:02}T{:02}:00:00Z", 1 + row / 24, row % 24);
            let value = match row {
                0 => 0.206,
                1 => 0.214999,
                _ => 0.2,
            };
            json!({"hour": hour, "value": value})
        })
        .collect();
    let spec = json!({
        "type": "line", "title": "Highest percent label", "auto_annotations": true,
        "encoding": {"x": "hour", "y": "value"},
        "axes": {"y": {"format": "percent"}}, "digits": 2, "readout_digits": 2,
        "style": {"curve": "linear"}, "data": {"inline": rows},
    });
    let wire = payload_from_source(&format!("```chart\n{spec}\n```\n"));
    let chart = Chart::parse(&wire).unwrap();
    let table = richview_runtime::data::table(&chart);
    let column = table
        .header
        .iter()
        .position(|name| name == "value")
        .unwrap();
    assert_eq!(
        [
            table.rows[0][column].as_str(),
            table.rows[1][column].as_str()
        ],
        ["21%", "21%"]
    );
    for width in [640.0, 800.0, 1024.0] {
        let geometry = chart.geometry(width, &[], None);
        // What the reader hears and sees for rows 0 and 1, through the observations a reader
        // reaches (an indexed line formats them from the shown values).
        let readouts: Vec<String> = (0..2)
            .map(|observation| {
                let target = richview_chart::hit::Target {
                    panel: 0,
                    observation,
                };
                richview_chart::hit::announce(&geometry, target).unwrap()
            })
            .collect();
        assert!(
            readouts.iter().all(|text| text.ends_with("21%")),
            "{width}: readouts {readouts:?}"
        );
        let values_read: Vec<String> = (0..2)
            .map(|k| {
                geometry.observation(0, k).unwrap().readout.lines[0]
                    .value
                    .clone()
            })
            .collect();
        assert_eq!(values_read, ["21%", "21%"], "{width}: readout lines");
        let values: Vec<String> = geometry
            .mark_texts()
            .into_iter()
            .map(|t| t.text)
            .filter(|t| t.ends_with('%'))
            .collect();
        assert!(!values.is_empty(), "{width}: the line prints values");
        for value in &values {
            assert!(
                table.rows.iter().any(|row| row[column] == *value),
                "{width}: the value {value} is no shown value of the data: {values:?}"
            );
        }
    }
}

#[test]
fn line_readouts_match_native_layout_at_rounding_boundaries() {
    let rows = vec![
        json!({"x":1,"v":0.000_999_95}),
        json!({"x":2,"v":9.995}),
        json!({"x":3,"v":9999.5}),
        json!({"x":4,"v":999_950.0}),
        json!({"x":5,"v":-1.234_56}),
    ];
    let block = json!({"type":"line","title":"Boundaries","digits":3,
        "encoding":{"x":"x","y":"v"},"data":{"inline":rows}});
    let wire = payload_from_source(&format!("```chart\n{block}\n```\n"));
    let chart = Chart::parse(&wire).unwrap();
    let native = richview_chart::layout::layout(
        &chart.block,
        &rows,
        &chart.payload.theme,
        &richview_chart::layout::Options {
            width: 640.0,
            ..Default::default()
        },
    );
    let replay = chart.geometry(640.0, &[], None);
    let readouts = |geometry: &richview_chart::geometry::Geometry| {
        geometry
            .panels
            .iter()
            .flat_map(|panel| {
                panel
                    .observations
                    .iter()
                    .map(|observation| (*observation.readout).clone())
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(readouts(&replay), readouts(&native));
}
