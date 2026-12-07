//! Chart figures (ARC-05, FEA-CH-64, FEA-CH-55). Before the report runtime starts, a figure
//! holds its final box, sized from the geometry model's aspect ratio at the widths readers use,
//! with its title, subtitle, method note and an accessible name and summary in HTML. Without
//! JavaScript or WebGL the box shows a notice. The runtime lays the chart out again from the
//! embedded payload at the exact width the figure occupies. PDF output draws the engine's vector
//! rendering of the same geometry instead (INT-31).

use crate::style::ResolvedStyle;
use crate::{Diagnostic, escape, json_script};
use richview_chart::Level;
use richview_chart::block::{ChartBlock, ChartType};
use richview_chart::geometry::Geometry;
use richview_chart::layout::{ChartTheme, Options, layout};
use richview_chart::payload::{ObservationText, Payload, TextLine};
use richview_chart::reader_controls::{self, Controls};
use richview_chart_spec::checks::{diagnostics_of, level_name};
#[cfg(test)]
use richview_chart_spec::projection::project_views;
use serde_json::{Value, json};

/// ARC-05's notice for readers without JavaScript or WebGL.
pub(crate) use richview_chart_spec::css::NOTICE;

/// The chart section of a resolved report style as the engine reads it.
pub fn chart_theme(style: &ResolvedStyle) -> ChartTheme {
    use richview_chart_spec::theme::{PlotTextSize, from_parts};
    from_parts(
        &style.chart,
        &style.document,
        PlotTextSize::EngineDefault,
        |name| {
            style
                .custom_properties
                .get(&format!("--rv-{name}"))
                .cloned()
        },
    )
}

/// The payload's columns and rows (TYP-36): the referenced fields plus `encoding.detail`, in
/// source column order where the source recorded it. Numbers are rounded to the precision the
/// author shows in readouts (FEA-CH-37), including numbers written as decimal text in a numeric
/// channel, so the HTML holds no digit a reader is not meant to see. Category and calendar text
/// stays as written.
#[cfg(test)]
pub(crate) fn project(
    block: &ChartBlock,
    rows: &[Value],
    order: &[String],
) -> (Vec<String>, Vec<Vec<Value>>) {
    let p = project_views(std::slice::from_ref(block), &[], rows, order);
    (p.columns, p.shown)
}

/// What a figure needs from the report around it.
pub(crate) struct Context<'a> {
    pub theme: &'a ChartTheme,
    /// The light counterpart for printing, when the style has one.
    pub print: Option<&'a ChartTheme>,
    pub lang: &'a str,
    pub colors: &'a [(String, usize)],
    /// Phone and desktop column widths, for the box the figure reserves.
    pub widths: [f64; 2],
    /// PDF output: the printed column's width and the page's text height, in CSS pixels.
    pub pdf: Option<[f64; 2]>,
    /// A chart in columns (FEA-RP-68): the width it has once its columns stack on a screen wider
    /// than a phone, for the box the figure reserves there (`--rv-ratio-stacked`).
    pub stacked: Option<f64>,
}

pub(crate) struct Figure {
    pub html: String,
    pub payload: Option<Value>,
    pub diagnostics: Vec<Diagnostic>,
    /// The chart's measured geometry for `check` and the report card.
    pub check: Value,
}

