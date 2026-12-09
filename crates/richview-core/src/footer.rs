//! The report's footer (FEA-RP-06, STY-04): a small line at the end of every report, and a big
//! footer for an author who asks for one.
//!
//! The author writes `footer` in a style file, so a company's footer travels with its house style,
//! and in the frontmatter, where a report changes it for itself; the frontmatter's fields replace
//! the style's field by field. The vocabulary is closed: text is plain, every link is an http,
//! https, mailto or tel address, and a value outside it is reported and left out while the rest of
//! the footer stays (INT-28, ARC-12, ARC-13).
//!
//! | Field | Holds |
//! | --- | --- |
//! | `name` | the owner's name, as plain text |
//! | `link` | where the name leads |
//! | `size` | `small` or `big`, to force one footer |
//! | `address` | lines of plain text |
//! | `contact` | lines, each text with an optional link |
//! | `sections` | up to six: a `heading` and `links`, each text with an optional link |
//! | `legal` | one line under the big footer's columns |
//!
//! The footer is big when `size: big`, or when an address, contact lines or sections are set and
//! `size` does not say `small`.

use crate::{Diagnostic, escape};
use serde_json::{Map, Value, json};

/// The words `size` takes.
const SIZES: [&str; 2] = ["small", "big"];
const KEYS: [&str; 7] = [
    "name", "link", "size", "address", "contact", "sections", "legal",
];
const ITEM_KEYS: [&str; 2] = ["text", "link"];
const SECTION_KEYS: [&str; 2] = ["heading", "links"];
const MAX_TEXT: usize = 120;
const MAX_HEADING: usize = 60;
const MAX_LEGAL: usize = 300;
const MAX_LINK: usize = 500;
const MAX_ADDRESS: usize = 6;
const MAX_CONTACT: usize = 6;
const MAX_SECTIONS: usize = 6;
const MAX_LINKS: usize = 12;

/// Whether `target` is an address a footer may link to: absolute, http, https, mailto or tel,
/// with no credentials in it, and one the Markdown links of the report accept too.
fn safe_target(target: &str) -> bool {
    let target = target.trim();
    target.len() <= MAX_LINK
        && crate::markdown::safe_link(target)
        && url::Url::parse(target).is_ok_and(|url| {
            matches!(url.scheme(), "http" | "https" | "mailto" | "tel")
                && url.username().is_empty()
                && url.password().is_none()
                && (!matches!(url.scheme(), "http" | "https") || url.host_str().is_some())
        })
}

/// Plain text of up to `max` characters on one line.
fn plain(value: &Value, max: usize) -> Option<String> {
    let text = value.as_str()?.trim();
    (!text.is_empty() && text.chars().count() <= max && !text.chars().any(char::is_control))
        .then(|| text.to_owned())
}

/// The findings of one `footer` value, rooted at `root` (`styles[0].footer`).
struct Check<'a> {
    root: &'a str,
    found: &'a mut Vec<Diagnostic>,
}

