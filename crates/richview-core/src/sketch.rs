//! The sketch block (DRAFT-51): a small schematic made of rows of labelled cells, with labelled
//! braces over runs of cells and lines between cells of neighbouring rows. It is an HTML table
//! drawn by CSS, the lines a renderer-made inline SVG, so it reads the same without scripts, on
//! paper and to a screen reader, which meets it as the table it is. RichView computes nothing:
//! every cell prints the author's text, a bare YAML number its own digits (FEA-CH-37).
//!
//! assumed (DRAFT-51, unanswered): the fence tag `sketch` and its keys; at most 8 rows of 12
//! cells; a column between 2.25rem and 4.75rem wide; lines only between neighbouring rows; a
//! `shade` row's tint zero-anchored on one scale shared by neighbouring shade rows.

use crate::markdown::text_with_math;
use crate::registry::{SKETCH_OPS, SKETCH_TONES};
use crate::{Diagnostic, escape};
use serde_json::{Map, Value};
use std::collections::BTreeMap;

/// The most rows a sketch holds.
pub(crate) const MAX_ROWS: usize = 8;
/// The most cells a row holds.
pub(crate) const MAX_CELLS: usize = 12;
/// A cell's narrowest column, in px at 16 px to the rem (2.25rem).
const CELL_FLOOR_PX: f64 = 36.0;
/// A phone's column: a 390 px window less the report's side padding.
const PHONE_COLUMN_PX: f64 = 358.0;
/// The sketch's text size on a phone, in px (every builtin's `size-small-phone`).
const PHONE_TEXT_PX: f64 = 14.0;
/// How much smaller cells and labels are set where the sketch is narrower than 30rem
/// (`sketch.css`), so a batch of seven fits a phone.
const PHONE_CELL_SCALE: f64 = 0.8;
const PHONE_LABEL_SCALE: f64 = 0.92;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Box,
    Token,
    Shade,
    Plain,
}

impl Kind {
    fn of(word: Option<&str>) -> Kind {
        match word {
            Some("token") => Kind::Token,
            Some("shade") => Kind::Shade,
            Some("plain") => Kind::Plain,
            _ => Kind::Box,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Kind::Box => "box",
            Kind::Token => "token",
            Kind::Shade => "shade",
            Kind::Plain => "plain",
        }
    }
}

