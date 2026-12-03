//! Give each line of a shell example an element of its own, so that the pieces a narrow page wraps
//! a long command into hang under the line they belong to, right of where that line starts.

/// The deepest indent a line names. A line indented further hangs like one indented this far.
const DEEPEST: usize = 8;

/// The longest piece of a command that still fits a wrapped line on a 320 px phone. A flag or a
/// short value stays whole; a longer address or quoted string may break, so no command has to
/// scroll sideways.
const WHOLE: usize = 28;

/// How the highlighter writes the backslash that continues a command on the next line, with the
/// space before it.
const CONTINUES: &str = " <span class=\"hl-punc\">\\</span>";

/// Wraps every line of highlighted shell code in `<span class="docs-line">`, naming the spaces
/// an indented line starts with in `data-indent`. Each piece longer than [`WHOLE`] is offered
/// breaks, a highlighted one marked with `data-long` so it may use them, and a continuing
/// backslash is kept with the piece before it in `<span class="docs-keep">`, so it never starts a
/// line alone. A line keeps its newline inside its element, so the text of the code, which the
/// Copy button takes, stays as written. Code in which a highlighted span runs over the end of a
/// line is returned as it is.
pub(super) fn lines(code: &str) -> String {
    let mut out = String::with_capacity(code.len() + code.len() / 2);
    let mut marked = String::new();
    for line in code.split_inclusive('\n') {
        if line.matches("<span").count() != line.matches("</span>").count() {
            return code.to_owned();
        }
        let indent = line.bytes().take_while(|byte| *byte == b' ').count();
        out.push_str("<span class=\"docs-line\"");
        if indent > 0 {
            out.push_str(" data-indent=\"");
            out.push_str(&indent.min(DEEPEST).to_string());
            out.push('"');
        }
        out.push('>');
        let (written, newline) = match line.strip_suffix('\n') {
            Some(written) => (written, "\n"),
            None => (line, ""),
        };
        marked.clear();
        mark_long(written, &mut marked);
        let text = marked.as_str();
        let kept = text
            .strip_suffix(CONTINUES)
            .filter(|head| head.ends_with("</span>"))
            .and_then(|head| head.rfind("<span").map(|start| head.split_at(start)));
        match kept {
            Some((before, last)) => {
                out.push_str(before);
                out.push_str("<span class=\"docs-keep\">");
                out.push_str(last);
                out.push_str(CONTINUES);
                out.push_str("</span>");
            }
            None => out.push_str(text),
        }
        out.push_str(newline);
        out.push_str("</span>");
    }
    out
}

/// Copies a line to `out`, marking the pieces too long to stay whole: a highlighted piece is its
/// span, and text the highlighter left plain, such as a PowerShell line, is cut at its spaces.
fn mark_long(line: &str, out: &mut String) {
    const CLOSE: &str = "</span>";
    let mut rest = line;
    while let Some(start) = rest.find("<span") {
        let span = rest[start..]
            .find('>')
            .map(|n| start + n)
            .and_then(|open| rest[open..].find(CLOSE).map(|n| (open, open + n)));
        let Some((open, close)) = span else {
            // Not a span the highlighter writes: the rest of the line stays as it is.
            out.push_str(rest);
            return;
        };
        mark_long_words(&rest[..start], out);
        out.push_str(&rest[start..open]);
        let piece = &rest[open + 1..close];
        if super::code_length(piece) > WHOLE {
            out.push_str(" data-long>");
            offer_breaks(piece, out);
        } else {
            out.push('>');
            out.push_str(piece);
        }
        out.push_str(CLOSE);
        rest = &rest[close + CLOSE.len()..];
    }
    mark_long_words(rest, out);
}

/// Copies plain text to `out`, offering breaks in each word too long to stay whole. Plain text
/// wraps as it is, so the word needs no element of its own and the line stays as written.
fn mark_long_words(text: &str, out: &mut String) {
    for (index, word) in text.split(' ').enumerate() {
        if index > 0 {
            out.push(' ');
        }
        if super::code_length(word) > WHOLE {
            offer_breaks(word, out);
        } else {
            out.push_str(word);
        }
    }
}

