//! Formulas an analyst writes (FEA-RP-11): named variables, labelled braces, long formulas, and a
//! diagnostic that quotes the TeX for what cannot be set.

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

fn math_findings(diagnostics: &[Diagnostic]) -> Vec<&Diagnostic> {
    diagnostics
        .iter()
        .filter(|d| d.code == "markdown.math")
        .collect()
}

/// The body of the report, after its header and styles.
fn body(html: &str) -> &str {
    &html[html.find("<main").expect("the report has a body")..]
}

#[test]
fn text_in_a_formula_keeps_its_spaces_and_takes_ordinary_punctuation() {
    let (html, diagnostics) = render(r"$$\text{sum over the ranking, (per query): 5\% -- done!}$$");
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    assert!(
        html.contains("<mtext>sum&nbsp;over&nbsp;the&nbsp;ranking,&nbsp;(per&nbsp;query):&nbsp;5%&nbsp;–&nbsp;done!</mtext>"),
        "{}",
        body(&html)
    );
    // The workaround of one `\text{}` per word joined by `\;` still sets as it did.
    let (html, diagnostics) = render(r"$$\text{sum}\;\text{over}\;\text{ranking}$$");
    assert!(math_findings(&diagnostics).is_empty());
    assert!(html.contains("<mtext>sum</mtext>") && html.contains("<mtext>ranking</mtext>"));
}

#[test]
fn braces_span_their_argument_and_the_label_sits_beyond_the_brace() {
    let (html, diagnostics) = render(
        r"$$\overbrace{x + y}^{\text{the sum, over the ranking}} \quad \underbrace{a - b}_{k}$$",
    );
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    // The brace is an empty strip as wide as its term, over or under a hidden copy of it, in a
    // zero-width overlay before the term; the label is the outer script, centred on both.
    assert!(
        page.contains(
            "<mover><mrow><mpadded class=\"rv-math-brace\" width=\"0\"><mover accent=\"true\"><mphantom>"
        ),
        "{page}"
    );
    assert!(
        page.contains("<mpadded class=\"rv-math-obrace\" height=\"0.22em\" depth=\"0\"><mphantom>"),
        "{page}"
    );
    assert!(
        page.contains("<mspace width=\"1em\"></mspace></munder></mrow><mrow><mrow class=\"rv-math-label\"><mtext>the&nbsp;sum,&nbsp;over&nbsp;the&nbsp;ranking</mtext></mrow></mrow></mover>"),
        "{page}"
    );
    assert!(
        page.contains("<mpadded class=\"rv-math-ubrace\" height=\"0\" depth=\"0.22em\"><mphantom>"),
        "{page}"
    );
    assert!(
        page.contains(
            "</mrow><mrow><mrow class=\"rv-math-label\"><mi>k</mi></mrow></mrow></munder>"
        ),
        "{page}"
    );
    // The visible term is never the base of an accent, where Firefox drops the dots of i and j.
    assert!(
        page.contains("</mpadded><munder accentunder=\"true\"><mrow><mi>x</mi>"),
        "{page}"
    );
    // The page draws the strip as a light mark in the formula's soft ink: a hairline whose ends
    // turn towards the term, from gradients, with no mask (a PDF writes a mask as soft masks that
    // viewers fringe with a grey line), no radius, no glyph that stretches in some engines only,
    // and nothing fetched. On paper the ends are straight ticks.
    for rule in [
        "mpadded.rv-math-obrace",
        "mpadded.rv-math-ubrace",
        "mrow.rv-math-label",
        "position: relative; color: var(--rv-math-soft, var(--rv-ink-soft)); --rv-math-hair: .05em; --rv-math-turn: .14em;",
        "background-image: linear-gradient(currentColor, currentColor), radial-gradient(circle at 100% 100%, var(--rv-math-ring))",
        "@media print {",
    ] {
        assert!(html.contains(rule), "{rule}");
    }
    let sheet = &html[html.find("--rv-math-hair").expect("the mark's sheet")..];
    let sheet = &sheet[..sheet.find("</style>").unwrap_or(sheet.len())];
    for absent in ["mask", "border-radius", "data:image", "url("] {
        assert!(!sheet.contains(absent), "{absent}");
    }
    assert!(!html.contains("⏞") && !html.contains("⏟"));
    // A page without a brace is sent none of its drawing.
    let (plain, _) = render(r"$$\overline{x} + \hat{y}$$");
    assert!(!plain.contains("--rv-math-hair") && !plain.contains("rv-math-obrace {"));
}

#[test]
fn a_brace_annotates_one_entry_a_row_and_a_column_of_a_matrix() {
    let (html, diagnostics) = render(concat!(
        r"$$\begin{bmatrix} 1 & \overbrace{\underbrace{0.42}_{\text{low}}}^{\text{peak}} \\ 3 & 4 \end{bmatrix}",
        r" \quad \underbrace{\begin{bmatrix} 1 & 2 & 3 \end{bmatrix}}_{\text{one row}}",
        r" \quad \overbrace{\begin{bmatrix} 1 \\ 2 \\ 3 \end{bmatrix}}^{\text{one column}}$$"
    ));
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    assert_eq!(page.matches("class=\"rv-math-brace\"").count(), 4, "{page}");
    // An entry braced over and under keeps its cell: the inner brace is not copied into the outer
    // one's hidden term, and the entry claims no more than its row's own height and depth.
    assert!(
        page.contains("<mtd><mpadded height=\"1.73em\"><mpadded depth=\"0.7em\"><mover><mrow><mpadded class=\"rv-math-brace\""),
        "{page}"
    );
}

/// The struts that open the rows of the first table in `math`, as (height, depth) in em.
fn struts(math: &str) -> Vec<(String, String)> {
    math.split("<mtd><mspace width=\"0em\" height=\"")
        .skip(1)
        .map(|rest| {
            let (height, rest) = rest.split_once("em\" depth=\"").expect("a depth");
            let depth = rest.split_once("em\"").expect("an end").0;
            (height.to_owned(), depth.to_owned())
        })
        .collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(h, d)| ((*h).to_owned(), (*d).to_owned()))
        .collect()
}