/// One drawn cell; an empty place (`~`) is `None` in its row.
#[derive(Clone, Debug)]
pub(crate) struct Cell {
    pub text: String,
    pub tone: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub(crate) struct Row {
    pub id: Option<String>,
    pub label: Option<String>,
    pub kind: Kind,
    pub op: Option<&'static str>,
    pub cells: Vec<Option<Cell>>,
}

/// A brace over the cells `from..=to` (from 0) of row `row`.
#[derive(Clone, Debug)]
pub(crate) struct Group {
    pub id: Option<String>,
    pub label: String,
    pub row: usize,
    pub from: usize,
    pub to: usize,
    pub tone: Option<&'static str>,
}

/// A line from the cell `from` to the cell `to`, each `(row, cell)` from 0.
#[derive(Clone, Debug)]
pub(crate) struct Link {
    pub from: (usize, usize),
    pub to: (usize, usize),
    pub weight: Option<f64>,
    /// The weight as the author wrote it, `0.20` rather than `0.2`.
    pub weight_text: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Sketch {
    pub title: String,
    pub wide: bool,
    pub rows: Vec<Row>,
    pub groups: Vec<Group>,
    pub links: Vec<Link>,
}

impl Sketch {
    /// The number of columns: the longest row's cells.
    pub(crate) fn columns(&self) -> usize {
        self.rows.iter().map(|r| r.cells.len()).max().unwrap_or(0)
    }
}

/// A finding about a sketch: its code, level, path below the sketch, message and fix.
struct Finding {
    code: &'static str,
    level: &'static str,
    path: String,
    message: String,
    fix: Option<String>,
}

fn finding(code: &'static str, level: &'static str, path: String, message: String) -> Finding {
    Finding {
        code,
        level,
        path,
        message,
        fix: None,
    }
}

/// The problems of a sketch mapping as diagnostics at `line`, their paths under `root` (`sketch`
/// for the block).
pub(crate) fn validate(map: &Map<String, Value>, root: &str, line: usize) -> Vec<Diagnostic> {
    let (_, findings) = read(map, None);
    findings
        .into_iter()
        .map(|f| {
            let path = if f.path.is_empty() {
                root.to_owned()
            } else {
                format!("{root}.{}", f.path)
            };
            let mut d = Diagnostic::new(f.level, f.code, f.message, path).at(line, root);
            if let Some(fix) = f.fix {
                d = d.fix(fix);
            }
            d
        })
        .collect()
}

/// Whether a style's interface face is monospaced (Brutalist, Hand-drawn): it sets labels and
/// words wider, and the renderer's widths for it are the ones that hold.
pub(crate) fn mono_interface(style: &crate::style::ResolvedStyle) -> bool {
    style
        .custom_properties
        .get("--rv-font-ui")
        .and_then(|faces| faces.split(',').next())
        .is_some_and(|first| {
            let first = first.trim().trim_matches(['"', '\'']).to_ascii_lowercase();
            first.contains("mono") || first == "monospace"
        })
}

/// `sketch.phone-fit` for a sketch that is wider than a phone's column even with its cells at
/// their narrowest, counted in the report's own faces, so `check` says beforehand where a sketch
/// scrolls.
pub(crate) fn phone_fit(value: &Value, line: usize, mono: bool) -> Option<Diagnostic> {
    let (sketch, _) = read(value.as_object()?, None);
    let width = phone_width(&sketch, mono)?;
    Some(
        Diagnostic::new(
            "info",
            "sketch.phone-fit",
            format!(
                "On a phone this sketch is about {} px wide even with its cells at their narrowest, wider than the {} px column, so it scrolls sideways there with its row labels pinned",
                width.round(),
                PHONE_COLUMN_PX
            ),
            "sketch",
        )
        .at(line, "sketch"),
    )
}

/// Read a sketch mapping into its model and its findings. `raw` is the block's YAML source,
/// from which a cell written as a bare number takes its own digits.
fn read(map: &Map<String, Value>, raw: Option<&str>) -> (Sketch, Vec<Finding>) {
    let mut findings = vec![];
    let mut sketch = Sketch {
        title: map
            .get("title")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_owned(),
        wide: map.get("wide").and_then(Value::as_bool) == Some(true),
        ..Default::default()
    };
    let literals = raw.map(number_literals).unwrap_or_default();
    let rows = map.get("rows").and_then(Value::as_array);
    let rows = rows.map(Vec::as_slice).unwrap_or(&[]);
    if map.get("rows").is_some_and(Value::is_array) && rows.is_empty() {
        findings.push(Finding {
            fix: Some("Give the sketch at least one row with `cells`.".into()),
            ..finding(
                "sketch.size",
                "error",
                "rows".into(),
                "The sketch has no rows".into(),
            )
        });
    }
    if rows.len() > MAX_ROWS {
        findings.push(finding(
            "sketch.size",
            "error",
            "rows".into(),
            format!(
                "The sketch has {} rows; a sketch holds at most {MAX_ROWS}",
                rows.len()
            ),
        ));
    }
    // Rows and braces share one set of names, since a note names either.
    let mut ids: BTreeMap<String, String> = BTreeMap::new();
    let mut claim = |id: &str, what: String, path: String, findings: &mut Vec<Finding>| {
        if let Some(first) = ids.get(id) {
            findings.push(Finding {
                fix: Some(format!("Rename one of them, for example `{id}-2`.")),
                ..finding(
                    "sketch.id-duplicate",
                    "error",
                    path,
                    format!("The id `{id}` names {first} and {what}; an id names one row or brace"),
                )
            });
        } else {
            ids.insert(id.to_owned(), what);
        }
    };
    for (r, row) in rows.iter().enumerate() {
        let Some(row) = row.as_object() else {
            continue;
        };
        let path = format!("rows[{r}]");
        let id = row.get("id").and_then(Value::as_str).map(str::to_owned);
        if let Some(id) = &id {
            if let Some(problem) = id_problem(id) {
                findings.push(finding(
                    "block.schema",
                    "error",
                    format!("{path}.id"),
                    format!("rows[{r}].id `{id}` {problem}"),
                ));
            } else {
                claim(
                    id,
                    format!("row {}", r + 1),
                    format!("{path}.id"),
                    &mut findings,
                );
            }
        }
        let cells = row.get("cells").and_then(Value::as_array);
        let cells = cells.map(Vec::as_slice).unwrap_or(&[]);
        let name = id
            .as_deref()
            .map(|id| format!("Row `{id}`"))
            .unwrap_or_else(|| format!("Row {}", r + 1));
        if row.get("cells").is_some_and(Value::is_array) && cells.is_empty() {
            findings.push(Finding {
                fix: Some("Give the row at least one cell, or `~` for an empty place.".into()),
                ..finding(
                    "sketch.size",
                    "error",
                    format!("{path}.cells"),
                    format!("{name} has no cells"),
                )
            });
        }
        if cells.len() > MAX_CELLS {
            findings.push(finding(
                "sketch.size",
                "error",
                format!("{path}.cells"),
                format!(
                    "{name} has {} cells; a row holds at most {MAX_CELLS}",
                    cells.len()
                ),
            ));
        }
        let kind = Kind::of(row.get("kind").and_then(Value::as_str));
        let mut drawn = Vec::with_capacity(cells.len());
        for (c, cell) in cells.iter().enumerate() {
            let at = format!("{path}.cells[{c}]");
            let literal = |suffix: &str, n: &serde_json::Number| {
                literals
                    .get(&format!("{at}{suffix}"))
                    .filter(|text| same_number(text, n))
                    .cloned()
                    .unwrap_or_else(|| n.to_string())
            };
            let read = match cell {
                Value::Null => Some(None),
                Value::String(text) => Some(Some(Cell {
                    text: one_line(text),
                    tone: None,
                })),
                Value::Number(n) => Some(Some(Cell {
                    text: literal("", n),
                    tone: None,
                })),
                Value::Object(cell) => {
                    let tone = cell
                        .get("tone")
                        .and_then(Value::as_str)
                        .and_then(|t| SKETCH_TONES.iter().copied().find(|k| *k == t));
                    let text = match cell.get("text") {
                        Some(Value::String(text)) => one_line(text),
                        Some(Value::Number(n)) => literal(".text", n),
                        _ => String::new(),
                    };
                    Some(Some(Cell { text, tone }))
                }
                _ => None,
            };
            match read {
                Some(cell) => drawn.push(cell),
                None => {
                    findings.push(Finding {
                        fix: Some("Write the cell as text, a number, `~` for an empty place, or `{text: …, tone: muted}`.".into()),
                        ..finding(
                            "block.schema",
                            "error",
                            at.clone(),
                            format!(
                                "sketch.{at} must be text, a number, ~ or a mapping of text and tone"
                            ),
                        )
                    });
                    drawn.push(None);
                }
            }
            if kind == Kind::Shade
                && let Some(Some(cell)) = drawn.last()
                && !cell.text.is_empty()
                && number_of(&cell.text).is_none()
            {
                findings.push(Finding {
                    fix: Some(
                        "Write a number in every cell of a shade row, `~` for an empty place, or make the row `kind: box`."
                            .into(),
                    ),
                    ..finding(
                        "sketch.shade-value",
                        "warning",
                        at.clone(),
                        format!(
                            "Cell {} of the shade row {} reads `{}`, which is not a number, so it is drawn without a tint",
                            c + 1,
                            id.as_deref().map(|i| format!("`{i}`")).unwrap_or_else(|| (r + 1).to_string()),
                            cell.text
                        ),
                    )
                });
            }
        }
        sketch.rows.push(Row {
            id,
            label: row
                .get("label")
                .and_then(Value::as_str)
                .map(one_line)
                .filter(|l| !l.is_empty()),
            kind,
            op: row
                .get("op")
                .and_then(Value::as_str)
                .and_then(|op| SKETCH_OPS.iter().copied().find(|k| *k == op))
                .map(|op| if op == "-" { "−" } else { op }),
            cells: drawn,
        });
    }
    let known: Vec<String> = sketch.rows.iter().filter_map(|r| r.id.clone()).collect();
    for (g, group) in map
        .get("groups")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let Some(group) = group.as_object() else {
            continue;
        };
        let path = format!("groups[{g}]");
        let id = group.get("id").and_then(Value::as_str).map(str::to_owned);
        if let Some(id) = &id {
            if let Some(problem) = id_problem(id) {
                findings.push(finding(
                    "block.schema",
                    "error",
                    format!("{path}.id"),
                    format!("groups[{g}].id `{id}` {problem}"),
                ));
            } else {
                claim(
                    id,
                    format!("brace {}", g + 1),
                    format!("{path}.id"),
                    &mut findings,
                );
            }
        }
        let Some(over) = group.get("over").and_then(Value::as_str) else {
            continue;
        };
        let at = format!("{path}.over");
        let Some((row, from, to)) = address(&sketch, &known, over, &at, "over", &mut findings)
        else {
            continue;
        };
        if from > to {
            findings.push(Finding {
                fix: Some(format!(
                    "Write the lower cell first: `{}.{}-{}`.",
                    sketch.rows[row].id.as_deref().unwrap_or_default(),
                    to + 1,
                    from + 1
                )),
                ..finding(
                    "sketch.group-range",
                    "error",
                    at,
                    format!(
                        "`over: {over}` runs backwards; a brace spans a run of neighbouring cells from left to right"
                    ),
                )
            });
            continue;
        }
        if let Some(other) = sketch
            .groups
            .iter()
            .find(|o| o.row == row && o.from <= to && from <= o.to)
        {
            findings.push(Finding {
                fix: Some("Make the braces over one row meet without overlapping, or put one over another row.".into()),
                ..finding(
                    "sketch.group-range",
                    "error",
                    at,
                    format!(
                        "`over: {over}` overlaps the brace “{}” over the same row; braces over one row stand side by side",
                        other.label
                    ),
                )
            });
            continue;
        }
        sketch.groups.push(Group {
            id,
            label: group
                .get("label")
                .and_then(Value::as_str)
                .map(one_line)
                .unwrap_or_default(),
            row,
            from,
            to,
            tone: group
                .get("tone")
                .and_then(Value::as_str)
                .and_then(|t| SKETCH_TONES.iter().copied().find(|k| *k == t)),
        });
    }
    for (l, link) in map
        .get("links")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .enumerate()
    {
        let (text, weight, at) = match link {
            Value::String(text) => (text.as_str(), None, format!("links[{l}]")),
            Value::Object(link) => match link.get("link").and_then(Value::as_str) {
                Some(text) => (
                    text,
                    link.get("weight").and_then(Value::as_f64),
                    format!("links[{l}].link"),
                ),
                None => continue,
            },
            _ => {
                findings.push(finding(
                    "block.schema",
                    "error",
                    format!("links[{l}]"),
                    format!(
                        "sketch.links[{l}] must be a line such as `value.2 -> out.5`, or a mapping of link and weight"
                    ),
                ));
                continue;
            }
        };
        if let Some(w) = weight
            && !(0.0..=1.0).contains(&w)
        {
            findings.push(finding(
                "block.schema",
                "error",
                format!("links[{l}].weight"),
                format!("sketch.links[{l}].weight is {w}; a weight runs from 0 to 1"),
            ));
            continue;
        }
        let ends: Vec<&str> = text.split("->").map(str::trim).collect();
        if ends.len() != 2 || ends.iter().any(|e| e.is_empty()) {
            findings.push(Finding {
                fix: Some(
                    "Write the line as `row.cell -> row.cell`, such as `value.2 -> out.5`.".into(),
                ),
                ..finding(
                    "sketch.address",
                    "error",
                    at,
                    format!("`{text}` is not a line; a line joins two cells with `->`"),
                )
            });
            continue;
        }
        let mut cells = vec![];
        for end in &ends {
            match address(&sketch, &known, end, &at, "link", &mut findings) {
                Some((row, from, to)) if from == to => cells.push((row, from)),
                Some(_) => {
                    findings.push(Finding {
                        fix: Some(format!(
                            "Name one cell at each end, such as `{}`.",
                            end.split('-').next().unwrap_or(end)
                        )),
                        ..finding(
                            "sketch.address",
                            "error",
                            at.clone(),
                            format!("`{end}` names a run of cells; a line ends at one cell"),
                        )
                    });
                }
                None => {}
            }
        }
        let [from, to] = cells[..] else {
            continue;
        };
        let name = |(row, cell): (usize, usize)| {
            format!(
                "{}.{}",
                sketch.rows[row].id.as_deref().unwrap_or_default(),
                cell + 1
            )
        };
        let problem = if from.0 == to.0 {
            Some(format!(
                "`{text}` joins two cells of one row; a line runs between neighbouring rows"
            ))
        } else if from.0.abs_diff(to.0) != 1 {
            Some(format!(
                "`{text}` joins rows {} and {}, which are not neighbours, so it would cross the rows between them",
                from.0 + 1,
                to.0 + 1
            ))
        } else {
            [from, to]
                .into_iter()
                .find(|(row, cell)| sketch.rows[*row].cells[*cell].is_none())
                .map(|end| {
                    format!(
                        "`{text}` ends at `{}`, an empty place; a line joins two drawn cells",
                        name(end)
                    )
                })
        };
        if let Some(message) = problem {
            findings.push(Finding {
                fix: Some(
                    "Join two drawn cells of neighbouring rows, moving the target row right under the source row if need be."
                        .into(),
                ),
                ..finding("sketch.link-rows", "error", at, message)
            });
            continue;
        }
        let weight_text = weight.map(|w| {
            literals
                .get(&format!("links[{l}].weight"))
                .filter(|text| text.parse::<f64>().ok() == Some(w))
                .cloned()
                .unwrap_or_else(|| num(w))
        });
        sketch.links.push(Link {
            from,
            to,
            weight,
            weight_text,
        });
    }
    (sketch, findings)
}

/// Why `id` cannot name a row or a brace, if it cannot.
fn id_problem(id: &str) -> Option<&'static str> {
    let ok = id.len() <= 40
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.ends_with('-')
        && !id.contains("--");
    (!ok).then_some(
        "is not a name: start with a lowercase letter and use lowercase letters, digits and single hyphens, up to 40",
    )
}

