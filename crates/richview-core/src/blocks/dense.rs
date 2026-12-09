//! Dense analytics tables: a pivot from long rows, formats per row, column groups, stubs and
//! sections, heat on a column, row, group, section or the whole table, marked cells and cell
//! icons, and the legend that says what the shades and marks mean. Every rule here reads the
//! value a cell shows, never a finer one (FEA-CH-37), and every colour is the style's own.

use super::{Column, Heat, HeatRange, HeatStyle, Role, column_of, table_number};
use crate::{Diagnostic, escape, text};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap};

/// What a pivot's cell holds when several rows land in it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Aggregate {
    /// Exactly one row a cell; a second is an error, so the table never invents a number.
    One,
    Sum,
    Mean,
    Median,
    Min,
    Max,
    Count,
}

impl Aggregate {
    fn parse(name: Option<&str>) -> Self {
        match name {
            Some("sum") => Self::Sum,
            Some("mean") => Self::Mean,
            Some("median") => Self::Median,
            Some("min") => Self::Min,
            Some("max") => Self::Max,
            Some("count") => Self::Count,
            _ => Self::One,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::One => "value",
            Self::Sum => "sum",
            Self::Mean => "mean",
            Self::Median => "median",
            Self::Min => "lowest",
            Self::Max => "highest",
            Self::Count => "count",
        }
    }

    /// The aggregate of `values`, from `rows` rows of which `values` are the numbers.
    fn of(self, values: &[f64], rows: usize) -> Option<f64> {
        if self == Self::Count {
            return Some(rows as f64);
        }
        if values.is_empty() {
            return None;
        }
        Some(match self {
            Self::One => values[0],
            Self::Sum => values.iter().sum(),
            Self::Mean => values.iter().sum::<f64>() / values.len() as f64,
            Self::Median => {
                let mut sorted = values.to_vec();
                sorted.sort_by(f64::total_cmp);
                let mid = sorted.len() / 2;
                if sorted.len().is_multiple_of(2) {
                    (sorted[mid - 1] + sorted[mid]) / 2.0
                } else {
                    sorted[mid]
                }
            }
            Self::Min => values.iter().copied().fold(f64::INFINITY, f64::min),
            Self::Max => values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            Self::Count => unreachable!(),
        })
    }
}

/// The underlying values of one pivot cell.
#[derive(Default)]
struct Bucket {
    values: Vec<f64>,
    rows: usize,
}

impl Bucket {
    fn add(&mut self, value: Option<f64>) {
        self.rows += 1;
        if let Some(v) = value {
            self.values.push(v);
        }
    }

    fn merge(&mut self, other: &Bucket) {
        self.rows += other.rows;
        self.values.extend(&other.values);
    }
}

fn strings(value: &Value) -> Vec<String> {
    match value {
        Value::String(one) => vec![one.clone()],
        Value::Array(list) => list
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        _ => Vec::new(),
    }
}