#[test]
fn a_note_on_a_matrix_entry_stands_between_rows_that_keep_one_pitch() {
    // A matrix with no note keeps its rows a line apart.
    let plain = display_whole(r"\begin{bmatrix} 1 & 2 \\ 3 & 4 \\ 5 & 6 \end{bmatrix}");
    assert_eq!(
        struts(&plain),
        pairs(&[("0.78", "0.3"), ("0.78", "0.3"), ("0.78", "0.3")])
    );
    // A note over and under one entry: every row keeps the same pitch, a lane of room between
    // each two rows, and room above the first row for its note; the noted entry claims its row's
    // height and depth, so its row is no taller than the others.
    let noted = display_whole(
        r"\begin{bmatrix} 1 & \overbrace{\underbrace{2}_{\text{low}}}^{\text{peak}} \\ 3 & 4 \\ 5 & 6 \end{bmatrix}",
    );
    assert_eq!(
        struts(&noted),
        pairs(&[("1.73", "0.7"), ("1.18", "0.7"), ("1.18", "0.3")])
    );
    assert!(
        noted.contains("<mpadded height=\"1.73em\"><mpadded depth=\"0.7em\"><mover>"),
        "{noted}"
    );
    // A lane that holds a note under one row and a note over the next has room for both.
    let both = display_whole(
        r"\begin{bmatrix} \underbrace{1}_{\text{a}} & 2 \\ \overbrace{3}^{\text{b}} & 4 \end{bmatrix}",
    );
    assert_eq!(struts(&both), pairs(&[("0.78", "1.6"), ("1.18", "0.3")]));
    // A note on a row written as a nested matrix stands further out, by the nested rows' strut.
    let row = display_whole(
        r"\begin{bmatrix} \underbrace{\begin{matrix} 1 & 2 \end{matrix}}_{\text{one row}} \\ \begin{matrix} 3 & 4 \end{matrix} \end{bmatrix}",
    );
    assert_eq!(&struts(&row)[..1], &pairs(&[("0.78", "0.875")])[..]);
    assert!(
        row.contains("<mspace width=\"0em\" height=\"1.355em\" depth=\"0.3em\">"),
        "{row}"
    );
    // An entry taller than a row, a fraction or a column, keeps its own room for its note.
    let tall = display_whole(
        r"\begin{bmatrix} \overbrace{\frac{1}{2}}^{\text{half}} & 1 \\ 2 & 3 \end{bmatrix}",
    );
    assert_eq!(struts(&tall)[0], ("2.15".to_owned(), "1.1".to_owned()));
    assert!(
        tall.contains("</mspace><mover><mrow><mpadded class=\"rv-math-brace\""),
        "{tall}"
    );
    assert!(!tall.contains("<mpadded height=\"2.15em\">"), "{tall}");
    // The page draws a nested matrix with no room at its own top and bottom.
    let (html, _) = render("$$x$$");
    for rule in [
        ".rv-report__body mtd mtable:not([class]) > mtr:first-child > mtd { padding-top: 0; }",
        ".rv-report__body mtd mtable:not([class]) > mtr:last-child > mtd { padding-bottom: 0; }",
    ] {
        assert!(html.contains(rule), "{rule}");
    }
}

#[test]
fn a_formula_sets_its_figures_and_words_in_the_text_face_and_its_marks_in_the_soft_ink() {
    // Figures are the style's tabular figures and words its text face, as in a table; the math
    // face stays behind both for the figures and letters the text face lacks. Operators,
    // delimiters, fraction bars and notes take the soft ink, and a fraction's parts the ink.
    let (html, _) = render("$$x$$");
    for rule in [
        ".rv-report__body math { --rv-math-ink: var(--rv-ink); --rv-math-soft: var(--rv-ink-soft); }",
        ".rv-report__body mn { font-variant-numeric: lining-nums tabular-nums; }",
        ".rv-report__body mn,.rv-report__body mtext{font-family:var(--rv-font-text),\"STIX Two Math\"}",
        ".rv-report__body mo, .rv-report__body mfrac { color: var(--rv-math-soft); }",
        ".rv-report__body mfrac > * { color: var(--rv-math-ink); }",
        ".rv-report__body mrow.rv-math-label { color: var(--rv-math-soft); }",
    ] {
        assert!(html.contains(rule), "{rule}");
    }
    // A number that is a script, a fraction's part or a root's index stands in a row of its own,
    // so Firefox still sets it at script size: it keeps a script that names a face full size.
    let math = display(r"x_2 + \frac{1}{4} + \sqrt[3]{y} + p_{12}^{k}");
    for part in [
        "<msub><mi>x</mi><mrow><mn>2</mn></mrow></msub>",
        "<mfrac><mrow><mn>1</mn></mrow><mrow><mn>4</mn></mrow></mfrac>",
        "<mroot><mi>y</mi><mrow><mn>3</mn></mrow></mroot>",
        "<msubsup><mi>p</mi><mrow><mn>12</mn></mrow><mi>k</mi></msubsup>",
    ] {
        assert!(math.contains(part), "{part}: {math}");
    }
}

#[test]
fn a_wide_hat_uses_the_mark_that_chromium_stretches_and_a_hat_over_one_letter_the_plain_one() {
    let (html, diagnostics) = render(r"$$\widehat{abcdef} + \hat{x}$$");
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    assert!(
        page.contains("<mo stretchy=\"true\">\u{302}</mo>"),
        "{page}"
    );
    assert!(page.contains("<mo stretchy=\"true\">ˆ</mo>"), "{page}");
}

#[test]
fn a_line_over_or_under_an_argument_is_drawn_by_the_page() {
    let (html, diagnostics) = render(r"$\overline{AB} + \underline{x+y}$");
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    assert!(
        html.contains("<mrow class=\"rv-math-overline\"><mrow><mi>A</mi><mi>B</mi></mrow></mrow>")
    );
    assert!(html.contains("<mrow class=\"rv-math-underline\">"));
}

#[test]
fn long_names_set_as_one_word() {
    let (html, diagnostics) = render(
        r"$$\mathit{average\_precision} + \text{average\_precision} + \operatorname{recall\_at\_k} + \mathrm{AP}@k + \mathrm{d}x$$",
    );
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    assert!(page.contains("<mi>𝑎𝑣𝑒𝑟𝑎𝑔𝑒_𝑝𝑟𝑒𝑐𝑖𝑠𝑖𝑜𝑛</mi>"), "{page}");
    assert!(page.contains("<mtext>average_precision</mtext>"), "{page}");
    assert!(page.contains("<mi>recall_at_k</mi>"), "{page}");
    assert!(page.contains("<mi>AP</mi>"), "{page}");
    // A single upright letter says so, so the engine does not slant it.
    assert!(
        page.contains("<mi mathvariant=\"normal\">d</mi><mi>x</mi>"),
        "{page}"
    );
    // No run of one-letter identifiers where a word was written.
    assert!(!page.contains("<mi>r</mi><mi>e</mi>") && !page.contains("<mi>𝑎</mi><mi>𝑣</mi>"));
}

#[test]
fn a_function_name_takes_the_thin_space_before_an_ordinary_atom_only() {
    let (html, _) = render(r"$\sin x + \sin(x) + \log_2 n$");
    let page = body(&html);
    assert!(
        page.contains("<mi>sin</mi><mspace width=\"0.1667em\"></mspace><mi>x</mi>"),
        "{page}"
    );
    assert!(
        page.contains("<mi>sin</mi><mo form=\"prefix\" stretchy=\"false\">(</mo>"),
        "{page}"
    );
    assert!(
        page.contains(
            "<msub><mi>log</mi><mrow><mn>2</mn></mrow></msub><mspace width=\"0.1667em\"></mspace><mi>n</mi>"
        ),
        "{page}"
    );
}

#[test]
fn delimiters_fit_what_they_enclose() {
    let (html, diagnostics) = render(
        r"$$P(k) \; [0, 1) \; |x| \; \left( \frac{a}{b} \right) \; \left\{ x \middle| x > 0 \right. \; \big( y \big)$$",
    );
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    // A plain delimiter keeps the size of its text, whatever stands beside it.
    assert!(page.contains("<mo form=\"prefix\" stretchy=\"false\">(</mo><mi>k</mi><mo form=\"postfix\" stretchy=\"false\">)</mo>"), "{page}");
    assert!(
        page.contains("<mo stretchy=\"false\" lspace=\"0\" rspace=\"0\">|</mo>"),
        "{page}"
    );
    // `\left` and `\right` grow with their contents, in one row with them.
    assert!(
        page.contains("<mrow><mo form=\"prefix\" fence=\"true\" stretchy=\"true\" symmetric=\"true\">(</mo><mfrac>"),
        "{page}"
    );
    assert!(
        page.contains(
            "<mo form=\"infix\" fence=\"true\" stretchy=\"true\" symmetric=\"true\">|</mo>"
        ),
        "{page}"
    );
    // `\big` sets a size.
    assert!(
        page.contains("minsize=\"1.2em\" maxsize=\"1.2em\">("),
        "{page}"
    );
}

