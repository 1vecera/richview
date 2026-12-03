use crate::{html, png};
use richview_chart_spec::{Drawing, PrepareOptions, prepare};
use serde_json::{Map, Value, json};
use std::borrow::Cow;

pub use richview_chart_spec::{Column, ColumnValues, Diagnostic, Prepared, Table};

/// One chart spec and the data it draws.
pub struct Chart<'a> {
    spec: Value,
    table: Cow<'a, Table>,
    options: PrepareOptions,
}

impl Chart<'static> {
    /// Build a chart from a spec written by any binding.
    pub fn from_spec(spec: Value, table: Table) -> Self {
        Self {
            spec,
            table: Cow::Owned(table),
            options: PrepareOptions::default(),
        }
    }
}

impl<'a> Chart<'a> {
    /// Build a chart of a registry type, borrowing the data.
    pub fn new(kind: &str, table: &'a Table) -> Self {
        Self::builder(kind, table, true)
    }

    fn builder(kind: &str, table: &'a Table, encoding: bool) -> Self {
        let mut spec = json!({"v": 1, "type": kind});
        if encoding {
            spec["encoding"] = json!({});
        }
        Self {
            spec,
            table: Cow::Borrowed(table),
            options: PrepareOptions::default(),
        }
    }

    /// The versioned JSON spec, without the separately supplied table.
    pub fn spec(&self) -> Value {
        let mut spec = self.spec.clone();
        if let Some(fields) = spec.as_object_mut() {
            fields.entry("v").or_insert(json!(1));
        }
        spec
    }

    /// Select a display language for validation, prepared charts and exports.
    pub fn locale(mut self, locale: &str) -> Self {
        self.options.locale = locale.to_owned();
        self
    }

    /// Include the preset's faces in SVG exports. Defaults to true.
    pub fn embed_fonts(mut self, embed: bool) -> Self {
        self.options.embed_fonts = embed;
        self
    }

    /// Validate the chart and its data, returning all findings.
    pub fn validate(&self) -> Result<Vec<Diagnostic>, Vec<Diagnostic>> {
        self.prepared().map(|chart| chart.diagnostics().to_vec())
    }

    /// Project the chart to the author's precision for the browser.
    pub fn prepared(&self) -> Result<Prepared, Vec<Diagnostic>> {
        prepare(&self.spec, Some(&self.table), &self.options).map(|drawing| drawing.prepared)
    }

    /// Draw an SVG at the requested width in pixels.
    pub fn to_svg(&self, width: f64) -> Result<String, Vec<Diagnostic>> {
        self.drawing(width).map(|drawing| drawing.svg())
    }

    /// Draw PNG bytes at twice the requested CSS width, like Download PNG in reports.
    pub fn to_png(&self, width: f64) -> Result<Vec<u8>, Vec<Diagnostic>> {
        self.to_png_scaled(width, 2.0)
    }

    /// Lay out the chart at the given CSS width and rasterise it at `scale` pixels per CSS pixel.
    pub fn to_png_scaled(&self, width: f64, scale: f64) -> Result<Vec<u8>, Vec<Diagnostic>> {
        if !scale.is_finite() || scale <= 0.0 {
            return Err(vec![
                Diagnostic::new(
                    "error",
                    "block.schema",
                    "PNG scale must be a positive finite number.",
                    "options.scale",
                )
                .with_location(None, "chart"),
            ]);
        }
        let drawing = self.drawing(width)?;
        png::render(&drawing, scale).map_err(|message| {
            let mut diagnostics = drawing.prepared.diagnostics().to_vec();
            diagnostics.push(
                Diagnostic::new("error", "chart.failed", message, "chart")
                    .with_location(None, "chart"),
            );
            diagnostics
        })
    }

    fn drawing(&self, width: f64) -> Result<Drawing, Vec<Diagnostic>> {
        let options = PrepareOptions {
            width,
            ..self.options.clone()
        };
        prepare(&self.spec, Some(&self.table), &options)
    }

    /// Create a self-contained HTML page with the interactive chart.
    pub fn to_html(&self) -> Result<String, Vec<Diagnostic>> {
        html::render(&self.prepared()?)
    }

    /// Bind one of a chart type's channels to a column or column list.
    pub fn encoding(mut self, channel: &str, column: impl Into<Value>) -> Self {
        self.spec["encoding"][channel] = column.into();
        self
    }

    pub fn color(mut self, column: &str) -> Self {
        if let Some(highlight) = self
            .spec
            .get_mut("highlight")
            .and_then(Value::as_object_mut)
        {
            highlight.insert("by".to_owned(), json!(column));
        }
        self.encoding("color", column)
    }

    pub fn title(mut self, title: &str) -> Self {
        self.spec["title"] = json!(title);
        self
    }

    pub fn subtitle(mut self, subtitle: &str) -> Self {
        self.spec["subtitle"] = json!(subtitle);
        self
    }

    pub fn digits(mut self, digits: u8) -> Self {
        self.spec["digits"] = json!(digits);
        self
    }

