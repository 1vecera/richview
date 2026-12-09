//! What a report ends with: no reading-progress line, a small footer on every report, and a big
//! footer for a company that asks for one, written in a style file or in the frontmatter
//! (FEA-RP-06, STY-04, TYP-83).

use richview_core::document::{Output, RenderOptions, RenderedReport, ReportFolder};

fn render_with(source: &str, styles: &[&str], output: Output) -> RenderedReport {
    let options = RenderOptions {
        styles: styles.iter().map(|style| (*style).to_owned()).collect(),
        output,
        report_folder: Some(ReportFolder {
            root: "footer-fixture".into(),
            source: "report.rmd".into(),
            files: std::iter::once("report.rmd".into()).collect(),
        }),
        ..Default::default()
    };
    richview_core::document::render(source, &options).unwrap()
}

fn render(source: &str, styles: &[&str]) -> RenderedReport {
    render_with(source, styles, Output::Report)
}

/// Four sections, so the report has contents as well.
const LONG: &str = "---\ntitle: Harbour\n---\n\n## One\n\nText.\n\n## Two\n\nText.\n\n## Three\n\nText.\n\n## Four\n\nText.\n";

const HOUSE: &str = "company:\n  name: Northwind Traders\nfooter:\n  name: Northwind Traders\n  link: https://northwind.example/\n  address:\n    - 12 Harbour Road\n    - Bristol BS1 4XX\n  contact:\n    - text: hello@northwind.example\n      link: mailto:hello@northwind.example\n    - text: +44 117 000 0000\n      link: tel:+441170000000\n  sections:\n    - heading: Support\n      links:\n        - text: Help centre\n          link: https://northwind.example/help\n        - text: Contact us\n          link: https://northwind.example/contact\n    - heading: Legal\n      links:\n        - text: Terms\n          link: https://northwind.example/terms\n  legal: Northwind Traders Ltd, registered in England, no. 0000000.\n";

fn footers(html: &str) -> Vec<&str> {
    html.match_indices("<footer ")
        .map(|(at, _)| {
            &html[at..html[at..]
                .find("</footer>")
                .map_or(html.len(), |end| at + end)]
        })
        .collect()
}

#[test]
fn no_report_shows_the_progress_line() {
    for source in [LONG, "# Short\n\nText.\n"] {
        for output in [Output::Report, Output::Pdf] {
            let html = render_with(source, &[], output).html;
            assert!(!html.contains("rv-progress"), "no progress markup or rule");
        }
    }
}

#[test]
fn the_progress_key_is_retired_with_a_fix_that_names_the_footer() {
    let report = render("---\ntitle: T\nprogress: false\n---\n\nBody.\n", &[]);
    let found = report
        .diagnostics
        .iter()
        .find(|d| d.path == "frontmatter.progress")
        .expect("a retired key is never silent");
    assert_eq!(found.code, "frontmatter.renamed");
    assert_eq!(found.level, "error");
    assert!(
        found.fix.as_deref().unwrap().contains("footer"),
        "{found:?}"
    );
    assert!(!report.html.contains("rv-progress"));
}

#[test]
fn every_report_ends_with_a_small_footer_inside_the_page() {
    for source in [LONG, "# Short\n\nText.\n"] {
        let html = render(source, &[]).html;
        let all = footers(&html);
        assert_eq!(all.len(), 1, "one footer: {all:?}");
        assert_eq!(
            all[0],
            "<footer class=\"rv-footer rv-footer--small\"><div class=\"rv-footer__line\"><p class=\"rv-footer__mark\"><a href=\"https://richview.ai\">Made with RichView</a></p></div>"
        );
        // It is the last thing in the article, so it scrolls with the page.
        assert!(
            html.contains("</main><footer class=\"rv-footer rv-footer--small\">"),
            "after the body"
        );
        assert!(html.contains("</footer></article>"));
        assert!(!html.contains("<footer class=\"rv-footer rv-footer--big"));
    }
    // Nothing in the footer's rules is pinned to the window.
    for line in include_str!("../assets/report.css")
        .lines()
        .filter(|line| line.starts_with(".rv-footer"))
    {
        assert!(
            !line.contains("position: fixed") && !line.contains("position: sticky"),
            "{line}"
        );
    }
}

#[test]
fn colophon_hide_removes_the_mark_and_a_name_keeps_the_line() {
    let hidden = render("# T\n\nBody.\n", &["colophon: hide"]).html;
    assert!(
        !hidden.contains("<footer"),
        "no mark and no name: no footer"
    );
    assert!(!hidden.contains("Made with RichView"));
    let named = render(
        "# T\n\nBody.\n",
        &["colophon: hide\nfooter:\n  name: Northwind\n  link: https://northwind.example/\n"],
    )
    .html;
    assert_eq!(
        footers(&named),
        [
            "<footer class=\"rv-footer rv-footer--small\"><div class=\"rv-footer__line\"><p class=\"rv-footer__owner\"><a href=\"https://northwind.example/\" rel=\"noopener noreferrer\">Northwind</a></p></div>"
        ]
    );
}

