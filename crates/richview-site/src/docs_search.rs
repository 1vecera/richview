//! Documentation search: which entries of `/docs/search.json` answer a query, and in what order.
//! The page's script (`docs_ui`) asks and draws the list; the choosing lives here so that it is
//! tested natively.
//!
//! An entry is `{title, url, text}`. A guide's entry has no `#` in its address and its `text` is
//! its title; a section's entry has one, a title of the form "Guide: Section" and the section's
//! heading as its `text`.
use serde_json::Value;
use std::collections::HashMap;

/// The most links the list shows.
const LIMIT: usize = 12;
/// The most guides offered when nothing matches.
const NEAREST: usize = 5;
/// The guides to start from when nothing is near the query. Their titles come from the index.
const START_HERE: [&str; 4] = [
    "/docs/install",
    "/docs/first-report",
    "/docs/charts",
    "/docs/reference",
];
/// The words of a question that say nothing about the page it needs.
const FILLER: &[&str] = &[
    "a", "an", "and", "are", "can", "could", "do", "does", "for", "how", "i", "in", "is", "it",
    "me", "my", "of", "on", "or", "the", "to", "we", "what", "where", "which", "with", "you",
];

/// What the list shows for a query: a line above the links when nothing matched them exactly, and
/// the links as title and address.
pub(crate) struct Answer {
    pub(crate) note: Option<String>,
    pub(crate) links: Vec<(String, String)>,
}

fn field<'a>(entry: &'a Value, name: &str) -> &'a str {
    entry[name].as_str().unwrap_or_default()
}

fn is_guide(entry: &Value) -> bool {
    !field(entry, "url").contains('#')
}

/// The entries that answer `query`, best first; when none does, the nearest guides, or the guides
/// to start from.
pub(crate) fn answer(entries: &[Value], query: &str) -> Answer {
    let term = query.trim().to_lowercase();
    let words: Vec<&str> = term.split_whitespace().collect();
    let mut found: Vec<&Value> = entries
        .iter()
        .filter(|entry| field(entry, "url").starts_with("/docs/"))
        .filter(|entry| {
            let title = field(entry, "title").to_lowercase();
            words.iter().all(|word| title.contains(word))
        })
        .collect();
    found.sort_by_key(|entry| rank(entry, &term));
    if !found.is_empty() {
        return Answer {
            note: None,
            links: found
                .iter()
                .take(LIMIT)
                .map(|entry| {
                    (
                        field(entry, "title").to_owned(),
                        field(entry, "url").to_owned(),
                    )
                })
                .collect(),
        };
    }
    let near = nearest_guides(entries, &significant(&term));
    if !near.is_empty() {
        return Answer {
            note: Some(format!(
                "No guide has all of “{}”. Nearest guides:",
                query.trim()
            )),
            links: near,
        };
    }
    let start: Vec<(String, String)> = START_HERE
        .iter()
        .filter_map(|url| {
            entries
                .iter()
                .find(|entry| field(entry, "url") == *url)
                .map(|entry| (field(entry, "title").to_owned(), (*url).to_owned()))
        })
        .collect();
    Answer {
        note: (!start.is_empty())
            .then(|| format!("Nothing matches “{}”. Start with:", query.trim())),
        links: start,
    }
}

/// How a matching entry ranks, best first: a guide whose title starts with the query, a guide
/// whose title only contains it, a section whose heading starts with it, any other section. A
/// guide stands above a section of another page for the same word; shorter titles come first
/// within a tier.
fn rank(entry: &Value, term: &str) -> (u8, usize) {
    let starts = field(entry, "text").to_lowercase().starts_with(term);
    let tier = match (is_guide(entry), starts) {
        (true, true) => 0,
        (true, false) => 1,
        (false, true) => 2,
        (false, false) => 3,
    };
    (tier, field(entry, "title").len())
}

/// The words of a question that name something: lower case, without punctuation at either end and
/// without the filler a question is made of ("how do I install?" names "install").
fn significant(term: &str) -> Vec<String> {
    term.split_whitespace()
        .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()).to_owned())
        .filter(|word| !word.is_empty() && !FILLER.contains(&word.as_str()))
        .collect()
}

