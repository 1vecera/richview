//! The schema registry (ARC-09, TYP-03): the one definition of RichView's vocabulary. Tags and
//! their fields, frontmatter fields, chart types and diagnostic codes are static data here;
//! validators, `learn`, completion, MCP schemas and the reference tables in the spec read or are
//! generated from it, and never enumerate the vocabulary themselves.
//!
//! The data holds no behaviour: a field's cross-field rules stay with its validator. Paths follow
//! the diagnostic path grammar (`encoding.y`, `data.inline`), relative to the block or to
//! `frontmatter`.

use richview_chart_spec::registry::CHART_CODES;
pub(crate) use richview_chart_spec::registry::{BUILTIN_STYLES, FORMATS};
pub use richview_chart_spec::registry::{CHART_TYPES, ChartType, Code, Field, Level, Tag, Ty};

/// The catalogue entry for `code`.
pub fn code(code: &str) -> Option<&'static Code> {
    CODES.iter().find(|entry| entry.code == code)
}

/// The tag named `name`.
pub fn tag(name: &str) -> Option<&'static Tag> {
    TAGS.iter().find(|tag| tag.name == name)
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

const HEAT_SCALES: &[&str] = &["sequential", "diverging"];
const SIGNS: &[&str] = &["auto", "always"];

/// The scopes a table's heat scale and a mark's contest take, one vocabulary for both.
const TABLE_SCOPES: &[&str] = &["table", "group", "column", "row", "section"];
/// How heat shows in a cell.
const HEAT_STYLES: &[&str] = &["background", "bar", "text"];
/// How a marked value looks.
const MARK_EMPHASIS: &[&str] = &["bold", "italic", "background"];
/// The values a sparkline marks with a dot.
const SPARK_DOTS: &[&str] = &["min", "max", "last"];
/// The icons a table's marks may draw.
pub(crate) const TABLE_ICONS: &[&str] = &[
    "up", "down", "dot", "star", "check", "cross", "flag", "warning",
];

/// The hosts an embed may load by default; they also get the players' sandbox rights (TYP-33).
pub(crate) const EMBED_HOSTS: &[&str] = &[
    "youtube.com",
    "www.youtube.com",
    "youtube-nocookie.com",
    "vimeo.com",
    "player.vimeo.com",
    "gist.github.com",
    "codepen.io",
];

const TREND: &[&str] = &["up", "down", "flat"];
const FIT: &[&str] = &["contain", "cover", "fill"];

/// The fields of `metric`.
const METRIC_FIELDS: &[Field] = &[
    field!(
        "value",
        Ty::NumberOrText,
        true,
        NO,
        "The headline number or text the block shows."
    ),
    field!("label", Ty::Text, false, NO, "The caption under the value."),
    field!("unit", Ty::Text, false, NO, "A unit shown with the value."),
    field!(
        "format",
        Ty::OneOf(FORMATS),
        false,
        NO,
        "The number format of the value."
    ),
    field!(
        "delta",
        Ty::Number,
        false,
        NO,
        "The change since the last period as a fraction, shown beside the value as a signed percentage: 0.12 prints +12.0%."
    ),
    field!(
        "delta_label",
        Ty::Text,
        false,
        NO,
        "The caption of the change."
    ),
    field!(
        "digits",
        Ty::Digits,
        false,
        NO,
        "Significant digits of the value and the change."
    ),
    field!(
        "trend",
        Ty::OneOf(TREND),
        false,
        NO,
        "The delta's colour, `up` for good news and `down` for bad; it defaults to the sign of the delta."
    ),
];

/// How a sketch row draws its cells.
pub(crate) const SKETCH_KINDS: &[&str] = &["box", "token", "shade", "plain"];
/// The signs a sketch row may stand behind; `-` is drawn as a minus sign.
pub(crate) const SKETCH_OPS: &[&str] = &["+", "-", "−", "×", "÷", "=", "→"];
/// The tones of a sketch cell or brace.
pub(crate) const SKETCH_TONES: &[&str] = &["muted", "accent"];

/// The fields of `sketch`.
const SKETCH_FIELDS: &[Field] = &[
    field!(
        "title",
        Ty::Text,
        true,
        NO,
        "The caption above the sketch, also its accessible name."
    ),
    field!(
        "wide",
        Ty::Bool,
        false,
        Some("false"),
        "Whether the sketch may take the report's full width instead of the text measure."
    ),
    field!(
        "rows",
        Ty::List(&Ty::Map),
        true,
        NO,
        "The rows, top to bottom, at most 8; the cells of every row share the same columns."
    ),
    field!(
        "rows[n].id",
        Ty::Text,
        false,
        NO,
        "The row's name, by which braces and lines address it: lowercase letters, digits and hyphens."
    ),
    field!(
        "rows[n].label",
        Ty::Text,
        false,
        NO,
        "The row's name as the reader sees it, left of its cells; `$…$` is set as math."
    ),
    field!(
        "rows[n].kind",
        Ty::OneOf(SKETCH_KINDS),
        false,
        Some("box"),
        "How the cells are drawn: `box` outlined values, `token` filled words, `shade` numbers tinted by their size, `plain` text alone."
    ),
    field!(
        "rows[n].op",
        Ty::OneOf(SKETCH_OPS),
        false,
        NO,
        "A sign between this row and the one above it; `=` also rules the row off as a result."
    ),
    field!(
        "rows[n].cells",
        Ty::List(&Ty::Any),
        true,
        NO,
        "The cells, left to right, at most 12: text or a number as written, `~` for an empty place, or `{text, tone}`."
    ),
    field!(
        "rows[n].cells[n].text",
        Ty::Text,
        false,
        NO,
        "The cell's text; `$…$` is set as math."
    ),
    field!(
        "rows[n].cells[n].tone",
        Ty::OneOf(SKETCH_TONES),
        false,
        NO,
        "`muted` for a place outside the matter at hand, dashed and faint; `accent` to ring the cell the sketch is about."
    ),
    field!(
        "groups",
        Ty::List(&Ty::Map),
        false,
        NO,
        "Labelled braces, each over a run of neighbouring cells of one row."
    ),
    field!(
        "groups[n].id",
        Ty::Text,
        false,
        NO,
        "The brace's name: lowercase letters, digits and hyphens."
    ),
    field!(
        "groups[n].label",
        Ty::Text,
        true,
        NO,
        "The words over the brace; `$…$` is set as math."
    ),
    field!(
        "groups[n].over",
        Ty::Text,
        true,
        NO,
        "The cells the brace spans: `item.1-4`, one cell `item.3`, or a whole row `item`."
    ),
    field!(
        "groups[n].tone",
        Ty::OneOf(SKETCH_TONES),
        false,
        NO,
        "`muted` draws the brace dashed and faint; `accent` draws it in the accent."
    ),
    field!(
        "links",
        Ty::List(&Ty::Any),
        false,
        NO,
        "Lines from a cell to a cell of the row above or below: `value.2 -> out.5`, or `{link, weight}`."
    ),
    field!(
        "links[n].link",
        Ty::Text,
        true,
        NO,
        "The two cells the line joins: `value.2 -> out.5`."
    ),
    field!(
        "links[n].weight",
        Ty::Number,
        false,
        NO,
        "How much the line carries, from 0 to 1, drawn as its thickness."
    ),
];

