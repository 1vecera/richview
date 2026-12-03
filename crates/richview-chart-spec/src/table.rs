//! Typed chart data ingress.
use crate::{Diagnostic, validation::flat_rows_problem};
use richview_chart::time;
use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};
use serde_json::{Map, Value, json};
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fmt;

#[derive(Clone, Debug)]
pub struct Column {
    pub name: String,
    pub values: ColumnValues,
}

#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ColumnValues {
    Number(Vec<Option<f64>>),
    Integer(Vec<Option<i64>>),
    Text(Vec<Option<String>>),
    Boolean(Vec<Option<bool>>),
    /// Dates and date-times in any of the engine's accepted forms.
    Date(Vec<Option<String>>),
    /// UTC timestamps in epoch milliseconds, within calendar years 0000 through 9999.
    TimestampMillis(Vec<Option<i64>>),
}

#[derive(Clone, Debug)]
pub struct Table {
    pub(crate) columns: Vec<String>,
    data: Data,
}

#[derive(Clone, Debug)]
enum Data {
    Rows(Vec<Value>),
    Columns(Vec<ColumnValues>),
}

fn invalid(path: String, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new("error", "data.inline", message, path).with_location(None, "chart")
}

#[derive(Deserialize)]
#[serde(untagged)]
enum JsonRow {
    Record(#[serde(deserialize_with = "row_fields")] Vec<(String, Value)>),
    Other(Value),
}

fn row_fields<'de, D: Deserializer<'de>>(source: D) -> Result<Vec<(String, Value)>, D::Error> {
    struct Fields;

    impl<'de> Visitor<'de> for Fields {
        type Value = Vec<(String, Value)>;

        fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("a row object")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut source: M) -> Result<Self::Value, M::Error> {
            let mut fields = Vec::new();
            while let Some(field) = source.next_entry()? {
                fields.push(field);
            }
            Ok(fields)
        }
    }

    source.deserialize_map(Fields)
}