/// A table with `pivot` as the plain table it lays out: one row for each combination of the
/// `rows` dimensions and one column for each combination of the `columns` dimensions, in the
/// order the members first appear, each cell the `aggregate` of the rows that land in it. The
/// outer column members become the column groups, the `rows` dimensions the stubs. A `columns`
/// entry for a row dimension sets its heading; one for the value sets the format of every
/// pivoted cell. Totals and subtotals aggregate the underlying rows, never the cells.
pub(super) fn pivot(table: &Value, diagnostics: &mut Vec<Diagnostic>, line: usize) -> Value {
    let spec = &table["pivot"];
    let row_dims = strings(&spec["rows"]);
    let col_dims = strings(&spec["columns"]);
    let value_key = spec["value"].as_str().unwrap_or("value").to_owned();
    let aggregate = Aggregate::parse(spec["aggregate"].as_str());
    let csv = table["_csvNumericText"].as_bool().unwrap_or(false)
        || table["_decimalScales"].get(&value_key).is_some();
    let source: Vec<&Value> = table
        .pointer("/data/inline")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .collect();
    let members = |row: &Value, dims: &[String]| -> Vec<String> {
        dims.iter().map(|d| text(&row[d])).collect()
    };
    let mut row_keys: Vec<Vec<String>> = Vec::new();
    let mut row_first: Vec<&Value> = Vec::new();
    let mut col_keys: Vec<Vec<String>> = Vec::new();
    let mut row_at: HashMap<Vec<String>, usize> = HashMap::new();
    let mut col_at: HashMap<Vec<String>, usize> = HashMap::new();
    let mut cells: HashMap<(usize, usize), Bucket> = HashMap::new();
    let mut duplicate: Option<(Vec<String>, Vec<String>)> = None;
    for row in &source {
        let r = members(row, &row_dims);
        let c = members(row, &col_dims);
        let ri = *row_at.entry(r.clone()).or_insert_with(|| {
            row_keys.push(r.clone());
            row_first.push(row);
            row_keys.len() - 1
        });
        let ci = *col_at.entry(c.clone()).or_insert_with(|| {
            col_keys.push(c.clone());
            col_keys.len() - 1
        });
        let bucket = cells.entry((ri, ci)).or_default();
        if aggregate == Aggregate::One && bucket.rows > 0 && duplicate.is_none() {
            duplicate = Some((r, c));
        }
        bucket.add(table_number(&row[&value_key], csv));
    }
    if let Some((r, c)) = duplicate {
        let cell = r.iter().chain(&c).cloned().collect::<Vec<_>>().join(" · ");
        diagnostics.push(
            Diagnostic::new(
                "error",
                "table.pivot-duplicate",
                format!(
                    "pivot cell '{cell}' gets more than one row, and the default aggregate `one` takes exactly one; the first row is shown"
                ),
                "table.pivot.aggregate",
            )
            .fix("Set pivot.aggregate to sum, mean, median, min, max or count, or add the dimension that tells the rows apart to pivot.rows or pivot.columns")
            .at(line, "table"),
        );
    }
    let totals = spec["totals"].as_str();
    let total_columns = matches!(totals, Some("columns" | "both"));
    let total_row = matches!(totals, Some("rows" | "both"));
    let subtotals = spec["subtotals"].as_bool() == Some(true) && row_dims.len() > 1;
    if aggregate == Aggregate::One && (totals.is_some() || subtotals) {
        diagnostics.push(
            Diagnostic::new(
                "warning",
                "table.pivot-total",
                "pivot totals need an aggregate; with `one` there is nothing to total, so none is shown".to_owned(),
                "table.pivot.totals",
            )
            .fix("Set pivot.aggregate, such as sum or mean, or remove totals and subtotals")
            .at(line, "table"),
        );
    }
    let totals_on = aggregate != Aggregate::One;
    let authored: HashMap<&str, &Value> = table
        .get("columns")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|c| Some((c["key"].as_str()?, c)))
        .collect();
    let value_spec = authored.get(value_key.as_str()).copied();
    let entity_dim = table["entities"]
        .as_str()
        .and_then(|name| col_dims.iter().position(|d| d == name));
    let key_of = |ci: usize| format!("_c{ci}");
    let stats = |bucket: &Bucket| -> Value {
        let lo = bucket.values.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = bucket
            .values
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        json!({"rows": bucket.rows, "low": lo.is_finite().then_some(lo), "high": hi.is_finite().then_some(hi)})
    };
    let cell_value = |bucket: Option<&Bucket>| -> Value {
        bucket
            .and_then(|b| aggregate.of(&b.values, b.rows))
            .filter(|v| v.is_finite())
            .map_or(Value::Null, |v| json!(v))
    };
    let mut out_rows: Vec<Value> = Vec::new();
    let empty = Bucket::default();
    let line_of = |dims: &[String], first: &Value, buckets: &dyn Fn(usize) -> Bucket| -> Value {
        let mut object = Map::new();
        for d in dims {
            object.insert(d.clone(), first[d].clone());
        }
        let mut tips = Map::new();
        let mut all = Bucket::default();
        for ci in 0..col_keys.len() {
            let bucket = buckets(ci);
            object.insert(key_of(ci), cell_value(Some(&bucket)));
            if bucket.rows > 0 {
                tips.insert(key_of(ci), stats(&bucket));
            }
            all.merge(&bucket);
        }
        if total_columns && totals_on {
            object.insert("_total".into(), cell_value(Some(&all)));
            tips.insert("_total".into(), stats(&all));
        }
        object.insert("_stats".into(), Value::Object(tips));
        Value::Object(object)
    };
    for (ri, first) in row_first.iter().enumerate() {
        let row = line_of(&row_dims, first, &|ci| {
            let mut b = Bucket::default();
            if let Some(found) = cells.get(&(ri, ci)) {
                b.merge(found);
            }
            b
        });
        out_rows.push(row);
        let next_outer = row_keys.get(ri + 1).map(|k| &k[0]);
        if subtotals && totals_on && next_outer != Some(&row_keys[ri][0]) {
            let outer = &row_keys[ri][0];
            let members: Vec<usize> = (0..row_keys.len())
                .filter(|&k| &row_keys[k][0] == outer)
                .collect();
            let mut sub = line_of(&row_dims[..1], first, &|ci| {
                let mut b = Bucket::default();
                for &k in &members {
                    b.merge(cells.get(&(k, ci)).unwrap_or(&empty));
                }
                b
            });
            sub[&row_dims[1]] = json!("Subtotal");
            sub["_subtotal"] = json!(true);
            out_rows.push(sub);
        }
    }
    let grand = (total_row && totals_on).then(|| {
        let mut row = line_of(&[], &Value::Null, &|ci| {
            let mut b = Bucket::default();
            for k in 0..row_keys.len() {
                b.merge(cells.get(&(k, ci)).unwrap_or(&empty));
            }
            b
        });
        if let Some(first) = row_dims.first() {
            row[first] = json!("Total");
        }
        row
    });
    let mut columns: Vec<Value> = row_dims
        .iter()
        .map(|d| {
            let mut c = authored
                .get(d.as_str())
                .map_or_else(|| json!({"key": d}), |c| (*c).clone());
            c["stub"] = json!(true);
            c
        })
        .collect();
    for (ci, members) in col_keys.iter().enumerate() {
        let mut c = value_spec.cloned().unwrap_or_else(|| json!({}));
        c["key"] = json!(key_of(ci));
        c["label"] = json!(members.last().cloned().unwrap_or_default());
        c["_groups"] = json!(members[..members.len().saturating_sub(1)]);
        if let Some(at) = entity_dim {
            c["_entity"] = json!(members[at]);
        }
        columns.push(c);
    }
    if total_columns && totals_on {
        let mut c = value_spec.cloned().unwrap_or_else(|| json!({}));
        c["key"] = json!("_total");
        c["label"] = json!("Total");
        c["_role"] = json!("total");
        if let Some(object) = c.as_object_mut() {
            object.remove("heat");
        }
        columns.push(c);
    }
    // `spark` adds a column that draws each row's cells, in column order, as a small chart.
    if let Some(spark) = spec.get("spark").filter(|s| s.is_object()) {
        let mut c = value_spec.cloned().unwrap_or_else(|| json!({}));
        c["key"] = json!("_spark");
        c["label"] = json!(spark["label"].as_str().unwrap_or("Trend"));
        let from: Vec<String> = (0..col_keys.len()).map(key_of).collect();
        let mut drawn = json!({"from": from});
        for field in ["type", "dots"] {
            if let Some(v) = spark.get(field) {
                drawn[field] = v.clone();
            }
        }
        c["spark"] = drawn;
        if let Some(object) = c.as_object_mut() {
            object.remove("heat");
        }
        columns.push(c);
    }
    let mut out = table.clone();
    if let Some(object) = out.as_object_mut() {
        object.remove("pivot");
        object.remove("total");
        object.insert("columns".into(), Value::Array(columns));
        object.insert("_pivot".into(), json!(aggregate.word()));
        if let Some(grand) = grand {
            object.insert("_pivotTotal".into(), grand);
        }
    }
    out["data"]["inline"] = Value::Array(out_rows);
    if let Some(data) = out["data"].as_object_mut() {
        data.remove("columns");
    }
    out
}

/// One `rows` rule: the rows it matches and the format it gives their numbers.
pub(super) struct RowRules {
    /// The rule each row takes, by row.
    pub of_row: Vec<Option<usize>>,
    /// The formatter each rule gives each column, by rule and column.
    columns: Vec<Vec<Column>>,
}

