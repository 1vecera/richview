//! Read chart buffers before passing data to the Rust table ingress.

use super::{json_source, workspace};
use js_sys::{Array, BigInt64Array, Float64Array, Int32Array, Reflect};
use richview_chart::columns::check_dimensions;
use richview_chart_spec::{Column, ColumnValues, Diagnostic, Table};
use wasm_bindgen::{JsCast, prelude::*};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_namespace = Object, js_name = keys)]
    fn own_keys(object: &JsValue) -> Result<Array, JsValue>;
}

fn invalid(path: &str, message: impl Into<String>) -> Vec<Diagnostic> {
    vec![Diagnostic::new("error", "data.inline", message, path).with_location(None, "chart")]
}

fn property(object: &JsValue, key: &JsValue, path: &str) -> Result<JsValue, Vec<Diagnostic>> {
    Reflect::get(object, key).map_err(|_| invalid(path, "The chart data could not be read"))
}

fn check_workspace(rows: usize, path: &str) -> Result<(), Vec<Diagnostic>> {
    if let Some(estimated) = workspace::over_budget(rows) {
        return Err(vec![
            Diagnostic::new(
                "error",
                "chart.failed",
                format!(
                    "{rows} rows need an estimated {estimated} bytes. The row-backed Wasm workspace limit is {} bytes at {} bytes per row ({} rows).",
                    workspace::BUDGET,
                    workspace::BYTES_PER_ROW,
                    workspace::MAX_ROWS,
                ),
                path,
            )
            .with_location(None, "chart"),
        ]);
    }
    Ok(())
}

/// Check the list length in JavaScript before stringifying or copying its rows.
pub(crate) fn check_row_list(
    input: &JsValue,
    keys: &[&str],
    path: &str,
) -> Result<(), Vec<Diagnostic>> {
    let mut list = input.clone();
    for key in keys {
        if !list.is_object() {
            return Ok(());
        }
        list = property(&list, &JsValue::from_str(key), path)?;
    }
    if Array::is_array(&list) {
        let rows: &Array = list.unchecked_ref();
        check_workspace(rows.length() as usize, path)?;
    }
    Ok(())
}

enum Numeric {
    Float(Float64Array),
    Int(Int32Array),
    Big(BigInt64Array),
}

impl Numeric {
    fn read(value: &JsValue) -> Option<Self> {
        if let Some(array) = value.dyn_ref::<Float64Array>() {
            Some(Self::Float(array.clone()))
        } else if let Some(array) = value.dyn_ref::<Int32Array>() {
            Some(Self::Int(array.clone()))
        } else {
            value
                .dyn_ref::<BigInt64Array>()
                .map(|array| Self::Big(array.clone()))
        }
    }

    fn len(&self) -> u32 {
        match self {
            Self::Float(array) => array.length(),
            Self::Int(array) => array.length(),
            Self::Big(array) => array.length(),
        }
    }

    fn copy(self, time: bool, path: &str) -> Result<ColumnValues, Vec<Diagnostic>> {
        let integers = |data| {
            if time {
                ColumnValues::TimestampMillis(data)
            } else {
                ColumnValues::Integer(data)
            }
        };
        Ok(match self {
            Self::Int(array) => integers(
                array
                    .to_vec()
                    .into_iter()
                    .map(|n| Some(i64::from(n)))
                    .collect(),
            ),
            Self::Big(array) => integers(array.to_vec().into_iter().map(Some).collect()),
            Self::Float(array) if !time => {
                ColumnValues::Number(array.to_vec().into_iter().map(Some).collect())
            }
            Self::Float(array) => {
                const MAX_SAFE: f64 = 9_007_199_254_740_991.0;
                let values = array
                    .to_vec()
                    .into_iter()
                    .enumerate()
                    .map(|(index, ms)| {
                        if (-MAX_SAFE..=MAX_SAFE).contains(&ms) && ms.fract() == 0.0 {
                            Ok(Some(ms as i64))
                        } else {
                            Err(invalid(
                                &format!("{path}[{index}]"),
                                "Expected a safe integer in UTC epoch milliseconds",
                            ))
                        }
                    })
                    .collect::<Result<_, _>>()?;
                integers(values)
            }
        })
    }
}

