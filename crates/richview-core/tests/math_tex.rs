//! TeX maths in a report: the constructs a data scientist writes render as native MathML with
//! their spacing, and TeX the converter cannot read shows as code with a `markdown.math` warning
//! (FEA-RP-11).
//!
//! These formulas were written against another converter and are kept as its acceptance set.
//! Where an assertion names markup, it names this converter's: a stretching fence says so on its
//! `<mo>`, a styled word is set in Unicode's mathematical letters (the one form Chromium, Firefox
//! and WebKit all draw), a colour is a name from the style and never an inline declaration, and
//! `\mathop{…}\limits` is set.

use richview_core::document::{Diagnostic, RenderOptions, ReportFolder};

fn options() -> RenderOptions {
    RenderOptions {
        report_folder: Some(ReportFolder {
            root: "math-fixture".into(),
            source: "report.rmd".into(),
            files: vec!["report.rmd".into()],
        }),
        ..Default::default()
    }
}

fn render(body: &str) -> (String, Vec<Diagnostic>) {
    let report =
        richview_core::document::render(&format!("---\ntitle: T\n---\n\n{body}\n"), &options())
            .expect("the report renders");
    (report.html, report.diagnostics)
}

/// The `<math>` element of the first formula of a display `$$…$$`, and the warnings it raised.
fn display(tex: &str) -> (String, Vec<Diagnostic>) {
    let (html, diagnostics) = render(&format!("$$\n{tex}\n$$"));
    let math = html
        .find("<math")
        .and_then(|start| {
            html[start..]
                .find("</math>")
                .map(|end| html[start..start + end + "</math>".len()].to_owned())
        })
        .unwrap_or_default();
    (math, diagnostics)
}

/// A display formula that renders as MathML with no warning, returning its `<math>`.
fn renders(tex: &str) -> String {
    let (math, diagnostics) = display(tex);
    let warnings: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.code == "markdown.math")
        .collect();
    assert!(
        !math.is_empty() && warnings.is_empty(),
        "{tex} did not render as maths: {warnings:?}"
    );
    math
}

/// A display formula that falls back to code, with exactly one `markdown.math` warning.
fn falls_back(tex: &str) -> String {
    let (html, diagnostics) = render(&format!("$$\n{tex}\n$$"));
    let warnings: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.code == "markdown.math")
        .collect();
    assert_eq!(warnings.len(), 1, "{tex}: {warnings:?}");
    assert!(!html.contains("<math"), "{tex} rendered as maths");
    assert!(html.contains("<code class=\"rv-math-error\">"), "{html}");
    warnings[0].message.clone()
}

#[test]
fn text_keeps_its_spaces_digits_and_punctuation() {
    let math =
        renders(r"\text{share of sales} = \frac{\text{sales in the region}}{\text{all sales}}");
    assert!(
        math.contains("<mtext>share&nbsp;of&nbsp;sales</mtext>"),
        "{math}"
    );
    assert!(
        math.contains("<mtext>sales&nbsp;in&nbsp;the&nbsp;region</mtext>"),
        "{math}"
    );
    let math = renders(r"\text{top 5, last 30 days} = 1250 \cdot \text{unit\_price}");
    assert!(
        math.contains("<mtext>top&nbsp;5,&nbsp;last&nbsp;30&nbsp;days</mtext>"),
        "{math}"
    );
    assert!(math.contains("<mtext>unit_price</mtext>"), "{math}");
    let math = renders(r"\text{if } x > 0 \quad \text{otherwise: 1.5\%, 3 items}");
    assert!(math.contains("<mtext>if&nbsp;</mtext>"), "{math}");
    assert!(math.contains("1.5%,&nbsp;3&nbsp;items"), "{math}");
}

#[test]
fn a_space_after_an_escaped_symbol_inside_text_is_kept() {
    // The converter reads `\%` and drops the space after it; TeX keeps it.
    let math = renders(r"\text{top 10\% of stores, order\_id per customer, a \& b, \$5 or less}");
    assert!(
        math.contains("top&nbsp;10%&nbsp;of&nbsp;stores,&nbsp;order_id&nbsp;per&nbsp;customer,&nbsp;a&nbsp;&amp;&nbsp;b,&nbsp;$5&nbsp;or&nbsp;less"),
        "{math}"
    );
}

