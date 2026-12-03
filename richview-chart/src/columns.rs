//! Versioned, bounded storage for projected chart columns.
//!
//! The writer receives only the values already selected and rounded by core. Version 1 uses
//! zlib-wrapped DEFLATE and base64; it stores typed columns, not source files or row maps.
//! A report bundles the runtime for its own format. The current runtime reads legacy payloads
//! without `compact` and version 1 payloads; a later format must use a new version and a runtime
//! that understands it. Unknown versions fail instead of being interpreted as legacy data.

use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

const MAX_ROWS: usize = 1_000_000;
const MAX_COLUMNS: usize = 128;
const MAX_CELLS: usize = 8_000_000;
const MAX_BYTES: usize = 128 * 1024 * 1024;

/// The wire representation. Versions are internal to the report and its bundled runtime.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Encoded {
    pub version: u8,
    pub bytes: usize,
    pub data: String,
    /// Names of the additional columns holding author-precision values.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shown: Vec<String>,
}

/// A column keeps each value's JSON type, with repeated text stored only once.
#[derive(Debug, Clone, PartialEq)]
pub enum Column {
    Numbers(Vec<Option<Number>>),
    /// Contiguous integer measures from typed input, read as the original numeric cells.
    #[doc(hidden)]
    IntegerMeasures(Arc<[i64]>),
    /// UTC timestamps from validated typed input, without a string per observation.
    TimestampMillis(Arc<[i64]>),
    Text {
        dictionary: Vec<String>,
        indices: Vec<Option<u32>>,
    },
    Bool(Vec<Option<bool>>),
    Mixed {
        dictionary: Vec<String>,
        values: Vec<MixedCell>,
    },
    Null(usize),
}

/// A scalar in a column whose rows do not all have the same type.
#[derive(Debug, Clone, PartialEq)]
pub enum MixedCell {
    Null,
    Number(Number),
    Text(u32),
    Bool(bool),
}

impl Column {
    /// Collect validated scalar cells into the same representation as a decoded column.
    pub fn from_cells<'a>(cells: impl Iterator<Item = &'a Value> + Clone) -> Option<Self> {
        let kind = scalar_kind(cells.clone())?;
        let mut dictionary = Vec::new();
        let mut indices = HashMap::new();
        let mut intern = |text: &'a str| {
            *indices.entry(text).or_insert_with(|| {
                let index = dictionary.len() as u32;
                dictionary.push(text.to_owned());
                index
            })
        };
        Some(match kind {
            0 => Self::Null(cells.count()),
            1 => Self::Numbers(cells.map(|cell| cell.as_number().cloned()).collect()),
            2 => {
                let indices = cells.map(|cell| cell.as_str().map(&mut intern)).collect();
                Self::Text { dictionary, indices }
            }
            3 => Self::Bool(cells.map(Value::as_bool).collect()),
            _ => {
                let values = cells
                    .map(|cell| match cell {
                        Value::Number(number) => MixedCell::Number(number.clone()),
                        Value::String(text) => MixedCell::Text(intern(text)),
                        Value::Bool(value) => MixedCell::Bool(*value),
                        _ => MixedCell::Null,
                    })
                    .collect();
                Self::Mixed { dictionary, values }
            }
        })
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Numbers(v) => v.len(),
            Self::IntegerMeasures(v) => v.len(),
            Self::TimestampMillis(v) => v.len(),
            Self::Text { indices, .. } => indices.len(),
            Self::Bool(v) => v.len(),
            Self::Mixed { values, .. } => values.len(),
            Self::Null(n) => *n,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Return a scalar cell; it is never assembled into a row object.
    pub fn cell(&self, row: usize) -> Option<Value> {
        match self {
            Self::Numbers(v) => v.get(row).map(|n| n.clone().map_or(Value::Null, Value::Number)),
            Self::IntegerMeasures(v) => v.get(row).map(|&n| Value::from(n as f64)),
            Self::TimestampMillis(v) => v.get(row).map(|&ms| Value::String(crate::time::iso_millis(ms))),
            Self::Text { dictionary, indices } => indices.get(row).map(|i| {
                i.and_then(|i| dictionary.get(i as usize))
                    .map_or(Value::Null, |s| Value::String(s.clone()))
            }),
            Self::Bool(v) => v.get(row).map(|b| b.map_or(Value::Null, Value::Bool)),
            Self::Mixed { dictionary, values } => values.get(row).map(|value| match value {
                MixedCell::Null => Value::Null,
                MixedCell::Number(n) => Value::Number(n.clone()),
                MixedCell::Text(i) => dictionary
                    .get(*i as usize)
                    .map_or(Value::Null, |s| Value::String(s.clone())),
                MixedCell::Bool(b) => Value::Bool(*b),
            }),
            Self::Null(n) => (row < *n).then_some(Value::Null),
        }
    }
}

