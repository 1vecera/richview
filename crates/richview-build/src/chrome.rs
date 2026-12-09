//! The one header and footer of every site page (FEA-SF-28, STY-46). Pages carry the markers
//! `<!-- rv-site-header -->` and `<!-- rv-site-footer -->`; staging replaces them, so no page
//! keeps its own navigation. A link here must point at a route the site serves (FEA-SF-62).

/// The RichView lockup, the mark and the outlined wordmark as one drawing: the file Daniel approved
/// (`assets/brand/richview-lockup.svg`, its paths unchanged) with the two fills as classes, so the
/// header sets the mark in the style's blue and the word in the page's ink. No font draws the word.
const LOCKUP: &str = r##"<svg viewBox="0 0 295 46" preserveAspectRatio="xMinYMid slice" aria-hidden="true" focusable="false"><g class="lm" fill="#1A6DAC"><path d="M43.5416 21.1782H0V12.4241H43.5416C44.79 12.4241 45.8012 13.4343 45.8012 14.6812V18.9211C45.8012 20.168 44.79 21.1782 43.5416 21.1782Z"/><path d="M37.757 8.78047H0V0.0264587H37.757C39.0053 0.0264587 40.0166 1.0366 40.0166 2.28353V6.52341C40.0166 7.77033 39.0053 8.78047 37.757 8.78047Z"/><path d="M37.757 33.5759H0V24.8218H37.757C39.0053 24.8218 40.0166 25.832 40.0166 27.0789V31.3188C40.0166 32.5657 39.0053 33.5759 37.757 33.5759Z"/><path d="M15.8804 45.9735H0V37.2195H15.8804C17.1288 37.2195 18.1401 38.2297 18.1401 39.4766V43.7165C18.1401 44.9634 17.1288 45.9735 15.8804 45.9735Z"/><path d="M41.4201 45.9735H41.4577C39.0377 45.9735 37.0748 44.0146 37.0748 41.5957C37.0748 39.1785 39.0377 37.2178 41.4577 37.2178H41.4201C43.8401 37.2178 45.803 39.1768 45.803 41.5957C45.8012 44.0129 43.8401 45.9735 41.4201 45.9735Z"/></g><g class="lw" fill="currentColor"><path d="M82.327 35.39L76.1023 26.4265C75.4731 26.4929 74.8438 26.5253 74.1497 26.5253H69.1154V35.3883H66.3664V11.3135H74.148C80.4715 11.3135 84.2131 14.3559 84.2131 18.9211C84.2131 22.2275 82.2604 24.7741 78.7832 25.866L85.5382 35.39H82.327ZM74.1804 24.0791C78.9145 24.0791 81.4657 22.1287 81.4657 18.9194C81.4657 15.7101 78.9162 13.7596 74.1804 13.7596H69.1154V24.0774H74.1804V24.0791Z"/><path d="M100.576 35.39H97.8271V11.3135H100.576V35.39Z"/><path d="M125.974 10.8502C130.311 10.8502 133.887 12.8347 136.039 16.0423L133.722 17.4306C131.999 14.8839 129.284 13.3951 125.974 13.3951C120.444 13.2963 116.504 17.8275 116.571 23.3501C116.504 28.8726 120.445 33.4038 125.974 33.305C129.284 33.305 131.999 31.8162 133.722 29.2695L136.039 30.6578C133.887 33.8331 130.245 35.85 125.974 35.85C119.054 35.9828 113.69 30.3274 113.789 23.3484C113.69 16.3404 119.054 10.7514 125.974 10.8502Z"/><path d="M152.104 22.0623H166.671V11.3135H169.453V35.39H166.671V24.5425H152.104V35.39H149.355V11.3135H152.104V22.0623Z"/><path d="M192.704 31.7838L200.617 11.3118H203.598L194.061 35.3883H191.248L181.711 11.3118H184.757L192.704 31.7838Z"/><path d="M218.602 35.39H215.853V11.3135H218.602V35.39Z"/><path d="M249.462 13.7596H235.821V22.0605H248.103V24.5408H235.821V32.9081H249.793V35.3883H233.074V11.3135H249.464V13.7596H249.462Z"/><path d="M270.394 31.4874L276.354 11.4464H279.267L285.226 31.4874L291.616 11.3135H294.563L286.65 35.39H283.834L277.775 15.8106L271.716 35.39H268.868L260.955 11.3135H263.968L270.394 31.4874Z"/></g></svg>"##;

/// The footer links, in order. The playground joins at launch (FEA-SF-33).
pub const LINKS: [(&str, &str); 3] = [
    ("/showcase/openai-vs-anthropic/", "Flagship report"),
    ("/docs/charts", "Chart gallery"),
    ("/docs/", "Docs"),
];
/// The header links, in order (Daniel, 9 Nov): the docs and the gallery, then the repository as an icon.
/// Docs opens the docs home, which says what RichView is and sends the reader on; Gallery opens the
/// reports on that page.
pub const HEADER_LINKS: [(&str, &str); 2] = [("/docs/", "Docs"), ("/docs/#reports", "Gallery")];
/// The repository the header's icon link opens.
const REPOSITORY: &str = "https://github.com/1vecera/richview";
/// The hosted app's sign-in, the header's last and quietest link (Daniel, 15 Nov).
const APP_SIGN_IN: &str = "https://app.richview.ai/";
/// The GitHub mark (Octicons), drawn in the link's own colour.
const GITHUB_MARK: &str = r##"<svg viewBox="0 0 16 16" aria-hidden="true" focusable="false"><path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0 0 16 8c0-4.42-3.58-8-8-8z"/></svg>"##;

fn links() -> String {
    LINKS
        .iter()
        .map(|(href, label)| format!("<a href=\"{href}\">{label}</a>"))
        .collect()
}