    pub fn x_axis(self, options: impl FnOnce(Axis) -> Axis) -> Self {
        self.axis("x", options)
    }

    pub fn y_axis(self, options: impl FnOnce(Axis) -> Axis) -> Self {
        self.axis("y", options)
    }

    fn axis(mut self, axis: &str, options: impl FnOnce(Axis) -> Axis) -> Self {
        let existing = self
            .spec
            .pointer(&format!("/axes/{axis}"))
            .filter(|value| value.is_object())
            .cloned()
            .unwrap_or(json!({}));
        self.spec["axes"][axis] = options(Axis(existing)).0;
        self
    }

    pub fn highlight<T: Into<Value>>(mut self, values: impl IntoIterator<Item = T>) -> Self {
        self.spec["highlight"]["include"] =
            Value::Array(values.into_iter().map(Into::into).collect());
        if let Some(field) = self.spec.pointer("/encoding/color").and_then(Value::as_str) {
            self.spec["highlight"]["by"] = json!(field);
        }
        self
    }

    fn annotation(mut self, annotation: Value) -> Self {
        let annotations = &mut self.spec["annotations"];
        if annotations.is_null() {
            *annotations = json!([]);
        }
        if let Some(annotations) = annotations.as_array_mut() {
            annotations.push(annotation);
        }
        self
    }

    pub fn note<K, V>(self, text: &str, at: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<String>,
        V: Into<Value>,
    {
        self.annotation(json!({"kind": "point", "at": anchor(at), "text": text}))
    }

    pub fn rule_x(self, x: impl Into<Value>, text: &str) -> Self {
        self.annotation(json!({"kind": "line", "at": {"x": x.into()}, "text": text}))
    }

    pub fn rule_y(self, y: impl Into<Value>, text: &str) -> Self {
        self.annotation(json!({"kind": "line", "at": {"y": y.into()}, "text": text}))
    }

    pub fn band_x(self, from: impl Into<Value>, to: impl Into<Value>, text: &str) -> Self {
        self.annotation(json!({"kind": "band", "from": {"x": from.into()}, "to": {"x": to.into()}, "text": text}))
    }

    pub fn band_y(self, from: impl Into<Value>, to: impl Into<Value>, text: &str) -> Self {
        self.annotation(json!({"kind": "band", "from": {"y": from.into()}, "to": {"y": to.into()}, "text": text}))
    }

    pub fn range(self, from: Value, to: Value, text: &str) -> Self {
        self.annotation(json!({"kind": "range", "from": from, "to": to, "text": text}))
    }

    pub fn label<K, V>(self, text: &str, at: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<String>,
        V: Into<Value>,
    {
        self.annotation(json!({"kind": "text", "at": anchor(at), "text": text}))
    }

    pub fn theme(mut self, theme: Theme) -> Self {
        self.spec["theme"] = theme.0;
        self
    }
}

fn anchor<K: Into<String>, V: Into<Value>>(pairs: impl IntoIterator<Item = (K, V)>) -> Value {
    Value::Object(
        pairs
            .into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect(),
    )
}

pub struct Axis(Value);

impl Axis {
    pub fn label(mut self, text: &str) -> Self {
        self.0["label"] = json!(text);
        self
    }
    pub fn format(mut self, format: Format) -> Self {
        self.0["format"] = json!(format.name());
        self
    }
    pub fn unit(mut self, unit: &str) -> Self {
        self.0["unit"] = json!(unit);
        self
    }
    pub fn digits(mut self, digits: u8) -> Self {
        self.0["digits"] = json!(digits);
        self
    }
    pub fn min(mut self, min: f64) -> Self {
        self.0["min"] = json!(min);
        self
    }
    pub fn max(mut self, max: f64) -> Self {
        self.0["max"] = json!(max);
        self
    }
    pub fn locale(mut self, locale: &str) -> Self {
        self.0["locale"] = json!(locale);
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Format {
    Number,
    NumberCompact,
    Percent,
    Year,
}

impl Format {
    fn name(self) -> &'static str {
        match self {
            Self::Number => "number",
            Self::NumberCompact => "number_compact",
            Self::Percent => "percent",
            Self::Year => "year",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Step {
    XSmall,
    Small,
    Medium,
    Large,
    XLarge,
}

impl Step {
    fn name(self) -> &'static str {
        richview_chart_spec::settings::STEPS[self as usize]
    }
}

#[derive(Clone, Debug)]
pub struct Theme(Value);

impl Theme {
    pub fn preset(name: &str) -> Self {
        Self(json!({"preset": name}))
    }
    pub fn brand(mut self, colour: &str) -> Self {
        self.0["colors"]["brand"] = json!(colour);
        self
    }
    pub fn secondary(mut self, colour: &str) -> Self {
        self.0["colors"]["secondary"] = json!(colour);
        self
    }
    pub fn background(mut self, colour: &str) -> Self {
        self.0["colors"]["background"] = json!(colour);
        self
    }
    fn with_step(mut self, key: &str, step: Step) -> Self {
        self.0[key] = json!(step.name());
        self
    }
    pub fn text_size(self, step: Step) -> Self {
        self.with_step("text-size", step)
    }
    pub fn corners(self, step: Step) -> Self {
        self.with_step("corners", step)
    }
    pub fn lines(self, step: Step) -> Self {
        self.with_step("lines", step)
    }
    pub fn gridlines(self, step: Step) -> Self {
        self.with_step("gridlines", step)
    }
    pub fn tint(self, step: Step) -> Self {
        self.with_step("tint", step)
    }
    pub fn motion(self, step: Step) -> Self {
        self.with_step("motion", step)
    }
}

// Generated from the chart schema by tests/builder_generation.rs.

/// Build a `line` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, line};\n\nfn chart(table: &Table) -> Chart<'_> {\n    line(table)\n        .color(\"bike\")\n        .x(\"month\")\n        .y(\"trips\")\n        .title(\"E-bikes overtook classic bikes in July\")\n}\n```"]
pub fn line(table: &Table) -> Chart<'_> {
    Chart::new("line", table)
}

/// Build a `bar` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, bar};\n\nfn chart(table: &Table) -> Chart<'_> {\n    bar(table)\n        .x(\"checkpoint\")\n        .y(\"minutes\")\n        .title(\"Terminal 1 North kept passengers waiting twice the promised time\")\n}\n```"]
pub fn bar(table: &Table) -> Chart<'_> {
    Chart::new("bar", table)
}

/// Build a `scatter` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, scatter};\n\nfn chart(table: &Table) -> Chart<'_> {\n    scatter(table)\n        .color(\"process\")\n        .label_column(\"farm\")\n        .size(\"bags\")\n        .x(\"altitude\")\n        .y(\"score\")\n        .title(\"Higher farms scored better, with one frost-hit exception\")\n}\n```"]
pub fn scatter(table: &Table) -> Chart<'_> {
    Chart::new("scatter", table)
}

/// Build a `area` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, area};\n\nfn chart(table: &Table) -> Chart<'_> {\n    area(table)\n        .color(\"source\")\n        .x(\"hour\")\n        .y(\"mw\")\n        .title(\"Solar carried the island's midday load; diesel filled the evening peak\")\n}\n```"]
pub fn area(table: &Table) -> Chart<'_> {
    Chart::new("area", table)
}

/// Build a `pie` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, pie};\n\nfn chart(table: &Table) -> Chart<'_> {\n    pie(table)\n        .x(\"use\")\n        .y(\"litres\")\n        .title(\"Showers and toilets use more than half of a household's water\")\n}\n```"]
pub fn pie(table: &Table) -> Chart<'_> {
    Chart::new("pie", table)
}