pub const TAGS: &[Tag] = &[
    richview_chart_spec::registry::CHART,
    Tag {
        name: "table",
        summary: "A table drawn from block-local data.",
        fields: &[
            field!(
                "title",
                Ty::Text,
                false,
                NO,
                "A caption above the table, also its accessible name."
            ),
            field!(
                "data",
                Ty::Data,
                true,
                NO,
                "The table's data; exactly one local source is allowed."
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
                "columns",
                Ty::List(&Ty::Map),
                false,
                NO,
                "The columns to show, in order; all columns when omitted."
            ),
            field!(
                "columns[n].key",
                Ty::Column,
                true,
                NO,
                "The data column this table column shows."
            ),
            field!(
                "columns[n].label",
                Ty::Text,
                false,
                NO,
                "The column heading."
            ),
            field!(
                "columns[n].format",
                Ty::OneOf(FORMATS),
                false,
                NO,
                "The number format of the column's values."
            ),
            field!(
                "columns[n].unit",
                Ty::Text,
                false,
                NO,
                "A unit printed with each value, by the unit rule."
            ),
            field!(
                "columns[n].digits",
                Ty::Digits,
                false,
                NO,
                "Significant digits of the column's numbers, not decimal places."
            ),
            field!(
                "columns[n].decimals",
                Ty::Decimals,
                false,
                NO,
                "Decimal places shown in every numeric cell of this column (0 to 6); a year column ignores it."
            ),
            field!(
                "columns[n].align",
                Ty::OneOf(&["left", "center", "right"]),
                false,
                NO,
                "The alignment of the column's cells."
            ),
            field!(
                "columns[n].heat",
                Ty::Either(&Ty::Bool, &Ty::OneOf(HEAT_SCALES)),
                false,
                Some("false"),
                "Shade a numeric column's cells by value in the style's colours: true or sequential from lowest to highest, diverging around zero."
            ),
            field!(
                "heat_scale",
                Ty::Either(
                    &Ty::OneOf(TABLE_SCOPES),
                    &Ty::List(&Ty::OneOf(TABLE_SCOPES))
                ),
                false,
                Some("column"),
                "The cells that share one heat scale: each column, row, column group or section, or the whole table; a list compares within each of all of them, such as [row, group]."
            ),
            field!(
                "heat_style",
                Ty::OneOf(HEAT_STYLES),
                false,
                Some("background"),
                "How heat shows on every heat column that sets none of its own: a shade behind the number, a data bar behind it whose length runs from zero, or the number's colour."
            ),
            field!(
                "legend",
                Ty::OneOf(&["auto", "full", "none"]),
                false,
                Some("auto"),
                "The line under the table: auto says in a short phrase what a shade means, full adds the ramp, none leaves the line out."
            ),
            field!("sort", Ty::Map, false, NO, "The row order."),
            field!("sort.key", Ty::Column, true, NO, "The column to sort by."),
            field!(
                "sort.dir",
                Ty::OneOf(&["asc", "desc"]),
                false,
                Some("asc"),
                "The sort direction."
            ),
            field!(
                "max_rows",
                Ty::Integer,
                false,
                Some("20"),
                "The most rows shown; a positive whole number."
            ),
            field!(
                "sortable",
                Ty::Bool,
                false,
                Some("true"),
                "Whether a reader can sort the rows by a heading."
            ),
            field!(
                "filter",
                Ty::Either(&Ty::Bool, &Ty::OneOf(&["auto"])),
                false,
                Some("auto"),
                "A box that keeps the rows holding the typed text; auto shows it above 10 rows."
            ),
            field!(
                "total",
                Ty::Either(&Ty::Bool, &Ty::List(&Ty::Column)),
                false,
                Some("false"),
                "A total row: true sums the numeric columns that are not percentages or years, a list of columns sums those."
            ),
            field!(
                "wide",
                Ty::Bool,
                false,
                Some("false"),
                "Whether the table takes the report's full width instead of the text measure."
            ),
            field!(
                "description",
                Ty::Text,
                false,
                NO,
                "One small line under the title that says what the table holds, read with its name."
            ),
            field!(
                "columns[n].group",
                Ty::Text,
                false,
                NO,
                "A label shared by adjacent columns, drawn as one heading over them."
            ),
            field!(
                "columns[n].stub",
                Ty::Bool,
                false,
                Some("false"),
                "A leading column whose repeated values print once for each group of rows."
            ),
            field!(
                "columns[n].sign",
                Ty::OneOf(SIGNS),
                false,
                Some("auto"),
                "`always` puts a + before positive numbers, for gains and differences."
            ),
            field!(
                "columns[n].heat_style",
                Ty::OneOf(HEAT_STYLES),
                false,
                NO,
                "How this column's heat shows: a shade behind the number, a data bar behind it whose length runs from zero, or the number's colour."
            ),
            field!(
                "columns[n].spark",
                Ty::Map,
                false,
                NO,
                "Draw each row's values from other columns as a small chart in this column, which needs no data of its own."
            ),
            field!(
                "columns[n].spark.from",
                Ty::List(&Ty::Column),
                true,
                NO,
                "The data columns whose values it draws, in order."
            ),
            field!(
                "columns[n].spark.type",
                Ty::OneOf(&["line", "bar"]),
                false,
                Some("line"),
                "A line through the values or a bar for each."
            ),
            field!(
                "columns[n].spark.dots",
                Ty::List(&Ty::OneOf(SPARK_DOTS)),
                false,
                Some("[last]"),
                "The values that get a dot: the lowest, the highest and the last."
            ),
            field!(
                "columns[n].arrows",
                Ty::Either(&Ty::Bool, &Ty::OneOf(&["inverse"])),
                false,
                Some("false"),
                "An arrow before each number by its sign: true when up is good, inverse when down is."
            ),
            field!(
                "heat",
                Ty::Either(&Ty::Bool, &Ty::OneOf(HEAT_SCALES)),
                false,
                Some("false"),
                "Heat on every numeric value column that sets none of its own, as `columns[n].heat` reads."
            ),
            field!(
                "sections",
                Ty::Column,
                false,
                NO,
                "A column whose values become bands across the table, its rows gathered under each in the order the values first appear."
            ),
            field!(
                "sort.sections",
                Ty::OneOf(&["keep", "flatten"]),
                false,
                Some("keep"),
                "Whether a sort runs within each section and row group or across them all."
            ),
            field!(
                "rows",
                Ty::List(&Ty::Map),
                false,
                NO,
                "Number formats for the rows a rule matches; a matching rule takes the place of the column's format."
            ),
            field!(
                "rows[n].match",
                Ty::Map,
                true,
                NO,
                "The rows the rule formats: each column named to one value or a list of values."
            ),
            field!(
                "rows[n].format",
                Ty::OneOf(FORMATS),
                false,
                NO,
                "The number format of the matched rows' values."
            ),
            field!(
                "rows[n].unit",
                Ty::Text,
                false,
                NO,
                "A unit printed with each value of the matched rows."
            ),
            field!(
                "rows[n].digits",
                Ty::Digits,
                false,
                NO,
                "Significant digits of the matched rows' numbers."
            ),
            field!(
                "rows[n].decimals",
                Ty::Decimals,
                false,
                NO,
                "Decimal places in every numeric cell of the matched rows (0 to 6)."
            ),
            field!(
                "rows[n].sign",
                Ty::OneOf(SIGNS),
                false,
                Some("auto"),
                "`always` puts a + before the matched rows' positive numbers."
            ),
            field!(
                "rows[n].arrows",
                Ty::Either(&Ty::Bool, &Ty::OneOf(&["inverse"])),
                false,
                Some("false"),
                "An arrow before each of the matched rows' numbers by its sign."
            ),
            field!(
                "mark",
                Ty::List(&Ty::Map),
                false,
                NO,
                "Cells to emphasise: the best in a row or column, or the cells of matched rows, each rule with its label in the legend."
            ),
            field!(
                "mark[n].best",
                Ty::OneOf(&["max", "min"]),
                false,
                NO,
                "Mark the highest or lowest shown value; ties are all marked."
            ),
            field!(
                "mark[n].scale",
                Ty::Either(
                    &Ty::OneOf(TABLE_SCOPES),
                    &Ty::List(&Ty::OneOf(TABLE_SCOPES))
                ),
                false,
                Some("row"),
                "The cells `best` compares, in the scopes heat_scale takes: each row, column, column group or section, the whole table, or a list of them."
            ),
            field!(
                "mark[n].top",
                Ty::Integer,
                false,
                Some("1"),
                "How many of the best shown values `best` marks in each scope; ties are all marked."
            ),
            field!(
                "mark[n].where",
                Ty::Map,
                false,
                NO,
                "Mark the value cells of the rows it matches: each column named to one value or a list of values."
            ),
            field!(
                "mark[n].columns",
                Ty::List(&Ty::Column),
                false,
                NO,
                "The only columns the rule marks."
            ),
            field!(
                "mark[n].label",
                Ty::Text,
                false,
                NO,
                "What the mark means, in the legend and said after each marked value."
            ),
            field!(
                "mark[n].icon",
                Ty::OneOf(TABLE_ICONS),
                false,
                NO,
                "An icon before each marked value, or after it, as a note mark, in a column of data bars."
            ),
            field!(
                "mark[n].emphasis",
                Ty::Either(
                    &Ty::OneOf(MARK_EMPHASIS),
                    &Ty::List(&Ty::OneOf(MARK_EMPHASIS))
                ),
                false,
                Some("bold"),
                "How a marked value looks: bold, italic, the style's mark tint behind it (background), any of them together, or none for an icon alone. Two labels left at the default, which bold cannot tell apart, each take a tint of their own instead, up to four, and so does a mark in a bold band."
            ),
            field!(
                "highlight",
                Ty::List(&Ty::Map),
                false,
                NO,
                "Whole columns or whole rows set apart, in bold by default or on a light band in the style's accent, each with its label in the legend; two labels left at the default take a band each, up to four."
            ),
            field!(
                "highlight[n].columns",
                Ty::List(&Ty::Column),
                false,
                NO,
                "The columns it sets apart; a band runs behind them from their heading to the last row."
            ),
            field!(
                "highlight[n].group",
                Ty::Text,
                false,
                NO,
                "A column group whose columns it sets apart."
            ),
            field!(
                "highlight[n].where",
                Ty::Map,
                false,
                NO,
                "The rows it sets apart: each column named to one value or a list of values."
            ),
            field!(
                "highlight[n].section",
                Ty::Text,
                false,
                NO,
                "A section whose rows it sets apart."
            ),
            field!(
                "highlight[n].label",
                Ty::Text,
                false,
                NO,
                "What it means, in the legend."
            ),
            field!(
                "highlight[n].emphasis",
                Ty::Either(
                    &Ty::OneOf(MARK_EMPHASIS),
                    &Ty::List(&Ty::OneOf(MARK_EMPHASIS))
                ),
                false,
                Some("bold"),
                "How the columns or rows look: bold, italic, a light band in the style's accent behind them (background) or a list; a band fills its cells and is one block however many rows it holds."
            ),
            field!(
                "density",
                Ty::OneOf(&["auto", "regular", "compact"]),
                false,
                Some("auto"),
                "Compact sets the numbers small with tight rows; auto is compact for a table with column groups, stubs, sections or a pivot."
            ),
            field!(
                "entities",
                Ty::Either(&Ty::Bool, &Ty::Column),
                false,
                Some("false"),
                "Headings that name entities take the colour charts give them: true for every heading, or a pivot's column dimension."
            ),
            field!(
                "pivot",
                Ty::Map,
                false,
                NO,
                "Lay long rows out as a pivot: one row for each combination of `rows`, one column for each of `columns`."
            ),
            field!(
                "pivot.rows",
                Ty::List(&Ty::Column),
                true,
                NO,
                "The row dimensions, outermost first; they become the stubs."
            ),
            field!(
                "pivot.columns",
                Ty::List(&Ty::Column),
                true,
                NO,
                "The column dimensions, outermost first; the outer ones become column groups."
            ),
            field!(
                "pivot.value",
                Ty::Column,
                true,
                NO,
                "The column whose numbers fill the cells."
            ),
            field!(
                "pivot.aggregate",
                Ty::OneOf(&["one", "sum", "mean", "median", "min", "max", "count"]),
                false,
                Some("one"),
                "How a cell's rows become one number; `one` takes exactly one row and reports a second as an error."
            ),
            field!(
                "pivot.totals",
                Ty::OneOf(&["rows", "columns", "both"]),
                false,
                NO,
                "A total row, a total column or both, aggregated from the underlying rows."
            ),
            field!(
                "pivot.subtotals",
                Ty::Bool,
                false,
                Some("false"),
                "A subtotal row after each outer row member, aggregated from its underlying rows."
            ),
            field!(
                "pivot.spark",
                Ty::Map,
                false,
                NO,
                "A last column whose cells draw each row's values, in column order, as a small chart."
            ),
            field!(
                "pivot.spark.type",
                Ty::OneOf(&["line", "bar"]),
                false,
                Some("line"),
                "A line through the values or a bar for each."
            ),
            field!(
                "pivot.spark.dots",
                Ty::List(&Ty::OneOf(SPARK_DOTS)),
                false,
                Some("[last]"),
                "The values that get a dot: the lowest, the highest and the last."
            ),
            field!(
                "pivot.spark.label",
                Ty::Text,
                false,
                Some("Trend"),
                "The column's heading."
            ),
        ],
    },
    Tag {
        name: "metric",
        summary: "A single large number with its caption and change.",
        fields: METRIC_FIELDS,
    },
    Tag {
        name: "callout",
        summary: "A highlighted note with a direction.",
        fields: &[
            field!(
                "kind",
                Ty::OneOf(&["up", "down", "neutral", "hold"]),
                true,
                NO,
                "The direction the callout signals."
            ),
            field!("title", Ty::Text, false, NO, "The callout heading."),
            field!("body", Ty::Markdown, true, NO, "The callout text."),
        ],
    },
    Tag {
        name: "expand",
        summary: "A titled part of the report that the reader opens; open on paper.",
        fields: &[
            field!(
                "title",
                Ty::Text,
                true,
                NO,
                "The line the reader sees while it is closed, and taps to open it."
            ),
            field!(
                "open",
                Ty::Bool,
                false,
                Some("false"),
                "Whether it starts open on screen; on paper it is always open."
            ),
            field!(
                "body",
                Ty::Markdown,
                true,
                NO,
                "What opens: Markdown text, lists, tables and code."
            ),
        ],
    },
    Tag {
        name: "code",
        summary: "Code with a title, line numbers and marked lines; shown as text, never run.",
        fields: &[
            field!(
                "text",
                Ty::Text,
                false,
                NO,
                "The code; give it or `src`, not both."
            ),
            field!(
                "src",
                Ty::File,
                false,
                NO,
                "A UTF-8 text file of the report folder to show instead of `text`; 400 lines at most."
            ),
            field!(
                "lang",
                Ty::Text,
                false,
                NO,
                "The language, shown as the block's label; rmd, yaml and shell are highlighted."
            ),
            field!(
                "title",
                Ty::Text,
                false,
                NO,
                "A file name or caption in the block's head."
            ),
            field!(
                "lines",
                Ty::Bool,
                false,
                Some("false"),
                "Whether the lines are numbered; the numbers are never copied with the code."
            ),
            field!(
                "mark",
                Ty::List(&Ty::Any),
                false,
                NO,
                "Lines to mark: line numbers and ranges such as `5-6`."
            ),
        ],
    },
    Tag {
        name: "image",
        summary: "An image from the report folder or a credited Unsplash photo.",
        fields: &[
            field!(
                "src",
                Ty::Text,
                true,
                NO,
                "The image: a report-relative path, a data address or a credited Unsplash photo address."
            ),
            field!(
                "alt",
                Ty::Text,
                true,
                NO,
                "The text alternative; `\"\"` marks a decorative image."
            ),
            field!(
                "caption",
                Ty::Text,
                false,
                NO,
                "The caption under the image."
            ),
            field!(
                "fit",
                Ty::OneOf(FIT),
                false,
                Some("contain"),
                "How the image fills its box."
            ),
            field!(
                "width",
                Ty::Integer,
                false,
                NO,
                "The image width in pixels; a positive whole number."
            ),
            field!(
                "height",
                Ty::Integer,
                false,
                NO,
                "The image height in pixels; a positive whole number."
            ),
            field!(
                "credit",
                Ty::Map,
                false,
                NO,
                "The photo credit; an Unsplash photo needs one."
            ),
            field!(
                "credit.author",
                Ty::Text,
                true,
                NO,
                "The photographer's name; a non-empty string."
            ),
            field!(
                "credit.author_url",
                Ty::Text,
                false,
                NO,
                "The photographer's profile; required on an Unsplash photo, which pins it to unsplash.com."
            ),
            field!(
                "credit.source",
                Ty::Text,
                false,
                NO,
                "The site the photo comes from; Unsplash on an Unsplash photo."
            ),
            field!(
                "credit.source_url",
                Ty::Text,
                false,
                NO,
                "The photo's page on the source site."
            ),
            field!(
                "color",
                Ty::Any,
                false,
                NO,
                "A #rrggbb colour that fills the box until the photo loads; another value is dropped with a warning."
            ),
            field!(
                "wide",
                Ty::Bool,
                false,
                Some("false"),
                "Whether the image takes the report's full width instead of the text measure."
            ),
        ],
    },
    Tag {
        name: "embed",
        summary: "An iframe of an allowed https host.",
        fields: &[
            field!(
                "url",
                Ty::Text,
                true,
                NO,
                "The absolute address to embed; the host must be allowed and https."
            ),
            field!(
                "height",
                Ty::Integer,
                false,
                Some("420"),
                "The frame height in pixels; a positive whole number."
            ),
            field!(
                "allow",
                Ty::List(&Ty::Text),
                false,
                Some(
                    "[youtube.com, www.youtube.com, youtube-nocookie.com, vimeo.com, player.vimeo.com, gist.github.com, codepen.io]"
                ),
                "The hosts that may be embedded."
            ),
            field!(
                "caption",
                Ty::Text,
                false,
                NO,
                "The caption under the frame."
            ),
            field!(
                "wide",
                Ty::Bool,
                false,
                Some("false"),
                "Whether the frame takes the report's full width instead of the text measure."
            ),
        ],
    },
    Tag {
        name: "scrolly",
        summary: "One image that stays in view beside narrative steps, each naming the state the figure takes.",
        fields: &[
            field!(
                "title",
                Ty::Text,
                false,
                NO,
                "The heading of the scrollytelling element."
            ),
            field!(
                "chart",
                Ty::Any,
                false,
                NO,
                "A chart as the figure, in place of `image`: the same keys as a chart block."
            ),
            field!(
                "image",
                Ty::Map,
                false,
                NO,
                "The one figure that stays in view beside the steps."
            ),
            field!(
                "image.src",
                Ty::Text,
                true,
                NO,
                "The image file: a report-relative path or a data address."
            ),
            field!("image.alt", Ty::Text, false, NO, "The text alternative."),
            field!(
                "image.caption",
                Ty::Text,
                false,
                NO,
                "The caption under the figure."
            ),
            field!(
                "image.fit",
                Ty::OneOf(FIT),
                false,
                Some("contain"),
                "How the image fills its box."
            ),
            field!(
                "image.width",
                Ty::Integer,
                false,
                NO,
                "The image width in pixels; a positive whole number."
            ),
            field!(
                "image.height",
                Ty::Integer,
                false,
                NO,
                "The image height in pixels; a positive whole number."
            ),
            field!(
                "image.color",
                Ty::Any,
                false,
                NO,
                "A #rrggbb colour that fills the box until the photo loads."
            ),
            field!(
                "image.credit",
                Ty::Map,
                false,
                NO,
                "The photographer's credit; an Unsplash photo needs one."
            ),
            field!(
                "image.credit.author",
                Ty::Text,
                false,
                NO,
                "The photographer's name."
            ),
            field!(
                "image.credit.author_url",
                Ty::Text,
                false,
                NO,
                "The photographer's page."
            ),
            field!(
                "image.credit.source",
                Ty::Text,
                false,
                NO,
                "The photo's source."
            ),
            field!(
                "image.credit.source_url",
                Ty::Text,
                false,
                NO,
                "The source's address."
            ),
            field!(
                "steps",
                Ty::List(&Ty::Map),
                true,
                NO,
                "The narrative steps, in reading order."
            ),
            field!("steps[n].text", Ty::Markdown, true, NO, "The step's text."),
            field!("steps[n].title", Ty::Text, false, NO, "The step's heading."),
            field!(
                "steps[n].view",
                Ty::Map,
                false,
                NO,
                "The part of the image shown when the step scrolls in: x and y as fractions of the image, and a zoom of at least 1."
            ),
            field!(
                "steps[n].view.x",
                Ty::Number,
                false,
                Some("0"),
                "The view's left edge, as a fraction of the image width from 0 to 1."
            ),
            field!(
                "steps[n].view.y",
                Ty::Number,
                false,
                Some("0"),
                "The view's top edge, as a fraction of the image height from 0 to 1."
            ),
            field!(
                "steps[n].view.zoom",
                Ty::Number,
                false,
                Some("1"),
                "How far the view zooms in, from 1 (the whole image) to 20."
            ),
            field!(
                "steps[n].state",
                Ty::Map,
                false,
                NO,
                "For a chart figure: the control options the step sets, as control id to option value."
            ),
            field!(
                "steps[n].highlight",
                Ty::Map,
                false,
                NO,
                "A box on the image, as x, y, w and h fractions."
            ),
            field!(
                "steps[n].highlight.x",
                Ty::Number,
                true,
                NO,
                "The box's left edge, as a fraction of the image width."
            ),
            field!(
                "steps[n].highlight.y",
                Ty::Number,
                true,
                NO,
                "The box's top edge, as a fraction of the image height."
            ),
            field!(
                "steps[n].highlight.w",
                Ty::Number,
                true,
                NO,
                "The box's width, as a fraction of the image width."
            ),
            field!(
                "steps[n].highlight.h",
                Ty::Number,
                true,
                NO,
                "The box's height, as a fraction of the image height."
            ),
        ],
    },
    Tag {
        name: "sketch",
        summary: "A schematic of rows of labelled cells, with braces over runs of cells and lines between rows; plain HTML that reads without scripts.",
        fields: SKETCH_FIELDS,
    },
    Tag {
        name: "audio",
        summary: "An audio player.",
        fields: &[
            field!(
                "src",
                Ty::Text,
                true,
                NO,
                "The audio file: a report-relative path or a data address."
            ),
            field!("title", Ty::Text, true, NO, "The player's accessible name."),
            field!(
                "caption",
                Ty::Text,
                false,
                NO,
                "The caption under the player."
            ),
            field!(
                "transcript",
                Ty::File,
                false,
                NO,
                "A report-relative Markdown file shown under the player as its transcript."
            ),
        ],
    },
    Tag {
        name: "video",
        summary: "A video player.",
        fields: &[
            field!(
                "src",
                Ty::Text,
                true,
                NO,
                "The video file: a report-relative path or a data address."
            ),
            field!("title", Ty::Text, true, NO, "The player's accessible name."),
            field!(
                "caption",
                Ty::Text,
                false,
                NO,
                "The caption under the player."
            ),
            field!(
                "poster",
                Ty::Text,
                false,
                NO,
                "A poster image; without one the PDF prints a text card."
            ),
            field!(
                "transcript",
                Ty::File,
                false,
                NO,
                "A report-relative Markdown file shown under the player as its transcript."
            ),
            field!(
                "captions",
                Ty::File,
                false,
                NO,
                "A report-relative WebVTT file embedded as the video's captions track."
            ),
            field!(
                "width",
                Ty::Integer,
                false,
                NO,
                "The player width in pixels; a positive whole number."
            ),
            field!(
                "height",
                Ty::Integer,
                false,
                NO,
                "The player height in pixels; a positive whole number."
            ),
            field!(
                "wide",
                Ty::Bool,
                false,
                Some("false"),
                "Whether the player takes the report's full width instead of the text measure."
            ),
        ],
    },
];