impl RowRules {
    /// The rules of `rows`, each row's first match; a second match warns `table.row-format`.
    pub fn new(
        table: &Value,
        columns: &[Column],
        rows: &[&Value],
        csv: bool,
        diagnostics: &mut Vec<Diagnostic>,
        line: usize,
    ) -> Self {
        let rules: Vec<&Value> = table
            .get("rows")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .collect();
        let matches = |rule: &Value, row: &Value| -> bool {
            rule["match"].as_object().is_some_and(|wanted| {
                !wanted.is_empty()
                    && wanted.iter().all(|(key, want)| {
                        let have = text(&row[key]);
                        match want {
                            Value::Array(any) => any.iter().any(|w| text(w) == have),
                            one => text(one) == have,
                        }
                    })
            })
        };
        let mut twice = None;
        let of_row: Vec<Option<usize>> = rows
            .iter()
            .map(|row| {
                let mut hits = rules.iter().enumerate().filter(|(_, r)| matches(r, row));
                let first = hits.next().map(|(i, _)| i);
                if let (Some(a), Some((b, _))) = (first, hits.next())
                    && twice.is_none()
                {
                    twice = Some((a, b));
                }
                first
            })
            .collect();
        if let Some((a, b)) = twice {
            diagnostics.push(
                Diagnostic::new(
                    "warning",
                    "table.row-format",
                    format!("rows[{a}] and rows[{b}] both match one row; the first one formats it"),
                    format!("table.rows[{b}].match"),
                )
                .fix("Make each row match one rule")
                .at(line, "table"),
            );
        }
        let authored: HashMap<&str, &Value> = table
            .get("columns")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|c| Some((c["key"].as_str()?, c)))
            .collect();
        let columns = rules
            .iter()
            .enumerate()
            .map(|(i, rule)| {
                let matched: Vec<&Value> = rows
                    .iter()
                    .zip(&of_row)
                    .filter(|(_, r)| **r == Some(i))
                    .map(|(row, _)| *row)
                    .collect();
                columns
                    .iter()
                    .map(|c| {
                        let mut spec = authored
                            .get(c.key.as_str())
                            .map_or_else(|| json!({"key": c.key}), |s| (*s).clone());
                        if c.role != Role::Data || c.stub {
                            return c.clone();
                        }
                        for field in ["format", "unit", "digits", "decimals", "sign", "arrows"] {
                            if let Some(v) = rule.get(field) {
                                spec[field] = v.clone();
                            }
                        }
                        let mut derived =
                            column_of(table, c.key.clone(), Some(&spec), &matched, csv);
                        derived.label = c.label.clone();
                        derived.group = c.group.clone();
                        derived.entity = c.entity.clone();
                        derived.heat = c.heat;
                        derived.role = c.role;
                        derived
                    })
                    .collect()
            })
            .collect();
        Self { of_row, columns }
    }

    /// The formatter of row `row`'s cell in column `column`, when a rule matches the row.
    pub fn column(&self, row: usize, column: usize) -> Option<&Column> {
        self.of_row[row].map(|rule| &self.columns[rule][column])
    }
}

/// A cell as the reader sees it: its text and the number it shows.
pub(super) struct Shown {
    pub text: String,
    pub value: Option<f64>,
    /// An arrow by the value's sign, and whether up is good.
    pub arrows: Option<bool>,
}

/// Where each row stands among the table's groups.
pub(super) struct RowMeta {
    /// The row's section, by first appearance.
    pub section: Option<usize>,
    /// The row's group for sorting: its section and outer stubs, by first appearance.
    pub group: usize,
    /// A pivot's subtotal row: it stays last in its group and takes no shade or mark.
    pub subtotal: bool,
}

fn heat_cell(c: &Column) -> bool {
    c.heat.is_some() && c.role == Role::Data && !c.stub && c.spark.is_none()
}

/// The shade of each cell: on the scale `heat_scale` names, from the values the cells show.
/// Cells share a range within the scopes it names, the same ones a mark's `scale` takes:
/// `column` (the default) each column, `row` each row, `group` each column group, `section` each
/// section, `table` the whole table, and a list each of all of them at once. Each kind of heat
/// keeps its own ranges.
pub(super) fn shades(
    table: &Value,
    columns: &[Column],
    cells: &[Vec<Shown>],
    meta: &[RowMeta],
) -> Vec<Vec<Option<(u8, bool, u8)>>> {
    let scale = scopes(table.get("heat_scale"), "column");
    // Every heat cell's bucket: cells of one bucket share a range.
    let bucket = |r: usize, k: usize| -> (usize, String) {
        let kind = columns[k].heat.map_or(0, |h| h as usize);
        (kind, scope_id(&scale, r, k, columns, meta))
    };
    let mut ranges: BTreeMap<(usize, String), (f64, f64)> = BTreeMap::new();
    for (r, row) in cells.iter().enumerate() {
        if meta[r].subtotal {
            continue;
        }
        for (k, cell) in row.iter().enumerate() {
            if !heat_cell(&columns[k]) {
                continue;
            }
            if let Some(v) = cell.value {
                let entry = ranges
                    .entry(bucket(r, k))
                    .or_insert((f64::INFINITY, f64::NEG_INFINITY));
                *entry = (entry.0.min(v), entry.1.max(v));
            }
        }
    }
    cells
        .iter()
        .enumerate()
        .map(|(r, row)| {
            row.iter()
                .enumerate()
                .map(|(k, cell)| {
                    let kind = columns[k].heat?;
                    if !heat_cell(&columns[k]) || meta[r].subtotal {
                        return None;
                    }
                    let (low, high) = *ranges.get(&bucket(r, k))?;
                    let value = cell.value?;
                    if columns[k].heat_style == HeatStyle::Bar {
                        // A data bar, as a spreadsheet draws one: the scope's span from its
                        // lowest value or zero to its highest or zero fills the cell, zero sits
                        // at its place in that span, and each bar grows from zero, rightwards
                        // above it and leftwards below, so its length compares the values.
                        let (from, to) = (low.min(0.0), high.max(0.0));
                        let span = to - from;
                        if span <= 0.0 || !span.is_finite() {
                            return None;
                        }
                        let whole = |x: f64| (x.clamp(0.0, 1.0) * 100.0).round() as u8;
                        let length = whole(value.abs() / span);
                        return (length > 0).then_some((length, value < 0.0, whole(-from / span)));
                    }
                    // Diverging heat shades by the distance from zero on both sides.
                    let range = if kind == Heat::Diverging {
                        HeatRange {
                            kind: Heat::Diverging,
                            low: 0.0,
                            high: low.abs().max(high.abs()),
                        }
                    } else {
                        HeatRange { kind, low, high }
                    };
                    range
                        .of(value)
                        .map(|(percent, negative)| (percent, negative, 0))
                })
                .collect()
        })
        .collect()
}

