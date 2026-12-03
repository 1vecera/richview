//! Validate a package spec and turn it into the same payload a report embeds.
use crate::{
    Diagnostic, Table,
    checks::diagnostics_of,
    figure::{FigureStyle, SvgOutput},
    fonts,
    projection::{PayloadOptions, prepare_payload, project_line},
    registry, theme,
    validation::{block_issues, flow_rows},
    walker::{self, Root, Rules},
};
use richview_chart::{
    block::ChartBlock,
    columns::{Projected, View},
    geometry::Geometry,
    layout::{ChartTheme, Options, Prepared as LayoutData, layout, layout_columns_indexed},
    payload::{Payload, StateDerived},
    reader_controls::Controls,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::borrow::Cow;

#[derive(Clone, Debug)]
pub struct PrepareOptions {
    pub width: f64,
    pub theme: Option<Value>,
    pub locale: String,
    pub motion: Option<bool>,
    pub embed_fonts: bool,
}

impl Default for PrepareOptions {
    fn default() -> Self {
        Self {
            width: 800.0,
            theme: None,
            locale: "en-US".to_owned(),
            motion: None,
            embed_fonts: true,
        }
    }
}

/// A chart projected to reader precision and ready for the browser.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Prepared {
    v: u32,
    payload: Payload,
    diagnostics: Vec<Diagnostic>,
}

impl Prepared {
    /// Read the versioned payload in a renderer built against this spec crate.
    #[doc(hidden)]
    pub fn into_parts(self) -> Result<(Payload, Vec<Diagnostic>), Vec<Diagnostic>> {
        if self.v != 1 {
            return Err(vec![version_error("prepared.v")]);
        }
        Ok((self.payload, self.diagnostics))
    }

    /// The public findings emitted while preparing the chart.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    /// The payload consumed by renderer internals.
    #[doc(hidden)]
    pub fn payload(&self) -> &Payload {
        &self.payload
    }

    /// The CSS and licence notices for the bundled faces this chart draws with.
    #[doc(hidden)]
    #[cfg(any(not(target_arch = "wasm32"), feature = "svg-fonts"))]
    pub fn embedded_fonts(&self) -> (String, String) {
        fonts::embedded_fonts(&self.payload)
    }
}

/// The browser payload plus the native renderer's geometry.
pub struct Drawing {
    pub prepared: Prepared,
    pub geometry: Geometry,
    figure: FigureStyle,
    embed_fonts: bool,
}

impl Drawing {
    pub fn svg(&self) -> String {
        self.figure.svg(
            &self.geometry,
            &self.prepared.payload,
            SvgOutput::Browser {
                embed_fonts: self.embed_fonts,
            },
        )
    }

    /// The same drawing with raster-compatible paints and the fonts supplied by the host.
    #[doc(hidden)]
    pub fn svg_for_raster(&self) -> String {
        self.figure
            .svg(&self.geometry, &self.prepared.payload, SvgOutput::Raster)
    }
}

const RULES: Rules = Rules {
    retired: |_, _| None,
    retired_value: |_, _, _| None,
    valid_color: |text| richview_chart::color::parse(text).is_some(),
};

fn schema_error(path: &str, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new("error", "block.schema", message, path).with_location(None, "chart")
}

fn version_error(path: &str) -> Diagnostic {
    schema_error(path, format!("{path}: unsupported major version")).expected("version 1")
}

struct Checked<'a> {
    spec: Value,
    table: Option<Cow<'a, Table>>,
    diagnostics: Vec<Diagnostic>,
    theme: ChartTheme,
    print: Option<ChartTheme>,
    figure: FigureStyle,
    preset: String,
    theme_input: Value,
}