/// The header's links: the docs and the gallery, the repository as a small muted icon, and the
/// hosted app's sign-in set apart at the end.
fn header_links() -> String {
    let words: String = HEADER_LINKS
        .iter()
        .map(|(href, label)| format!("<a href=\"{href}\">{label}</a>"))
        .collect();
    format!(
        "{words}<a class=\"nav__github\" href=\"{REPOSITORY}\" aria-label=\"RichView on GitHub\">{GITHUB_MARK}</a><a class=\"nav__signin\" href=\"{APP_SIGN_IN}\">Sign in</a>"
    )
}

/// The site header: the mark and the links.
pub fn header() -> String {
    header_with("")
}

/// The site header with `slot` between the mark and the links, laid out by the header's own row.
/// The flagship page puts its phone style menu there (Daniel, 17 Nov 2026: "top area is all single
/// line with a dropdown to change styles"); every other page's header has no slot.
pub fn header_with(slot: &str) -> String {
    format!(
        "<header class=\"nav\"><a class=\"nav__brand\" href=\"/\" aria-label=\"RichView home\">{LOCKUP}</a>{slot}<nav class=\"nav__links\" aria-label=\"Main navigation\">{}</nav></header>",
        header_links()
    )
}

pub fn footer() -> String {
    format!(
        "<footer class=\"foot\"><span>RichView · Daniel Vecera</span><div>{}<a href=\"/about\">About</a><a href=\"/impressum\">Impressum</a><a href=\"/privacy\">Privacy</a><a href=\"/terms\">Terms</a><a href=\"/licenses\">Font licences</a><a href=\"/third-party-notices.txt\">Third-party notices</a></div></footer>",
        links()
    )
}

/// Replace the chrome markers of a page.
pub fn apply(html: &str) -> String {
    apply_with(html, "")
}

/// Replace the chrome markers of a page whose header carries `slot` (see [`header_with`]).
pub fn apply_with(html: &str, slot: &str) -> String {
    let page = html
        .replace("<!-- rv-site-header -->", &header_with(slot))
        .replace("<!-- rv-site-footer -->", &footer());
    share_metadata(&page)
}

/// Every site page carries a link preview (FEA-SF-55): pages that declare their own `og:image`
/// keep it, the rest take the home image with the page's own title and description.
pub fn share_metadata(page: &str) -> String {
    if page.contains("property=\"og:image\"") || !page.contains("</head>") {
        return page.to_owned();
    }
    let between = |open: &str, close: &str| {
        let start = page.find(open)? + open.len();
        let end = page[start..].find(close)? + start;
        Some(page[start..end].trim().to_owned())
    };
    let title = between("<title>", "</title>").unwrap_or_else(|| "RichView".into());
    let description = between("name=\"description\" content=\"", "\"").unwrap_or_default();
    // A page that already declares a tag, as the report shell does for its title and type, keeps it.
    let mut tags = String::new();
    let mut add = |property: &str, tag: String| {
        if !page.contains(&format!("property=\"{property}\"")) {
            tags.push_str(&tag);
        }
    };
    add(
        "og:type",
        "<meta property=\"og:type\" content=\"website\" />\n\t\t".into(),
    );
    add(
        "og:site_name",
        "<meta property=\"og:site_name\" content=\"RichView\" />\n\t\t".into(),
    );
    add(
        "og:title",
        format!("<meta property=\"og:title\" content=\"{title}\" />\n\t\t"),
    );
    if !description.is_empty() {
        add(
            "og:description",
            format!("<meta property=\"og:description\" content=\"{description}\" />\n\t\t"),
        );
    }
    tags.push_str("<meta property=\"og:image\" content=\"https://richview.ai/share/home.png\" />\n\t\t<meta property=\"og:image:width\" content=\"1200\" />\n\t\t<meta property=\"og:image:height\" content=\"630\" />\n\t\t<meta name=\"twitter:card\" content=\"summary_large_image\" />\n\t");
    page.replacen("</head>", &format!("{tags}</head>"), 1)
}

/// A themes-card tile in a builtin's own tokens, resolved by core: paper, ink, rule, accent, the
/// display face and the small radius (STY-58). No colour or face is written down here.
fn tile_style(name: &str) -> String {
    let style = richview_core::resolve_styles(&[name.to_owned()], &mut Vec::new());
    let token = |key: &str| {
        style
            .custom_properties
            .get(&format!("--rv-{key}"))
            .map(|value| value.replace(['"', ';', '<', '>'], ""))
            .unwrap_or_default()
    };
    format!(
        "--tile-bg:{};--tile-ink:{};--tile-rule:{};--tile-accent:{};--tile-font:{};--tile-radius:{}",
        token("bg"),
        token("ink"),
        token("rule"),
        token("accent"),
        token("font-display"),
        token("radius-s"),
    )
}

/// The styles the site names: core's builtins, in core's order. Core owns the list (DEL-18), so
/// a style added or renamed there reaches every page at the next build.
pub fn site_styles() -> Vec<&'static str> {
    richview_core::builtin_style_names().to_vec()
}

/// A style's display name: "Sleek", "Air", "Hand-drawn".
pub fn style_label(name: &str) -> String {
    let mut label = String::new();
    for (i, word) in name.split('-').enumerate() {
        let mut chars = word.chars();
        let Some(first) = chars.next() else { continue };
        if i == 0 {
            label.extend(first.to_uppercase());
        } else if name == "hand-drawn" {
            label.push('-');
            label.push(first);
        } else {
            label.push(' ');
            label.extend(first.to_uppercase());
        }
        label.push_str(chars.as_str());
    }
    label
}

/// "Sleek, Air, Scientific, Brutalist and Hand-drawn".
fn style_list(styles: &[&str]) -> String {
    let labels: Vec<String> = styles.iter().map(|s| style_label(s)).collect();
    match labels.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => labels.join(""),
    }
}

/// The first report of the size proof: the HTML a coding agent wrote and the Rich Markdown source of
/// the same analysis. The home page's proof pair shows the first lines of each.
const PROOF_HTML: &str = include_str!("../../../examples/size-proof/01-trends/agent-report.html");
const PROOF_RMD: &str = include_str!("../../../examples/size-proof/01-trends/report.rmd");
/// How many lines of each file the page carries; the card shows as many as fit.
const PROOF_LINES: usize = 26;