/// The column shares `widths` accepts: equal columns, or one ratio per two- or three-column
/// layout (FEA-RP-68). A closed list, so no author writes a CSS length.
pub const COLUMN_WIDTHS: &[&str] = &[
    "equal", "2-1", "1-2", "3-2", "2-3", "3-1", "1-3", "2-1-1", "1-2-1", "1-1-2",
];

/// The layouts that hold other blocks. They are not fences: `::: columns` opens one, each
/// `::: column` holds the Markdown and rich fences of one column, and `:::` closes either. The
/// options on the opener are a YAML flow mapping that the walker checks against these fields.
pub const LAYOUTS: &[Tag] = &[Tag {
    name: "columns",
    summary: "Two to four columns side by side, each holding prose and rich blocks.",
    fields: &[
        field!(
            "widths",
            Ty::OneOf(COLUMN_WIDTHS),
            false,
            Some("equal"),
            "The columns' shares of the width, left to right; a ratio needs as many parts as there are columns."
        ),
        field!(
            "gap",
            Ty::OneOf(&["small", "medium", "large"]),
            false,
            Some("medium"),
            "The space between the columns: half, one or one and a half lines of body text."
        ),
        field!(
            "align",
            Ty::OneOf(&["top", "center", "bottom"]),
            false,
            Some("top"),
            "Where shorter columns sit beside the tallest one."
        ),
        field!(
            "wide",
            Ty::Bool,
            false,
            Some("true"),
            "Whether the columns take the report's full width; false keeps them within the text measure."
        ),
    ],
}];