fn check<'a>(spec: &Value, table: Option<&'a Table>, options: &PrepareOptions) -> Checked<'a> {
    let mut spec = spec.clone();
    let mut diagnostics = Vec::new();
    let mut theme_value = None;
    if let Some(map) = spec.as_object_mut() {
        if map
            .remove("v")
            .is_some_and(|version| version.as_u64() != Some(1))
        {
            diagnostics.push(version_error("chart.v"));
        }
        theme_value = map.remove("theme");
        if !map.contains_key("title")
            || map["title"]
                .as_str()
                .is_some_and(|title| title.trim().is_empty())
        {
            diagnostics.push(
                Diagnostic::new(
                    registry::PACKAGE_TITLE_MISSING.level.as_str(),
                    registry::PACKAGE_TITLE_MISSING.code,
                    "The chart has no title",
                    "chart.title",
                )
                .fix("Add a short title that states what readers should notice.")
                .with_location(None, "chart"),
            );
        }
    }
    let authored_data = spec.get("data").is_some();
    flow_rows(&mut spec);
    // Chart::from_spec takes a table even when the authored flow carries its own data.
    let generated_flow_data = !authored_data && spec.get("data").is_some();
    let table = table.filter(|table| !generated_flow_data || table.row_count() != 0);
    let mut walked = walker::check(
        Root::Block("chart"),
        registry::CHART.fields,
        &RULES,
        &["title", "data"],
        &mut spec,
    );
    for diagnostic in &mut walked {
        diagnostic.tag = Some("chart".into());
    }
    let highlight_rows = table
        .filter(|_| spec.get("highlight").is_some())
        .map(Table::rows);
    let other = block_issues(&spec, None, false, highlight_rows.as_deref());
    diagnostics.extend(other.into_iter().filter(|d| {
        !walked.iter().any(|w| {
            w.level == "error"
                && (w.path == d.path
                    || (d.code == "block.schema"
                        && w.path
                            .strip_prefix(&d.path)
                            .is_some_and(|rest| rest.starts_with(['.', '[']))))
        })
    }));
    diagnostics.splice(0..0, walked);
    let inline = spec.as_object_mut().and_then(|map| map.remove("data"));
    let table = if let Some(table) = table {
        Some(Cow::Borrowed(table))
    } else if let Some(Value::Object(mut data)) = inline {
        if let Some(Value::Array(rows)) = data.remove("inline") {
            match Table::from_rows(rows) {
                Ok(table) => Some(Cow::Owned(table)),
                Err(errors) => {
                    diagnostics.extend(errors);
                    None
                }
            }
        } else {
            diagnostics.push(schema_error(
                "chart.data",
                "Supply the data as rows, typed columns or data.inline",
            ));
            None
        }
    } else {
        None
    };
    if let Some(table) = &table {
        diagnostics.extend(walker::field_issues_with_columns(
            "chart",
            &spec,
            &table.columns,
            None,
        ));
    }
    if options
        .locale
        .split('-')
        .any(|part| part.is_empty() || !part.bytes().all(|c| c.is_ascii_alphanumeric()))
    {
        diagnostics.push(schema_error(
            "options.locale",
            "Expected a language tag such as en-US",
        ));
    }
    let theme_input = options.theme.clone().or(theme_value).unwrap_or_default();
    let resolved = theme::theme(&theme_input);
    diagnostics.extend(resolved.diagnostics);
    let mut theme = resolved.screen;
    if let Some(motion) = options.motion {
        theme.motion = theme.motion && motion;
    }
    Checked {
        spec,
        table,
        diagnostics,
        theme,
        print: resolved.print,
        figure: resolved.figure,
        preset: resolved.preset,
        theme_input,
    }
}

pub fn has_errors(diagnostics: &[Diagnostic]) -> bool {
    diagnostics.iter().any(|d| d.level == "error")
}

/// Validate the chart's fields and, when available, the data and the resulting geometry.
pub fn validate(spec: &Value, table: Option<&Table>) -> Vec<Diagnostic> {
    let options = PrepareOptions::default();
    let checked = check(spec, table, &options);
    if checked.table.is_none() || has_errors(&checked.diagnostics) {
        return checked.diagnostics;
    }
    match draw(checked, &options, None, None) {
        Ok((drawing, ..)) => drawing.prepared.diagnostics,
        Err(diagnostics) => diagnostics,
    }
}