/// The words the home page's prompt boxes hold, and what the box says above them (Daniel, 9 Nov).
const PROMPT_LABEL: &str = "Let your agent make your first report.";
pub(crate) const AGENT_PROMPT: &str = "Install RichView from https://github.com/1vecera/richview/releases/latest and run richview learn. Then make me a beautiful report from my data, or from the starter example if I have none. Check it, fix anything it flags, and show me the result. Keep everything on my machine.";
pub(crate) const AGENT_PROMPT_INSTALL_OFF: &str = "If RichView is installed, run richview learn. Then make me a beautiful report from my data, or from the starter example if I have none. Check it, fix anything it flags, and show me the result. Keep everything on my machine.";

pub(crate) fn agent_prompt(install_enabled: bool) -> &'static str {
    if install_enabled {
        AGENT_PROMPT
    } else {
        AGENT_PROMPT_INSTALL_OFF
    }
}

/// The options of the home page's demo picker as the page first paints them: every chart type the core
/// draws, `line` (the example's own) selected. The engine replaces the list with the types that fit the
/// example when it starts; the picker's width does not depend on the list, so nothing moves then.
pub(crate) fn chart_type_options() -> String {
    let mut out = String::from("<option value=\"line\" selected>line</option>");
    for kind in richview_core::CHART_TYPES
        .iter()
        .filter(|kind| **kind != "line")
    {
        out.push_str(&format!("<option value=\"{kind}\">{kind}</option>"));
    }
    out
}

/// The prompt as the home page's boxes set it: the same words, with a place to break after each slash
/// of the install address, so that an address too long for the line moves to the next at a slash and a
/// word is never split ("releases/l" and "atest"). The `//` after `https:` takes none. A break holds no
/// text, so selecting the words or pressing Copy gives the prompt unchanged.
pub(crate) fn prompt_markup(install_enabled: bool) -> String {
    let words = agent_prompt(install_enabled);
    let mut out = String::with_capacity(words.len() + 24);
    let mut before = ' ';
    let mut chars = words.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if c == '/' && before != '/' && chars.peek().is_some_and(|next| next.is_alphanumeric()) {
            out.push_str("<wbr>");
        }
        before = c;
    }
    out
}

/// The prompt box of the home page, used in its first screen and again at its close: the words to
/// paste into a coding agent, and a Copy button the site runtime answers (a press that starts the
/// runtime is answered when it has started). Without scripts the words stay selectable text.
fn prompt_box() -> String {
    format!(
        "<div class=\"prompt\" data-prompt><p class=\"prompt__label\">{PROMPT_LABEL}</p><div class=\"prompt__box\"><pre class=\"prompt__text\" tabindex=\"0\"><code>{AGENT_PROMPT}</code></pre><button class=\"prompt__copy\" type=\"button\" data-copy>Copy</button></div><p class=\"prompt__status\" role=\"status\" aria-live=\"polite\"></p></div>"
    )
}

/// The example company's style file, shown in the brand section beside the report it makes.
const BRAND_STYLE: &str = include_str!("../../../assets/landing/brand/company.rstyle.yaml");
/// The example report's data: the best elements' chart specimen draws it.
const ANCHOR_DATA: &str =
    include_str!("../../../assets/landing/anchor/data/life-expectancy-by-region.csv");

/// Text escaped for an HTML element.
fn escape_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// One drawing of the best elements' chart specimen: its box, the plot's edges inside it and the
/// room its text takes. The page scales a drawing to its column, so each is drawn for the columns
/// it is shown in and its text stays a size a reader can read.
struct Specimen {
    class: &'static str,
    /// The drawing's width and height.
    size: (f64, f64),
    /// The plot's left, right, top and bottom edges.
    plot: (f64, f64, f64, f64),
    /// How far under the plot the years' baseline sits.
    years: f64,
    /// The least distance between two line names, one line of their text.
    pitch: f64,
}

/// The drawing for a column of about 640 px: the card on a desktop and a tablet.
const SPECIMEN_WIDE: Specimen = Specimen {
    class: "spec-chart--wide",
    size: (640.0, 280.0),
    plot: (30.0, 540.0, 8.0, 250.0),
    years: 22.0,
    pitch: 15.0,
};

/// The drawing for a phone's column of about 300 px, taller for its width, so the lines keep
/// their slopes and the names their room beside them.
const SPECIMEN_PHONE: Specimen = Specimen {
    class: "spec-chart--phone",
    size: (300.0, 232.0),
    plot: (24.0, 230.0, 8.0, 204.0),
    years: 20.0,
    pitch: 16.0,
};

/// The best elements' chart specimen: the example's regions, 1950 to 2019, as one small SVG line
/// chart with a label at each line's end and the famine's dip marked. The site draws it from the CSV
/// the example report reads, so it shows the report's own data; its accessible name says what the
/// lines show, from the same rows. It is drawn twice, for a wide column and for a phone's, and the
/// page shows the one that fits, until the live chart from the same rows takes its place.
fn elements_chart() -> String {
    let series = example_series();
    elements_chart_drawings(&series) + &elements_chart_live(&series)
}

/// The two drawings of the chart specimen, for a wide column and for a phone's.
fn elements_chart_drawings(series: &[(&str, Vec<(f64, f64)>)]) -> String {
    [SPECIMEN_WIDE, SPECIMEN_PHONE]
        .iter()
        .map(|drawing| elements_chart_drawing(series, drawing))
        .collect()
}