impl ColumnValues {
    pub(crate) fn numbers(&self) -> Option<impl Iterator<Item = Option<f64>> + Clone + '_> {
        if !matches!(self, Self::Number(_) | Self::Integer(_)) {
            return None;
        }
        Some((0..self.len()).map(|index| match self {
            Self::Number(values) => values[index],
            Self::Integer(values) => values[index].map(|n| n as f64),
            _ => unreachable!("checked numeric column"),
        }))
    }

    fn len(&self) -> usize {
        match self {
            Self::Number(values) => values.len(),
            Self::Integer(values) | Self::TimestampMillis(values) => values.len(),
            Self::Text(values) | Self::Date(values) => values.len(),
            Self::Boolean(values) => values.len(),
        }
    }

    fn check(&self, name: &str) -> Result<(), Vec<Diagnostic>> {
        let problem = |index, message| vec![invalid(format!("rows[{index}].{name}"), message)];
        match self {
            Self::Number(values) => {
                if let Some(index) = values
                    .iter()
                    .position(|v| v.is_some_and(|n| !n.is_finite()))
                {
                    return Err(problem(index, "Expected a finite number or null"));
                }
            }
            Self::Date(values) => {
                if let Some(index) = values.iter().position(|v| {
                    v.as_deref()
                        .is_some_and(|text| time::parse_iso(text).is_none())
                }) {
                    return Err(problem(
                        index,
                        "Expected a calendar date, date-time or null",
                    ));
                }
            }
            Self::TimestampMillis(values) => {
                let years = time::ms_from_civil(0, 1, 1)..time::ms_from_civil(10_000, 1, 1);
                if let Some(index) = values
                    .iter()
                    .position(|v| v.is_some_and(|ms| !years.contains(&ms)))
                {
                    return Err(problem(
                        index,
                        "Timestamp is outside calendar years 0000 through 9999",
                    ));
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn cell(&self, index: usize) -> Value {
        match self {
            Self::Number(values) => json!(values[index]),
            Self::Integer(values) => json!(values[index]),
            Self::Text(values) | Self::Date(values) => json!(values[index]),
            Self::Boolean(values) => json!(values[index]),
            Self::TimestampMillis(values) => json!(values[index].map(time::iso_millis)),
        }
    }
}

impl Table {
    pub(crate) fn row_count(&self) -> usize {
        match &self.data {
            Data::Rows(rows) => rows.len(),
            Data::Columns(columns) => columns.first().map_or(0, ColumnValues::len),
        }
    }

    pub(crate) fn rows(&self) -> Cow<'_, [Value]> {
        match &self.data {
            Data::Rows(rows) => Cow::Borrowed(rows),
            Data::Columns(columns) => Cow::Owned(
                (0..self.row_count())
                    .map(|row| {
                        Value::Object(
                            self.columns
                                .iter()
                                .zip(columns)
                                .map(|(name, column)| (name.clone(), column.cell(row)))
                                .collect(),
                        )
                    })
                    .collect(),
            ),
        }
    }

    pub(crate) fn column(&self, name: &str) -> Option<&ColumnValues> {
        let Data::Columns(columns) = &self.data else {
            return None;
        };
        let index = self.columns.iter().position(|field| field == name)?;
        columns.get(index)
    }

    /// Build a table from scalar row mappings.
    pub fn from_rows(rows: Vec<Value>) -> Result<Self, Vec<Diagnostic>> {
        let mut seen = BTreeSet::new();
        let columns = rows
            .iter()
            .filter_map(Value::as_object)
            .flat_map(Map::keys)
            .filter(|&key| seen.insert(key.clone()))
            .cloned()
            .collect();
        Self::checked_rows(rows, columns)
    }

    /// Read rows from JSON while retaining the first occurrence of each column name.
    #[doc(hidden)]
    pub fn from_json_rows(source: &str) -> Result<Self, Vec<Diagnostic>> {
        let decoded: Vec<JsonRow> = serde_json::from_str(source).map_err(|_| {
            vec![
                Diagnostic::new(
                    "error",
                    "block.schema",
                    "chart.data: expected a JSON value",
                    "chart.data",
                )
                .with_location(None, "chart"),
            ]
        })?;
        let mut seen = BTreeSet::new();
        let mut columns = Vec::new();
        let rows = decoded
            .into_iter()
            .map(|row| match row {
                JsonRow::Record(fields) => Value::Object(
                    fields
                        .into_iter()
                        .map(|(name, value)| {
                            if seen.insert(name.clone()) {
                                columns.push(name.clone());
                            }
                            (name, value)
                        })
                        .collect(),
                ),
                JsonRow::Other(value) => value,
            })
            .collect();
        Self::checked_rows(rows, columns)
    }

    fn checked_rows(rows: Vec<Value>, columns: Vec<String>) -> Result<Self, Vec<Diagnostic>> {
        if let Some((index, message)) = flat_rows_problem(&rows) {
            return Err(vec![invalid(
                format!("chart.data.inline[{index}]"),
                message,
            )]);
        }
        Ok(Self {
            columns,
            data: Data::Rows(rows),
        })
    }

    /// Build a table from named columns of equal length.
    pub fn from_columns(columns: Vec<Column>) -> Result<Self, Vec<Diagnostic>> {
        let mut rows = None;
        let mut names = Vec::with_capacity(columns.len());
        let mut data = Vec::with_capacity(columns.len());
        let mut seen = BTreeSet::new();
        for (index, Column { name, values }) in columns.into_iter().enumerate() {
            if name.is_empty() || !seen.insert(name.clone()) {
                return Err(vec![invalid(
                    format!("columns[{index}].name"),
                    "Column names must be non-empty and unique",
                )]);
            }
            values.check(&name)?;
            if values.len() != *rows.get_or_insert(values.len()) {
                return Err(vec![invalid(
                    format!("columns[{index}]"),
                    "Every column must have the same number of rows",
                )]);
            }
            names.push(name);
            data.push(values);
        }
        Ok(Self {
            columns: names,
            data: Data::Columns(data),
        })
    }
}