/// Build a `heatmap` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, heatmap};\n\nfn chart(table: &Table) -> Chart<'_> {\n    heatmap(table)\n        .color(\"swimmers\")\n        .x(\"hour\")\n        .y(\"day\")\n        .title(\"The pool is busiest on weekday evenings and Saturday mornings\")\n}\n```"]
pub fn heatmap(table: &Table) -> Chart<'_> {
    Chart::new("heatmap", table)
}

/// Build a `histogram` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, histogram};\n\nfn chart(table: &Table) -> Chart<'_> {\n    histogram(table)\n        .x(\"minutes\")\n        .title(\"Runners bunch just under the four-hour mark\")\n}\n```"]
pub fn histogram(table: &Table) -> Chart<'_> {
    Chart::new("histogram", table)
}

/// Build a `boxplot` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, boxplot};\n\nfn chart(table: &Table) -> Chart<'_> {\n    boxplot(table)\n        .x(\"oven\")\n        .y(\"seconds\")\n        .title(\"The wood-fired oven bakes a pizza in half the time, and more evenly\")\n}\n```"]
pub fn boxplot(table: &Table) -> Chart<'_> {
    Chart::new("boxplot", table)
}

/// Build a `interval` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, interval};\n\nfn chart(table: &Table) -> Chart<'_> {\n    interval(table)\n        .lower(\"low\")\n        .upper(\"high\")\n        .x(\"proposal\")\n        .y(\"share\")\n        .title(\"Only the library has majority support beyond the margin of error\")\n}\n```"]
pub fn interval(table: &Table) -> Chart<'_> {
    Chart::new("interval", table)
}

/// Build a `waterfall` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, waterfall};\n\nfn chart(table: &Table) -> Chart<'_> {\n    waterfall(table)\n        .measure(\"kind\")\n        .x(\"step\")\n        .y(\"amount\")\n        .title(\"Referrals more than made up for every reader the newsletter lost\")\n}\n```"]
pub fn waterfall(table: &Table) -> Chart<'_> {
    Chart::new("waterfall", table)
}

/// Build a `treemap` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, treemap};\n\nfn chart(table: &Table) -> Chart<'_> {\n    treemap(table)\n        .label_column(\"part\")\n        .parent(\"kind\")\n        .y(\"km2\")\n        .title(\"Forest covers more than half the national park\")\n}\n```"]
pub fn treemap(table: &Table) -> Chart<'_> {
    Chart::new("treemap", table)
}

