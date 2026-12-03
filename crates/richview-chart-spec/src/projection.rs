//! Project data to the precision the chart author chose.
use crate::{ColumnValues, Table};
use richview_chart::block::{ChartBlock, ChartType};
use richview_chart::columns::{Column, Columns, Projected, check_dimensions};
use richview_chart::layout::ChartTheme;
use richview_chart::numbers::{self, Kind, Locale};
use richview_chart::payload::{Payload, Quant, file_name};
use richview_chart::{reader_controls::Controls, rows};
use serde_json::{Number, Value, json};
use std::collections::BTreeMap;

/// The format a column's numbers are rounded to. Positional columns keep the digits that tell
/// their distinct values apart, so rounding never merges two positions.
fn rounding(values: &[f64], format: numbers::Format, positional: bool) -> numbers::Format {
    if !positional {
        return format;
    }
    let distinct = |f: &numbers::Format| {
        let mut v: Vec<f64> = values.iter().map(|x| numbers::shown(*x, f)).collect();
        v.sort_by(f64::total_cmp);
        v.dedup();
        v.len()
    };
    let mut exact = values.to_vec();
    exact.sort_by(f64::total_cmp);
    exact.dedup();
    let mut f = format;
    if f.kind == Kind::Year && distinct(&f) < exact.len() {
        f.kind = Kind::Auto;
    }
    while f.digits < numbers::MAX_DIGITS && distinct(&f) < exact.len() {
        f.digits += 1;
    }
    f
}

/// The payload's rows in the three forms the figure needs (TYP-36).
pub struct Projection {
    pub columns: Vec<String>,
    /// Numbers at the author's readout precision.
    pub shown: Vec<Vec<Value>>,
    /// The same rows with every numeric channel at its exact source value, for layout.
    pub exact: Vec<Vec<Value>>,
    /// For each numeric channel column, the axis it sits on; the columns of one axis share a
    /// grid. `None` for any other column.
    pub axis: Vec<Option<String>>,
    /// The format each plotted column's numbers are shown in; `None` for a column only the
    /// controls read.
    pub formats: Vec<Option<numbers::Format>>,
}