/// A sparkline cell (`columns[n].spark`): the row's values from the columns it names, drawn as a
/// line or bars in a 60 × 16 box in the style's first series colour, with a dot on the lowest,
/// the highest or the last value as `dots` asks. A screen reader hears the first and last values
/// with the low and high, each at the column's precision (FEA-CH-37); the downloads carry every
/// value (`data-rv-csv`) and the sort uses the last one.
pub(super) fn spark_cell(row: &Value, c: &Column) -> String {
    let Some(spark) = &c.spark else {
        return String::new();
    };
    let shown: Vec<Option<(String, f64)>> = spark
        .from
        .iter()
        .map(|key| {
            let (text, value) = c.cell(&row[key]);
            value.map(|v| (text, v))
        })
        .collect();
    let values: Vec<(usize, f64)> = shown
        .iter()
        .enumerate()
        .filter_map(|(i, cell)| cell.as_ref().map(|(_, v)| (i, *v)))
        .collect();
    let Some(&(last_i, last)) = values.last() else {
        return "<td class=\"num rv-table__spark\"></td>".into();
    };
    let low = values.iter().map(|(_, v)| *v).fold(f64::INFINITY, f64::min);
    let high = values
        .iter()
        .map(|(_, v)| *v)
        .fold(f64::NEG_INFINITY, f64::max);
    let n = shown.len().max(2) as f64;
    let x = |i: usize| 2.0 + i as f64 * 56.0 / (n - 1.0);
    let floor = if spark.bars { low.min(0.0) } else { low };
    let top = if spark.bars { high.max(0.0) } else { high };
    let y = |v: f64| {
        if top > floor {
            14.0 - (v - floor) / (top - floor) * 12.0
        } else {
            8.0
        }
    };
    let mut marks = String::new();
    if spark.bars {
        let width = (52.0 / n).max(1.0);
        for &(i, v) in &values {
            let x0 = 2.0 + i as f64 * 56.0 / n + (56.0 / n - width) / 2.0;
            let (a, b) = (y(v), y(0.0_f64.clamp(floor, top)));
            marks.push_str(&format!(
                "<rect x=\"{x0:.1}\" y=\"{:.1}\" width=\"{width:.1}\" height=\"{:.1}\"/>",
                a.min(b),
                (a - b).abs().max(0.8)
            ));
        }
    } else {
        // One line for each run of values without a gap.
        let mut run = Vec::new();
        let mut lines = Vec::new();
        for (i, cell) in shown.iter().enumerate() {
            match cell {
                Some((_, v)) => run.push(format!("{:.1},{:.1}", x(i), y(*v))),
                None if !run.is_empty() => lines.push(std::mem::take(&mut run)),
                None => {}
            }
        }
        if !run.is_empty() {
            lines.push(run);
        }
        for line in lines {
            marks.push_str(&format!("<polyline points=\"{}\"/>", line.join(" ")));
        }
    }
    let first = |want: f64| values.iter().find(|(_, v)| *v == want).map(|(i, _)| *i);
    let mut dotted: Vec<usize> = spark
        .dots
        .iter()
        .filter_map(|dot| match dot.as_str() {
            "min" => first(low),
            "max" => first(high),
            "last" => Some(last_i),
            _ => None,
        })
        .collect();
    dotted.sort_unstable();
    dotted.dedup();
    for i in dotted {
        let v = values
            .iter()
            .find(|(j, _)| *j == i)
            .map_or(last, |(_, v)| *v);
        let cx = if spark.bars {
            2.0 + i as f64 * 56.0 / n + 28.0 / n
        } else {
            x(i)
        };
        marks.push_str(&format!(
            "<circle cx=\"{cx:.1}\" cy=\"{:.1}\" r=\"1.8\"/>",
            y(v)
        ));
    }
    let said = |v: f64| {
        shown
            .iter()
            .flatten()
            .find(|(_, x)| *x == v)
            .map(|(t, _)| t.clone())
            .unwrap_or_default()
    };
    let first_value = values[0].1;
    let spoken = format!(
        "{} to {}, low {}, high {}",
        said(first_value),
        said(last),
        said(low),
        said(high)
    );
    let csv: Vec<String> = shown
        .iter()
        .map(|cell| cell.as_ref().map(|(t, _)| t.clone()).unwrap_or_default())
        .collect();
    format!(
        "<td class=\"num rv-table__spark{}\" data-rv-sort-value=\"{last}\" data-rv-csv=\"{}\"><svg viewBox=\"0 0 60 16\" aria-hidden=\"true\" focusable=\"false\">{marks}</svg><span class=\"rv-visually-hidden\">{}</span></td>",
        if spark.bars {
            " rv-table__spark--bars"
        } else {
            ""
        },
        escape(&csv.join(" ")),
        escape(&spoken)
    )
}

/// The icons a mark or an arrow draws, each a closed shape in a 12-unit box.
use crate::registry::TABLE_ICONS as ICONS;

fn icon_path(name: &str) -> &'static str {
    match name {
        "up" => "M6 2 11 10H1Z",
        "down" => "M6 10 1 2H11Z",
        "dot" => "M6 3a3 3 0 1 1 0 6a3 3 0 1 1 0-6Z",
        "star" => "M6 1 7.5 4.4 11.2 4.7 8.4 7.1 9.3 10.8 6 8.8 2.7 10.8 3.6 7.1.8 4.7 4.5 4.4Z",
        "check" => "M1.5 6.5 3 5 5 7 9.5 2.5 11 4 5 10Z",
        "cross" => {
            "M2.5 1.5 6 5 9.5 1.5 10.5 2.5 7 6 10.5 9.5 9.5 10.5 6 7 2.5 10.5 1.5 9.5 5 6 1.5 2.5Z"
        }
        "flag" => "M2 1H3.2V11H2ZM3.2 1.5H10L8.4 4 10 6.5H3.2Z",
        _ => "M6 1 11.5 11H.5ZM5.4 4.5V7.5H6.6V4.5ZM5.4 8.4V9.6H6.6V8.4Z",
    }
}

/// An icon as inline SVG, out of the accessibility tree, with its meaning in words beside it.
pub(super) fn icon(name: &str, class: &str, words: &str) -> String {
    let said = if words.is_empty() {
        String::new()
    } else {
        format!(
            "<span class=\"rv-visually-hidden\"> {}</span>",
            escape(words)
        )
    };
    format!(
        "<svg class=\"rv-table__icon {class}\" viewBox=\"0 0 12 12\" aria-hidden=\"true\" focusable=\"false\"><path d=\"{}\"/></svg>{said}",
        icon_path(name)
    )
}

/// The arrow before a number by its sign, coloured good or bad, and said.
pub(super) fn arrow(value: Option<f64>, up_is_good: bool) -> String {
    match value {
        Some(v) if v > 0.0 => icon(
            "up",
            if up_is_good {
                "rv-table__icon--good"
            } else {
                "rv-table__icon--bad"
            },
            "up",
        ),
        Some(v) if v < 0.0 => icon(
            "down",
            if up_is_good {
                "rv-table__icon--bad"
            } else {
                "rv-table__icon--good"
            },
            "down",
        ),
        _ => String::new(),
    }
}