/// Build a `funnel` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, funnel};\n\nfn chart(table: &Table) -> Chart<'_> {\n    funnel(table)\n        .x(\"stage\")\n        .y(\"trees\")\n        .title(\"One in five seedlings became an established tree\")\n}\n```"]
pub fn funnel(table: &Table) -> Chart<'_> {
    Chart::new("funnel", table)
}

/// Build a `dumbbell` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, dumbbell};\n\nfn chart(table: &Table) -> Chart<'_> {\n    dumbbell(table)\n        .lower(\"before\")\n        .upper(\"after\")\n        .x(\"school\")\n        .title(\"Reading scores rose in every school, most where they started lowest\")\n}\n```"]
pub fn dumbbell(table: &Table) -> Chart<'_> {
    Chart::new("dumbbell", table)
}

/// Build a `band` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, band};\n\nfn chart(table: &Table) -> Chart<'_> {\n    band(table)\n        .lower(\"low\")\n        .upper(\"high\")\n        .x(\"day\")\n        .y(\"level\")\n        .title(\"The river could pass its flood stage this weekend\")\n}\n```"]
pub fn band(table: &Table) -> Chart<'_> {
    Chart::new("band", table)
}

/// Build a `bullet` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, bullet};\n\nfn chart(table: &Table) -> Chart<'_> {\n    bullet(table)\n        .target(\"goal\")\n        .x(\"reservoir\")\n        .y(\"full\")\n        .title(\"Ashby and Stone Creek sit far below their seasonal targets\")\n}\n```"]
pub fn bullet(table: &Table) -> Chart<'_> {
    Chart::new("bullet", table)
}

/// Build a `candlestick` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, candlestick};\n\nfn chart(table: &Table) -> Chart<'_> {\n    candlestick(table)\n        .close(\"close\")\n        .high(\"high\")\n        .low(\"low\")\n        .open(\"open\")\n        .x(\"day\")\n        .title(\"Shares fell 12% on the profit warning and won back half within two weeks\")\n}\n```"]
pub fn candlestick(table: &Table) -> Chart<'_> {
    Chart::new("candlestick", table)
}

/// Build a `icicle` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, icicle};\n\nfn chart(table: &Table) -> Chart<'_> {\n    icicle(table)\n        .label_column(\"part\")\n        .parent(\"kind\")\n        .y(\"kb\")\n        .title(\"Images weigh more than all the code on the page\")\n}\n```"]
pub fn icicle(table: &Table) -> Chart<'_> {
    Chart::new("icicle", table)
}

/// Build a `map` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, map};\n\nfn chart(table: &Table) -> Chart<'_> {\n    map(table)\n        .region(\"country\")\n        .y(\"readers\")\n        .title(\"Subscribers on every inhabited continent, led by the United States and India\")\n}\n```"]
pub fn map(table: &Table) -> Chart<'_> {
    Chart::new("map", table)
}

/// Build a `ohlc` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, ohlc};\n\nfn chart(table: &Table) -> Chart<'_> {\n    ohlc(table)\n        .close(\"close\")\n        .high(\"high\")\n        .low(\"low\")\n        .open(\"open\")\n        .x(\"day\")\n        .title(\"Wheat climbed through the dry spell and eased once the rain came\")\n}\n```"]
pub fn ohlc(table: &Table) -> Chart<'_> {
    Chart::new("ohlc", table)
}

/// Build a `radar` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, radar};\n\nfn chart(table: &Table) -> Chart<'_> {\n    radar(table)\n        .color(\"camera\")\n        .x(\"measure\")\n        .y(\"score\")\n        .title(\"The superzoom reaches furthest but gives up low light and pocket size\")\n}\n```"]
pub fn radar(table: &Table) -> Chart<'_> {
    Chart::new("radar", table)
}

/// Build a `sunburst` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, sunburst};\n\nfn chart(table: &Table) -> Chart<'_> {\n    sunburst(table)\n        .label_column(\"part\")\n        .parent(\"of\")\n        .y(\"hours\")\n        .title(\"Screens take more of the day than sport and friends together\")\n}\n```"]
pub fn sunburst(table: &Table) -> Chart<'_> {
    Chart::new("sunburst", table)
}

/// Build a `pareto` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, pareto};\n\nfn chart(table: &Table) -> Chart<'_> {\n    pareto(table)\n        .x(\"cause\")\n        .y(\"tickets\")\n        .title(\"Three causes explain four in five help-desk tickets\")\n}\n```"]
pub fn pareto(table: &Table) -> Chart<'_> {
    Chart::new("pareto", table)
}

/// Build a `tree` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, tree};\n\nfn chart(table: &Table) -> Chart<'_> {\n    tree(table)\n        .label_column(\"part\")\n        .parent(\"section\")\n        .y(\"players\")\n        .title(\"Strings fill four of the orchestra's ten sections\")\n}\n```"]
pub fn tree(table: &Table) -> Chart<'_> {
    Chart::new("tree", table)
}