#[test]
fn the_small_footer_can_show_the_authors_name_and_link() {
    let html = render(
        "---\ntitle: T\nfooter:\n  name: Daniel & Co\n  link: https://example.org/about\n---\n\nBody.\n",
        &[],
    )
    .html;
    let all = footers(&html);
    assert_eq!(all.len(), 1);
    assert!(all[0].contains(
        "<p class=\"rv-footer__owner\"><a href=\"https://example.org/about\" rel=\"noopener noreferrer\">Daniel &amp; Co</a></p>"
    ));
    assert!(all[0].contains("Made with RichView"));
    assert!(!html.contains("<footer class=\"rv-footer rv-footer--big"));
}

#[test]
fn a_house_style_asks_for_the_big_footer_with_every_field() {
    let report = render(LONG, &["sleek", HOUSE]);
    assert!(
        report.diagnostics.iter().all(|d| d.level != "error"),
        "{:?}",
        report.diagnostics
    );
    let html = &report.html;
    // After the article, so its band reaches both edges, and it is the only footer.
    assert_eq!(footers(html).len(), 1);
    let band = html
        .find("<footer class=\"rv-footer rv-footer--big\">")
        .unwrap();
    assert!(
        html.find("</article>").unwrap() < band,
        "{}",
        &html[band - 40..band]
    );
    let band = &html[band..];
    for part in [
        "<p class=\"rv-footer__name\"><a href=\"https://northwind.example/\" rel=\"noopener noreferrer\">Northwind Traders</a></p>",
        "<address class=\"rv-footer__address\"><span>12 Harbour Road</span><span>Bristol BS1 4XX</span></address>",
        "<ul class=\"rv-footer__contact\"><li><a href=\"mailto:hello@northwind.example\">hello@northwind.example</a></li><li><a href=\"tel:+441170000000\">+44 117 000 0000</a></li></ul>",
        "<nav class=\"rv-footer__section\" aria-labelledby=\"rv-footer-s1\"><p class=\"rv-footer__heading\" id=\"rv-footer-s1\">Support</p><ul><li><a href=\"https://northwind.example/help\" rel=\"noopener noreferrer\">Help centre</a></li><li><a href=\"https://northwind.example/contact\" rel=\"noopener noreferrer\">Contact us</a></li></ul></nav>",
        "<nav class=\"rv-footer__section\" aria-labelledby=\"rv-footer-s2\"><p class=\"rv-footer__heading\" id=\"rv-footer-s2\">Legal</p>",
        "<p class=\"rv-footer__legal\">Northwind Traders Ltd, registered in England, no. 0000000.</p>",
        // The small line stands under the columns.
        "<p class=\"rv-footer__mark\"><a href=\"https://richview.ai\">Made with RichView</a></p>",
    ] {
        assert!(band.contains(part), "{part}\n{band}");
    }
    assert!(
        band.find("rv-footer__section").unwrap() < band.find("rv-footer__mark").unwrap(),
        "the small line is last"
    );
    // The footer adds no heading to the report's outline or its contents.
    assert!(!band.contains("<h2") && !band.contains("<h1"));
    // A report without contents has the same band.
    let short = render("# T\n\nBody.\n", &["sleek", HOUSE]).html;
    assert!(short.contains("<footer class=\"rv-footer rv-footer--big\">"));
}

#[test]
fn a_report_overrides_the_house_footer_field_by_field() {
    let source = "---\ntitle: T\nfooter:\n  address:\n    - 1 Quay Street\n  legal: Another line.\n---\n\nBody.\n";
    let html = render(source, &["air", HOUSE]).html;
    assert!(html.contains("<span>1 Quay Street</span>"));
    assert!(
        !html.contains("12 Harbour Road"),
        "the report's address replaces the style's"
    );
    assert!(html.contains("<p class=\"rv-footer__legal\">Another line.</p>"));
    // What the report does not write stays the house's.
    assert!(html.contains("Help centre") && html.contains("Northwind Traders</a>"));
    // `small` brings the big footer down to its small line.
    let small = render(
        "---\ntitle: T\nfooter: small\n---\n\nBody.\n",
        &["air", HOUSE],
    )
    .html;
    let all = footers(&small);
    assert_eq!(all.len(), 1);
    assert!(
        all[0].starts_with("<footer class=\"rv-footer rv-footer--small\">"),
        "{all:?}"
    );
    assert!(all[0].contains("Northwind Traders</a>") && !small.contains("Help centre"));
}