/// The guides nearest to `words`: a word in a guide's title counts two, a word in one of its
/// sections' headings counts one. Best first; empty when no word is found anywhere.
fn nearest_guides(entries: &[Value], words: &[String]) -> Vec<(String, String)> {
    // The words found in a guide's title and in its sections, one bit for each word.
    struct Hits {
        title: String,
        in_title: u32,
        in_sections: u32,
    }
    let mut guides: HashMap<&str, Hits> = HashMap::new();
    for entry in entries {
        let url = field(entry, "url");
        if !url.starts_with("/docs/") {
            continue;
        }
        let page = url.split('#').next().unwrap_or(url);
        let hits = guides.entry(page).or_insert_with(|| Hits {
            title: String::new(),
            in_title: 0,
            in_sections: 0,
        });
        let guide = is_guide(entry);
        if guide {
            hits.title = field(entry, "title").to_owned();
        }
        let text = field(entry, "text").to_lowercase();
        for (bit, word) in words.iter().take(32).enumerate() {
            if text.contains(word.as_str()) {
                if guide {
                    hits.in_title |= 1 << bit;
                } else {
                    hits.in_sections |= 1 << bit;
                }
            }
        }
    }
    let mut near: Vec<(u32, &str, &Hits)> = guides
        .iter()
        .filter(|(_, hits)| !hits.title.is_empty())
        .map(|(url, hits)| {
            (
                2 * hits.in_title.count_ones() + (hits.in_sections & !hits.in_title).count_ones(),
                *url,
                hits,
            )
        })
        .filter(|(score, _, _)| *score > 0)
        .collect();
    near.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(a.2.title.len().cmp(&b.2.title.len()))
            .then(a.1.cmp(b.1))
    });
    near.into_iter()
        .take(NEAREST)
        .map(|(_, url, hits)| (hits.title.clone(), url.to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// The shape of the built index: a guide's entry, then one entry for each of its sections.
    fn index() -> Vec<Value> {
        let guide = |title: &str, url: &str| json!({"title": title, "url": url, "text": title});
        let section = |guide: &str, url: &str, label: &str| json!({"title": format!("{guide}: {label}"), "url": url, "text": label});
        vec![
            guide("Rust", "/docs/charts-rust"),
            section("Rust", "/docs/charts-rust#install", "Install"),
            guide("Install RichView", "/docs/install"),
            section("Install RichView", "/docs/install#linux", "Linux"),
            guide("Python & notebooks", "/docs/charts-python"),
            section(
                "Python & notebooks",
                "/docs/charts-python#install",
                "Install",
            ),
            guide("Your first report", "/docs/first-report"),
            section(
                "Your first report",
                "/docs/first-report#agent",
                "Give your agent the job",
            ),
            guide("Export HTML & PDF", "/docs/export"),
            guide("Format reference", "/docs/reference"),
            section("Format reference", "/docs/reference#pdf", "PDF output"),
            guide("The chart gallery", "/docs/charts"),
            json!({"title": "Elsewhere", "url": "/other/page", "text": "Elsewhere"}),
        ]
    }

    fn titles(answer: &Answer) -> Vec<&str> {
        answer
            .links
            .iter()
            .map(|(title, _)| title.as_str())
            .collect()
    }

    #[test]
    fn a_guide_ranks_above_a_section_of_another_page_for_the_same_word() {
        let answer = answer(&index(), "install");
        assert!(answer.note.is_none());
        // The guide leads although "Rust: Install" is the shorter title; the guide's own section is last.
        assert_eq!(
            titles(&answer),
            [
                "Install RichView",
                "Rust: Install",
                "Python & notebooks: Install",
                "Install RichView: Linux"
            ]
        );
    }

    #[test]
    fn a_guide_that_only_contains_the_word_still_leads_the_sections_that_start_with_it() {
        let answer = answer(&index(), "pdf");
        assert_eq!(
            titles(&answer),
            ["Export HTML & PDF", "Format reference: PDF output"]
        );
    }

    #[test]
    fn every_word_must_be_in_the_title_and_an_address_outside_the_docs_is_skipped() {
        assert_eq!(
            titles(&answer(&index(), "first report"))[0],
            "Your first report"
        );
        let answer = answer(&index(), "elsewhere");
        assert!(titles(&answer).iter().all(|title| *title != "Elsewhere"));
    }

    #[test]
    fn a_question_with_no_match_offers_the_nearest_guides() {
        let answer = answer(&index(), "how do I install?");
        assert_eq!(
            answer.note.as_deref(),
            Some("No guide has all of “how do I install?”. Nearest guides:")
        );
        // Guides only, the one named "Install" first, then the pages with an install section.
        assert_eq!(
            titles(&answer),
            ["Install RichView", "Rust", "Python & notebooks"]
        );
        assert!(answer.links.iter().all(|(_, url)| !url.contains('#')));
    }

    #[test]
    fn a_query_that_names_nothing_offers_the_guides_to_start_from() {
        let answer = answer(&index(), "zzzz qqqq");
        assert_eq!(
            answer.note.as_deref(),
            Some("Nothing matches “zzzz qqqq”. Start with:")
        );
        assert_eq!(
            titles(&answer),
            [
                "Install RichView",
                "Your first report",
                "The chart gallery",
                "Format reference"
            ]
        );
        // A question made only of filler words names nothing either.
        assert!(answer_note(&index(), "how do i"));
    }

    fn answer_note(entries: &[Value], query: &str) -> bool {
        answer(entries, query)
            .note
            .is_some_and(|note| note.starts_with("Nothing matches"))
    }

    #[test]
    fn an_empty_index_offers_nothing_to_draw() {
        let answer = answer(&[], "install");
        assert!(answer.note.is_none() && answer.links.is_empty());
    }
}
