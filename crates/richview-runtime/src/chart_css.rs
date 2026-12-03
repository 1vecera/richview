//! Prefix selectors in the repository's chart CSS, leaving declarations untouched.

pub const ROOT_ID: &str = "__RV_CHART_ROOT__";
pub const ROOT: &str = "[data-rv-chart-scope=\"__RV_CHART_ROOT__\"]";

pub fn scoped(input: &str, root: &str) -> Result<String, &'static str> {
    let mut css = String::new();
    rules(input, Some(root), false, &mut css)?;
    Ok(css)
}

// Shared sheets use style rules, media blocks and keyframes. Reject other rule
// forms so that a later addition cannot accidentally introduce a global rule.
fn rules<'a>(
    mut input: &'a str,
    root: Option<&str>,
    nested: bool,
    out: &mut String,
) -> Result<&'a str, &'static str> {
    loop {
        input = input.trim_start();
        if let Some(comment) = input.strip_prefix("/*") {
            input = comment.split_once("*/").ok_or("unfinished comment")?.1;
        } else if let Some(rest) = input.strip_prefix('}') {
            return if nested {
                Ok(rest)
            } else {
                Err("unexpected }")
            };
        } else if input.is_empty() {
            return if nested { Err("missing }") } else { Ok(input) };
        } else {
            let at = boundary(input, b"{;}")?.ok_or("expected a rule block")?;
            let head = input[..at].trim_end();
            if input.as_bytes()[at] != b'{' || head.is_empty() {
                return Err("expected a rule block");
            }
            input = &input[at + 1..];
            if head.starts_with("@media ") || head.starts_with("@media(") {
                out.push_str(head);
                out.push('{');
                input = rules(input, root, true, out)?;
                out.push('}');
                continue;
            }
            if let Some(name) = head.strip_prefix("@keyframes ") {
                out.push_str("@keyframes ");
                out.push_str(name);
                out.push('{');
                input = rules(input, None, true, out)?;
                out.push('}');
                continue;
            }
            if head.starts_with('@') {
                return Err("unexpected chart CSS at-rule");
            }
            if let Some(root) = root {
                selectors(head, root, out)?;
            } else {
                out.push_str(head); // Frames are offsets, not selectors.
            }
            let at = boundary(input, b"{}")?.ok_or("unfinished declaration block")?;
            if input.as_bytes()[at] != b'}' {
                return Err("unexpected nested style rule");
            }
            out.push('{');
            out.push_str(&input[..=at]);
            input = &input[at + 1..];
        }
    }
}

fn selectors(mut list: &str, root: &str, out: &mut String) -> Result<(), &'static str> {
    const REPORT_NOT_STARTED: &str = "html:not([data-rv-runtime]) ";
    loop {
        let at = boundary(list, b",")?.unwrap_or(list.len());
        let selector = list[..at].trim();
        out.push_str(":where(");
        // Keep the report loading guard above the chart root.
        let target = if let Some(target) = selector.strip_prefix(REPORT_NOT_STARTED) {
            out.push_str(REPORT_NOT_STARTED);
            target.trim_start()
        } else {
            selector
        };
        out.push_str(root);
        out.push(')');
        match target {
            ":scope" => {}
            ":scope *" => out.push_str(" *"),
            _ => {
                if target.is_empty()
                    || target.starts_with(['+', '~', '>'])
                    || [":scope", "/*", "||", "&", "::slotted", "::part"]
                        .into_iter()
                        .any(|needle| target.contains(needle))
                {
                    return Err("unsupported chart CSS selector");
                }
                out.push(' ');
                out.push_str(target);
            }
        }
        if at == list.len() {
            return Ok(());
        }
        out.push(',');
        list = &list[at + 1..];
    }
}

// CSS delimiters within strings, comments, functions and attribute selectors
// are content. Offsets point only to ASCII delimiters in the original UTF-8.
fn boundary(input: &str, delimiters: &[u8]) -> Result<Option<usize>, &'static str> {
    let bytes = input.as_bytes();
    let mut pos = 0;
    let mut quote = None;
    let mut depth = 0u32;
    while let Some(&next) = bytes.get(pos) {
        if next == b'\\' {
            pos += 2;
            continue;
        }
        if let Some(open) = quote {
            if open == next {
                quote = None;
            }
        } else if bytes.get(pos..pos + 2) == Some(b"/*") {
            let close = input[pos + 2..].find("*/").ok_or("unfinished comment")?;
            pos += close + 4;
            continue;
        } else if depth == 0 && delimiters.contains(&next) {
            return Ok(Some(pos));
        } else {
            match next {
                b'\'' | b'"' => quote = Some(next),
                b'(' | b'[' => depth += 1,
                b')' | b']' => depth = depth.checked_sub(1).ok_or("unexpected CSS delimiter")?,
                _ => {}
            }
        }
        pos += 1;
    }
    if depth == 0 && quote.is_none() {
        Ok(None)
    } else {
        Err("unfinished chart CSS rule")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_every_selector_preserving_function_and_attribute_commas() {
        let sheet = r#"@media screen{:scope,:scope *,a:is(.a,.b),[data-x="a,b"]::after{content:"}"}}
            html:not([data-rv-runtime]) .frame::before{opacity:0}"#;
        let expected = concat!(
            r#"@media screen{:where(.root),:where(.root) *,:where(.root) a:is(.a,.b),"#,
            r#":where(.root) [data-x="a,b"]::after{content:"}"}}"#,
            ":where(html:not([data-rv-runtime]) .root) .frame::before{opacity:0}",
        );
        assert_eq!(scoped(sheet, ".root"), Ok(expected.to_owned()));
        assert!(ROOT.contains(ROOT_ID));
    }

    #[test]
    fn rejects_rule_forms_that_could_escape_the_chart() {
        for rule in [
            ".a,:scope + .host{}",
            ".a,/* comment */+ .host{}",
            "html:not([data-rv-runtime]) + .host{}",
            ".a || .host{}",
            "slot::slotted(.host){}",
            "@import 'some-sheet';",
            ".a{& .b{color:inherit}}",
        ] {
            assert!(scoped(rule, ".root").is_err(), "{rule}");
        }
    }
}