enum Input {
    Numeric(Numeric, bool),
    Text(Array),
}

impl Input {
    fn read(value: JsValue, path: &str) -> Result<Self, Vec<Diagnostic>> {
        if let Some(numeric) = Numeric::read(&value) {
            return Ok(Self::Numeric(numeric, false));
        }
        if Array::is_array(&value) {
            return Ok(Self::Text(value.unchecked_into()));
        }
        if value.is_object()
            && property(&value, &"kind".into(), path)?
                .as_string()
                .as_deref()
                == Some("timestamp-ms")
        {
            return Numeric::read(&property(&value, &"values".into(), path)?)
                .map(|numeric| Self::Numeric(numeric, true))
                .ok_or_else(|| {
                    invalid(
                        path,
                        "Expected a typed numeric array in the timestamp-ms column's values",
                    )
                });
        }
        Err(invalid(
            path,
            "Expected a typed numeric array, string array or timestamp-ms column",
        ))
    }

    fn len(&self) -> usize {
        (match self {
            Self::Numeric(values, _) => values.len(),
            Self::Text(values) => values.length(),
        }) as usize
    }

    fn copy(self, path: &str) -> Result<ColumnValues, Vec<Diagnostic>> {
        match self {
            Self::Numeric(values, time) => values.copy(time, path),
            Self::Text(values) => (0..values.length())
                .map(|index| {
                    let cell = property(&values, &JsValue::from(index), path)?;
                    if cell.is_null() {
                        Ok(None)
                    } else {
                        cell.as_string().map(Some).ok_or_else(|| {
                            invalid(&format!("{path}[{index}]"), "Expected a string or null")
                        })
                    }
                })
                .collect::<Result<_, _>>()
                .map(ColumnValues::Text),
        }
    }
}

fn columns(object: &JsValue) -> Result<Table, Vec<Diagnostic>> {
    let keys = own_keys(object)
        .map_err(|_| invalid("chart.data", "The chart columns could not be read"))?;
    let count = keys.length() as usize;
    check_dimensions(0, count).map_err(|message| invalid("chart.data", message))?;
    let mut inputs = Vec::with_capacity(count);
    for (index, key) in keys.iter().enumerate() {
        let path = format!("columns[{index}]");
        let name = key
            .as_string()
            .filter(|name| !name.is_empty())
            .ok_or_else(|| {
                invalid(
                    &format!("{path}.name"),
                    "Column names must be non-empty and unique",
                )
            })?;
        let input = Input::read(property(object, &key, &path)?, &path)?;
        inputs.push((name, input));
    }
    let rows = inputs.first().map_or(0, |(_, input)| input.len());
    check_dimensions(rows, count).map_err(|message| invalid("chart.data", message))?;
    for (index, (_, input)) in inputs.iter().enumerate() {
        if input.len() != rows {
            return Err(invalid(
                &format!("columns[{index}]"),
                "Every column must have the same number of rows",
            ));
        }
    }
    check_workspace(rows, "chart.data")?;
    let columns = inputs
        .into_iter()
        .enumerate()
        .map(|(index, (name, input))| {
            input
                .copy(&format!("columns[{index}]"))
                .map(|values| Column { name, values })
        })
        .collect::<Result<_, _>>()?;
    Table::from_columns(columns)
}

pub(crate) fn table(data: &JsValue) -> Result<Option<Table>, Vec<Diagnostic>> {
    if data.is_null() || data.is_undefined() {
        return Ok(None);
    }
    if Array::is_array(data) {
        check_row_list(data, &[], "chart.data")?;
        let source = json_source(data, "chart.data")?;
        return Table::from_json_rows(&source).map(Some);
    } else if data.is_object() {
        return columns(data).map(Some);
    }
    Err(invalid(
        "chart.data",
        "Expected an array of chart rows or an object of named columns",
    ))
}

#[cfg(feature = "chart")]
pub(crate) fn is_data_update(input: &JsValue) -> Result<bool, Vec<Diagnostic>> {
    Ok(Array::is_array(input)
        || input.is_object() && !property(input, &"type".into(), "chart.data")?.is_string())
}