/// The chart's measured geometry as `check` reports it (the chart-diagnostics contract): the
/// findings and dropped labels of the layout readers see on a desktop column.
fn check_of(g: &Geometry, id: &str, line: usize) -> Value {
    let checks: Vec<Value> = g
        .checks
        .iter()
        .map(|c| {
            json!({
                "kind": c.kind,
                "severity": level_name(c.level),
                "message": c.message,
                "fix": c.fix,
                "path": c.path,
                "facet": c.facet,
                "region": c.region,
                "details": c.details,
            })
        })
        .collect();
    let dropped: Vec<Value> = g
        .dropped
        .iter()
        .map(|d| {
            let mut v = json!({"text": d.text, "reason": d.reason, "kind": d.kind});
            if let Some(r) = d.would_be_at {
                v["wouldBeAt"] = json!({"x": r.x, "y": r.y, "width": r.w, "height": r.h});
            }
            v
        })
        .collect();
    json!({
        "chartId": id,
        "chartType": g.kind,
        "engine": "rust",
        "measured": true,
        "sourceLine": line,
        "dimensions": {"width": g.width, "height": g.height},
        "summary": g.summary,
        "status": if g.checks.iter().any(|c| c.level != Level::Info) { "issues" } else { "clean" },
        "checks": checks,
        "droppedLabels": dropped,
        "failure": g.failure,
    })
}

