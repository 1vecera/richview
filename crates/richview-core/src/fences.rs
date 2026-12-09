//! Rich fences in Markdown: which are top-level blocks, which sit where a block cannot
//! (FEA-RP-53), which are a misspelled tag (FEA-RP-57) and which are a rich block written in
//! a fence that is not its own.

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};

/// One fenced code block whose info string is a rich tag.
pub(crate) struct Fence {
    /// Byte range of the whole fence in the scanned text.
    pub start: usize,
    pub end: usize,
    pub tag: String,
    /// The YAML between the fence lines.
    pub raw: String,
    /// Inside a list, a block quote or a footnote, where a rich block cannot render.
    pub nested: bool,
}

/// A fence whose info string is one edit away from a rich tag.
pub(crate) struct NearMiss {
    pub offset: usize,
    pub info: String,
    pub tag: &'static str,
}

/// A fence that was probably meant as a rich block but is not that tag's fence, so it prints as
/// code: the tag is a word of the info string (`yaml expand`), or the only top-level key of a
/// `yaml` fence, which holds the block's fields (`expand:` and then `title:` below it).
pub(crate) struct Misfence {
    pub offset: usize,
    /// The info string as written.
    pub info: String,
    /// The rich tag the author probably meant.
    pub tag: String,
    /// The tag is the fence's single top-level key, not a word of its info string.
    pub wrapped: bool,
}

fn container(tag: &Tag) -> bool {
    matches!(
        tag,
        Tag::List(_)
            | Tag::Item
            | Tag::BlockQuote(_)
            | Tag::FootnoteDefinition(_)
            | Tag::DefinitionList
            | Tag::DefinitionListDefinition
    )
}

fn container_end(tag: &TagEnd) -> bool {
    matches!(
        tag,
        TagEnd::List(_)
            | TagEnd::Item
            | TagEnd::BlockQuote(_)
            | TagEnd::FootnoteDefinition
            | TagEnd::DefinitionList
            | TagEnd::DefinitionListDefinition
    )
}

/// Every rich fence of `text`, in order, the near-miss tags and the misfenced blocks. CommonMark
/// decides what is a fence (indentation, longer fences, fences inside examples). `tags` holds the
/// registry's tags and any retired ones; a retired tag is a fence of its own but never a word to
/// look for in other fences.
pub(crate) fn scan(text: &str, tags: &[&str]) -> (Vec<Fence>, Vec<NearMiss>, Vec<Misfence>) {
    let mut fences = vec![];
    let mut misses = vec![];
    let mut misfences = vec![];
    let mut depth = 0usize;
    let mut current: Option<Fence> = None;
    // A `yaml` fence: its offset and text, read when it ends for a block written under its tag.
    let mut yaml: Option<(usize, String, String)> = None;
    for (event, range) in Parser::new_ext(text, crate::markdown::FLAGS).into_offset_iter() {
        match event {
            Event::Start(ref tag) if container(tag) => depth += 1,
            Event::End(ref tag) if container_end(tag) => depth = depth.saturating_sub(1),
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => {
                let info = info.trim().to_lowercase();
                if tags.contains(&info.as_str()) {
                    current = Some(Fence {
                        start: range.start,
                        end: range.end,
                        tag: info,
                        raw: String::new(),
                        nested: depth > 0,
                    });
                } else if docs_frame(&info) {
                    // A docs page writes `result table`, `result chart`, … and its build turns the
                    // fence into the live block and its source before core reads it; core meets
                    // the raw form only when a page is checked as written, and it is no mistake.
                } else if let Some(tag) = named_tag(&info, tags) {
                    misfences.push(Misfence {
                        offset: range.start,
                        info,
                        tag,
                        wrapped: false,
                    });
                } else if let Some(tag) = near_miss(&info, tags) {
                    misses.push(NearMiss {
                        offset: range.start,
                        info,
                        tag,
                    });
                } else if matches!(info.split_whitespace().next(), Some("yaml" | "yml")) {
                    yaml = Some((range.start, info, String::new()));
                }
            }
            Event::Text(raw) if current.is_some() || yaml.is_some() => {
                if let Some(fence) = current.as_mut() {
                    fence.raw.push_str(&raw);
                } else if let Some((_, _, body)) = yaml.as_mut() {
                    body.push_str(&raw);
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some(mut fence) = current.take() {
                    fence.end = fence.end.max(range.end);
                    fences.push(fence);
                }
                if let Some((offset, info, body)) = yaml.take()
                    && let Some(tag) = wrapped_tag(&body, tags)
                {
                    misfences.push(Misfence {
                        offset,
                        info,
                        tag,
                        wrapped: true,
                    });
                }
            }
            _ => {}
        }
    }
    (fences, misses, misfences)
}

/// Whether `info` opens a docs page's result frame: its first word is `result`.
fn docs_frame(info: &str) -> bool {
    info.split_whitespace().next() == Some("result")
}

/// The words of an info string, as `yaml expand`, `{.expand}` or `expand, open=true` write them.
fn info_words(info: &str) -> impl Iterator<Item = &str> {
    info.split(|c: char| c.is_whitespace() || matches!(c, ',' | '{' | '}'))
        .map(|word| word.trim_start_matches('.'))
        .filter(|word| !word.is_empty())
}

/// The rich tag that is a word of `info`, when `info` is more than that tag alone.
fn named_tag(info: &str, tags: &[&str]) -> Option<String> {
    info_words(info)
        .find(|word| rich(word, tags))
        .map(str::to_owned)
}

/// The rich tag that is the one top-level key of the YAML `body`, holding a mapping: the block's
/// fields written under its own tag. A YAML example of other keys, several keys or a plain
/// value under the key is just YAML.
fn wrapped_tag(body: &str, tags: &[&str]) -> Option<String> {
    let loaded = crate::yaml::load(body).ok()?;
    let map = loaded.value.as_object()?;
    let (key, value) = map.iter().next().filter(|_| map.len() == 1)?;
    let key = key.to_lowercase();
    (value.is_object() && rich(&key, tags)).then_some(key)
}

/// Whether `word` is one of the registry's rich tags, not a retired one.
fn rich(word: &str, tags: &[&str]) -> bool {
    tags.contains(&word) && crate::registry::retired_tag(word).is_none()
}

/// The rich tag `info` is one edit from: one letter different, one missing or extra (a plural
/// `s` included), or two adjacent letters swapped. Other info strings are ordinary code.
fn near_miss(info: &str, tags: &[&str]) -> Option<&'static str> {
    const LIVE: [&str; 8] = [
        "chart", "table", "metric", "callout", "image", "audio", "video", "embed",
    ];
    if info.len() < 4 || !info.is_ascii() || tags.contains(&info) {
        return None;
    }
    LIVE.into_iter().find(|tag| within_one_edit(info, tag))
}