/// The example's rows as one series of (year, years of life) points per region, in the CSV's order.
fn example_series() -> Vec<(&'static str, Vec<(f64, f64)>)> {
    let mut series: Vec<(&str, Vec<(f64, f64)>)> = Vec::new();
    for row in ANCHOR_DATA.lines().skip(1) {
        let mut fields = row.split(',').map(str::trim);
        let (Some(year), Some(region), Some(life)) = (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let (Ok(year), Ok(life)) = (year.parse::<f64>(), life.parse::<f64>()) else {
            continue;
        };
        match series.iter_mut().find(|(name, _)| *name == region) {
            Some((_, points)) => points.push((year, life)),
            None => series.push((region, vec![(year, life)])),
        }
    }
    series
}

/// The width to height ratio of the live chart: the wide drawing's, so the chart takes the
/// drawing's place without moving the card.
const LIVE_RATIO: &str = "16:7";

/// The Charts card's live chart: the example's line chart as RichView Charts draws it, with the
/// product's own readout when a reader points at it or touches it, and no action buttons. The page
/// carries the chart's spec and rows as JSON; the landing bootstrap mounts the public chart package
/// on them as the reader nears the card and shows the chart over the drawings once it has drawn,
/// so a reader without scripts or WebGL 2 keeps the drawing. The spec is the example report's
/// chart without its title, which the card's heading takes, on the page's paper.
fn elements_chart_live(series: &[(&str, Vec<(f64, f64)>)]) -> String {
    let rows: Vec<serde_json::Value> = series
        .iter()
        .flat_map(|(region, points)| {
            points.iter().map(move |(year, life)| {
                serde_json::json!({ "year": year, "region": region, "life": life })
            })
        })
        .collect();
    // The sharp dip the example report annotates, at the lowest point of the data.
    let dip = series
        .iter()
        .flat_map(|(_, points)| points.iter())
        .copied()
        .min_by(|a, b| a.1.total_cmp(&b.1));
    let annotations: Vec<serde_json::Value> = dip
        .map(|(year, life)| {
            serde_json::json!({ "kind": "point", "at": { "x": year, "y": life }, "text": "Famine in China, 1959–61" })
        })
        .into_iter()
        .collect();
    let chart = serde_json::json!({
        "spec": {
            "v": 1,
            "type": "line",
            "encoding": { "x": "year", "y": "life", "color": "region" },
            "axes": { "x": { "format": "year" }, "y": { "label": "Years", "min": 40 } },
            "style": { "ratio": LIVE_RATIO },
            "annotations": annotations,
            "theme": { "preset": "air", "colors": { "background": "#faf9f6" } }
        },
        "rows": rows
    });
    // JSON in a script element: `<` never appears unescaped, so the text cannot close the element.
    let json = chart.to_string().replace('<', "\\u003c");
    format!(
        "<div class=\"spec-chart__live\" data-chart-live aria-hidden=\"true\"><script type=\"application/json\">{json}</script></div>"
    )
}

/// One drawing of the chart specimen from the example's `series` of (year, value) points.
fn elements_chart_drawing(series: &[(&str, Vec<(f64, f64)>)], drawing: &Specimen) -> String {
    let (first, last, low, high) = (1950.0, 2019.0, 40.0, 80.0);
    let (left, right, top, bottom) = drawing.plot;
    let x = |year: f64| left + (year - first) / (last - first) * (right - left);
    let y = |value: f64| bottom - (value - low) / (high - low) * (bottom - top);
    let mut grid = String::new();
    for value in [40.0, 50.0, 60.0, 70.0, 80.0] {
        grid.push_str(&format!(
            "<line class=\"grid\" x1=\"{left}\" x2=\"{right}\" y1=\"{at:.1}\" y2=\"{at:.1}\"/><text class=\"tick\" x=\"0\" y=\"{text:.1}\">{value}</text>",
            at = y(value),
            text = y(value) + 4.0
        ));
    }
    for year in [1950.0, 1970.0, 1990.0, 2010.0] {
        grid.push_str(&format!(
            "<text class=\"tick\" x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\">{year}</text>",
            x(year),
            bottom + drawing.years
        ));
    }
    let mut lines = String::new();
    let mut ends: Vec<(f64, &str)> = Vec::new();
    let mut said: Vec<String> = Vec::new();
    for (name, points) in series {
        let class = name.to_lowercase();
        let path: Vec<String> = points
            .iter()
            .map(|(year, value)| format!("{:.1},{:.1}", x(*year), y(*value)))
            .collect();
        lines.push_str(&format!(
            "<polyline class=\"series series--{class}\" points=\"{}\"/>",
            path.join(" ")
        ));
        if let (Some((_, start)), Some((_, end))) = (points.first(), points.last()) {
            ends.push((y(*end), name));
            said.push(format!("{name} from {start:.1} to {end:.1}"));
        }
    }
    // A label at each line's end, moved down where it would touch the one above.
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut labels = String::new();
    let mut above = f64::NEG_INFINITY;
    for (at, name) in ends {
        let at = at.max(above + drawing.pitch);
        above = at;
        labels.push_str(&format!(
            "<text class=\"name name--{}\" x=\"{:.1}\" y=\"{:.1}\">{name}</text>",
            name.to_lowercase(),
            right + 8.0,
            at + 4.0
        ));
    }
    // The sharp dip the example report annotates.
    if let Some((year, value)) = series
        .iter()
        .flat_map(|(_, points)| points.iter())
        .copied()
        .min_by(|a, b| a.1.total_cmp(&b.1))
    {
        labels.push_str(&format!(
            "<circle class=\"grid\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"none\"/><text class=\"note\" x=\"{:.1}\" y=\"{:.1}\">Famine in China, 1959&#8211;61</text>",
            x(year),
            y(value),
            x(year) + 9.0,
            y(value) + 4.0
        ));
    }
    let description = format!(
        "A line chart of life expectancy at birth, 1950 to 2019, in years: {}.",
        said.join(", ")
    );
    let (width, height) = drawing.size;
    format!(
        "<svg class=\"spec-chart {class}\" viewBox=\"0 0 {width} {height}\" role=\"img\" aria-label=\"{description}\">{grid}{lines}{labels}</svg>",
        class = drawing.class
    )
}

/// The best elements' colour specimen: each style's accent, read from core's tokens, for three soft
/// tints the page mixes from it (Daniel, 9 Nov: soft colours), so a style that changes its accent
/// changes them here at the next build.
fn elements_palettes() -> String {
    site_styles()
        .iter()
        .map(|name| {
            let style = richview_core::resolve_styles(&[(*name).to_owned()], &mut Vec::new());
            let token = |key: &str| {
                style
                    .custom_properties
                    .get(&format!("--rv-{key}"))
                    .map(|value| value.replace(['"', ';', '<', '>'], ""))
                    .unwrap_or_default()
            };
            let accent = token("accent");
            format!(
                "<li style=\"--chip:{accent}\"><span>{}</span><i></i><i></i><i></i></li>",
                style_label(name)
            )
        })
        .collect()
}

/// The first lines of a file, escaped for a code element.
fn first_lines(file: &str) -> String {
    file.lines()
        .take(PROOF_LINES)
        .collect::<Vec<_>>()
        .join("\n")
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Where each style's page starts: at the report's first chart, whose title stands just above the lines,
/// so a tile shows the whole chart in its style and not only the header photo and title. The page's
/// address does not end in this id. A browser that follows a fragment brings the frame into view as well:
/// it scrolled the styles row to its last page and the home page down to the row as each report loaded.
/// The site runtime scrolls the frame alone (`voices.rs`), and the report's file (so its download) is
/// the same one the live example reads.
const VOICES_VIEW: &str = "rv-chart-0";

/// Render the hosted call to action only when an HTTPS origin is configured at build time.
fn hosted_section(origin: Option<&str>) -> String {
    let Some(origin) = origin.map(str::trim).filter(|s| !s.is_empty()) else {
        return String::new();
    };
    let Some(host) = origin.strip_prefix("https://") else {
        return String::new();
    };
    let host = host.trim_end_matches('/');
    if host.is_empty()
        || !host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':'))
    {
        return String::new();
    }
    format!(
        "<section class=\"ecosystem hosted\" id=\"hosted\" aria-labelledby=\"h-hosted\"><header class=\"section-head\"><h2 id=\"h-hosted\">Publish and share your reports.</h2><p class=\"section-lede\">Publish a report from your agent and share it with your colleagues. The hosted server is free while it is early.</p><p><a class=\"btn btn--primary\" href=\"https://{host}/sign-up\">Create an account &#8594;</a></p></header><div class=\"hosted__capture\"><img src=\"/landing/hosted-reports.png\" alt=\"A hosted reports list showing an organization report and a private report\" loading=\"lazy\" width=\"1280\" height=\"900\"></div></section>"
    )
}