/// One `mark` rule: what it is called and how its cells look (`emphasis`, `icon`).
pub(super) struct Mark {
    pub label: String,
    pub icon: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub background: bool,
    /// Whether the author wrote `emphasis`; only a rule left at its default takes a tint of its
    /// own accord (`settle`).
    pub authored: bool,
    /// Which of the style's tints its background takes; rules that carry one label share it.
    pub slot: usize,
}

/// How a `mark` or `highlight` rule sets its cells, as its `emphasis` says: `bold`, `italic`,
/// `background` or a list of them, and `bold` where it says nothing, the least ink that carries
/// emphasis. The last value says whether the author wrote it.
fn emphasis(rule: &Value) -> (bool, bool, bool, bool) {
    let named: Vec<&str> = match rule.get("emphasis") {
        Some(Value::String(one)) => vec![one.as_str()],
        Some(Value::Array(many)) => many.iter().filter_map(Value::as_str).collect(),
        _ => vec!["bold"],
    };
    (
        named.contains(&"bold"),
        named.contains(&"italic"),
        named.contains(&"background"),
        rule.get("emphasis").is_some(),
    )
}

/// The look of one rule in the table and in the key: bold, italic, a tint and an icon.
type Look<'a> = (bool, bool, bool, Option<&'a str>);

/// The rules, by index, whose label looks, without a tint, as another label does: weight alone
/// cannot tell them apart. A label looks as its first rule does.
fn alike(rules: &[(Option<&str>, Look)]) -> Vec<usize> {
    let mut looks: Vec<(&str, Look)> = Vec::new();
    for (label, look) in rules {
        if let Some(label) = label
            && !looks.iter().any(|(seen, _)| seen == label)
        {
            looks.push((label, *look));
        }
    }
    let crowded =
        |look: &Look| !look.2 && looks.iter().filter(|(_, other)| other == look).count() > 1;
    rules
        .iter()
        .enumerate()
        .filter(|(_, (label, _))| {
            label.is_some_and(|label| {
                looks
                    .iter()
                    .any(|(seen, look)| *seen == label && crowded(look))
            })
        })
        .map(|(index, _)| index)
        .collect()
}

/// Settles how each rule looks and the tint each takes (FEA-RP-69, as DRAFT-54 proposes).
/// Emphasis takes the least ink that carries it, so a rule left at its default is bold, and it
/// takes a tint in place of the weight only where weight cannot carry it: when two or more labels
/// of marks, or of bands, would look alike, which neither the table nor its key could tell apart,
/// and when a mark lies on a cell of a bold band, where its weight would not show. What the author
/// wrote stands. Then each rule that draws a tint is given its slot, one for each label.
pub(super) fn settle(
    marks: &mut [Mark],
    bands: &mut [Band],
    marked: &[Vec<Vec<usize>>],
    by_row: &[Option<usize>],
    by_column: &[Option<usize>],
) {
    let tint = |bold: &mut bool, background: &mut bool| {
        *bold = false;
        *background = true;
    };
    let crowded = alike(
        &marks
            .iter()
            .map(|m| {
                (
                    Some(m.label.as_str()),
                    (m.bold, m.italic, m.background, m.icon.as_deref()),
                )
            })
            .collect::<Vec<_>>(),
    );
    for index in crowded {
        let mark = &mut marks[index];
        if !mark.authored {
            tint(&mut mark.bold, &mut mark.background);
        }
    }
    let crowded = alike(
        &bands
            .iter()
            .map(|b| (b.label.as_deref(), (b.bold, b.italic, b.background, None)))
            .collect::<Vec<_>>(),
    );
    for index in crowded {
        let band = &mut bands[index];
        if !band.authored {
            tint(&mut band.bold, &mut band.background);
        }
    }
    let bold = |band: Option<usize>| band.is_some_and(|b| bands[b].bold);
    for (r, row) in marked.iter().enumerate() {
        for (k, rules) in row.iter().enumerate() {
            if !(bold(by_row[r]) || bold(by_column[k])) {
                continue;
            }
            for &m in rules {
                let mark = &mut marks[m];
                if !mark.authored && !mark.background {
                    tint(&mut mark.bold, &mut mark.background);
                }
            }
        }
    }
    let slots = tint_slots(
        &marks
            .iter()
            .map(|m| (Some(m.label.as_str()), m.background))
            .collect::<Vec<_>>(),
    );
    for (mark, slot) in marks.iter_mut().zip(slots) {
        mark.slot = slot;
    }
    let slots = tint_slots(
        &bands
            .iter()
            .map(|b| (b.label.as_deref(), b.label.is_some() && b.background))
            .collect::<Vec<_>>(),
    );
    for (band, slot) in bands.iter_mut().zip(slots) {
        band.slot = slot;
    }
}

/// The tint each rule takes, from the labels the rules carry: one slot for each label, in the
/// order the labels first appear, so rules with different labels look different in the table and
/// in the key, and the first looks as a lone rule always has. A rule that is not told apart,
/// which `counts` says (one without a label, or one that draws no tint), takes the first tint
/// and no slot of its own. Past the tints a style has, the slots start over.
fn tint_slots(rules: &[(Option<&str>, bool)]) -> Vec<usize> {
    let mut seen: Vec<Option<&str>> = Vec::new();
    rules
        .iter()
        .map(|(label, counts)| {
            if !counts {
                return 0;
            }
            let at = seen.iter().position(|s| s == label).unwrap_or_else(|| {
                seen.push(*label);
                seen.len() - 1
            });
            at % crate::heat::TINTS
        })
        .collect()
}

/// The class a rule's tint adds to what carries it, after `prefix` (`ms` for a mark, `hs` for a
/// band): none for the first tint, which the style's own `--rv-mark` and `--rv-hl` hold.
pub(super) fn tint_class(prefix: &str, slot: usize) -> String {
    if slot == 0 {
        String::new()
    } else {
        format!(" rv-table__{prefix}{slot}")
    }
}

/// The classes of a banded column's cells or a banded row: the band, and its tint.
pub(super) fn band_class(slot: Option<usize>) -> String {
    match slot {
        Some(slot) => format!(" rv-table__hl{}", tint_class("hs", slot)),
        None => String::new(),
    }
}