/// Columns in source order, all of the same length.
#[derive(Debug, Clone, PartialEq)]
pub struct Columns {
    pub rows: usize,
    pub columns: Vec<Column>,
}

/// A projected chart's positions, followed by its named author-precision columns.
#[derive(Debug)]
pub struct Projected {
    pub data: Columns,
    pub shown: Vec<String>,
    /// The position grid and shown views both resolve to the original values.
    pub matches_exact: bool,
}

/// Retain a large package line's projected row payload as an in-process index.
#[doc(hidden)]
pub fn package_line_projection(payload: &crate::payload::Payload) -> Option<Projected> {
    if payload.compact.is_some()
        || payload.rows.len() < 512
        || !payload.text.is_empty()
        || payload.block.get("controls").is_some()
        || payload.block["type"] != "line"
    {
        return None;
    }
    let rows = payload.rows.len();
    let fields = payload.columns.len();
    check_dimensions(rows, fields + payload.shown.len()).ok()?;
    let mut columns = Vec::with_capacity(fields + payload.shown.len());
    for field in 0..fields {
        let cells = payload.rows.iter().map(|row| row.get(field).unwrap_or(&Value::Null));
        columns.push(Column::from_cells(cells)?);
    }
    for cells in payload.shown.values() {
        let column = Column::from_cells(cells.iter())?;
        if column.len() != rows {
            return None;
        }
        columns.push(column);
    }
    Some(Projected {
        data: Columns { rows, columns },
        shown: payload.shown.keys().cloned().collect(),
        matches_exact: false,
    })
}

/// A read-only view of projected columns, optionally over a control's selected row indices.
/// The first `names.len()` columns hold positions; the remaining columns hold the shown
/// values of the named quantized fields in `shown` order.
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub names: &'a [String],
    pub data: &'a Columns,
    pub quant: &'a BTreeMap<String, crate::payload::Quant>,
    pub shown: &'a [String],
    pub show_values: bool,
    pub kept: Option<&'a [usize]>,
}

pub(crate) struct CalendarIntegers {
    pub times: Arc<[i64]>,
    pub values: Arc<[i64]>,
}

#[derive(Clone, Copy)]
pub(crate) enum NumericSlice<'a> {
    Numbers(&'a [Option<Number>], Option<&'a crate::payload::Quant>),
    Integers(&'a [i64]),
}