/// Validate, project data and prepare a chart for native or browser rendering.
pub fn prepare(
    spec: &Value,
    table: Option<&Table>,
    options: &PrepareOptions,
) -> Result<Drawing, Vec<Diagnostic>> {
    draw(check(spec, table, options), options, None, None).map(|(drawing, ..)| drawing)
}

/// Prepare an in-process browser chart, which can retain typed projections across mount.
#[doc(hidden)]
pub fn prepare_mount(
    spec: &Value,
    table: Option<&Table>,
    options: &PrepareOptions,
) -> Result<(Prepared, Option<Projected>), Vec<Diagnostic>> {
    draw(check(spec, table, options), options, Some(1.0), None)
        .map(|(drawing, columns, _)| (drawing.prepared, columns))
}

/// A prepared browser chart with optional typed data and a reusable layout.
#[doc(hidden)]
pub struct MountDrawing {
    pub prepared: Prepared,
    pub columns: Option<Projected>,
    pub layout: Option<Geometry>,
}

/// Checked mount inputs and the metadata needed to build and measure its styled shell.
#[doc(hidden)]
pub struct MountCheck<'a> {
    checked: Checked<'a>,
    shell: Payload,
}

impl MountCheck<'_> {
    /// Validated title and style metadata for the shell. Data is resolved by the drawing.
    pub fn shell(&self) -> &Payload {
        &self.shell
    }

    pub fn inset(&self) -> f64 {
        self.checked.figure.inset
    }
}

/// Validate a browser mount and resolve its shell CSS without projecting or drawing the data.
#[doc(hidden)]
pub fn check_mount<'a>(
    spec: &Value,
    table: Option<&'a Table>,
    options: &PrepareOptions,
) -> Result<MountCheck<'a>, Vec<Diagnostic>> {
    let checked = check(spec, table, options);
    if has_errors(&checked.diagnostics) {
        return Err(checked.diagnostics);
    }
    let mut shell = Payload {
        id: "chart".into(),
        block: checked.spec.clone(),
        theme: checked.theme.clone(),
        print: checked
            .print
            .clone()
            .filter(|theme| *theme != checked.theme),
        lang: options.locale.clone(),
        ..Payload::default()
    };
    apply_package_style(
        &mut shell,
        &checked.figure,
        &checked.preset,
        checked.theme_input.clone(),
    );
    Ok(MountCheck { checked, shell })
}

/// Consume the checked input and prepare a drawing at the measured inner frame width.
/// Pass the actual horizontal backing pixels per CSS pixel as `draw_scale`.
#[doc(hidden)]
pub fn draw_mount(
    mount: MountCheck<'_>,
    options: &PrepareOptions,
    frame_width: f64,
    draw_scale: f64,
) -> Result<MountDrawing, Vec<Diagnostic>> {
    let (drawing, columns, reuse) =
        draw(mount.checked, options, Some(draw_scale), Some(frame_width))?;
    let layout = reuse.then_some(drawing.geometry);
    Ok(MountDrawing {
        prepared: drawing.prepared,
        columns,
        layout,
    })
}