/// Build a `combo` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, combo};\n\nfn chart(table: &Table) -> Chart<'_> {\n    combo(table)\n        .line(\"temp\")\n        .x(\"month\")\n        .y(\"litres\")\n        .title(\"Ice-cream sales rise and fall with the temperature\")\n}\n```"]
pub fn combo(table: &Table) -> Chart<'_> {
    Chart::new("combo", table)
}

/// Build a `rose` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, rose};\n\nfn chart(table: &Table) -> Chart<'_> {\n    rose(table)\n        .x(\"month\")\n        .y(\"visitors\")\n        .title(\"The lake has two seasons, swimmers in July and skaters in January\")\n}\n```"]
pub fn rose(table: &Table) -> Chart<'_> {
    Chart::new("rose", table)
}

/// Build a `waffle` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, waffle};\n\nfn chart(table: &Table) -> Chart<'_> {\n    waffle(table)\n        .x(\"type\")\n        .y(\"donors\")\n        .title(\"Types O and A make up 85 of every 100 blood donors\")\n}\n```"]
pub fn waffle(table: &Table) -> Chart<'_> {
    Chart::new("waffle", table)
}

/// Build a `gauge` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, gauge};\n\nfn chart(table: &Table) -> Chart<'_> {\n    gauge(table)\n        .x(\"station\")\n        .y(\"aqi\")\n        .title(\"Tuesday's air was unhealthy for sensitive groups\")\n}\n```"]
pub fn gauge(table: &Table) -> Chart<'_> {
    Chart::new("gauge", table)
}

/// Build a `calendar` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, calendar};\n\nfn chart(table: &Table) -> Chart<'_> {\n    calendar(table)\n        .x(\"day\")\n        .y(\"km\")\n        .title(\"The weekly long run grows for six weeks, then tapers before the race\")\n}\n```"]
pub fn calendar(table: &Table) -> Chart<'_> {
    Chart::new("calendar", table)
}

/// Build a `streamgraph` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, streamgraph};\n\nfn chart(table: &Table) -> Chart<'_> {\n    streamgraph(table)\n        .color(\"range\")\n        .x(\"month\")\n        .y(\"sales\")\n        .title(\"Ski gear gives way to hiking and swimwear, then returns in autumn\")\n}\n```"]
pub fn streamgraph(table: &Table) -> Chart<'_> {
    Chart::new("streamgraph", table)
}

/// Build a `ribbon` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, ribbon};\n\nfn chart(table: &Table) -> Chart<'_> {\n    ribbon(table)\n        .color(\"sport\")\n        .x(\"year\")\n        .y(\"hours\")\n        .title(\"Padel climbed from last to first in four years while squash fell to last\")\n}\n```"]
pub fn ribbon(table: &Table) -> Chart<'_> {
    Chart::new("ribbon", table)
}

/// Build a `sankey` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, sankey};\n\nfn chart(table: &Table) -> Chart<'_> {\n    sankey(table)\n        .source(\"from\")\n        .target(\"to\")\n        .y(\"tonnes\")\n        .title(\"Barely half of what is harvested gets eaten\")\n}\n```"]
pub fn sankey(table: &Table) -> Chart<'_> {
    Chart::new("sankey", table)
}

/// Build a `alluvial` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, alluvial};\n\nfn chart(table: &Table) -> Chart<'_> {\n    alluvial(table)\n        .dimensions([\"Material\", \"Bin\", \"Fate\"])\n        .y(\"tonnes\")\n        .title(\"Most plastic is burned, even from the sorted bin; glass and paper mostly come back\")\n}\n```"]
pub fn alluvial(table: &Table) -> Chart<'_> {
    Chart::new("alluvial", table)
}

/// Build a `chord` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, chord};\n\nfn chart(table: &Table) -> Chart<'_> {\n    chord(table)\n        .source(\"from\")\n        .target(\"to\")\n        .y(\"k\")\n        .title(\"Most ferry passengers travel between the three largest islands\")\n}\n```"]
pub fn chord(table: &Table) -> Chart<'_> {
    Chart::new("chord", table)
}

/// Build a `network` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, network};\n\nfn chart(table: &Table) -> Chart<'_> {\n    network(table)\n        .source(\"ingredient\")\n        .target(\"dish\")\n        .title(\"Garlic and olive oil hold the menu together\")\n}\n```"]
pub fn network(table: &Table) -> Chart<'_> {
    Chart::new("network", table)
}

/// Build a `lollipop` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, lollipop};\n\nfn chart(table: &Table) -> Chart<'_> {\n    lollipop(table)\n        .x(\"species\")\n        .y(\"change\")\n        .title(\"Swifts fell furthest while blackcaps boomed\")\n}\n```"]
pub fn lollipop(table: &Table) -> Chart<'_> {
    Chart::new("lollipop", table)
}

/// Build a `violin` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, violin};\n\nfn chart(table: &Table) -> Chart<'_> {\n    violin(table)\n        .x(\"class\")\n        .y(\"score\")\n        .title(\"Both classes average 68, but class B is split in two\")\n}\n```"]
pub fn violin(table: &Table) -> Chart<'_> {
    Chart::new("violin", table)
}