fn within_one_edit(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Equal => {
            let diff: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
            match diff.as_slice() {
                [_] => true,
                [i, j] => *j == i + 1 && a[*i] == b[*j] && a[*j] == b[*i],
                _ => false,
            }
        }
        std::cmp::Ordering::Greater if a.len() == b.len() + 1 => skip_one(a, b),
        std::cmp::Ordering::Less if b.len() == a.len() + 1 => skip_one(b, a),
        _ => false,
    }
}

/// Whether removing one byte of `long` gives `short`.
fn skip_one(long: &[u8], short: &[u8]) -> bool {
    let prefix = long.iter().zip(short).take_while(|(x, y)| x == y).count();
    long[prefix + 1..] == short[prefix..]
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAGS: &[&str] = &["chart", "table", "metric", "callout"];

    #[test]
    fn near_misses_are_one_edit_away() {
        for (info, tag) in [
            ("tabel", "table"),
            ("charts", "chart"),
            ("metrc", "metric"),
            ("tble", "table"),
            ("tablee", "table"),
        ] {
            assert_eq!(near_miss(info, TAGS), Some(tag), "{info}");
        }
        for info in ["python", "mermaid", "sql", "json", "yaml", "text", "table"] {
            assert!(near_miss(info, &["table"]).is_none(), "{info}");
        }
        assert!(near_miss("mermaid", TAGS).is_none());
    }

    #[test]
    fn a_rich_tag_among_the_words_of_an_info_string_is_named() {
        for (info, tag) in [
            ("yaml table", "table"),
            ("metric yaml", "metric"),
            ("{.chart}", "chart"),
            ("yml, callout", "callout"),
            ("table {open=true}", "table"),
        ] {
            assert_eq!(named_tag(info, TAGS).as_deref(), Some(tag), "{info}");
        }
        for info in [
            "yaml",
            "python",
            "yaml chart-data context=x",
            "python title=\"table\"",
            "yaml tables",
            "yaml big",
        ] {
            assert!(named_tag(info, TAGS).is_none(), "{info}");
        }
    }

    #[test]
    fn a_docs_result_frame_is_not_a_misfence_but_a_result_word_elsewhere_still_is() {
        let text = "```result table wide\ntitle: A\n```\n\n```result chart\ntype: bar\n```\n\n```result expand\ntitle: A\n```\n";
        let (fences, misses, misfences) = scan(text, TAGS);
        assert!(fences.is_empty() && misses.is_empty() && misfences.is_empty());
        let (_, _, misfences) = scan("```yaml result table\ntitle: A\n```\n", TAGS);
        assert_eq!(misfences.len(), 1);
        assert!(docs_frame("result table") && !docs_frame("yaml result") && !docs_frame("results"));
    }

    #[test]
    fn only_a_single_tag_key_holding_a_mapping_is_a_wrapped_block() {
        assert_eq!(
            wrapped_tag("chart:\n  type: bar\n", TAGS).as_deref(),
            Some("chart")
        );
        for body in [
            "chart: bar\n",
            "chart:\n",
            "chart:\n  - a\n",
            "chart:\n  type: bar\ntitle: A\n",
            "name:\n  chart: {}\n",
            "chart: [\n",
            "",
        ] {
            assert!(wrapped_tag(body, TAGS).is_none(), "{body:?}");
        }
    }

    #[test]
    fn a_fence_in_a_list_or_quote_is_nested() {
        let text = "```chart\na: 1\n```\n\n- item\n\n  ```table\n  b: 2\n  ```\n\n> ```metric\n> c: 3\n> ```\n";
        let (fences, _, _) = scan(text, TAGS);
        let nested: Vec<(&str, bool)> = fences.iter().map(|f| (f.tag.as_str(), f.nested)).collect();
        assert_eq!(
            nested,
            [("chart", false), ("table", true), ("metric", true)]
        );
    }
}