impl NumericSlice<'_> {
    pub(crate) fn present(self, row: usize) -> bool {
        match self {
            Self::Numbers(cells, _) => cells.get(row).is_some_and(Option::is_some),
            Self::Integers(cells) => row < cells.len(),
        }
    }

    pub(crate) fn at(self, row: usize) -> Option<f64> {
        match self {
            Self::Numbers(cells, quant) => {
                let value = cells.get(row)?.as_ref()?;
                if let (Some(grid), Some(step)) = (quant, value.as_u64()) {
                    return Some(grid.at(step)).filter(|n| n.is_finite());
                }
                value.as_f64()
            }
            Self::Integers(cells) => cells.get(row).map(|&n| n as f64),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum LineX<'a> {
    Time(&'a [i64]),
    Number(NumericSlice<'a>),
}

impl LineX<'_> {
    pub(crate) fn at(self, row: usize) -> Option<f64> {
        match self {
            Self::Time(values) => values.get(row).map(|&ms| ms as f64),
            Self::Number(values) => values.at(row),
        }
    }
}

impl View<'_> {
    pub fn len(&self) -> usize {
        self.kept.map_or(self.data.rows, <[usize]>::len)
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn cell_location(&self, row: usize, field: &str) -> Option<(&Column, usize)> {
        let row = match self.kept {
            Some(kept) => *kept.get(row)?,
            None => row,
        };
        Some((self.field(field)?, row))
    }

    fn field(&self, field: &str) -> Option<&Column> {
        let mut col = self.names.iter().position(|name| name == field)?;
        if self.show_values
            && let Some(index) = self.shown.iter().position(|name| name == field)
        {
            col = self.names.len() + index;
        }
        self.data.columns.get(col)
    }

    pub(crate) fn line_slices(&self, x: &str, y: &str, calendar: bool) -> Option<(LineX<'_>, NumericSlice<'_>)> {
        if self.kept.is_some() {
            return None;
        }
        let numeric = |field: &str| match self.field(field)? {
            Column::Numbers(cells) => Some(NumericSlice::Numbers(
                cells,
                if self.show_values { None } else { self.quant.get(field) },
            )),
            Column::IntegerMeasures(cells) => Some(NumericSlice::Integers(cells)),
            _ => None,
        };
        let x = match self.field(x)? {
            Column::TimestampMillis(cells) if calendar => LineX::Time(cells),
            _ if !calendar => LineX::Number(numeric(x)?),
            _ => return None,
        };
        Some((x, numeric(y)?))
    }

    pub(crate) fn calendar_integer_columns(&self, x: &str, y: &str) -> Option<CalendarIntegers> {
        if self.kept.is_some() {
            return None;
        }
        let (Column::TimestampMillis(times), Column::IntegerMeasures(values)) = (self.field(x)?, self.field(y)?) else {
            return None;
        };
        (times.len() == self.len() && values.len() == self.len()).then(|| CalendarIntegers {
            times: times.clone(),
            values: values.clone(),
        })
    }

    pub(crate) fn calendar(&self, row: usize, field: &str) -> Option<(i64, crate::time::Precision)> {
        let (column, row) = self.cell_location(row, field)?;
        match column {
            Column::TimestampMillis(values) => Some((*values.get(row)?, crate::time::Precision::Millisecond)),
            _ => crate::time::parse_iso(column.cell(row)?.as_str()?),
        }
    }

    pub fn cell(&self, row: usize, field: &str) -> Value {
        let value = self
            .cell_location(row, field)
            .and_then(|(column, row)| column.cell(row))
            .unwrap_or(Value::Null);
        if !self.show_values
            && let (Some(grid), Some(step)) = (self.quant.get(field), value.as_u64())
        {
            return serde_json::json!(grid.at(step));
        }
        value
    }
}

/// Check the transport's row, column and cell limits before allocating storage.
pub fn check_dimensions(rows: usize, cols: usize) -> Result<(), &'static str> {
    if rows > MAX_ROWS || cols > MAX_COLUMNS || rows.checked_mul(cols).is_none_or(|n| n > MAX_CELLS) {
        return Err("chart columns exceed the supported dimensions");
    }
    Ok(())
}

fn put_u32(out: &mut Vec<u8>, n: usize) -> Option<()> {
    out.extend_from_slice(&u32::try_from(n).ok()?.to_le_bytes());
    Some(())
}

fn scalar_kind<'a>(cells: impl Iterator<Item = &'a Value>) -> Option<u8> {
    let mut kind = 0;
    for cell in cells {
        let next = match cell {
            Value::Null => continue,
            Value::Number(_) => 1,
            Value::String(_) => 2,
            Value::Bool(_) => 3,
            _ => return None,
        };
        kind = if kind == 0 || kind == next { next } else { 4 };
    }
    Some(kind)
}

