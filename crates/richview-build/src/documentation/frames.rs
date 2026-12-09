//! The result frame: one fenced block that a docs page shows twice, as the live result and as the
//! source that makes it, so the two cannot drift.
//!
//! A page writes the block once, with `result` in front of the rich tag:
//!
//! ````text
//! ```result table wide
//! title: Eight economies
//! data:
//!   csv: data/hero.csv
//! ```
//! *Source: World Bank.*
//! ````
//!
//! [`expand`] turns it into the live `table` fence, the table's source note when one follows
//! directly, and the same text again as a `rmd` code block, each between markers that
//! [`finish`] swaps for the frame's markup once the page is rendered. [`plain`] gives the
//! Markdown twin that agents read: the source alone, as a `rmd` block.
use super::{Result, escape};
use richview_core::RICH_TAGS;

/// A source of more lines than this opens collapsed under its summary.
const COLLAPSE_AFTER: usize = 24;

/// One frame of a page: what its fence asked for, and what the finished markup needs of it.
#[derive(Debug, PartialEq)]
pub(super) struct Frame {
    wide: bool,
    /// `Some(true)` keeps the source open, `Some(false)` collapses it, `None` collapses it when it
    /// is longer than [`COLLAPSE_AFTER`] lines.
    open: Option<bool>,
    /// `source=none` shows the live block alone, as when several variants of one table sit side
    /// by side and the page shows the source of the first.
    hidden: bool,
    lines: usize,
    playground: Option<String>,
}

impl Frame {
    fn folds(&self) -> bool {
        !self.open.unwrap_or(self.lines <= COLLAPSE_AFTER)
    }
}

/// A fence line: its character, how many of them, and the info string after them.
fn fence(line: &str) -> Option<(char, usize, &str)> {
    let trimmed = line.trim_start_matches(' ');
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let mark = trimmed.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let count = trimmed.chars().take_while(|c| *c == mark).count();
    let info = trimmed[count..].trim();
    (count >= 3 && !(mark == '`' && info.contains('`'))).then_some((mark, count, info))
}

fn closes(line: &str, mark: char, count: usize) -> bool {
    fence(line).is_some_and(|(found, n, info)| found == mark && n >= count && info.is_empty())
}

fn parse(info: &str, line: usize) -> Result<(String, Frame)> {
    let mut words = info.split_whitespace();
    words.next();
    let tag = words
        .next()
        .filter(|tag| RICH_TAGS.contains(tag))
        .ok_or_else(|| {
            format!("line {line}: a result fence names a rich tag after `result`, such as `result table`")
        })?;
    let mut frame = Frame {
        wide: false,
        open: None,
        hidden: false,
        lines: 0,
        playground: None,
    };
    for word in words {
        match word {
            "wide" => frame.wide = true,
            "source=open" => frame.open = Some(true),
            "source=closed" => frame.open = Some(false),
            "source=none" => frame.hidden = true,
            // The context a documented example is checked in; the page does not use it.
            _ if word.starts_with("context=") => {}
            _ => match word.strip_prefix("playground=") {
                Some(path)
                    if path.starts_with('/') && !path.contains(['"', '<', '>', '\'', '&', ' ']) =>
                {
                    frame.playground = Some(path.to_owned());
                }
                _ => {
                    return Err(format!(
                        "line {line}: `{word}` is not a result option (wide, source=open, source=closed, source=none, playground=/path)"
                    )
                    .into());
                }
            },
        }
    }
    Ok((tag.to_owned(), frame))
}

/// Whether a line is the one-line note a table keeps under it: an emphasised paragraph that
/// starts with `Source:` or `Note:`.
fn is_note(line: &str) -> bool {
    ["*Source:", "*Note:", "_Source:", "_Note:"]
        .iter()
        .any(|start| line.starts_with(start))
}

/// Whether the paragraph that ends on the line before `next` is complete: the text ends, a blank
/// line follows, or a `:::` container line does, as when a frame is the last block of a column.
fn ends_paragraph(next: Option<&&str>) -> bool {
    next.is_none_or(|line| line.trim().is_empty() || line.starts_with(":::"))
}