/// Build a `dotplot` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, dotplot};\n\nfn chart(table: &Table) -> Chart<'_> {\n    dotplot(table)\n        .color(\"grinder\")\n        .x(\"seconds\")\n        .title(\"The new grinder pulls every shot within a second of 28; the old one wanders\")\n}\n```"]
pub fn dotplot(table: &Table) -> Chart<'_> {
    Chart::new("dotplot", table)
}

/// Build a `bin2d` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, bin2d};\n\nfn chart(table: &Table) -> Chart<'_> {\n    bin2d(table)\n        .x(\"area\")\n        .y(\"price\")\n        .title(\"Most flats for sale are small and cheap; family flats form a second cluster\")\n}\n```"]
pub fn bin2d(table: &Table) -> Chart<'_> {
    Chart::new("bin2d", table)
}

/// Build a `hexbin` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, hexbin};\n\nfn chart(table: &Table) -> Chart<'_> {\n    hexbin(table)\n        .x(\"distance\")\n        .y(\"fare\")\n        .title(\"Longer rides cost more\")\n}\n```"]
pub fn hexbin(table: &Table) -> Chart<'_> {
    Chart::new("hexbin", table)
}

/// Build a `density` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, density};\n\nfn chart(table: &Table) -> Chart<'_> {\n    density(table)\n        .color(\"sex\")\n        .x(\"grams\")\n        .title(\"Female hawks are heavier than males, with little overlap\")\n}\n```"]
pub fn density(table: &Table) -> Chart<'_> {
    Chart::new("density", table)
}

/// Build a `ecdf` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, ecdf};\n\nfn chart(table: &Table) -> Chart<'_> {\n    ecdf(table)\n        .color(\"rider\")\n        .x(\"minutes\")\n        .title(\"Four in five member trips end within 15 minutes; most visitor trips run longer\")\n}\n```"]
pub fn ecdf(table: &Table) -> Chart<'_> {
    Chart::new("ecdf", table)
}

/// Build a `qq` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, qq};\n\nfn chart(table: &Table) -> Chart<'_> {\n    qq(table)\n        .y(\"grams\")\n        .title(\"Apple weights follow a normal curve, apart from three giants\")\n}\n```"]
pub fn qq(table: &Table) -> Chart<'_> {
    Chart::new("qq", table)
}

/// Build a `strip` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, strip};\n\nfn chart(table: &Table) -> Chart<'_> {\n    strip(table)\n        .x(\"variety\")\n        .y(\"kg\")\n        .title(\"Roma plants yield alike; Brandywine is a gamble\")\n}\n```"]
pub fn strip(table: &Table) -> Chart<'_> {
    Chart::new("strip", table)
}

/// Build a `splom` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, splom};\n\nfn chart(table: &Table) -> Chart<'_> {\n    splom(table)\n        .dimensions([\"Diameter\", \"Height\", \"Volume\"])\n        .title(\"Thicker cherry trees hold far more timber; height tells much less\")\n}\n```"]
pub fn splom(table: &Table) -> Chart<'_> {
    Chart::new("splom", table)
}

/// Build a `parallel` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, parallel};\n\nfn chart(table: &Table) -> Chart<'_> {\n    parallel(table)\n        .color(\"class\")\n        .dimensions([\"mpg\", \"power\", \"weight\", \"accel\"])\n        .label_column(\"model\")\n        .title(\"Sports cars trade mileage for power and speed\")\n}\n```"]
pub fn parallel(table: &Table) -> Chart<'_> {
    Chart::new("parallel", table)
}

/// Build a `gantt` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, gantt};\n\nfn chart(table: &Table) -> Chart<'_> {\n    gantt(table)\n        .color(\"phase\")\n        .end(\"end\")\n        .label_column(\"task\")\n        .start(\"start\")\n        .title(\"Harvest, pressing and fermentation all crowd into September\")\n}\n```"]
pub fn gantt(table: &Table) -> Chart<'_> {
    Chart::new("gantt", table)
}

/// Build a `contour` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, contour};\n\nfn chart(table: &Table) -> Chart<'_> {\n    contour(table)\n        .x(\"east\")\n        .y(\"north\")\n        .z(\"height\")\n        .title(\"Two hills rise above the valley floor\")\n}\n```"]
pub fn contour(table: &Table) -> Chart<'_> {
    Chart::new("contour", table)
}

/// Build a `packed-bubble` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, packed_bubble};\n\nfn chart(table: &Table) -> Chart<'_> {\n    packed_bubble(table)\n        .color(\"sector\")\n        .label_column(\"product\")\n        .y(\"usd\")\n        .title(\"Coffee and tourism each earn more than all industry together\")\n}\n```"]
pub fn packed_bubble(table: &Table) -> Chart<'_> {
    Chart::new("packed-bubble", table)
}

/// Build a `wordcloud` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, wordcloud};\n\nfn chart(table: &Table) -> Chart<'_> {\n    wordcloud(table)\n        .label_column(\"word\")\n        .y(\"reviews\")\n        .title(\"The quiet and the breakfast come up most in the guesthouse's reviews\")\n}\n```"]
pub fn wordcloud(table: &Table) -> Chart<'_> {
    Chart::new("wordcloud", table)
}