#[test]
fn a_comment_ends_at_its_line_and_hides_its_braces() {
    // The command in the comment would be refused if it were read, and the line break goes too.
    let math = renders("a + b % \\unknown{}\n c");
    assert_eq!(math.matches("<mi>").count(), 3, "{math}");
    assert!(!math.contains("unknown"), "{math}");
}

#[test]
fn multi_line_displays_render_as_tables() {
    for (name, tex) in [
        (
            "aligned",
            r"\begin{aligned} a &= b + c \\ &= d \end{aligned}",
        ),
        ("align*", r"\begin{align*} a &= b + c \\ &= d \end{align*}"),
        (
            "gathered",
            r"\begin{gathered} a = b \\ c = d \end{gathered}",
        ),
        ("split", r"\begin{split} a &= b + c \\ &= d \end{split}"),
        (
            "cases",
            r"f = \begin{cases} 1 & \text{if open} \\ 0 & \text{else} \end{cases}",
        ),
        ("array", r"\begin{array}{ll} a & b \\ c & d \end{array}"),
        (
            "array rules",
            r"\begin{array}{c|c} a & b \\ \hline c & d \end{array}",
        ),
    ] {
        let math = renders(tex);
        assert!(math.contains("<mtable"), "{name}: {math}");
        assert_eq!(math.matches("<mtr").count(), 2, "{name}: {math}");
    }
    for env in [
        "matrix", "pmatrix", "bmatrix", "Bmatrix", "vmatrix", "Vmatrix",
    ] {
        let math = renders(&format!(r"\begin{{{env}}} 1 & 2 \\ 3 & 4 \end{{{env}}}"));
        assert!(math.contains("<mtable"), "{env}: {math}");
    }
}

#[test]
fn split_is_aligned_and_numbering_environments_carry_no_numbers() {
    let aligned = renders(r"\begin{aligned} a &= b \\ &= c \end{aligned}");
    let split = renders(r"\begin{split} a &= b \\ &= c \end{split}");
    assert_eq!(aligned, split);
    for (env, body) in [
        ("align", r"a &= b \\ c &= d"),
        ("gather", r"a = b \\ c = d"),
        ("equation", "a = b"),
        ("multline", r"a + b \\ c + d"),
    ] {
        let numbered = renders(&format!(r"\begin{{{env}}} {body} \end{{{env}}}"));
        let plain = renders(&format!(r"\begin{{{env}*}} {body} \end{{{env}*}}"));
        assert_eq!(numbered, plain, "{env}");
        assert!(!numbered.contains("(1)"), "{env}: {numbered}");
    }
}

#[test]
fn an_explicit_tag_still_prints_its_label() {
    let math = renders(r"\begin{equation} a = b \tag{A} \end{equation}");
    assert!(math.contains("(A)"), "{math}");
}

#[test]
fn sized_fractions_and_brackets_render() {
    let math = renders(r"\dfrac{a}{b} + \tfrac{1}{2} + \dbinom{n}{k}");
    assert_eq!(math.matches("<mfrac").count(), 3, "{math}");
    for size in ["big", "Big", "bigg", "Bigg"] {
        let math = renders(&format!(r"\{size}( x \{size})"));
        assert!(math.contains("maxsize="), "{size}: {math}");
    }
    let math = renders(r"\bigl[ a \bigr] + \Bigl\{ b \Bigr\}");
    assert!(math.contains("maxsize="), "{math}");
}

#[test]
fn a_plain_bracket_beside_a_fraction_does_not_stretch_but_left_right_does() {
    let math = renders(r"\left( \frac{a}{b} \right) + (\text{plain parens}) + [ x ]");
    assert!(math.contains("stretchy=\"false\">(</mo>"), "{math}");
    assert!(math.contains("stretchy=\"false\">[</mo>"), "{math}");
    // The `\left( … \right)` pair is the only stretchy fence, and its `<mo>` says so.
    assert!(
        math.starts_with(
            "<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"block\"><mrow><mo form=\"prefix\" fence=\"true\" stretchy=\"true\" symmetric=\"true\">(</mo>"
        ),
        "{math}"
    );
    assert_eq!(math.matches("stretchy=\"true\"").count(), 2, "{math}");
}