/// Some bindings read the scalar as a key or name. A field can also name a numeric channel.
fn reads_cell_text(block: &ChartBlock, field: &str, numeric_x: bool) -> bool {
    if block
        .highlight
        .as_ref()
        .is_some_and(|highlight| highlight.by == field)
    {
        return true;
    }
    let Some(encoding) = block.raw.get("encoding").and_then(Value::as_object) else {
        return true;
    };
    encoding.iter().any(|(channel, binding)| {
        let binds = binding.as_str() == Some(field)
            || binding
                .as_array()
                .is_some_and(|fields| fields.iter().any(|name| name.as_str() == Some(field)));
        if !binds {
            return false;
        }
        let measured = match channel.as_str() {
            "y" => block.kind != richview_chart::block::ChartType::Heatmap,
            "x" => numeric_x,
            "color" => block.kind == richview_chart::block::ChartType::Heatmap,
            "target" => block.kind.name() == "bullet",
            "dimensions" => matches!(block.kind.name(), "parallel" | "splom"),
            "lower" | "upper" | "open" | "high" | "low" | "close" | "size" | "z" | "angle"
            | "line" | "values" => true,
            _ => false,
        };
        !measured
    })
}

/// Prove equality both in data space and at every binding that reads the scalar as written.
fn rows_match_projection(block: &ChartBlock, exact: &[Vec<Value>], payload: &Payload) -> bool {
    let equal = |a: &Value, b: &Value| match (a.as_f64(), b.as_f64()) {
        (Some(a), Some(b)) => a.to_bits() == b.to_bits(),
        _ => a == b,
    };
    if exact.len() != payload.rows.len()
        || exact
            .iter()
            .chain(&payload.rows)
            .any(|row| row.len() != payload.columns.len())
    {
        return false;
    }
    let textual: Vec<_> = payload
        .columns
        .iter()
        .enumerate()
        .map(|(index, field)| {
            let numeric_x = matches!(
                block.kind.name(),
                "scatter" | "histogram" | "density" | "ecdf" | "bin2d" | "hexbin"
            ) || matches!(block.kind.name(), "line" | "area")
                && exact.iter().all(|row| row[index].is_number());
            reads_cell_text(block, field, numeric_x)
        })
        .collect();
    exact
        .iter()
        .zip(&payload.rows)
        .enumerate()
        .all(|(row, (exact, positions))| {
            payload
                .columns
                .iter()
                .zip(&textual)
                .zip(exact)
                .zip(positions)
                .all(|(((field, textual), exact), step)| {
                    let shown = payload
                        .shown
                        .get(field)
                        .and_then(|values| values.get(row))
                        .unwrap_or(step);
                    let decoded = payload
                        .quant
                        .get(field)
                        .zip(step.as_u64())
                        .map(|(grid, index)| Value::from(grid.at(index)));
                    let position = decoded.as_ref().unwrap_or(step);
                    if !(equal(exact, position) && equal(shown, position)) {
                        return false;
                    }
                    if *textual && !matches!(exact, Value::String(_) | Value::Bool(_) | Value::Null)
                    {
                        let text = richview_chart::rows::text_value(position);
                        return richview_chart::rows::text_value(exact) == text
                            && richview_chart::rows::text_value(shown) == text;
                    }
                    true
                })
        })
}