#[test]
fn an_unsafe_link_is_refused_where_the_author_wrote_it_and_its_text_stays() {
    let styles = "footer:\n  name: Northwind\n  link: 'javascript:alert(1)'\n  contact:\n    - text: Mail us\n      link: 'data:text/html,<script>alert(1)</script>'\n    - text: Safe\n      link: https://northwind.example/\n  sections:\n    - heading: Help\n      links:\n        - text: Docs\n          link: '//evil.example/x'\n";
    let report = render(
        "---\ntitle: T\nfooter:\n  legal: Held.\n  link: 'vbscript:x'\n---\n\nBody.\n",
        &[styles],
    );
    let blocked: Vec<(&str, &str)> = report
        .diagnostics
        .iter()
        .filter(|d| d.code == "security.link")
        .map(|d| (d.level.as_str(), d.path.as_str()))
        .collect();
    for path in [
        "styles[0].footer.link",
        "styles[0].footer.sections[0].links[0].link",
        "frontmatter.footer.link",
    ] {
        assert!(blocked.contains(&("warning", path)), "{path}: {blocked:?}");
    }
    let html = &report.html;
    for refused in [
        "javascript:",
        "data:text/html",
        "//evil.example",
        "vbscript:",
    ] {
        assert!(!html.contains(&format!("href=\"{refused}")), "{refused}");
    }
    // The words stay, unlinked, and the safe link stays linked.
    assert!(html.contains("<li>Docs</li>") && html.contains("<li>Mail us</li>"));
    assert!(html.contains(
        "<li><a href=\"https://northwind.example/\" rel=\"noopener noreferrer\">Safe</a></li>"
    ));
    assert!(html.contains("<p class=\"rv-footer__name\">Northwind</p>"));
}

#[test]
fn the_footer_vocabulary_is_closed_and_its_text_is_plain() {
    let report = render(
        "---\ntitle: T\nfooter:\n  nme: Typo\n  address: '<b>12 Road</b>'\n  raw: '<script>x</script>'\n---\n\nBody.\n",
        &[],
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.code == "style.unknown-key"
                && d.path == "frontmatter.footer.nme"
                && d.message.contains("did you mean 'name'"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.code == "style.unknown-key" && d.path == "frontmatter.footer.raw")
    );
    // Markup in a line is text: it is escaped, never read.
    assert!(
        report
            .html
            .contains("<span>&lt;b&gt;12 Road&lt;/b&gt;</span>")
    );
    assert!(!report.html.contains("<script>x"));
}

#[test]
fn paper_carries_the_footer_under_the_last_block_without_a_screen_band() {
    let report = render_with(LONG, &["air", HOUSE], Output::Pdf);
    let html = &report.html;
    assert_eq!(footers(html).len(), 1);
    assert!(html.contains("<footer class=\"rv-footer rv-footer--big"));
    // The band is a screen look: on paper it has no fill and stays whole on a page.
    assert!(html.contains(
        ".rv-footer--big { padding: 1rem 0 0; background-color: transparent; break-inside: avoid; }"
    ));
}

#[test]
fn the_big_footer_uses_only_tokens_that_exist_outside_the_article() {
    // The band stands after the article, where its rhythm and measure variables are not set: a
    // rule that reads one is invalid there and drops its value (the padding became zero).
    for line in include_str!("../assets/report.css")
        .lines()
        .filter(|line| line.starts_with(".rv-footer--big") || line.starts_with(".rv-footer__"))
    {
        for scoped in ["--rv-line", "--rv-measure-w", "--rv-block-gap"] {
            assert!(!line.contains(scoped), "{scoped} in {line}");
        }
    }
}

/// A 2 x 2 PNG: a square mark, as a company supplies one.
const MARK: &str = "iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEUlEQVR4nGMQERH5D8IMMAYAJtwE7SIJj3sAAAAASUVORK5CYII=";

fn render_with_marks(source: &str, styles: &[&str], marks: &[&str]) -> RenderedReport {
    let options = RenderOptions {
        styles: styles.iter().map(|style| (*style).to_owned()).collect(),
        report_folder: Some(ReportFolder {
            root: "footer-fixture".into(),
            source: "report.rmd".into(),
            files: std::iter::once("report.rmd".into()).collect(),
        }),
        data: marks
            .iter()
            .map(|name| {
                (
                    (*name).to_owned(),
                    format!("data:application/octet-stream;base64,{MARK}"),
                )
            })
            .collect(),
        ..Default::default()
    };
    richview_core::document::render(source, &options).unwrap()
}