#[test]
fn a_minus_that_is_a_sign_is_not_set_as_a_binary_operator() {
    let (html, _) = render(r"$x = -1 + (-2) - y$");
    let page = body(&html);
    assert_eq!(
        page.matches("<mo form=\"prefix\">−</mo>").count(),
        2,
        "{page}"
    );
    assert!(page.contains("<mo>−</mo><mi>y</mi>"), "{page}");
}

#[test]
fn operators_with_limits_keep_them_where_tex_puts_them() {
    let (html, diagnostics) = render(
        r"$$\sum_{k=1}^{n} a_k + \int_0^1 f + \lim_{n \to \infty} a_n + \sum\nolimits_k b$$",
    );
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    assert!(page.contains("<munderover><mo>∑</mo>"), "{page}");
    assert!(page.contains("<msubsup><mo>∫</mo>"), "{page}");
    assert!(
        page.contains("<munder><mo movablelimits=\"true\" lspace=\"0\" rspace=\"0\">lim</mo>"),
        "{page}"
    );
    assert!(page.contains("<msub><mo>∑</mo><mi>k</mi></msub>"), "{page}");

    // `\mathop` is an operator with limits too, like `\operatorname*`.
    let (html, diagnostics) = render(r"$$\mathop{\mathrm{argmax}}_{k} s_k$$");
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    assert!(
        body(&html).contains("<munder><mo movablelimits=\"true\" lspace=\"0\" rspace=\"0\">argmax</mo><mi>k</mi></munder>"),
        "{}",
        body(&html)
    );
}

#[test]
fn a_symbol_with_a_small_one_over_or_under_it_stays_the_kind_of_symbol_it_is() {
    let (html, diagnostics) = render(
        r"$$X \stackrel{\text{iid}}{\sim} P \quad a \overset{!}{=} b \quad \underset{k}{\max} s$$",
    );
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    assert!(
        page.contains("<mover><mo>∼</mo><mtext>iid</mtext></mover>"),
        "{page}"
    );
    assert!(
        page.contains("<mover><mo>=</mo><mi>!</mi></mover>"),
        "{page}"
    );
    assert!(
        page.contains(
            "<munder><mo movablelimits=\"true\" lspace=\"0\" rspace=\"0\">max</mo><mi>k</mi></munder>"
        ),
        "{page}"
    );
}

#[test]
fn font_commands_use_the_mathematical_alphabets_every_engine_draws() {
    let (html, diagnostics) =
        render(r"$\mathbf{v}_i \cdot \mathbb{R} + \mathcal{L} + \boldsymbol{\alpha}$");
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    assert!(page.contains("<mi>𝐯</mi>"), "{page}");
    assert!(page.contains("<mi>ℝ</mi>"), "{page}");
    assert!(page.contains("<mi>ℒ</mi>"), "{page}");
    assert!(page.contains("<mi>𝜶</mi>"), "{page}");
    assert!(!page.contains("mathvariant=\"bold"), "{page}");
}

#[test]
fn every_font_command_draws_its_own_alphabet_or_is_refused_by_name() {
    // Each command sets every Latin letter in a different alphabet, never in the plain one.
    let alphabet: String = ('A'..='Z').chain('a'..='z').collect();
    for command in [
        "mathbf",
        "boldsymbol",
        "bm",
        "mathit",
        "mathcal",
        "mathscr",
        "mathfrak",
        "mathbb",
        "mathsf",
        "mathtt",
    ] {
        let (html, diagnostics) = render(&format!("$$\\{command}{{{alphabet}}}$$"));
        assert!(
            math_findings(&diagnostics).is_empty(),
            "{command}: {diagnostics:?}"
        );
        let page = body(&html);
        let word = page
            .split("<mi>")
            .nth(1)
            .and_then(|rest| rest.split("</mi>").next())
            .unwrap_or_else(|| panic!("{command}: no word in {page}"));
        assert_eq!(word.chars().count(), 52, "{command}: {word}");
        assert!(word.chars().all(|c| !c.is_ascii()), "{command}: {word}");
    }

    // Vectors and matrices in bold, the notation a reader expects, and the other alphabets.
    for (tex, shown) in [
        (r"\mathbf{x}", "𝐱"),
        (r"\mathbf{W}", "𝐖"),
        (r"\mathbf{viewer}", "𝐯𝐢𝐞𝐰𝐞𝐫"),
        (r"\mathbf{1}", "𝟏"),
        (r"\mathbf{\alpha}", "𝛂"),
        (r"\boldsymbol{x}", "𝒙"),
        (r"\boldsymbol{\mu}", "𝝁"),
        (r"\mathcal{B}", "ℬ"),
        (r"\mathsf{batch}", "𝖻𝖺𝗍𝖼𝗁"),
        (r"\mathtt{batch}", "𝚋𝚊𝚝𝚌𝚑"),
        (r"\mathbb{R}", "ℝ"),
    ] {
        let (html, diagnostics) = render(&format!("$${tex}$$"));
        assert!(math_findings(&diagnostics).is_empty(), "{tex}");
        assert!(
            body(&html).contains(&format!("<mi>{shown}</mi>")),
            "{tex}: {}",
            body(&html)
        );
    }

    // A letter the alphabet does not have is refused with the command named, not drawn plain.
    for (tex, command) in [
        (r"\mathbf{é}", r"\mathbf"),
        (r"\boldsymbol{ř}", r"\boldsymbol"),
        (r"\mathcal{\alpha}", r"\mathcal"),
        (r"\mathbb{\beta}", r"\mathbb"),
        (r"\mathsf{ř}", r"\mathsf"),
    ] {
        let (html, diagnostics) = render(&format!("$${tex}$$"));
        let findings = math_findings(&diagnostics);
        assert_eq!(findings.len(), 1, "{tex}: {diagnostics:?}");
        assert!(
            findings[0]
                .message
                .contains(&format!("`{command}` has no form of the letter")),
            "{tex}: {}",
            findings[0].message
        );
        assert!(
            findings[0].message.contains(&format!("The TeX is `{tex}`")),
            "{tex}"
        );
        assert!(body(&html).contains("rv-math-error"), "{tex}");
    }
}