fn draw(
    checked: Checked<'_>,
    options: &PrepareOptions,
    draw_scale: Option<f64>,
    frame_width: Option<f64>,
) -> Result<(Drawing, Option<Projected>, bool), Vec<Diagnostic>> {
    let Checked {
        spec,
        table,
        mut diagnostics,
        theme,
        print,
        figure,
        preset,
        theme_input,
    } = checked;
    if !options.width.is_finite() || !(1.0..=32_768.0).contains(&options.width) {
        diagnostics.push(schema_error(
            "options.width",
            "Expected a width between 1 and 32768 pixels",
        ));
    }
    if table.is_none() && !has_errors(&diagnostics) {
        diagnostics.push(schema_error(
            "chart.data",
            "Supply the data as rows, typed columns or data.inline",
        ));
    }
    if has_errors(&diagnostics) {
        return Err(diagnostics);
    }
    let Some(table) = table else {
        return Err(diagnostics);
    };
    let Some(block) = ChartBlock::from_value(&spec) else {
        diagnostics.push(
            Diagnostic::new(
                "error",
                "chart.invalid",
                "The chart block could not be read",
                "chart",
            )
            .with_location(None, "chart"),
        );
        return Err(diagnostics);
    };
    let payload_options = || PayloadOptions {
        theme: &theme,
        print: print.as_ref(),
        lang: &options.locale,
        colors: &[],
    };
    let engine_options = Options {
        width: frame_width.unwrap_or_else(|| (options.width - 2.0 * figure.inset).max(1.0)),
        lang: options.locale.clone(),
        ..Options::default()
    };
    let typed = if draw_scale.is_some() {
        project_line(&spec, &block, &table, payload_options())
    } else {
        None
    };
    let (mut payload, geometry, state, projected, reuse) = if let Some(line) = typed {
        let opts = Options {
            grids: line.payload.quant.clone(),
            draw_scale,
            ..engine_options
        };
        let columns = View {
            names: &line.payload.columns,
            data: &line.exact,
            quant: &line.payload.quant,
            shown: &[],
            show_values: true,
            kept: None,
        };
        let geometry =
            layout_columns_indexed(&block, &columns, &theme, &opts, &LayoutData::default());
        let reuse = line.projected.matches_exact;
        (
            line.payload,
            geometry,
            Vec::new(),
            Some(line.projected),
            reuse,
        )
    } else {
        let (mut payload, exact) = prepare_payload(
            &spec,
            &block,
            &table.rows(),
            &table.columns,
            "chart",
            payload_options(),
        );
        let matches_exact =
            frame_width.is_some() && rows_match_projection(&block, &exact, &payload);
        let objects = Payload {
            rows: exact,
            ..payload.clone()
        }
        .objects();
        let controls = Controls::parse(&spec, &objects);
        let state = controls.initial();
        let reuse = matches_exact && controls.is_empty();
        let engine_options = Options {
            grids: payload.quant.clone(),
            draw_scale: draw_scale.filter(|_| reuse),
            ..engine_options
        };
        let projected = if reuse {
            richview_chart::columns::package_line_projection(&payload).map(|mut columns| {
                columns.matches_exact = true;
                columns
            })
        } else {
            None
        };
        let geometry = if let Some(projected) = &projected {
            let columns = View {
                names: &payload.columns,
                data: &projected.data,
                quant: &payload.quant,
                shown: &projected.shown,
                show_values: false,
                kept: None,
            };
            let geometry = layout_columns_indexed(
                &block,
                &columns,
                &theme,
                &engine_options,
                &LayoutData::default(),
            );
            payload.rows = Vec::new();
            payload.shown.clear();
            geometry
        } else if let Some(resolved) = controls.chart(&spec, &objects, &state) {
            let options = controls.options(&spec, &objects, &state, &theme, &engine_options);
            layout(&resolved.block, &resolved.rows, &theme, &options)
        } else {
            layout(&block, &objects, &theme, &engine_options)
        };
        (payload, geometry, state, projected, reuse)
    };
    diagnostics_of(&geometry, "chart", None, &mut diagnostics);
    if has_errors(&diagnostics) {
        return Err(diagnostics);
    }
    if !geometry.derived.is_empty() {
        payload.derived.push(StateDerived {
            state,
            derived: geometry.derived.clone(),
        });
    }
    apply_package_style(&mut payload, &figure, &preset, theme_input);
    Ok((
        Drawing {
            prepared: Prepared {
                v: 1,
                payload,
                diagnostics,
            },
            geometry,
            figure,
            embed_fonts: options.embed_fonts,
        },
        projected,
        reuse,
    ))
}

fn apply_package_style(payload: &mut Payload, figure: &FigureStyle, preset: &str, theme: Value) {
    figure.apply(payload);
    payload.block[fonts::PRESET] = Value::from(preset);
    payload.block[theme::PACKAGE_STYLE] = theme;
    let ids = fonts::chart_fonts(payload)
        .map(|face| Value::from(face.id))
        .collect();
    payload.block["_rvPackageFonts"] = Value::Array(ids);
}