/// The layout named `name`.
pub fn layout(name: &str) -> Option<&'static Tag> {
    LAYOUTS.iter().find(|layout| layout.name == name)
}

/// The keys of a deck's setup, the text before its first `---` line (FEA-RP-71, TYP-106). They
/// are the frontmatter fields a deck uses, written as the report's are.
pub static DECK_SETUP: &[Field] = &[
    field!(
        "format",
        Ty::Text,
        true,
        NO,
        "`rslide/1`, the first line of the file; it is what tells a reader of the text that this is a deck."
    ),
    field!(
        "title",
        Ty::Text,
        false,
        NO,
        "The deck's title, for the page and a shared link; the first slide's title when absent."
    ),
    field!(
        "description",
        Ty::Text,
        false,
        NO,
        "One sentence for a shared link; publishing requires it."
    ),
    field!(
        "version",
        Ty::Text,
        false,
        NO,
        "The version a publication carries, `1.0.0`; publishing requires it."
    ),
    field!(
        "slug",
        Ty::Text,
        false,
        NO,
        "The deck's address when published; derived from the title when absent."
    ),
    field!(
        "lang",
        Ty::Text,
        false,
        Some("en"),
        "The deck's language, as the report's `lang`."
    ),
    field!(
        "styles",
        Ty::List(&Ty::Text),
        false,
        NO,
        "The styles of the deck, as the report's `styles`; the style sets the stage every slide stands on."
    ),
    field!(
        "footer",
        Ty::Either(&Ty::Text, &Ty::Map),
        false,
        NO,
        "Who published the deck, at the right of every slide's foot: the report's `footer` mapping, of which a deck reads `name` and `link`; over a style file's. RichView when absent."
    ),
];

/// The keys of a slide: its furniture, the cuts of its grid, one piece alone or the slots of
/// one layout (FEA-RP-71, TYP-106). Each slide opens with a `---` line.
pub static DECK_SLIDE: &[Field] = &[
    field!(
        "title",
        Ty::Markdown,
        false,
        NO,
        "The large line of the slide's head; it may carry the slide's claim."
    ),
    field!(
        "subtitle",
        Ty::Markdown,
        false,
        NO,
        "The small line under the title."
    ),
    field!(
        "source",
        Ty::Markdown,
        false,
        NO,
        "The slide's source note, in its foot after the deck's title."
    ),
    field!(
        "footer",
        Ty::Markdown,
        false,
        NO,
        "A line at the right of the slide's foot, in place of the deck's publisher."
    ),
    field!(
        "cols",
        Ty::Text,
        false,
        NO,
        "Parts of 24 across the layout's column tracks, joined by `-` and adding up to 24, such as `9-15`; equal when absent."
    ),
    field!(
        "rows",
        Ty::Text,
        false,
        NO,
        "Parts of 24 down the layout's row tracks, as `cols`; they are shares of the content region."
    ),
    field!(
        "chart",
        Ty::Map,
        false,
        NO,
        "The slide's only piece: a `chart` block, its fields indented under the key."
    ),
    field!(
        "metric",
        Ty::Map,
        false,
        NO,
        "The slide's only piece: a `metric` block, the largest number the format sets."
    ),
    field!(
        "table",
        Ty::Map,
        false,
        NO,
        "The slide's only piece: a `table` block."
    ),
    field!(
        "text",
        Ty::Markdown,
        false,
        NO,
        "The slide's only piece: text read as Markdown."
    ),
    field!(
        "left",
        Ty::Either(&Ty::Markdown, &Ty::Map),
        false,
        NO,
        "A slot: text, or one `chart`, `metric` or `table` mapping."
    ),
    field!(
        "right",
        Ty::Either(&Ty::Markdown, &Ty::Map),
        false,
        NO,
        "A slot, as `left`."
    ),
    field!(
        "top",
        Ty::Either(&Ty::Markdown, &Ty::Map),
        false,
        NO,
        "A slot, as `left`."
    ),
    field!(
        "middle",
        Ty::Either(&Ty::Markdown, &Ty::Map),
        false,
        NO,
        "A slot, as `left`."
    ),
    field!(
        "bottom",
        Ty::Either(&Ty::Markdown, &Ty::Map),
        false,
        NO,
        "A slot, as `left`."
    ),
    field!(
        "top-left",
        Ty::Either(&Ty::Markdown, &Ty::Map),
        false,
        NO,
        "A slot of the corner layouts, as `left`."
    ),
    field!(
        "top-right",
        Ty::Either(&Ty::Markdown, &Ty::Map),
        false,
        NO,
        "A slot of the corner layouts, as `left`."
    ),
    field!(
        "bottom-left",
        Ty::Either(&Ty::Markdown, &Ty::Map),
        false,
        NO,
        "A slot of the corner layouts, as `left`."
    ),
    field!(
        "bottom-right",
        Ty::Either(&Ty::Markdown, &Ty::Map),
        false,
        NO,
        "A slot of the corner layouts, as `left`."
    ),
];