/// The scopes a heat or mark rule compares within: one of `table`, `group`, `column`, `row` and
/// `section`, or a list of them, which compares within each of all of them at once (`[row,
/// group]` is each row within each column group).
pub(super) fn scopes(value: Option<&Value>, default: &'static str) -> Vec<String> {
    match value {
        Some(Value::String(one)) => vec![one.clone()],
        Some(Value::Array(many)) => many
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
        _ => vec![default.to_owned()],
    }
}

/// The name of the set of cells that cell (`r`, `k`) shares a scale or a contest with: cells
/// with one name compare. `group` is the column group, `section` the section or, in a table
/// without sections, the row group of its stubs.
pub(super) fn scope_id(
    scopes: &[String],
    r: usize,
    k: usize,
    columns: &[Column],
    meta: &[RowMeta],
) -> String {
    let mut id = String::new();
    for scope in scopes {
        match scope.as_str() {
            "group" => id.push_str(&format!("g{}\u{1f}", columns[k].group.join("\u{1e}"))),
            "column" => id.push_str(&format!("c{k}\u{1f}")),
            "row" => id.push_str(&format!("r{r}\u{1f}")),
            "section" => id.push_str(&match meta[r].section {
                Some(section) => format!("s{section}\u{1f}"),
                None => format!("h{}\u{1f}", meta[r].group),
            }),
            _ => {}
        }
    }
    id
}

/// The marks each cell takes, by row and column, and the rules in order. `best` marks the
/// highest (`max`) or lowest (`min`) shown value, or the `top` highest or lowest values, of each
/// set of cells its `scale` names, in the scopes heat uses; values that show the
/// same number are all marked. `where` marks the value cells of the rows it matches, in
/// `columns` when it names them.
pub(super) fn marks(
    table: &Value,
    columns: &[Column],
    rows: &[&Value],
    cells: &[Vec<Shown>],
    meta: &[RowMeta],
    diagnostics: &mut Vec<Diagnostic>,
    line: usize,
) -> (Vec<Vec<Vec<usize>>>, Vec<Mark>) {
    let mut marked = vec![vec![Vec::new(); columns.len()]; cells.len()];
    let mut rules = Vec::new();
    for (index, rule) in table
        .get("mark")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let only = strings(&rule["columns"]);
        let candidate = |k: usize| {
            let c = &columns[k];
            c.role == Role::Data
                && !c.stub
                && c.spark.is_none()
                && (only.is_empty() || only.contains(&c.key))
        };
        let scale = scopes(rule.get("scale"), "row");
        let mut hits = 0;
        if let Some(best) = rule["best"].as_str() {
            let high = best != "min";
            let top = rule["top"].as_u64().unwrap_or(1).max(1) as usize;
            let mut contests: BTreeMap<String, Vec<(usize, usize, f64)>> = BTreeMap::new();
            for (r, row) in cells.iter().enumerate() {
                if meta[r].subtotal {
                    continue;
                }
                for (k, cell) in row.iter().enumerate() {
                    let (true, Some(v)) = (candidate(k), cell.value) else {
                        continue;
                    };
                    let id = scope_id(&scale, r, k, columns, meta);
                    contests.entry(id).or_default().push((r, k, v));
                }
            }
            for contest in contests.values() {
                // The `top` best distinct shown values; every cell that shows one is marked.
                let mut values: Vec<f64> = contest.iter().map(|(_, _, v)| *v).collect();
                values.sort_by(|a, b| if high { b.total_cmp(a) } else { a.total_cmp(b) });
                values.dedup();
                if contest.len() < 2 {
                    continue;
                }
                let bar = values[(top - 1).min(values.len() - 1)];
                for &(r, k, v) in contest {
                    if (high && v >= bar) || (!high && v <= bar) {
                        marked[r][k].push(index);
                        hits += 1;
                    }
                }
            }
        } else if let Some(wanted) = rule["where"].as_object() {
            for (r, row) in rows.iter().enumerate() {
                if !matches_row(row, wanted) {
                    continue;
                }
                for k in 0..columns.len() {
                    if candidate(k) && !cells[r][k].text.is_empty() {
                        marked[r][k].push(index);
                        hits += 1;
                    }
                }
            }
        }
        if hits == 0 {
            diagnostics.push(
                Diagnostic::new(
                    "warning",
                    "table.mark-nothing",
                    format!("mark[{index}] marks no cell"),
                    format!("table.mark[{index}]"),
                )
                .fix("Check its best, where, scale and columns against the data")
                .at(line, "table"),
            );
        }
        let label = rule["label"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| default_label(rule["best"].as_str(), &scale));
        let (bold, italic, background, authored) = emphasis(rule);
        rules.push(Mark {
            label,
            icon: rule["icon"]
                .as_str()
                .filter(|i| ICONS.contains(i))
                .map(str::to_owned),
            bold,
            italic,
            background,
            authored,
            slot: 0,
        });
    }
    (marked, rules)
}

/// Whether `row` holds, for every column `wanted` names, its value or one of its values.
pub(super) fn matches_row(row: &Value, wanted: &serde_json::Map<String, Value>) -> bool {
    !wanted.is_empty()
        && wanted.iter().all(|(key, want)| {
            let have = text(&row[key]);
            match want {
                Value::Array(any) => any.iter().any(|w| text(w) == have),
                one => text(one) == have,
            }
        })
}

/// What a `best` mark without a label is called in the legend and after each marked value.
fn default_label(best: Option<&str>, scale: &[String]) -> String {
    let Some(best) = best else {
        return "marked".into();
    };
    let which = if best == "min" { "lowest" } else { "highest" };
    format!("{which} {}", scope_words(scale, true))
}

/// A scale's scopes in words: "in each row", "in each row of each column group", "in the table".
pub(super) fn scope_words(scale: &[String], short: bool) -> String {
    let noun = |scope: &str| match scope {
        "group" => "column group",
        "section" => "section",
        "column" => "column",
        "row" => "row",
        _ => "",
    };
    let named: Vec<&str> = scale
        .iter()
        .map(|s| noun(s))
        .filter(|n| !n.is_empty())
        .collect();
    match named.as_slice() {
        [] if short => "in the table".into(),
        [] => "one scale for the whole table".into(),
        [one] => format!("in each {one}"),
        [first, rest @ ..] => format!(
            "in each {first}{}",
            rest.iter()
                .map(|n| format!(" of each {n}"))
                .collect::<String>()
        ),
    }
}

