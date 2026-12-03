//! Read JSON rows or typed Python columns with a validity buffer.
use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use richview_charts::{Column, ColumnValues, Table};

pub(crate) fn read(kind: &str, input: &Bound<'_, PyAny>) -> PyResult<Table> {
    match kind {
        "rows" => {
            let json = input.extract::<String>()?;
            let rows = serde_json::from_str(&json)
                .map_err(|error| PyValueError::new_err(error.to_string()))?;
            Table::from_rows(rows).map_err(super::chart_error)
        }
        "columns" => Table::from_columns(python_columns(input)?).map_err(super::chart_error),
        _ => Err(PyTypeError::new_err("Unknown chart table representation")),
    }
}

fn python_columns(input: &Bound<'_, PyAny>) -> PyResult<Vec<Column>> {
    input
        .try_iter()?
        .map(|column| {
            let (name, kind, values, valid): (String, String, Bound<'_, PyAny>, Bound<'_, PyAny>) =
                column?.extract()?;
            let values = match kind.as_str() {
                "number" => ColumnValues::Number(read_buffer(&values, &valid)?),
                "integer" => ColumnValues::Integer(read_buffer(&values, &valid)?),
                "boolean" => ColumnValues::Boolean(
                    read_buffer::<u8>(&values, &valid)?
                        .into_iter()
                        .map(|value| value.map(|byte| byte != 0))
                        .collect(),
                ),
                "text" => ColumnValues::Text(values.extract()?),
                "date" => ColumnValues::Date(values.extract()?),
                "timestamp" => ColumnValues::TimestampMillis(read_buffer(&values, &valid)?),
                _ => {
                    return Err(PyTypeError::new_err(format!(
                        "Unsupported column type: {kind}"
                    )));
                }
            };
            Ok(Column { name, values })
        })
        .collect()
}

fn read_buffer<T: Element + Copy>(
    values: &Bound<'_, PyAny>,
    valid: &Bound<'_, PyAny>,
) -> PyResult<Vec<Option<T>>> {
    let values = PyBuffer::<T>::get(values)?.to_vec(values.py())?;
    let valid = PyBuffer::<u8>::get(valid)?.to_vec(valid.py())?;
    if values.len() != valid.len() {
        return Err(PyValueError::new_err(
            "Column values and validity mask have different lengths",
        ));
    }
    Ok(values
        .into_iter()
        .zip(valid)
        .map(|(value, valid)| (valid != 0).then_some(value))
        .collect())
}