#[test]
fn the_environments_and_commands_a_tex_author_pastes_are_set_or_refused_by_name() {
    // Set: an equation takes no number, its label and `\nonumber` are ignored, `\tag` prints.
    for (tex, expect) in [
        (
            r"\begin{equation} a = b \end{equation}",
            "<mtable class=\"rv-math-lines\">",
        ),
        (r"\begin{align*} a &= b \\ c &= d \end{align*}", "<mtable"),
        (r"\begin{gather} a = b \\ c = d \end{gather}", "<mtable"),
        (r"\begin{split} a &= b \\ &= c \end{split}", "<mtable"),
        (
            r"\begin{alignedat}{2} a &= b & c &= d \\ e &= f \end{alignedat}",
            "<mtable",
        ),
        (
            r"\sum_{\begin{subarray}{c} i \in A \\ j \in B \end{subarray}} x",
            "<mtable",
        ),
        (
            r"\begin{align} a &= b \label{first} \\ c &= d \nonumber \end{align}",
            "<mtable",
        ),
        (r"a = b \tag{1}", "<mtext>(1)</mtext>"),
        (r"a = b \tag*{(A)}", "<mtext>(A)</mtext>"),
        (r"a \bmod b", "<mo>mod</mo>"),
        (r"x \equiv y \pmod{n}", "<mi>mod</mi>"),
        (r"\begin{array}{ c r l } a & b & c \end{array}", "<mtable"),
    ] {
        let (html, diagnostics) = render(&format!("$${tex}$$"));
        assert!(
            math_findings(&diagnostics).is_empty(),
            "{tex}: {diagnostics:?}"
        );
        assert!(body(&html).contains(expect), "{tex}: {}", body(&html));
    }
    let (html, _) = render(r"$$\begin{align} a &= b \label{first} \end{align}$$");
    assert!(!body(&html).contains("first"), "{}", body(&html));

    // Refused rather than drawn without what they ask for: a column format or a rule this does
    // not draw, a rule line outside a table, a command with no counterpart here.
    for (tex, reason) in [
        (
            r"\begin{array}{c|p{2cm}} a & b \end{array}",
            "the `array` column format `c|p{2cm}` is not supported: `p` is not an `l`, `c` or `r` column or a `|` rule",
        ),
        (
            r"\begin{array}{c||c} a & b \end{array}",
            "a double rule `||` is not drawn, write one `|`",
        ),
        (
            r"\begin{array}{cc} a & b \\ \hdashline c & d \end{array}",
            r"`\hdashline` is not supported",
        ),
        (
            r"a \hline b",
            r"`\hline` belongs where a row of an `array` or a matrix starts",
        ),
        (
            r"\begin{bmatrix*}[x] 1 \end{bmatrix*}",
            r"`\begin{bmatrix*}[x]` is not supported: the alignment is `l`, `c` or `r`",
        ),
        (
            r"a \hspace{400em} b",
            r"`\hspace{400em}` is not a length this can set",
        ),
        (r"\sideset{_a}{_b}\sum x", r"`\sideset` is not supported"),
    ] {
        let (html, diagnostics) = render(&format!("$${tex}$$"));
        let findings = math_findings(&diagnostics);
        assert_eq!(findings.len(), 1, "{tex}: {diagnostics:?}");
        assert!(
            findings[0].message.contains(reason),
            "{tex}: {}",
            findings[0].message
        );
        assert!(body(&html).contains("rv-math-error"), "{tex}");
    }
}

#[test]
fn matrices_cases_and_aligned_rows_are_tables() {
    let (html, diagnostics) = render(
        "$$\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix} \\quad f(x) = \\begin{cases} 1 & \\text{if } x > 0 \\\\ 0 & \\text{otherwise} \\end{cases}$$\n\n$$\\begin{aligned} y &= a x + b \\\\ &= c \\end{aligned}$$",
    );
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    assert_eq!(page.matches("<mtr>").count(), 6, "{page}");
    assert!(page.contains("<mtable class=\"rv-math-cases\">"), "{page}");
    assert!(
        page.contains("<mtable class=\"rv-math-aligned\">"),
        "{page}"
    );
    assert!(page.contains(">(</mo><mtable>"), "{page}");
    assert!(
        page.contains("<mtd><mtext>if&nbsp;</mtext><mi>x</mi>"),
        "{page}"
    );
}

/// The strut that opens each row of a matrix or an `array`.
const STRUT: &str = "<mspace width=\"0em\" height=\"0.78em\" depth=\"0.3em\"></mspace>";

/// The `<math>` of a display formula that sets with no finding, with its struts.
fn display_whole(tex: &str) -> String {
    let (html, diagnostics) = render(&format!("$${tex}$$"));
    assert!(
        math_findings(&diagnostics).is_empty(),
        "{tex}: {diagnostics:?}"
    );
    let page = body(&html);
    let start = page.find("<math").expect("a formula");
    let end = page[start..].find("</math>").expect("its end");
    page[start..start + end].to_owned()
}

/// The `<math>` of a display formula that sets with no finding, without the strut of each row
/// of a matrix, so an assertion reads as the cells do.
fn display(tex: &str) -> String {
    let mut math = display_whole(tex);
    const OPEN: &str = "<mspace width=\"0em\"";
    while let Some(start) = math.find(OPEN) {
        let end =
            start + math[start..].find("</mspace>").expect("the strut ends") + "</mspace>".len();
        math.replace_range(start..end, "");
    }
    math
}

#[test]
fn each_row_of_a_table_opens_with_a_strut_the_height_of_its_line() {
    // Engines measure a cell of numbers differently, so the first cell of every row carries an
    // unseen space of no width: a line high in a matrix, higher between the lines of a
    // derivation and the rows of `cases`, lower in a `\substack`.
    let math = display_whole(r"\begin{bmatrix} 1 & 2 \\ 3 & 4 \end{bmatrix}");
    assert_eq!(math.matches(STRUT).count(), 2, "{math}");
    assert!(
        math.contains(&format!(
            "<mtr><mtd>{STRUT}<mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr>"
        )),
        "{math}"
    );
    const LINE: &str = "<mspace width=\"0em\" height=\"0.8em\" depth=\"0.3em\"></mspace>";
    for tex in [
        r"\begin{aligned} a &= b \\ &= c \end{aligned}",
        r"\begin{gathered} a = b \\ c = d \end{gathered}",
        r"\begin{cases} 1 & x \\ 0 & y \end{cases}",
        r"a = b \\ c = d",
    ] {
        let math = display_whole(tex);
        assert_eq!(math.matches(LINE).count(), 2, "{tex}: {math}");
        assert_eq!(
            math.matches("<mspace width=\"0em\"").count(),
            2,
            "{tex}: {math}"
        );
    }
    let math = display_whole(r"\sum_{\substack{i \\ j}} x");
    assert_eq!(
        math.matches(
            "<mtr><mtd><mspace width=\"0em\" height=\"0.72em\" depth=\"0.24em\"></mspace>"
        )
        .count(),
        2,
        "{math}"
    );
    // A row of a matrix that holds a fraction opens with a strut as high as a fraction, so two
    // fractions over each other keep the same room in every engine; the row of numbers does not.
    const TALL: &str = "<mspace width=\"0em\" height=\"1.2em\" depth=\"0.7em\"></mspace>";
    let math = display_whole(r"\begin{bmatrix} 1 & \frac{1}{2} \\ 3 & 4 \end{bmatrix}");
    assert!(
        math.contains(&format!("<mtr><mtd>{TALL}<mn>1</mn></mtd>")),
        "{math}"
    );
    assert!(
        math.contains(&format!("<mtr><mtd>{STRUT}<mn>3</mn></mtd>")),
        "{math}"
    );
    // The page gives a cell only a little room above and below the strut, and the columns 1em.
    let (html, _) = render("$$x$$");
    for rule in [
        ".rv-report__body mtd { padding: .09em .5em; line-height: 1; }",
        ".rv-report__body mtable.rv-math-aligned mtd, .rv-report__body mtable.rv-math-lines mtd, .rv-report__body mtable.rv-math-cases mtd { padding-block: .2em; }",
        ".rv-report__body mtable.rv-math-stack mtd { padding-block: 0; }",
        ".rv-report__body mtd:first-child { padding-left: .18em; }",
        ".rv-report__body mtd:last-child { padding-right: .18em; }",
    ] {
        assert!(html.contains(rule), "{rule}");
    }
}

#[test]
fn every_matrix_sets_between_delimiters_that_grow_to_it() {
    for (env, open, close) in [
        ("pmatrix", "(", ")"),
        ("bmatrix", "[", "]"),
        ("Bmatrix", "{", "}"),
        ("vmatrix", "|", "|"),
        ("Vmatrix", "‖", "‖"),
    ] {
        let math = display(&format!(r"\begin{{{env}}} 1 & 2 \\ 3 & 4 \end{{{env}}}"));
        assert!(
            math.contains(&format!(
                "<mrow><mo form=\"prefix\" fence=\"true\" stretchy=\"true\" symmetric=\"true\">{open}</mo><mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd></mtr><mtr><mtd><mn>3</mn></mtd><mtd><mn>4</mn></mtd></mtr></mtable><mo form=\"postfix\" fence=\"true\" stretchy=\"true\" symmetric=\"true\">{close}</mo></mrow>"
            )),
            "{env}: {math}"
        );
    }
    // The bare matrix has no delimiter, and the small one is set at the size of a script.
    let math = display(r"\begin{matrix} 1 & 2 \\ 3 & 4 \end{matrix}");
    assert!(!math.contains("<mo"), "{math}");
    let math = display(r"\left( \begin{smallmatrix} a & b \\ c & d \end{smallmatrix} \right)");
    assert!(
        math.contains("<mstyle displaystyle=\"false\" scriptlevel=\"1\"><mtable>"),
        "{math}"
    );
}