/// `text` with its first letter in capitals.
fn capitalised(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

/// One `highlight` rule: whole columns or whole rows set apart, how (`emphasis`), and what it is
/// called. A rule with `background` lays a band behind them.
pub(super) struct Band {
    pub label: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub background: bool,
    /// Whether the author wrote `emphasis` (`settle`).
    pub authored: bool,
    /// Which of the style's tints the band takes; rules that carry one label share it.
    pub slot: usize,
}

/// The `highlight` rule that sets apart each column and each row, none where no rule names it,
/// and the rules. `columns` names columns, `group` a column group's label, `where` the rows it
/// matches and `section` a section's value; where rules overlap, the first one shows.
pub(super) fn bands(
    table: &Value,
    columns: &[Column],
    rows: &[&Value],
    section_key: Option<&str>,
) -> (Vec<Option<usize>>, Vec<Option<usize>>, Vec<Band>) {
    let mut by_column = vec![None; columns.len()];
    let mut by_row = vec![None; rows.len()];
    let mut rules = Vec::new();
    for (index, rule) in table
        .get("highlight")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let named = strings(&rule["columns"]);
        let group = rule["group"].as_str();
        for (k, c) in columns.iter().enumerate() {
            if c.role != Role::Section
                && (named.contains(&c.key) || group.is_some_and(|g| c.group.iter().any(|x| x == g)))
            {
                by_column[k].get_or_insert(index);
            }
        }
        let wanted = rule["where"].as_object();
        let section = rule["section"].as_str();
        for (r, row) in rows.iter().enumerate() {
            let in_section = match (section, section_key) {
                (Some(want), Some(key)) => text(&row[key]) == want,
                _ => false,
            };
            if in_section || wanted.is_some_and(|w| matches_row(row, w)) {
                by_row[r].get_or_insert(index);
            }
        }
        let (bold, italic, background, authored) = emphasis(rule);
        rules.push(Band {
            label: rule["label"].as_str().map(str::to_owned),
            bold,
            italic,
            background,
            authored,
            slot: 0,
        });
    }
    (by_column, by_row, rules)
}

/// The tint of the band the rule `band` lays, when it lays one.
pub(super) fn band_tint(rules: &[Band], band: Option<usize>) -> Option<usize> {
    band.map(|index| &rules[index])
        .filter(|rule| rule.background)
        .map(|rule| rule.slot)
}

/// The classes that set the text of the cells the rule `band` names: its weight and its slant.
pub(super) fn band_text(rules: &[Band], band: Option<usize>) -> String {
    let Some(rule) = band.map(|index| &rules[index]) else {
        return String::new();
    };
    let mut out = String::new();
    if rule.bold {
        out.push_str(" rv-table__em--bold");
    }
    if rule.italic {
        out.push_str(" rv-table__em--italic");
    }
    out
}

/// What a heat column's shade, bar or colour means, in words: "a stronger shade is higher, in each row".
fn heat_words(kind: Heat, style: HeatStyle, scale: &[String]) -> String {
    let more = match (style, kind) {
        (HeatStyle::Bar, _) => "a longer bar is further from zero",
        (HeatStyle::Text, Heat::Sequential) => "stronger colour is higher",
        (HeatStyle::Text, Heat::Diverging) => "stronger colour is further from zero",
        (HeatStyle::Background, Heat::Sequential) => "a stronger shade is higher",
        (HeatStyle::Background, Heat::Diverging) => "a stronger shade is further from zero",
    };
    format!("{more}, {}", scope_words(scale, false))
}

/// The line under a table that says what its shades and marks mean (FEA-RP-69). By default
/// (`legend: auto`) each kind of heat gets one short grey phrase, with a dot of each arm's colour
/// for a diverging one; `legend: full` adds the ramp from low to high, and `legend: none` leaves
/// the line out, while every marked value still says its mark. Each labelled mark and band gets
/// a chip.
pub(super) fn legend(table: &Value, columns: &[Column], marks: &[Mark], bands: &[Band]) -> String {
    let shown = table
        .get("legend")
        .and_then(Value::as_str)
        .unwrap_or("auto");
    if shown == "none" {
        return String::new();
    }
    let scale = scopes(table.get("heat_scale"), "column");
    let mut items = Vec::new();
    let mut said = Vec::new();
    for c in columns.iter().filter(|c| heat_cell(c)) {
        let Some(kind) = c.heat else { continue };
        if said.contains(&(kind, c.heat_style)) {
            continue;
        }
        said.push((kind, c.heat_style));
        let words = capitalised(&heat_words(kind, c.heat_style, &scale));
        let class = if kind == Heat::Diverging {
            " rv-table__ramp--diverging"
        } else {
            ""
        };
        let item = match (shown, kind) {
            ("full", Heat::Diverging) => format!(
                "<span class=\"rv-table__key-text\">{words}:</span> <span class=\"rv-table__ramp-end\">below zero</span><span class=\"rv-table__ramp{class}\" aria-hidden=\"true\"></span><span class=\"rv-table__ramp-end\">above zero</span>"
            ),
            ("full", _) => format!(
                "<span class=\"rv-table__key-text\">{words}:</span> <span class=\"rv-table__ramp-end\">low</span><span class=\"rv-table__ramp{class}\" aria-hidden=\"true\"></span><span class=\"rv-table__ramp-end\">high</span>"
            ),
            (_, Heat::Diverging) => format!(
                "<span class=\"rv-table__key-text\">{words} (<span class=\"rv-table__dot rv-table__dot--down\" aria-hidden=\"true\"></span>below, <span class=\"rv-table__dot rv-table__dot--up\" aria-hidden=\"true\"></span>above)</span>"
            ),
            _ => format!("<span class=\"rv-table__key-text\">{words}</span>"),
        };
        items.push(format!("<span class=\"rv-table__key\">{item}</span>"));
    }
    let mut seen = Vec::new();
    for mark in marks {
        if seen.contains(&&mark.label) {
            continue;
        }
        seen.push(&mark.label);
        let mut class = String::from("rv-table__chip");
        for (on, name) in [
            (mark.background, " rv-table__em--background"),
            (mark.bold, " rv-table__em--bold"),
            (mark.italic, " rv-table__em--italic"),
        ] {
            if on {
                class.push_str(name);
            }
        }
        if mark.background {
            class.push_str(&tint_class("ms", mark.slot));
        }
        let inner = match &mark.icon {
            Some(name) => icon(name, "rv-table__icon--mark", ""),
            None if mark.bold || mark.italic => "Ab".into(),
            None => String::new(),
        };
        let chip = if inner.is_empty() {
            format!("<span class=\"{class} rv-table__swatch\" aria-hidden=\"true\"></span>")
        } else {
            format!("<span class=\"{class}\" aria-hidden=\"true\">{inner}</span>")
        };
        items.push(format!(
            "<span class=\"rv-table__key\">{chip} <span class=\"rv-table__key-text\">{}</span></span>",
            escape(&mark.label)
        ));
    }
    let mut named: Vec<&str> = Vec::new();
    for band in bands {
        // A rule that sets nothing apart has nothing to show in the key.
        let lettered = band.bold || band.italic;
        if let Some(label) = &band.label
            && (lettered || band.background)
        {
            // Rules that carry one label are one entry, as marks' are.
            if named.contains(&label.as_str()) {
                continue;
            }
            named.push(label);
            // The chip looks as the cells do: Ab in their weight or slant, on the band's tint
            // where it lays one, or the tint alone.
            let mut class = String::from("rv-table__chip");
            if band.background {
                class.push_str(" rv-table__band-chip");
            }
            if !lettered {
                class.push_str(" rv-table__swatch");
            }
            for (on, name) in [
                (band.bold, " rv-table__em--bold"),
                (band.italic, " rv-table__em--italic"),
            ] {
                if on {
                    class.push_str(name);
                }
            }
            if band.background {
                class.push_str(&tint_class("hs", band.slot));
            }
            items.push(format!(
                "<span class=\"rv-table__key\"><span class=\"{class}\" aria-hidden=\"true\">{}</span> <span class=\"rv-table__key-text\">{}</span></span>",
                if lettered { "Ab" } else { "" },
                escape(label)
            ));
        }
    }
    if items.is_empty() {
        return String::new();
    }
    format!("<p class=\"rv-table__legend\">{}</p>", items.join(""))
}