/// Replace the placeholders of the home page: the demo's pills, the name list, the style tiles, the
/// styles row, the prompt box, the proof pair's lines, the brand's style file and the best elements'
/// chart and colours (FEA-SF-30, STY-08, STY-58).
pub fn apply_styles(html: &str) -> String {
    let styles = site_styles();
    let pills: String = styles
        .iter()
        .enumerate()
        .map(|(i, name)| {
            format!(
                "<button type=\"button\" role=\"radio\" aria-checked=\"{}\" data-theme=\"{name}\"{}>{}</button>",
                i == 0,
                if i == 0 { "" } else { " tabindex=\"-1\"" },
                style_label(name)
            )
        })
        .collect();
    let tiles: String = styles
        .iter()
        .map(|name| {
            format!(
                "<i class=\"tile\" style=\"{}\" title=\"{}\">Aa</i>",
                tile_style(name),
                style_label(name)
            )
        })
        .collect();
    let links: String = styles
        .iter()
        .map(|name| {
            let query = if *name == "sleek" {
                String::new()
            } else {
                format!("?theme={name}")
            };
            format!(
                "<a href=\"/showcase/openai-vs-anthropic/{query}\">{}</a>",
                style_label(name)
            )
        })
        .collect();
    // The playground starts with no pill chosen: the source's own styles apply (FEA-SF-34).
    let unchosen: String = styles
        .iter()
        .enumerate()
        .map(|(i, name)| {
            format!(
                "<button type=\"button\" role=\"radio\" aria-checked=\"false\" data-theme=\"{name}\"{}>{}</button>",
                if i == 0 { "" } else { " tabindex=\"-1\"" },
                style_label(name)
            )
        })
        .collect();
    // The voices scene: the anchor report in each style, as the build stages it, and the rail that
    // names the style on screen. A page's holder names its report, and the site runtime
    // makes the frame as the reader comes near: Chromium loads a lazy frame up to about
    // 2,500 px away, so a lazy frame in the markup would load all five reports, and the report
    // runtime they link, on the first screen (PRF-36). Without JavaScript the `<noscript>` frame
    // stands in, and the browser loads it lazily. No script can scroll that frame to its view, so
    // its address ends in the view's id, and it is sandboxed: a browser following a fragment stops
    // at a frame of another origin and leaves the page around it where the reader put it.
    let rail: String = styles
        .iter()
        .map(|name| format!("<li data-voice=\"{name}\">{}</li>", style_label(name)))
        .collect();
    let pages: String = styles
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let page = if i == 0 {
                "anchor".to_owned()
            } else {
                format!("anchor-{name}")
            };
            let label = style_label(name);
            format!(
                "<figure class=\"voices__sheet\" data-voice=\"{name}\"><div class=\"voices__page\" inert data-src=\"/landing/{page}\" data-view=\"{VOICES_VIEW}\" data-title=\"Longer lives in {label}\"><noscript><iframe src=\"/landing/{page}#{VOICES_VIEW}\" sandbox loading=\"lazy\" scrolling=\"no\" tabindex=\"-1\" title=\"Longer lives in {label}\"></iframe></noscript></div><figcaption>{label}</figcaption></figure>"
            )
        })
        .collect();
    html.replace(
        "<!-- rv-hosted-server -->",
        &hosted_section(std::env::var("RICHVIEW_HOSTED_ORIGIN").ok().as_deref()),
    )
    .replace("<!-- rv-style-pills-unchosen -->", &unchosen)
    .replace("<!-- rv-style-pills -->", &pills)
    .replace("<!-- rv-style-list -->", &style_list(&styles))
    .replace("<!-- rv-style-tiles -->", &tiles)
    .replace("<!-- rv-flagship-style-links -->", &links)
    .replace("<!-- rv-voices-rail -->", &rail)
    .replace("<!-- rv-voices-pages -->", &pages)
    .replace("<!-- rv-prompt-box -->", &prompt_box())
    .replace("<!-- rv-agent-prompt -->", AGENT_PROMPT)
    .replace("<!-- rv-proof-html -->", &first_lines(PROOF_HTML))
    .replace("<!-- rv-proof-rmd -->", &first_lines(PROOF_RMD))
    .replace(
        "<!-- rv-brand-style -->",
        &escape_text(BRAND_STYLE.trim_end()),
    )
    .replace("<!-- rv-elements-chart -->", &elements_chart())
    .replace("<!-- rv-elements-palettes -->", &elements_palettes())
}