/// Build a `venn` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, venn};\n\nfn chart(table: &Table) -> Chart<'_> {\n    venn(table)\n        .sets(\"format\")\n        .y(\"members\")\n        .title(\"Print and e-book borrowers are nearly separate crowds; audiobook listeners overlap both\")\n}\n```"]
pub fn venn(table: &Table) -> Chart<'_> {
    Chart::new("venn", table)
}

/// Build a `vector` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, vector};\n\nfn chart(table: &Table) -> Chart<'_> {\n    vector(table)\n        .angle(\"direction\")\n        .size(\"speed\")\n        .x(\"east\")\n        .y(\"north\")\n        .title(\"The wind circles the low and blows hardest on its eastern side\")\n}\n```"]
pub fn vector(table: &Table) -> Chart<'_> {
    Chart::new("vector", table)
}

/// Build a `flow` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, flow};\n\nfn chart(table: &Table) -> Chart<'_> {\n    flow(table)\n        .title(\"Nothing is written until every check passes\")\n        .nodes(serde_json::from_str(\"[{\\\"kind\\\":\\\"start\\\",\\\"title\\\":\\\"Nightly run starts\\\"},{\\\"id\\\":\\\"fresh\\\",\\\"kind\\\":\\\"decision\\\",\\\"title\\\":\\\"New files since the last run?\\\"}]\").unwrap())\n        .edges(serde_json::from_str(\"[\\\"Nightly run starts -> fresh\\\"]\").unwrap())\n}\n```"]
pub fn flow(table: &Table) -> Chart<'_> {
    Chart::builder("flow", table, false)
}

/// Build a `pivot` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, pivot};\n\nfn chart(table: &Table) -> Chart<'_> {\n    pivot(table)\n        .columns(\"Day\")\n        .rows(\"Bake\")\n        .values(\"sold\")\n        .title(\"Everything sells best on Saturday except rye, which peaks on Wednesday\")\n}\n```"]
pub fn pivot(table: &Table) -> Chart<'_> {
    Chart::new("pivot", table)
}

/// Build a `surface` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, surface};\n\nfn chart(table: &Table) -> Chart<'_> {\n    surface(table)\n        .x(\"water\")\n        .y(\"nitrogen\")\n        .z(\"yield\")\n        .title(\"Yield peaks at moderate water and 80 kg of nitrogen\")\n}\n```"]
pub fn surface(table: &Table) -> Chart<'_> {
    Chart::new("surface", table)
}

/// Build a `scatter3d` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, scatter3d};\n\nfn chart(table: &Table) -> Chart<'_> {\n    scatter3d(table)\n        .color(\"species\")\n        .x(\"bill_length\")\n        .y(\"bill_depth\")\n        .z(\"flipper\")\n        .title(\"Gentoo penguins stand apart in bill depth and flipper length\")\n}\n```"]
pub fn scatter3d(table: &Table) -> Chart<'_> {
    Chart::new("scatter3d", table)
}

/// Build a `bar3d` chart from a table.
///
#[doc = "```\nuse richview_charts::{Chart, Table, bar3d};\n\nfn chart(table: &Table) -> Chart<'_> {\n    bar3d(table)\n        .color(\"season\")\n        .x(\"station\")\n        .y(\"rain\")\n        .title(\"The coast gets its rain in winter, the mountains in summer\")\n}\n```"]
pub fn bar3d(table: &Table) -> Chart<'_> {
    Chart::new("bar3d", table)
}