/// Resolve an address, `row`, `row.3` or `row.1-4`, to `(row, from, to)` with cells from 0; a
/// whole row runs from its first to its last cell. Problems are findings at `at`.
fn address(
    sketch: &Sketch,
    known: &[String],
    text: &str,
    at: &str,
    key: &str,
    findings: &mut Vec<Finding>,
) -> Option<(usize, usize, usize)> {
    let text = text.trim();
    let (name, cells) = match text.split_once('.') {
        Some((name, cells)) => (name, Some(cells)),
        None => (text, None),
    };
    let shown = if key == "over" {
        format!("`over: {text}`")
    } else {
        format!("`{text}`")
    };
    let Some(row) = sketch
        .rows
        .iter()
        .position(|r| r.id.as_deref() == Some(name))
    else {
        let names: Vec<&str> = known.iter().map(String::as_str).collect();
        let near = crate::walker::nearest(name, &names)
            .map(|n| format!("; did you mean `{n}`?"))
            .unwrap_or_else(|| ".".into());
        let list = if names.is_empty() {
            "No row has an `id`".to_owned()
        } else {
            format!(
                "The rows are {}",
                names
                    .iter()
                    .map(|n| format!("`{n}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        findings.push(Finding {
            fix: Some(format!("Name a row by its `id`; {}.", list.to_lowercase())),
            ..finding(
                "sketch.address",
                "error",
                at.to_owned(),
                format!("{shown} names no row `{name}`{near} {list}"),
            )
        });
        return None;
    };
    let length = sketch.rows[row].cells.len();
    let Some(cells) = cells else {
        return Some((row, 0, length.saturating_sub(1)));
    };
    let parse = |n: &str| n.trim().parse::<usize>().ok();
    let span = match cells.split_once('-') {
        Some((a, b)) => parse(a).zip(parse(b)),
        None => parse(cells).map(|n| (n, n)),
    };
    let Some((a, b)) = span else {
        findings.push(Finding {
            fix: Some(format!(
                "Write `{name}`, `{name}.3` or `{name}.1-4`, counting cells from 1."
            )),
            ..finding(
                "sketch.address",
                "error",
                at.to_owned(),
                format!("{shown} is not an address: after the row, write a cell number or a run such as `1-4`"),
            )
        });
        return None;
    };
    if a == 0 || b == 0 || a.max(b) > length {
        findings.push(Finding {
            fix: Some(format!("Count the cells of `{name}` from 1 to {length}.")),
            ..finding(
                "sketch.address",
                "error",
                at.to_owned(),
                if a == 0 || b == 0 {
                    format!("{shown} names cell 0; cells count from 1")
                } else {
                    format!(
                        "{shown} names cell {}, but row `{name}` has {length} cell{}",
                        a.max(b),
                        if length == 1 { "" } else { "s" }
                    )
                },
            )
        });
        return None;
    }
    Some((row, a - 1, b - 1))
}

/// Cell text on one line: YAML may fold a long string, a cell never does.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The number a cell's text writes, with a typographic minus or a leading plus, commas between
/// groups of three figures and an optional percent sign: `−0.20`, `+3.91`, `23,333`, `45%`.
pub(crate) fn number_of(text: &str) -> Option<f64> {
    let t = text.trim();
    let t = t.strip_suffix('%').unwrap_or(t).trim_end();
    let (negative, digits) = match t.chars().next()? {
        '−' | '-' => (true, &t[t.chars().next()?.len_utf8()..]),
        '+' => (false, &t[1..]),
        _ => (false, t),
    };
    let ungrouped;
    let digits = if digits.contains(',') {
        let (whole, fraction) = digits
            .split_once('.')
            .map_or((digits, None), |(w, f)| (w, Some(f)));
        let mut groups = whole.split(',');
        let first = groups.next()?;
        let figures = |g: &str| g.chars().all(|c| c.is_ascii_digit());
        if !(1..=3).contains(&first.len())
            || !figures(first)
            || !groups.all(|g| g.len() == 3 && figures(g))
        {
            return None;
        }
        ungrouped = match fraction {
            Some(f) => format!("{}.{f}", whole.replace(',', "")),
            None => whole.replace(',', ""),
        };
        ungrouped.as_str()
    } else {
        digits
    };
    if !digits.starts_with(|c: char| c.is_ascii_digit() || c == '.')
        || !digits
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E' | '+' | '-'))
    {
        return None;
    }
    let value: f64 = digits.parse().ok()?;
    value
        .is_finite()
        .then_some(if negative { -value } else { value })
}

/// Whether `text` writes the number `n`.
fn same_number(text: &str, n: &serde_json::Number) -> bool {
    match (number_of(text), n.as_f64()) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// The source digits of every cell written as a bare YAML number, by its path (`rows[2].cells[3]`
/// or `rows[2].cells[3].text`), read from the block's YAML at the place the loader recorded.
fn number_literals(raw: &str) -> BTreeMap<String, String> {
    let Ok(loaded) = crate::yaml::load(raw) else {
        return BTreeMap::new();
    };
    let lines: Vec<&str> = raw.lines().collect();
    let token = |pos: &crate::yaml::Pos, after_key: Option<&str>| -> Option<String> {
        // Lines count from 1, columns are characters from 1.
        let line = lines.get(pos.line.checked_sub(1)?)?;
        let start = line.char_indices().nth(pos.column.checked_sub(1)?)?.0;
        let mut rest = &line[start..];
        if let Some(key) = after_key {
            rest = rest.strip_prefix(key)?.trim_start();
            rest = rest.strip_prefix(':')?.trim_start();
        }
        let end = rest
            .find(|c: char| c.is_whitespace() || matches!(c, ',' | ']' | '}' | '#'))
            .unwrap_or(rest.len());
        let text = &rest[..end];
        (!text.is_empty()).then(|| text.to_owned())
    };
    let mut out = BTreeMap::new();
    for (path, pos) in &loaded.positions {
        // A line's weight keeps its digits too, for the list a screen reader hears.
        if path.starts_with("links[") && path.ends_with("].weight") {
            if let Some(text) = token(pos, Some("weight")) {
                out.insert(path.clone(), text);
            }
            continue;
        }
        if !path.contains(".cells[") {
            continue;
        }
        if let Some(cell) = path.strip_suffix(".text") {
            if let Some(text) = token(pos, Some("text")) {
                out.insert(format!("{cell}.text"), text);
            }
        } else if path.ends_with(']')
            && let Some(text) = token(pos, None)
        {
            out.insert(path.clone(), text);
        }
    }
    out
}

/// The rough width of `text` in em: a figure or any character of a monospaced face 0.6 em,
/// otherwise a wide letter (`m`, `w`) 0.82, another lowercase letter 0.53, a capital 0.66, a space
/// or a mark of punctuation 0.3; in math a symbol about 0.5 and a sub- or superscript seven tenths
/// of that. It errs wide, since it sizes columns and labels before a browser measures them.
fn text_em(text: &str, mono: bool) -> f64 {
    let mut em = 0.0;
    let mut in_math = false;
    // A script's scale: for the next symbol, or for a braced group and its depth.
    let (mut script_next, mut script_depth, mut depth) = (false, None::<usize>, 0usize);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '$' {
            in_math = !in_math;
            continue;
        }
        if !in_math {
            em += match c {
                _ if mono || c.is_ascii_digit() => 0.6,
                'm' | 'w' | 'M' | 'W' => 0.82,
                c if c.is_uppercase() => 0.66,
                c if c.is_alphabetic() => 0.53,
                ' ' | '.' | ',' | '\'' | '’' | ':' | ';' | '(' | ')' => 0.3,
                _ => 0.6,
            };
            continue;
        }
        let width = match c {
            '_' | '^' => {
                script_next = true;
                continue;
            }
            '{' => {
                depth += 1;
                if script_next {
                    script_depth = Some(depth);
                    script_next = false;
                }
                continue;
            }
            '}' => {
                if script_depth == Some(depth) {
                    script_depth = None;
                }
                depth = depth.saturating_sub(1);
                continue;
            }
            ' ' => continue,
            '\\' => {
                let mut name = String::new();
                while let Some(n) = chars.peek().copied().filter(char::is_ascii_alphabetic) {
                    name.push(n);
                    chars.next();
                }
                match name.as_str() {
                    "left" | "right" | "mathrm" | "text" | "mathbf" | "operatorname" | "frac" => {
                        0.0
                    }
                    "exp" | "log" | "max" | "min" => 1.9,
                    "ldots" | "cdots" => 1.2,
                    _ => 0.64,
                }
            }
            '(' | ')' | '[' | ']' => 0.42,
            ',' | '.' => 0.38,
            c if c.is_ascii_digit() => 0.52,
            _ => 0.58,
        };
        let scale = if script_next || script_depth.is_some() {
            0.7
        } else {
            1.0
        };
        script_next = false;
        em += width * scale;
    }
    em
}

/// The widths CSS lays the sketch out with, in em of its face: the label column with the sign's
/// room, and the narrowest a column may be for its widest cell.
struct Widths {
    label: f64,
    sign: f64,
    cell: f64,
    /// The widest cell where the sketch is narrower than 30rem, set smaller (`sketch.css`).
    phone_cell: f64,
    /// The same three where the style's interface face is monospaced (Brutalist, Hand-drawn),
    /// which `style_css` selects.
    mono_label: f64,
    mono_cell: f64,
    mono_phone_cell: f64,
}

fn widths(sketch: &Sketch) -> Widths {
    let labelled = sketch.rows.iter().any(|r| r.label.is_some());
    let signed = sketch.rows.iter().any(|r| r.op.is_some());
    // A label's words, a little wider in a monospaced face (Space Mono sets 0.61 em), and the gap
    // to the cells (`sketch.css` pads .6em) with room to spare, so a short label never wraps.
    let label = |mono: bool| {
        let widest = sketch
            .rows
            .iter()
            .filter_map(|r| r.label.as_deref())
            .map(|l| text_em(l, mono) * if mono { 1.04 } else { 1.0 })
            .fold(0.0, f64::max);
        if labelled {
            widest.clamp(2.0, 10.0) + 0.85
        } else {
            0.0
        }
    };
    // A cell's text, and the room its box takes besides: padding, border and the gap to the
    // neighbour, at the size the sketch sets and at the smaller one it sets on a phone. A plain
    // cell has no box.
    let cells = |mono: bool| -> (f64, f64) {
        sketch
            .rows
            .iter()
            .flat_map(|r| r.cells.iter().flatten().map(move |c| (r.kind, c)))
            .map(|(kind, c)| {
                let number = number_of(&c.text).is_some() && kind != Kind::Token;
                let text = text_em(&c.text, number || mono);
                // Margins, borders and padding: 4px + 2px + .6em at the sketch's size, 2.6px + 2px
                // + .24em at a phone's; a plain cell's words are set at nine tenths.
                let (text, room, phone_room) = match kind {
                    Kind::Plain => (text * 0.9, 1.05, 0.55),
                    Kind::Token => (text * 1.06, 1.05, 0.55),
                    _ => (text, 1.05, 0.55),
                };
                (text + room, text * PHONE_CELL_SCALE + phone_room)
            })
            .fold((0.0, 0.0), |(a, b), (c, d)| {
                (f64::max(a, c), f64::max(b, d))
            })
    };
    let (cell, phone_cell) = cells(false);
    let (mono_cell, mono_phone_cell) = cells(true);
    Widths {
        label: label(false),
        sign: if signed { 1.4 } else { 0.0 },
        cell,
        phone_cell,
        mono_label: label(true),
        mono_cell,
        mono_phone_cell,
    }
}

/// The sketch's width on a phone with its cells at their narrowest, when that is wider than the
/// phone's column.
fn phone_width(sketch: &Sketch, mono: bool) -> Option<f64> {
    let w = widths(sketch);
    let columns = sketch.columns() as f64;
    let (label, cell) = if mono {
        (w.mono_label, w.mono_phone_cell)
    } else {
        (w.label, w.phone_cell)
    };
    let cell = CELL_FLOOR_PX.max(cell * PHONE_TEXT_PX);
    // A phone's label column gives up .3em of its gap (`sketch.css`).
    let label = if label > 0.0 { label - 0.3 } else { 0.0 };
    let total = (label * PHONE_LABEL_SCALE + w.sign) * PHONE_TEXT_PX + columns * cell;
    (total > PHONE_COLUMN_PX).then_some(total)
}

/// A line's width in px at weight 0, and what a weight of 1 adds: the weakest line is still a line,
/// the strongest about four times as wide.
const LINE_FLOOR_PX: f64 = 1.25;
const LINE_RANGE_PX: f64 = 4.25;
/// A line's tone, in percent of the ink's strength, at weight 0; weight 1 is the full ink.
const LINE_FLOOR_TONE: f64 = 55.0;
/// A line without a weight: fine and nearly full ink.
const LINE_PLAIN_PX: f64 = 1.5;
const LINE_PLAIN_TONE: f64 = 80.0;
/// The clear space between two lines where they meet one cell, in px.
const LINE_GAP_PX: f64 = 3.5;
/// How far from its centre a line may meet a cell, in columns: inside the cell's box and clear of
/// its rounded corners even at a phone's narrowest column.
const LINE_REACH: f64 = 0.3;

/// A line as drawn: where it leaves its upper cell and lands on its lower one, in columns from the
/// band's left edge, its width in px and its tone in percent of the ink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stroke {
    pub top: f64,
    pub bottom: f64,
    pub width: f64,
    pub tone: f64,
}

/// The width and tone of a line of `weight` (0 to 1): both grow with it, from a floor.
fn line_look(weight: Option<f64>) -> (f64, f64) {
    match weight {
        Some(w) => {
            let w = w.clamp(0.0, 1.0);
            (
                LINE_FLOOR_PX + LINE_RANGE_PX * w,
                LINE_FLOOR_TONE + (100.0 - LINE_FLOOR_TONE) * w,
            )
        }
        None => (LINE_PLAIN_PX, LINE_PLAIN_TONE),
    }
}

/// A column's usual width in px, which sets how far apart lines stand where they meet one cell:
/// as CSS lays it out at a report's measure (`sketch.css`), between the widest cell and 4rem (5rem
/// with `wide`).
fn column_px(sketch: &Sketch, w: &Widths) -> f64 {
    let most = if sketch.wide { 80.0 } else { 64.0 };
    let least = (w.cell * 16.0).max(CELL_FLOOR_PX).min(most);
    let room = 560.0 / sketch.columns().max(1) as f64;
    room.clamp(least, most)
}

/// The lines of one band in the order they are painted, the weakest first so the strongest lies
/// on top. Where several lines meet one cell they stand side by side within its middle, in the
/// order of their other ends, so two lines cross only where their cells do.
pub(crate) fn strokes(links: &[&Link], column_px: f64) -> Vec<Stroke> {
    let ends: Vec<(usize, usize)> = links
        .iter()
        .map(|l| {
            if l.from.0 < l.to.0 {
                (l.from.1, l.to.1)
            } else {
                (l.to.1, l.from.1)
            }
        })
        .collect();
    let looks: Vec<(f64, f64)> = links.iter().map(|l| line_look(l.weight)).collect();
    let widths: Vec<f64> = looks.iter().map(|l| l.0).collect();
    let top = meet(&ends, &widths, column_px);
    let flipped: Vec<(usize, usize)> = ends.iter().map(|&(a, b)| (b, a)).collect();
    let bottom = meet(&flipped, &widths, column_px);
    let mut order: Vec<usize> = (0..links.len()).collect();
    // Stable: lines of one weight keep the author's order.
    order.sort_by(|&a, &b| widths[a].total_cmp(&widths[b]));
    order
        .into_iter()
        .map(|i| Stroke {
            top: top[i],
            bottom: bottom[i],
            width: looks[i].0,
            tone: looks[i].1,
        })
        .collect()
}

/// Where each line meets its cell on one side of a band, in columns: `ends[i]` is the line's
/// column on this side and on the other. A cell that one line meets is met at its centre. Lines
/// that meet one cell are ordered by their other ends and spaced by their widths and a gap; each
/// leans toward the column it comes from, within `LINE_REACH` of the centre.
fn meet(ends: &[(usize, usize)], widths: &[f64], column_px: f64) -> Vec<f64> {
    let mut at = vec![0.0; ends.len()];
    let mut cells: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, &(here, _)) in ends.iter().enumerate() {
        cells.entry(here).or_default().push(i);
    }
    for (here, mut group) in cells {
        let centre = here as f64 + 0.5;
        if let [only] = group[..] {
            at[only] = centre;
            continue;
        }
        group.sort_by_key(|&i| ends[i].1);
        let (lo, hi) = (centre - LINE_REACH, centre + LINE_REACH);
        // Centre to centre: half of each width and the gap, squeezed together when they would
        // not fit within reach.
        let mut steps: Vec<f64> = group
            .windows(2)
            .map(|p| ((widths[p[0]] + widths[p[1]]) / 2.0 + LINE_GAP_PX) / column_px)
            .collect();
        let total: f64 = steps.iter().sum();
        if total > hi - lo {
            for s in &mut steps {
                *s *= (hi - lo) / total;
            }
        }
        let mut offsets = vec![0.0];
        for s in &steps {
            offsets.push(offsets[offsets.len() - 1] + s);
        }
        let span = offsets[offsets.len() - 1];
        // Each would meet the cell right above or below its other end; spaced and ordered, the
        // closest such places are a monotone fit of those wishes less their offsets.
        let wishes: Vec<f64> = group
            .iter()
            .zip(&offsets)
            .map(|(&i, o)| (ends[i].1 as f64 + 0.5).clamp(lo, hi) - o)
            .collect();
        for ((&i, o), q) in group.iter().zip(&offsets).zip(monotone(&wishes)) {
            at[i] = q.clamp(lo, hi - span) + o;
        }
    }
    at
}