/// Copies a long piece to `out`, offering a line break after each slash that ends a part of a
/// path or an address and after the `=` of an assignment. The break adds no character, and the
/// two slashes after a scheme stay with the host.
fn offer_breaks(piece: &str, out: &mut String) {
    let mut chars = piece.chars().peekable();
    let mut previous = ' ';
    while let Some(c) = chars.next() {
        out.push(c);
        if matches!(c, '/' | '=')
            && previous != '/'
            && chars.peek().is_some_and(|next| !matches!(*next, '/' | '='))
        {
            out.push_str("<wbr>");
        }
        previous = c;
    }
}

#[cfg(test)]
mod tests {
    use super::lines;

    /// What a reader copies: the code without its tags.
    fn text(html: &str) -> String {
        let mut out = String::new();
        let mut in_tag = false;
        for c in html.chars() {
            match c {
                '<' => in_tag = true,
                '>' if in_tag => in_tag = false,
                _ if in_tag => {}
                _ => out.push(c),
            }
        }
        out
    }

    #[test]
    fn each_line_is_an_element_that_names_its_indent_and_keeps_its_backslash() {
        let code = "<span class=\"hl-cmd\">richview</span> <span class=\"hl-val\">server</span> <span class=\"hl-punc\">\\</span>\n  <span class=\"hl-flag\">--port</span> <span class=\"hl-num\">4832</span>\n";
        assert_eq!(
            lines(code),
            "<span class=\"docs-line\"><span class=\"hl-cmd\">richview</span> <span class=\"docs-keep\"><span class=\"hl-val\">server</span> <span class=\"hl-punc\">\\</span></span>\n</span><span class=\"docs-line\" data-indent=\"2\">  <span class=\"hl-flag\">--port</span> <span class=\"hl-num\">4832</span>\n</span>"
        );
    }

    #[test]
    fn the_copied_text_is_the_code_as_written() {
        let code = "<span class=\"hl-cmd\">read</span> <span class=\"hl-flag\">-r</span>\n\n            <span class=\"hl-flag\">--deep</span>\n<span class=\"hl-cmd\">curl</span> <span class=\"hl-url\">https://example.org/releases/latest/download/install.sh</span>";
        let html = lines(code);
        assert_eq!(text(&html), text(code));
        // An empty line stays a line, a line indented further than any hangs like the deepest,
        // and a last line without a newline is a line too.
        assert_eq!(html.matches("<span class=\"docs-line\"").count(), 4);
        assert!(html.contains("<span class=\"docs-line\">\n</span>"));
        assert!(html.contains("<span class=\"docs-line\" data-indent=\"8\">            <span"));
        assert!(html.ends_with("install.sh</span></span>"));
    }

    #[test]
    fn only_a_piece_longer_than_a_phone_line_may_break() {
        let code = "<span class=\"hl-cmd\">curl</span> <span class=\"hl-flag\">--retry-connrefused</span> <span class=\"hl-url\">https://example.org/releases/latest/download/install.sh</span>\n<span class=\"hl-cmd\">trap</span> <span class=\"hl-str\">'kill &quot;$pid&quot;; unset A B'</span>\n";
        let html = lines(code);
        assert_eq!(html.matches(" data-long").count(), 1);
        // It breaks after a part of its path, never between the scheme and the host.
        assert!(html.contains(
            "<span class=\"hl-url\" data-long>https://example.org/<wbr>releases/<wbr>latest/<wbr>download/<wbr>install.sh</span>"
        ));
        // A character reference counts as the one character it stands for: this string has 24.
        assert!(html.contains("<span class=\"hl-str\">'kill &quot;$pid&quot;; unset A B'</span>"));
    }

    #[test]
    fn a_line_the_highlighter_left_plain_breaks_its_long_piece_like_a_highlighted_one() {
        let code = "irm https://example.org/releases/latest/download/install.ps1 | iex\n  Get-Help richview\n";
        assert_eq!(
            lines(code),
            "<span class=\"docs-line\">irm https://example.org/<wbr>releases/<wbr>latest/<wbr>download/<wbr>install.ps1 | iex\n</span><span class=\"docs-line\" data-indent=\"2\">  Get-Help richview\n</span>"
        );
    }

    #[test]
    fn a_string_that_runs_over_a_line_end_leaves_the_code_as_it_is() {
        let code =
            "<span class=\"hl-cmd\">echo</span> <span class=\"hl-str\">'two\nlines'</span>\n";
        assert_eq!(lines(code), code);
    }
}