/// The body of the first top-level `tag` fence of `text` (a report or a page), and the one-line
/// source note that follows it directly: the one text a result frame shows twice.
pub(super) fn first_fence(text: &str, tag: &str) -> Option<(String, Option<String>)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut inside: Option<(char, usize)> = None;
    let mut found: Option<(usize, usize, usize)> = None;
    let mut at = 0;
    while at < lines.len() {
        if let Some((mark, count)) = inside {
            if closes(lines[at], mark, count) {
                inside = None;
            }
        } else if let Some((mark, count, info)) = fence(lines[at]) {
            if mark == '`' && info == tag {
                let end = (at + 1..lines.len()).find(|&n| closes(lines[n], mark, count))?;
                found = Some((at + 1, end, count));
                break;
            }
            inside = Some((mark, count));
        }
        at += 1;
    }
    let (start, end, _) = found?;
    let mut next = end + 1;
    while next < lines.len() && lines[next].trim().is_empty() {
        next += 1;
    }
    let note = (next < lines.len() && is_note(lines[next]) && ends_paragraph(lines.get(next + 1)))
        .then(|| lines[next].to_owned());
    Some((lines[start..end].join("\n"), note))
}

/// The longest run of backticks that starts a line of `body`.
fn longest_fence(body: &[&str]) -> usize {
    body.iter()
        .map(|line| line.trim_start().chars().take_while(|c| *c == '`').count())
        .max()
        .unwrap_or(0)
}

/// Replaces each top-level result fence of `source` with the live block, its source note, a
/// marker, and the same text as source; returns the new text and the frames in page order.
/// Fences inside another fence stay as written, so a page can show the syntax itself.
pub(super) fn expand(source: &str) -> Result<(String, Vec<Frame>)> {
    rewrite(source, false)
}

/// The Markdown twin of a page for agents: each result fence becomes its source, as a `rmd`
/// block, with its note after it.
pub(super) fn plain(source: &str) -> Result<String> {
    Ok(rewrite(source, true)?.0)
}

