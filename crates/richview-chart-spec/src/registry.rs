//! The chart slice of the RichView registry.

/// What a field holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    /// Plain text.
    Text,
    /// Inline Markdown text.
    Markdown,
    /// A finite number.
    Number,
    /// A whole number.
    Integer,
    /// Significant digits, not decimal places: a whole number from 2 to 6 (TYP-23, FEA-CH-37).
    Digits,
    /// Decimal places in a table column, from 0 to 6 (TYP-104).
    Decimals,
    Bool,
    /// One of the listed words.
    OneOf(&'static [&'static str]),
    /// A list whose items have the given type.
    List(&'static Ty),
    /// A mapping whose own fields are listed separately under this path.
    Map,
    /// A data source: `inline` rows, a `csv` or `json` file, or a named source.
    Data,
    /// The name of a column in the block's data.
    Column,
    /// A colour in the style colour grammar.
    Color,
    /// A report-folder file path.
    File,
    /// An `http` or `https` address.
    Url,
    /// A date, `YYYY-MM-DD`.
    Date,
    /// A string, a number or a boolean; `encoding.highlight` values match rows by any of them.
    Scalar,
    /// A number or a string; a `big` block's `value` is either.
    NumberOrText,
    /// A positive number, or a `W:H` string such as `16:9`.
    Ratio,
    /// The name of a chart type in `CHART_TYPES`.
    ChartType,
    /// Any value; the field's own validator checks its shape.
    Any,
    /// A value of either type: a bare string for a list, a string for a mapping.
    Either(&'static Ty, &'static Ty),
}

/// One field of a tag or of the frontmatter.
#[derive(Debug, Clone, Copy)]
pub struct Field {
    /// The field's path below its tag, such as `encoding.y`.
    pub path: &'static str,
    pub ty: Ty,
    /// For a nested path, required whenever its parent is given.
    pub required: bool,
    /// The value an omitted field takes, as the author would write it.
    pub default: Option<&'static str>,
    /// One sentence saying what the field does.
    pub summary: &'static str,
}

/// A rich fence tag, such as `chart`.
#[derive(Debug, Clone, Copy)]
pub struct Tag {
    pub name: &'static str,
    pub summary: &'static str,
    pub fields: &'static [Field],
}

/// A chart type and the encoding channels it reads.
#[derive(Debug, Clone, Copy)]
pub struct ChartType {
    pub name: &'static str,
    pub summary: &'static str,
    /// Channels under `encoding`, required ones first.
    pub encodings: &'static [&'static str],
    pub required: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Error,
    Warning,
    Info,
}

impl Level {
    pub fn as_str(self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Info => "info",
        }
    }
}

/// A diagnostic code (TYP-55): its level never changes, and renaming or removing one is a
/// format change.
#[derive(Debug, Clone, Copy)]
pub struct Code {
    pub code: &'static str,
    pub level: Level,
    /// What the diagnostic means, in one sentence.
    pub meaning: &'static str,
    /// Whether it carries a source line.
    pub line: bool,
}

/// One `Field`: path, type, required, default, summary.
macro_rules! field {
    ($path:expr, $ty:expr, $required:expr, $default:expr, $summary:expr) => {
        Field {
            path: $path,
            ty: $ty,
            required: $required,
            default: $default,
            summary: $summary,
        }
    };
}

/// One `Code`: code, level, meaning, whether it carries a line.
macro_rules! code {
    ($code:expr, $level:ident, $meaning:expr, $line:expr) => {
        Code {
            code: $code,
            level: Level::$level,
            meaning: $meaning,
            line: $line,
        }
    };
}

const NO: Option<&str> = None;

/// The one value-format vocabulary of table columns, metrics and chart axes (TYP-23); `year`
/// prints a whole number without grouping, so a year never reads `2,024` (FEA-CH-21).
pub const FORMATS: &[&str] = &["number", "number_compact", "percent", "year"];
/// The built-in styles, the values of `styles` and `style.palette` (STY-05).
pub const BUILTIN_STYLES: &[&str] = &{
    let menu = crate::theme::BASE_PRESETS;
    [menu[1], menu[3], menu[4], menu[2], menu[0]]
};

const AXIS_LOCALES: &[&str] = &["en-US", "en-GB", "cs-CZ", "de-DE", "ja-JP"];