/// The non-decreasing sequence nearest to `values` in least squares (pooling adjacent violators).
fn monotone(values: &[f64]) -> Vec<f64> {
    let mut blocks: Vec<(f64, usize)> = Vec::with_capacity(values.len());
    for &v in values {
        blocks.push((v, 1));
        while let [.., (m1, c1), (m2, c2)] = blocks[..] {
            if m1 <= m2 {
                break;
            }
            blocks.truncate(blocks.len() - 2);
            let count = c1 + c2;
            blocks.push(((m1 * c1 as f64 + m2 * c2 as f64) / count as f64, count));
        }
    }
    blocks
        .into_iter()
        .flat_map(|(mean, count)| std::iter::repeat_n(mean, count))
        .collect()
}

fn num(n: f64) -> String {
    let text = format!("{n:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

/// What a sign says to a screen reader.
fn spoken(op: &str) -> &'static str {
    match op {
        "+" => "plus",
        "−" => "minus",
        "×" => "times",
        "÷" => "divided by",
        "=" => "equals",
        _ => "gives",
    }
}

/// Text for a screen reader's list: the cell's text with its math delimiters dropped and, inside
/// math, TeX's markup (`\`, braces, `_` and `^`), so `$x_{1}$` reads "x1" and `$q \cdot k$` "q cdot k".
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_math = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' if chars.peek() == Some(&'$') => {
                out.push('$');
                chars.next();
            }
            '$' => in_math = !in_math,
            '\\' | '{' | '}' | '_' | '^' if in_math => {}
            c => out.push(c),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Render a sketch block. `raw` is its YAML source; `id` makes its element ids unique in the page.
