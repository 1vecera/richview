//! Bridge Python tables and chart calls to the Rust façade.
mod table;

use pyo3::create_exception;
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyBytes;
use richview_charts::Chart;
use serde::Serialize;

create_exception!(_native, NativeChartError, PyValueError);

#[pyclass]
struct NativeChart {
    chart: Chart<'static>,
}

#[pymethods]
impl NativeChart {
    #[new]
    #[pyo3(signature = (spec, kind, input, locale=None, embed_fonts=true))]
    fn new(
        spec: &str,
        kind: &str,
        input: &Bound<'_, PyAny>,
        locale: Option<&str>,
        embed_fonts: bool,
    ) -> PyResult<Self> {
        let table = table::read(kind, input)?;
        let spec =
            serde_json::from_str(spec).map_err(|error| PyValueError::new_err(error.to_string()))?;
        let chart = Chart::from_spec(spec, table).embed_fonts(embed_fonts);
        let chart = match locale {
            Some(locale) => chart.locale(locale),
            None => chart,
        };
        Ok(Self { chart })
    }

    fn validate(&self) -> PyResult<String> {
        let findings = match self.chart.validate() {
            Ok(findings) | Err(findings) => findings,
        };
        encode(&findings)
    }

    fn prepared(&self) -> PyResult<String> {
        encode(&self.chart.prepared().map_err(chart_error)?)
    }

    fn to_svg(&self, width: f64) -> PyResult<String> {
        self.chart.to_svg(width).map_err(chart_error)
    }

    fn to_png_scaled<'py>(
        &self,
        py: Python<'py>,
        width: f64,
        scale: f64,
    ) -> PyResult<Bound<'py, PyBytes>> {
        let png = self
            .chart
            .to_png_scaled(width, scale)
            .map_err(chart_error)?;
        Ok(PyBytes::new(py, &png))
    }

    fn to_html(&self) -> PyResult<String> {
        self.chart.to_html().map_err(chart_error)
    }
}

fn encode(value: &impl Serialize) -> PyResult<String> {
    serde_json::to_string(value).map_err(|error| PyRuntimeError::new_err(error.to_string()))
}

fn chart_error(findings: impl Serialize) -> PyErr {
    match encode(&findings) {
        Ok(findings) => NativeChartError::new_err(findings),
        Err(error) => error,
    }
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_class::<NativeChart>()?;
    module.add(
        "NativeChartError",
        module.py().get_type::<NativeChartError>(),
    )
}