#[test]
fn substack_stacks_its_rows_under_a_sum() {
    let math = renders(r"\sum_{\substack{i \ne j \\ k}} x_i");
    assert!(math.contains("<mtable"), "{math}");
    assert_eq!(math.matches("<mtr").count(), 2, "{math}");
    let spelled = renders(r"\sum_{\begin{subarray}{c}i \ne j \\ k\end{subarray}} x_i");
    assert_eq!(math, spelled);
    // Braces inside a row do not end the stack early, and a stack may nest in a stack's row.
    let math = renders(r"\prod_{\substack{i \in \{1, 2\} \\ \substack{a \\ b}}} f_{i}");
    assert_eq!(math.matches("<mtable").count(), 2, "{math}");
}

#[test]
fn a_substack_without_rows_falls_back() {
    falls_back(r"\sum_{\substack x} y");
}

#[test]
fn fonts_styles_and_operators_render() {
    let math = renders(r"\textbf{bold words} + \mathbf{x} + \boldsymbol{\mu}");
    // Bold text is set in the bold mathematical letters, not in a `<b>` inside the formula.
    assert!(math.contains("<mtext>𝐛𝐨𝐥𝐝&nbsp;𝐰𝐨𝐫𝐝𝐬</mtext>"), "{math}");
    assert!(
        math.contains("<mi>𝐱</mi>") && math.contains("<mi>𝝁</mi>"),
        "{math}"
    );
    let math = renders(r"\displaystyle\sum_i x_i + \textstyle\frac{1}{2}");
    assert!(math.contains("displaystyle"), "{math}");
    let math = renders(r"\operatorname{median}(x)_i + \operatorname*{arg\,min}_y g(y) + \log 7");
    assert!(math.contains("<mi>median</mi>"), "{math}");
    // The thin space written inside the name stays in it, and the limit goes under the whole name.
    assert!(
        math.contains("<munder><mo movablelimits=\"true\" lspace=\"0\" rspace=\"0\">arg\u{2009}min</mo><mi>y</mi></munder>"),
        "{math}"
    );
    let math = renders(r"\mathcal{L} + \mathbb{R} + \mathrm{MAE}@5 + \hat{y} + \vec{v}");
    assert!(math.contains("MAE"), "{math}");
    let math = renders(r"\textit{italic} \textrm{roman} \textsf{sans} \texttt{mono}");
    assert!(math.contains("<mtext>𝑖𝑡𝑎𝑙𝑖𝑐</mtext>"), "{math}");
    assert!(math.contains("<mtext>roman</mtext>"), "{math}");
    assert!(
        math.contains("<mtext>𝗌𝖺𝗇𝗌</mtext>") && math.contains("<mtext>𝚖𝚘𝚗𝚘</mtext>"),
        "{math}"
    );
}