/// One chart figure from a validated chart block and its resolved rows.
pub(crate) fn chart(
    value: &Value,
    rows: &[Value],
    order: &[String],
    id: &str,
    line: usize,
    cx: &Context,
) -> Figure {
    let Some(block) = ChartBlock::from_value(value) else {
        let d = Diagnostic::new(
            "error",
            "chart.invalid",
            "The chart block could not be read",
            "chart",
        )
        .at(line, "chart");
        return Figure {
            html: String::new(),
            payload: None,
            diagnostics: vec![d],
            check: json!({"chartId": id, "sourceLine": line}),
        };
    };
    // Reader controls (FEA-BR-01): the payload carries every row and every field each view can
    // show; the figure opens on the initial state.
    let (payload, exact) = richview_chart_spec::projection::prepare_payload(
        value,
        &block,
        rows,
        order,
        id,
        richview_chart_spec::projection::PayloadOptions {
            theme: cx.theme,
            print: cx.print,
            lang: cx.lang,
            colors: cx.colors,
        },
    );
    let full = if block.wide { " rv-chart--full" } else { "" };
    // Layout and checks run on the exact rows; only readers' text is rounded (TYP-36).
    let objects = Payload {
        rows: exact,
        ..payload.clone()
    }
    .objects();
    let controls = Controls::parse(value, &objects);
    let initial = controls.initial();
    // The state laid out at `width`; the initial state unless another is asked for.
    let state_at = |state: &reader_controls::State, width: f64, theme: &ChartTheme| {
        let options = Options {
            width,
            lang: cx.lang.to_owned(),
            colors: cx.colors.to_vec(),
            grids: payload.quant.clone(),
            ..Options::default()
        };
        if controls.is_empty() {
            return layout(&block, &objects, theme, &options);
        }
        // The plot keeps the room its widest state needs, as the runtime lays it out, so
        // switching a control never moves it and hydration does not either.
        let room = controls.room(value, &objects, theme, &options);
        let options = Options {
            room,
            ..controls.options(value, &objects, state, theme, &options)
        };
        match controls.chart(value, &objects, state) {
            Some(r) => layout(&r.block, &r.rows, theme, &options),
            None => layout(&block, &objects, theme, &options),
        }
    };
    let at = |width: f64, theme: &ChartTheme| state_at(&initial, width, theme);
    // The state in words, for print, PDF and downloads (FEA-BR-02 to FEA-BR-05, FEA-BR-32).
    let state_line = if controls.is_empty() {
        String::new()
    } else {
        format!(
            "<p class=\"rv-chart__state\">{}</p>",
            escape(&controls.describe(&initial))
        )
    };
    // The title row, whose right end holds the action group (FEA-CH-43; Daniel, 9 Nov), then
    // the subtitle. The group is reserved here so the runtime fills it without moving the page.
    let head = |actions: bool, reset: Option<(&str, &str)>| {
        format!(
            "<figcaption class=\"rv-chart__head\"><div class=\"rv-chart__titlerow\"><p class=\"rv-chart__title\">{}</p>{}</div>{}</figcaption>",
            escape(&block.title),
            if actions {
                // The buttons take their final space but stay invisible and inert until the
                // runtime wires them; without it they never show (ARC-05).
                format!(
                    "<div class=\"rv-chart__actions\" role=\"group\" aria-label=\"Chart actions\" data-rv-pending inert>{}</div>",
                    richview_chart::interaction::ACTIONS
                        .iter()
                        .map(|(kind, label)| richview_chart::interaction::action_html(kind, label))
                        .collect::<String>()
                        // A chart a mouse can zoom keeps Reset zoom's place from the start, so
                        // the title beside the icons wraps the same with the runtime, without
                        // it and when a zoom starts (Chart design, 16 November). A chart a
                        // reader turns keeps Reset view's in the same way.
                        + &match reset {
                            Some((label, place)) => richview_chart::interaction::action_html("reset", label)
                                .replacen("<button ", &format!("<button data-rv-place=\"{place}\" "), 1),
                            None => String::new(),
                        }
                )
            } else {
                String::new()
            },
            block
                .subtitle
                .as_deref()
                .map(|s| format!("<p class=\"rv-chart__subtitle\">{}</p>", escape(s)))
                .unwrap_or_default(),
        )
    };
    let method = |g: &Geometry| {
        g.note
            .as_deref()
            .map(|n| format!("<p class=\"rv-chart__method\">{}</p>", escape(n)))
            .unwrap_or_default()
    };
    let label = |g: &Geometry| escape(&format!("{}. {}", block.title, g.summary));
    let mut diagnostics = Vec::new();
    if let Some([width, page]) = cx.pdf {
        let mut theme = cx.print.unwrap_or(cx.theme).clone();
        theme.motion = false;
        let mut g = at(width, &theme);
        // A chart prints whole and at most 60% of the page high (FEA-CH-67). A taller one is
        // laid out narrower at the same type size, rather than scaled down, so its text stays
        // the size of the rest of the chart text on paper.
        let cap = page * PRINT_HEIGHT_SHARE;
        for _ in 0..4 {
            if g.height <= cap {
                break;
            }
            let narrower = (g.width * cap / g.height).floor().max(MIN_PRINT_WIDTH);
            if narrower >= g.width {
                break;
            }
            let next = at(narrower, &theme);
            if next.height >= g.height {
                break;
            }
            g = next;
        }
        if g.height > cap + 0.5 {
            let mut d = Diagnostic::new(
                "warning",
                "chart.print-height",
                format!(
                    "The chart is {:.0} px tall on paper, over the {:.0}% of the page height it may take, even at its narrowest layout",
                    g.height,
                    PRINT_HEIGHT_SHARE * 100.0
                ),
                "chart",
            )
            // The fix is the registry's: fewer rows, or a wider ratio, which prints shorter.
            .at(line, "chart");
            d.details = Some(json!({"chartId": id}));
            diagnostics.push(d);
        }
        diagnostics_of(&g, id, Some(line), &mut diagnostics);
        let svg = richview_chart::vector::svg_for_pdf(&g, &theme, id);
        // Legend entries print as plain text, on the side the style places them (FEA-CH-67,
        // FEA-CH-33): the vector chart names no series a legend names.
        let legend = legend_html(&g, "");
        let (above, below) = if g.legend.as_ref().is_some_and(|l| l.bottom) {
            ("", legend.as_str())
        } else {
            (legend.as_str(), "")
        };
        return Figure {
            html: format!(
                "<figure class=\"rv-chart{full} rv-chart--print\" id=\"{id}\">{}{state_line}{above}<div class=\"rv-chart__frame\" role=\"img\" aria-label=\"{}\">{svg}</div>{below}{}</figure>",
                head(false, None),
                label(&g),
                method(&g)
            ),
            payload: None,
            diagnostics,
            check: check_of(&g, id, line),
        };
    }
    let [phone, desktop] = cx.widths.map(|w| at(w, cx.theme));
    let stacked = cx.stacked.map(|w| at(w, cx.theme));
    diagnostics_of(&desktop, id, Some(line), &mut diagnostics);
    diagnostics_of(&phone, id, Some(line), &mut diagnostics);
    // What each state's layout from the exact rows derived, for the runtime to reuse (TYP-36).
    let mut derived_states = vec![richview_chart::payload::StateDerived {
        state: if controls.is_empty() {
            vec![]
        } else {
            initial.clone()
        },
        derived: desktop.derived.clone(),
    }];
    // Every reachable state checks clean or says which state fails (FEA-BR-33).
    if !controls.is_empty() {
        let (states, total) = controls.states(reader_controls::STATE_LIMIT);
        let mut found: Vec<(Diagnostic, String, usize)> = Vec::new();
        for state in states.iter().filter(|s| **s != initial) {
            let mut own = Vec::new();
            let g = state_at(state, cx.widths[1], cx.theme);
            diagnostics_of(&g, id, Some(line), &mut own);
            derived_states.push(richview_chart::payload::StateDerived {
                state: state.clone(),
                derived: g.derived,
            });
            for d in own {
                if diagnostics
                    .iter()
                    .any(|e| e.code == d.code && e.message == d.message)
                {
                    continue;
                }
                match found
                    .iter_mut()
                    .find(|(e, _, _)| e.code == d.code && e.message == d.message)
                {
                    Some((_, _, more)) => *more += 1,
                    None => found.push((d, controls.describe(state), 0)),
                }
            }
        }
        for (mut d, state, more) in found {
            d.message = match more {
                0 => format!("{} (state {state})", d.message),
                n => format!("{} (state {state} and {n} more)", d.message),
            };
            diagnostics.push(d);
        }
        if total > reader_controls::STATE_LIMIT {
            diagnostics.push(
                Diagnostic::new(
                    "warning",
                    "chart.states-unchecked",
                    format!(
                        "{} of this chart's {total} states were not checked; checks cover the first {}",
                        total - reader_controls::STATE_LIMIT,
                        reader_controls::STATE_LIMIT
                    ),
                    id,
                )
                .at(line, "chart"),
            );
        }
    }
    let ratio = |g: &Geometry| format!("{:.4}", g.width / g.height.max(1.0));
    // The readouts the exact rows give, one set per control state the checks cover, for the
    // runtime to show in place of any it would format from the grid (TYP-36).
    let mut payload = payload;
    // On-chart value texts depend on the style's type and so on the layout; they are not
    // embedded, which keeps the payload one thing for every style (the engine keys them by mark).
    let text_of = |g: &Geometry, state: &[usize], out: &mut Vec<ObservationText>| {
        let mut ids = g.mark_ids().into_iter();
        for (panel, p) in g.panels.iter().enumerate() {
            for (obs, o) in p.observations.iter().enumerate() {
                out.push(ObservationText {
                    state: state.to_vec(),
                    panel,
                    obs,
                    id: ids.next().unwrap_or_default(),
                    heading: o.readout.heading.clone(),
                    lines: o
                        .readout
                        .lines
                        .iter()
                        .map(|l| TextLine {
                            name: l.name.clone(),
                            value: l.value.clone(),
                            derived: l.derived,
                            series: l.series,
                            names_series: l.names_series,
                        })
                        .collect(),
                });
            }
        }
    };
    payload.derived = derived_states
        .into_iter()
        .filter(|d| !d.derived.is_empty())
        .collect();
    // Lines read their source values from shown columns at runtime. Other chart types keep
    // their initial-state text until their derived readouts have been checked for parity.
    if block.kind != ChartType::Line {
        text_of(
            &desktop,
            if controls.is_empty() { &[] } else { &initial },
            &mut payload.text,
        );
    }
    // Keep legacy rows for unsupported shapes. The compact line path starts only with the
    // projected grid and shown values; exact source rows never enter the codec.
    if block.kind == ChartType::Line
        && payload.rows.len() >= 512
        && controls.keeps_line_type()
        && controls.views(value).iter().all(|view| {
            ChartBlock::from_value(view).is_some_and(|view| view.kind == ChartType::Line)
        })
    {
        let mut cells: Vec<Vec<Value>> = (0..payload.columns.len())
            .map(|at| {
                payload
                    .rows
                    .iter()
                    .map(|row| row.get(at).cloned().unwrap_or(Value::Null))
                    .collect()
            })
            .collect();
        let shown: Vec<String> = payload.shown.keys().cloned().collect();
        cells.extend(shown.iter().map(|name| payload.shown[name].clone()));
        if let Some(mut compact) = richview_chart::columns::encode(&cells) {
            compact.shown = shown;
            payload.compact = Some(compact);
            payload.source_line = Some(line);
            payload.rows.clear();
            payload.shown.clear();
        }
    }
    let payload = serde_json::to_value(&payload).unwrap_or(Value::Null);
    // The legend each reference width draws, so neither moves the page when the runtime swaps in
    // its own; one copy when they agree (FEA-CH-33, FEA-CH-64).
    let bottom = |g: &Geometry| g.legend.as_ref().is_some_and(|l| l.bottom);
    let (mut above, mut below) = (String::new(), String::new());
    let same =
        legend_html(&desktop, "") == legend_html(&phone, "") && bottom(&desktop) == bottom(&phone);
    let variants: &[(&Geometry, &str)] = if same {
        &[(&desktop, "")]
    } else {
        &[
            (&desktop, " rv-chart__legend--desktop"),
            (&phone, " rv-chart__legend--phone"),
        ]
    };
    for (g, class) in variants {
        let html = legend_html(g, class);
        if bottom(g) {
            below.push_str(&html)
        } else {
            above.push_str(&html)
        }
    }
    let html = format!(
        "<figure class=\"rv-chart{full}\" id=\"{id}\" data-rv-chart>{}{}{state_line}{above}<div class=\"rv-chart__frame\" role=\"img\" aria-label=\"{}\" style=\"--rv-ratio:{};--rv-ratio-phone:{}{}\"><p class=\"rv-chart__notice\">{NOTICE}</p></div>{below}{}<script type=\"application/json\" data-rv-payload>{}</script></figure>",
        head(
            true,
            richview_chart::interaction::zooms(block.kind.name(), &desktop)
                .then_some(("Reset zoom", "zoom"))
                .or_else(|| richview_chart::interaction::rotates(block.kind.name())
                    .then_some(("Reset view", "view")))
        ),
        if controls.is_empty() {
            String::new()
        } else {
            controls.html(&initial, id)
        },
        label(&desktop),
        ratio(&desktop),
        ratio(&phone),
        stacked
            .as_ref()
            .map(|g| format!(";--rv-ratio-stacked:{}", ratio(g)))
            .unwrap_or_default(),
        method(&desktop),
        json_script(&payload),
    );
    Figure {
        html,
        payload: Some(payload),
        diagnostics,
        check: check_of(&desktop, id, line),
    }
}

