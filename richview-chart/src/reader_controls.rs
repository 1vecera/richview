//! Reader controls on a chart (FEA-BR-01 to FEA-BR-06, TYP-77). The author declares an ordered
//! list of dimensions a reader can change: `playback` steps through a field's values, `filter`
//! keeps one value of a field, `metric` switches the measured field with its value axis, and
//! `variant` merges a partial chart onto the base. Every state resolves from the authored rows
//! alone into a complete chart: variants apply first, then the other dimensions in author order.
//! The state itself is internal to the report runtime (FEA-BR-07).

use crate::block::ChartBlock;
use crate::layout::{ChartTheme, Fit, Options, Room, layout};
use crate::rows;
use crate::svg::escape;
use crate::time;
use serde_json::{Map, Value};

/// A state ready to lay out: the block, the rows it draws and their indices in the source rows.
#[derive(Debug, Clone)]
pub struct Resolved {
    pub block: ChartBlock,
    pub rows: Vec<Value>,
    pub kept: Vec<usize>,
}

/// Default playback speed in milliseconds per frame (FEA-BR-02).
pub const DEFAULT_SPEED: f64 = 800.0;
/// The most states `check` resolves per chart (FEA-BR-33).
pub const STATE_LIMIT: usize = 1000;
/// The most frames of a playback fitted one by one ([`Controls::frames_fit`]); a longer one is
/// laid out whole.
pub const FRAME_FIT_LIMIT: usize = 120;
/// The most selector states laid out to find the room a plot keeps in all of them
/// ([`Controls::room`]); a chart with more keeps each state's own room.
pub const ROOM_STATES: usize = 48;

/// How a selector shows its options (FEA-BR-06).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Presentation {
    Buttons,
    Dropdown,
}

/// One option a reader can choose: its value as authored and the label readers see.
#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    /// Frames are the field's distinct values; `None` steps through `x` (FEA-BR-02).
    Playback { field: Option<String>, speed: f64 },
    /// One value of a categorical field; with `all`, the first option keeps every row
    /// (FEA-BR-03).
    Filter { field: String, all: bool },
    /// Per option, the measured field and its value-axis fragment (FEA-BR-04).
    Metric {
        fields: Vec<String>,
        axes: Vec<Option<Map<String, Value>>>,
    },
    /// Per option, a partial chart merged key by key onto the base (FEA-BR-05).
    Variant { charts: Vec<Map<String, Value>> },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Control {
    pub id: String,
    pub label: String,
    pub kind: Kind,
    /// The options in display order; a playback's frames.
    pub options: Vec<Choice>,
    pub initial: usize,
    pub presentation: Presentation,
}

impl Control {
    pub fn is_playback(&self) -> bool {
        matches!(self.kind, Kind::Playback { .. })
    }
}

/// The chosen option of each control, in author order.
pub type State = Vec<usize>;

/// A chart's controls, parsed with the frames its rows hold.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Controls {
    pub list: Vec<Control>,
}

fn text(v: &Value, key: &str) -> Option<String> {
    scalar(v.get(key)?)
}

fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::String(s) if !s.trim().is_empty() => Some(s.trim().to_owned()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn presentation(v: &Value) -> Option<Presentation> {
    match v.get("as").and_then(Value::as_str)? {
        "buttons" => Some(Presentation::Buttons),
        "dropdown" => Some(Presentation::Dropdown),
        _ => None,
    }
}

/// A playback's frames: the field's distinct values, ascending when every value is a number or
/// every value a calendar date, in first-appearance order otherwise; rows without a value belong
/// to no frame (FEA-BR-02).
pub fn frames(rows: &[Value], field: &str) -> Vec<String> {
    sorted_frames(rows::distinct(rows, field))
}

fn sorted_frames(values: Vec<String>) -> Vec<String> {
    let numbers: Option<Vec<f64>> = values
        .iter()
        .map(|v| match rows::parse_decimal(v) {
            Some(Ok(n)) => Some(n),
            _ => None,
        })
        .collect();
    let dates: Option<Vec<i64>> = values.iter().map(|v| time::parse_iso(v).map(|(ms, _)| ms)).collect();
    let mut keyed: Vec<(f64, String)> = match (numbers, dates) {
        (Some(n), _) => n.into_iter().zip(values).collect(),
        (None, Some(d)) => d.into_iter().map(|ms| ms as f64).zip(values).collect(),
        (None, None) => return values,
    };
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
    keyed.into_iter().map(|(_, v)| v).collect()
}

/// Merge a partial chart onto `chart` key by key; `controls` is never replaced (FEA-BR-05).
fn merge(chart: &mut Value, part: &Map<String, Value>) {
    if let Some(base) = chart.as_object_mut() {
        for (k, v) in part {
            if k != "controls" {
                base.insert(k.clone(), v.clone());
            }
        }
    }
}

/// The value-axis keys a metric option's fragment carries (T-CHART-AXES).
const AXIS_KEYS: [&str; 5] = ["label", "unit", "format", "min", "max"];

impl Controls {
    /// Read `chart.controls`; `rows` give playback its frames. A dimension that cannot be read
    /// is left out here: validation reports it at its source line.
    pub fn parse(chart: &Value, rows: &[Value]) -> Controls {
        Self::parse_with(chart, |field| frames(rows, field))
    }

    /// Parse the same controls from a typed column view.
    pub fn parse_columns(chart: &Value, columns: &crate::columns::View<'_>) -> Controls {
        Self::parse_with(chart, |field| {
            let mut seen = std::collections::BTreeSet::new();
            let values = (0..columns.len())
                .filter_map(|i| rows::text_value(&columns.cell(i, field)))
                .filter(|v| seen.insert(v.clone()))
                .collect();
            sorted_frames(values)
        })
    }

    fn parse_with(chart: &Value, frames_for: impl Fn(&str) -> Vec<String>) -> Controls {
        let Some(list) = chart.get("controls").and_then(Value::as_array) else {
            return Controls::default();
        };
        let x = chart.pointer("/encoding/x").and_then(Value::as_str).map(str::to_owned);
        let mut out = Vec::new();
        let mut selectors = 0;
        for (i, dim) in list.iter().enumerate() {
            let id = text(dim, "id").unwrap_or_else(|| format!("control-{}", i + 1));
            let initial_value = text(dim, "initial");
            let choices = |items: &[Value]| -> Vec<Choice> {
                items
                    .iter()
                    .filter_map(|o| match o {
                        Value::Object(_) => {
                            let value = text(o, "value")?;
                            let label = text(o, "label").unwrap_or_else(|| value.clone());
                            Some(Choice { value, label })
                        }
                        other => {
                            let value = scalar(other)?;
                            Some(Choice {
                                label: value.clone(),
                                value,
                            })
                        }
                    })
                    .collect()
            };
            let items = dim
                .get("options")
                .and_then(Value::as_array)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            let (kind, options, default_label) = match dim.get("kind").and_then(Value::as_str) {
                Some("playback") => {
                    let field = text(dim, "field");
                    let Some(over) = field.clone().or_else(|| x.clone()) else {
                        continue;
                    };
                    let options = frames_for(&over)
                        .into_iter()
                        .map(|v| Choice {
                            label: v.clone(),
                            value: v,
                        })
                        .collect();
                    let speed = dim
                        .get("speed")
                        .and_then(Value::as_f64)
                        .filter(|s| s.is_finite() && *s > 0.0)
                        .unwrap_or(DEFAULT_SPEED);
                    (Kind::Playback { field, speed }, options, over)
                }
                Some("filter") => {
                    let Some(field) = text(dim, "field") else {
                        continue;
                    };
                    let mut options = choices(items);
                    let all = text(dim, "all");
                    if let Some(label) = &all {
                        options.insert(
                            0,
                            Choice {
                                value: String::new(),
                                label: label.clone(),
                            },
                        );
                    }
                    (
                        Kind::Filter {
                            field: field.clone(),
                            all: all.is_some(),
                        },
                        options,
                        field,
                    )
                }
                Some("metric") => {
                    let fields = items.iter().filter_map(|o| text(o, "field")).collect::<Vec<_>>();
                    if fields.len() != items.len() {
                        continue;
                    }
                    let axes = items
                        .iter()
                        .map(|o| o.get("axis").and_then(Value::as_object).cloned())
                        .collect();
                    (Kind::Metric { fields, axes }, choices(items), "Measure".to_owned())
                }
                Some("variant") => {
                    let charts: Vec<Map<String, Value>> = items
                        .iter()
                        .filter_map(|o| o.get("chart").and_then(Value::as_object).cloned())
                        .collect();
                    if charts.len() != items.len() {
                        continue;
                    }
                    (Kind::Variant { charts }, choices(items), "View".to_owned())
                }
                _ => continue,
            };
            if options.is_empty() {
                continue;
            }
            let playback = matches!(kind, Kind::Playback { .. });
            let initial = initial_value
                .and_then(|v| options.iter().position(|o| o.value == v))
                .unwrap_or(if playback { options.len() - 1 } else { 0 });
            // Playback has its own chrome; the first selector is buttons, the rest dropdowns
            // unless `as` says otherwise (FEA-BR-06).
            let presentation = presentation(dim).unwrap_or(if playback || selectors == 0 {
                Presentation::Buttons
            } else {
                Presentation::Dropdown
            });
            if !playback {
                selectors += 1;
            }
            out.push(Control {
                id,
                label: text(dim, "label").unwrap_or(default_label),
                kind,
                options,
                initial,
                presentation,
            });
        }
        Controls { list: out }
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// Whether every variant retains a line painter, including states beyond the check limit.
    pub fn keeps_line_type(&self) -> bool {
        self.list.iter().all(|control| match &control.kind {
            Kind::Variant { charts } => charts
                .iter()
                .all(|chart| chart.get("type").is_none_or(|kind| kind.as_str() == Some("line"))),
            _ => true,
        })
    }

    pub fn initial(&self) -> State {
        self.list.iter().map(|c| c.initial).collect()
    }

    /// The playback control's index, if the chart has one.
    pub fn playback(&self) -> Option<usize> {
        self.list.iter().position(Control::is_playback)
    }

    /// The chart without rows for the selector state alone: the chosen variant merged in and the
    /// chosen metric swapped in (FEA-BR-04, FEA-BR-05).
    pub fn view(&self, chart: &Value, state: &State) -> Value {
        let mut out = chart.clone();
        for (control, &chosen) in self.list.iter().zip(state) {
            if let Kind::Variant { charts } = &control.kind
                && let Some(part) = charts.get(chosen)
            {
                merge(&mut out, part);
            }
        }
        for (control, &chosen) in self.list.iter().zip(state) {
            if let Kind::Metric { fields, axes } = &control.kind
                && let Some(field) = fields.get(chosen)
            {
                if !out.get("encoding").is_some_and(Value::is_object) {
                    out["encoding"] = Value::Object(Map::new());
                }
                out["encoding"]["y"] = Value::String(field.clone());
                if !out.get("axes").is_some_and(Value::is_object) {
                    out["axes"] = Value::Object(Map::new());
                }
                if !out["axes"].get("y").is_some_and(Value::is_object) {
                    out["axes"]["y"] = Value::Object(Map::new());
                }
                // The whole fragment travels with the option: plotted values, ticks, axis
                // title and readouts change together.
                let y = out["axes"]["y"].as_object_mut().expect("axis object");
                for key in AXIS_KEYS {
                    y.remove(key);
                }
                if let Some(Some(fragment)) = axes.get(chosen) {
                    for (k, v) in fragment {
                        if AXIS_KEYS.contains(&k.as_str()) {
                            y.insert(k.clone(), v.clone());
                        }
                    }
                }
            }
        }
        out
    }

    /// Every distinct view the selectors can produce: each variant with each metric, for core to
    /// embed the fields and precision every state needs.
    pub fn views(&self, chart: &Value) -> Vec<Value> {
        let shaping: Vec<usize> = self
            .list
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.kind, Kind::Metric { .. } | Kind::Variant { .. }))
            .map(|(i, _)| i)
            .collect();
        let mut state = self.initial();
        let mut out = Vec::new();
        let counts: Vec<usize> = shaping.iter().map(|&i| self.list[i].options.len()).collect();
        let total: usize = counts.iter().product();
        for n in 0..total.min(STATE_LIMIT) {
            let mut rest = n;
            for (k, &i) in shaping.iter().enumerate() {
                state[i] = rest % counts[k];
                rest /= counts[k];
            }
            out.push(self.view(chart, &state));
        }
        out
    }

    /// The fields the controls themselves read: playback and filter fields and every metric's
    /// field.
    pub fn fields(&self, chart: &Value) -> Vec<String> {
        let mut out = Vec::new();
        for c in &self.list {
            match &c.kind {
                Kind::Playback { field, .. } => {
                    if let Some(f) = field
                        .clone()
                        .or_else(|| chart.pointer("/encoding/x").and_then(Value::as_str).map(str::to_owned))
                    {
                        out.push(f);
                    }
                }
                Kind::Filter { field, .. } => out.push(field.clone()),
                Kind::Metric { fields, .. } => out.extend(fields.iter().cloned()),
                Kind::Variant { .. } => {}
            }
        }
        out
    }

    /// Resolve a state: the chart to lay out and the indices of the rows it shows. With
    /// `all_frames`, playback keeps every frame, which is what the axes fit to (FEA-BR-31).
    pub fn resolve(&self, chart: &Value, rows: &[Value], state: &State, all_frames: bool) -> (Value, Vec<usize>) {
        self.resolve_with(chart, rows.len(), state, all_frames, |i, field| {
            rows::text(&rows[i], field)
        })
    }

    /// Resolve a state to indices without constructing row objects.
    pub fn resolve_columns(
        &self,
        chart: &Value,
        columns: &crate::columns::View<'_>,
        state: &State,
        all_frames: bool,
    ) -> (Value, Vec<usize>) {
        self.resolve_with(chart, columns.len(), state, all_frames, |i, field| {
            rows::text_value(&columns.cell(i, field))
        })
    }

    fn resolve_with(
        &self,
        chart: &Value,
        len: usize,
        state: &State,
        all_frames: bool,
        text_at: impl Fn(usize, &str) -> Option<String>,
    ) -> (Value, Vec<usize>) {
        let view = self.view(chart, state);
        let mut keep: Vec<usize> = (0..len).collect();
        let kind = view.get("type").and_then(Value::as_str).unwrap_or_default();
        let x = view.pointer("/encoding/x").and_then(Value::as_str);
        for (control, &chosen) in self.list.iter().zip(state) {
            match &control.kind {
                Kind::Filter { field, all } => {
                    if *all && chosen == 0 {
                        continue;
                    }
                    let Some(option) = control.options.get(chosen) else {
                        continue;
                    };
                    keep.retain(|&i| text_at(i, field).as_deref() == Some(option.value.as_str()));
                }
                Kind::Playback { field, .. } => {
                    let Some(over) = field.as_deref().or(x) else {
                        continue;
                    };
                    let index =
                        |row: usize| text_at(row, over).and_then(|t| control.options.iter().position(|o| o.value == t));
                    if all_frames {
                        keep.retain(|&i| index(i).is_some());
                        continue;
                    }
                    // Lines and areas over their own x reveal the series up to the frame; other
                    // charts show the frame's rows (FEA-BR-02).
                    let reveal = matches!(kind, "line" | "area") && Some(over) == x;
                    keep.retain(|&i| match index(i) {
                        Some(k) if reveal => k <= chosen,
                        Some(k) => k == chosen,
                        None => false,
                    });
                }
                Kind::Metric { .. } | Kind::Variant { .. } => {}
            }
        }
        (view, keep)
    }

    /// Resolve the chart block and selected source indices over typed columns.
    pub fn chart_columns(&self, chart: &Value, columns: &crate::columns::View<'_>, state: &State) -> Option<Resolved> {
        let (view, kept) = self.resolve_columns(chart, columns, state, false);
        Some(Resolved {
            block: ChartBlock::from_value(&view)?,
            rows: Vec::new(),
            kept,
        })
    }

    /// Compute the same palette and playback fits without materializing row objects.
    pub fn options_columns(
        &self,
        chart: &Value,
        columns: &crate::columns::View<'_>,
        state: &State,
        theme: &ChartTheme,
        base: &Options,
    ) -> Options {
        use crate::layout::{Prepared, layout_columns_prepared_reusing};
        let mut opts = base.clone();
        let Some(block) = ChartBlock::from_value(&self.view(chart, state)) else {
            return opts;
        };
        let draw = |view: &crate::columns::View<'_>, opts: &Options| {
            layout_columns_prepared_reusing(&block, view, theme, opts, &Prepared::default(), Vec::new())
        };
        let everything = draw(columns, base);
        for s in &everything.series {
            if !opts.colors.iter().any(|(k, _)| *k == s.key) {
                opts.colors.push((s.key.clone(), s.slot + 1));
            }
        }
        if let Some(k) = self.playback() {
            let mut fit = self.frames_fit(chart, state, |at, all| {
                let (_, kept) = self.resolve_columns(chart, columns, at, all);
                let subset = crate::columns::View {
                    kept: Some(&kept),
                    ..*columns
                };
                draw(&subset, &opts).fit
            });
            fit.names.clear();
            opts.fit = Some(fit);
            let mut opening = state.clone();
            if let (Some(frame), Some(c)) = (opening.get_mut(k), self.list.get(k)) {
                *frame = c.initial;
            }
            let (_, shown) = self.resolve_columns(chart, columns, &opening, false);
            let subset = crate::columns::View {
                kept: Some(&shown),
                ..*columns
            };
            let names = draw(&subset, &opts).fit.names;
            if let Some(fit) = &mut opts.fit {
                fit.names = names;
            }
        }
        opts
    }

    /// The extents a playback's scales cover: those of every frame (FEA-BR-31). Frames that are
    /// rows of their own, the way a bar chart or a scatter plays, are fitted one by one and the
    /// extents joined: laid out together, the rows of every frame can fail to draw (a bar's slot
    /// holding a row for each frame) or draw another chart, and the axes would refit on every
    /// frame. A line or area played over its own x is the whole chart at its last frame, so
    /// `fit_of(state, true)` lays out every row at once, as it does for a playback of more than
    /// [`FRAME_FIT_LIMIT`] frames.
    fn frames_fit(&self, chart: &Value, state: &State, mut fit_of: impl FnMut(&State, bool) -> Fit) -> Fit {
        let Some(k) = self.playback() else {
            return fit_of(state, true);
        };
        let view = self.view(chart, state);
        let kind = view.get("type").and_then(Value::as_str).unwrap_or_default();
        let x = view.pointer("/encoding/x").and_then(Value::as_str);
        let control = &self.list[k];
        let over = match &control.kind {
            Kind::Playback { field, .. } => field.as_deref().or(x),
            _ => None,
        };
        let revealed = matches!(kind, "line" | "area") && over == x;
        let frames = control.options.len();
        if revealed || frames > FRAME_FIT_LIMIT {
            return fit_of(state, true);
        }
        (0..frames)
            .map(|frame| {
                let mut at = state.clone();
                at[k] = frame;
                fit_of(&at, false)
            })
            .reduce(Fit::union)
            .unwrap_or_default()
    }

    /// The states a reader can choose between with the selectors, each at its playback's first
    /// frame (a playback's frames already share their scales, FEA-BR-31); `None` when there is
    /// only one, or more than [`ROOM_STATES`].
    fn selector_states(&self) -> Option<Vec<State>> {
        let (all, total) = self.states(STATE_LIMIT);
        if total > STATE_LIMIT {
            return None;
        }
        let mut states: Vec<State> = Vec::new();
        for state in all {
            let selectors = self.selectors(&state);
            if !states.contains(&selectors) {
                states.push(selectors);
            }
            if states.len() > ROOM_STATES {
                return None;
            }
        }
        (states.len() > 1).then_some(states)
    }

    /// The room the plot keeps on each side so it stands still whichever state the reader
    /// chooses: the most any selector state needs, laid out at `base.width` (Daniel, 4 December
    /// 2026: "all of the charts should be constant"). `None` for a chart with one state or
    /// more than [`ROOM_STATES`], whose states each keep their own room.
    pub fn room(&self, chart: &Value, rows: &[Value], theme: &ChartTheme, base: &Options) -> Option<Room> {
        let base = Options {
            room: None,
            ..base.clone()
        };
        let states = self.selector_states()?;
        Room::widest(states.iter().filter_map(|state| {
            let opts = self.options(chart, rows, state, theme, &base);
            let resolved = self.chart(chart, rows, state)?;
            Some(layout(&resolved.block, &resolved.rows, theme, &opts))
        }))
    }

    /// [`Controls::room`] over typed columns.
    pub fn room_columns(
        &self,
        chart: &Value,
        columns: &crate::columns::View<'_>,
        theme: &ChartTheme,
        base: &Options,
    ) -> Option<Room> {
        use crate::layout::{Prepared, layout_columns_prepared_reusing};
        let base = Options {
            room: None,
            ..base.clone()
        };
        let states = self.selector_states()?;
        Room::widest(states.iter().filter_map(|state| {
            let opts = self.options_columns(chart, columns, state, theme, &base);
            let resolved = self.chart_columns(chart, columns, state)?;
            let subset = crate::columns::View {
                kept: Some(&resolved.kept),
                ..*columns
            };
            Some(layout_columns_prepared_reusing(
                &resolved.block,
                &subset,
                theme,
                &opts,
                &Prepared::default(),
                Vec::new(),
            ))
        }))
    }

    /// The state as the engine draws it; `None` when the chosen view is not a chart.
    pub fn chart(&self, chart: &Value, rows: &[Value], state: &State) -> Option<Resolved> {
        let (view, kept) = self.resolve(chart, rows, state, false);
        let block = ChartBlock::from_value(&view)?;
        Some(Resolved {
            block,
            rows: kept.iter().map(|&i| rows[i].clone()).collect(),
            kept,
        })
    }

    /// Options for laying out `state`: series keep their palette slots from every row of the
    /// chosen view (FEA-BR-03), and a playback fits its scales to every frame under the other
    /// controls (FEA-BR-31). The result depends only on the selectors, so a host computes it
    /// once per selector change, not per frame.
    pub fn options(&self, chart: &Value, rows: &[Value], state: &State, theme: &ChartTheme, base: &Options) -> Options {
        let mut opts = base.clone();
        let view = self.view(chart, state);
        let Some(block) = ChartBlock::from_value(&view) else {
            return opts;
        };
        let everything = layout(&block, rows, theme, base);
        for s in &everything.series {
            if !opts.colors.iter().any(|(k, _)| *k == s.key) {
                opts.colors.push((s.key.clone(), s.slot + 1));
            }
        }
        if let Some(k) = self.playback() {
            let mut fit = self.frames_fit(chart, state, |at, all| {
                let (_, kept) = self.resolve(chart, rows, at, all);
                let shown: Vec<Value> = kept.iter().map(|&i| rows[i].clone()).collect();
                layout(&block, &shown, theme, &opts).fit
            });
            fit.names.clear();
            opts.fit = Some(fit);
            // Every frame names the points the opening frame names, so a name moves with its
            // point through the playback instead of blinking between points (FEA-CH-28).
            let mut opening = state.clone();
            if let (Some(frame), Some(c)) = (opening.get_mut(k), self.list.get(k)) {
                *frame = c.initial;
            }
            let (_, shown) = self.resolve(chart, rows, &opening, false);
            let shown: Vec<Value> = shown.iter().map(|&i| rows[i].clone()).collect();
            let names = layout(&block, &shown, theme, &opts).fit.names;
            if let Some(fit) = &mut opts.fit {
                fit.names = names;
            }
        }
        opts
    }

    /// The selector state of `state`: its playback at the first frame, a cache key for
    /// [`Controls::options`].
    pub fn selectors(&self, state: &State) -> State {
        self.list
            .iter()
            .zip(state)
            .map(|(c, &i)| if c.is_playback() { 0 } else { i })
            .collect()
    }

    /// Every reachable state, at most `limit`, and how many exist (FEA-BR-33).
    pub fn states(&self, limit: usize) -> (Vec<State>, usize) {
        let counts: Vec<usize> = self.list.iter().map(|c| c.options.len()).collect();
        let total = counts
            .iter()
            .try_fold(1usize, |n, &c| n.checked_mul(c))
            .unwrap_or(usize::MAX);
        let mut out = Vec::new();
        for n in 0..total.min(limit) {
            let mut rest = n;
            out.push(
                counts
                    .iter()
                    .map(|&c| {
                        let v = rest % c;
                        rest /= c;
                        v
                    })
                    .collect(),
            );
        }
        (out, total)
    }

    /// The state in a few words for titles: the chosen options, e.g. "2000, Europe"
    /// (FEA-BR-32).
    pub fn name(&self, state: &State) -> String {
        self.list
            .iter()
            .zip(state)
            .filter_map(|(c, &i)| c.options.get(i).map(|o| o.label.as_str()))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The state with each control named, for diagnostics: "Year: 2000 · View: Bars"
    /// (FEA-BR-33).
    pub fn describe(&self, state: &State) -> String {
        self.list
            .iter()
            .zip(state)
            .filter_map(|(c, &i)| c.options.get(i).map(|o| format!("{}: {}", c.label, o.label)))
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// The control row above the plot (FEA-BR-06, FEA-BR-34). Core reserves it with the initial
    /// state, inert until the runtime wires it, so mounting moves nothing (FEA-CH-64).
    pub fn html(&self, state: &State, id: &str) -> String {
        let mut out = String::from(
            "<div class=\"rv-chart__controls\" role=\"group\" aria-label=\"Chart controls\" data-rv-pending inert>",
        );
        for (k, (c, &chosen)) in self.list.iter().zip(state).enumerate() {
            let label_id = format!("{id}-control-{k}");
            let label = escape(&c.label);
            let current = c.options.get(chosen).map(|o| escape(&o.label)).unwrap_or_default();
            if c.is_playback() {
                let width = c.options.iter().map(|o| o.label.chars().count()).max().unwrap_or(1);
                out.push_str(&format!(
                    "<div class=\"rv-chart__control rv-chart__playback\" role=\"group\" aria-labelledby=\"{label_id}\" data-rv-control=\"{k}\"><span class=\"rv-chart__control-label\" id=\"{label_id}\">{label}</span>{}{}{}<input type=\"range\" class=\"rv-chart__scrubber\" min=\"0\" max=\"{}\" step=\"1\" value=\"{chosen}\" aria-labelledby=\"{label_id}\" aria-valuetext=\"{current}\"><output class=\"rv-chart__frame-value\" aria-live=\"polite\" style=\"min-width:{width}ch\">{current}</output></div>",
                    control_button("previous", &format!("Previous {}", c.label), false),
                    control_button("play", "Play", true),
                    control_button("next", &format!("Next {}", c.label), false),
                    c.options.len().saturating_sub(1),
                ));
                continue;
            }
            match c.presentation {
                Presentation::Buttons => {
                    out.push_str(&format!(
                        "<div class=\"rv-chart__control\" role=\"group\" aria-labelledby=\"{label_id}\" data-rv-control=\"{k}\"><span class=\"rv-chart__control-label\" id=\"{label_id}\">{label}</span>"
                    ));
                    for (i, o) in c.options.iter().enumerate() {
                        out.push_str(&format!(
                            "<button type=\"button\" class=\"rv-chart__option\" data-rv-option=\"{i}\" aria-pressed=\"{}\">{}</button>",
                            i == chosen,
                            escape(&o.label)
                        ));
                    }
                    out.push_str("</div>");
                }
                Presentation::Dropdown => {
                    out.push_str(&format!(
                        "<label class=\"rv-chart__control\" data-rv-control=\"{k}\"><span class=\"rv-chart__control-label\">{label}</span><select class=\"rv-chart__select\">"
                    ));
                    for (i, o) in c.options.iter().enumerate() {
                        out.push_str(&format!(
                            "<option value=\"{i}\"{}>{}</option>",
                            if i == chosen { " selected" } else { "" },
                            escape(&o.label)
                        ));
                    }
                    out.push_str("</select></label>");
                }
            }
        }
        out.push_str("</div>");
        out
    }
}

/// A 16-unit icon for a playback button; play carries the pause shape too, shown while playing.
fn control_button(kind: &str, label: &str, toggle: bool) -> String {
    let path = match kind {
        "previous" => "M10 3.5 5.5 8l4.5 4.5",
        "next" => "M6 3.5 10.5 8 6 12.5",
        _ => "M5 3v10l8-5z",
    };
    let pause = if toggle {
        "<path class=\"rv-chart__pause\" d=\"M5 3h2v10H5zM9 3h2v10H9z\" fill=\"currentColor\" stroke=\"none\"/>"
    } else {
        ""
    };
    let fill = if kind == "play" {
        " class=\"rv-chart__play-shape\" fill=\"currentColor\" stroke=\"none\""
    } else {
        ""
    };
    format!(
        "<button type=\"button\" class=\"rv-chart__control-button rv-chart__control-button--{kind}\" aria-label=\"{}\"{}><svg viewBox=\"0 0 16 16\" aria-hidden=\"true\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"{path}\"{fill}/>{pause}</svg></button>",
        escape(label),
        if toggle { " aria-pressed=\"false\"" } else { "" },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A bar chart whose two measures label their axis in very different widths, as the
    /// two-tower report's hit rate (percent) and NDCG (small decimals) do.
    fn measures(orientation: &str) -> (Value, Vec<Value>) {
        let chart = json!({
            "type": "bar", "title": "T",
            "encoding": {"x": "depth", "y": "share", "color": "model"},
            "style": {"orientation": orientation},
            "axes": {"y": {"label": "Share", "format": "percent"}},
            "controls": [
                {"kind": "filter", "id": "list", "field": "list", "label": "List",
                 "options": ["unseen", "all"]},
                {"kind": "metric", "id": "measure", "label": "Measure", "options": [
                    {"value": "share", "label": "Share", "field": "share",
                     "axis": {"label": "Share", "format": "percent"}},
                    {"value": "count", "label": "Count", "field": "count",
                     "axis": {"label": "Count of viewers in the test days"}}]}
            ]
        });
        let mut rows = Vec::new();
        for (list, scale) in [("unseen", 1.0_f64), ("all", 9.0)] {
            for (i, depth) in ["top 10", "top 100"].iter().enumerate() {
                for (j, model) in ["popular", "corrected"].iter().enumerate() {
                    let k = (i * 2 + j + 1) as f64;
                    rows.push(json!({"list": list, "depth": depth, "model": model,
                        "share": 0.02 * k * scale.min(4.0), "count": 1250.0 * k * scale * scale}));
                }
            }
        }
        (chart, rows)
    }

    #[test]
    fn a_plot_stands_still_in_every_state_its_controls_reach() {
        for orientation in ["vertical", "horizontal", "combo"] {
            let (chart, rows) = if orientation == "combo" {
                // A combo's bars and line keep an axis each, the right one laid out apart.
                let (mut chart, mut rows) = measures("vertical");
                chart["type"] = json!("combo");
                chart["encoding"] = json!({"x": "depth", "y": "share", "line": "life"});
                chart["style"] = json!({"ratio": "2:1"});
                rows.retain(|row| row["model"] == "popular");
                for (i, row) in rows.iter_mut().enumerate() {
                    row["life"] = json!(60.0 + i as f64);
                }
                (chart, rows)
            } else {
                measures(orientation)
            };
            let controls = Controls::parse(&chart, &rows);
            let theme = ChartTheme::default();
            let base = Options {
                width: 640.0,
                ..Options::default()
            };
            let room = controls.room(&chart, &rows, &theme, &base);
            assert!(room.is_some(), "{orientation}: four states share a room");
            let plots = |room: Option<Room>| -> Vec<crate::geometry::Rect> {
                let (states, _) = controls.states(STATE_LIMIT);
                states
                    .iter()
                    .map(|state| {
                        let opts = Options {
                            room,
                            ..controls.options(&chart, &rows, state, &theme, &base)
                        };
                        let resolved = controls.chart(&chart, &rows, state).unwrap();
                        layout(&resolved.block, &resolved.rows, &theme, &opts).panels[0].plot
                    })
                    .collect()
            };
            // Without the room the plot moves with the axis labels: the case this guards.
            let alone = plots(None);
            assert!(
                alone.iter().any(|p| p != &alone[0]),
                "{orientation}: the fixture's states need different room: {alone:?}"
            );
            // With it, 0 px of movement in any state.
            let still = plots(room);
            for plot in &still {
                assert_eq!(plot, &still[0], "{orientation}: {still:?}");
            }
        }
    }

    fn gapminder() -> (Value, Vec<Value>) {
        let chart = json!({
            "type": "scatter",
            "encoding": {"x": "income", "y": "life", "size": "pop", "color": "region"},
            "controls": [
                {"kind": "playback", "id": "year", "field": "year", "label": "Year", "initial": "2000"},
                {"kind": "filter", "id": "region", "field": "region", "label": "Region",
                 "options": ["Europe", "Asia"], "all": "World"}
            ]
        });
        let rows = vec![
            json!({"year": "2000", "region": "Europe", "income": 22000, "life": 78, "pop": 5}),
            json!({"year": "1960", "region": "Europe", "income": 8000, "life": 70, "pop": 4}),
            json!({"year": "1960", "region": "Asia", "income": 2000, "life": 55, "pop": 17}),
            json!({"year": "2000", "region": "Asia", "income": 9000, "life": 72, "pop": 37}),
            json!({"year": null, "region": "Asia", "income": 1, "life": 1, "pop": 1}),
        ];
        (chart, rows)
    }

    #[test]
    fn frames_sort_numbers_and_dates_and_keep_text_in_source_order() {
        let rows = |vals: &[&str]| vals.iter().map(|v| json!({"f": v})).collect::<Vec<_>>();
        assert_eq!(
            frames(&rows(&["2000", "1960", "1980", "1960"]), "f"),
            ["1960", "1980", "2000"]
        );
        assert_eq!(
            frames(&rows(&["2020-04-01", "2020-01-01"]), "f"),
            ["2020-01-01", "2020-04-01"]
        );
        assert_eq!(frames(&rows(&["late", "early", "late"]), "f"), ["late", "early"]);
        let mut with_gap = rows(&["2", "1"]);
        with_gap.push(json!({"f": null}));
        assert_eq!(
            frames(&with_gap, "f"),
            ["1", "2"],
            "a row without a value is in no frame"
        );
    }

    #[test]
    fn a_state_is_the_frame_and_the_filter_together() {
        let (chart, rows) = gapminder();
        let c = Controls::parse(&chart, &rows);
        assert_eq!(c.list[0].options.len(), 2);
        assert_eq!(c.list[1].options[0].label, "World", "the all option leads");
        let initial = c.initial();
        assert_eq!(initial, [1, 0], "the authored frame, the first option");
        assert_eq!(c.resolve(&chart, &rows, &initial, false).1, [0, 3]);
        assert_eq!(c.resolve(&chart, &rows, &vec![1, 2], false).1, [3]);
        assert_eq!(c.resolve(&chart, &rows, &vec![0, 1], false).1, [1]);
        // Axes fit every frame under the current filter, never the row without a frame.
        assert_eq!(c.resolve(&chart, &rows, &vec![0, 2], true).1, [2, 3]);
        assert_eq!(c.name(&vec![1, 2]), "2000, Asia");
        assert_eq!(c.describe(&vec![1, 2]), "Year: 2000 · Region: Asia");
    }

    #[test]
    fn lines_over_their_own_x_reveal_up_to_the_frame() {
        let chart = json!({"type": "line", "encoding": {"x": "q", "y": "v"},
            "controls": [{"kind": "playback", "id": "q"}]});
        let rows: Vec<Value> = ["2020-01-01", "2020-04-01", "2020-07-01"]
            .iter()
            .map(|q| json!({"q": q, "v": 1}))
            .collect();
        let c = Controls::parse(&chart, &rows);
        assert_eq!(c.initial(), [2], "without `initial` the last frame");
        assert_eq!(c.resolve(&chart, &rows, &vec![1], false).1, [0, 1]);
        assert_eq!(c.list[0].label, "q");
    }

    #[test]
    fn a_metric_swaps_the_field_and_the_whole_axis_fragment() {
        let chart = json!({"type": "line", "encoding": {"x": "q", "y": "abs"},
        "axes": {"y": {"label": "Indicator", "unit": "units", "min": 0}},
        "controls": [{"kind": "metric", "id": "m", "options": [
            {"value": "abs", "label": "Absolute", "field": "abs", "axis": {"label": "Indicator", "unit": "units"}},
            {"value": "idx", "label": "Index", "field": "idx", "axis": {"label": "Indexed", "format": "number"}}
        ]}]});
        let c = Controls::parse(&chart, &[]);
        let view = c.view(&chart, &vec![1]);
        assert_eq!(view["encoding"]["y"], "idx");
        assert_eq!(view["axes"]["y"], json!({"label": "Indexed", "format": "number"}));
        assert_eq!(c.fields(&chart), ["abs", "idx"]);
        assert_eq!(c.views(&chart).len(), 2);
    }

    #[test]
    fn a_variant_merges_first_and_never_replaces_controls() {
        let chart = json!({"type": "bar", "title": "T", "encoding": {"x": "c", "y": "v"},
        "controls": [
            {"kind": "variant", "id": "view", "options": [
                {"value": "bars", "label": "Bars", "chart": {}},
                {"value": "pie", "label": "Share", "chart": {"type": "pie", "controls": []}}
            ]},
            {"kind": "filter", "id": "g", "field": "g", "options": ["a", "b"]}
        ]});
        let c = Controls::parse(&chart, &[]);
        assert_eq!(c.list[0].presentation, Presentation::Buttons);
        assert_eq!(c.list[1].presentation, Presentation::Dropdown, "the second selector");
        let view = c.view(&chart, &vec![1, 0]);
        assert_eq!(view["type"], "pie");
        assert_eq!(view["controls"].as_array().unwrap().len(), 2);
        let (states, total) = c.states(STATE_LIMIT);
        assert_eq!((states.len(), total), (4, 4));
        assert_eq!(c.states(3).0.len(), 3);
    }

    #[test]
    fn every_frame_names_the_points_its_opening_frame_names() {
        let chart = json!({"type": "scatter", "encoding": {"x": "x", "y": "y", "label": "name"},
            "controls": [{"kind": "playback", "id": "year", "field": "year", "label": "Year"}]});
        // Each frame's extremes are other countries: A to D in 2000, E to H in 1960.
        let at = [
            ("A", [1, 5], [5, 5]),
            ("B", [9, 5], [5, 6]),
            ("C", [5, 9], [6, 5]),
            ("D", [5, 1], [4, 5]),
            ("E", [4, 4], [1, 5]),
            ("F", [6, 6], [9, 5]),
            ("G", [4, 6], [5, 9]),
            ("H", [6, 4], [5, 1]),
        ];
        let rows: Vec<Value> = at
            .iter()
            .flat_map(|(name, late, early)| {
                [
                    json!({"year": "2000", "name": name, "x": late[0], "y": late[1]}),
                    json!({"year": "1960", "name": name, "x": early[0], "y": early[1]}),
                ]
            })
            .collect();
        let c = Controls::parse(&chart, &rows);
        let theme = ChartTheme::default();
        let base = Options {
            width: 640.0,
            ..Options::default()
        };
        let opening = c.initial();
        let opts = c.options(&chart, &rows, &opening, &theme, &base);
        let kept = opts.fit.as_ref().map(|f| f.names.clone()).unwrap_or_default();
        assert!(
            ["A", "B", "C", "D"].iter().all(|n| kept.iter().any(|k| k == n)),
            "{kept:?}"
        );
        let names = |frame: usize| -> Vec<String> {
            let r = c.chart(&chart, &rows, &vec![frame]).unwrap();
            layout(&r.block, &r.rows, &theme, &opts)
                .items()
                .filter_map(|i| match i {
                    crate::geometry::Item::Text(t) if t.role == crate::geometry::Role::Label => Some(t.text.clone()),
                    _ => None,
                })
                .collect()
        };
        let (early, late) = (names(0), names(1));
        assert!(
            !early.is_empty() && early.iter().all(|n| kept.contains(n)),
            "1960 keeps the names: {early:?}"
        );
        assert!(late.iter().all(|n| kept.contains(n)), "{late:?}");
    }

    #[test]
    fn frames_share_axes_sizes_and_colours() {
        let (chart, rows) = gapminder();
        let c = Controls::parse(&chart, &rows);
        let theme = ChartTheme::default();
        let base = Options {
            width: 640.0,
            ..Options::default()
        };
        let state = vec![0, 0];
        let opts = c.options(&chart, &rows, &state, &theme, &base);
        let fit = opts.fit.clone().expect("a playback fits");
        assert_eq!(fit.x, Some([2000.0, 22000.0]), "income over both frames");
        assert_eq!(fit.size, Some(37.0));
        assert!(
            fit.size_min.is_some_and(|m| m > 0.0 && m <= 37.0),
            "the key's low end spans every frame"
        );
        let at = |frame: usize| {
            let r = c.chart(&chart, &rows, &vec![frame, 0]).unwrap();
            let g = layout(&r.block, &r.rows, &theme, &opts);
            let ticks: Vec<String> = g
                .items()
                .filter_map(|i| match i {
                    crate::geometry::Item::Text(t) if t.role == crate::geometry::Role::AxisLabel => {
                        Some(t.text.clone())
                    }
                    _ => None,
                })
                .collect();
            let colours: Vec<(String, usize)> = g.series.iter().map(|s| (s.key.clone(), s.slot)).collect();
            (ticks, colours, g.panels[0].x.as_ref().map(|s| s.domain))
        };
        let (a, b) = (at(0), at(1));
        assert_eq!(a.0, b.0, "every frame has the same ticks");
        assert_eq!(a.2, b.2, "and the same x domain");
        assert_eq!(a.1, b.1, "and the same colours");
        // A filter state keeps each region's colour from the whole data.
        let asia = c.options(&chart, &rows, &vec![1, 2], &theme, &base);
        assert!(asia.colors.contains(&("Asia".to_owned(), 2)));
    }

    #[test]
    fn the_reserved_row_is_inert_and_names_each_control() {
        let (chart, rows) = gapminder();
        let c = Controls::parse(&chart, &rows);
        let html = c.html(&c.initial(), "rv-chart-0");
        assert!(html.contains("data-rv-pending inert"));
        assert!(html.contains("aria-label=\"Previous Year\""));
        assert!(html.contains("aria-valuetext=\"2000\""));
        assert!(html.contains("<button type=\"button\" class=\"rv-chart__option\" data-rv-option=\"0\" aria-pressed=\"true\">World</button>"));
        assert!(
            html.contains("style=\"min-width:4ch\""),
            "the frame value keeps its width"
        );
    }
}
