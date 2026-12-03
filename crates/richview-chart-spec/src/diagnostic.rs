use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The one diagnostic record every surface returns unchanged (TYP-53, ARC-08).
///
/// `path` is a field path in one grammar: dot-separated keys with `[n]` indices, rooted at the
/// block's tag (`chart.encoding.y`), at `frontmatter`, at `styles[n]` for a style file or at
/// `rows[n].field` for a resolved data row. `line` and `column` are 1-based source positions
/// (TYP-56); `file` names a report-relative file when the source is not the `.rmd`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Diagnostic {
    pub level: String,
    pub code: String,
    pub message: String,
    /// How to fix it, in one sentence.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub fix: Option<String>,
    /// The allowed values or grammar, when a value broke its type, enum or range.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub expected: Option<String>,
    /// Only on host failures (I/O, network, server): whether the same request can succeed later.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub retry: Option<bool>,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub column: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub tag: Option<String>,
    /// Code-specific data, such as a chart check's geometry or dropped-label provenance.
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub details: Option<Value>,
}

impl Diagnostic {
    pub fn new(
        level: &str,
        code: &str,
        message: impl Into<String>,
        path: impl Into<String>,
    ) -> Self {
        Self {
            level: level.into(),
            code: code.into(),
            // No finding repeats a credential written into an address (ARC-14).
            message: redacted(message.into()),
            fix: crate::fixes::fix(code).map(str::to_owned),
            expected: None,
            retry: None,
            path: path.into(),
            file: None,
            line: None,
            column: None,
            tag: None,
            details: None,
        }
    }
    pub fn at(self, line: usize, tag: &str) -> Self {
        self.with_location(Some(line), tag)
    }

    pub fn with_location(mut self, line: Option<usize>, tag: &str) -> Self {
        self.line = line;
        self.tag = Some(tag.into());
        self
    }
    /// How to fix it, in one sentence.
    pub fn fix(mut self, fix: impl Into<String>) -> Self {
        self.fix = Some(redacted(fix.into()));
        self
    }
    /// The allowed values or grammar.
    pub fn expected(mut self, expected: impl Into<String>) -> Self {
        self.expected = Some(expected.into());
        self
    }
    /// A host failure, and whether the same request can succeed later.
    pub fn retry(mut self, retry: bool) -> Self {
        self.retry = Some(retry);
        self
    }
    /// Code-specific data, such as a stored hash.
    pub fn with_details(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }
    /// The report-relative file the position is in, when it is not the `.rmd`.
    pub fn in_file(mut self, file: impl Into<String>) -> Self {
        self.file = Some(file.into());
        self
    }
}

/// `text`, unless an address in it carries a user name or password (ARC-14).
fn redacted(text: String) -> String {
    if text.contains("://") && text.contains('@') {
        redact_userinfo(&text)
    } else {
        text
    }
}

/// `text` with the user name and password of each address in it replaced by `***`
/// (`https://***@host/`), so no finding or notice repeats a credential (ARC-14).
pub fn redact_userinfo(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("://") {
        let (head, tail) = rest.split_at(at + 3);
        out.push_str(head);
        let authority = &tail[..authority_end(tail)];
        match authority.rfind('@') {
            Some(i) => {
                out.push_str("***");
                out.push_str(&authority[i..]);
            }
            None => out.push_str(authority),
        }
        rest = &tail[authority.len()..];
    }
    out.push_str(rest);
    out
}

/// Whether `url` carries a user name or password before its host (`https://user:pass@host`).
pub fn has_userinfo(url: &str) -> bool {
    url.split_once("://")
        .is_some_and(|(_, tail)| tail[..authority_end(tail)].contains('@'))
}

/// Where the authority that starts `tail`, the text after `://`, ends.
fn authority_end(tail: &str) -> usize {
    tail.find(|c: char| {
        matches!(
            c,
            '/' | '?' | '#' | '\'' | '"' | '`' | '<' | '>' | '(' | ')' | '[' | ']'
        ) || c.is_whitespace()
    })
    .unwrap_or(tail.len())
}