/// Project rows over every view a chart's controls can show (FEA-BR-04, FEA-BR-05): each column at
/// the precision of the first view that plots it, and the fields the controls read (`keys`)
/// with the digits that tell their values apart.
pub fn project_views(
    views: &[ChartBlock],
    keys: &[String],
    rows: &[Value],
    order: &[String],
) -> Projection {
    let mut columns: Vec<String> = Vec::new();
    for c in views
        .iter()
        .flat_map(ChartBlock::referenced_fields)
        .chain(keys.iter().cloned())
    {
        if !columns.contains(&c) {
            columns.push(c);
        }
    }
    if !order.is_empty() {
        columns.sort_by_key(|c| order.iter().position(|o| o == c).unwrap_or(usize::MAX));
    }
    let view_of = |c: &str| {
        views
            .iter()
            .find(|b| b.referenced_fields().iter().any(|f| f == c))
            .unwrap_or(&views[0])
    };
    let is = |field: &Option<String>, c: &str| field.as_deref() == Some(c);
    // Channels whose text is a number: values, bounds, sizes, a heatmap's colour and a numeric x (always numeric for a histogram, density or ECDF).
    let numeric = |c: &str| {
        let block = view_of(c);
        let e = &block.encoding;
        // A heatmap draws its x and y as categories, whatever they hold; its colour is the
        // measure.
        if block.kind == ChartType::Heatmap && (is(&e.x, c) || is(&e.y, c)) {
            return false;
        }
        // A channel that places a mark by a measured value is numeric when every value in it is;
        // identifiers, names and categories travel as written.
        // The shared scale map names x/colour even when they hold categories. Their numeric
        // eligibility is decided below, rather than inferred from decimal-looking identifiers.
        let extra_numeric = block
            .scale_of(c)
            .is_some_and(|scale| !matches!(scale.as_str(), "x" | "color"))
            && rows
                .iter()
                .filter_map(|r| r.get(c))
                .any(|v| !rows::is_missing(v))
            && rows
                .iter()
                .filter_map(|r| r.get(c))
                .filter(|v| !rows::is_missing(v))
                .all(|v| match v {
                    Value::Number(_) => true,
                    Value::String(t) => matches!(rows::parse_decimal(t), Some(Ok(_))),
                    _ => false,
                });
        extra_numeric
            || is(&e.y, c)
            || is(&e.lower, c)
            || is(&e.upper, c)
            || is(&e.size, c)
            || (is(&e.color, c) && block.kind == ChartType::Heatmap)
            || (is(&e.x, c)
                && (block.kind == ChartType::Histogram
                    || matches!(block.kind.name(), "density" | "ecdf")
                    || rows::x_kind(block.kind, c, rows) == rows::XKind::Numeric))
    };
    let number = |v: &Value, text_numbers: bool| -> Option<f64> {
        match v {
            Value::Number(n) => n.as_f64().filter(|v| v.is_finite()),
            Value::String(t) if text_numbers => match rows::parse_decimal(t) {
                Some(Ok(v)) => Some(v),
                _ => None,
            },
            _ => None,
        }
    };
    // A field only the controls read keeps its source value: frames and filter options match it
    // as written.
    let plotted = |c: &str| {
        views
            .iter()
            .any(|b| b.referenced_fields().iter().any(|f| f == c))
    };
    let plans: Vec<Option<(numbers::Format, bool)>> = columns
        .iter()
        .map(|c| {
            if !plotted(c) {
                return None;
            }
            let block = view_of(c);
            let e = &block.encoding;
            let axis = if is(&e.x, c) {
                &block.x
            } else if is(&e.color, c) {
                &block.color
            } else {
                &block.y
            };
            let format = block.readout_format(axis, Locale::EnUs);
            // A `detail` column whose every value is a decimal is a measure shown in readouts,
            // the Table and the CSV: it travels at the author's precision, not as written.
            let decimal_detail = e.detail.iter().any(|d| d == c)
                && rows
                    .iter()
                    .filter_map(|r| r.get(c))
                    .any(|v| !rows::is_missing(v))
                && rows
                    .iter()
                    .filter_map(|r| r.get(c))
                    .filter(|v| !rows::is_missing(v))
                    .all(|v| match v {
                        Value::Number(_) => true,
                        Value::String(t) => matches!(rows::parse_decimal(t), Some(Ok(_))),
                        _ => false,
                    });
            let text_numbers = numeric(c) || decimal_detail;
            let positional = keys.contains(c)
                || is(&e.x, c)
                || is(&e.facet, c)
                || is(&e.label, c)
                || block.is_extra_channel(c);
            let values: Vec<f64> = rows
                .iter()
                .filter_map(|r| r.get(c).and_then(|v| number(v, text_numbers)))
                .collect();
            Some((rounding(&values, format, positional), text_numbers))
        })
        .collect();
    let exact = rows
        .iter()
        .map(|r| {
            columns
                .iter()
                .zip(&plans)
                .map(|(c, plan)| match (r.get(c), plan) {
                    (Some(v), Some((_, true))) => match number(v, true) {
                        Some(n) => json!(n),
                        None if v.is_number() => Value::Null,
                        None => v.clone(),
                    },
                    (Some(v), _) => v.clone(),
                    (None, _) => Value::Null,
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    // A field the controls read keeps its value as written, so frames and options still match.
    let axis = plans
        .iter()
        .zip(&columns)
        .map(|(p, c)| {
            if !matches!(p, Some((_, true))) || !numeric(c) || keys.contains(c) {
                return None;
            }
            let block = view_of(c);
            block.scale_of(c)
        })
        .collect();
    let shown = rows
        .iter()
        .map(|r| {
            columns
                .iter()
                .zip(&plans)
                .map(|(c, plan)| match (r.get(c), plan) {
                    (Some(v), None) => v.clone(),
                    (Some(v), Some((format, text_numbers))) => match number(v, *text_numbers) {
                        Some(n) => {
                            let shown = numbers::shown(n, format);
                            if shown.fract() == 0.0 && shown.abs() < 9.0e15 {
                                json!(shown as i64)
                            } else {
                                json!(shown)
                            }
                        }
                        None if v.is_number() => Value::Null,
                        None => v.clone(),
                    },
                    (None, _) => Value::Null,
                })
                .collect()
        })
        .collect();
    Projection {
        columns,
        shown,
        exact,
        axis,
        formats: plans
            .into_iter()
            .map(|p| p.map(|(format, _)| format))
            .collect(),
    }
}

/// Report context that accompanies the projected data.
pub struct PayloadOptions<'a> {
    pub theme: &'a ChartTheme,
    pub print: Option<&'a ChartTheme>,
    pub lang: &'a str,
    pub colors: &'a [(String, usize)],
}

fn base_payload(
    value: &Value,
    block: &ChartBlock,
    id: &str,
    options: PayloadOptions<'_>,
) -> Payload {
    let mut embedded = value.clone();
    if let Some(map) = embedded.as_object_mut() {
        map.remove("data");
    }
    Payload {
        id: id.to_owned(),
        block: embedded,
        theme: options.theme.clone(),
        print: options.print.filter(|p| *p != options.theme).cloned(),
        lang: options.lang.to_owned(),
        colors: options.colors.to_vec(),
        file: file_name(&block.title),
        ..Payload::default()
    }
}

pub(crate) struct LineProjection {
    pub payload: Payload,
    pub exact: Columns,
    pub projected: Projected,
}

/// Extents and the finest decimal sample when every typed integer survives rounding unchanged.
fn unchanged_integer_extent(
    values: &[Option<i64>],
    format: &numbers::Format,
) -> Option<([f64; 2], f64)> {
    // All integers below this bound have unambiguous shortest round-trip decimal text.
    const INTEGER_LIMIT: u64 = 10_u64.pow(15);
    let limit = numbers::unchanged_integer_limit(format);

    let mut present = values.iter().flatten().copied();
    let first = present.next()?;
    let (mut min, mut max) = (first, first);
    let mut divisor = INTEGER_LIMIT as i64;
    let mut finest = 0;
    for value in std::iter::once(first).chain(present) {
        min = min.min(value);
        max = max.max(value);
        if divisor > 1 {
            while value % divisor != 0 {
                divisor /= 10;
                finest = value;
            }
        }
    }

    // The sample with the fewest trailing zeroes sets Quant's shown decimal resolution.
    (min.unsigned_abs().max(max.unsigned_abs()) < limit)
        .then_some(([min as f64, max as f64], finest as f64))
}

fn stored_number(n: f64) -> Option<Number> {
    if n.fract() == 0.0 && n.abs() < 9.0e15 {
        Some(Number::from(n as i64))
    } else {
        Number::from_f64(n)
    }
}

/// A value's shortest decimal is unambiguous in this bounded fixed-point range.
const DECIMAL_SCALE: i64 = 1_000_000;
const DECIMAL_LIMIT: f64 = 100_000_000.0;

fn fixed_decimal(n: f64) -> Option<i64> {
    if n.abs() >= DECIMAL_LIMIT || !n.is_finite() {
        return None;
    }
    let coefficient = (n * DECIMAL_SCALE as f64).round() as i64;
    (coefficient as f64 / DECIMAL_SCALE as f64 == n).then_some(coefficient)
}

fn disclosed_decimal(n: f64, coefficient: i64, format: &numbers::Format) -> Option<i64> {
    let magnitude = coefficient.unsigned_abs();
    let unit = match format.kind {
        Kind::Year => DECIMAL_SCALE as u64,
        _ if magnitude == 0 => 1,
        kind => {
            let digits = if kind == Kind::Percent {
                format.digits
            } else {
                numbers::effective_digits(n, format.digits)
            };
            let drop_digits = (magnitude.ilog10() + 1).saturating_sub(u32::from(digits.max(1)));
            10_u64.pow(drop_digits)
        }
    };
    let rounded = (magnitude + unit / 2) / unit * unit;
    let cap = match format.kind {
        Kind::Auto => 10_000 * DECIMAL_SCALE as u64,
        Kind::NumberCompact => 1_000 * DECIMAL_SCALE as u64,
        _ => u64::MAX,
    };
    if rounded >= cap {
        return None;
    }
    Some(if coefficient < 0 {
        -(rounded as i64)
    } else {
        rounded as i64
    })
}

struct FixedDecimalProjection {
    shown: Vec<Option<Number>>,
    grid: Option<Quant>,
}

/// Project a column whose source and disclosed decimal values admit exact fixed-point arithmetic.
fn project_fixed_decimals(
    values: &[Option<f64>],
    format: &numbers::Format,
    positional: bool,
) -> Option<FixedDecimalProjection> {
    let mut shown = Vec::with_capacity(values.len());
    let mut extent = [f64::INFINITY, f64::NEG_INFINITY];
    let mut fraction = None;
    let mut divisor = 10 * DECIMAL_LIMIT as i64 * DECIMAL_SCALE;
    let mut finest = 0;
    for value in values {
        let Some(n) = *value else {
            shown.push(None);
            continue;
        };
        let coefficient = fixed_decimal(n)?;
        let rounded = disclosed_decimal(n, coefficient, format)?;
        if positional && rounded != coefficient {
            return None;
        }
        extent[0] = extent[0].min(n);
        extent[1] = extent[1].max(n);
        if fraction.is_none() && coefficient % DECIMAL_SCALE != 0 {
            fraction = Some(n);
        }
        if divisor > 1 {
            while rounded % divisor != 0 {
                divisor /= 10;
                finest = rounded;
            }
        }
        shown.push(stored_number(rounded as f64 / DECIMAL_SCALE as f64));
    }
    // Extents alone can be integers even when the column has fractional interior values.
    let grid = Quant::for_values(
        extent.into_iter().chain(fraction),
        [finest as f64 / DECIMAL_SCALE as f64],
    );
    Some(FixedDecimalProjection { shown, grid })
}

/// Project the typed x and y fields of an ordinary line without building row objects.
pub(crate) fn project_line(
    value: &Value,
    block: &ChartBlock,
    table: &Table,
    options: PayloadOptions<'_>,
) -> Option<LineProjection> {
    let rows = table.row_count();
    if rows < 512
        || block.kind != ChartType::Line
        || block.highlight.is_some()
        || !block.annotations.is_empty()
        || value.get("controls").is_some()
        || block.encoding.color.is_some()
        || block.encoding.facet.is_some()
        || block.encoding.label.is_some()
        || !block.encoding.detail.is_empty()
    {
        return None;
    }
    let x = block.encoding.x.as_deref()?;
    let y = block.encoding.y.as_deref()?;
    if x == y || check_dimensions(rows, 4).is_err() {
        return None;
    }
    let mut payload = base_payload(value, block, "chart", options);
    let mut positions = Vec::new();
    let mut exact = Vec::new();
    let mut shown_columns = BTreeMap::new();
    let mut matches_exact = true;
    for field in table
        .columns
        .iter()
        .filter(|name| name.as_str() == x || name.as_str() == y)
    {
        let is_x = field == x;
        let source = table.column(field)?;
        payload.columns.push(field.clone());
        if is_x && let ColumnValues::TimestampMillis(values) = source {
            let timestamps = values.iter().copied().collect::<Option<Vec<_>>>()?;
            let dates = Column::TimestampMillis(timestamps.into());
            exact.push(dates.clone());
            positions.push(dates);
            continue;
        }
        let values = source.numbers()?;
        if is_x && values.clone().any(|n| n.is_none()) {
            return None;
        }
        let axis = if is_x { &block.x } else { &block.y };
        let mut format = block.readout_format(axis, Locale::EnUs);
        let unchanged_integers = match source {
            ColumnValues::Integer(cells) => unchanged_integer_extent(cells, &format),
            _ => None,
        };
        let fixed_decimals = match source {
            ColumnValues::Number(cells) => project_fixed_decimals(cells, &format, is_x),
            _ => None,
        };
        let (shown, grid) = if let Some(fixed) = fixed_decimals {
            (fixed.shown, fixed.grid)
        } else {
            if is_x && unchanged_integers.is_none() {
                format = rounding(&values.clone().flatten().collect::<Vec<_>>(), format, true);
            }
            let shown: Vec<_> = values
                .clone()
                .map(|n| {
                    n.and_then(|n| {
                        let disclosed = if unchanged_integers.is_some() {
                            n
                        } else {
                            numbers::shown(n, &format)
                        };
                        stored_number(disclosed)
                    })
                })
                .collect();
            let grid = if let Some((extent, finest)) = unchanged_integers {
                Quant::for_values(extent, [finest])
            } else {
                Quant::for_values(
                    values.clone().flatten(),
                    shown.iter().filter_map(|n| n.as_ref()?.as_f64()),
                )
            };
            (shown, grid)
        };
        if let Some(grid) = grid {
            let indexes = values
                .clone()
                .zip(&shown)
                .map(|(n, shown)| {
                    n.map(|n| {
                        let unchanged = unchanged_integers.is_some()
                            || shown.as_ref().and_then(Number::as_f64) == Some(n);
                        let index = if unchanged {
                            grid.index(n)
                        } else {
                            grid.index_shown(n, &format)
                        };
                        matches_exact &= unchanged && grid.at(index) == n;
                        Number::from(index)
                    })
                })
                .collect();
            positions.push(Column::Numbers(indexes));
            shown_columns.insert(field.clone(), Column::Numbers(shown));
            payload.quant.insert(field.clone(), grid);
        } else {
            matches_exact &= unchanged_integers.is_some()
                || values
                    .clone()
                    .zip(&shown)
                    .all(|(value, shown)| value == shown.as_ref().and_then(Number::as_f64));
            positions.push(Column::Numbers(shown));
        }
        exact.push(match source {
            ColumnValues::Integer(cells) if !is_x && unchanged_integers.is_some() => {
                match cells.iter().copied().collect::<Option<Vec<_>>>() {
                    Some(values) => Column::IntegerMeasures(values.into()),
                    None => Column::Numbers(values.map(|n| n.and_then(Number::from_f64)).collect()),
                }
            }
            _ => Column::Numbers(values.map(|n| n.and_then(Number::from_f64)).collect()),
        });
    }
    if exact.len() != 2 {
        return None;
    }
    let shown = shown_columns.keys().cloned().collect();
    positions.extend(shown_columns.into_values());
    Some(LineProjection {
        payload,
        exact: Columns {
            rows,
            columns: exact,
        },
        projected: Projected {
            data: Columns {
                rows,
                columns: positions,
            },
            shown,
            matches_exact,
        },
    })
}

/// Assemble the runtime payload and the exact rows used for native layout.
pub fn payload(
    value: &Value,
    block: &ChartBlock,
    projection: Projection,
    id: &str,
    options: PayloadOptions<'_>,
) -> (Payload, Vec<Vec<Value>>) {
    // Numeric channels travel on a 4,096-step grid per column and, for the Table and the CSV,
    // at the author's precision; layout runs on the exact rows (TYP-36).
    let Projection {
        columns,
        shown,
        exact,
        axis,
        formats,
    } = projection;
    let mut quant = std::collections::BTreeMap::new();
    let mut shown_columns = std::collections::BTreeMap::new();
    // Nothing exact reaches the page: a plotted column off the grid carries its author-precision
    // value, and one grid serves every column of an axis, so equal values stay equal.
    let mut projected = shown.clone();
    let mut grids: std::collections::BTreeMap<String, Quant> = std::collections::BTreeMap::new();
    for kind in axis
        .iter()
        .flatten()
        .collect::<std::collections::BTreeSet<_>>()
    {
        let grid = Quant::for_values(
            columns
                .iter()
                .enumerate()
                .filter(|(i, _)| axis[*i].as_ref() == Some(kind))
                .flat_map(|(at, _)| exact.iter().filter_map(move |r| r[at].as_f64())),
            columns
                .iter()
                .enumerate()
                .filter(|(i, _)| axis[*i].as_ref() == Some(kind))
                .flat_map(|(at, _)| shown.iter().filter_map(move |r| r[at].as_f64())),
        );
        if let Some(grid) = grid {
            grids.insert(kind.clone(), grid);
        }
    }
    for (at, name) in columns.iter().enumerate() {
        let Some(grid) = axis[at].as_ref().and_then(|kind| grids.get(kind)) else {
            continue;
        };
        // A value shown coarser than a refined grid's step sits no finer than it shows.
        let format = formats[at].clone().unwrap_or_default();
        for (row, exact_row) in projected.iter_mut().zip(&exact) {
            if let Some(n) = exact_row[at].as_f64() {
                row[at] = json!(grid.index_shown(n, &format));
            }
        }
        shown_columns.insert(
            name.clone(),
            shown.iter().map(|r| r[at].clone()).collect::<Vec<_>>(),
        );
        quant.insert(name.clone(), grid.clone());
    }
    // The payload carries the block without its rows; the rows travel once, projected.
    let payload = Payload {
        columns,
        rows: projected,
        quant,
        shown: shown_columns,
        ..base_payload(value, block, id, options)
    };
    (payload, exact)
}

/// Project every view a chart's controls can show and assemble its runtime payload.
pub fn prepare_payload(
    value: &Value,
    block: &ChartBlock,
    rows: &[Value],
    order: &[String],
    id: &str,
    options: PayloadOptions<'_>,
) -> (Payload, Vec<Vec<Value>>) {
    let authored = Controls::parse(value, rows);
    let projection = if authored.is_empty() {
        project_views(std::slice::from_ref(block), &[], rows, order)
    } else {
        let views: Vec<ChartBlock> = authored
            .views(value)
            .iter()
            .filter_map(ChartBlock::from_value)
            .collect();
        let views = if views.is_empty() {
            vec![block.clone()]
        } else {
            views
        };
        project_views(&views, &authored.fields(value), rows, order)
    };
    payload(value, block, projection, id, options)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Column;
    use richview_chart::columns::View;

    #[test]
    fn decimal_projection_matches_disclosure_and_quantization() {
        let cases = [
            (Kind::Number, 1, [-1.5, 0.125, 1.5, 0.022, 0.0]),
            (Kind::Number, 3, [-12.345, 2.675, 12.345, 5.5, 0.0]),
            (Kind::Percent, 3, [-0.1255, 0.06355, 0.1255, 1.999, 0.0]),
            (Kind::Percent, 4, [-1.0, 0.125, 1.0, 0.091, 0.0]),
            (Kind::Number, 10, [-10_000.123, 0.001, 10_000.123, 1.0, 0.0]),
            (
                Kind::Number,
                1,
                [
                    99_999_999.5,
                    98_000_000.0,
                    99_000_001.0,
                    99_999_999.0,
                    99_500_000.0,
                ],
            ),
        ];
        for (kind, digits, sample) in cases {
            let format = numbers::Format {
                kind,
                digits,
                unit: None,
                locale: Locale::EnUs,
            };
            let baseline = sample.map(|n| numbers::shown(n, &format));
            let baseline_grid = Quant::for_values(sample, baseline);
            let mut cells = sample.map(Some).to_vec();
            cells.push(None);
            let projected = project_fixed_decimals(&cells, &format, false).unwrap();
            let disclosed: Vec<_> = projected
                .shown
                .iter()
                .filter_map(|n| n.as_ref()?.as_f64())
                .collect();
            assert_eq!(disclosed, baseline);
            assert_eq!(projected.grid, baseline_grid);
            assert!(projected.shown.last().unwrap().is_none());
            if sample[0] == -1.5 {
                assert_eq!(disclosed, [-2.0, 0.1, 2.0, 0.02, 0.0]);
                assert!(project_fixed_decimals(&cells, &format, true).is_none());
            }
        }
        let format = numbers::Format {
            kind: Kind::Number,
            digits: 3,
            unit: None,
            locale: Locale::EnUs,
        };
        assert!(project_fixed_decimals(&[Some(0.1234567)], &format, false).is_none());
    }

    #[test]
    fn integer_extent_proves_author_precision_and_grid_at_boundaries() {
        let cases = [
            (Kind::Number, 3, [-9_999, 999, 1_000, 0], true),
            (Kind::Number, 3, [-10_001, 999, 1_000, 0], false),
            (Kind::Number, 6, [-80_010, -20_000, 70_000, 0], true),
            (Kind::Number, 4, [0, 0, 0, 0], true),
            (Kind::Auto, 3, [-9_999, 999, 1_000, 0], true),
            (Kind::NumberCompact, 3, [-999, 12, 999, 0], true),
            (Kind::NumberCompact, 3, [-1_000, 12, 999, 0], false),
            (Kind::Percent, 3, [-999, 12, 999, 0], true),
        ];
        for (kind, digits, sample, proven) in cases {
            let format = numbers::Format {
                kind,
                digits,
                unit: None,
                locale: Locale::EnUs,
            };
            let proof = unchanged_integer_extent(&sample.map(Some), &format);
            assert_eq!(proof.is_some(), proven, "{kind:?} {sample:?}");
            if let Some((extent, finest)) = proof {
                let exact = sample.map(|n| n as f64);
                let shown = exact.map(|n| numbers::shown(n, &format));
                assert_eq!(exact, shown);
                assert_eq!(
                    Quant::for_values(extent, [finest]),
                    Quant::for_values(exact, shown)
                );
            }
        }
    }

    #[test]
    fn typed_projection_only_passes_disclosed_cells_to_the_reader() {
        let spec = json!({
            "type": "line", "title": "Typed precision",
            "encoding": {"x": "x", "y": "y"},
            "axes": {"x": {"format": "number", "digits": 8}, "y": {"format": "number"}},
            "digits": 3, "readout_digits": 3,
        });
        let block = ChartBlock::from_value(&spec).unwrap();
        let sample = [Some(-12_345), Some(12_345), Some(10_000), Some(0), None];
        let table = Table::from_columns(vec![
            Column {
                name: "x".into(),
                values: ColumnValues::Integer((0..512).map(|i| Some(i * 11)).collect()),
            },
            Column {
                name: "y".into(),
                values: ColumnValues::Integer((0..512).map(|i| sample[i % sample.len()]).collect()),
            },
        ])
        .unwrap();
        let theme = ChartTheme::default();
        let projected = project_line(
            &spec,
            &block,
            &table,
            PayloadOptions {
                theme: &theme,
                print: None,
                lang: "en-US",
                colors: &[],
            },
        )
        .unwrap();
        let reader = View {
            names: &projected.payload.columns,
            data: &projected.projected.data,
            quant: &projected.payload.quant,
            shown: &projected.projected.shown,
            show_values: true,
            kept: None,
        };
        assert_eq!(reader.cell(0, "y"), json!(-12_300));
        assert_eq!(reader.cell(1, "y"), json!(12_300));
        assert_eq!(reader.cell(3, "y"), json!(0));
        assert_eq!(reader.cell(4, "y"), Value::Null);
        assert!(!projected.projected.matches_exact);
    }
    #[test]
    fn typed_projection_matches_general_values_and_indices_across_formats() {
        let mut sweep = vec![None, Some(-0.0), Some(0.0), Some(99_999_999.999_999)];
        for exponent in -6..=7 {
            let unit = 10_f64.powi(exponent);
            for digit in [1.0, 1.25, 1.5, 2.675, 9.499_999, 9.5, 9.95, 9.99, 9.999_999] {
                for sign in [-1.0, 1.0] {
                    let scaled = (digit * unit * sign * DECIMAL_SCALE as f64).round();
                    let n = scaled / DECIMAL_SCALE as f64;
                    if n.abs() < DECIMAL_LIMIT {
                        sweep.push(Some(n));
                    }
                }
            }
        }
        let shapes = [
            sweep.as_slice(),
            &[Some(10_000.123), Some(10_000.124), Some(10_050.234), None],
            &[Some(-1.0), Some(-0.125), Some(0.125), Some(1.0)],
            &[Some(0.0), Some(-0.0), None],
            &[None, None],
            &[Some(-1e-320), Some(1e-12), Some(1e15), Some(f64::MAX)],
        ];
        let theme = ChartTheme::default();
        for kind in ["number", "percent", "auto", "number_compact", "year"] {
            for digits in [1, 2, 3, 4, 10, 15, 17] {
                for shape in shapes {
                    let spec = json!({
                        "type":"line", "title":"Differential precision",
                        "encoding":{"x":"time","y":"y"},
                        "axes":{"y":{"format":kind}}, "digits":digits, "readout_digits":digits,
                    });
                    let block = ChartBlock::from_value(&spec).unwrap();
                    let format = block.readout_format(&block.y, Locale::EnUs);
                    let cells: Vec<_> = (0..512).map(|i| shape[i % shape.len()]).collect();
                    let projected = Table::from_columns(vec![
                        Column {
                            name: "time".into(),
                            values: ColumnValues::TimestampMillis(
                                (0..512).map(|i| Some(i * 3_600_000)).collect(),
                            ),
                        },
                        Column {
                            name: "y".into(),
                            values: ColumnValues::Number(cells.clone()),
                        },
                    ])
                    .unwrap();
                    let projection = project_line(
                        &spec,
                        &block,
                        &projected,
                        PayloadOptions {
                            theme: &theme,
                            print: None,
                            lang: "en-US",
                            colors: &[],
                        },
                    )
                    .unwrap();
                    let shown: Vec<_> = cells
                        .iter()
                        .map(|n| n.and_then(|n| stored_number(numbers::shown(n, &format))))
                        .collect();
                    let grid = Quant::for_values(
                        cells.iter().flatten().copied(),
                        shown.iter().filter_map(|n| n.as_ref()?.as_f64()),
                    );
                    assert_eq!(
                        projection.payload.quant.get("y"),
                        grid.as_ref(),
                        "{kind}, {digits}"
                    );
                    let shown_view = View {
                        names: &projection.payload.columns,
                        data: &projection.projected.data,
                        quant: &projection.payload.quant,
                        shown: &projection.projected.shown,
                        show_values: true,
                        kept: None,
                    };
                    let grid_view = View {
                        show_values: false,
                        ..shown_view
                    };
                    for (row, (&value, shown)) in cells.iter().zip(shown).enumerate() {
                        assert_eq!(
                            shown_view.cell(row, "y"),
                            shown.clone().map_or(Value::Null, Value::Number),
                            "{kind}, {digits}, {value:?}"
                        );
                        let position = grid
                            .as_ref()
                            .zip(value)
                            .map(|(grid, x)| grid.at(grid.index_shown(x, &format)));
                        assert_eq!(
                            grid_view.cell(row, "y").as_f64(),
                            position.or_else(|| shown.as_ref().and_then(Number::as_f64)),
                            "{kind}, {digits}, {value:?}"
                        );
                    }
                }
            }
        }
        for n in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            DECIMAL_LIMIT,
            0.000_000_1,
        ] {
            assert_eq!(fixed_decimal(n), None);
        }
    }

    #[test]
    fn positional_collisions_keep_the_existing_precision_selection() {
        let values = [1.234, 1.235, 1.245, 1.246];
        let format = numbers::Format {
            kind: Kind::Number,
            unit: None,
            digits: 2,
            locale: Locale::EnUs,
        };
        let cells = values.map(Some);
        assert!(project_fixed_decimals(&cells, &format, true).is_none());
        let chosen = rounding(&values, format, true);
        let shown = values.map(|n| numbers::shown(n, &chosen));
        assert!(shown.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(project_fixed_decimals(&cells, &chosen, true).is_some());
    }

    #[test]
    fn integer_y_and_decimal_x_match_general_projection_and_seed_eligibility() {
        let theme = ChartTheme::default();
        let mut eligibility = [false; 2];
        for kind in ["number", "percent", "auto", "number_compact", "year"] {
            for digits in [2, 3, 4, 6] {
                for (x, y) in [
                    ([0.0, 1.0, 2.0, 3.0], [Some(-1), Some(1), None, Some(99)]),
                    (
                        [-0.125, -0.0, 0.125, 0.25],
                        [Some(0), Some(900), Some(20), Some(-70)],
                    ),
                    (
                        [1.234, 1.235, 1.245, 1.246],
                        [Some(-9_999), None, Some(999), Some(1_000)],
                    ),
                    (
                        [-9.999, -0.001, 0.001, 9.999],
                        [Some(-10_001), Some(0), Some(10_001), None],
                    ),
                    (
                        [-1e-7, 0.0, 1e-7, 1e8],
                        [Some(1_000_000_000_000_000), None, Some(1), Some(-1)],
                    ),
                ] {
                    let spec = json!({
                        "type":"line", "title":"Differential positions",
                        "encoding":{"x":"x","y":"y"},
                        "axes":{"x":{"format":kind},"y":{"format":kind}},
                        "digits":digits,"readout_digits":digits,
                    });
                    let block = ChartBlock::from_value(&spec).unwrap();
                    let x = x.map(Some).repeat(128);
                    let y = y.repeat(128);
                    let exact_y = y.iter().map(|n| n.map(|n| n as f64)).collect::<Vec<_>>();
                    let table = Table::from_columns(vec![
                        Column {
                            name: "x".into(),
                            values: ColumnValues::Number(x.clone()),
                        },
                        Column {
                            name: "y".into(),
                            values: ColumnValues::Integer(y),
                        },
                    ])
                    .unwrap();
                    let projection = project_line(
                        &spec,
                        &block,
                        &table,
                        PayloadOptions {
                            theme: &theme,
                            print: None,
                            lang: "en-US",
                            colors: &[],
                        },
                    )
                    .unwrap();
                    let mut matches_exact = true;
                    for (field, exact, axis) in [("x", &x, &block.x), ("y", &exact_y, &block.y)] {
                        let format = block.readout_format(axis, Locale::EnUs);
                        let source = exact.iter().flatten().copied().collect::<Vec<_>>();
                        let format = rounding(&source, format, field == "x");
                        let shown: Vec<_> = exact
                            .iter()
                            .map(|n| n.and_then(|n| stored_number(numbers::shown(n, &format))))
                            .collect();
                        let grid = Quant::for_values(
                            source,
                            shown.iter().filter_map(|n| n.as_ref()?.as_f64()),
                        );
                        assert_eq!(
                            projection.payload.quant.get(field),
                            grid.as_ref(),
                            "{field}, {kind}, {digits}"
                        );
                        let show = View {
                            names: &projection.payload.columns,
                            data: &projection.projected.data,
                            quant: &projection.payload.quant,
                            shown: &projection.projected.shown,
                            show_values: true,
                            kept: None,
                        };
                        let positions = View {
                            show_values: false,
                            ..show
                        };
                        for (row, (&value, shown)) in exact.iter().zip(shown).enumerate() {
                            let disclosed = shown.as_ref().and_then(Number::as_f64);
                            let position = grid
                                .as_ref()
                                .zip(value)
                                .map(|(grid, n)| grid.at(grid.index_shown(n, &format)))
                                .or(disclosed);
                            assert_eq!(
                                show.cell(row, field),
                                shown.map_or(Value::Null, Value::Number),
                                "{field}, {kind}, {digits}, {value:?}"
                            );
                            assert_eq!(
                                positions.cell(row, field).as_f64(),
                                position,
                                "{field}, {kind}, {digits}, {value:?}"
                            );
                            matches_exact &= value == disclosed && value == position;
                        }
                    }
                    assert_eq!(
                        projection.projected.matches_exact, matches_exact,
                        "{kind}, {digits}"
                    );
                    eligibility[usize::from(matches_exact)] = true;
                }
            }
        }
        assert_eq!(eligibility, [true; 2]);
    }
}