#[test]
fn the_big_footer_shows_the_company_logo_where_the_name_would_stand() {
    let house = HOUSE.replace("company:\n", "company:\n  logo: logo.png\n");
    let report = render_with_marks(LONG, &["air", &house], &["logo.png"]);
    let band = footers(&report.html)
        .into_iter()
        .find(|footer| footer.contains("rv-footer--big"))
        .unwrap();
    // The logo stands in the name's place, linked as the name was; the name is its alt text.
    assert!(band.contains(
        "<p class=\"rv-footer__name rv-footer__name--logo\"><a href=\"https://northwind.example/\""
    ));
    assert!(band.contains("<span class=\"rv-footer__logo\"><img class=\"rv-footer__logo-light\""));
    assert!(band.contains("alt=\"Northwind Traders\""));
    assert!(!band.contains(">Northwind Traders</p>"));
    // It is sized like a footer's mark, smaller than the header's.
    assert!(
        report
            .html
            .contains(".rv-footer__logo .rv-footer__logo-light{width:2.000rem;height:2.000rem}")
    );
    assert!(
        report
            .html
            .contains(".rv-report__logo .rv-report__logo-light{width:2.500rem;height:2.500rem}")
    );
    assert!(
        report
            .diagnostics
            .iter()
            .all(|d| !d.code.starts_with("style.logo")),
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn without_a_logo_the_big_footer_keeps_the_name_and_a_small_footer_never_shows_one() {
    let plain = render(LONG, &["air", HOUSE]);
    let band = footers(&plain.html)
        .into_iter()
        .find(|footer| footer.contains("rv-footer--big"))
        .unwrap();
    assert!(band.contains("<p class=\"rv-footer__name\">"));
    assert!(!band.contains("rv-footer__logo"));
    assert!(!plain.html.contains(".rv-footer__logo-light{"));
    // A company logo with no big footer stays in the header alone.
    let small = render_with_marks(
        LONG,
        &[
            "air",
            "company:\n  name: Northwind Traders\n  logo: logo.png\n",
        ],
        &["logo.png"],
    );
    assert!(small.html.contains("class=\"rv-report__logo"));
    assert!(!small.html.contains("class=\"rv-footer__logo"));
    assert!(!small.html.contains(".rv-footer__logo-light{"));
}

#[test]
fn the_footer_logo_follows_the_scheme_like_the_header_logo() {
    // A dark style shows the dark logo; a light-only logo stands on a plate, on screen only.
    let both = HOUSE.replace(
        "company:\n",
        "company:\n  logo: logo.png\n  logo-dark: dark.png\n",
    );
    let dark = render_with_marks(LONG, &["sleek", &both], &["logo.png", "dark.png"]);
    assert!(dark.html.contains(
        "<span class=\"rv-footer__logo rv-footer__logo--dark rv-footer__logo--has-dark\">"
    ));
    assert!(dark.html.contains("class=\"rv-footer__logo-dark\""));
    let light_only = HOUSE.replace("company:\n", "company:\n  logo: logo.png\n");
    let plated = render_with_marks(LONG, &["sleek", &light_only], &["logo.png"]);
    assert!(
        plated.html.contains(
            "<span class=\"rv-footer__logo rv-footer__logo--dark rv-footer__logo--plate\">"
        )
    );
    assert!(
        plated
            .html
            .contains("@media screen{.rv-footer__logo--plate{background:oklch(1 0 0)}}")
    );
}

/// The rules inside the report stylesheet's phone block that holds the big footer's columns.
fn phone_rules() -> &'static str {
    include_str!("../assets/report.css")
        .split("@media (max-width: 640px) {")
        .skip(1)
        .find(|chunk| chunk.contains(".rv-footer__cols"))
        .map(|chunk| chunk.split("\n}\n").next().unwrap())
        .expect("a phone block for the big footer")
}

#[test]
fn the_band_and_the_pinned_header_share_one_container() {
    // The company's name stands at one left edge in the header and in the footer at every width:
    // both read the same chrome width and gutter, and the footer does not override them on a phone.
    let css = include_str!("../assets/report.css");
    let rule = |selector: &str| {
        css.lines()
            .find(|line| line.starts_with(selector))
            .unwrap_or_else(|| panic!("no rule {selector}"))
    };
    for selector in [".rv-report__bar-in {", ".rv-footer__in {"] {
        let line = rule(selector);
        assert!(line.contains("max-width: var(--rv-chrome-w)"), "{line}");
        assert!(line.contains("var(--rv-chrome-gutter)"), "{line}");
    }
    assert!(rule(":root { --rv-chrome-w").contains("1280px"));
    assert!(!phone_rules().contains(".rv-footer__in"));
    assert!(!css.contains("rv-footer--wide"));
}

#[test]
fn on_a_phone_the_big_footers_last_line_has_one_left_edge() {
    let phone = phone_rules();
    assert!(phone.contains(
        ".rv-footer--big .rv-footer__line { flex-direction: column; align-items: flex-start; gap: .75rem; }"
    ));
    assert!(phone.contains(".rv-footer--big .rv-footer__mark { margin-inline-start: 0; }"));
}