pub static FRONTMATTER: &[Field] = &[
    field!(
        "title",
        Ty::Text,
        false,
        NO,
        "The report title; publishing requires it, and a draft without one shows `Untitled report`."
    ),
    field!(
        "description",
        Ty::Text,
        false,
        NO,
        "The deck under the title; publishing requires it."
    ),
    field!("author", Ty::Text, false, NO, "The author, as plain text."),
    field!(
        "date",
        Ty::Text,
        false,
        NO,
        "The report's date, `YYYY-MM-DD` or RFC 3339."
    ),
    field!(
        "slug",
        Ty::Text,
        false,
        NO,
        "The address name the report is published under."
    ),
    field!(
        "version",
        Ty::Text,
        false,
        NO,
        "The semver version; publishing requires it."
    ),
    field!(
        "lang",
        Ty::Text,
        false,
        Some("en"),
        "The report's language as a BCP 47 tag: it sets the page language, quotes and number separators."
    ),
    field!(
        "format",
        Ty::Text,
        false,
        Some("rmd/1"),
        "The format version the report was written for; a newer major version is refused."
    ),
    field!(
        "tags",
        Ty::Either(&Ty::Text, &Ty::List(&Ty::Text)),
        false,
        NO,
        "Labels for the report; one string is one tag."
    ),
    field!(
        "styles",
        Ty::Either(&Ty::Text, &Ty::List(&Ty::Text)),
        false,
        NO,
        "Style names or report-relative style files; the first is the base and later ones override it. One string is one entry."
    ),
    field!(
        "background",
        Ty::Either(&Ty::Text, &Ty::Map),
        false,
        NO,
        "The background behind the report, over every style: one word (grain, dots, grid, lines, soft, glow or a picture file in the folder), `none` for a flat page, or a mapping with texture, gradient, picture, place and strength."
    ),
    field!(
        "collapsed_sections",
        Ty::List(&Ty::Text),
        false,
        NO,
        "Heading anchors for sections initially closed on screen; their content remains available in print."
    ),
    field!(
        "title_image",
        Ty::Either(&Ty::Text, &Ty::Map),
        false,
        NO,
        "The header image; a bare source string stands for `{src}`."
    ),
    field!(
        "title_image.src",
        Ty::Text,
        true,
        NO,
        "The image: a report-relative path, a data address or a credited Unsplash photo address."
    ),
    field!(
        "title_image.alt",
        Ty::Text,
        false,
        NO,
        "The text alternative."
    ),
    field!(
        "title_image.caption",
        Ty::Text,
        false,
        NO,
        "The caption under the image."
    ),
    field!(
        "title_image.fit",
        Ty::OneOf(FIT),
        false,
        Some("contain"),
        "How the image fills its box."
    ),
    field!(
        "title_image.width",
        Ty::Integer,
        false,
        NO,
        "The image width in pixels; a positive whole number."
    ),
    field!(
        "title_image.height",
        Ty::Integer,
        false,
        NO,
        "The image height in pixels; a positive whole number."
    ),
    field!(
        "title_image.credit",
        Ty::Map,
        false,
        NO,
        "The photo credit; an Unsplash photo needs one."
    ),
    field!(
        "title_image.credit.author",
        Ty::Text,
        true,
        NO,
        "The photographer's name."
    ),
    field!(
        "title_image.credit.author_url",
        Ty::Text,
        false,
        NO,
        "The photographer's profile; required on an Unsplash photo."
    ),
    field!(
        "title_image.credit.source",
        Ty::Text,
        false,
        NO,
        "The site the photo comes from."
    ),
    field!(
        "title_image.credit.source_url",
        Ty::Text,
        false,
        NO,
        "The photo's page on the source site."
    ),
    field!(
        "title_image.color",
        Ty::Any,
        false,
        NO,
        "A #rrggbb colour that fills the box until the photo loads."
    ),
    field!(
        "publish",
        Ty::Any,
        false,
        NO,
        "Publication metadata for RichView Publish; other hosts ignore it."
    ),
    field!(
        "tabs",
        Ty::Map,
        false,
        NO,
        "Splits the body into tab panels at heading anchors."
    ),
    field!(
        "tabs.default",
        Ty::Text,
        false,
        NO,
        "The panel shown first; an omitted or unknown string selects the first panel."
    ),
    field!(
        "tabs.export",
        Ty::OneOf(&["all", "active"]),
        false,
        Some("all"),
        "Whether printed and PDF output holds every panel or only the active one."
    ),
    field!(
        "tabs.panels",
        Ty::List(&Ty::Map),
        true,
        NO,
        "The panels, in document order; at least one."
    ),
    field!(
        "tabs.panels[n].id",
        Ty::Text,
        true,
        NO,
        "The panel id, unique, using the report slug grammar; it names the #tab link."
    ),
    field!(
        "tabs.panels[n].label",
        Ty::Text,
        true,
        NO,
        "The text on the panel's tab."
    ),
    field!(
        "tabs.panels[n].from",
        Ty::Text,
        true,
        NO,
        "The explicit heading anchor where the panel starts."
    ),
    field!(
        "toc",
        Ty::Bool,
        false,
        Some("true"),
        "Lists the report's sections beside the body, following the scroll, or under the header on a narrow screen; a report with fewer than three sections, or with tabs, has none."
    ),
    field!(
        "footer",
        Ty::Either(&Ty::Text, &Ty::Map),
        false,
        NO,
        "The footer the report ends with, over every style's: one word, small or big, or a mapping with name, link, size, address, contact, sections and legal. Without it the footer is the style's, or the small \"Made with RichView\" line."
    ),
];

/// What the automatic migration does with a retired name (TYP-83).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg(test)]
pub(crate) enum Migration {
    /// The key is renamed in place.
    Rename(&'static str),
    /// The key and its value are removed.
    Remove,
    /// Renamed in place unless the mapping already has the new key, then removed.
    RenameElseRemove(&'static str),
    /// `subtitle`: renamed to `description` when that is empty, else left for the author.
    ToDescription,
    /// `prolog`: its text moves to the top of the body.
    ToBody,
    /// No mechanical fix; the author decides.
    Manual,
}

/// A name the format no longer accepts: it fails with `code`, whose fix says what replaces it
/// (TYP-83). `scope` is `frontmatter` or a tag; `path` is the retired field's path below it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Retired {
    pub scope: &'static str,
    pub path: &'static str,
    pub code: &'static str,
    /// What the author writes instead.
    pub fix: &'static str,
    #[cfg(test)]
    pub migration: Migration,
}

macro_rules! retired {
    ($scope:expr, $path:expr, $code:expr, $migration:expr, $fix:expr) => {
        Retired {
            scope: $scope,
            path: $path,
            code: $code,
            fix: $fix,
            #[cfg(test)]
            migration: $migration,
        }
    };
}

pub(crate) static RETIRED: &[Retired] = &[
    retired!(
        "chart",
        "data.id",
        "data.local",
        Migration::Manual,
        "Write the data in this block: `data.inline`, a report-relative `data.csv` or `data.json`, or a connector configured in `report.connectors.yaml`."
    ),
    retired!(
        "chart",
        "data.headers",
        "data.local",
        Migration::Manual,
        "Save remote data inside the report folder and use `data.csv` or `data.json`, or use a configured connector; credentials stay outside the report."
    ),
    retired!(
        "table",
        "data.id",
        "data.local",
        Migration::Manual,
        "Write the data in this block: `data.inline`, a report-relative `data.csv` or `data.json`, or a connector configured in `report.connectors.yaml`."
    ),
    retired!(
        "table",
        "data.headers",
        "data.local",
        Migration::Manual,
        "Save remote data inside the report folder and use `data.csv` or `data.json`, or use a configured connector; credentials stay outside the report."
    ),
    retired!(
        "chart",
        "axes.x.suffix",
        "block.renamed",
        Migration::RenameElseRemove("unit"),
        "Rename `suffix` to `unit` (TYP-16)."
    ),
    retired!(
        "chart",
        "axes.y.suffix",
        "block.renamed",
        Migration::RenameElseRemove("unit"),
        "Rename `suffix` to `unit` (TYP-16)."
    ),
    retired!(
        "chart",
        "axes.color.suffix",
        "block.renamed",
        Migration::RenameElseRemove("unit"),
        "Rename `suffix` to `unit` (TYP-16)."
    ),
    retired!(
        "chart",
        "encoding.highlight",
        "block.renamed",
        Migration::Manual,
        "Move `encoding.highlight` to the top-level `highlight` field (TYP-78)."
    ),
    retired!(
        "chart",
        "style.line",
        "block.renamed",
        Migration::Manual,
        "Replace `style.line.smoothing` with `style.curve`: straight is `linear`, monotone is `monotone` (TYP-17)."
    ),
    retired!(
        "image",
        "title",
        "block.renamed",
        Migration::RenameElseRemove("alt"),
        "Rename `title` to `alt`, the image's text alternative (TYP-29)."
    ),
    retired!(
        "audio",
        "alt",
        "block.renamed",
        Migration::RenameElseRemove("title"),
        "Rename `alt` to `title`, the clip's accessible name (TYP-30)."
    ),
    retired!(
        "video",
        "alt",
        "block.renamed",
        Migration::RenameElseRemove("title"),
        "Rename `alt` to `title`, the video's accessible name (TYP-31)."
    ),
    retired!(
        "frontmatter",
        "title-image",
        "frontmatter.renamed",
        Migration::Rename("title_image"),
        "Rename `title-image` to `title_image`."
    ),
    retired!(
        "frontmatter",
        "image",
        "frontmatter.renamed",
        Migration::Rename("title_image"),
        "Rename `image` to `title_image`."
    ),
    retired!(
        "frontmatter",
        "subtitle",
        "frontmatter.renamed",
        Migration::ToDescription,
        "Move the text into `description`, the one deck under the title."
    ),
    retired!(
        "frontmatter",
        "prolog",
        "frontmatter.renamed",
        Migration::ToBody,
        "Move the text to the top of the body; the opening text is the first paragraph."
    ),
    retired!(
        "frontmatter",
        "theme",
        "frontmatter.renamed",
        Migration::Remove,
        "Remove `theme`; a style is one colour scheme, so choose `sleek` (dark) or `air` (light) in `styles`."
    ),
    retired!(
        "frontmatter",
        "progress",
        "frontmatter.renamed",
        Migration::Remove,
        "Remove `progress`; a report no longer shows how far the reader has scrolled, and ends with a footer instead (`footer`)."
    ),
    retired!(
        "frontmatter",
        "data",
        "frontmatter.data",
        Migration::Manual,
        "Move each dataset into the `data` mapping of the block that uses it."
    ),
    retired!(
        "frontmatter",
        "slides",
        "frontmatter.slides",
        Migration::Manual,
        "Slides are a format of their own: write the deck as a `.rslide` file (its first line `format: rslide/1`, each slide after a `---` line); `richview learn slides` is the guide."
    ),
];

/// A value the format no longer accepts in a field that otherwise stays: `currency` formats
/// are a number format plus a currency `unit` (TYP-87). The migration rewrites the value and
/// adds the unit.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RetiredValue {
    pub scope: &'static str,
    pub path: &'static str,
    pub value: &'static str,
    pub replacement: &'static str,
    /// The `unit` written beside the replacement when the mapping has none.
    pub unit: &'static str,
}