/// The legend in HTML before the runtime starts (FEA-CH-33, STY-40 swatches); the runtime turns
/// each entry into a toggle of the same size.
fn legend_html(g: &Geometry, class: &str) -> String {
    let Some(legend) = &g.legend else {
        return String::new();
    };
    let swatch = match legend.swatch {
        richview_chart::geometry::Swatch::Square => "square",
        richview_chart::geometry::Swatch::Line => "line",
        richview_chart::geometry::Swatch::Dot => "dot",
    };
    let entries: String = legend
        .entries
        .iter()
        .filter_map(|&i| g.series.get(i).map(|s| (i, s)))
        .map(|(i, s)| {
            // A series told apart by hatch, dash or marker shows it here too (FEA-CH-57).
            let (cue, art) = richview_chart::vector::legend_swatch(g, i, legend.swatch)
                .map_or((String::new(), String::new()), |svg| (" rv-chart__swatch--cue".to_owned(), svg));
            format!(
                "<span class=\"rv-chart__legend-entry\"><span class=\"rv-chart__swatch rv-chart__swatch--{swatch}{cue}\" style=\"--rv-swatch:{}\">{art}</span><span class=\"rv-chart__legend-name\">{}</span></span>",
                s.color.hex(),
                escape(&s.name)
            )
        })
        .collect();
    format!(
        "<div class=\"rv-chart__legend{class}\" role=\"group\" aria-label=\"Series\" data-rv-static>{entries}</div>"
    )
}