impl Check<'_> {
    fn path(&self, tail: &str) -> String {
        if tail.is_empty() {
            self.root.to_owned()
        } else {
            format!("{}.{tail}", self.root)
        }
    }

    fn name(tail: &str) -> String {
        if tail.is_empty() {
            "footer".to_owned()
        } else {
            format!("footer.{tail}")
        }
    }

    fn bad(&mut self, tail: &str, expected: &str) {
        let name = Self::name(tail);
        let path = self.path(tail);
        self.found.push(
            Diagnostic::new(
                "warning",
                "style.schema",
                format!("Invalid value for '{name}': expected {expected}. The leaf is skipped"),
                path,
            )
            .expected(expected.to_owned())
            .fix(format!("Set `{name}` to {expected}, or remove it.")),
        );
    }

    fn too_many(&mut self, tail: &str, max: usize, what: &str) {
        let name = Self::name(tail);
        let path = self.path(tail);
        self.found.push(
            Diagnostic::new(
                "warning",
                "style.schema",
                format!("'{name}' holds more than {max} {what}; the first {max} stay"),
                path,
            )
            .fix(format!("Keep {max} {what} or fewer in `{name}`.")),
        );
    }

    fn blocked(&mut self, tail: &str) {
        let path = self.path(tail);
        self.found.push(
            Diagnostic::new(
                "warning",
                "security.link",
                "Blocked a footer link whose target is not an http, https, mailto or tel address; the text stays unlinked",
                path,
            )
            .fix("Link to an http(s), mailto or tel address."),
        );
    }

    fn unknown(&mut self, tail: &str, key: &str, known: &[&str]) {
        let name = Self::name(tail);
        let path = self.path(tail);
        let (message, fix) = match crate::walker::nearest(key, known) {
            Some(near) => (
                format!("Unknown style key '{name}'; did you mean '{near}'? The leaf is skipped"),
                format!("Rename `{key}` to `{near}`, or remove it."),
            ),
            None => (
                format!("Unknown style key '{name}'. The leaf is skipped"),
                format!(
                    "Remove `{key}`; this part of the footer takes {}.",
                    list(known)
                ),
            ),
        };
        self.found
            .push(Diagnostic::new("warning", "style.unknown-key", message, path).fix(fix));
    }

    fn text(&mut self, tail: &str, value: &Value, max: usize) -> Option<String> {
        let text = plain(value, max);
        if text.is_none() {
            self.bad(
                tail,
                &format!("plain text of up to {max} characters on one line"),
            );
        }
        text
    }

    /// An address that is safe to link, or nothing: the text beside it stays.
    fn link(&mut self, tail: &str, value: &Value) -> Option<String> {
        let Some(target) = value.as_str() else {
            self.bad(tail, "an http, https, mailto or tel address");
            return None;
        };
        if safe_target(target) {
            Some(target.trim().to_owned())
        } else {
            self.blocked(tail);
            None
        }
    }

    /// A line of text, or a mapping of `text` and `link`.
    fn item(&mut self, tail: &str, value: &Value) -> Option<Value> {
        match value {
            Value::String(_) => self
                .text(tail, value, MAX_TEXT)
                .map(|text| json!({ "text": text })),
            Value::Object(map) => {
                let (mut text, mut link) = (None, None);
                for (key, value) in map {
                    let at = format!("{tail}.{key}");
                    match key.as_str() {
                        "text" => text = self.text(&at, value, MAX_TEXT),
                        "link" => link = self.link(&at, value),
                        _ => self.unknown(&at, key, &ITEM_KEYS),
                    }
                }
                let Some(text) = text else {
                    if !map.contains_key("text") {
                        self.bad(tail, "a line of text, or a mapping with `text` and `link`");
                    }
                    return None;
                };
                let mut item = Map::new();
                item.insert("text".into(), json!(text));
                if let Some(link) = link {
                    item.insert("link".into(), json!(link));
                }
                Some(Value::Object(item))
            }
            _ => {
                self.bad(tail, "a line of text, or a mapping with `text` and `link`");
                None
            }
        }
    }

    fn items(&mut self, tail: &str, value: &Value, max: usize) -> Vec<Value> {
        let Value::Array(list) = value else {
            self.bad(tail, "a list of lines");
            return vec![];
        };
        let mut kept = vec![];
        for (index, item) in list.iter().enumerate() {
            if kept.len() == max {
                self.too_many(tail, max, "lines");
                break;
            }
            kept.extend(self.item(&format!("{tail}[{index}]"), item));
        }
        kept
    }

    fn address(&mut self, value: &Value) -> Vec<String> {
        let rows: Vec<Value> = match value {
            // A block of text has one line to a row.
            Value::String(block) => block
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(|line| Value::String(line.to_owned()))
                .collect(),
            Value::Array(list) => list.clone(),
            _ => {
                self.bad(
                    "address",
                    "a list of lines, or a text with one line to a row",
                );
                return vec![];
            }
        };
        let mut kept = vec![];
        for (index, row) in rows.iter().enumerate() {
            if kept.len() == MAX_ADDRESS {
                self.too_many("address", MAX_ADDRESS, "lines");
                break;
            }
            kept.extend(self.text(&format!("address[{index}]"), row, MAX_TEXT));
        }
        kept
    }

    fn section(&mut self, tail: &str, value: &Value) -> Option<Value> {
        let Value::Object(map) = value else {
            self.bad(tail, "a mapping with a `heading` and `links`");
            return None;
        };
        let before = self.found.len();
        let (mut heading, mut links) = (None, vec![]);
        for (key, value) in map {
            let at = format!("{tail}.{key}");
            match key.as_str() {
                "heading" => heading = self.text(&at, value, MAX_HEADING),
                "links" => links = self.items(&at, value, MAX_LINKS),
                _ => self.unknown(&at, key, &SECTION_KEYS),
            }
        }
        match heading {
            Some(heading) if !links.is_empty() => {
                Some(json!({ "heading": heading, "links": links }))
            }
            _ => {
                // A section that lost its heading or every link to a finding above has said why.
                if self.found.len() == before {
                    self.bad(tail, "a mapping with a `heading` and at least one link");
                }
                None
            }
        }
    }

    fn sections(&mut self, value: &Value) -> Vec<Value> {
        let Value::Array(list) = value else {
            self.bad("sections", "a list of sections");
            return vec![];
        };
        let mut kept = vec![];
        for (index, section) in list.iter().enumerate() {
            if kept.len() == MAX_SECTIONS {
                self.too_many("sections", MAX_SECTIONS, "sections");
                break;
            }
            kept.extend(self.section(&format!("sections[{index}]"), section));
        }
        kept
    }
}