macro_rules! currency {
    ($scope:expr, $path:expr) => {
        [
            RetiredValue {
                scope: $scope,
                path: $path,
                value: "currency",
                replacement: "number",
                unit: "$",
            },
            RetiredValue {
                scope: $scope,
                path: $path,
                value: "currency_compact",
                replacement: "number_compact",
                unit: "$",
            },
        ]
    };
}

/// Money formats of every field that takes a value format.
pub(crate) const RETIRED_VALUES: &[RetiredValue] = &{
    let groups = [
        currency!("chart", "axes.x.format"),
        currency!("chart", "axes.y.format"),
        currency!("chart", "axes.color.format"),
        currency!("table", "columns[n].format"),
        currency!("metric", "format"),
    ];
    let mut out = [groups[0][0]; 10];
    let mut i = 0;
    while i < 5 {
        out[2 * i] = groups[i][0];
        out[2 * i + 1] = groups[i][1];
        i += 1;
    }
    out
};

/// The retired value `value` of the field at `path` in `scope`.
pub(crate) fn retired_value(scope: &str, path: &str, value: &str) -> Option<&'static RetiredValue> {
    RETIRED_VALUES
        .iter()
        .find(|r| r.scope == scope && r.path == path && r.value == value)
}

/// Fence tags the format retired, each with the tag that replaces it (TYP-09).
pub(crate) const RETIRED_TAGS: &[(&str, &str)] = &[("big", "metric")];

/// Retired builtin names and the canonical styles that replace them (TYP-52).
pub(crate) const RETIRED_STYLES: &[(&str, &str)] = &[
    ("sleek-dark", "sleek"),
    ("sleek-light", "air"),
    ("editorial", "brutalist"),
];

/// Retired style leaves and the explanation returned by the style loader.
pub(crate) const RETIRED_STYLE_FIELDS: &[(&str, &str)] = &[
    (
        "motion.delay",
        "motion has no delay: blocks and marks arrive on their own timing (motion.duration, motion.stagger)",
    ),
    (
        "components.callout.left-bar-width",
        "callouts have no side bar; components.callout.border-width sets the rule above",
    ),
];

/// The tag that replaces the retired fence tag `name`.
pub(crate) fn retired_tag(name: &str) -> Option<&'static str> {
    RETIRED_TAGS
        .iter()
        .find(|(old, _)| *old == name)
        .map(|(_, new)| *new)
}

/// The retired entry for `path` in `scope`.
pub(crate) fn retired(scope: &str, path: &str) -> Option<&'static Retired> {
    RETIRED
        .iter()
        .find(|entry| entry.scope == scope && entry.path == path)
}