pub const CHART: Tag = Tag {
    name: "chart",
    summary: "A chart drawn from block-local data.",
    fields: &[
        field!("type", Ty::ChartType, true, NO, "The chart type."),
        field!(
            "title",
            Ty::Text,
            true,
            NO,
            "The title that states the claim; it is the caption heading and the chart's accessible name."
        ),
        field!("subtitle", Ty::Text, false, NO, "A line under the title."),
        field!(
            "stack",
            Ty::Bool,
            false,
            Some("false"),
            "Stacks the series of a bar or area chart; needs `encoding.color`."
        ),
        field!(
            "wide",
            Ty::Bool,
            false,
            Some("false"),
            "Draws the chart at the full report width."
        ),
        field!(
            "auto_annotations",
            Ty::Bool,
            false,
            Some("true"),
            "Prints the values and point names a chart adds by itself, such as bar and line values, heatmap cell values, pie shares and a scatter's point names; `false` prints none of them and leaves the authored `annotations`, the `highlight` names and the series and category names."
        ),
        field!(
            "digits",
            Ty::Digits,
            false,
            NO,
            "Significant digits of the chart's printed numbers, not decimal places. Omit to use the default."
        ),
        field!(
            "readout_digits",
            Ty::Digits,
            false,
            NO,
            "Significant digits of the hover readout, not decimal places; never fewer than `digits`. Omit to use the chart precision."
        ),
        field!(
            "highlight",
            Ty::Map,
            false,
            NO,
            "Makes some series, categories or points the subject of a chart: they keep their colours, names and values, and with `mute` the rest draw in the style's quiet ink without the values the chart adds by itself; a muted line or area keeps a quiet name where room is left."
        ),
        field!(
            "highlight.by",
            Ty::Column,
            true,
            NO,
            "The column whose values `include` matches."
        ),
        field!(
            "highlight.include",
            Ty::List(&Ty::Scalar),
            true,
            NO,
            "The values to label; at least one."
        ),
        field!(
            "highlight.priority",
            Ty::List(&Ty::Scalar),
            false,
            NO,
            "Values that win a label slot first."
        ),
        field!(
            "highlight.mute",
            Ty::Bool,
            false,
            Some("true; false on scatter"),
            "Whether the marks `include` does not match recede into the quiet ink: on a line or area chart the series without a matching row, on a bar or lollipop chart the bars whose row does not match, on a scatter the points. `false` keeps every mark's colour and only names the highlighted."
        ),
        field!(
            "data",
            Ty::Data,
            true,
            NO,
            "The chart's data; exactly one local source is allowed."
        ),
        field!(
            "data.inline",
            Ty::List(&Ty::Map),
            false,
            NO,
            "Rows written in the block, each a mapping of column to value."
        ),
        field!(
            "data.csv",
            Ty::File,
            false,
            NO,
            "A CSV file inside the report folder."
        ),
        field!(
            "data.json",
            Ty::File,
            false,
            NO,
            "A JSON file of row mappings inside the report folder."
        ),
        field!(
            "data.parquet",
            Ty::File,
            false,
            NO,
            "A Parquet file inside the report folder; the native host reads only the columns the report uses."
        ),
        field!(
            "data.url",
            Ty::Url,
            false,
            NO,
            "An https data source; current native and browser hosts do not load this field."
        ),
        field!(
            "data.sql",
            Ty::Map,
            false,
            NO,
            "A SQL query run through a named connector on a host that has a registry."
        ),
        field!(
            "data.sql.connector",
            Ty::Text,
            true,
            NO,
            "The name of the connector that runs the query."
        ),
        field!(
            "data.sql.query",
            Ty::File,
            false,
            NO,
            "A report-relative file holding the SQL; set this or inline, not both."
        ),
        field!(
            "data.sql.inline",
            Ty::Text,
            false,
            NO,
            "The SQL text itself; set this or query, not both."
        ),
        field!(
            "data.metricflow",
            Ty::Map,
            false,
            NO,
            "A MetricFlow query run through a named connector."
        ),
        field!(
            "data.metricflow.connector",
            Ty::Text,
            true,
            NO,
            "The name of the connector that runs the query."
        ),
        field!(
            "data.metricflow.metrics",
            Ty::List(&Ty::Text),
            true,
            NO,
            "The metric names to query; at least one."
        ),
        field!(
            "data.cache",
            Ty::Map,
            false,
            NO,
            "A reference to a cached connector result."
        ),
        field!(
            "data.cache.key",
            Ty::Text,
            true,
            NO,
            "The key of the cached result."
        ),
        field!(
            "data.sql.params",
            Ty::Map,
            false,
            NO,
            "Named values passed to the query."
        ),
        field!(
            "data.sql.cache",
            Ty::Map,
            false,
            NO,
            "How long the query's result is reused."
        ),
        field!(
            "data.sql.cache.key",
            Ty::Text,
            false,
            NO,
            "The key of the cached result."
        ),
        field!(
            "data.sql.cache.ttl",
            Ty::Text,
            false,
            NO,
            "How long the result stays fresh, such as 1h."
        ),
        field!(
            "data.sql.cache.freshness",
            Ty::Text,
            false,
            NO,
            "A freshness rule for the result."
        ),
        field!(
            "data.sql.cache.refresh",
            Ty::Bool,
            false,
            NO,
            "Whether every run refreshes the result."
        ),
        field!(
            "data.metricflow.group_by",
            Ty::List(&Ty::Text),
            false,
            NO,
            "The dimensions to group by."
        ),
        field!(
            "data.metricflow.where",
            Ty::List(&Ty::Text),
            false,
            NO,
            "Filters on the query."
        ),
        field!(
            "data.metricflow.order_by",
            Ty::List(&Ty::Text),
            false,
            NO,
            "The order of the rows."
        ),
        field!(
            "data.metricflow.limit",
            Ty::Integer,
            false,
            NO,
            "The most rows returned."
        ),
        field!(
            "data.metricflow.cache",
            Ty::Map,
            false,
            NO,
            "How long the query's result is reused."
        ),
        field!(
            "data.metricflow.cache.key",
            Ty::Text,
            false,
            NO,
            "The key of the cached result."
        ),
        field!(
            "data.metricflow.cache.ttl",
            Ty::Text,
            false,
            NO,
            "How long the result stays fresh, such as 15m."
        ),
        field!(
            "data.metricflow.cache.freshness",
            Ty::Text,
            false,
            NO,
            "A freshness rule for the result."
        ),
        field!(
            "data.metricflow.cache.refresh",
            Ty::Bool,
            false,
            NO,
            "Whether every run refreshes the result."
        ),
        field!(
            "data.cache.ttl",
            Ty::Text,
            false,
            NO,
            "How long the result stays fresh."
        ),
        field!(
            "encoding",
            Ty::Map,
            true,
            NO,
            "Maps data columns to chart channels."
        ),
        field!(
            "encoding.x",
            Ty::Column,
            false,
            NO,
            "The column on the x axis or the categories."
        ),
        field!(
            "encoding.y",
            Ty::Column,
            false,
            NO,
            "The column that gives the values."
        ),
        field!(
            "encoding.lower",
            Ty::Column,
            false,
            NO,
            "The column with each interval's lower bound; interval charts only."
        ),
        field!(
            "encoding.upper",
            Ty::Column,
            false,
            NO,
            "The column with each interval's upper bound; interval charts only."
        ),
        field!(
            "encoding.color",
            Ty::Column,
            false,
            NO,
            "The column whose distinct values become series."
        ),
        field!(
            "encoding.size",
            Ty::Column,
            false,
            NO,
            "The column that sizes bubbles on a scatter chart, or gives the length and colour of the arrows of a vector chart."
        ),
        field!(
            "encoding.label",
            Ty::Column,
            false,
            NO,
            "The column whose values label scatter points."
        ),
        field!(
            "encoding.facet",
            Ty::Column,
            false,
            NO,
            "The column whose distinct values split the chart into panels."
        ),
        field!(
            "encoding.target",
            Ty::Column,
            false,
            NO,
            "Bullet: the column that gives each target. Sankey, chord, network and flow: the column with the node each link ends at."
        ),
        field!(
            "encoding.dimensions",
            Ty::List(&Ty::Column),
            false,
            NO,
            "Alluvial: the columns of categories, in order from left to right. Parallel coordinates and scatterplot matrix: the numeric columns drawn as axes. At least two."
        ),
        field!(
            "encoding.source",
            Ty::Column,
            false,
            NO,
            "Sankey, chord, network and flow: the column with the node each link starts at."
        ),
        field!(
            "encoding.open",
            Ty::Column,
            false,
            NO,
            "Candlestick and OHLC: the opening value."
        ),
        field!(
            "encoding.high",
            Ty::Column,
            false,
            NO,
            "Candlestick and OHLC: the highest value."
        ),
        field!(
            "encoding.low",
            Ty::Column,
            false,
            NO,
            "Candlestick and OHLC: the lowest value."
        ),
        field!(
            "encoding.close",
            Ty::Column,
            false,
            NO,
            "Candlestick and OHLC: the closing value."
        ),
        field!(
            "encoding.region",
            Ty::Column,
            false,
            NO,
            "Map only: the column naming each region."
        ),
        field!(
            "encoding.line",
            Ty::Column,
            false,
            NO,
            "Combo only: the column drawn as a line on the second axis."
        ),
        field!(
            "encoding.start",
            Ty::Column,
            false,
            NO,
            "Gantt only: the column holding each task's start, as a date or a number."
        ),
        field!(
            "encoding.end",
            Ty::Column,
            false,
            NO,
            "Gantt only: the column holding each task's end, as a date or a number of the same kind as the start."
        ),
        field!(
            "encoding.rows",
            Ty::Column,
            false,
            NO,
            "Pivot only: the column whose values head the rows of the matrix."
        ),
        field!(
            "encoding.columns",
            Ty::Column,
            false,
            NO,
            "Pivot only: the column whose values head the columns of the matrix."
        ),
        field!(
            "encoding.values",
            Ty::Column,
            false,
            NO,
            "Pivot only: the numeric column summed into each cell."
        ),
        field!(
            "encoding.detail",
            Ty::List(&Ty::Column),
            false,
            NO,
            "Extra columns shown in readouts, Table views and downloads."
        ),
        field!(
            "encoding.measure",
            Ty::Column,
            false,
            NO,
            "The column that marks each waterfall row as `delta` (a step), `start` or `total`."
        ),
        field!(
            "encoding.z",
            Ty::Column,
            false,
            NO,
            "Contour, surface and 3-D scatter: the numeric column drawn as iso-lines or as the third coordinate."
        ),
        field!(
            "encoding.sets",
            Ty::Column,
            false,
            NO,
            "Venn only: the column naming the sets of each row, joined by `&` or a comma, such as `A&B`."
        ),
        field!(
            "encoding.angle",
            Ty::Column,
            false,
            NO,
            "Vector only: the column holding each arrow's direction in degrees, counter-clockwise from east."
        ),
        field!(
            "encoding.lane",
            Ty::Column,
            false,
            NO,
            "Flow only: the column naming the lane, drawn as a band, that each step sits in."
        ),
        field!(
            "encoding.parent",
            Ty::Column,
            false,
            NO,
            "The column that names each row's parent tile in a treemap."
        ),
        field!(
            "controls",
            Ty::List(&Ty::Map),
            false,
            NO,
            "Reader controls drawn above the chart, in author order."
        ),
        field!(
            "controls[n].kind",
            Ty::OneOf(&["playback", "filter", "metric", "variant"]),
            true,
            NO,
            "What the control changes."
        ),
        field!(
            "controls[n].id",
            Ty::Text,
            false,
            NO,
            "The control's name, unique in the chart."
        ),
        field!(
            "controls[n].field",
            Ty::Column,
            false,
            NO,
            "The data column a playback or filter control steps through."
        ),
        field!(
            "controls[n].label",
            Ty::Text,
            false,
            NO,
            "The control's caption."
        ),
        field!(
            "controls[n].options",
            Ty::Any,
            false,
            NO,
            "The choices: values, or mappings with value, label and the field, axis or chart each applies."
        ),
        field!(
            "controls[n].initial",
            Ty::Scalar,
            false,
            NO,
            "The choice shown first."
        ),
        field!(
            "controls[n].all",
            Ty::Text,
            false,
            NO,
            "The label of a filter's choice that shows every row."
        ),
        field!(
            "controls[n].speed",
            Ty::Number,
            false,
            Some("800"),
            "Milliseconds per frame of a playback control."
        ),
        field!(
            "controls[n].loop",
            Ty::Bool,
            false,
            NO,
            "Accepted for older reports. Playback always stops on the last frame."
        ),
        field!(
            "controls[n].as",
            Ty::OneOf(&["buttons", "dropdown"]),
            false,
            NO,
            "How the choices are drawn."
        ),
        field!(
            "binning",
            Ty::Map,
            false,
            NO,
            "Histogram bin options; other chart types refuse it."
        ),
        field!(
            "binning.count",
            Ty::Integer,
            false,
            Some("Sturges' rule"),
            "The number of equal-width bins, 1 to 256."
        ),
        field!(
            "binning.edges",
            Ty::List(&Ty::Number),
            false,
            NO,
            "Explicit bin edges, 2 to 257 increasing values; not combined with count or extent."
        ),
        field!(
            "binning.extent",
            Ty::List(&Ty::Number),
            false,
            NO,
            "The lower and upper bound of the bins, two increasing values."
        ),
        field!(
            "binning.measure",
            Ty::OneOf(&["count", "proportion", "density"]),
            false,
            Some("count"),
            "What bin heights show."
        ),
        field!("axes", Ty::Map, false, NO, "Axis options."),
        field!("axes.x", Ty::Map, false, NO, "Options of the x axis."),
        field!("axes.x.label", Ty::Text, false, NO, "The x axis title."),
        field!(
            "axes.x.format",
            Ty::OneOf(FORMATS),
            false,
            NO,
            "The number format of x values."
        ),
        field!(
            "axes.x.unit",
            Ty::Text,
            false,
            NO,
            "A unit printed with x values, by the unit rule."
        ),
        field!(
            "axes.x.digits",
            Ty::Digits,
            false,
            NO,
            "Significant digits of x values on this axis, from 2 to 6."
        ),
        field!(
            "axes.x.locale",
            Ty::OneOf(AXIS_LOCALES),
            false,
            NO,
            "The locale of x values and calendar labels; the report's lang otherwise."
        ),
        field!("axes.y", Ty::Map, false, NO, "Options of the value axis."),
        field!("axes.y.label", Ty::Text, false, NO, "The value axis title."),
        field!(
            "axes.y.format",
            Ty::OneOf(FORMATS),
            false,
            NO,
            "The number format of values."
        ),
        field!(
            "axes.y.unit",
            Ty::Text,
            false,
            NO,
            "A unit printed with values, by the unit rule."
        ),
        field!(
            "axes.y.digits",
            Ty::Digits,
            false,
            NO,
            "Significant digits of values on this axis, from 2 to 6."
        ),
        field!(
            "axes.y.min",
            Ty::Number,
            false,
            NO,
            "The lowest value the axis shows; below axes.y.max."
        ),
        field!(
            "axes.y.max",
            Ty::Number,
            false,
            NO,
            "The highest value the axis shows."
        ),
        field!(
            "axes.y2",
            Ty::Map,
            false,
            NO,
            "Combo charts: options of the second value axis, at the right."
        ),
        field!(
            "axes.y2.label",
            Ty::Text,
            false,
            NO,
            "The second axis title."
        ),
        field!(
            "axes.y2.format",
            Ty::OneOf(FORMATS),
            false,
            NO,
            "The number format of the second axis."
        ),
        field!(
            "axes.y2.unit",
            Ty::Text,
            false,
            NO,
            "A unit printed with the second axis's values."
        ),
        field!(
            "axes.y2.digits",
            Ty::Integer,
            false,
            NO,
            "Significant digits of values on the second axis."
        ),
        field!(
            "axes.y2.min",
            Ty::Number,
            false,
            NO,
            "The lowest value the second axis shows."
        ),
        field!(
            "axes.y2.max",
            Ty::Number,
            false,
            NO,
            "The highest value the second axis shows."
        ),
        field!(
            "axes.color",
            Ty::Map,
            false,
            NO,
            "Options of the colour scale or key."
        ),
        field!(
            "axes.color.label",
            Ty::Text,
            false,
            NO,
            "The colour key title."
        ),
        field!(
            "axes.color.format",
            Ty::OneOf(FORMATS),
            false,
            NO,
            "The number format of colour values."
        ),
        field!(
            "axes.color.unit",
            Ty::Text,
            false,
            NO,
            "A unit printed with colour values, by the unit rule."
        ),
        field!(
            "axes.color.digits",
            Ty::Digits,
            false,
            NO,
            "Significant digits of colour values on this axis, from 2 to 6."
        ),
        field!(
            "annotations",
            Ty::List(&Ty::Map),
            false,
            NO,
            "Marks added on top of the data."
        ),
        field!(
            "annotations[n].kind",
            Ty::OneOf(&["point", "range", "line", "band", "text"]),
            true,
            NO,
            "What the annotation draws."
        ),
        field!(
            "annotations[n].at",
            Ty::Map,
            false,
            NO,
            "The coordinate of a point, line or text annotation; required for those kinds."
        ),
        field!(
            "annotations[n].from",
            Ty::Map,
            false,
            NO,
            "The start coordinate of a range or band; required for those kinds."
        ),
        field!(
            "annotations[n].to",
            Ty::Map,
            false,
            NO,
            "The end coordinate of a range or band; required for those kinds."
        ),
        field!(
            "annotations[n].text",
            Ty::Text,
            false,
            NO,
            "The annotation's text; required for point and text annotations."
        ),
        field!(
            "annotations[n].rotate",
            Ty::Number,
            false,
            NO,
            "The rotation of a text annotation."
        ),
        field!(
            "direction",
            Ty::OneOf(&["down", "right"]),
            false,
            Some("down"),
            "Flow only: whether the flow runs down the page or across it; across turns down where it does not fit."
        ),
        field!(
            "nodes",
            Ty::List(&Ty::Map),
            false,
            NO,
            "Flow only: the cards, in reading order; with nodes the chart takes no `data` or `encoding`."
        ),
        field!(
            "nodes[n].title",
            Ty::Text,
            true,
            NO,
            "The card's title: a verb and an object for a step, a short question for a decision."
        ),
        field!(
            "nodes[n].id",
            Ty::Text,
            false,
            NO,
            "The name edges and groups use for the card; the title in lower case with hyphens when omitted."
        ),
        field!(
            "nodes[n].lines",
            Ty::Either(&Ty::Text, &Ty::List(&Ty::Text)),
            false,
            NO,
            "The two or three facts under the title, one per line."
        ),
        field!(
            "nodes[n].kind",
            Ty::OneOf(&["step", "decision", "start", "end", "store", "object"]),
            false,
            Some("step"),
            "What the card stands for, which sets its outline: a rounded card, a diamond, a pill for a start or an end, a cylinder for stored data, a sheet with a folded corner for a thing made."
        ),
        field!(
            "nodes[n].tone",
            Ty::OneOf(&["alert", "muted"]),
            false,
            NO,
            "`alert` for what needs the reader's eye, such as a failure; `muted` for what sits outside the subject."
        ),
        field!(
            "edges",
            Ty::List(&Ty::Either(&Ty::Text, &Ty::Map)),
            false,
            NO,
            "Flow only: one line each, `from -> to`, dashed `from ..> to`, with `: label` to name it; ends are ids or titles."
        ),
        field!(
            "edges[n].edge",
            Ty::Text,
            true,
            NO,
            "The edge as `from -> to: label`, when it also takes a tone."
        ),
        field!(
            "edges[n].tone",
            Ty::OneOf(&["alert", "muted"]),
            false,
            NO,
            "`alert` marks the path the reader should follow, such as a failure."
        ),
        field!(
            "groups",
            Ty::List(&Ty::Map),
            false,
            NO,
            "Flow only: cards that belong together, drawn in one box with its label in the border."
        ),
        field!(
            "groups[n].label",
            Ty::Text,
            true,
            NO,
            "What the group is, set into its top border."
        ),
        field!(
            "groups[n].nodes",
            Ty::List(&Ty::Text),
            true,
            NO,
            "The ids or titles of the group's cards; a card sits in one group."
        ),
        field!(
            "groups[n].tone",
            Ty::OneOf(&["alert", "muted"]),
            false,
            NO,
            "The tone of every card in the group."
        ),
        field!("style", Ty::Map, false, NO, "Chart styling."),
        field!(
            "style.palette",
            Ty::OneOf(BUILTIN_STYLES),
            false,
            NO,
            "The colour palette of the marks."
        ),
        field!(
            "style.ratio",
            Ty::Ratio,
            false,
            NO,
            "The width to height ratio of the chart."
        ),
        field!(
            "style.orientation",
            Ty::OneOf(&["auto", "vertical", "horizontal"]),
            false,
            NO,
            "Whether bars and boxes stand or lie."
        ),
        field!(
            "style.curve",
            Ty::OneOf(&["linear", "monotone", "step", "step_before", "step_after"]),
            false,
            NO,
            "How line and area marks connect points; the default is `monotone`."
        ),
        field!(
            "style.curvature",
            Ty::Number,
            false,
            NO,
            "How strongly curves bend, from 0 to 1."
        ),
        field!(
            "style.points",
            Ty::OneOf(&["all", "m4", "band"]),
            false,
            NO,
            "Explicit `all` draws every observation without a ceiling; `m4` keeps per-pixel extrema and `band` dense means/ranges for line and area. When omitted, measured ceilings trigger disclosed representatives. Scatter accepts explicit `all` only."
        ),
        field!(
            "style.facet_scale",
            Ty::OneOf(&["shared", "free"]),
            false,
            NO,
            "Whether facet panels share one value scale (`shared`, the default) or each draws its own (`free`)."
        ),
        field!(
            "style.gaps",
            Ty::OneOf(&["break", "bridge"]),
            false,
            NO,
            "Combo charts: whether a missing line value breaks the line (the default) or is bridged."
        ),
        field!(
            "style.ranges",
            Ty::List(&Ty::Number),
            false,
            NO,
            "Bullet charts: up to three ascending thresholds that shade the bands between them."
        ),
        field!(
            "style.bands",
            Ty::List(&Ty::Map),
            false,
            NO,
            "Gauge charts: a list of `{to, label, color}`, each band running from the end of the one before."
        ),
        field!(
            "style.min",
            Ty::Number,
            false,
            NO,
            "Gauge charts: the value at the start of the arc; `axes.y.min` also sets it."
        ),
        field!(
            "style.max",
            Ty::Number,
            false,
            NO,
            "Gauge charts: the value at the end of the arc."
        ),
        field!(
            "style.cells",
            Ty::Number,
            false,
            NO,
            "Waffle charts: 25, 50 or 100 cells; other numbers draw 100 with a warning."
        ),
        field!(
            "style.inner",
            Ty::Number,
            false,
            NO,
            "Pie charts: the share of the radius left open for a ring, from 0 to 0.9."
        ),
        field!(
            "style.azimuth",
            Ty::Number,
            false,
            NO,
            "Surface, 3-D scatter and 3-D bar: the degrees the view turns round the vertical axis; the default is 35."
        ),
        field!(
            "style.elevation",
            Ty::Number,
            false,
            NO,
            "Surface, 3-D scatter and 3-D bar: the degrees the view looks down from, from 5 to 85; the default is 28."
        ),
        field!(
            "style.shade",
            Ty::Bool,
            false,
            NO,
            "Pivot only: tint each cell along the style's ramp by its value."
        ),
        field!(
            "style.bandwidth",
            Ty::Number,
            false,
            NO,
            "The kernel bandwidth of a density chart, in the units of x; Silverman's rule when absent."
        ),
    ],
};
pub const CHART_TYPES: &[ChartType] = &[
    ChartType {
        name: "line",
        summary: "Values over a time axis, one line per series.",
        encodings: &["x", "y", "color", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "bar",
        summary: "Values per category, one bar per series.",
        encodings: &["y", "x", "color", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "scatter",
        summary: "Points on two numeric axes, optionally sized and labelled.",
        encodings: &["x", "y", "color", "size", "label", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "area",
        summary: "Values over a time axis, filled to the baseline.",
        encodings: &["x", "y", "color", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "pie",
        summary: "Shares of a total by category.",
        encodings: &["y", "x", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "heatmap",
        summary: "A grid of cells coloured by a numeric value.",
        encodings: &["color", "x", "y", "facet", "detail"],
        required: &["x", "y", "color"],
    },
    ChartType {
        name: "histogram",
        summary: "Counts of one numeric field in bins.",
        encodings: &["x", "color", "facet", "detail"],
        required: &["x"],
    },
    ChartType {
        name: "boxplot",
        summary: "The distribution of a numeric field per category.",
        encodings: &["y", "x", "color", "facet", "detail"],
        required: &["y"],
    },
    ChartType {
        name: "interval",
        summary: "Authored lower and upper bounds per category, with an optional estimate.",
        encodings: &["x", "lower", "upper", "y", "color", "facet", "detail"],
        required: &["x", "lower", "upper"],
    },
    ChartType {
        name: "waterfall",
        summary: "Signed steps from a start to a total, each step drawn from the running level.",
        encodings: &["x", "y", "measure", "color", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "treemap",
        summary: "A hierarchy of named parts whose tile areas are their values.",
        encodings: &["label", "parent", "y", "color", "facet", "detail"],
        required: &["label", "y"],
    },
    ChartType {
        name: "funnel",
        summary: "Stages from first to last as centred bands as wide as their values.",
        encodings: &["x", "y", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "dumbbell",
        summary: "A line per category between two values, with a hollow start and a filled end.",
        encodings: &["x", "lower", "upper", "color", "facet", "detail"],
        required: &["x", "lower", "upper"],
    },
    ChartType {
        name: "band",
        summary: "A filled range between a lower and an upper value over x, with an optional line for a central value.",
        encodings: &["x", "lower", "upper", "y", "color", "facet", "detail"],
        required: &["x", "lower", "upper"],
    },
    ChartType {
        name: "bullet",
        summary: "A value bar against a target, with optional shaded ranges, per category.",
        encodings: &["x", "y", "target", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "candlestick",
        summary: "Open, high, low and close per period, drawn as a body with wicks.",
        encodings: &["x", "open", "high", "low", "close", "facet", "detail"],
        required: &["x", "open", "high", "low", "close"],
    },
    ChartType {
        name: "icicle",
        summary: "A hierarchy as stacked bands by depth; widths are shares of the whole.",
        encodings: &["label", "parent", "y", "color", "facet", "detail"],
        required: &["label", "y"],
    },
    ChartType {
        name: "map",
        summary: "Regions shaded by value.",
        encodings: &["region", "y", "facet", "detail"],
        required: &["region", "y"],
    },
    ChartType {
        name: "ohlc",
        summary: "Open, high, low and close per period, drawn as ticks on a vertical bar.",
        encodings: &["x", "open", "high", "low", "close", "facet", "detail"],
        required: &["x", "open", "high", "low", "close"],
    },
    ChartType {
        name: "radar",
        summary: "Spokes at equal angles with one polygon per group.",
        encodings: &["x", "y", "color", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "sunburst",
        summary: "A hierarchy as rings by depth; angles are shares of the whole.",
        encodings: &["label", "parent", "y", "color", "facet", "detail"],
        required: &["label", "y"],
    },
    ChartType {
        name: "pareto",
        summary: "Bars sorted from the largest down with a running share of the total on a second axis.",
        encodings: &["x", "y", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "tree",
        summary: "A hierarchy as nodes joined by elbow curves, with an optional value per node.",
        encodings: &["label", "parent", "y", "facet", "detail"],
        required: &["label"],
    },
    ChartType {
        name: "combo",
        summary: "Bars for one measure with a line for another on a second axis.",
        encodings: &["x", "y", "line", "facet", "detail"],
        required: &["x", "y", "line"],
    },
    ChartType {
        name: "rose",
        summary: "Bars around a circle, one per category, with radius as the value.",
        encodings: &["x", "y", "color", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "waffle",
        summary: "A grid of squares in which each category fills a share of the whole.",
        encodings: &["x", "y", "color", "facet", "detail"],
        required: &["x", "y"],
    },
    ChartType {
        name: "gauge",
        summary: "One value on an arc, with optional bands that split the scale.",
        encodings: &["y", "x", "facet"],
        required: &["y"],
    },
    ChartType {
        name: "calendar",
        summary: "A square for each day in week columns, coloured by value, one strip per year.",
        encodings: &["x", "y", "facet"],
        required: &["x", "y"],
    },
    ChartType {
        name: "streamgraph",
        summary: "Stacked areas around a moving centre line, one stream per group, thickness as the value.",
        encodings: &["x", "y", "color", "facet"],
        required: &["x", "y"],
    },
    ChartType {
        name: "ribbon",
        summary: "Stacked bars ranked by value in each category, with ribbons joining each group across categories.",
        encodings: &["x", "y", "color", "facet"],
        required: &["x", "y"],
    },
    ChartType {
        name: "sankey",
        summary: "Flows between named nodes as ribbons as wide as their values, in columns by longest path from a source.",
        encodings: &["source", "target", "y", "facet"],
        required: &["source", "target", "y"],
    },
    ChartType {
        name: "alluvial",
        summary: "Rows as paths through several categorical fields, drawn as ribbons between the categories of neighbouring columns.",
        encodings: &["dimensions", "y", "facet"],
        required: &["dimensions"],
    },
    ChartType {
        name: "chord",
        summary: "Nodes as arcs around a circle sized by their flow, with ribbons between them as wide as the flow they carry.",
        encodings: &["source", "target", "y", "facet"],
        required: &["source", "target", "y"],
    },
    ChartType {
        name: "network",
        summary: "Nodes joined by lines in a fixed force layout, with node size by number of links and an optional value that widens each line.",
        encodings: &["source", "target", "y", "facet"],
        required: &["source", "target"],
    },
    ChartType {
        name: "lollipop",
        summary: "A stem from zero with a dot at the value, per category.",
        encodings: &["x", "y", "color", "facet", "detail"],
        required: &["y"],
    },
    ChartType {
        name: "violin",
        summary: "The distribution of a numeric field per category as a mirrored density shape with quartiles and median.",
        encodings: &["x", "y", "color", "facet"],
        required: &["x", "y"],
    },
    ChartType {
        name: "dotplot",
        summary: "Counts of one numeric field in equal-width intervals, one stacked dot for every observation.",
        encodings: &["x", "color", "facet"],
        required: &["x"],
    },
    ChartType {
        name: "bin2d",
        summary: "Counts of observations in a grid of rectangles over two numeric fields, coloured by count.",
        encodings: &["x", "y", "facet"],
        required: &["x", "y"],
    },
    ChartType {
        name: "hexbin",
        summary: "Counts of observations in a tiling of hexagons over two numeric fields, coloured by count.",
        encodings: &["x", "y", "facet"],
        required: &["x", "y"],
    },
    ChartType {
        name: "density",
        summary: "A smooth estimate of how values are spread, one filled curve per group.",
        encodings: &["x", "color", "facet", "detail"],
        required: &["x"],
    },
    ChartType {
        name: "ecdf",
        summary: "A step line of the share of values at or below each value, per group.",
        encodings: &["x", "color", "facet", "detail"],
        required: &["x"],
    },
    ChartType {
        name: "qq",
        summary: "Sample values against normal quantiles, with a quartile reference line.",
        encodings: &["y", "color", "facet", "detail"],
        required: &["y"],
    },
    ChartType {
        name: "strip",
        summary: "Every observation as a point, spread sideways so none hide, per category.",
        encodings: &["x", "y", "color", "facet", "detail"],
        required: &["y"],
    },
    ChartType {
        name: "splom",
        summary: "Every pair of several numeric fields as a small scatterplot in a grid, with the field names on the diagonal.",
        encodings: &["dimensions", "label", "color", "facet"],
        required: &["dimensions"],
    },
    ChartType {
        name: "parallel",
        summary: "A vertical axis for each of several numeric fields, scaled to its own range, with one line per row across them.",
        encodings: &["dimensions", "label", "color", "facet"],
        required: &["dimensions"],
    },
    ChartType {
        name: "gantt",
        summary: "One bar per task from its start to its end on a time axis, tasks in source order.",
        encodings: &["label", "start", "end", "color", "facet"],
        required: &["label", "start", "end"],
    },
    ChartType {
        name: "contour",
        summary: "Iso-lines of a value over the plane at round levels, coloured along the style's ramp, with a key.",
        encodings: &["x", "y", "z", "facet"],
        required: &["x", "y", "z"],
    },
    ChartType {
        name: "packed-bubble",
        summary: "Circles packed together, each as large in area as its value, coloured by group.",
        encodings: &["label", "y", "color", "facet"],
        required: &["label", "y"],
    },
    ChartType {
        name: "wordcloud",
        summary: "Words sized by their values, packed together without overlap.",
        encodings: &["label", "y", "facet"],
        required: &["label", "y"],
    },
    ChartType {
        name: "venn",
        summary: "Two or three overlapping circles whose areas are the sets' sizes and whose overlaps are drawn at their own sizes.",
        encodings: &["sets", "y", "facet"],
        required: &["sets", "y"],
    },
    ChartType {
        name: "vector",
        summary: "An arrow at each position pointing in the direction of its angle, optionally as long and as coloured as its value.",
        encodings: &["x", "y", "angle", "size", "facet"],
        required: &["x", "y", "angle"],
    },
    ChartType {
        name: "flow",
        summary: "Cards in ranks along the flow, written as `nodes` and `edges` or drawn from data, joined by right-angled lines that never cross a card.",
        encodings: &["label", "source", "target", "lane", "y", "facet"],
        required: &["label"],
    },
    ChartType {
        name: "pivot",
        summary: "A matrix of sums with row, column and grand totals, as in a spreadsheet pivot table.",
        encodings: &["rows", "columns", "values"],
        required: &["rows", "columns", "values"],
    },
    ChartType {
        name: "surface",
        summary: "A mesh of z over the x-y plane seen from a set angle, coloured by z.",
        encodings: &["x", "y", "z"],
        required: &["x", "y", "z"],
    },
    ChartType {
        name: "scatter3d",
        summary: "Points in a box seen from a set angle, nearer dots larger, coloured by group and sized by a value.",
        encodings: &["x", "y", "z", "color", "size", "label"],
        required: &["x", "y", "z"],
    },
    ChartType {
        name: "bar3d",
        summary: "Bars as boxes on a grid of two categories, seen from a set angle, with the height as the value.",
        encodings: &["x", "y", "color"],
        required: &["x", "y"],
    },
];

/// The chart type named `name`.
pub fn chart_type(name: &str) -> Option<&'static ChartType> {
    CHART_TYPES.iter().find(|chart| chart.name == name)
}

pub const CHART_CODES: &[Code] = &[
    // Charts.
    code!(
        "chart.invalid",
        Error,
        "A chart block could not be read.",
        true
    ),
    code!("chart.failed", Error, "A chart failed to draw.", true),
    code!(
        "chart.states-unchecked",
        Warning,
        "Only the first reader states of a chart were checked.",
        true
    ),
    code!(
        "chart.aggregation",
        Info,
        "The chart aggregates rows before drawing.",
        true
    ),
    code!(
        "chart.decimation",
        Info,
        "The chart draws representative positions for several observations and reports the kept and total counts.",
        true
    ),
    code!(
        "chart.ambiguous-bar-slot",
        Error,
        "Several numeric rows share a bar category and series.",
        true
    ),
    code!(
        "chart.ambiguous-missing-cell",
        Error,
        "Missing heatmap observations repeat an existing coordinate.",
        true
    ),
    code!(
        "chart.ambiguous-numeric-cell",
        Error,
        "Several numeric rows share a heatmap coordinate.",
        true
    ),
    code!(
        "chart.binning",
        Info,
        "The histogram's bins and measure, with the observations they hold.",
        true
    ),
    code!(
        "chart.boxplot-summary",
        Info,
        "How the box plot was summarised: quartiles, whiskers and outliers.",
        true
    ),
    code!(
        "chart.clipped-interval",
        Warning,
        "Axis bounds clip supplied intervals or estimates.",
        true
    ),
    code!(
        "chart.clipping",
        Warning,
        "A label exceeds the chart's viewport.",
        true
    ),
    code!(
        "chart.collapsed-interval",
        Warning,
        "An interval has equal bounds and collapses to a point.",
        true
    ),
    code!(
        "chart.contrast",
        Warning,
        "Chart text falls below 4.5:1 contrast on the chart surface.",
        true
    ),
    code!(
        "chart.empty-data",
        Error,
        "The chart has no rows to draw.",
        true
    ),
    code!(
        "chart.empty-region",
        Warning,
        "The plot draws nothing.",
        true
    ),
    code!(
        "chart.missing-observations",
        Info,
        "Some rows have no value and are drawn as gaps.",
        true
    ),
    code!(
        "chart.excluded-observations",
        Warning,
        "Some observations were left out of the chart.",
        true
    ),
    code!(
        "chart.histogram",
        Error,
        "The histogram options or data are invalid.",
        true
    ),
    code!(
        "chart.invalid-bubble-size",
        Error,
        "Bubble sizes are negative or not numbers.",
        true
    ),
    code!(
        "chart.invalid-color-values",
        Error,
        "Heatmap colour values are neither numbers nor recognised missing values.",
        true
    ),
    code!(
        "chart.label-collision",
        Warning,
        "Two labels overlap.",
        true
    ),
    code!(
        "chart.label-dropped",
        Info,
        "A label was left out for lack of room.",
        true
    ),
    code!(
        "chart.label-thinned",
        Info,
        "Only some category names are shown.",
        true
    ),
    code!(
        "chart.label-unfit",
        Warning,
        "A label does not fit at this width.",
        true
    ),
    code!(
        "chart.missing-bubble-size",
        Warning,
        "Some observations have no size, so their bubbles are omitted.",
        true
    ),
    code!(
        "chart.missing-color-values",
        Error,
        "The heatmap's colour field has no numeric values.",
        true
    ),
    code!(
        "chart.negative-pie-value",
        Error,
        "A pie slice has a negative value.",
        true
    ),
    code!(
        "chart.non-numeric",
        Error,
        "A value that must be a number is not.",
        true
    ),
    code!(
        "chart.limit-exceeded",
        Error,
        "The chart has more of something than its type takes; nothing is dropped, so it is not drawn.",
        true
    ),
    code!(
        "chart.palette-rule",
        Warning,
        "The palette fails its rule on this chart, so patterns tell series apart.",
        true
    ),
    code!(
        "chart.points-overlap",
        Info,
        "Points overlap because their strips are too narrow to spread them.",
        true
    ),
    code!(
        "chart.series-differentiation",
        Warning,
        "More than eight series reuse colour slots.",
        true
    ),
    code!(
        "chart.source-error",
        Error,
        "A source value cannot be represented.",
        true
    ),
    code!(
        "chart.style-invalid",
        Warning,
        "A chart style setting has a value the type cannot use, so its default applies.",
        true
    ),
    code!(
        "chart.too-few-observations",
        Warning,
        "A group has too few distinct values for the chart to draw it.",
        true
    ),
    code!(
        "chart.unlocated-color-values",
        Error,
        "Heatmap colour values lack x or y coordinates.",
        true
    ),
    code!(
        "chart.unresolved-annotation",
        Warning,
        "An annotation's coordinates do not resolve against the chart.",
        true
    ),
    code!(
        "chart.unresolved-highlight",
        Warning,
        "A highlighted value matches no row.",
        true
    ),
    code!(
        "chart.value-overflow",
        Error,
        "A total exceeds the finite numeric range.",
        true
    ),
];

/// A package chart can draw without a title. Reports still require one.
pub const PACKAGE_TITLE_MISSING: Code = code!(
    "chart.title-missing",
    Info,
    "The standalone chart has no title.",
    false
);
