//! Test double for checking the Python wheel and FFI contract before the façade can be linked.
use std::marker::PhantomData;

use serde::Serialize;
use serde_json::{Value, json};

#[derive(Serialize)]
pub struct Diagnostic {
    level: &'static str,
    code: &'static str,
    message: String,
    path: &'static str,
    line: usize,
    tag: &'static str,
}

pub struct Column {
    pub name: String,
    pub values: ColumnValues,
}

#[non_exhaustive]
#[derive(Debug)]
pub enum ColumnValues {
    Number(Vec<Option<f64>>),
    Integer(Vec<Option<i64>>),
    Text(Vec<Option<String>>),
    Boolean(Vec<Option<bool>>),
    Date(Vec<Option<String>>),
    TimestampMillis(Vec<Option<i64>>),
}

pub struct Table {
    summary: String,
}

impl Table {
    pub fn from_rows(rows: Vec<Value>) -> Result<Self, Vec<Diagnostic>> {
        Ok(Self {
            summary: format!("{} rows", rows.len()),
        })
    }

    pub fn from_columns(columns: Vec<Column>) -> Result<Self, Vec<Diagnostic>> {
        Ok(Self {
            summary: columns
                .into_iter()
                .map(|column| format!("{}={:?}", column.name, column.values))
                .collect::<Vec<_>>()
                .join(", "),
        })
    }
}

pub struct Chart<'a> {
    spec: Value,
    table: Table,
    locale: String,
    marker: PhantomData<&'a Table>,
}

impl Chart<'static> {
    pub fn from_spec(spec: Value, table: Table) -> Self {
        Self {
            spec,
            table,
            locale: "en-US".to_owned(),
            marker: PhantomData,
        }
    }
}

impl Chart<'_> {
    pub fn locale(mut self, locale: &str) -> Self {
        self.locale = locale.to_owned();
        self
    }

    pub fn embed_fonts(self, _embed: bool) -> Self {
        self
    }

    pub fn validate(&self) -> Result<Vec<Diagnostic>, Vec<Diagnostic>> {
        let missing = self.spec["encoding"]["x"] == "missing";
        let findings = vec![Diagnostic {
            level: if missing { "error" } else { "info" },
            code: if missing { "block.field" } else { "chart.test" },
            message: self.table.summary.clone(),
            path: "chart.encoding.x",
            line: 7,
            tag: "chart",
        }];
        if missing { Err(findings) } else { Ok(findings) }
    }

    pub fn prepared(&self) -> Result<Value, Vec<Diagnostic>> {
        Ok(json!({
            "v": 1,
            "payload": {"fixture": "projected", "lang": self.locale},
            "diagnostics": self.validate()?,
        }))
    }

    pub fn to_svg(&self, width: f64) -> Result<String, Vec<Diagnostic>> {
        self.validate()?;
        Ok(format!(r#"<svg width="{width}"></svg>"#))
    }

    pub fn to_png_scaled(&self, _width: f64, _scale: f64) -> Result<Vec<u8>, Vec<Diagnostic>> {
        self.validate()?;
        Ok(b"contract-fixture".to_vec())
    }

    pub fn to_html(&self) -> Result<String, Vec<Diagnostic>> {
        self.validate()?;
        Ok("<!doctype html><title>RichView Charts contract fixture</title>".into())
    }
}