/// Encode rectangular scalar columns. Structured cells use the legacy payload.
pub fn encode(columns: &[Vec<Value>]) -> Option<Encoded> {
    let rows = columns.first().map_or(0, Vec::len);
    check_dimensions(rows, columns.len()).ok()?;
    if columns.iter().any(|c| c.len() != rows) {
        return None;
    }
    let mut out = Vec::new();
    out.extend_from_slice(b"RVC1");
    put_u32(&mut out, rows)?;
    put_u32(&mut out, columns.len())?;
    for column in columns {
        let kind = scalar_kind(column.iter())?;
        out.push(kind);
        match kind {
            0 => (),
            1 => {
                for value in column {
                    match value {
                        Value::Null => out.push(0),
                        Value::Number(n) if n.is_i64() => {
                            out.push(1);
                            out.extend_from_slice(&n.as_i64()?.to_le_bytes());
                        }
                        Value::Number(n) if n.is_u64() => {
                            out.push(2);
                            out.extend_from_slice(&n.as_u64()?.to_le_bytes());
                        }
                        Value::Number(n) => {
                            out.push(3);
                            out.extend_from_slice(&n.as_f64()?.to_le_bytes());
                        }
                        _ => return None,
                    }
                }
            }
            2 => {
                let mut dictionary: Vec<&str> = Vec::new();
                let mut lookup = BTreeMap::new();
                let mut indices = Vec::with_capacity(rows);
                for value in column {
                    match value {
                        Value::Null => indices.push(0),
                        Value::String(s) => {
                            let id = if let Some(id) = lookup.get(s.as_str()) {
                                *id
                            } else {
                                let id = u32::try_from(dictionary.len()).ok()?.checked_add(1)?;
                                dictionary.push(s);
                                lookup.insert(s.as_str(), id);
                                id
                            };
                            indices.push(id);
                        }
                        _ => return None,
                    }
                }
                put_u32(&mut out, dictionary.len())?;
                for s in dictionary {
                    put_u32(&mut out, s.len())?;
                    out.extend_from_slice(s.as_bytes());
                }
                for i in indices {
                    out.extend_from_slice(&i.to_le_bytes());
                }
            }
            3 => {
                for value in column {
                    out.push(match value {
                        Value::Null => 0,
                        Value::Bool(false) => 1,
                        Value::Bool(true) => 2,
                        _ => return None,
                    });
                }
            }
            4 => {
                let mut dictionary: Vec<&str> = Vec::new();
                let mut lookup = BTreeMap::new();
                for value in column {
                    if let Value::String(s) = value
                        && !lookup.contains_key(s.as_str())
                    {
                        let id = u32::try_from(dictionary.len()).ok()?;
                        dictionary.push(s);
                        lookup.insert(s.as_str(), id);
                    }
                }
                put_u32(&mut out, dictionary.len())?;
                for s in dictionary {
                    put_u32(&mut out, s.len())?;
                    out.extend_from_slice(s.as_bytes());
                }
                for value in column {
                    match value {
                        Value::Null => out.push(0),
                        Value::Number(n) if n.is_i64() => {
                            out.push(1);
                            out.extend_from_slice(&n.as_i64()?.to_le_bytes());
                        }
                        Value::Number(n) if n.is_u64() => {
                            out.push(2);
                            out.extend_from_slice(&n.as_u64()?.to_le_bytes());
                        }
                        Value::Number(n) => {
                            out.push(3);
                            out.extend_from_slice(&n.as_f64()?.to_le_bytes());
                        }
                        Value::String(s) => {
                            out.push(4);
                            out.extend_from_slice(&lookup.get(s.as_str())?.to_le_bytes());
                        }
                        Value::Bool(false) => out.push(5),
                        Value::Bool(true) => out.push(6),
                        _ => return None,
                    }
                }
            }
            _ => return None,
        }
        if out.len() > MAX_BYTES {
            return None;
        }
    }
    let compressed = miniz_oxide::deflate::compress_to_vec_zlib(&out, 1);
    Some(Encoded {
        version: 1,
        bytes: out.len(),
        data: STANDARD.encode(compressed),
        shown: Vec::new(),
    })
}

struct Input<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Input<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], &'static str> {
        let end = self.at.checked_add(n).ok_or("invalid column length")?;
        let slice = self.bytes.get(self.at..end).ok_or("truncated chart columns")?;
        self.at = end;
        Ok(slice)
    }
    fn byte(&mut self) -> Result<u8, &'static str> {
        Ok(self.take(1)?[0])
    }
    fn u32(&mut self) -> Result<u32, &'static str> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().map_err(|_| "invalid integer")?,
        ))
    }
    fn word(&mut self) -> Result<[u8; 8], &'static str> {
        self.take(8)?.try_into().map_err(|_| "invalid number")
    }
}

fn inflate(compressed: &[u8], limit: usize) -> Result<Vec<u8>, &'static str> {
    use miniz_oxide::inflate::{
        TINFLStatus,
        core::{DecompressorOxide, decompress, inflate_flags},
    };
    let flags = inflate_flags::TINFL_FLAG_PARSE_ZLIB_HEADER | inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
    let mut output = vec![0; compressed.len().saturating_mul(2).max(1).min(limit)];
    let mut state = Box::<DecompressorOxide>::default();
    let (mut read, mut written) = (0, 0);
    loop {
        let (status, consumed, produced) = decompress(&mut state, &compressed[read..], &mut output, written, flags);
        read += consumed;
        written += produced;
        match status {
            TINFLStatus::Done if read == compressed.len() && written == limit => {
                output.truncate(written);
                return Ok(output);
            }
            TINFLStatus::HasMoreOutput if output.len() < limit => {
                output.resize(output.len().saturating_mul(2).max(1).min(limit), 0);
            }
            _ => return Err("invalid compressed chart columns"),
        }
    }
}