#[test]
fn colour_is_a_name_from_the_style_and_never_a_value() {
    // The same three places a colour was written in, with the names a report takes.
    let math = renders(r"\color{up}{x} + \textcolor{down}{y} + {\color{hold} z}");
    for class in ["rv-math-up", "rv-math-down", "rv-math-hold"] {
        assert_eq!(
            math.matches(&format!("<mrow class=\"{class}\">")).count(),
            1,
            "{class}: {math}"
        );
    }
    assert!(!math.contains("style=\""), "{math}");
    // A value, a colour model or a name of the author's own is refused with what to write.
    for (tex, says) in [
        (
            r"\color{red}{x}",
            "`red` is not a colour a formula can name: write `up`, `down`, `hold` or `neutral`, which the style draws in its own colours (`down` is the style's red)",
        ),
        (
            r"\textcolor{blue}{y}",
            "`blue` is not a colour a formula can name: write `up`, `down`, `hold` or `neutral`, which the style draws in its own colours",
        ),
        (
            r"{\color[HTML]{00AA00} z}",
            "`\\color` takes a colour by its meaning, not a value such as `00AA00`: write `up`, `down`, `hold` or `neutral`, which the style draws in its own colours",
        ),
        (
            r"\textcolor{#ff0000}{y}",
            "`\\textcolor` takes a colour by its meaning, not a value such as `#ff0000`",
        ),
    ] {
        let message = falls_back(tex);
        assert!(message.contains(says), "{tex}: {message}");
    }
    // A value that is not a colour is refused with a warning, never passed on as CSS.
    falls_back(r"\color{red;background:url(//evil.example/x)}{x}");
    falls_back(r#"\textcolor{#ff0000" onmouseover="alert(1)}{y}"#);
}

#[test]
fn brace_labels_keep_their_text() {
    let math = renders(
        r"\underbrace{\frac{\text{revenue}}{12}}_{\text{monthly revenue per store}} - \overbrace{x + y}^{\text{two terms in total}}",
    );
    assert!(math.contains("<munder"), "{math}");
    assert!(math.contains("<mover"), "{math}");
    assert!(
        math.contains("<mtext>monthly&nbsp;revenue&nbsp;per&nbsp;store</mtext>"),
        "{math}"
    );
    assert!(
        math.contains("<mtext>two&nbsp;terms&nbsp;in&nbsp;total</mtext>"),
        "{math}"
    );
}

#[test]
fn operator_names_and_numbers_are_separated() {
    let math = renders(r"\log \text{average basket} - \log 7 + \log \frac{a}{b} + 1{,}250");
    assert!(math.contains("<mi>log</mi>"), "{math}");
    assert!(
        math.contains("<mtext>average&nbsp;basket</mtext>"),
        "{math}"
    );
    assert!(math.contains("<mn>7</mn>"), "{math}");
}

#[test]
fn inline_maths_converts_with_the_same_vocabulary() {
    let (html, diagnostics) = render(r"Use $\text{two words}$ and $\dfrac{a}{b}$ and $x^2$.");
    assert_eq!(html.matches("<math").count(), 3, "{html}");
    assert!(html.contains("<mtext>two&nbsp;words</mtext>"), "{html}");
    assert!(!html.contains("display=\"block\""), "{html}");
    assert!(
        diagnostics.iter().all(|d| d.code != "markdown.math"),
        "{diagnostics:?}"
    );
}

#[test]
fn tex_that_cannot_be_converted_falls_back_with_one_warning_at_its_line() {
    for tex in [
        r"\href{javascript:alert(1)}{x}",
        r"\unknowncommand{x}",
        r"\begin{nosuchenvironment} a \end{nosuchenvironment}",
        r"\begin{array}{c} a \end{matrix}",
        r"\end{array}",
        r"\text{$x$ inside text}",
    ] {
        falls_back(tex);
    }
    // An operator made with `\mathop` takes its limit under it.
    let math = renders(r"\mathop{\mathrm{total}}\limits_i");
    assert!(
        math.contains("<munder>") && math.contains("total"),
        "{math}"
    );
    let (_, diagnostics) = render("Intro.\n\n$$\n\\unknowncommand{1}\n$$");
    let warnings: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.code == "markdown.math")
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert_eq!(warnings[0].line, Some(7), "{warnings:?}");
}

#[test]
fn maths_carries_no_inline_style_and_only_the_converters_own_classes() {
    let (html, diagnostics) = render(&format!(
        "$$\\begin{{array}}{{c|c}} a & b \\\\ \\hline c & d \\end{{array}} \\color{{down}}{{x}} \\hspace{{2em}} \\text{{small}}$$\n\n$$\\begin{{align*}} {} \\end{{align*}}$$",
        r"a &= b \tag{1}"
    ));
    assert!(
        diagnostics.iter().all(|d| d.code != "markdown.math"),
        "{diagnostics:?}"
    );
    let mut seen = 0;
    for part in html.split("<math").skip(1) {
        let math = part.split("</math>").next().unwrap_or("");
        assert!(!math.contains("style=\""), "{math}");
        for class in math.split("class=\"").skip(1) {
            let value = class.split('"').next().unwrap_or("");
            assert!(
                value.split(' ').all(|c| c.starts_with("rv-math-")
                    && c.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')),
                "{value}"
            );
            seen += 1;
        }
    }
    // The rule beside a column, the rule above a row, the colour and the aligned table.
    assert!(seen >= 4, "expected the table and colour classes: {html}");
}

#[test]
fn a_display_formula_sits_in_a_box_that_scrolls_sideways() {
    let wide = (0..40)
        .map(|n| format!(r"\text{{term number {n}}}"))
        .collect::<Vec<_>>()
        .join(" + ");
    let (html, _) = render(&format!("$$\n{wide}\n$$"));
    assert!(html.contains("<span class=\"rv-math\"><math"), "{html}");
    let css = html
        .split(".rv-report__body .rv-math {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or("");
    assert!(css.contains("overflow-x: auto"), "{css}");
}