fn list(words: &[&str]) -> String {
    words
        .iter()
        .map(|word| format!("`{word}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A `footer` value, checked against the vocabulary: what stays, in its normal form, or nothing.
/// Bad values are reported at `root` and left out; the rest of the footer stays. One word,
/// `small` or `big`, stands for `{size: …}`.
pub(crate) fn clean(value: &Value, root: &str, found: &mut Vec<Diagnostic>) -> Option<Value> {
    let mut check = Check { root, found };
    let map = match value {
        Value::String(word) if SIZES.contains(&word.as_str()) => {
            return Some(json!({ "size": word }));
        }
        Value::Object(map) => map,
        _ => {
            check.bad("", "a mapping, or one word: small or big");
            return None;
        }
    };
    let mut out = Map::new();
    for (key, value) in map {
        match key.as_str() {
            "name" => {
                if let Some(text) = check.text("name", value, MAX_TEXT) {
                    out.insert("name".into(), json!(text));
                }
            }
            "link" => {
                if let Some(link) = check.link("link", value) {
                    out.insert("link".into(), json!(link));
                }
            }
            "size" => match value.as_str().filter(|word| SIZES.contains(word)) {
                Some(word) => {
                    out.insert("size".into(), json!(word));
                }
                None => check.bad("size", "small or big"),
            },
            "address" => {
                let lines = check.address(value);
                if !lines.is_empty() {
                    out.insert("address".into(), json!(lines));
                }
            }
            "contact" => {
                let lines = check.items("contact", value, MAX_CONTACT);
                if !lines.is_empty() {
                    out.insert("contact".into(), Value::Array(lines));
                }
            }
            "sections" => {
                let sections = check.sections(value);
                if !sections.is_empty() {
                    out.insert("sections".into(), Value::Array(sections));
                }
            }
            "legal" => {
                if let Some(text) = check.text("legal", value, MAX_LEGAL) {
                    out.insert("legal".into(), json!(text));
                }
            }
            _ => check.unknown(key, key, &KEYS),
        }
    }
    (!out.is_empty()).then_some(Value::Object(out))
}

/// One line of text and where it leads, when it leads anywhere.
struct Item {
    text: String,
    link: Option<String>,
}

struct Section {
    heading: String,
    links: Vec<Item>,
}

/// The footer a report ends with, as the cascade left it.
#[derive(Default)]
pub(crate) struct Footer {
    name: Option<String>,
    link: Option<String>,
    size: Option<String>,
    address: Vec<String>,
    contact: Vec<Item>,
    sections: Vec<Section>,
    legal: Option<String>,
}

fn text_of(map: &Value, key: &str) -> Option<String> {
    map.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|text| !text.is_empty())
}

/// A link that is still safe where it is drawn: the cascade checked it, and so does the renderer.
fn link_of(map: &Value) -> Option<String> {
    text_of(map, "link").filter(|link| safe_target(link))
}

fn items_of(map: &Value, key: &str) -> Vec<Item> {
    map.get(key)
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|item| {
                    Some(Item {
                        text: text_of(item, "text")?,
                        link: link_of(item),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

impl Footer {
    /// The footer the cascade resolved: the merged `footer` of the style files and the report.
    pub(crate) fn read(document: &Value) -> Self {
        let Some(footer) = document.get("footer").filter(|footer| footer.is_object()) else {
            return Self::default();
        };
        Self {
            name: text_of(footer, "name"),
            link: link_of(footer),
            size: text_of(footer, "size"),
            address: footer
                .get("address")
                .and_then(Value::as_array)
                .map(|lines| {
                    lines
                        .iter()
                        .filter_map(|line| line.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default(),
            contact: items_of(footer, "contact"),
            sections: footer
                .get("sections")
                .and_then(Value::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(|section| {
                            Some(Section {
                                heading: text_of(section, "heading")?,
                                links: items_of(section, "links"),
                            })
                        })
                        .filter(|section| !section.links.is_empty())
                        .collect()
                })
                .unwrap_or_default(),
            legal: text_of(footer, "legal"),
        }
    }

    /// The owner's name, when the footer has one.
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The owner's name as inline HTML, linked to its `link` when it has one: the publisher a
    /// deck's foot names on every slide. A deck reads no other field of the footer.
    pub(crate) fn owner_html(&self) -> Option<String> {
        self.name
            .as_deref()
            .map(|name| anchor(name, self.link.as_deref()))
    }

    /// Whether this is the big footer: asked for by `size: big`, or by content that only a big
    /// footer holds, unless `size: small` says otherwise.
    pub(crate) fn is_big(&self) -> bool {
        match self.size.as_deref() {
            Some("small") => false,
            Some("big") => true,
            _ => !self.address.is_empty() || !self.contact.is_empty() || !self.sections.is_empty(),
        }
    }
}

/// The footer's markup, in the two places it can stand.
#[derive(Default)]
pub(crate) struct Rendered {
    /// The small footer, the last child of the report's article.
    pub inside: String,
    /// The big footer, after the article, so its band can reach both edges of the window.
    pub after: String,
}

/// The `rel` an address needs: an external page gets no opener.
fn rel(link: &str) -> &'static str {
    if link.starts_with("http:") || link.starts_with("https:") {
        " rel=\"noopener noreferrer\""
    } else {
        ""
    }
}

fn anchor(text: &str, link: Option<&str>) -> String {
    match link {
        Some(link) => format!(
            "<a href=\"{}\"{}>{}</a>",
            escape(link),
            rel(link),
            escape(text)
        ),
        None => escape(text),
    }
}

const MARK: &str =
    "<p class=\"rv-footer__mark\"><a href=\"https://richview.ai\">Made with RichView</a></p>";

/// The footer as the report writes it. `mark` is whether the style keeps "Made with RichView"
/// (`colophon: hide` removes it); `logo` is the company's mark, already validated and escaped,
/// which the big footer shows in place of the name.
pub(crate) fn render(footer: &Footer, mark: bool, logo: Option<&str>) -> Rendered {
    let mark = if mark { MARK } else { "" };
    if footer.is_big() {
        return Rendered {
            inside: String::new(),
            after: big(footer, mark, logo),
        };
    }
    let owner = footer
        .name
        .as_deref()
        .map(|name| {
            format!(
                "<p class=\"rv-footer__owner\">{}</p>",
                anchor(name, footer.link.as_deref())
            )
        })
        .unwrap_or_default();
    if owner.is_empty() && mark.is_empty() {
        return Rendered::default();
    }
    Rendered {
        inside: format!(
            "<footer class=\"rv-footer rv-footer--small\"><div class=\"rv-footer__line\">{owner}{mark}</div></footer>"
        ),
        after: String::new(),
    }
}

fn big(footer: &Footer, mark: &str, logo: Option<&str>) -> String {
    let mut about = String::new();
    // The company's mark stands where the name would; the name stays as its alt text.
    if let Some(logo) = logo {
        let link = footer.link.as_deref();
        let inner = match link {
            Some(link) => format!("<a href=\"{}\"{}>{logo}</a>", escape(link), rel(link)),
            None => logo.to_owned(),
        };
        about.push_str(&format!(
            "<p class=\"rv-footer__name rv-footer__name--logo\">{inner}</p>"
        ));
    } else if let Some(name) = &footer.name {
        about.push_str(&format!(
            "<p class=\"rv-footer__name\">{}</p>",
            anchor(name, footer.link.as_deref())
        ));
    }
    if !footer.address.is_empty() {
        about.push_str("<address class=\"rv-footer__address\">");
        for line in &footer.address {
            about.push_str(&format!("<span>{}</span>", escape(line)));
        }
        about.push_str("</address>");
    }
    if !footer.contact.is_empty() {
        about.push_str("<ul class=\"rv-footer__contact\">");
        for item in &footer.contact {
            about.push_str(&format!(
                "<li>{}</li>",
                anchor(&item.text, item.link.as_deref())
            ));
        }
        about.push_str("</ul>");
    }
    let mut columns = String::new();
    if !about.is_empty() {
        columns.push_str(&format!("<div class=\"rv-footer__about\">{about}</div>"));
    }
    for (index, section) in footer.sections.iter().enumerate() {
        let id = format!("rv-footer-s{}", index + 1);
        columns.push_str(&format!(
            "<nav class=\"rv-footer__section\" aria-labelledby=\"{id}\"><p class=\"rv-footer__heading\" id=\"{id}\">{}</p><ul>",
            escape(&section.heading)
        ));
        for item in &section.links {
            columns.push_str(&format!(
                "<li>{}</li>",
                anchor(&item.text, item.link.as_deref())
            ));
        }
        columns.push_str("</ul></nav>");
    }
    let legal = footer
        .legal
        .as_deref()
        .map(|legal| format!("<p class=\"rv-footer__legal\">{}</p>", escape(legal)))
        .unwrap_or_default();
    let columns = if columns.is_empty() {
        String::new()
    } else {
        format!("<div class=\"rv-footer__cols\">{columns}</div>")
    };
    let line = if legal.is_empty() && mark.is_empty() {
        String::new()
    } else {
        format!("<div class=\"rv-footer__line\">{legal}{mark}</div>")
    };
    format!(
        "<footer class=\"rv-footer rv-footer--big\"><div class=\"rv-footer__in\">{columns}{line}</div></footer>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(value: Value) -> (Option<Value>, Vec<Diagnostic>) {
        let mut found = vec![];
        let cleaned = clean(&value, "styles[0].footer", &mut found);
        (cleaned, found)
    }

    #[test]
    fn a_footer_with_only_a_name_is_small_and_one_with_an_address_is_big() {
        let small = Footer::read(&json!({ "footer": { "name": "Northwind" } }));
        assert!(!small.is_big());
        let big = Footer::read(&json!({ "footer": { "address": ["12 Harbour Road"] } }));
        assert!(big.is_big());
        let forced =
            Footer::read(&json!({ "footer": { "address": ["12 Harbour Road"], "size": "small" } }));
        assert!(!forced.is_big());
        assert!(Footer::read(&json!({ "footer": { "size": "big" } })).is_big());
    }

    #[test]
    fn one_word_stands_for_its_size() {
        assert_eq!(read(json!("small")).0, Some(json!({ "size": "small" })));
        let (value, found) = read(json!("huge"));
        assert!(value.is_none());
        assert_eq!(found[0].code, "style.schema");
    }

    #[test]
    fn an_unsafe_link_is_refused_and_its_text_stays() {
        let (value, found) = read(json!({
            "name": "Northwind",
            "link": "javascript:alert(1)",
            "contact": [
                { "text": "Mail us", "link": "mailto:hello@northwind.example" },
                { "text": "Click", "link": "data:text/html,<script>alert(1)</script>" },
                { "text": "Folder", "link": "reports/terms.html" },
                { "text": "Secret", "link": "https://user:pass@northwind.example/" }
            ],
        }));
        let value = value.unwrap();
        assert!(value.get("link").is_none());
        assert_eq!(value["name"], "Northwind");
        let contact = value["contact"].as_array().unwrap();
        assert_eq!(contact.len(), 4);
        assert_eq!(contact[0]["link"], "mailto:hello@northwind.example");
        assert!(contact[1..].iter().all(|item| item.get("link").is_none()));
        let mut blocked: Vec<_> = found
            .iter()
            .filter(|d| d.code == "security.link")
            .map(|d| d.path.as_str())
            .collect();
        blocked.sort_unstable();
        assert_eq!(
            blocked,
            [
                "styles[0].footer.contact[1].link",
                "styles[0].footer.contact[2].link",
                "styles[0].footer.contact[3].link",
                "styles[0].footer.link",
            ]
        );
    }

    #[test]
    fn the_vocabulary_is_closed_and_bounded() {
        let sections: Vec<Value> = (0..8)
            .map(|n| json!({ "heading": format!("S{n}"), "links": [{ "text": "a", "link": "https://a.example/" }] }))
            .collect();
        let (value, found) = read(json!({
            "name": "x\ny",
            "adress": ["1 Road"],
            "address": "12 Harbour Road\n\nBristol",
            "sections": sections,
            "contact": [{ "text": "a", "color": "red" }],
        }));
        let value = value.unwrap();
        assert!(
            value.get("name").is_none(),
            "a name on two lines is refused"
        );
        assert_eq!(value["address"], json!(["12 Harbour Road", "Bristol"]));
        assert_eq!(value["sections"].as_array().unwrap().len(), MAX_SECTIONS);
        let unknown: Vec<_> = found
            .iter()
            .filter(|d| d.code == "style.unknown-key")
            .map(|d| d.path.as_str())
            .collect();
        assert_eq!(
            unknown,
            [
                "styles[0].footer.adress",
                "styles[0].footer.contact[0].color"
            ]
        );
        assert!(
            found
                .iter()
                .any(|d| d.message.contains("did you mean 'address'"))
        );
    }

    #[test]
    fn a_section_needs_a_heading_and_a_link() {
        let (value, found) = read(json!({
            "sections": [
                { "links": [{ "text": "a", "link": "https://a.example/" }] },
                { "heading": "Empty", "links": [] },
                { "heading": "Support", "links": [{ "text": "Help", "link": "https://a.example/help" }] }
            ]
        }));
        let sections = value.unwrap()["sections"].clone();
        assert_eq!(sections.as_array().unwrap().len(), 1);
        assert_eq!(sections[0]["heading"], "Support");
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn the_small_footer_names_the_owner_and_carries_the_mark() {
        let footer = Footer::read(
            &json!({ "footer": { "name": "North & West", "link": "https://northwind.example/" } }),
        );
        let rendered = render(&footer, true, None);
        assert_eq!(
            rendered.inside,
            "<footer class=\"rv-footer rv-footer--small\"><div class=\"rv-footer__line\"><p class=\"rv-footer__owner\"><a href=\"https://northwind.example/\" rel=\"noopener noreferrer\">North &amp; West</a></p><p class=\"rv-footer__mark\"><a href=\"https://richview.ai\">Made with RichView</a></p></div></footer>"
        );
        assert!(rendered.after.is_empty());
        // Without the mark and a name there is no footer.
        let none = render(&Footer::default(), false, None);
        assert!(none.inside.is_empty() && none.after.is_empty());
        let alone = render(&Footer::default(), true, None);
        assert!(alone.inside.contains("Made with RichView") && !alone.inside.contains("owner"));
    }

    #[test]
    fn the_big_footer_stands_after_the_article_and_escapes_every_value() {
        let footer = Footer::read(&json!({ "footer": {
            "name": "<b>Northwind</b>",
            "address": ["12 <Harbour> Road"],
            "contact": [{ "text": "hello@northwind.example", "link": "mailto:hello@northwind.example" }, { "text": "Phone +44" }],
            "sections": [{ "heading": "Support & help", "links": [{ "text": "Help", "link": "https://northwind.example/help" }] }],
            "legal": "© Northwind Ltd. \"Registered\"",
        } }));
        assert!(footer.is_big());
        let rendered = render(&footer, true, None);
        assert!(rendered.inside.is_empty());
        let html = rendered.after;
        assert!(html.starts_with("<footer class=\"rv-footer rv-footer--big\">"));
        assert!(html.contains("&lt;b&gt;Northwind&lt;/b&gt;"));
        assert!(html.contains("<span>12 &lt;Harbour&gt; Road</span>"));
        assert!(html.contains("<li><a href=\"mailto:hello@northwind.example\">hello@northwind.example</a></li><li>Phone +44</li>"));
        assert!(html.contains(
            "<p class=\"rv-footer__heading\" id=\"rv-footer-s1\">Support &amp; help</p>"
        ));
        assert!(
            html.contains("<nav class=\"rv-footer__section\" aria-labelledby=\"rv-footer-s1\">")
        );
        assert!(
            html.contains(
                "<p class=\"rv-footer__legal\">© Northwind Ltd. &quot;Registered&quot;</p>"
            )
        );
        assert!(html.ends_with("Made with RichView</a></p></div></div></footer>"));
        assert!(
            !html.contains("<h"),
            "the footer adds no heading to the report's outline"
        );
    }

    #[test]
    fn the_renderer_checks_a_link_again() {
        // A document that skipped the cascade's check cannot make a footer link to a script.
        let footer = Footer::read(&json!({ "footer": {
            "name": "Northwind", "link": "javascript:alert(1)",
            "contact": [{ "text": "x", "link": "javascript:alert(1)" }],
        } }));
        let html = render(&footer, true, None).after;
        assert!(!html.contains("javascript"), "{html}");
    }

    #[test]
    fn the_big_footer_shows_the_company_mark_where_the_name_would_stand() {
        let footer = Footer::read(&json!({ "footer": {
            "name": "Northwind", "link": "https://northwind.example/", "address": ["12 Harbour Road"],
        } }));
        let mark = "<span class=\"rv-footer__logo\"><img alt=\"Northwind\"></span>";
        let with = render(&footer, true, Some(mark)).after;
        assert!(with.contains(
            "<p class=\"rv-footer__name rv-footer__name--logo\"><a href=\"https://northwind.example/\" rel=\"noopener noreferrer\">"
        ));
        assert!(with.contains(mark));
        assert!(
            !with.contains(">Northwind</a>"),
            "the name is the mark's alt text, not a second line"
        );
        // Without a mark the name stands as before.
        let without = render(&footer, true, None).after;
        assert!(
            without.contains("<p class=\"rv-footer__name\"><a href=\"https://northwind.example/\"")
        );
        // A small footer never shows the mark.
        let small = Footer::read(&json!({ "footer": { "name": "Northwind" } }));
        assert!(
            !render(&small, true, Some(mark))
                .inside
                .contains("rv-footer__logo")
        );
    }
}