/// Figure styles: the reserved box, the notice, the runtime's controls and the readout
/// (STY-39 faces, STY-40 swatches).
/// The share of the page's text height a printed chart may take (FEA-CH-67).
pub(crate) const PRINT_HEIGHT_SHARE: f64 = 0.6;
/// The narrowest a printed chart is laid out to fit that height; the engine's own minimum.
const MIN_PRINT_WIDTH: f64 = 240.0;

pub(crate) use richview_chart_spec::css::FIGURE_CSS;

/// The style's `motion` section as the profile the chart engine plays entrances with.
/// A motion number, bare or quoted: the style grammar accepts both.
#[cfg(test)]
mod tests {
    use super::*;

    fn block(v: Value) -> ChartBlock {
        ChartBlock::from_value(&v).expect("block")
    }

    fn context(theme: &ChartTheme, pdf: Option<[f64; 2]>) -> Context<'_> {
        Context {
            theme,
            print: None,
            lang: "en",
            colors: &[],
            widths: [358.0, 832.0],
            pdf,
            stacked: None,
        }
    }

    #[test]
    fn payload_carries_referenced_fields_at_readout_precision() {
        let b = block(json!({"type": "line", "title": "T", "encoding": {"x": "t", "y": "v"}}));
        let rows = vec![
            json!({"t": 1.0001, "v": 1234.567, "extra": 1}),
            json!({"t": 1.0002, "v": 0.000123456}),
        ];
        let (columns, out) = project(&b, &rows, &[]);
        assert_eq!(columns, ["t", "v"], "only referenced fields travel");
        assert_eq!(
            out[0][0],
            json!(1.0001),
            "x keeps the digits that tell positions apart"
        );
        assert_eq!(out[1][0], json!(1.0002));
        assert_eq!(out[0][1], json!(1235), "whole thousands keep four digits");
        assert_eq!(out[1][1], json!(0.000123));
    }

    #[test]
    fn decimal_text_in_value_channels_is_rounded_but_category_text_is_not() {
        let b = block(json!({"type": "bar", "title": "T", "encoding": {"x": "zip", "y": "v"}}));
        let rows = vec![json!({"zip": "02134", "v": "1.234567890123456789"})];
        let (_, out) = project(&b, &rows, &[]);
        assert_eq!(out[0][0], json!("02134"), "identifiers stay text");
        assert_eq!(
            out[0][1],
            json!(1.23),
            "FEA-CH-37: no digit beyond the author's precision"
        );
    }

    #[test]
    fn source_column_order_wins_when_recorded() {
        let b = block(
            json!({"type": "bar", "title": "T", "encoding": {"x": "c", "y": "v", "color": "s"}}),
        );
        let (columns, _) = project(&b, &[], &["s".into(), "v".into(), "c".into()]);
        assert_eq!(columns, ["s", "v", "c"]);
    }

    #[test]
    fn a_waiting_chart_shows_the_loading_state_and_the_notice_only_without_scripts() {
        // The loader is the frame's own pseudo-element: no element, so readers without CSS or
        // scripts meet only the notice (ARC-05).
        let loader = ".rv-chart:not(.rv-chart--print)>.rv-chart__frame:not([data-rv-painted],[data-rv-notice])::before{content:";
        let scripting = FIGURE_CSS.find("@media (scripting:enabled){").unwrap();
        let at = FIGURE_CSS.find(loader).unwrap();
        assert!(at > scripting, "the loader shows only where scripts run");
        assert!(FIGURE_CSS.contains(
            ".rv-chart__frame:not([data-rv-notice])>.rv-chart__notice{visibility:hidden}"
        ));
        assert!(
            FIGURE_CSS.contains("@media print{.rv-chart__frame::before{content:none!important}")
        );
        assert!(
            FIGURE_CSS.contains("@media (prefers-reduced-motion:reduce){.rv-chart__frame::before")
        );
    }

    #[test]
    fn figure_reserves_its_box_and_embeds_rows_once() {
        let value = json!({"type": "bar", "title": "Sales <rose>", "encoding": {"x": "q", "y": "v"},
            "data": {"inline": [{"q": "Q1", "v": 1}, {"q": "Q2", "v": 2}]}});
        let rows = value["data"]["inline"].as_array().unwrap().clone();
        let theme = ChartTheme::default();
        let f = chart(&value, &rows, &[], "rv-chart-0", 3, &context(&theme, None));
        assert!(f.html.contains("--rv-ratio:"), "{}", f.html);
        assert!(f.html.contains(NOTICE));
        assert!(f.html.contains("Sales &lt;rose&gt;"));
        assert!(
            !f.html.contains("<rose>"),
            "title escaped in caption and payload"
        );
        let payload = f.payload.unwrap();
        assert!(payload["block"].get("data").is_none());
        // Native integer rows hold unit steps; the shown values keep the author's numbers.
        assert_eq!(payload["rows"], json!([["Q1", 0], ["Q2", 1]]));
        assert_eq!(payload["quant"]["v"]["resolution"].as_f64(), Some(1.0));
        assert_eq!(
            payload["shown"].as_object().unwrap().values().next(),
            Some(&json!([1, 2]))
        );
        assert_eq!(payload["file"], "sales-rose");
    }

    #[test]
    fn pdf_figures_draw_vector_geometry_without_a_payload() {
        let value = json!({"type": "line", "title": "T", "encoding": {"x": "x", "y": "y"}});
        let rows = vec![json!({"x": 1, "y": 2}), json!({"x": 2, "y": 3})];
        let theme = ChartTheme::default();
        let f = chart(
            &value,
            &rows,
            &[],
            "rv-chart-0",
            1,
            &context(&theme, Some([600.0, 900.0])),
        );
        assert!(f.payload.is_none());
        assert!(f.html.contains("<svg"));
        assert!(!f.html.contains(NOTICE));
    }

    #[test]
    fn a_tall_chart_prints_narrower_within_sixty_percent_of_the_page() {
        let svg_size = |html: &str| -> [f64; 2] {
            let svg = &html[html.find("<svg").unwrap()..];
            let attr = |name: &str| {
                let at = svg.find(&format!(" {name}=\"")).unwrap() + name.len() + 3;
                svg[at..at + svg[at..].find('"').unwrap()].parse().unwrap()
            };
            [attr("width"), attr("height")]
        };
        let rows = vec![json!({"x": "A", "y": 2}), json!({"x": "B", "y": 3})];
        let theme = ChartTheme::default();
        let print = |ratio: &str| {
            let value = json!({"type": "bar", "title": "T", "encoding": {"x": "x", "y": "y"}, "style": {"ratio": ratio}});
            chart(
                &value,
                &rows,
                &[],
                "rv-chart-0",
                1,
                &context(&theme, Some([600.0, 900.0])),
            )
            .html
        };
        let [width, height] = svg_size(&print("1:2"));
        assert!(height <= 540.0, "{width} x {height}");
        assert!(width < 600.0, "{width} x {height}");
        // A chart that already fits keeps the full column.
        let [width, height] = svg_size(&print("16:9"));
        assert_eq!(width, 600.0, "{width} x {height}");
    }
}
