//! An author's highlight as marks (TYP-78). The rows `highlight.include` matches keep their
//! colour, their names and their values, and take the outline every highlight takes (FEA-CH-53,
//! [`rest_outline`]); with `highlight.mute` on, every other mark takes the style's quiet ink
//! (`ink_faint`, held to 3:1 on every surface by STY-25) and loses the names and values the chart
//! would add by itself. Line and area mute whole series, bars, lollipops and scatter points mute
//! row by row. Muted marks paint first, so a highlighted mark is never under one.

use super::{Ctx, Painted, Style};
use crate::block::ChartType;
use crate::diag::Level;
use crate::geometry::{Item, Role};
use crate::outline::{self, OutlineInks};
use serde_json::json;

/// Which rows and series an author's highlight leaves in colour.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Emphasis {
    /// Per source row: whether `highlight.include` matches it.
    rows: Vec<bool>,
    /// Per series: whether any of its drawn rows matches.
    series: Vec<bool>,
    /// Line and area recede by series, the other types by row.
    by_series: bool,
    /// Whether the rest of the chart recedes (`highlight.mute`); the highlighted marks take the
    /// outline either way.
    mutes: bool,
}

impl Emphasis {
    /// Whether the chart type reads `highlight`: line, area, bar, lollipop and scatter.
    fn honours(kind: ChartType) -> bool {
        matches!(
            kind,
            ChartType::Scatter | ChartType::Line | ChartType::Area | ChartType::Bar
        ) || kind.name() == "lollipop"
    }

    /// Whether `highlight.mute` is on: by default on line, area, bar and lollipop charts and off on
    /// a scatter, whose highlights are named points among coloured ones. Other types never mute.
    pub(crate) fn mutes(ctx: &Ctx) -> bool {
        let block = ctx.block;
        let Some(h) = &block.highlight else { return false };
        let kind = block.kind;
        if !Self::honours(kind) {
            false
        } else if kind == ChartType::Scatter {
            h.mute.unwrap_or(false)
        } else {
            h.mute.unwrap_or(true)
        }
    }

    /// Resolve the block's highlight against `members`, each a row the chart draws and its series.
    /// `None` when the block has no highlight, its type does not read one, or `include` matches no
    /// drawn row: a highlight that finds nothing mutes and outlines nothing. Every type but scatter
    /// warns here for each `include` value no row matches; a scatter's point names warn for it.
    pub(crate) fn resolve(ctx: &mut Ctx, members: &[(usize, usize)]) -> Option<Self> {
        let block = ctx.block;
        let h = block.highlight.as_ref()?;
        if block.kind != ChartType::Scatter {
            for v in &h.include {
                if !(0..ctx.row_count()).any(|row| ctx.row_text(row, &h.by).is_some_and(|t| t.eq_ignore_ascii_case(v)))
                {
                    ctx.check(
                        "unresolved-highlight",
                        Level::Warning,
                        format!("Highlight '{v}' matches no row"),
                        Some("Check the spelling against the data."),
                        Some("chart.highlight.include".into()),
                        None,
                        json!({"value": v}),
                    );
                }
            }
        }
        if !Self::honours(block.kind) {
            return None;
        }
        let mut emphasis = Emphasis {
            rows: vec![false; ctx.row_count()],
            series: vec![false; ctx.series.len()],
            by_series: matches!(block.kind, ChartType::Line | ChartType::Area),
            mutes: Self::mutes(ctx),
        };
        let mut any = false;
        for &(row, series) in members {
            if ctx
                .row_text(row, &h.by)
                .is_some_and(|t| h.include.iter().any(|v| t.eq_ignore_ascii_case(v)))
            {
                emphasis.rows[row] = true;
                if let Some(s) = emphasis.series.get_mut(series) {
                    *s = true;
                }
                any = true;
            }
        }
        any.then_some(emphasis)
    }

    /// Whether series `s` recedes as a whole: none of its rows is highlighted. Its legend entry,
    /// line-end and inside names and its automatic values go with it.
    pub(crate) fn mutes_series(&self, s: usize) -> bool {
        self.mutes && !self.series.get(s).copied().unwrap_or(true)
    }

    /// Whether the rest of the chart recedes: `highlight.mute` is on.
    pub(crate) fn mutes_rest(&self) -> bool {
        self.mutes
    }

    /// Whether the mark of `row` in series `s` recedes: its series on a line or area chart, the
    /// row itself on the other types.
    pub(crate) fn mutes_mark(&self, row: usize, s: usize) -> bool {
        if self.by_series {
            self.mutes_series(s)
        } else {
            self.mutes && !self.rows.get(row).copied().unwrap_or(true)
        }
    }

    /// Whether the mark of `row` in series `s` is one the author highlights.
    pub(crate) fn highlights(&self, row: usize, s: usize) -> bool {
        if self.by_series {
            self.series.get(s).copied().unwrap_or(false)
        } else {
            self.rows.get(row).copied().unwrap_or(false)
        }
    }
}

impl Emphasis {
    /// The highlighted series, in series order: ink an authored note keeps off, where a muted
    /// series is background it may cross.
    pub(crate) fn series(&self) -> Vec<usize> {
        (0..self.series.len()).filter(|&s| self.series[s]).collect()
    }

    /// The indices into `observations`, a panel's list in the order its painter made it, of the
    /// observations whose mark is highlighted.
    pub(crate) fn observations(&self, observations: &[crate::geometry::Observation]) -> Vec<usize> {
        observations
            .iter()
            .enumerate()
            .filter(|(_, o)| match (o.row, o.series) {
                (Some(row), Some(s)) => self.highlights(row, s),
                (_, Some(s)) => self.series.get(s).copied().unwrap_or(false),
                _ => false,
            })
            .map(|(k, _)| k)
            .collect()
    }
}

/// The outline every highlighted mark takes, at rest (FEA-CH-53): the paper line and the ink line
/// of the hover and the keyboard's mark, drawn as items over the panel's marks so every surface
/// shows them, a static export included. A line or an area outlines its highlighted series, the
/// other types the marks of each highlighted row.
pub(crate) fn rest_outline(ctx: &Ctx, out: &mut Painted) {
    let Some(emphasis) = &ctx.emphasis else {
        return;
    };
    let inks = OutlineInks::of(Style::rgba(ctx.style.surface), Style::rgba(ctx.style.ink));
    let kind = ctx.block.kind.name();
    for panel in &mut out.panels {
        let mut drawn = Vec::new();
        if emphasis.by_series {
            for s in emphasis.series() {
                drawn.extend(outline::series_outlined(panel, s, &inks, 1.0).unwrap_or_default());
            }
        } else {
            for k in emphasis.observations(&panel.observations) {
                drawn.extend(outline::emphasised(kind, panel, k, &inks, 1.0).unwrap_or_default());
            }
        }
        // An author's point note rings its point above every line, casing included: the ring
        // is the note's mark, and half of it under the highlighted line reads as a gap.
        if drawn.is_empty() {
            continue;
        }
        let (rings, rest): (Vec<Item>, Vec<Item>) = std::mem::take(&mut panel.items).into_iter().partition(|item| {
            matches!(
                item,
                Item::Point {
                    role: Role::Annotation,
                    ..
                }
            )
        });
        panel.items = rest;
        panel.items.extend(drawn);
        panel.items.extend(rings);
    }
}