/// Decode once, validating dimensions and lengths before allocating column storage.
pub fn decode(encoded: &Encoded) -> Result<Columns, &'static str> {
    if encoded.version != 1 {
        return Err("unsupported chart column version");
    }
    if encoded.bytes < 12 || encoded.bytes > MAX_BYTES {
        return Err("chart columns exceed the supported size");
    }
    let compressed_limit = encoded.bytes + encoded.bytes / 1024 + 1024;
    let base64_limit = compressed_limit.div_ceil(3) * 4;
    if encoded.data.len() > base64_limit {
        return Err("chart columns exceed the supported size");
    }
    let compressed = STANDARD
        .decode(&encoded.data)
        .map_err(|_| "invalid chart column encoding")?;
    let raw = inflate(&compressed, encoded.bytes)?;
    let mut input = Input { bytes: &raw, at: 0 };
    if input.take(4)? != b"RVC1" {
        return Err("invalid chart column header");
    }
    let rows = input.u32()? as usize;
    let count = input.u32()? as usize;
    check_dimensions(rows, count)?;
    let mut columns = Vec::with_capacity(count);
    for _ in 0..count {
        let column = match input.byte()? {
            0 => Column::Null(rows),
            1 => {
                if rows > raw.len().saturating_sub(input.at) {
                    return Err("truncated number column");
                }
                let mut values = Vec::with_capacity(rows);
                for _ in 0..rows {
                    let n = match input.byte()? {
                        0 => None,
                        1 => Some(Number::from(i64::from_le_bytes(input.word()?))),
                        2 => Some(Number::from(u64::from_le_bytes(input.word()?))),
                        3 => Some(Number::from_f64(f64::from_le_bytes(input.word()?)).ok_or("invalid number")?),
                        _ => return Err("invalid number tag"),
                    };
                    values.push(n);
                }
                Column::Numbers(values)
            }
            2 => {
                let n = input.u32()? as usize;
                if n > rows || n > raw.len().saturating_sub(input.at) / 4 {
                    return Err("invalid dictionary size");
                }
                let mut dictionary = Vec::with_capacity(n);
                for _ in 0..n {
                    let len = input.u32()? as usize;
                    let s = std::str::from_utf8(input.take(len)?).map_err(|_| "invalid dictionary text")?;
                    dictionary.push(s.to_owned());
                }
                if rows > raw.len().saturating_sub(input.at) / 4 {
                    return Err("truncated dictionary indices");
                }
                let mut indices = Vec::with_capacity(rows);
                for _ in 0..rows {
                    let id = input.u32()?;
                    if id as usize > dictionary.len() {
                        return Err("invalid dictionary index");
                    }
                    indices.push(id.checked_sub(1));
                }
                Column::Text { dictionary, indices }
            }
            3 => {
                if rows > raw.len().saturating_sub(input.at) {
                    return Err("truncated boolean column");
                }
                let mut values = Vec::with_capacity(rows);
                for _ in 0..rows {
                    values.push(match input.byte()? {
                        0 => None,
                        1 => Some(false),
                        2 => Some(true),
                        _ => return Err("invalid boolean"),
                    });
                }
                Column::Bool(values)
            }
            4 => {
                let n = input.u32()? as usize;
                if n > rows || n > raw.len().saturating_sub(input.at) / 4 {
                    return Err("invalid dictionary size");
                }
                let mut dictionary = Vec::with_capacity(n);
                for _ in 0..n {
                    let len = input.u32()? as usize;
                    dictionary.push(
                        std::str::from_utf8(input.take(len)?)
                            .map_err(|_| "invalid dictionary text")?
                            .to_owned(),
                    );
                }
                if rows > raw.len().saturating_sub(input.at) {
                    return Err("truncated mixed column");
                }
                let mut values = Vec::with_capacity(rows);
                for _ in 0..rows {
                    let value = match input.byte()? {
                        0 => MixedCell::Null,
                        1 => MixedCell::Number(Number::from(i64::from_le_bytes(input.word()?))),
                        2 => MixedCell::Number(Number::from(u64::from_le_bytes(input.word()?))),
                        3 => MixedCell::Number(
                            Number::from_f64(f64::from_le_bytes(input.word()?)).ok_or("invalid number")?,
                        ),
                        4 => {
                            let id = input.u32()?;
                            if id as usize >= dictionary.len() {
                                return Err("invalid dictionary index");
                            }
                            MixedCell::Text(id)
                        }
                        5 => MixedCell::Bool(false),
                        6 => MixedCell::Bool(true),
                        _ => return Err("invalid mixed cell tag"),
                    };
                    values.push(value);
                }
                Column::Mixed { dictionary, values }
            }
            _ => return Err("invalid column type"),
        };
        columns.push(column);
    }
    if input.at != raw.len() {
        return Err("unexpected chart column data");
    }
    Ok(Columns { rows, columns })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn typed_columns_round_trip_nulls_numbers_and_dictionary_values() {
        let source = vec![
            vec![json!(1), json!(-2), json!(3.5), Value::Null],
            vec![json!("a"), json!("b"), json!("a"), Value::Null],
            vec![json!(true), json!(false), Value::Null, json!(true)],
            vec![json!(1), json!(""), Value::Null, json!(false)],
        ];
        let decoded = decode(&encode(&source).unwrap()).unwrap();
        for (column, expected) in decoded.columns.iter().zip(source) {
            assert_eq!(
                (0..decoded.rows).map(|i| column.cell(i).unwrap()).collect::<Vec<_>>(),
                expected
            );
        }
    }

    #[test]
    fn offline_decoder_fixture_is_the_rust_codec() {
        let fixture: Value =
            serde_json::from_str(include_str!("../../tools/rv-gate/fixtures/compact-columns.json")).unwrap();
        let rows = fixture["expectedRows"].as_array().unwrap();
        let cells: Vec<Vec<Value>> = (0..3)
            .map(|column| rows.iter().map(|row| row[column].clone()).collect())
            .collect();
        let encoded = encode(&cells).unwrap();
        assert_eq!(serde_json::to_value(&encoded).unwrap(), fixture["compact"]);
        let decoded = decode(&encoded).unwrap();
        for (column, expected) in decoded.columns.iter().zip(cells) {
            assert_eq!(
                (0..decoded.rows)
                    .map(|row| column.cell(row).unwrap())
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }

    #[test]
    fn malformed_and_oversize_data_are_rejected() {
        let mut encoded = encode(&[vec![json!(1)]]).unwrap();
        encoded.version = 2;
        assert!(decode(&encoded).is_err());
        encoded.version = 1;
        encoded.bytes = MAX_BYTES + 1;
        assert!(decode(&encoded).is_err());
        encoded.bytes = usize::MAX;
        assert!(decode(&encoded).is_err());
        encoded.bytes = 12;
        encoded.data = "A".repeat(3000);
        assert!(decode(&encoded).is_err());
        encoded.bytes = 5;
        assert!(decode(&encoded).is_err());
        assert!(encode(&[vec![json!(1), json!({"nested": 2})]]).is_none());
        let mut encoded = encode(&[vec![json!(1)]]).unwrap();
        let mut bytes = STANDARD.decode(&encoded.data).unwrap();
        bytes.push(0);
        encoded.data = STANDARD.encode(bytes);
        assert!(decode(&encoded).is_err());
    }

    #[test]
    fn line_layout_matches_object_rows() {
        use crate::block::ChartBlock;
        use crate::layout::{ChartTheme, Options, Prepared, layout, layout_columns_prepared_reusing};
        let names = vec!["x".into(), "y".into(), "series".into()];
        let cells = vec![
            vec![json!(1), json!(2), json!(3), json!(4)],
            vec![json!(3.5), Value::Null, json!(9.2), json!(1.0)],
            vec![json!("a"), json!("a"), json!("b"), json!("b")],
        ];
        let data = decode(&encode(&cells).unwrap()).unwrap();
        let quant = BTreeMap::new();
        let view = View {
            names: &names,
            data: &data,
            quant: &quant,
            shown: &[],
            show_values: false,
            kept: None,
        };
        let rows: Vec<Value> = (0..data.rows)
            .map(|i| json!({"x": cells[0][i], "y": cells[1][i], "series": cells[2][i]}))
            .collect();
        let block = ChartBlock::from_value(
            &json!({"type":"line", "title":"Comparison", "encoding":{"x":"x", "y":"y", "color":"series"}}),
        )
        .unwrap();
        let theme = ChartTheme::default();
        let opts = Options::default();
        let old = layout(&block, &rows, &theme, &opts);
        let new = layout_columns_prepared_reusing(&block, &view, &theme, &opts, &Prepared::default(), Vec::new());
        assert_eq!(serde_json::to_value(old).unwrap(), serde_json::to_value(new).unwrap());
    }
}