const CODES_BEFORE_CHARTS: &[Code] = &[
    // Source and frontmatter.
    code!(
        "source.limit",
        Error,
        "The source exceeds the 16 MiB limit.",
        false
    ),
    code!(
        "frontmatter.yaml",
        Error,
        "The frontmatter is not YAML.",
        true
    ),
    code!(
        "block.yaml",
        Error,
        "A rich block's YAML is not YAML.",
        true
    ),
    code!(
        "yaml.unsupported",
        Error,
        "The YAML uses a feature outside the RichView profile, such as anchors, tags or several documents.",
        true
    ),
    code!(
        "yaml.duplicate-key",
        Error,
        "A mapping repeats a key.",
        true
    ),
    code!(
        "frontmatter.type",
        Warning,
        "A frontmatter field has the wrong type and is dropped.",
        true
    ),
    code!(
        "frontmatter.mapping",
        Error,
        "Closed frontmatter is not a mapping, so the title block cannot be read.",
        true
    ),
    code!(
        "frontmatter.unknown-key",
        Warning,
        "A frontmatter key the registry does not know; it stays in the metadata with no effect.",
        true
    ),
    code!(
        "frontmatter.unclosed",
        Warning,
        "The frontmatter has no closing line, so it is rendered as Markdown.",
        true
    ),
    code!(
        "frontmatter.version",
        Warning,
        "The version is not semver-shaped and is dropped.",
        true
    ),
    code!(
        "frontmatter.renamed",
        Error,
        "A frontmatter key the format retired; the fix names its replacement.",
        true
    ),
    code!(
        "frontmatter.date",
        Warning,
        "The date is not YYYY-MM-DD or RFC 3339; it renders as written.",
        true
    ),
    code!(
        "frontmatter.lang",
        Warning,
        "The language is not a supported locale; the page language is set but formatting stays English.",
        true
    ),
    code!(
        "frontmatter.format",
        Error,
        "The format marker is not rmd/<major>, or names a newer major version than this renderer reads.",
        true
    ),
    code!(
        "frontmatter.tabs",
        Warning,
        "The tabs setting is malformed, so the body renders without tabs.",
        true
    ),
    code!(
        "frontmatter.data",
        Error,
        "Report header data is no longer supported; data belongs in each block.",
        true
    ),
    code!(
        "publish.metadata",
        Error,
        "Publishing needs a title, a description and a version.",
        false
    ),
    // Blocks.
    code!(
        "block.type",
        Error,
        "A rich block is not a YAML mapping.",
        true
    ),
    code!(
        "block.schema",
        Error,
        "A block field is missing or has the wrong type or value.",
        true
    ),
    code!(
        "block.field",
        Error,
        "A field reference names a column the block's data does not have.",
        true
    ),
    code!(
        "block.renamed",
        Error,
        "A block key, tag or value the format retired; the fix names its replacement.",
        true
    ),
    code!(
        "block.unknown-key",
        Warning,
        "A block key the registry does not know; it is dropped before rendering.",
        true
    ),
    code!(
        "schema.invalid",
        Error,
        "A value fails the public schema parse.",
        false
    ),
    code!(
        "data.local",
        Error,
        "A block does not define exactly one local data source, or uses a header id or remote address.",
        true
    ),
    code!(
        "data.unresolved",
        Error,
        "A block's data file was not resolved before rendering.",
        true
    ),
    code!(
        "data.limit",
        Error,
        "A resolved dataset exceeds 16 MiB, or a Parquet file one million rows.",
        true
    ),
    code!("data.csv", Error, "A CSV dataset cannot be read.", true),
    code!(
        "data.parquet",
        Error,
        "A Parquet dataset cannot be read.",
        true
    ),
    code!(
        "data.parquet.non-finite",
        Warning,
        "A Parquet column holds NaN or infinite values, read as missing.",
        true
    ),
    code!(
        "data.csv.header",
        Error,
        "A CSV dataset's headers are empty or repeat.",
        true
    ),
    code!(
        "data.inline",
        Error,
        "Inline rows are not flat row mappings.",
        true
    ),
    code!(
        "frontmatter.slug",
        Warning,
        "The slug is not valid, so publishing fails until it is fixed.",
        true
    ),
    code!(
        "publish.slug",
        Error,
        "The slug is not valid for publishing.",
        false
    ),
    code!(
        "publish.version-exists",
        Error,
        "This version is already published with different content.",
        false
    ),
    code!(
        "publish.version-deleted",
        Error,
        "This version was deleted and its number cannot be published again.",
        false
    ),
    code!(
        "publish.version-missing",
        Error,
        "The pinned version is not published for this report.",
        false
    ),
    code!(
        "publish.new-slug",
        Error,
        "This publish expected an existing report address.",
        false
    ),
    code!(
        "publish.slug-derived",
        Warning,
        "The slug was derived from the title because the frontmatter has none.",
        false
    ),
    code!(
        "publish.quota",
        Error,
        "Publishing would exceed the storage quota.",
        false
    ),
    code!(
        "data.json",
        Error,
        "A JSON dataset is not an array of row mappings.",
        true
    ),
    code!(
        "data.provenance",
        Info,
        "A connector query was run and its result stands in for the block's data.",
        true
    ),
    code!(
        "data.cache.stale",
        Warning,
        "A cached snapshot exceeded its freshness limit; the reader's data-source note marks it stale.",
        true
    ),
    code!(
        "data.connector.unknown",
        Error,
        "A data block names a connector that is not registered.",
        true
    ),
    code!(
        "data.connector.rejected",
        Error,
        "A connector refused the query.",
        true
    ),
    code!(
        "data.connector.failed",
        Error,
        "A connector failed while running the query.",
        true
    ),
    code!(
        "data.connector.io",
        Error,
        "A connector hit a file error.",
        true
    ),
    code!(
        "data.cache.miss",
        Error,
        "A data block references a cached result that does not exist.",
        true
    ),
    code!(
        "image.credit-missing",
        Error,
        "An Unsplash photo has no credit, so the block stays source.",
        true
    ),
    code!(
        "image.credit-invalid",
        Error,
        "An Unsplash photo's credit breaks the rules, so the block stays source.",
        true
    ),
    code!(
        "image.credit-incomplete",
        Warning,
        "An optional image credit has no non-empty author, so no credit is shown.",
        true
    ),
    code!(
        "image.credit-url",
        Warning,
        "A credit link is not an http(s) address, so the name is not linked.",
        true
    ),
    code!(
        "image.color-invalid",
        Warning,
        "An image color is not #rrggbb and is dropped.",
        true
    ),
    code!(
        "security.media",
        Warning,
        "An audio or video source was blocked as unsafe.",
        true
    ),
    code!(
        "security.embed",
        Error,
        "An embed was blocked because its URL is not https, carries credentials or names a host that is not allowed.",
        true
    ),
    code!(
        "export.video-poster",
        Warning,
        "A video has no poster, so the PDF prints a text card.",
        true
    ),
    code!(
        "assets.external-reference",
        Info,
        "The report needs an external file that is not embedded.",
        true
    ),
    code!(
        "assets.network-dependent",
        Info,
        "The report needs network access to load an asset.",
        true
    ),
    // Markdown.
    code!(
        "markdown.math",
        Warning,
        "Math could not be rendered.",
        false
    ),
    code!(
        "security.html",
        Warning,
        "Unsafe raw HTML was removed.",
        false
    ),
    code!(
        "security.image",
        Warning,
        "A Markdown image protocol was blocked.",
        false
    ),
    code!(
        "security.link",
        Warning,
        "A Markdown link protocol was blocked.",
        false
    ),
    // Assets.
    code!(
        "asset.mapping",
        Error,
        "A remote asset reference is not a mapping.",
        false
    ),
    code!(
        "asset.unknown-key",
        Warning,
        "A remote asset reference has a key it does not take.",
        false
    ),
    code!(
        "asset.url",
        Error,
        "A remote asset reference has a missing or unusable url.",
        false
    ),
    code!(
        "asset.presigned",
        Error,
        "A remote asset url carries a signing parameter.",
        false
    ),
    code!(
        "asset.bytes",
        Error,
        "A remote asset reference lacks a valid byte size.",
        false
    ),
    code!(
        "asset.sha256",
        Error,
        "A remote asset reference lacks a valid SHA-256.",
        false
    ),
    code!(
        "asset.type",
        Error,
        "A remote asset reference has a media type its use does not allow.",
        false
    ),
    code!(
        "asset.visibility",
        Error,
        "A remote asset reference is neither public nor private.",
        false
    ),
    code!(
        "asset.duration",
        Error,
        "A remote asset's duration is invalid or does not apply.",
        false
    ),
    code!(
        "asset.dimensions",
        Error,
        "A remote asset's width or height is invalid or does not apply.",
        false
    ),
    // Styles.
    code!(
        "style.unresolved",
        Error,
        "A styles file is not in the report folder.",
        false
    ),
    code!(
        "style.limit",
        Error,
        "A report names too many styles, or style files that add up to too many bytes when each is counted as often as it is named.",
        false
    ),
    code!(
        "style.renamed",
        Error,
        "A style names a builtin that was renamed.",
        false
    ),
    code!(
        "style.print-dark",
        Warning,
        "The style is still dark after the print swap, so the page prints with Air's surfaces and inks.",
        false
    ),
    code!(
        "style.unknown",
        Error,
        "A styles entry names no built-in style.",
        false
    ),
    code!(
        "style.type",
        Warning,
        "A style file is not a YAML mapping.",
        false
    ),
    code!(
        "style.retired",
        Warning,
        "A retired author style key or motion value is ignored.",
        false
    ),
    code!("style.schema", Warning, "A style leaf is invalid.", false),
    code!(
        "style.company-adjusted",
        Info,
        "The brand colour was adjusted to meet the contrast floor.",
        false
    ),
    code!(
        "style.company-secondary",
        Info,
        "The secondary brand colour was too similar for the chart palette.",
        false
    ),
    code!(
        "style.company-palette",
        Warning,
        "A distinct brand palette could not be derived.",
        false
    ),
    code!(
        "style.logo-path",
        Error,
        "A company logo path is not report-relative.",
        false
    ),
    code!(
        "style.logo-missing",
        Error,
        "A company logo is not available.",
        false
    ),
    code!(
        "style.logo-format",
        Error,
        "A company logo is not a valid raster image.",
        false
    ),
    code!(
        "style.logo-size",
        Error,
        "A company logo exceeds the file size limit.",
        false
    ),
    code!(
        "style.logo-dimensions",
        Error,
        "A company logo exceeds the image dimension limit.",
        false
    ),
    code!(
        "style.logo-animated",
        Error,
        "A company logo is animated.",
        false
    ),
    code!(
        "style.logo-name",
        Warning,
        "A company logo has no name and is decorative.",
        false
    ),
    code!(
        "style.background-path",
        Error,
        "A background picture path is not report-relative.",
        false
    ),
    code!(
        "style.background-missing",
        Error,
        "A background picture is not available.",
        false
    ),
    code!(
        "style.background-format",
        Error,
        "A background picture is not a valid raster image.",
        false
    ),
    code!(
        "style.background-size",
        Error,
        "A background picture exceeds the file size limit.",
        false
    ),
    code!(
        "style.background-dimensions",
        Error,
        "A background picture exceeds the image dimension limit.",
        false
    ),
    code!(
        "style.background-animated",
        Error,
        "A background picture is animated.",
        false
    ),
    code!(
        "style.background-conflict",
        Warning,
        "A background picture is set with a texture or gradient; the picture stands alone.",
        false
    ),
    code!(
        "style.background-adjusted",
        Info,
        "The background was made fainter so that text keeps its contrast over it.",
        false
    ),
    code!(
        "style.properties",
        Error,
        "Custom style properties are invalid.",
        false
    ),
    code!(
        "style.fonts-unavailable",
        Warning,
        "The host has no bundled fonts, so text falls back to system fonts.",
        false
    ),
    code!(
        "style.unknown-key",
        Warning,
        "A style leaf is not in the style vocabulary and is skipped.",
        false
    ),
    code!(
        "style.experimental",
        Warning,
        "A style leaf is experimental: it can break the layout in ways nobody expects.",
        false
    ),
    code!(
        "style.internal",
        Warning,
        "A style leaf fixes the page's mechanics and is ignored.",
        false
    ),
    code!(
        "style.contrast",
        Warning,
        "A style colour is below its contrast floor on a surface.",
        false
    ),
    code!(
        "style.type-scale",
        Warning,
        "Two neighbouring type sizes are closer than the minimum ratio.",
        false
    ),
    code!(
        "style.weights",
        Warning,
        "The style embeds more than three font weights.",
        false
    ),
    code!(
        "style.font-missing",
        Warning,
        "A declared font family has no bundled face and no file in the report folder.",
        false
    ),
    code!(
        "style.glyph-missing",
        Warning,
        "Characters of the report fall outside the faces the style embeds.",
        false
    ),
    // Render options and output.
    code!(
        "options.style",
        Error,
        "The render options' styles are not an ordered array of style references.",
        false
    ),
    code!(
        "options.width",
        Error,
        "A chart width is non-finite or outside 240 to 4096.",
        false
    ),
    code!(
        "render.output.invalid",
        Error,
        "The render output option is invalid.",
        false
    ),
    code!(
        "render.page.invalid",
        Error,
        "The render page option is invalid.",
        false
    ),
    code!(
        "render.output-limit",
        Error,
        "The generated report exceeds the 64 MiB HTML limit.",
        false
    ),
    code!(
        "assets.runtime-external",
        Info,
        "The preview loads the chart runtime from outside the report.",
        false
    ),
    code!(
        "security.id",
        Warning,
        "A heading id or footnote label reserved for the report runtime was dropped or renamed.",
        true
    ),
    code!(
        "security.class",
        Warning,
        "Heading classes and attributes from source were dropped.",
        true
    ),
    code!(
        "image.alt-missing",
        Warning,
        "The header image has no alt text, so it is treated as decorative.",
        false
    ),
    code!(
        "editor.service",
        Error,
        "The editor service could not answer a request.",
        false
    ),
    code!(
        "editor.render",
        Error,
        "The hosted editor could not render the report it was given.",
        false
    ),
    code!(
        "block.nested",
        Error,
        "A rich block sits inside a list, quote or note.",
        true
    ),
    code!(
        "code.mark",
        Warning,
        "A code block marks a line past its last line.",
        false
    ),
    code!(
        "block.unknown-tag",
        Warning,
        "A fence names no rich tag; a close match is suggested.",
        true
    ),
    code!(
        "block.misfenced",
        Warning,
        "A rich block is written in a fence that is not its own, so it prints as code.",
        true
    ),
    code!(
        "callout.title",
        Warning,
        "A callout has no title, so colour alone carries the finding.",
        true
    ),
    code!(
        "block.source",
        Warning,
        "A chart or table has no source note: directly after it in a report, the `source` of its slide in a deck.",
        false
    ),
    code!(
        "table.title",
        Info,
        "A table has no title or accessible name.",
        false
    ),
    code!(
        "image.context",
        Info,
        "The header image has neither a caption nor a credit.",
        false
    ),
    code!(
        "markdown.heading-id",
        Warning,
        "An explicit heading id is not named by a tab panel and is ignored.",
        true
    ),
    code!(
        "markdown.table-header",
        Warning,
        "A Markdown table repeats a column header, making its columns ambiguous.",
        true
    ),
    code!(
        "table.markdown",
        Info,
        "An inline table cell contains Markdown syntax and is shown as written.",
        false
    ),
    code!(
        "media.captions",
        Info,
        "A video has no captions file.",
        false
    ),
    code!(
        "media.transcript",
        Info,
        "An audio or video block has no transcript file.",
        false
    ),
    code!(
        "markdown.footnote",
        Warning,
        "A footnote reference has no definition and shows as text.",
        true
    ),
    code!(
        "markdown.heading-depth",
        Warning,
        "A sixth-level heading cannot move below the page title and stays at level 6.",
        true
    ),
    code!(
        "markdown.quote",
        Warning,
        "The pull-quote marker is not supported and shows as text.",
        true
    ),
    code!(
        "markdown.wikilink",
        Warning,
        "A wikilink is not supported and its label shows as text.",
        true
    ),
    code!(
        "render.failed",
        Error,
        "The report could not be rendered.",
        false
    ),
    code!(
        "style.sink",
        Error,
        "A style value holds characters the CSS output refuses.",
        false
    ),
    code!(
        "table.total",
        Warning,
        "A table total skips columns it cannot sum.",
        true
    ),
    code!(
        "table.heat",
        Warning,
        "A table column asks for heat but is not all numbers.",
        true
    ),
    code!(
        "table.row-format",
        Warning,
        "Two `rows` rules match one row; the first one formats it.",
        true
    ),
    code!(
        "table.pivot-duplicate",
        Error,
        "A pivot cell gets more than one row while the aggregate is `one`.",
        true
    ),
    code!(
        "table.pivot-total",
        Warning,
        "Pivot totals or subtotals are asked for without an aggregate to total.",
        true
    ),
    code!(
        "table.mark-nothing",
        Warning,
        "A `mark` rule marks no cell.",
        true
    ),
    code!(
        "table.sections-fold",
        Warning,
        "`max_rows` does not fold a table with sections or subtotals.",
        true
    ),
    code!(
        "security.runtime-url",
        Warning,
        "The chart runtime address is not allowed.",
        false
    ),
    code!(
        "tabs.anchor-missing",
        Warning,
        "A tab panel's anchor is not in the body, so the body renders without tabs.",
        false
    ),
    code!(
        "section.anchor-missing",
        Warning,
        "A collapsed section names no top-level heading, so it stays unfolded.",
        false
    ),
    code!(
        "section.heading-interactive",
        Warning,
        "A collapsed section heading contains a link, so the section stays unfolded.",
        false
    ),
    code!(
        "tabs.order",
        Warning,
        "Tab anchors are not distinct and in document order, so the body renders without tabs.",
        false
    ),
    code!(
        "columns.count",
        Warning,
        "Columns hold two to four columns, so these markers stay text and their content renders in one column.",
        true
    ),
    code!(
        "columns.empty",
        Warning,
        "A column holds nothing, so these markers stay text and the content renders in one column.",
        true
    ),
    code!(
        "columns.nested",
        Warning,
        "Columns cannot sit inside a column, so these markers stay text and the content renders in one column.",
        true
    ),
    code!(
        "columns.heading",
        Warning,
        "A column holds a section heading or a tab's start, so these markers stay text and the content renders in one column.",
        true
    ),
    code!(
        "columns.block",
        Warning,
        "A column holds a block that needs the page's width, so these markers stay text and the content renders in one column.",
        true
    ),
    code!(
        "columns.unclosed",
        Warning,
        "A columns or column marker has no closing `:::`, so the markers stay text and the content renders in one column.",
        true
    ),
    code!(
        "columns.stray",
        Warning,
        "A column marker or text sits outside a column, so the markers stay text and the content renders in one column.",
        true
    ),
    code!(
        "columns.widths",
        Warning,
        "The widths name a different number of columns than there are, so the columns are equal.",
        true
    ),
    code!(
        "columns.options",
        Warning,
        "The options after `::: columns` are not a YAML mapping, so the columns take their defaults.",
        true
    ),
    code!(
        "frontmatter.slides",
        Error,
        "A report still sets `slides`, which went when slides became a format of their own; the source renders as a report.",
        true
    ),
    code!(
        "deck.empty",
        Error,
        "A deck has no slide, or a slide has nothing in it.",
        true
    ),
    code!(
        "deck.syntax",
        Error,
        "A line of a deck is not `key: value`, a key stands twice on a slide, or an indent holds a tab.",
        true
    ),
    code!(
        "deck.key",
        Warning,
        "A deck's setup or a slide holds a key the format does not read; it is ignored.",
        true
    ),
    code!(
        "deck.layout",
        Error,
        "The slots of a slide are not one of the nine layouts, or a slide mixes one piece with slots.",
        true
    ),
    code!(
        "deck.piece",
        Error,
        "A slot holds two pieces, a piece that is not text or a chart, metric or table, nothing, or a fenced block in text.",
        true
    ),
    code!(
        "deck.span",
        Error,
        "`cols` or `rows` does not add up to 24, has the wrong number of parts for the layout, or cuts an axis the layout does not.",
        true
    ),
    code!(
        "slides.density",
        Warning,
        "A slide holds more than a slot or its foot shows well: too many words, table rows, title characters or source characters.",
        true
    ),
];