#[test]
fn a_matrix_holds_signed_numbers_fractions_and_bold_names() {
    let math =
        display(r"\mathbf{A} = \begin{bmatrix} 2 & -1 \\ -\frac{1}{2} & \mathbf{v} \end{bmatrix}");
    assert!(math.starts_with("<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"block\"><mi>𝐀</mi><mo>=</mo>"), "{math}");
    // A minus that opens a cell is the number's sign, so it sits against its number.
    assert!(
        math.contains("<mtd><mo form=\"prefix\">−</mo><mn>1</mn></mtd>"),
        "{math}"
    );
    assert!(
        math.contains("<mtd><mo form=\"prefix\">−</mo><mfrac><mrow><mn>1</mn></mrow><mrow><mn>2</mn></mrow></mfrac></mtd><mtd><mi>𝐯</mi></mtd>"),
        "{math}"
    );
    // One alignment for every column, for a column of signed numbers.
    let math = display(r"\begin{bmatrix*}[r] 10 & -1 \\ -2 & 3 \end{bmatrix*}");
    assert_eq!(
        math.matches("<mtd class=\"rv-math-r\">").count(),
        4,
        "{math}"
    );
    // `\\[6pt]` asks for room under a row, which the page sets itself: it is read and dropped,
    // never set as the first cell of the next row. Brackets that hold no length are a cell.
    let math = display(r"\begin{bmatrix} \frac{1}{2} \\[6pt] 3 \\* 4 \end{bmatrix}");
    assert!(
        !math.contains("pt") && !math.contains("stretchy=\"false\">[</mo>"),
        "{math}"
    );
    assert_eq!(math.matches("<mtr>").count(), 3, "{math}");
    assert!(
        math.contains("<mtr><mtd><mn>3</mn></mtd></mtr><mtr><mtd><mn>4</mn></mtd></mtr>"),
        "{math}"
    );
    let math = display(r"\begin{matrix} a \\ [b] \end{matrix}");
    assert!(
        math.contains("<mtd><mo form=\"prefix\" stretchy=\"false\">[</mo><mi>b</mi>"),
        "{math}"
    );
    // A term that takes its room without being drawn lines a column up too.
    let math = display(r"\begin{bmatrix} \phantom{-}1 \\ -2 \end{bmatrix}");
    assert!(
        math.contains("<mphantom><mo form=\"prefix\">−</mo></mphantom><mn>1</mn>"),
        "{math}"
    );
}

#[test]
fn matrices_side_by_side_keep_a_thin_space_between_their_brackets() {
    const THIN: &str = "<mspace width=\"0.1667em\"></mspace>";
    // A product of two matrices and its result: the factors stand a thin space apart, as TeX
    // sets two `\left…\right` groups, and the relation brings its own space.
    let math = display(
        r"\begin{bmatrix} 1 & 2 \\ 3 & 4 \end{bmatrix} \begin{bmatrix} 5 & 6 \\ 7 & 8 \end{bmatrix} = \begin{bmatrix} 19 & 22 \\ 43 & 50 \end{bmatrix}",
    );
    assert_eq!(math.matches(THIN).count(), 1, "{math}");
    assert!(
        math.contains(&format!("]</mo></mrow>{THIN}<mrow><mo form=\"prefix\" fence=\"true\" stretchy=\"true\" symmetric=\"true\">[</mo>")),
        "{math}"
    );
    assert!(math.contains("]</mo></mrow><mo>=</mo><mrow>"), "{math}");
    // A row vector times a column vector: one row of three cells, then three rows of one.
    let math = display(
        r"\begin{bmatrix} 1 & 2 & 3 \end{bmatrix} \begin{bmatrix} 4 \\ 5 \\ 6 \end{bmatrix} = 32",
    );
    assert!(
        math.contains(&format!("<mtable><mtr><mtd><mn>1</mn></mtd><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr></mtable><mo form=\"postfix\" fence=\"true\" stretchy=\"true\" symmetric=\"true\">]</mo></mrow>{THIN}")),
        "{math}"
    );
    assert_eq!(math.matches("<mtr>").count(), 4, "{math}");
    // A scalar or a name before a matrix, a name after it, and a function name, which brings
    // its own thin space and gets no second one.
    let math = display(r"2 \begin{pmatrix} a \end{pmatrix} \mathbf{x}");
    assert_eq!(math.matches(THIN).count(), 2, "{math}");
    let math = display(r"\det \begin{pmatrix} a \end{pmatrix}");
    assert_eq!(math.matches(THIN).count(), 1, "{math}");
    // An `array` between `\left[` and `\right]` is a matrix beside its neighbours too; a
    // bracket around anything else is not.
    let math = display(r"\mathbf{x} \left[ \begin{array}{rr} 1 & 2 \end{array} \right]");
    assert_eq!(math.matches(THIN).count(), 1, "{math}");
    let math = display(r"x \left[ a + b \right] y");
    assert_eq!(math.matches(THIN).count(), 0, "{math}");
}

#[test]
fn an_array_aligns_its_columns_and_draws_its_rules() {
    // `l`, `c` and `r` columns, a rule between the first two, and a rule under the heading row.
    let math = display(
        r"\begin{array}{l|cr} \text{item} & n & \text{sum} \\ \hline \text{first} & 3 & 12.5 \end{array}",
    );
    assert!(
        math.contains("<mtr><mtd class=\"rv-math-l\"><mtext>item</mtext></mtd><mtd class=\"rv-math-vl\"><mi>n</mi></mtd><mtd class=\"rv-math-r\"><mtext>sum</mtext></mtd></mtr>"),
        "{math}"
    );
    assert!(
        math.contains("<mtr><mtd class=\"rv-math-l rv-math-ht\"><mtext>first</mtext></mtd><mtd class=\"rv-math-vl rv-math-ht\"><mn>3</mn></mtd><mtd class=\"rv-math-r rv-math-ht\"><mn>12.5</mn></mtd></mtr>"),
        "{math}"
    );
    // Rules at the edges, and a row shorter than the table still carries its rules.
    let math = display(r"\begin{array}{|c|c|} \hline a & b \\ \hline c \\ \hline \end{array}");
    assert!(
        math.contains("<mtr><mtd class=\"rv-math-vl rv-math-ht\"><mi>a</mi></mtd><mtd class=\"rv-math-vl rv-math-vr rv-math-ht\"><mi>b</mi></mtd></mtr><mtr><mtd class=\"rv-math-vl rv-math-ht rv-math-hb\"><mi>c</mi></mtd><mtd class=\"rv-math-vl rv-math-vr rv-math-ht rv-math-hb\"></mtd></mtr>"),
        "{math}"
    );
    // The page draws each rule on its cell in the style's rule colour, as a table's rules are,
    // lighter than the figures between them.
    let (html, _) = render("$$x$$");
    for rule in [
        ".rv-report__body mtd.rv-math-vl { border-left: .05em solid var(--rv-rule); padding-left: .5em; }",
        ".rv-report__body mtd.rv-math-vr { border-right: .05em solid var(--rv-rule); padding-right: .5em; }",
        // A right-aligned cell needs the engine's own value where a cell's content is a block.
        ".rv-report__body mtd.rv-math-r { text-align: right; text-align: -webkit-right; text-align: -moz-right; }",
        ".rv-report__body mtd.rv-math-ht { border-top: .05em solid var(--rv-rule); }",
        ".rv-report__body mtd.rv-math-hb { border-bottom: .05em solid var(--rv-rule); }",
    ] {
        assert!(html.contains(rule), "{rule}");
    }
}