impl Chart<'_> {
    /// Bind the `angle` channel.
    #[rustfmt::skip]
    pub fn angle(self, column: &str) -> Self {
        self.encoding("angle", column)
    }

    /// Bind the `close` channel.
    #[rustfmt::skip]
    pub fn close(self, column: &str) -> Self {
        self.encoding("close", column)
    }

    /// Bind the `columns` channel.
    #[rustfmt::skip]
    pub fn columns(self, column: &str) -> Self {
        self.encoding("columns", column)
    }

    /// Bind the `detail` channel.
    #[rustfmt::skip]
    pub fn detail(self, columns: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.encoding("detail", Value::Array(columns.into_iter().map(|column| Value::from(column.as_ref())).collect()))
    }

    /// Bind the `dimensions` channel.
    #[rustfmt::skip]
    pub fn dimensions(self, columns: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        self.encoding("dimensions", Value::Array(columns.into_iter().map(|column| Value::from(column.as_ref())).collect()))
    }

    /// Bind the `end` channel.
    #[rustfmt::skip]
    pub fn end(self, column: &str) -> Self {
        self.encoding("end", column)
    }

    /// Bind the `facet` channel.
    #[rustfmt::skip]
    pub fn facet(self, column: &str) -> Self {
        self.encoding("facet", column)
    }

    /// Bind the `high` channel.
    #[rustfmt::skip]
    pub fn high(self, column: &str) -> Self {
        self.encoding("high", column)
    }

    /// Bind the `label` channel.
    #[rustfmt::skip]
    pub fn label_column(self, column: &str) -> Self {
        self.encoding("label", column)
    }

    /// Bind the `lane` channel.
    #[rustfmt::skip]
    pub fn lane(self, column: &str) -> Self {
        self.encoding("lane", column)
    }

    /// Bind the `line` channel.
    #[rustfmt::skip]
    pub fn line(self, column: &str) -> Self {
        self.encoding("line", column)
    }

    /// Bind the `low` channel.
    #[rustfmt::skip]
    pub fn low(self, column: &str) -> Self {
        self.encoding("low", column)
    }

    /// Bind the `lower` channel.
    #[rustfmt::skip]
    pub fn lower(self, column: &str) -> Self {
        self.encoding("lower", column)
    }

    /// Bind the `measure` channel.
    #[rustfmt::skip]
    pub fn measure(self, column: &str) -> Self {
        self.encoding("measure", column)
    }

    /// Bind the `open` channel.
    #[rustfmt::skip]
    pub fn open(self, column: &str) -> Self {
        self.encoding("open", column)
    }

    /// Bind the `parent` channel.
    #[rustfmt::skip]
    pub fn parent(self, column: &str) -> Self {
        self.encoding("parent", column)
    }

    /// Bind the `region` channel.
    #[rustfmt::skip]
    pub fn region(self, column: &str) -> Self {
        self.encoding("region", column)
    }

    /// Bind the `rows` channel.
    #[rustfmt::skip]
    pub fn rows(self, column: &str) -> Self {
        self.encoding("rows", column)
    }

    /// Bind the `sets` channel.
    #[rustfmt::skip]
    pub fn sets(self, column: &str) -> Self {
        self.encoding("sets", column)
    }

    /// Bind the `size` channel.
    #[rustfmt::skip]
    pub fn size(self, column: &str) -> Self {
        self.encoding("size", column)
    }

    /// Bind the `source` channel.
    #[rustfmt::skip]
    pub fn source(self, column: &str) -> Self {
        self.encoding("source", column)
    }

    /// Bind the `start` channel.
    #[rustfmt::skip]
    pub fn start(self, column: &str) -> Self {
        self.encoding("start", column)
    }

    /// Bind the `target` channel.
    #[rustfmt::skip]
    pub fn target(self, column: &str) -> Self {
        self.encoding("target", column)
    }

    /// Bind the `upper` channel.
    #[rustfmt::skip]
    pub fn upper(self, column: &str) -> Self {
        self.encoding("upper", column)
    }

    /// Bind the `values` channel.
    #[rustfmt::skip]
    pub fn values(self, column: &str) -> Self {
        self.encoding("values", column)
    }

    /// Bind the `x` channel.
    #[rustfmt::skip]
    pub fn x(self, column: &str) -> Self {
        self.encoding("x", column)
    }

    /// Bind the `y` channel.
    #[rustfmt::skip]
    pub fn y(self, column: &str) -> Self {
        self.encoding("y", column)
    }

    /// Bind the `z` channel.
    #[rustfmt::skip]
    pub fn z(self, column: &str) -> Self {
        self.encoding("z", column)
    }

    /// Set `annotations` using the chart spec's vocabulary.
    pub fn annotations(mut self, value: Vec<Value>) -> Self {
        self.spec["annotations"] = Value::Array(value);
        self
    }

    /// Set `auto_annotations` using the chart spec's vocabulary.
    pub fn auto_annotations(mut self, value: bool) -> Self {
        self.spec["auto_annotations"] = Value::Bool(value);
        self
    }

    /// Set `axes` using the chart spec's vocabulary.
    pub fn axes(mut self, value: Map<String, Value>) -> Self {
        self.spec["axes"] = Value::Object(value);
        self
    }

    /// Set `binning` using the chart spec's vocabulary.
    pub fn binning(mut self, value: Map<String, Value>) -> Self {
        self.spec["binning"] = Value::Object(value);
        self
    }

    /// Set `edges` using the chart spec's vocabulary.
    pub fn edges(mut self, value: Vec<Value>) -> Self {
        self.spec["edges"] = Value::Array(value);
        self
    }

    /// Set `groups` using the chart spec's vocabulary.
    pub fn groups(mut self, value: Vec<Value>) -> Self {
        self.spec["groups"] = Value::Array(value);
        self
    }

    /// Set `highlight` using the chart spec's vocabulary.
    pub fn highlight_options(mut self, value: Map<String, Value>) -> Self {
        self.spec["highlight"] = Value::Object(value);
        self
    }

    /// Set `nodes` using the chart spec's vocabulary.
    pub fn nodes(mut self, value: Vec<Value>) -> Self {
        self.spec["nodes"] = Value::Array(value);
        self
    }

    /// Set `stack` using the chart spec's vocabulary.
    pub fn stack(mut self, value: bool) -> Self {
        self.spec["stack"] = Value::Bool(value);
        self
    }

    /// Set `style` using the chart spec's vocabulary.
    pub fn style(mut self, value: Map<String, Value>) -> Self {
        self.spec["style"] = Value::Object(value);
        self
    }
}