/// The page's voices: one block for each builtin, from core's tokens, which the voices
/// scene switches with `data-voice` on `<html>`. A voice brings its faces and its blue to the page,
/// and its paper and ink only when it is light: the site is light only (STY-47), so while a dark
/// style is on screen only its report is dark. The blue is the style's brand shade, which the mark
/// keeps (STY-01); a dark style's brand shade is drawn for dark paper, so it brings its accent.
/// Each voice's report sheet also waits on that style's paper until its report has drawn.
pub fn voices_css() -> String {
    let mut css = String::from(
        "/* Generated by richview-build from core's style tokens; edit the styles, not this file. */\n",
    );
    for name in site_styles() {
        let style = richview_core::resolve_styles(&[name.to_owned()], &mut Vec::new());
        let token = |key: &str| {
            style
                .custom_properties
                .get(&format!("--rv-{key}"))
                .map(|value| value.replace(['"', ';', '<', '>', '{', '}'], ""))
                .unwrap_or_default()
        };
        let light = style.scheme != "dark";
        let blue = token(if light { "brand" } else { "accent" });
        let mut page = vec![("--blue", blue.clone()), ("--blue-ink", blue)];
        if light {
            page.extend([
                ("--paper", token("bg")),
                ("--paper-2", token("bg-elev")),
                ("--panel", token("bg")),
                ("--ink", token("ink")),
                ("--soft", token("ink-soft")),
                ("--faint", token("ink-faint")),
                ("--rule", token("rule")),
            ]);
        }
        let declarations = |pairs: &[(&str, String)]| {
            pairs
                .iter()
                .filter(|(_, value)| !value.is_empty())
                .map(|(key, value)| format!("{key}:{value}"))
                .collect::<Vec<_>>()
                .join(";")
        };
        css.push_str(&format!(
            ":root[data-voice=\"{name}\"]{{{}}}\n",
            declarations(&page)
        ));
        // Faces change from the scene down, so nothing above the reader moves. The header keeps the
        // site's type and takes only the voice's colour: its links never reflow while the reader
        // scrolls, and a monospaced voice would crowd them on a phone.
        let faces = [
            ("--font-display", token("font-display")),
            ("--font-ui", token("font-ui")),
            ("--font-mono", token("font-mono")),
        ];
        css.push_str(&format!(
            ":root[data-voice=\"{name}\"] :is(.voices,.voices~*,.foot){{{}}}\n",
            declarations(&faces)
        ));
        css.push_str(&format!(
            ".voices__sheet[data-voice=\"{name}\"] .voices__page{{background:{}}}\n",
            token("bg")
        ));
    }
    css
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_marker_is_replaced_once() {
        let page = apply("<body><!-- rv-site-header -->x<!-- rv-site-footer --></body>");
        assert!(!page.contains("rv-site-"));
        assert_eq!(page.matches("class=\"nav\"").count(), 1);
        assert_eq!(page.matches("class=\"foot\"").count(), 1);
    }

    #[test]
    fn the_demo_picker_lists_every_chart_type_once_with_line_selected() {
        let options = chart_type_options();
        assert_eq!(
            options.matches("<option ").count(),
            richview_core::CHART_TYPES.len()
        );
        assert!(options.starts_with("<option value=\"line\" selected>line</option>"));
        assert_eq!(options.matches(" selected").count(), 1);
        for kind in richview_core::CHART_TYPES {
            assert_eq!(
                options
                    .matches(&format!("<option value=\"{kind}\""))
                    .count(),
                1,
                "{kind}"
            );
            assert!(
                kind.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
                "{kind} would need escaping"
            );
        }
    }

    #[test]
    fn the_install_address_breaks_only_after_a_slash_and_the_prompt_keeps_its_words() {
        for install_enabled in [true, false] {
            let markup = prompt_markup(install_enabled);
            // The breaks hold no text: the words are the prompt, to the letter.
            assert_eq!(markup.replace("<wbr>", ""), agent_prompt(install_enabled));
            // Every break stands right after a slash that has a letter or digit after it, and none stands
            // inside `//`.
            for (at, _) in markup.match_indices("<wbr>") {
                assert!(markup[..at].ends_with('/'), "{markup}");
                assert!(!markup[..at].ends_with("//"), "{markup}");
            }
            assert!(!markup.contains("//<wbr>"), "{markup}");
        }
        assert!(
            prompt_markup(true).contains(
                "https://github.com/<wbr>1vecera/<wbr>richview/<wbr>releases/<wbr>latest and"
            ),
            "{}",
            prompt_markup(true)
        );
        assert!(!prompt_markup(false).contains("<wbr>"));
    }

    #[test]
    fn the_footer_links_the_about_page_before_the_legal_pages() {
        let footer = footer();
        let about = footer
            .find("href=\"/about\">About</a>")
            .expect("About link");
        assert!(about < footer.find("href=\"/impressum\"").unwrap());
        let page = apply(include_str!("../../../assets/about.html"));
        assert!(!page.contains("rv-site-"));
        assert!(page.contains("founder of RichView"));
        assert!(page.contains("href=\"https://github.com/1vecera/richview\""));
    }

    #[test]
    fn the_voices_scene_has_one_page_and_one_rail_name_for_each_style() {
        let page =
            apply_styles("<ol><!-- rv-voices-rail --></ol><div><!-- rv-voices-pages --></div>");
        assert!(!page.contains("rv-voices-"), "{page}");
        let styles = site_styles();
        assert_eq!(page.matches("<li data-voice=").count(), styles.len());
        assert_eq!(
            page.matches("class=\"voices__sheet\"").count(),
            styles.len()
        );
        // The first style's page is the one the live example's scene writes, so the scene reuses its
        // download.
        assert!(
            page.contains(&format!(
                "data-src=\"/landing/anchor\" data-view=\"{VOICES_VIEW}\""
            )),
            "{page}"
        );
        for name in &styles[1..] {
            assert!(
                page.contains(&format!(
                    "data-src=\"/landing/anchor-{name}\" data-view=\"{VOICES_VIEW}\""
                )),
                "{name}"
            );
        }
        // No frame loads with the page: each one in the markup waits inside `<noscript>`, for
        // readers without JavaScript.
        assert_eq!(page.matches("<iframe ").count(), styles.len());
        assert_eq!(
            page.matches("<noscript><iframe ").count(),
            styles.len(),
            "{page}"
        );
        // A frame the runtime makes has no fragment for the browser to follow into the page
        // around it. Only the sandboxed frames of readers without JavaScript keep one.
        assert_eq!(page.matches('#').count(), styles.len(), "{page}");
        assert_eq!(
            page.matches(&format!("#{VOICES_VIEW}\" sandbox ")).count(),
            styles.len(),
            "{page}"
        );
    }

    #[test]
    fn a_voice_brings_paper_and_ink_only_when_its_style_is_light() {
        let css = voices_css();
        for name in site_styles() {
            let style = richview_core::resolve_styles(&[name.to_owned()], &mut Vec::new());
            let block = css
                .lines()
                .find(|line| line.starts_with(&format!(":root[data-voice=\"{name}\"]{{")))
                .unwrap_or_else(|| panic!("{name} has no block: {css}"));
            assert!(block.contains("--blue:oklch("), "{block}");
            // The site is light only (STY-47): a dark style leaves the page's paper and ink alone.
            let light = style.scheme != "dark";
            assert_eq!(block.contains("--paper:"), light, "{block}");
            assert_eq!(block.contains("--ink:"), light, "{block}");
            let faces = css
                .lines()
                .find(|line| line.starts_with(&format!(":root[data-voice=\"{name}\"] :is(")))
                .unwrap_or_else(|| panic!("{name} has no faces: {css}"));
            assert!(
                faces.contains("--font-display:") && faces.contains("--font-ui:"),
                "{faces}"
            );
        }
        assert!(site_styles().iter().any(|name| {
            richview_core::resolve_styles(&[(*name).to_owned()], &mut Vec::new()).scheme == "dark"
        }));
    }

    #[test]
    fn tiles_take_their_tokens_from_core() {
        let page = apply_styles("<!-- rv-style-tiles -->");
        for name in site_styles() {
            assert!(
                page.contains(&format!("title=\"{}\"", style_label(name))),
                "{name}"
            );
        }
        assert_eq!(
            page.matches("--tile-bg:oklch(").count(),
            site_styles().len(),
            "{page}"
        );
        assert!(!page.contains("--tile-font:;"), "{page}");
    }

    #[test]
    fn style_labels_and_list_follow_core() {
        assert_eq!(style_label("air"), "Air");
        assert_eq!(style_label("hand-drawn"), "Hand-drawn");
        assert_eq!(style_label("scientific"), "Scientific");
        let page = apply_styles("<!-- rv-style-pills --><!-- rv-style-list -->");
        for name in site_styles() {
            assert!(page.contains(&format!("data-theme=\"{name}\"")), "{name}");
        }
        assert!(page.contains(" and Hand-drawn"));
    }

    #[test]
    fn the_header_has_the_docs_the_gallery_the_repository_and_sign_in_but_no_signup() {
        let header = header();
        assert_eq!(header.matches("<a ").count(), 5, "{header}");
        assert!(header.find(">Docs<").unwrap() < header.find(">Gallery<").unwrap());
        let github = &header[header.find("nav__github").unwrap()..];
        assert!(github.contains("href=\"https://github.com/1vecera/richview\""));
        assert!(github.contains("aria-label=\"RichView on GitHub\""));
        // Sign-in to the hosted app is the last link; the header still has no sign-up button.
        assert!(header.ends_with(
            "<a class=\"nav__signin\" href=\"https://app.richview.ai/\">Sign in</a></nav></header>"
        ));
        assert!(!header.contains("#signup"));
        assert!(!header.contains("sign-up"));
        // The footer keeps the flagship report, which the header no longer names.
        assert!(footer().contains("Flagship report"));
    }

    #[test]
    fn the_header_wears_the_approved_lockup_drawn_as_paths() {
        fn paths(svg: &str) -> Vec<&str> {
            svg.split("<path d=\"")
                .skip(1)
                .map(|rest| &rest[..rest.find('"').unwrap()])
                .collect()
        }
        let header = header();
        let brand = &header[..header.find("</a>").unwrap()];
        let approved = include_str!("../../../assets/brand/richview-lockup.svg");
        assert_eq!(paths(approved).len(), 13);
        assert_eq!(paths(brand), paths(approved));
        // The word is outlined: no text and no font draws it.
        assert!(
            !brand.contains("<text") && !brand.contains("font"),
            "{brand}"
        );
        assert!(brand.ends_with("</svg>"), "{brand}");
    }

    #[test]
    fn the_header_has_no_motto() {
        assert!(!header().contains("motto"));
        assert!(!header().contains("Let your agent present"));
    }

    #[test]
    fn the_prompt_box_holds_the_instruction_and_its_label_twice() {
        assert!(AGENT_PROMPT.starts_with(
            "Install RichView from https://github.com/1vecera/richview/releases/latest"
        ));
        let page = apply_styles("<!-- rv-prompt-box --><!-- rv-prompt-box -->");
        assert!(!page.contains("rv-prompt-box"), "{page}");
        // The same component twice, each with the whole instruction, its label and one Copy button.
        assert_eq!(page.matches("data-prompt>").count(), 2);
        assert_eq!(page.matches(AGENT_PROMPT).count(), 2);
        assert_eq!(page.matches(PROMPT_LABEL).count(), 2);
        assert_eq!(page.matches("data-copy>Copy</button>").count(), 2);
    }

    #[test]
    fn hosted_section_requires_an_https_origin() {
        assert!(hosted_section(None).is_empty());
        assert!(hosted_section(Some("http://example.com")).is_empty());
        assert!(hosted_section(Some("https://example.com/evil\" onclick=\"x")).is_empty());
        assert!(
            hosted_section(Some("https://app.richview.ai/"))
                .contains("href=\"https://app.richview.ai/sign-up\"")
        );
    }

    #[test]
    fn the_elements_chart_draws_every_region_of_the_example_data() {
        let both = elements_chart_drawings(&example_series());
        let drawings: Vec<&str> = both.split_inclusive("</svg>").collect();
        assert_eq!(
            drawings.len(),
            2,
            "one drawing for a wide column and one for a phone's"
        );
        for svg in drawings {
            assert_eq!(svg.matches("<polyline class=\"series").count(), 4, "{svg}");
            for region in ["Africa", "Americas", "Asia", "Europe"] {
                assert!(svg.contains(&format!(">{region}</text>")), "{region}");
            }
            // Its name says what the lines show, read from the same rows as the lines.
            assert!(svg.contains("Europe from 64.6 to 78.8"), "{svg}");
            assert!(svg.contains("Asia from 45.6 to 74.9"), "{svg}");
        }
    }

    /// A phone's column is about 300 px wide, so its drawing is that wide and no text is
    /// scaled down with a 640 px one; every line, name and year stays inside each drawing.
    #[test]
    fn the_elements_chart_has_a_drawing_for_a_phones_column() {
        let both = elements_chart_drawings(&example_series());
        let number = |text: &str, key: &str| -> Vec<f64> {
            text.split(&format!(" {key}=\""))
                .skip(1)
                .filter_map(|rest| rest.split('"').next()?.parse().ok())
                .collect()
        };
        let mut widths = Vec::new();
        for svg in both.split_inclusive("</svg>") {
            let view = svg.split("viewBox=\"0 0 ").nth(1).unwrap();
            let mut size = view.split(['"', ' ']).map(|n| n.parse::<f64>().unwrap());
            let (width, height) = (size.next().unwrap(), size.next().unwrap());
            widths.push(width);
            // A name is at most 8 letters of about 0.6 em at 13 px: 62 px beside its line's end.
            for name in svg.split("class=\"name").skip(1) {
                let at = number(name, "x")[0];
                assert!(at + 62.0 <= width, "a name starts at {at} of {width}");
            }
            for at in number(svg, "x").into_iter().chain(number(svg, "x2")) {
                assert!((0.0..=width).contains(&at), "x {at} of {width}");
            }
            for at in number(svg, "y").into_iter().chain(number(svg, "y1")) {
                assert!((0.0..=height).contains(&at), "y {at} of {height}");
            }
        }
        assert_eq!(widths, [640.0, 300.0]);
    }

    /// The Charts card's live chart reads the rows the drawings read, carries no title of its own
    /// and marks the famine's dip where the example report does; its JSON cannot close its script.
    #[test]
    fn the_live_chart_carries_the_example_rows_and_no_title() {
        let both = elements_chart();
        let live = both
            .split("data-chart-live")
            .nth(1)
            .expect("the live chart's holder");
        let json = live
            .split("<script type=\"application/json\">")
            .nth(1)
            .and_then(|rest| rest.split("</script>").next())
            .expect("the chart's JSON");
        let chart: serde_json::Value = serde_json::from_str(json).unwrap();
        let rows = chart["rows"].as_array().unwrap();
        assert_eq!(
            rows.len(),
            ANCHOR_DATA
                .lines()
                .skip(1)
                .filter(|l| !l.trim().is_empty())
                .count()
        );
        assert!(
            rows.iter()
                .any(|r| r["region"] == "Europe" && r["year"] == 2019.0 && r["life"] == 78.8)
        );
        let spec = &chart["spec"];
        assert_eq!(spec["type"], "line");
        assert!(
            spec.get("title").is_none(),
            "the card's heading names the chart"
        );
        assert_eq!(
            spec["annotations"][0]["at"],
            serde_json::json!({ "x": 1960.0, "y": 40.7 })
        );
        assert!(!json.contains('<'), "{json}");
    }

    #[test]
    fn the_brand_section_shows_the_style_file_that_made_its_report() {
        let page = apply_styles("<code data-hl=\"yaml\"><!-- rv-brand-style --></code>");
        assert!(!page.contains("rv-brand-style"), "{page}");
        assert!(page.contains("Tidewell Health"), "{page}");
        assert!(page.contains("palette: ["), "{page}");
    }

    #[test]
    fn the_colour_specimen_tints_each_styles_accent() {
        let list = elements_palettes();
        assert_eq!(
            list.matches("<li style=\"--chip:").count(),
            site_styles().len(),
            "{list}"
        );
        assert_eq!(list.matches("<i></i>").count(), 3 * site_styles().len());
        // No row lacks its colour.
        assert!(!list.contains("--chip:\""), "{list}");
    }

    #[test]
    fn the_proof_pair_carries_the_first_lines_of_both_files() {
        let page = apply_styles("<!-- rv-proof-html -->|<!-- rv-proof-rmd -->");
        let (html, rmd) = page.split_once('|').unwrap();
        assert!(html.starts_with("&lt;!doctype html&gt;"), "{html}");
        assert!(rmd.starts_with("---\ntitle: "), "{rmd}");
        assert_eq!(html.lines().count(), PROOF_LINES);
        // Escaped, so the page shows the markup rather than running it.
        assert!(!html.contains('<') && !rmd.contains('<'));
    }
}