pub(crate) fn render(
    value: &Value,
    raw: &str,
    lang: &str,
    diagnostics: &mut Vec<Diagnostic>,
    line: usize,
    root: &str,
) -> String {
    let empty = Map::new();
    let (sketch, _) = read(value.as_object().unwrap_or(&empty), Some(raw));
    let base = format!("rv-sketch-{line}");
    html(&sketch, &base, lang, diagnostics, line, root)
}

pub(crate) fn html(
    sketch: &Sketch,
    base: &str,
    lang: &str,
    diagnostics: &mut Vec<Diagnostic>,
    line: usize,
    root: &str,
) -> String {
    let n = sketch.columns().max(1);
    let w = widths(sketch);
    let column_px = column_px(sketch, &w);
    let math = |text: &str, path: String, diagnostics: &mut Vec<Diagnostic>| {
        text_with_math(text, lang, diagnostics, &|d: Diagnostic| {
            let mut d = d.at(line, root);
            d.path = format!("{root}.{path}");
            d
        })
    };
    // Neighbouring shade rows are one matrix and share one scale, anchored at zero.
    let mut scale = vec![0.0f64; sketch.rows.len()];
    let mut start = 0;
    while start < sketch.rows.len() {
        if sketch.rows[start].kind != Kind::Shade {
            start += 1;
            continue;
        }
        let mut end = start;
        while end < sketch.rows.len() && sketch.rows[end].kind == Kind::Shade {
            end += 1;
        }
        let top = sketch.rows[start..end]
            .iter()
            .flat_map(|r| r.cells.iter().flatten())
            .filter_map(|c| number_of(&c.text))
            .map(f64::abs)
            .fold(0.0, f64::max);
        for s in &mut scale[start..end] {
            *s = top;
        }
        start = end;
    }
    // The first row is the column heads when it is a row of tokens.
    let heads = sketch.rows.first().is_some_and(|r| r.kind == Kind::Token);
    let head_names: Vec<String> = if heads {
        sketch.rows[0]
            .cells
            .iter()
            .map(|c| c.as_ref().map(|c| plain(&c.text)).unwrap_or_default())
            .collect()
    } else {
        vec![]
    };
    let mut body = String::new();
    let mut thead = String::new();
    for (r, row) in sketch.rows.iter().enumerate() {
        let mut part = String::new();
        // Lines from the row above run in a band of their own between the two rows.
        let lines: Vec<&Link> = sketch
            .links
            .iter()
            .filter(|l| l.from.0.max(l.to.0) == r)
            .collect();
        if !lines.is_empty() {
            let drawn = strokes(&lines, column_px);
            let mut svg = String::new();
            for s in &drawn {
                // Square to both cells: the curve leaves straight down and arrives straight down,
                // bending halfway, as a Sankey link does.
                let (top, bottom) = (num(s.top), num(s.bottom));
                svg.push_str(&format!(
                    "<path d=\"M{top} 0C{top} .5 {bottom} .5 {bottom} 1\" stroke-width=\"{}\" style=\"--rv-sk-t:{}%\"/>",
                    num(s.width),
                    num(s.tone)
                ));
            }
            // The band is as tall as the longest sideways run asks (`sketch.css`).
            let run = drawn
                .iter()
                .map(|s| (s.bottom - s.top).abs())
                .fold(0.0, f64::max);
            part.push_str(&format!(
                "<tr class=\"rv-sketch__links\" aria-hidden=\"true\" style=\"--rv-sk-run:{}\"><td class=\"rv-sketch__label\"></td><td class=\"rv-sketch__lines\" colspan=\"{n}\"><svg viewBox=\"0 0 {n} 1\" preserveAspectRatio=\"none\" focusable=\"false\">{svg}</svg></td></tr>",
                num((run * 100.0).round() / 100.0)
            ));
        }
        // Braces over this row stand in a row of their own above it.
        let mut braces: Vec<(usize, &Group)> = sketch
            .groups
            .iter()
            .enumerate()
            .filter(|(_, g)| g.row == r)
            .collect();
        if !braces.is_empty() {
            braces.sort_by_key(|(_, g)| g.from);
            part.push_str("<tr class=\"rv-sketch__braces\"><td class=\"rv-sketch__label\"></td>");
            let mut column = 0;
            for (g, group) in braces {
                if group.from > column {
                    part.push_str(&format!("<td colspan=\"{}\"></td>", group.from - column));
                }
                let tone = group
                    .tone
                    .map(|t| format!(" rv-sketch__group--{t}"))
                    .unwrap_or_default();
                let named = group
                    .id
                    .as_deref()
                    .map(|id| format!(" data-rv-part=\"{}\"", escape(id)))
                    .unwrap_or_default();
                part.push_str(&format!(
                    "<th class=\"rv-sketch__group{tone}\" colspan=\"{}\" scope=\"colgroup\"{named}><span class=\"rv-sketch__brace-label\">{}</span><span class=\"rv-sketch__brace\" aria-hidden=\"true\"></span></th>",
                    group.to - group.from + 1,
                    math(&group.label, format!("groups[{g}].label"), diagnostics)
                ));
                column = group.to + 1;
            }
            if column < n {
                part.push_str(&format!("<td colspan=\"{}\"></td>", n - column));
            }
            part.push_str("</tr>");
        }
        let sum = row.op == Some("=");
        let ruled = if sum {
            r.checked_sub(1)
                .map(|above| sketch.rows[above].cells.len())
                .unwrap_or(0)
                .max(row.cells.len())
        } else {
            0
        };
        let named = row
            .id
            .as_deref()
            .map(|id| format!(" data-rv-part=\"{}\"", escape(id)))
            .unwrap_or_default();
        part.push_str(&format!(
            "<tr class=\"rv-sketch__row rv-sketch__row--{}{}\"{named}{}>",
            row.kind.name(),
            if sum { " rv-sketch__row--sum" } else { "" },
            if ruled > 0 {
                format!(" style=\"--rv-sk-k:{ruled}\"")
            } else {
                String::new()
            }
        ));
        let sign = row
            .op
            .map(|op| {
                format!(
                    "<span class=\"rv-sketch__op\" aria-hidden=\"true\">{op}</span><span class=\"rv-sketch__sr\">{} </span>",
                    spoken(op)
                )
            })
            .unwrap_or_default();
        let label = row
            .label
            .as_deref()
            .map(|l| math(l, format!("rows[{r}].label"), diagnostics))
            .unwrap_or_default();
        part.push_str(&format!(
            "<th class=\"rv-sketch__label\" scope=\"row\">{sign}{label}</th>"
        ));
        for c in 0..n {
            // The first cell of a result row draws the rule over every column it sums.
            let rule = if c == 0 && ruled > 0 {
                " class=\"rv-sketch__ruled\""
            } else {
                ""
            };
            let Some(Some(cell)) = row.cells.get(c) else {
                let class = if c == 0 && ruled > 0 {
                    " class=\"rv-sketch__ruled rv-sketch__empty\""
                } else {
                    " class=\"rv-sketch__empty\""
                };
                part.push_str(&format!("<td{class}></td>"));
                continue;
            };
            let number = number_of(&cell.text);
            let mut classes = String::from("rv-sketch__cell");
            if let Some(tone) = cell.tone {
                classes.push_str(&format!(" rv-sketch__cell--{tone}"));
            }
            if number.is_some() {
                classes.push_str(" rv-sketch__cell--number");
            }
            if cell.text.is_empty() {
                classes.push_str(" rv-sketch__cell--blank");
            }
            let mut style = String::new();
            if row.kind == Kind::Shade
                && let Some(v) = number
                && scale[r] > 0.0
            {
                let share = (v.abs() / scale[r] * 100.0).round();
                style = format!(" style=\"--rv-heat:{share}%\"");
                if v < 0.0 {
                    classes.push_str(" rv-sketch__cell--neg");
                }
            }
            let text = if number.is_some() {
                // A hyphen before a figure is set as a minus sign.
                let t = cell.text.trim();
                match t.strip_prefix('-') {
                    Some(rest) => format!("\u{2212}{}", escape(rest)),
                    None => escape(t),
                }
            } else {
                math(&cell.text, format!("rows[{r}].cells[{c}]"), diagnostics)
            };
            let inner = format!("<span class=\"{classes}\"{style}>{text}</span>");
            if heads && r == 0 {
                part.push_str(&format!(
                    "<th scope=\"col\"{rule} data-rv-cell=\"{}\">{inner}</th>",
                    c + 1
                ));
            } else {
                part.push_str(&format!(
                    "<td{rule} data-rv-cell=\"{}\">{inner}</td>",
                    c + 1
                ));
            }
        }
        part.push_str("</tr>");
        if heads && r == 0 {
            thead.push_str(&part);
        } else {
            body.push_str(&part);
        }
    }
    // A screen reader hears the lines as a list after the table.
    let mut described = String::new();
    if !sketch.links.is_empty() {
        let label = |row: usize| {
            let r = &sketch.rows[row];
            r.label
                .as_deref()
                .map(plain)
                .or_else(|| r.id.clone())
                .unwrap_or_else(|| format!("row {}", row + 1))
        };
        let column = |cell: usize| {
            head_names
                .get(cell)
                .filter(|name| !name.is_empty())
                .map(|name| format!("“{name}”"))
                .unwrap_or_else(|| format!("column {}", cell + 1))
        };
        let items: String = sketch
            .links
            .iter()
            .map(|link| {
                let weight = link
                    .weight_text
                    .as_deref()
                    .map(|w| format!(", weight {}", escape(w)))
                    .unwrap_or_default();
                format!(
                    "<li>{} of {} to {} of {}{weight}</li>",
                    escape(&label(link.from.0)),
                    escape(&column(link.from.1)),
                    escape(&label(link.to.0)),
                    escape(&column(link.to.1)),
                )
            })
            .collect();
        described = format!(
            "<ul class=\"rv-sketch__sr\" id=\"{base}-lines\" aria-label=\"Lines\">{items}</ul>"
        );
    }
    let title = math(&sketch.title, "title".into(), diagnostics);
    let thead = if thead.is_empty() {
        String::new()
    } else {
        format!("<thead>{thead}</thead>")
    };
    let wide = if sketch.wide { " rv-sketch--wide" } else { "" };
    let lines_ref = if described.is_empty() {
        String::new()
    } else {
        format!(" aria-describedby=\"{base}-lines\"")
    };
    format!(
        "<figure class=\"rv-sketch{wide}\" style=\"--rv-sk-n:{n};--rv-sk-lw:{}em;--rv-sk-opw:{}em;--rv-sk-c:{}em;--rv-sk-cp:{}em;--rv-sk-lwm:{}em;--rv-sk-cm:{}em;--rv-sk-cpm:{}em\"><figcaption class=\"rv-sketch__title\" id=\"{base}-t\">{title}</figcaption><div class=\"rv-sketch__frame\"><table class=\"rv-sketch__table\" aria-labelledby=\"{base}-t\"{lines_ref}><colgroup><col class=\"rv-sketch__lcol\"><col class=\"rv-sketch__col\" span=\"{n}\"></colgroup>{thead}<tbody>{body}</tbody></table></div>{described}</figure>",
        num(w.label),
        num(w.sign),
        num(w.cell),
        num(w.phone_cell),
        num(w.mono_label),
        num(w.mono_cell),
        num(w.mono_phone_cell)
    )
}