fn rewrite(source: &str, twin: bool) -> Result<(String, Vec<Frame>)> {
    let lines: Vec<&str> = source.lines().collect();
    let mut out = String::with_capacity(source.len() + 1024);
    let mut frames = Vec::new();
    let mut inside: Option<(char, usize)> = None;
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        if let Some((mark, count)) = inside {
            if closes(line, mark, count) {
                inside = None;
            }
        } else if let Some((mark, count, info)) = fence(line) {
            if mark != '`' || info.split_whitespace().next() != Some("result") {
                inside = Some((mark, count));
            } else {
                let number = at + 1;
                let (tag, mut frame) = parse(info, number)?;
                let end = (at + 1..lines.len())
                    .find(|&n| closes(lines[n], mark, count))
                    .ok_or_else(|| format!("line {number}: this result fence is never closed"))?;
                let body = &lines[at + 1..end];
                frame.lines = body.len();
                let ticks = "`".repeat(count);
                let outer = "`".repeat((count + 1).max(longest_fence(body) + 1).max(4));
                let text = body.join("\n");
                let mut after = end + 1;
                let mut note = None;
                let mut skipped = after;
                while skipped < lines.len() && lines[skipped].trim().is_empty() {
                    skipped += 1;
                }
                if skipped < lines.len()
                    && is_note(lines[skipped])
                    && ends_paragraph(lines.get(skipped + 1))
                {
                    note = Some(lines[skipped]);
                    after = skipped + 1;
                }
                let shown = format!("{outer}rmd\n{ticks}{tag}\n{text}\n{ticks}\n{outer}\n");
                if twin {
                    out.push_str(&shown);
                    if let Some(note) = note {
                        out.push_str(&format!("\n{note}\n"));
                    }
                } else {
                    let n = frames.len();
                    out.push_str(&format!(
                        "\n{{{{result:{n}:open}}}}\n\n{ticks}{tag}\n{text}\n{ticks}\n"
                    ));
                    if let Some(note) = note {
                        out.push_str(&format!("\n{note}\n"));
                    }
                    let shown = if frame.hidden {
                        String::new()
                    } else {
                        format!("{shown}\n")
                    };
                    out.push_str(&format!(
                        "\n{{{{result:{n}:source}}}}\n\n{shown}{{{{result:{n}:close}}}}\n\n"
                    ));
                    frames.push(frame);
                }
                at = after;
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
        at += 1;
    }
    Ok((out, frames))
}

fn swap(html: &mut String, number: usize, part: &str, markup: &str) -> Result<()> {
    let marker = format!("<p>{{{{result:{number}:{part}}}}}</p>");
    if html.matches(&marker).count() != 1 {
        return Err(format!("result frame {number} lost its {part} marker").into());
    }
    *html = html.replacen(&marker, markup, 1);
    Ok(())
}

/// Swaps the markers of the rendered page for the frames' markup: the live block on top, the
/// source under it (collapsed when long), and the playground link last.
pub(super) fn finish(html: &str, frames: &[Frame]) -> Result<String> {
    let mut html = html.to_owned();
    for (number, frame) in frames.iter().enumerate() {
        let wide = if frame.wide { " docs-result--wide" } else { "" };
        swap(
            &mut html,
            number,
            "open",
            &format!("<div class=\"docs-result{wide}\"><div class=\"docs-result__live\">"),
        )?;
        let (fold, unfold) = if frame.folds() {
            (
                format!(
                    "<details class=\"docs-result__fold\"><summary><span>Source</span><span class=\"docs-result__lines\">{} lines</span></summary>",
                    frame.lines
                ),
                "</details>",
            )
        } else {
            (String::new(), "")
        };
        let source = if frame.hidden {
            "</div>".to_owned()
        } else {
            format!("</div><div class=\"docs-result__source\">{fold}")
        };
        swap(&mut html, number, "source", &source)?;
        let play = frame.playground.as_ref().map_or_else(String::new, |path| {
            format!(
                "<a class=\"docs-result__play\" href=\"/playground?src={}\">Open in playground <span aria-hidden=\"true\">↗</span></a>",
                escape(path)
            )
        });
        let close = if frame.hidden {
            "</div>".to_owned()
        } else {
            format!("{unfold}{play}</div></div>")
        };
        swap(&mut html, number, "close", &close)?;
    }
    Ok(html)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "Intro.\n\n```result table wide playground=/examples/x/report.rmd\ntitle: A\ndata:\n  csv: data/a.csv\n```\n\n*Source: here.*\n\nAfter.\n";

    #[test]
    fn a_result_fence_becomes_the_live_block_its_note_and_the_same_text_as_source() {
        let (text, frames) = expand(PAGE).unwrap();
        assert_eq!(
            frames,
            [Frame {
                wide: true,
                open: None,
                hidden: false,
                lines: 3,
                playground: Some("/examples/x/report.rmd".into())
            }]
        );
        let live = "```table\ntitle: A\ndata:\n  csv: data/a.csv\n```\n\n*Source: here.*\n\n{{result:0:source}}";
        assert!(text.contains(live), "{text}");
        assert!(
            text.contains("````rmd\n```table\ntitle: A\ndata:\n  csv: data/a.csv\n```\n````\n")
        );
        assert!(text.starts_with("Intro.\n"));
        assert!(text.trim_end().ends_with("After."));
        assert_eq!(text.matches("title: A").count(), 2, "one text, shown twice");
    }

    #[test]
    fn a_note_directly_above_a_container_line_still_belongs_to_the_frame() {
        let page = "::: column\n```result table\ntitle: A\n```\n*Source: here.*\n:::\n";
        let (text, _) = expand(page).unwrap();
        let note = text.find("*Source: here.*").unwrap();
        let marker = text.find("{{result:0:source}}").unwrap();
        assert!(note < marker, "the note stays with the live block: {text}");
        assert!(text.contains("{{result:0:close}}\n\n:::"), "{text}");
    }

    #[test]
    fn a_reports_first_table_and_its_note_are_the_text_a_frame_shows() {
        let report = "---\ntitle: T\n---\n\n````text\n```table\nnot: this\n```\n````\n\n```table\ntitle: A\n```\n\n*Source: here.*\n\nMore.\n";
        let (body, note) = first_fence(report, "table").unwrap();
        assert_eq!(body, "title: A");
        assert_eq!(note.as_deref(), Some("*Source: here.*"));
        assert!(first_fence("no fence\n", "table").is_none());
        assert_eq!(
            first_fence("```table\na: 1\n```\nText.\n", "table")
                .unwrap()
                .1,
            None
        );
    }

    #[test]
    fn a_result_fence_inside_another_fence_is_left_as_written() {
        let page = "````text\n```result table\ntitle: A\n```\n````\n";
        let (text, frames) = expand(page).unwrap();
        assert!(frames.is_empty());
        assert_eq!(text, page);
    }

    #[test]
    fn a_fence_that_cannot_work_names_its_line() {
        for (page, message) in [
            (
                "a\n```result\nx\n```\n",
                "line 2: a result fence names a rich tag",
            ),
            (
                "```result nonsense\nx\n```\n",
                "a result fence names a rich tag",
            ),
            (
                "```result table\nx\n",
                "line 1: this result fence is never closed",
            ),
            (
                "```result table loud\nx\n```\n",
                "`loud` is not a result option",
            ),
            (
                "```result table playground=data:x\nx\n```\n",
                "is not a result option",
            ),
        ] {
            let error = expand(page).unwrap_err().to_string();
            assert!(error.contains(message), "{page:?}: {error}");
        }
    }

    #[test]
    fn a_fence_inside_the_body_widens_the_outer_fence() {
        let page = "````result callout\ntext: |\n  ```sh\n  ls\n  ```\n````\n";
        let (text, _) = expand(page).unwrap();
        assert!(text.contains("`````rmd\n````callout\n"), "{text}");
        assert!(text.contains("\n````\n`````\n"), "{text}");
    }

    #[test]
    fn a_frame_in_a_column_leaves_the_columns_closing_line_alone() {
        let page = "::: column\n```result table\na: 1\n```\n:::\n";
        let (text, _) = expand(page).unwrap();
        assert!(text.contains("{{result:0:close}}\n\n:::\n"), "{text}");
    }

    #[test]
    fn a_long_source_opens_collapsed_and_a_short_one_open_unless_told() {
        let long = format!(
            "```result table\n{}```\n",
            "a: 1\n".repeat(COLLAPSE_AFTER + 1)
        );
        let (_, frames) = expand(&long).unwrap();
        assert!(frames[0].folds());
        let (_, frames) = expand(PAGE).unwrap();
        assert!(!frames[0].folds());
        let (_, frames) = expand("```result table source=closed\na: 1\n```\n").unwrap();
        assert!(frames[0].folds());
        let (_, frames) = expand(&long.replace("table", "table source=open")).unwrap();
        assert!(!frames[0].folds());
    }

    #[test]
    fn the_twin_for_agents_keeps_the_source_and_the_note_only() {
        let twin = plain(PAGE).unwrap();
        assert_eq!(
            twin,
            "Intro.\n\n````rmd\n```table\ntitle: A\ndata:\n  csv: data/a.csv\n```\n````\n\n*Source: here.*\n\nAfter.\n"
        );
    }

    #[test]
    fn a_frame_without_its_source_shows_the_live_block_alone_on_the_page_and_the_source_to_agents()
    {
        let page = "```result table source=none\ntitle: A\n```\n";
        let (text, frames) = expand(page).unwrap();
        assert!(!text.contains("rmd"), "no source block on the page: {text}");
        let html = text
            .lines()
            .filter(|line| line.starts_with("{{result:"))
            .map(|line| format!("<p>{line}</p>"))
            .collect::<String>();
        let done = finish(&html, &frames).unwrap();
        assert_eq!(done.matches("<div").count(), done.matches("</div>").count());
        assert!(!done.contains("docs-result__source"), "{done}");
        assert!(
            plain(page)
                .unwrap()
                .contains("````rmd\n```table\ntitle: A\n```\n````")
        );
    }

    #[test]
    fn finishing_swaps_every_marker_and_balances_the_markup() {
        let (text, frames) = expand(PAGE).unwrap();
        let html = text
            .lines()
            .filter(|line| line.starts_with("{{result:"))
            .map(|line| format!("<p>{line}</p>"))
            .collect::<String>();
        let done = finish(&html, &frames).unwrap();
        assert_eq!(done.matches("<div").count(), done.matches("</div>").count());
        assert!(done.starts_with("<div class=\"docs-result docs-result--wide\">"));
        assert!(done.contains("href=\"/playground?src=/examples/x/report.rmd\""));
        assert!(!done.contains("{{result"));
        assert!(!done.contains("<details"), "three lines stay open");
        assert!(finish("<p>no markers</p>", &frames).is_err());
    }
}