#[test]
fn a_matrix_too_wide_for_a_narrow_column_follows_the_display_rule() {
    // Eight columns of long numbers are wider than a phone's column, so the formula names its
    // width and the page scales it, then lets it scroll; a small matrix names none.
    let wide = display(
        r"\begin{bmatrix} 1024 & 2048 & 4096 & 8192 & 16384 & 32768 & 65536 & 131072 \end{bmatrix}",
    );
    assert!(wide.contains(" class=\"rv-math-w27\""), "{wide}");
    let small = display(r"\begin{bmatrix} 1 & 2 \\ 3 & 4 \end{bmatrix}");
    assert!(!small.contains("rv-math-w"), "{small}");
}

#[test]
fn a_term_is_coloured_by_its_meaning_in_the_styles_own_colours() {
    // `\textcolor` colours its argument; `\color` colours the rest of its group.
    let math = display(r"a + \textcolor{up}{b} {\color{down} - c + d} + e");
    assert!(
        math.contains("<mrow class=\"rv-math-up\"><mi>b</mi></mrow><mrow class=\"rv-math-down\"><mo form=\"prefix\">−</mo><mi>c</mi><mo>+</mo><mi>d</mi></mrow><mo>+</mo><mi>e</mi>"),
        "{math}"
    );
    // After a term in the same group the coloured minus is still the operator between them.
    let math = display(r"a \color{hold} - b");
    assert!(
        math.contains("<mi>a</mi><mrow class=\"rv-math-hold\"><mo>−</mo><mi>b</mi></mrow>"),
        "{math}"
    );
    // A coloured operator keeps its place, a coloured sum its limits, an entry of a matrix its cell.
    let math = display(r"a \textcolor{down}{-} b \textcolor{neutral}{\sum}_{i}^{n} x_i");
    assert!(
        math.contains("<mi>a</mi><mrow class=\"rv-math-down\"><mo>−</mo></mrow><mi>b</mi>"),
        "{math}"
    );
    assert!(
        math.contains("<munderover><mrow class=\"rv-math-neutral\"><mo>∑</mo></mrow><mi>i</mi><mi>n</mi></munderover>"),
        "{math}"
    );
    let math = display(r"\begin{bmatrix} \textcolor{up}{1} & 2 \end{bmatrix}");
    assert!(
        math.contains("<mtd><mrow class=\"rv-math-up\"><mn>1</mn></mrow></mtd>"),
        "{math}"
    );
    assert!(!math.contains("style="), "{math}");
    // Each name is the style's status colour, as a callout's title is, so it follows the style,
    // its dark scheme and the printed page; `neutral` is the text's ink. A coloured term draws its
    // operators, fraction bars and marks in its own colour too, not the soft ink.
    let (html, _) = render("$$x$$");
    for rule in [
        ".rv-report__body .rv-math-up { color: var(--rv-up); --rv-math-ink: var(--rv-up); --rv-math-soft: var(--rv-up); }",
        ".rv-report__body .rv-math-down { color: var(--rv-down); --rv-math-ink: var(--rv-down); --rv-math-soft: var(--rv-down); }",
        ".rv-report__body .rv-math-hold { color: var(--rv-hold); --rv-math-ink: var(--rv-hold); --rv-math-soft: var(--rv-hold); }",
        ".rv-report__body .rv-math-neutral { color: var(--rv-ink); --rv-math-ink: var(--rv-ink); }",
    ] {
        assert!(html.contains(rule), "{rule}");
    }
}

#[test]
fn a_colour_of_the_authors_own_is_refused_with_the_names_to_write() {
    const NAMES: &str =
        "write `up`, `down`, `hold` or `neutral`, which the style draws in its own colours";
    for (tex, says) in [
        (
            r"\textcolor{red}{x}".to_owned(),
            format!("`red` is not a colour a formula can name: {NAMES} (`down` is the style's red)"),
        ),
        (
            r"\textcolor{green}{x}".to_owned(),
            format!("`green` is not a colour a formula can name: {NAMES} (`up` is the style's green)"),
        ),
        (
            r"\color{orange} x".to_owned(),
            format!("`orange` is not a colour a formula can name: {NAMES} (`hold` is the style's amber)"),
        ),
        (
            r"\color{black} x".to_owned(),
            format!("`black` is not a colour a formula can name: {NAMES} (`neutral` is the text's own colour)"),
        ),
        (
            r"\textcolor{accent}{x}".to_owned(),
            format!("`accent` is not a colour a formula can name: {NAMES}. The TeX is"),
        ),
        (
            r"\textcolor{#c0392b}{x}".to_owned(),
            format!(r"`\textcolor` takes a colour by its meaning, not a value such as `#c0392b`: {NAMES}"),
        ),
        (
            r"\color[rgb]{1,0,0} x".to_owned(),
            format!(r"`\color` takes a colour by its meaning, not a value such as `1,0,0`: {NAMES}"),
        ),
        (
            r"\textcolor{red!50!black}{x}".to_owned(),
            format!(r"`\textcolor` takes a colour by its meaning, not a value such as `red!50!black`: {NAMES}"),
        ),
        (
            r"\textcolor x y".to_owned(),
            r"`\textcolor` needs a colour in braces: `up`, `down`, `hold` or `neutral`".to_owned(),
        ),
        (
            r"\colorbox{up}{x}".to_owned(),
            r"`\colorbox` fills a box or defines a colour of the author's own, which a report does not take; mark a term with `\boxed{…}`, or colour it by its meaning with `\textcolor{up}{…}` (`up`, `down`, `hold` or `neutral`)".to_owned(),
        ),
    ] {
        let (html, diagnostics) = render(&format!("$${tex}$$"));
        let findings = math_findings(&diagnostics);
        assert_eq!(findings.len(), 1, "{tex}: {diagnostics:?}");
        assert!(
            findings[0].message.contains(&says),
            "{tex}: {}",
            findings[0].message
        );
        let page = body(&html);
        assert!(page.contains("rv-math-error") && !page.contains("<math"), "{tex}: {page}");
    }
}