/// An SVG stroke as a CSS image, transposed so that a pencil bracket drawn down the left of a
/// tall box opens downward along the top of a wide one. `view` is in the transposed box.
fn transposed_image(d: &str, view: (f64, f64, f64, f64), fill: &str) -> String {
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='{} {} {} {}' preserveAspectRatio='none'><path transform='matrix(0 1 1 0 0 0)' fill='{fill}' d='{d}'/></svg>",
        view.0, view.1, view.2, view.3
    );
    let mut url = String::with_capacity(svg.len() + 40);
    url.push_str("url(\"data:image/svg+xml,");
    for ch in svg.chars() {
        match ch {
            '%' => url.push_str("%25"),
            '#' => url.push_str("%23"),
            '<' => url.push_str("%3C"),
            '>' => url.push_str("%3E"),
            '"' => url.push_str("%22"),
            ch => url.push(ch),
        }
    }
    url.push_str("\")");
    url
}

/// The rules a style's own marks add to a sketch: a style that draws its rules in pencil
/// (Hand-drawn) letters its braces by hand over a pencil bracket, rings the accented cell in its
/// red pencil and draws lines in graphite with a pencil's round ends, keeping the red for the one
/// mark that matters.
pub(crate) fn style_css(
    screen: &crate::style::ResolvedStyle,
    _paper: Option<&crate::style::ResolvedStyle>,
) -> String {
    use richview_chart::pencil;
    let pencilled = screen
        .document
        .pointer("/components/rules/style")
        .and_then(Value::as_str)
        == Some("pencil");
    let mut css = String::new();
    // A monospaced interface face (Brutalist, Hand-drawn) sets labels and words wider, and the
    // renderer's widths for it are the ones that hold.
    let mono = mono_interface(screen);
    if mono {
        css.push_str(".rv-sketch .rv-sketch__table{--rv-sk-min:max(2.25rem,var(--rv-sk-cm));--rv-sk-l:var(--rv-sk-lwm)}@container (max-width:30rem){.rv-sketch .rv-sketch__table{--rv-sk-min:max(2.25rem,var(--rv-sk-cpm));--rv-sk-l:calc((var(--rv-sk-lwm) - .3em) * .92)}}@media print{.rv-sketch .rv-sketch__table{--rv-sk-l:calc(var(--rv-sk-lwm) * 1.1)}}\n");
    }
    // A style whose metric is a knockout (Brutalist) sets its words the same way: ink blocks with
    // the paper's colour for letters, and draws its lines in the same ink.
    if screen
        .document
        .pointer("/components/metric/style")
        .and_then(Value::as_str)
        == Some("knockout")
    {
        css.push_str(".rv-sketch{--rv-sk-ink:var(--rv-ink)}.rv-sketch .rv-sketch__row--token .rv-sketch__cell:not(.rv-sketch__cell--muted){background:var(--rv-ink);border-color:var(--rv-ink);color:var(--rv-bg)}.rv-sketch .rv-sketch__row--token .rv-sketch__cell--accent:not(.rv-sketch__cell--muted){background:var(--rv-accent);border-color:var(--rv-accent);box-shadow:none}\n");
    }
    if !pencilled {
        return css;
    }
    let token = |name: &str| {
        screen
            .custom_properties
            .get(&format!("--rv-{name}"))
            .map(String::as_str)
    };
    let soft = token("ink-soft")
        .or(token("ink"))
        .unwrap_or("oklch(0.4 0 0)");
    let faint = token("ink-faint").unwrap_or(soft);
    let accent = token("accent").unwrap_or("oklch(0.52 0.174 31)");
    const PRINT: &str = "-webkit-print-color-adjust:exact;print-color-adjust:exact";
    let brace = |id: &str, fill: &str| {
        let d = pencil::bracket(id, 12.0, 120.0, 1.7);
        let left = transposed_image(&d, (0.0, 0.0, 12.0, 12.0), fill);
        let stem = transposed_image(&d, (11.0, 0.0, 98.0, 12.0), fill);
        let right = transposed_image(&d, (108.0, 0.0, 12.0, 12.0), fill);
        format!(
            "border:0;height:.75rem;border-radius:0;background:{left} left top/12px 100% no-repeat,{stem} left 11px top 0/calc(100% - 22px) 100% no-repeat,{right} right top/12px 100% no-repeat;{PRINT}"
        )
    };
    let ring = richview_chart_spec::css::stroke_image(
        &pencil::circle("sketch.ring", 120.0, 48.0, 2.4),
        (0.0, 0.0, 120.0, 48.0),
        accent,
    );
    css.push_str(&format!(
        ".rv-sketch{{--rv-sk-ink:var(--rv-ink)}}.rv-sketch__lines path{{stroke-linecap:round}}\
.rv-sketch .rv-sketch__table .rv-sketch__group{{font-family:var(--rv-font-display);font-size:1.08em;font-weight:400}}\
.rv-sketch__brace{{{}}}\
.rv-sketch__group--muted .rv-sketch__brace{{{}}}\
.rv-sketch .rv-sketch__cell--accent{{position:relative;border-color:var(--rv-rule);box-shadow:none}}\
.rv-sketch .rv-sketch__cell--accent::after{{content:\"\";position:absolute;inset:-.4rem -.1rem;background:{ring} center/100% 100% no-repeat;pointer-events:none;{PRINT}}}\
.rv-sketch .rv-sketch__table .rv-sketch__ruled::before{{border-top:0;height:6px;top:0;background:{} left top/100% 6px no-repeat;{PRINT}}}\n",
        brace("sketch.brace", soft),
        brace("sketch.brace.muted", faint),
        richview_chart_spec::css::stroke_image(
            &pencil::rule("sketch.sum", 640.0, 6.0, 1.6),
            (0.0, 0.0, 640.0, 6.0),
            token("ink").unwrap_or(soft)
        ),
    ));
    css
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn numbers_keep_their_signs_and_percent() {
        assert_eq!(number_of("−0.20"), Some(-0.2));
        assert_eq!(number_of("+3.91"), Some(3.91));
        assert_eq!(number_of("45%"), Some(45.0));
        assert_eq!(number_of("0.80"), Some(0.8));
        assert_eq!(number_of("own"), None);
        assert_eq!(number_of("1.2.3"), None);
        assert_eq!(number_of("$y_1$"), None);
        assert_eq!(number_of("23,333"), Some(23333.0));
        assert_eq!(number_of("−1,234.5"), Some(-1234.5));
        assert_eq!(number_of("1,23"), None);
        assert_eq!(number_of("12,3456"), None);
    }

    #[test]
    fn a_bare_number_prints_the_digits_its_author_wrote() {
        let raw = "title: T\nrows:\n  - { id: a, cells: [0.80, 1.20, \"0.5\", { text: 2.50 }] }\n";
        let value = crate::yaml::from_str(raw).unwrap();
        let (sketch, findings) = read(value.as_object().unwrap(), Some(raw));
        assert!(findings.is_empty());
        let texts: Vec<_> = sketch.rows[0]
            .cells
            .iter()
            .map(|c| c.as_ref().unwrap().text.clone())
            .collect();
        assert_eq!(texts, ["0.80", "1.20", "0.5", "2.50"]);
        // Without the source the value's own digits stand.
        let (sketch, _) = read(value.as_object().unwrap(), None);
        assert_eq!(sketch.rows[0].cells[0].as_ref().unwrap().text, "0.8");
    }

    #[test]
    fn an_address_names_a_row_a_cell_or_a_run() {
        let value = json!({"title": "T", "rows": [{"id": "item", "cells": ["a", "b", "c"]}],
            "groups": [{"label": "all", "over": "item"}, ]});
        let (sketch, findings) = read(value.as_object().unwrap(), None);
        assert!(findings.is_empty());
        assert_eq!((sketch.groups[0].from, sketch.groups[0].to), (0, 2));
    }

    #[test]
    fn a_screen_reader_hears_math_without_its_markup() {
        assert_eq!(plain("score $q \\cdot k$"), "score q cdot k");
        assert_eq!(plain("$s(x_{1}, y_j)$"), "s(x1, yj)");
        assert_eq!(plain("costs \\$5"), "costs $5");
    }

    #[test]
    fn a_monotone_fit_pools_what_runs_backwards() {
        assert_eq!(monotone(&[1.0, 2.0, 3.0]), [1.0, 2.0, 3.0]);
        assert_eq!(monotone(&[3.0, 1.0, 2.0]), [2.0, 2.0, 2.0]);
        assert_eq!(monotone(&[1.0, 4.0, 2.0, 5.0]), [1.0, 3.0, 3.0, 5.0]);
    }

    #[test]
    fn twelve_lines_into_one_cell_stay_apart_inside_it() {
        // Twelve months into one total in the sixth column, at the narrowest column.
        let ends: Vec<(usize, usize)> = (0..12).map(|m| (5, m)).collect();
        let at = meet(&ends, &[1.5; 12], CELL_FLOOR_PX);
        for pair in at.windows(2) {
            assert!(pair[1] > pair[0], "in the order they come from: {at:?}");
        }
        assert!(
            at.iter().all(|x| (x - 5.5).abs() <= LINE_REACH + 1e-9),
            "{at:?}"
        );
        // Squeezed evenly to fit the reach, still a fraction of a px more than a line's width.
        let step = (at[1] - at[0]) * CELL_FLOOR_PX;
        assert!(step > 1.5, "{step}");
        // One line meets its cell in the middle, whatever its other end.
        assert_eq!(meet(&[(2, 7)], &[3.0], 64.0), [2.5]);
    }
}