const CODES_AFTER_CHARTS: &[Code] = &[
    // Reports and export.
    code!(
        "report.root.missing",
        Error,
        "No dedicated report folder, or its source is missing.",
        false
    ),
    code!(
        "report.root.invalid",
        Error,
        "The report root or source name is invalid.",
        false
    ),
    code!(
        "report.root.escape",
        Error,
        "A report path escapes the report folder or is ambiguous.",
        false
    ),
    code!(
        "report.root.shared",
        Error,
        "The report folder holds duplicate paths or several .rmd sources.",
        false
    ),
    code!(
        "report.root.unresolved",
        Error,
        "The report folder cannot be inspected.",
        false
    ),
    code!(
        "scrolly.state",
        Warning,
        "A scrollytelling step sets a chart control or option the chart does not have.",
        true
    ),
    code!(
        "sketch.address",
        Error,
        "A brace or line of a sketch names a row or cell that does not exist.",
        true
    ),
    code!(
        "sketch.id-duplicate",
        Error,
        "Two rows or two braces of a sketch share an id.",
        true
    ),
    code!(
        "sketch.size",
        Error,
        "A sketch has more than 8 rows, or a row has no cells or more than 12.",
        true
    ),
    code!(
        "sketch.phone-fit",
        Info,
        "A sketch is wider than a phone's column even with its cells at their narrowest, so it scrolls sideways there.",
        true
    ),
    code!(
        "sketch.link-rows",
        Error,
        "A sketch line joins two cells of one row, rows that are not neighbours, or an empty place.",
        true
    ),
    code!(
        "sketch.group-range",
        Error,
        "A sketch brace spans no run of neighbouring cells, or overlaps another brace over the same row.",
        true
    ),
    code!(
        "sketch.shade-value",
        Warning,
        "A cell of a `shade` row is not a number, so it is drawn without a tint.",
        true
    ),
    code!(
        "chart.print-height",
        Warning,
        "A chart is taller on paper than the share of the page it may take.",
        true
    ),
    code!(
        "report.file-limit",
        Error,
        "One report input exceeds the per-file size limit.",
        false
    ),
    code!(
        "report.input-limit",
        Error,
        "The inputs of one report version exceed the combined size limit, or its publish request exceeds what the server accepts.",
        false
    ),
    code!(
        "report.asset.remote",
        Error,
        "An image, audio, video, poster, header image or Markdown image names a remote address.",
        true
    ),
    code!(
        "report.asset.escape",
        Error,
        "An asset path escapes the report folder.",
        true
    ),
    code!(
        "report.asset.missing",
        Error,
        "An asset is missing from the report folder.",
        false
    ),
    code!(
        "report.output.escape",
        Error,
        "The output path escapes the Rendered folder.",
        false
    ),
    code!(
        "report.output.invalid",
        Error,
        "The output file name is not allowed.",
        false
    ),
    code!(
        "report.output.collision",
        Error,
        "An authored asset collides with a generated output.",
        false
    ),
    code!(
        "report.output.runtime",
        Error,
        "The interactive chart runtime is missing, so the report cannot be exported.",
        false
    ),
    code!(
        "export.browser-missing",
        Error,
        "No Chromium-based browser was found for PDF export.",
        false
    ),
    code!(
        "export.platform",
        Error,
        "PDF export is not supported on this platform.",
        false
    ),
    code!(
        "export.browser-failed",
        Error,
        "The browser failed while printing.",
        false
    ),
    code!(
        "export.settle-timeout",
        Error,
        "The report did not settle before the timeout.",
        false
    ),
    code!(
        "export.image-failed",
        Error,
        "Images could not be decoded for printing.",
        false
    ),
    code!(
        "export.browser-version",
        Warning,
        "The browser is older than the supported Chrome version.",
        false
    ),
    code!(
        "export.photo-unavailable",
        Warning,
        "A photo could not be loaded while printing.",
        false
    ),
    code!(
        "export.font-fallback",
        Warning,
        "Glyphs were drawn in a system font instead of the embedded ones.",
        false
    ),
    code!(
        "export.pdf-untagged",
        Warning,
        "The PDF has no tags or outline.",
        false
    ),
    code!(
        "export.network-blocked",
        Warning,
        "The report requested an address while printing that PDF output does not load.",
        false
    ),
    code!(
        "export.local-link",
        Info,
        "A link to a report file prints as text.",
        false
    ),
    code!(
        "export.font-check",
        Info,
        "The font check did not complete.",
        false
    ),
    code!(
        "export.browser-sandbox",
        Info,
        "Chrome printed with its sandbox off because RichView runs as root.",
        false
    ),
    // Editor.
    code!(
        "resource.resolve",
        Error,
        "A report resource could not be resolved.",
        false
    ),
    code!(
        "authoring.key",
        Warning,
        "A key is not used by the block.",
        false
    ),
    code!(
        "authoring.field",
        Error,
        "A key names a data field that does not exist.",
        false
    ),
];

pub static CODES: &[Code] = &{
    let groups = [CODES_BEFORE_CHARTS, CHART_CODES, CODES_AFTER_CHARTS];
    let mut codes = [CODES_BEFORE_CHARTS[0];
        CODES_BEFORE_CHARTS.len() + CHART_CODES.len() + CODES_AFTER_CHARTS.len()];
    let (mut group, mut at) = (0, 0);
    while group < groups.len() {
        let mut i = 0;
        while i < groups[group].len() {
            codes[at] = groups[group][i];
            i += 1;
            at += 1;
        }
        group += 1;
    }
    codes
};

pub use richview_chart_spec::fixes::{FIXES, fix};