#[test]
fn a_term_is_boxed_and_a_part_of_a_formula_set_smaller() {
    // `\boxed` marks an entry of a matrix with a frame the page draws, as a class and no style.
    let math = display(r"\begin{bmatrix} \boxed{1} & 2 \end{bmatrix} + \boxed{a + b}");
    assert!(
        math.contains("<mtd><mrow class=\"rv-math-boxed\"><mn>1</mn></mrow></mtd>"),
        "{math}"
    );
    assert!(
        math.contains("<mrow class=\"rv-math-boxed\"><mi>a</mi><mo>+</mo><mi>b</mi></mrow>"),
        "{math}"
    );
    // A size command sets the rest of its group smaller, so a wide matrix can be set small.
    for (command, class) in [
        ("small", "rv-math-small"),
        ("footnotesize", "rv-math-footnotesize"),
        ("scriptsize", "rv-math-scriptsize"),
    ] {
        let math = display(&format!(
            r"x + {{\{command} \begin{{bmatrix}} 1 & 2 \end{{bmatrix}}}} + y"
        ));
        assert!(
            math.contains(&format!("<mi>x</mi><mo>+</mo><mrow class=\"{class}\"><mrow><mo form=\"prefix\" fence=\"true\"")),
            "{command}: {math}"
        );
        assert!(
            math.contains("</mrow></mrow><mo>+</mo><mi>y</mi>"),
            "{command}: {math}"
        );
    }
    let math = display(r"{\scriptstyle a + b} {\scriptscriptstyle c}");
    assert!(
        math.contains("<mstyle displaystyle=\"false\" scriptlevel=\"1\"><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow></mstyle>"),
        "{math}"
    );
    assert!(
        math.contains("<mstyle displaystyle=\"false\" scriptlevel=\"2\"><mi>c</mi></mstyle>"),
        "{math}"
    );
    let (html, _) = render("$$x$$");
    for rule in [
        ".rv-report__body mrow.rv-math-boxed { border: .05em solid var(--rv-math-soft); padding: .18em .3em; }",
        ".rv-report__body mrow.rv-math-small { font-size: .9em; }",
        ".rv-report__body mrow.rv-math-footnotesize { font-size: .8em; }",
        ".rv-report__body mrow.rv-math-scriptsize { font-size: .7em; }",
    ] {
        assert!(html.contains(rule), "{rule}");
    }
    // A smaller part counts as narrower when the page decides whether a display fits.
    let wide =
        r"\begin{bmatrix} 1024 & 2048 & 4096 & 8192 & 16384 & 32768 & 65536 & 131072 \end{bmatrix}";
    assert!(display(wide).contains("rv-math-w27"));
    assert!(display(&format!(r"{{\scriptsize {wide}}}")).contains("rv-math-w20"));
    // A size a formula does not take is refused by name, and so is a size switch as an argument.
    for (tex, says) in [
        (
            r"{\Large x}",
            r"`\Large` is a size a formula does not take: a formula is set at the size of its page, and `\small`, `\footnotesize` or `\scriptsize` sets the rest of a group smaller",
        ),
        (
            r"x^\small 2",
            r"`\small` sets the rest of a group, so it cannot be an argument: write it inside braces, as `{\small …}`",
        ),
    ] {
        let (_, diagnostics) = render(&format!("$${tex}$$"));
        let findings = math_findings(&diagnostics);
        assert_eq!(findings.len(), 1, "{tex}: {diagnostics:?}");
        assert!(
            findings[0].message.contains(says),
            "{tex}: {}",
            findings[0].message
        );
    }
}

#[test]
fn an_arrow_carries_its_labels_and_a_space_its_written_length() {
    let math =
        display(r"\mathbf{A} \xrightarrow{R_2 - 2R_1} \mathbf{B} \xleftarrow[\text{below}]{f} C");
    assert!(
        math.contains("<mover><mo stretchy=\"true\">→</mo><mrow><mspace width=\"0.5em\"></mspace><msub><mi>R</mi><mrow><mn>2</mn></mrow></msub><mo>−</mo><mn>2</mn><msub><mi>R</mi><mrow><mn>1</mn></mrow></msub><mspace width=\"0.5em\"></mspace></mrow></mover>"),
        "{math}"
    );
    assert!(
        math.contains("<munderover><mo stretchy=\"true\">←</mo><mrow><mspace width=\"0.5em\"></mspace><mtext>below</mtext><mspace width=\"0.5em\"></mspace></mrow><mrow><mspace width=\"0.5em\"></mspace><mi>f</mi><mspace width=\"0.5em\"></mspace></mrow></munderover>"),
        "{math}"
    );
    let math = display(r"a \hspace{2em} b \hspace{18mu} c \hspace*{-1pt} d");
    for width in ["2em", "1em", "-0.1em"] {
        assert!(
            math.contains(&format!("<mspace width=\"{width}\"></mspace>")),
            "{width}: {math}"
        );
    }
}

#[test]
fn a_display_formula_is_one_element_that_the_page_scales_to_its_column() {
    // Wider than a column, a display formula still sets as one `<math>`: it is never cut in the
    // middle of the expression, which Firefox did when it wrapped the pieces of a cut one. The
    // class names its width in em, and the page sets the type from it.
    let long = r"$$\mathit{average\_precision} = \mathit{relevant\_items} + \mathit{retrieved\_items} - \mathit{ranked\_items} + \mathit{unranked\_items}$$";
    let (html, diagnostics) = render(long);
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    assert_eq!(page.matches("<math xmlns").count(), 1, "{page}");
    assert!(page.contains("display=\"block\""), "{page}");
    assert!(!page.contains("display=\"inline\""), "{page}");
    assert!(page.contains(" class=\"rv-math-w"), "{page}");
    assert!(page.contains("<span class=\"rv-math\"><math xmlns"));
    // The page shrinks it to 90 % of its box down to a floor, below which the box scrolls, and on
    // paper, where nothing scrolls, without the floor; no engine may wrap inside it.
    assert!(html.contains(".rv-report__body .rv-math { container-type: inline-size; }"));
    assert!(html.contains("clamp(.68em, calc(90cqw / var(--rv-w, 1)), 1.2em)"));
    assert!(html.contains("min(1.2em, calc(90cqw / var(--rv-w, 1)))"));
    assert!(html.contains(".rv-report__body math { white-space: nowrap; }"));
    assert!(html.contains("overflow-x: auto"));

    // One that fits a phone's column names nothing and keeps its usual size.
    let (html, _) = render(r"$$x^2 + y^2 = z^2$$");
    assert_eq!(body(&html).matches("<math xmlns").count(), 1);
    assert!(body(&html).contains("display=\"block\">"));
    assert!(!body(&html).contains("rv-math-w"), "{}", body(&html));
}

#[test]
fn a_wide_formula_names_the_next_width_up_so_the_page_can_fit_it() {
    // A fraction wider than any column: its class is the width in em, rounded up to a step.
    let fraction = r"$$\frac{\mathit{true\_positives\_in\_top\_k} + \mathit{false\_negatives\_in\_top\_k} + \mathit{ranked\_but\_not\_relevant} + \mathit{unranked\_but\_relevant}}{\mathit{all\_relevant\_items\_in\_the\_whole\_corpus} + \mathit{all\_retrieved\_items}}$$";
    let (html, diagnostics) = render(fraction);
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    assert_eq!(page.matches("<math xmlns").count(), 1, "{page}");
    let class = page
        .split("class=\"rv-math-w")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap_or_else(|| panic!("a wide formula names its width: {page}"));
    // About 46 em measured in Chromium, so the step above it.
    assert!(["48", "54"].contains(&class), "{class}");
    for step in [
        16, 18, 20, 22, 24, 27, 30, 34, 38, 43, 48, 54, 60, 68, 76, 86, 96, 112, 128, 160,
    ] {
        assert!(
            html.contains(&format!(
                ".rv-math > .rv-math-w{step} {{ --rv-w: {step}; }}"
            )),
            "{step}"
        );
    }

    // The same shape with shorter names names a narrower step.
    let (html, _) = render(
        r"$$\frac{\mathit{true\_positives\_in\_top\_k} + \mathit{false\_negatives\_in\_top\_k}}{\mathit{all\_relevant\_items}}$$",
    );
    let narrow = body(&html)
        .split("class=\"rv-math-w")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .map(|c| c.parse::<u32>().unwrap());
    assert!(narrow.is_some_and(|n| n < 48), "{narrow:?}");
}