/// The heading rows above the column headings: one for each level of column groups, each group
/// one heading over its columns, the columns outside a group under an empty corner. The
/// section column, out of sight until a reader flattens the sections, keeps its own corner.
pub(super) fn group_rows(columns: &[Column], banded: &[Option<usize>]) -> Vec<String> {
    let levels = columns.iter().map(|c| c.group.len()).max().unwrap_or(0);
    (0..levels)
        .map(|level| {
            let mut out = String::new();
            let mut k = 0;
            while k < columns.len() {
                let c = &columns[k];
                if c.role == Role::Section {
                    out.push_str("<td class=\"rv-table__sec rv-table__corner\"></td>");
                    k += 1;
                    continue;
                }
                let prefix = (c.group.len() > level).then(|| &c.group[..=level]);
                let mut end = k + 1;
                while end < columns.len()
                    && columns[end].role != Role::Section
                    && match prefix {
                        Some(p) => columns[end].group.len() > level && &columns[end].group[..=level] == p,
                        None => columns[end].group.len() <= level,
                    }
                {
                    end += 1;
                }
                let span = end - k;
                let colspan = if span > 1 && prefix.is_some() {
                    format!(" colspan=\"{span}\"")
                } else {
                    String::new()
                };
                // A band behind whole columns runs up through a group heading they fill alone.
                let hl = if banded[k..end].iter().all(Option::is_some) {
                    band_class(banded[k])
                } else {
                    String::new()
                };
                match prefix {
                    Some(p) => out.push_str(&format!(
                        "<th scope=\"colgroup\" class=\"rv-table__group rv-table__gs{hl}\"{colspan}>{}</th>",
                        escape(&p[level])
                    )),
                    // One corner a column, so a phone that drops the outer stubs keeps the
                    // columns in line.
                    None => {
                        for (j, c) in columns[k..end].iter().enumerate() {
                            let hl = band_class(banded[k + j]);
                            let place = if outer_stub(columns, c) {
                                " rv-table__outer"
                            } else if c.stub {
                                " rv-table__pin"
                            } else {
                                ""
                            };
                            out.push_str(&format!(
                                "<td class=\"rv-table__corner{place}{hl}\"></td>"
                            ));
                        }
                    }
                }
                k = end;
            }
            format!("<tr class=\"rv-table__groups\">{out}</tr>")
        })
        .collect()
}

/// Whether `c` is a stub before the innermost one, which a phone folds into the innermost.
pub(super) fn outer_stub(columns: &[Column], c: &Column) -> bool {
    c.stub
        && columns
            .iter()
            .rposition(|o| o.stub)
            .is_some_and(|last| !std::ptr::eq(&columns[last], c))
}

/// Whether column `k` starts a group: its innermost group differs from the column before.
pub(super) fn group_start(columns: &[Column], k: usize) -> bool {
    let c = &columns[k];
    !c.group.is_empty()
        && (k == 0 || columns[k - 1].role == Role::Section || columns[k - 1].group != c.group)
}

/// The entity colour slot of each column: entities in the order their headings first appear,
/// as a chart gives its series the palette in order.
pub(super) fn entity_slots(columns: &[Column]) -> Vec<Option<usize>> {
    let mut seen: Vec<&str> = Vec::new();
    columns
        .iter()
        .map(|c| {
            let name = c.entity.as_deref()?;
            Some(match seen.iter().position(|s| *s == name) {
                Some(at) => at,
                None => {
                    seen.push(name);
                    seen.len() - 1
                }
            })
        })
        .collect()
}

/// A pivot cell's readout: how its number was made, at the column's precision.
pub(super) fn tip(aggregate: &str, stats: &Value, column: &Column) -> Option<String> {
    let rows = stats["rows"].as_u64()?;
    let shown = |key: &str| {
        let v = stats[key].as_f64()?;
        Some(column.cell(&json!(v)).0)
    };
    let mut words = if aggregate == "value" || aggregate == "count" {
        format!("{rows} row{}", if rows == 1 { "" } else { "s" })
    } else {
        format!(
            "the {aggregate} of {rows} row{}",
            if rows == 1 { "" } else { "s" }
        )
    };
    if rows > 1
        && aggregate != "count"
        && let (Some(low), Some(high)) = (shown("low"), shown("high"))
    {
        words.push_str(&format!("; lowest {low}, highest {high}"));
    }
    Some(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates_follow_their_definitions() {
        let v = [1.0, 4.0, 2.0, 3.0];
        assert_eq!(Aggregate::Sum.of(&v, 4), Some(10.0));
        assert_eq!(Aggregate::Mean.of(&v, 4), Some(2.5));
        assert_eq!(Aggregate::Median.of(&v, 4), Some(2.5));
        assert_eq!(Aggregate::Median.of(&v[..3], 3), Some(2.0));
        assert_eq!(Aggregate::Min.of(&v, 4), Some(1.0));
        assert_eq!(Aggregate::Max.of(&v, 4), Some(4.0));
        assert_eq!(Aggregate::Count.of(&[], 5), Some(5.0));
        assert_eq!(Aggregate::Mean.of(&[], 2), None);
    }
}