#[test]
fn a_long_formula_in_text_breaks_the_same_way_and_a_short_one_does_not() {
    let (html, _) = render(
        r"The score $\mathit{average\_precision} = \mathit{relevant\_items} + \mathit{retrieved\_items}$ is low, and $x = 1$ is not.",
    );
    let page = body(&html);
    assert_eq!(page.matches("<math xmlns").count(), 4, "{page}");
    assert!(
        page.contains("<mo form=\"infix\">=</mo></math><math"),
        "{page}"
    );
    assert!(page.contains("<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"inline\"><mi>x</mi><mo>=</mo><mn>1</mn></math> is not."));
}

#[test]
fn a_long_vector_in_text_breaks_after_its_commas_and_a_short_list_does_not() {
    let (html, _) = render(
        r"Invented values: $\mathbf{v}_{j,d} = (1.011, 1.011, 1.011, 1.011, 0.116, 1.000, 1.000, 0.649, 0.462, 0.388, 1.000)$, and $f(x, y)$ stays whole.",
    );
    let page = body(&html);
    let pieces = page.matches("<math xmlns").count();
    assert!(
        pieces >= 4,
        "the vector is cut into pieces a line can wrap between: {page}"
    );
    assert!(
        page.contains("<mo form=\"infix\">,</mo></math><math"),
        "a piece ends after a comma: {page}"
    );
    let first_end = page.find("</math>").unwrap();
    assert!(
        page[..first_end].contains("<msub>")
            && !page[..first_end].contains("<mo form=\"infix\">,</mo></msub>"),
        "the subscript's comma is no break: {page}"
    );
    let last = page.rfind("<math xmlns").unwrap();
    assert!(
        page[last..].contains("<mi>x</mi>") && page[last..].contains("<mi>y</mi>"),
        "the short list is one piece: {page}"
    );
}

#[test]
fn what_cannot_be_set_is_a_warning_that_quotes_the_tex_and_never_a_wrong_picture() {
    // The delimiter is the one the formula can be written with: a stray `$` ends a `$$` span for
    // the Markdown reader before the converter sees it.
    for (tex, delimiter, reason) in [
        (
            r"\href{javascript:alert(1)}{x}",
            "$$",
            r"`\href` is not supported",
        ),
        (
            r"\begin{tikzpicture} x \end{tikzpicture}",
            "$$",
            "the `tikzpicture` environment is not supported",
        ),
        (r"a^1^2", "$$", "a double superscript"),
        (r"\left( x", "$$", "`\\left` has no matching `\\right`"),
        (
            r"\text{if $x$}",
            "$$",
            "math inside `\\text{…}` is not supported",
        ),
        (
            r"\color{red}{x}",
            "$$",
            "`red` is not a colour a formula can name",
        ),
        (
            r"\textcolor{#c0392b}{x}",
            "$$",
            r"`\textcolor` takes a colour by its meaning, not a value such as `#c0392b`",
        ),
    ] {
        let (html, diagnostics) = render(&format!("Before {delimiter}{tex}{delimiter} after."));
        let findings = math_findings(&diagnostics);
        assert_eq!(findings.len(), 1, "{tex}: {diagnostics:?}");
        let finding = findings[0];
        assert_eq!(finding.level, "warning", "{tex}");
        assert!(
            finding.message.contains(reason),
            "{tex}: {}",
            finding.message
        );
        assert!(
            finding.message.contains(&format!("The TeX is `{tex}`")),
            "{tex}: {}",
            finding.message
        );
        assert!(finding.line.is_some(), "{tex}");
        assert!(
            body(&html).contains("<code class=\"rv-math-error\">"),
            "{tex}"
        );
        assert!(!body(&html).contains("<math"), "{tex}: {}", body(&html));
    }
}

#[test]
fn a_formula_nested_too_deep_is_a_warning_and_never_a_stack_overflow() {
    // Each form nests through a different path of the converter: groups, arguments, brace-less
    // arguments (`\sqrt\sqrt…`), delimiters, environments, scripts and a font command. Before the
    // bound, the brace-less chains overflowed a 2 MB thread at about 150 levels and aborted the
    // process; the others were bounded only by the group depth.
    let depth = 1500;
    let nest = |open: &str, middle: &str, close: &str| {
        format!("{}{middle}{}", open.repeat(depth), close.repeat(depth))
    };
    for (name, tex) in [
        ("groups", nest("{", "x", "}")),
        ("fractions", nest(r"\frac{", "x", "}{y}")),
        ("roots", nest(r"\sqrt{", "x", "}")),
        ("scripts", nest("x^{", "x", "}")),
        ("delimiters", nest(r"\left(", "x", r"\right)")),
        (
            "environments",
            nest(r"\begin{matrix}", "x", r"\end{matrix}"),
        ),
        ("fonts", nest(r"\mathbf{", "x", "}")),
        ("braces", nest(r"\underbrace{", "x", "}_{y}")),
        ("a chain of roots", nest(r"\sqrt", "x", "")),
        ("a chain of fonts", nest(r"\mathbf", "x", "")),
        ("a chain of accents", nest(r"\hat", "x", "")),
        ("a chain of fractions", nest(r"\frac", "x", "")),
    ] {
        let (html, diagnostics) = render(&format!("Before $${tex}$$ after."));
        let findings = math_findings(&diagnostics);
        assert_eq!(findings.len(), 1, "{name}: {} findings", findings.len());
        assert_eq!(findings[0].level, "warning", "{name}");
        assert!(
            findings[0].message.contains("nests too deep"),
            "{name}: {}",
            findings[0].message
        );
        // The message quotes the start of the TeX and stays short however long the formula is.
        assert!(findings[0].message.contains("The TeX is `"), "{name}");
        assert!(findings[0].message.chars().count() < 400, "{name}");
        assert!(
            body(&html).contains("<code class=\"rv-math-error\">"),
            "{name}"
        );
        assert!(!body(&html).contains("<math"), "{name}");
    }

    // A formula nested as deep as one is written, twenty fractions inside each other, still sets.
    let (html, diagnostics) = render(&format!(
        "$${}x{}$$",
        r"\frac{".repeat(20),
        "}{y}".repeat(20)
    ));
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    assert!(body(&html).contains("<math"), "{}", body(&html));
}

#[test]
fn a_formula_inside_an_expand_is_set_like_one_on_the_page() {
    let (html, diagnostics) = render(
        "```expand\ntitle: How it works\nbody: |\n  $$\n  \\text{share} = \\underbrace{\\frac{a}{b}}_{\\text{the weight of the show, divided by the sum}}\n  $$\n```",
    );
    assert!(math_findings(&diagnostics).is_empty(), "{diagnostics:?}");
    let page = body(&html);
    assert!(
        page.contains("<mrow class=\"rv-math-label\"><mtext>the&nbsp;weight"),
        "{page}"
    );
    assert!(
        page.contains(
            "the&nbsp;weight&nbsp;of&nbsp;the&nbsp;show,&nbsp;divided&nbsp;by&nbsp;the&nbsp;sum"
        ),
        "{page}"
    );
}

#[test]
fn the_sanitizer_keeps_what_the_formulas_need_and_nothing_an_author_can_add() {
    // The attributes of generated MathML survive; a raw MathML or class an author writes does not.
    let (html, diagnostics) = render(
        "Raw <math onclick=\"x()\"><mo stretchy=\"true\" style=\"color:red\">(</mo></math> and $\\left( x \\right)$.",
    );
    let page = body(&html);
    assert!(
        !page.contains("onclick") && !page.contains("style=\"color:red\""),
        "{page}"
    );
    assert!(
        page.contains("fence=\"true\" stretchy=\"true\" symmetric=\"true\""),
        "{page}"
    );
    assert!(diagnostics.iter().any(|d| d.code == "security.html"));
}
