//! HTML bodies for hosted Cowork. Routes and authorization remain in the server handlers.

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// Who is looking and which organization the page works in.
pub(super) struct Nav<'a> {
    pub name: &'a str,
    pub email: &'a str,
    pub csrf: &'a str,
    /// The current organization: its code and its name.
    pub org: Option<(&'a str, &'a str)>,
    /// The person's role in the current organization, as a word: Owner, Admin, Author or Reader.
    pub role: Option<&'a str>,
    /// Every organization the person belongs to: code and name.
    pub orgs: &'a [(String, String)],
}

impl Nav<'_> {
    fn single(&self) -> bool {
        self.org.is_some_and(|(id, _)| id == "default")
    }
}

/// The app's one stroke set on a 16 px grid, drawn for RichView: navigation, actions and who can
/// open a report. Pages that carry the app's chrome include it once; [`icon`] draws from it.
pub(super) const ICONS: &str = concat!(
    "<svg class=\"sprite\" width=\"0\" height=\"0\" aria-hidden=\"true\">",
    "<symbol id=\"i-report\" viewBox=\"0 0 16 16\"><rect x=\"2.75\" y=\"1.75\" width=\"10.5\" height=\"12.5\" rx=\"1.75\"/><path d=\"M5.5 5.5h5M5.5 8h3.5M5.5 10.5h2\"/></symbol>",
    "<symbol id=\"i-users\" viewBox=\"0 0 16 16\"><circle cx=\"6\" cy=\"5.5\" r=\"2.5\"/><path d=\"M1.75 13.75c.35-2.4 2.1-3.75 4.25-3.75s3.9 1.35 4.25 3.75M10.5 3.25a2.25 2.25 0 0 1 0 4.5M12 10.25c1.2.45 2 1.55 2.25 3.5\"/></symbol>",
    "<symbol id=\"i-key\" viewBox=\"0 0 16 16\"><circle cx=\"5\" cy=\"11\" r=\"2.75\"/><path d=\"M7 9l6.25-6.25M11.25 4.75l1.75 1.75M9.5 6.5l1.5 1.5\"/></symbol>",
    "<symbol id=\"i-user\" viewBox=\"0 0 16 16\"><circle cx=\"8\" cy=\"5.25\" r=\"2.75\"/><path d=\"M2.75 14c.55-2.75 2.65-4.25 5.25-4.25s4.7 1.5 5.25 4.25\"/></symbol>",
    "<symbol id=\"i-book\" viewBox=\"0 0 16 16\"><path d=\"M2.25 3h3.75A2 2 0 0 1 8 5v9a1.5 1.5 0 0 0-1.5-1.5H2.25zM13.75 3H10a2 2 0 0 0-2 2v9a1.5 1.5 0 0 1 1.5-1.5h4.25z\"/></symbol>",
    "<symbol id=\"i-search\" viewBox=\"0 0 16 16\"><circle cx=\"7\" cy=\"7\" r=\"4.5\"/><path d=\"M10.4 10.4L14 14\"/></symbol>",
    "<symbol id=\"i-updown\" viewBox=\"0 0 16 16\"><path d=\"M5 6l3-3 3 3M5 10l3 3 3-3\"/></symbol>",
    "<symbol id=\"i-share\" viewBox=\"0 0 16 16\"><circle cx=\"6\" cy=\"5.5\" r=\"2.5\"/><path d=\"M1.75 13.75c.35-2.4 2.1-3.75 4.25-3.75s3.9 1.35 4.25 3.75M12.5 4.5v4M10.5 6.5h4\"/></symbol>",
    "<symbol id=\"i-lock\" viewBox=\"0 0 16 16\"><rect x=\"3\" y=\"7\" width=\"10\" height=\"7\" rx=\"1.5\"/><path d=\"M5.25 7V5a2.75 2.75 0 0 1 5.5 0v2\"/></symbol>",
    "<symbol id=\"i-globe\" viewBox=\"0 0 16 16\"><circle cx=\"8\" cy=\"8\" r=\"6\"/><path d=\"M2 8h12M8 2c1.6 1.7 2.4 3.7 2.4 6S9.6 12.3 8 14c-1.6-1.7-2.4-3.7-2.4-6S6.4 3.7 8 2z\"/></symbol>",
    "<symbol id=\"i-org\" viewBox=\"0 0 16 16\"><path d=\"M2.75 14V3.25A1.25 1.25 0 0 1 4 2h5a1.25 1.25 0 0 1 1.25 1.25V14M10.25 6.5H12a1.25 1.25 0 0 1 1.25 1.25V14M1.5 14h13M5 5h2.25M5 8h2.25M5 11h2.25\"/></symbol>",
    "<symbol id=\"i-inbox\" viewBox=\"0 0 16 16\"><path d=\"M2 9.5h3l1 1.75h4l1-1.75h3M3.6 3.5h8.8L14 9.5v3a1.25 1.25 0 0 1-1.25 1.25H3.25A1.25 1.25 0 0 1 2 12.5v-3z\"/></symbol>",
    "<symbol id=\"i-out\" viewBox=\"0 0 16 16\"><path d=\"M6.25 2.5H3.5a1.25 1.25 0 0 0-1.25 1.25v8.5A1.25 1.25 0 0 0 3.5 13.5h2.75M10.25 5l3 3-3 3M13.25 8h-7\"/></symbol>",
    "<symbol id=\"i-down\" viewBox=\"0 0 16 16\"><path d=\"M8 3v10M4.75 9.75L8 13l3.25-3.25\"/></symbol>",
    "<symbol id=\"i-more\" viewBox=\"0 0 16 16\"><circle cx=\"3.5\" cy=\"8\" r=\".75\"/><circle cx=\"8\" cy=\"8\" r=\".75\"/><circle cx=\"12.5\" cy=\"8\" r=\".75\"/></symbol>",
    "<symbol id=\"i-chev\" viewBox=\"0 0 16 16\"><path d=\"M4.5 6.25L8 9.75l3.5-3.5\"/></symbol>",
    "<symbol id=\"i-check\" viewBox=\"0 0 16 16\"><path d=\"M3.25 8.5l3 3 6.5-7\"/></symbol>",
    "<symbol id=\"i-mail\" viewBox=\"0 0 16 16\"><rect x=\"2\" y=\"3.5\" width=\"12\" height=\"9\" rx=\"1.5\"/><path d=\"M2.5 4.75L8 9l5.5-4.25\"/></symbol>",
    "<symbol id=\"i-plus\" viewBox=\"0 0 16 16\"><path d=\"M8 3.25v9.5M3.25 8h9.5\"/></symbol>",
    "<symbol id=\"i-pencil\" viewBox=\"0 0 16 16\"><path d=\"M2.75 13.25l.6-3.1 7.4-7.4 2.5 2.5-7.4 7.4zM9.25 4.25l2.5 2.5\"/></symbol>",
    "<symbol id=\"i-ext\" viewBox=\"0 0 16 16\"><path d=\"M9.5 2.75h3.75V6.5M13 3l-5.5 5.5M6.5 3.75H4A1.25 1.25 0 0 0 2.75 5v7A1.25 1.25 0 0 0 4 13.25h7A1.25 1.25 0 0 0 12.25 12V9.5\"/></symbol>",
    "<symbol id=\"i-link\" viewBox=\"0 0 16 16\"><path d=\"M6.75 9.25a2.5 2.5 0 0 0 3.5 0l2.25-2.25a2.5 2.5 0 0 0-3.5-3.5l-.75.75M9.25 6.75a2.5 2.5 0 0 0-3.5 0L3.5 9a2.5 2.5 0 0 0 3.5 3.5l.75-.75\"/></symbol>",
    "<symbol id=\"i-trash\" viewBox=\"0 0 16 16\"><path d=\"M2.75 4.5h10.5M6.25 4.5V3a.75.75 0 0 1 .75-.75h2A.75.75 0 0 1 9.75 3v1.5M4.25 4.5l.6 8.1a1 1 0 0 0 1 .9h4.3a1 1 0 0 0 1-.9l.6-8.1\"/></symbol>",
    "<symbol id=\"i-clock\" viewBox=\"0 0 16 16\"><circle cx=\"8\" cy=\"8\" r=\"5.75\"/><path d=\"M8 4.75V8l2.25 1.5\"/></symbol>",
    "<symbol id=\"i-back\" viewBox=\"0 0 16 16\"><path d=\"M6.75 3.25L2.5 8l4.25 4.75M3 8h10.5\"/></symbol>",
    "<symbol id=\"i-alert\" viewBox=\"0 0 16 16\"><path d=\"M8 2.5l5.75 10H2.25z\"/><path d=\"M8 6.75v2.75M8 11.25v.01\"/></symbol>",
    "</svg>"
);

/// One icon from [`ICONS`], hidden from assistive technology: the words beside it carry the meaning.
fn icon(id: &str) -> String {
    format!("<svg class=\"ic\" aria-hidden=\"true\"><use href=\"#i-{id}\"/></svg>")
}

/// The first letters of a name's first and last words, as an avatar shows them.
pub(in crate::server) fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let first = words.first().and_then(|word| word.chars().next());
    let last = (words.len() > 1)
        .then(|| words.last().and_then(|word| word.chars().next()))
        .flatten();
    first
        .into_iter()
        .chain(last)
        .flat_map(char::to_uppercase)
        .collect()
}

/// The app's chrome on a signed-in page: the rail (the organization, the pages, the person) and the
/// top bar (where the page is, and search). The page renderer lifts both out of the page's body.
pub(super) fn navigation(nav: &Nav<'_>, current: &str) -> String {
    app_chrome(nav, current, "all", "", None)
}

/// The chrome of a page about one report: its crumb ends with the report's title, after a link
/// back to the reports.
fn report_navigation(nav: &Nav<'_>, title: &str) -> String {
    app_chrome(nav, "reports", "all", "", Some(title))
}

fn app_chrome(
    nav: &Nav<'_>,
    current: &str,
    show: &str,
    query: &str,
    report: Option<&str>,
) -> String {
    let link = |href: &str, label: &str, id: &str, glyph: &str| {
        format!(
            "<a href=\"{href}\"{}>{}<span>{label}</span></a>",
            if id == current {
                " aria-current=\"page\""
            } else {
                ""
            },
            icon(glyph)
        )
    };
    let csrf = escape(nav.csrf);
    let head = |name: &str, role: Option<&str>| {
        format!(
            "<span class=\"app-org__tile\" aria-hidden=\"true\">{}</span><span class=\"app-org__name\"><strong>{}</strong>{}</span>",
            escape(
                &name
                    .chars()
                    .next()
                    .map(|c| c.to_uppercase().collect::<String>())
                    .unwrap_or_default()
            ),
            escape(name),
            role.map_or_else(String::new, |role| format!("<span>{}</span>", escape(role)))
        )
    };
    let organization = match (nav.org, nav.orgs.len()) {
        (Some((current, name)), count) if count > 1 => {
            let items: String = nav
                .orgs
                .iter()
                .map(|(id, org)| {
                    format!(
                        "<button class=\"app-org__item\" type=\"submit\" name=\"org\" value=\"{}\"{}><span class=\"app-org__tile\" aria-hidden=\"true\">{}</span>{}</button>",
                        escape(id),
                        if id == current { " aria-current=\"true\"" } else { "" },
                        escape(&org.chars().next().map(|c| c.to_uppercase().collect::<String>()).unwrap_or_default()),
                        escape(org)
                    )
                })
                .collect();
            format!(
                "<details class=\"app-org app-org--switch\"><summary>{}<span class=\"vh\">, switch organization</span>{}</summary><form class=\"app-org__menu\" method=\"post\" action=\"/ui/organization\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><p>Switch organization</p>{items}</form></details>",
                head(name, nav.role),
                icon("updown")
            )
        }
        // An organization of one carries its owner's name: say it once.
        (Some((_, name)), _) if name == nav.name => String::new(),
        (Some((_, name)), _) => format!("<div class=\"app-org\">{}</div>", head(name, nav.role)),
        (None, _) => String::new(),
    };
    // Members and CLI tokens belong to an organization; someone with only shared reports has none.
    let in_organization = nav.org.is_some() || !nav.orgs.is_empty();
    let page = match current {
        "members" if nav.single() => "People and roles",
        "members" => "Members",
        "tokens" => "CLI tokens",
        "account" => "Account",
        _ => "Reports",
    };
    let crumbs = match nav.org {
        Some((_, name)) => format!(
            "<span>{}</span><span aria-hidden=\"true\">/</span>",
            escape(name)
        ),
        None => String::new(),
    };
    // A long title gives way at the end of the line; its full text stays in the title attribute.
    let place = match report {
        Some(title) => format!(
            "<a href=\"/\">{page}</a><span aria-hidden=\"true\">/</span><strong title=\"{0}\">{0}</strong>",
            escape(title)
        ),
        None => format!("<strong>{page}</strong>"),
    };
    let scope = if show == "all" {
        String::new()
    } else {
        format!(
            "<input type=\"hidden\" name=\"show\" value=\"{}\">",
            escape(show)
        )
    };
    let people = if nav.single() && current == "members" {
        " people-page"
    } else {
        ""
    };
    let search = if people.is_empty() {
        format!(
            "<form class=\"app-search\" method=\"get\" action=\"/\" role=\"search\">{scope}{}<input type=\"search\" name=\"q\" value=\"{}\" placeholder=\"Search reports\" aria-label=\"Search reports by title\"></form>",
            icon("search"),
            escape(query)
        )
    } else {
        String::new()
    };
    let tabs = if nav.single() { " app-nav--fade" } else { "" };
    // The site's lockup, white on the ink rail (STY-03).
    let lockup = super::lockup();
    format!(
        "<aside class=\"app-rail\"><div class=\"app-rail__in\"><a class=\"app-brand\" href=\"/\" aria-label=\"RichView\">{lockup}</a>{organization}<nav class=\"app-nav{tabs}\" aria-label=\"Account navigation\">{}{}{}{}<a class=\"app-nav__docs\" href=\"https://richview.ai/docs/\">{}<span>Docs</span></a></nav><div class=\"app-me\"><span class=\"app-me__avatar\" aria-hidden=\"true\">{}</span><span class=\"app-me__who\"><strong>{}</strong><span>{}</span></span><form method=\"post\" action=\"/ui/sign-out\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><button class=\"app-me__out\" type=\"submit\">{}<span>Sign out</span></button></form></div></div></aside><header class=\"app-top{people}\"><p class=\"app-crumbs\">{crumbs}{place}</p>{search}</header>",
        link("/", "Reports", "reports", "report"),
        if nav.single() {
            if matches!(nav.role, Some("Admin" | "Owner")) {
                link("/governance", "People and roles", "members", "users")
            } else {
                String::new()
            }
        } else if in_organization {
            link("/members", "Members", "members", "users")
        } else {
            String::new()
        },
        if in_organization {
            link("/tokens", "CLI tokens", "tokens", "key")
        } else {
            String::new()
        },
        link("/account", "Account", "account", "user"),
        icon("book"),
        escape(&initials(nav.name)),
        escape(nav.name),
        escape(nav.email),
        icon("out")
    )
}

/// Whether an organization carries a person's own name, as one made at sign-up does until it is
/// renamed: then a page or mail names the person once.
fn same_name(person: &str, organization: &str) -> bool {
    person.trim().to_lowercase() == organization.trim().to_lowercase()
}

/// ` · {organization}` after a person's name, or nothing when it carries their name.
fn and_organization(person: &str, organization: &str) -> String {
    if same_name(person, organization) {
        String::new()
    } else {
        format!(" · {}", escape(organization))
    }
}

fn note(notice: &str) -> String {
    if notice.is_empty() {
        return String::new();
    }
    let (kind, role) = if notice == "Sign in to open this report."
        || notice == "Sign in first."
        || notice.starts_with("Accepted. Sign in to ")
        || notice.starts_with("Editing in the browser is ")
    {
        ("info", "status")
    } else if !notice.contains("could not be sent")
        && ([
            "Saved.",
            "Role saved.",
            "Name saved.",
            "Removed.",
            "Person removed.",
            "Member removed.",
            "Invitation cancelled.",
            "Invitation withdrawn.",
            "Token revoked.",
            "Report deleted.",
            "You left the organization.",
            "Password set; the person was signed out.",
            "This report was shared with you.",
            "Anyone with the link can open the report.",
        ]
        .contains(&notice)
            || [
                "Saved ",
                "Connected ",
                "Disconnected ",
                "Invited ",
                "Shared with ",
                "Added ",
                "You joined ",
                "Deleted “",
                "The report is private: ",
                "Every member of ",
            ]
            .iter()
            .any(|prefix| notice.starts_with(prefix))
            || notice.ends_with(" is ready.")
            || notice.ends_with(" Sign in to Cowork."))
    {
        ("ok", "status")
    } else {
        ("error", "alert")
    };
    format!(
        r#"<p class="note note--{kind}" role="{role}">{}</p>"#,
        escape(notice)
    )
}

fn shell(command: &str) -> String {
    let code = command
        .lines()
        .map(|line| {
            if line.starts_with("export ")
                && let Some((name, value)) = line.split_once('=')
            {
                format!(
                    "{}=<wbr><span class=\"shell-value\">{}</span>",
                    escape(name),
                    escape(value)
                )
            } else {
                escape(line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "<div class=\"rv-report__body\"><figure class=\"docs-code\"><figcaption><span>Shell</span><button class=\"cowork-copy\" type=\"button\" data-copy-code aria-label=\"Copy shell command\">Copy</button></figcaption><pre tabindex=\"0\" aria-label=\"Shell command\"><code class=\"language-sh\">{code}</code></pre></figure></div>"
    )
}

/// A provider this server has a client for, as a page offers it.
#[derive(Clone, Copy)]
pub(super) struct Offer {
    pub slug: &'static str,
    pub name: &'static str,
}

/// GitHub's mark in the colour of the text around it. Drawn here, so no page loads an image or a
/// script from a provider (INT-80).
const GITHUB_LOGO: &str = "<svg class=\"logo\" viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path fill=\"currentColor\" d=\"M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12\"/></svg>";

/// Microsoft's four squares, in its brand colours.
const MICROSOFT_LOGO: &str = "<svg class=\"logo\" viewBox=\"0 0 23 23\" aria-hidden=\"true\"><path fill=\"#f35325\" d=\"M1 1h10v10H1z\"/><path fill=\"#81bc06\" d=\"M12 1h10v10H12z\"/><path fill=\"#05a6f0\" d=\"M1 12h10v10H1z\"/><path fill=\"#ffba08\" d=\"M12 12h10v10H12z\"/></svg>";

/// Google's "G" in its four colours, as Google's sign-in branding shows it.
const GOOGLE_LOGO: &str = "<svg class=\"logo\" viewBox=\"0 0 48 48\" aria-hidden=\"true\"><path fill=\"#ea4335\" d=\"M24 9.5c3.54 0 6.71 1.22 9.21 3.6l6.85-6.85C35.9 2.38 30.47 0 24 0 14.62 0 6.51 5.38 2.56 13.22l7.98 6.19C12.43 13.72 17.74 9.5 24 9.5z\"/><path fill=\"#4285f4\" d=\"M46.98 24.55c0-1.57-.15-3.09-.38-4.55H24v9.02h12.94c-.58 2.96-2.26 5.48-4.78 7.18l7.73 6c4.51-4.18 7.09-10.36 7.09-17.65z\"/><path fill=\"#fbbc05\" d=\"M10.53 28.59c-.48-1.45-.76-2.99-.76-4.59s.27-3.14.76-4.59l-7.98-6.19C.92 16.46 0 20.12 0 24c0 3.88.92 7.54 2.56 10.78l7.97-6.19z\"/><path fill=\"#34a853\" d=\"M24 48c6.48 0 11.93-2.13 15.89-5.81l-7.73-6c-2.15 1.45-4.92 2.3-8.16 2.3-6.26 0-11.57-4.22-13.47-9.91l-7.98 6.19C6.51 42.62 14.62 48 24 48z\"/></svg>";

fn logo(slug: &str) -> &'static str {
    match slug {
        "github" => GITHUB_LOGO,
        "microsoft" => MICROSOFT_LOGO,
        "google" => GOOGLE_LOGO,
        _ => "",
    }
}

/// One link per provider, then a rule between them and the form below: `verb` is "Continue" or
/// "Sign up". `back` is where the person was going; it travels in the link, never in a form.
fn provider_links(offers: &[Offer], verb: &str, back: Option<&str>) -> String {
    if offers.is_empty() {
        return String::new();
    }
    let back = back.map_or_else(String::new, |back| {
        format!("?back={}", super::encode_value(back))
    });
    let links: String = offers
        .iter()
        .map(|offer| {
            format!(
                "<a class=\"provider\" href=\"/sign-in/{}{}\">{}<span>{verb} with {}</span></a>",
                offer.slug,
                escape(&back),
                logo(offer.slug),
                offer.name
            )
        })
        .collect();
    format!(
        "<div class=\"providers\">{links}</div><p class=\"or\" aria-hidden=\"true\"><span>or</span></p>"
    )
}

/// A provider's button that posts: the invitation page, where the link's token travels in the body.
fn provider_forms(offers: &[Offer], token: &str) -> String {
    if offers.is_empty() {
        return String::new();
    }
    let token = escape(token);
    let forms: String = offers
        .iter()
        .map(|offer| {
            format!(
                "<form method=\"post\" action=\"/sign-in/{}/invite\"><input type=\"hidden\" name=\"token\" value=\"{token}\"><button class=\"docs-button provider\" type=\"submit\">{}<span>Continue with {}</span></button></form>",
                offer.slug,
                logo(offer.slug),
                offer.name
            )
        })
        .collect();
    format!(
        // Whoever makes an account this way sees the terms, as the form above shows them.
        "<p class=\"or\" aria-hidden=\"true\"><span>or</span></p><div class=\"providers\">{forms}</div><p class=\"fine\">By creating an account, you agree to the <a href=\"https://richview.ai/terms\">Terms</a> and <a href=\"https://richview.ai/privacy\">Privacy policy</a>.</p>"
    )
}

/// A page that sends the browser on by itself, and by a link where the browser does not. A
/// redirect would not carry the session cookie: the cookie is `SameSite=Strict`, and a redirect
/// that began at a provider counts as the provider's.
pub(super) fn continue_on(title: &str, message: &str, target: &str) -> String {
    format!(
        "<div class=\"cowork-auth\"><h1>{}</h1><p class=\"lede\">{}</p><p class=\"cowork-actions\"><a class=\"docs-button\" href=\"{}\">Continue</a></p></div>",
        escape(title),
        escape(message),
        escape(target)
    )
}

/// A provider sign-in that ended in a refusal, in a few plain words.
pub(super) fn sign_in_problem(title: &str, message: &str) -> String {
    format!(
        "<div class=\"cowork-auth\"><h1>{}</h1><p class=\"lede\">{}</p><p class=\"ways\"><a href=\"/\">Back to sign in</a><a href=\"/sign-up\">Create account</a></p></div>",
        escape(title),
        escape(message)
    )
}

/// The provider vouched for no address: nothing was created or joined.
pub(super) fn nothing_vouched(provider: &str) -> String {
    let provider = escape(provider);
    format!(
        "<div class=\"cowork-auth\"><h1>We couldn’t confirm your address</h1><p class=\"lede\">{provider} did not give us an email address it has verified, so we can’t tell which RichView account is yours, and we haven’t created or changed one.</p><p class=\"lede\">Sign in with your email address and connect {provider} on the Account page, or create an account by email first.</p><p class=\"ways\"><a href=\"/\">Sign in</a><a href=\"/sign-up\">Create account</a></p></div>"
    )
}

/// A stranger the provider vouches for: what the new account will carry, and the terms.
pub(super) fn confirm_new_account(
    provider: &Offer,
    name: &str,
    email: &str,
    confirmation: &str,
) -> String {
    format!(
        "<div class=\"cowork-auth\"><h1>Create your account</h1><p class=\"lede\">{} says this is you. We’ll create a RichView account with these details.</p><dl class=\"facts\"><dt>Name</dt><dd>{}</dd><dt>Email</dt><dd>{}</dd></dl><form class=\"panel\" method=\"post\" action=\"/sign-in/{}/confirm\"><input type=\"hidden\" name=\"confirmation\" value=\"{}\"><button type=\"submit\">Create account</button><p class=\"fine\">By creating an account, you agree to the <a href=\"https://richview.ai/terms\">Terms</a> and <a href=\"https://richview.ai/privacy\">Privacy policy</a>.</p></form><p class=\"ways\"><a href=\"/\">Cancel</a></p></div>",
        escape(provider.name),
        escape(name),
        escape(email),
        provider.slug,
        escape(confirmation)
    )
}

/// The first step takes no password; the mail link proves the address first.
pub(super) fn sign_up(offers: &[Offer], byte_limit: u64, report_limit: u64) -> String {
    let storage = escape(&mebibytes(byte_limit));
    let unit = if report_limit == 1 {
        "report"
    } else {
        "reports"
    };
    let providers = provider_links(offers, "Sign up", None);
    format!(
        r#"<div class="cowork-auth"><h1>Create account</h1><p class="lede">Publish the reports your agent writes. They’re private by default, with {storage} and {report_limit} {unit} free.</p>{providers}<form class="panel" method="post" action="/ui/sign-up"><div class="field"><label for="email">Email</label><input id="email" type="email" name="email" required autocomplete="email" aria-describedby="email-hint"><p class="hint" id="email-hint">We’ll mail you a link. You set your name and password after you open it.</p></div><button type="submit">Send sign-up link</button><p class="fine">By creating an account, you agree to the <a href="https://richview.ai/terms">Terms</a> and <a href="https://richview.ai/privacy">Privacy policy</a>.</p></form><div class="steps-aside"><h2>After you sign up</h2><ol><li>Create a CLI token for your agent.</li><li>Your agent publishes a report with one command.</li><li>You choose who opens it: only you, your organization, people you name, or anyone with the link.</li></ol></div><p class="ways"><span>Already have an account? <a href="/">Sign in</a></span></p></div>"#
    )
}

/// A report the caller has already found the signed-in person may open.
pub(super) struct Report<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub description: &'a str,
    /// Who can open it, as the row marks it: `private` (no mark), `org`, `public` or `you`.
    pub kind: &'a str,
    /// Whom it is shared with, or who shared it; empty when the row says neither.
    pub shared: &'a str,
    /// Whether the person may open it in the browser's editor: they hold the edit right and turned
    /// on editing in the browser, an experiment (Daniel, 29 Nov). The row still opens the report.
    pub can_edit: bool,
    pub can_share: bool,
    pub can_delete: bool,
    /// The day of the last edit, with its year only when that is not this year.
    pub updated: &'a str,
    pub version: &'a str,
    /// The bytes the version's stored files take; `None` when they could not be measured.
    pub size: Option<u64>,
    /// The report's address on the report origin, which Copy link carries.
    pub url: &'a str,
    /// A small copy of the version's share card as a `data:` URL, when one has been drawn.
    pub thumb: Option<&'a str>,
}

/// An invitation to an organization, addressed to the signed-in person.
pub(super) struct Invite<'a> {
    pub id: &'a str,
    pub organization: &'a str,
    pub inviter: &'a str,
    pub role: &'a str,
}

pub(super) struct ReportList<'a> {
    pub nav: &'a Nav<'a>,
    pub server: &'a str,
    pub rows: &'a [Report<'a>],
    /// Reports the person can open, before the filter and the search.
    pub total: usize,
    /// `all`, `mine`, `shared` or `org`.
    pub show: &'a str,
    pub query: &'a str,
    pub notice: &'a str,
    pub invites: &'a [Invite<'a>],
    /// Whether the person may publish in the current organization.
    pub can_publish: bool,
    pub usage: Option<&'a AccountUsage>,
    /// Joins whose notice mail has not gone yet: the provider's name and when, in UTC.
    pub unsent: &'a [(&'a str, &'a str)],
}

/// The alerts for joins whose notice mail could not go yet, until the mail goes.
pub(super) fn unsent_notes(unsent: &[(&str, &str)]) -> String {
    unsent
        .iter()
        .map(|(name, at)| {
            note(&format!(
                "{name} was connected on {at}. We could not mail you about it yet. If it was not you, disconnect it and change your password."
            ))
        })
        .collect()
}

fn create_organization(csrf: &str) -> String {
    format!(
        r#"<p>You’re not in an organization yet. Start your own to publish reports, or ask a colleague to invite you to theirs.</p><form class="share-form share-form--one" method="post" action="/ui/orgs"><input type="hidden" name="csrf" value="{}"><div class="field"><label for="org-name">Organization name</label><input id="org-name" name="name" required maxlength="80"></div><button type="submit">Create organization</button></form>"#,
        escape(csrf)
    )
}

/// The head of the reports page: its title, how many reports the person can open and, for someone
/// who may publish, the way to start a new one. The page renderer narrows its column by this
/// opening (`ui::LIBRARY_OPENING`).
fn library_head(list: &ReportList<'_>) -> String {
    let said = match (list.total, list.nav.org) {
        (0, Some(_)) if list.can_publish => {
            "No reports yet. What you publish is private until you share it.".to_owned()
        }
        (0, Some((_, name))) => format!(
            "No reports yet. Reports that colleagues share with {} or with you appear here.",
            escape(name)
        ),
        (0, None) => String::new(),
        (1, _) => "1 report".to_owned(),
        (count, _) => format!("{count} reports"),
    };
    let said = if said.is_empty() {
        said
    } else {
        format!("<p>{said}</p>")
    };
    let new = if list.can_publish {
        format!(
            "<a class=\"lib-new\" href=\"{}\">{}New report</a>",
            crate::server::routes::new_report_path(!list.nav.single()),
            icon("plus")
        )
    } else {
        String::new()
    };
    format!("<div class=\"lib-head\"><div><h1>Reports</h1>{said}</div>{new}</div>")
}

/// A report's picture: its small card, or the report icon where none could be drawn.
fn library_thumb(thumb: Option<&str>) -> String {
    thumb.map_or_else(
        || {
            format!(
                "<span class=\"lib__thumb lib__thumb--none\">{}</span>",
                icon("report")
            )
        },
        |src| {
            format!(
                "<img class=\"lib__thumb\" src=\"{}\" alt=\"\" width=\"104\">",
                escape(src)
            )
        },
    )
}

/// Who can open a report, as a chip. A private report is the default and carries none.
fn library_chip(kind: &str) -> String {
    let (class, glyph, label) = match kind {
        "org" => ("org", "org", "Organization"),
        "public" => ("public", "globe", "Public link"),
        "you" => ("you", "users", "Shared with you"),
        _ => return String::new(),
    };
    format!(
        "<span class=\"chip chip--{class}\">{}{label}</span>",
        icon(glyph)
    )
}

/// The facts under a report's title: the day of its last edit, its version, what it takes of the
/// organization's storage, and whom it is shared with or who shared it.
fn library_meta(row: &Report<'_>) -> String {
    let edited = (!row.updated.is_empty()).then(|| format!("Edited {}", row.updated));
    let size = row
        .size
        .map_or_else(|| "Size unavailable".to_owned(), mebibytes);
    edited
        .iter()
        .map(String::as_str)
        .chain([row.version, size.as_str(), row.shared])
        .filter(|fact| !fact.is_empty())
        .map(|fact| format!("<span>{}</span>", escape(fact)))
        .collect()
}

/// A row's menu, a details element so it opens without script. Its copy button is the docs
/// clipboard runtime's: it finds the link in the figure's hidden code, and the figure goes
/// without script.
fn library_menu(row: &Report<'_>) -> String {
    let (key, title) = (escape(row.key), escape(row.title));
    let sharing = if row.can_share {
        "Sharing and versions"
    } else {
        "Details and versions"
    };
    let edit = if row.can_edit {
        format!(
            "<a href=\"/reports/{key}/edit\">{}Edit in the browser</a>",
            icon("pencil")
        )
    } else {
        String::new()
    };
    let delete = if row.can_delete {
        format!(
            "<hr><a href=\"/reports/{key}/delete\">{}Delete…</a>",
            icon("trash")
        )
    } else {
        String::new()
    };
    format!(
        "<details class=\"lib__more\"><summary aria-label=\"More for {title}\">{}</summary><div class=\"lib__menu\"><a href=\"/r/{key}\">{}Open report</a>{edit}<figure class=\"docs-code copy-link\"><code hidden>{}</code>{}<button type=\"button\" data-copy-code aria-label=\"Copy link to {title}\">Copy link</button></figure><a href=\"/reports/{key}\">{}{sharing}</a>{delete}</div></details>",
        icon("more"),
        icon("ext"),
        escape(row.url),
        icon("link"),
        icon("share")
    )
}

/// One report of the list: the whole row opens the report, for everyone (Daniel, 29 Nov: "when you
/// click on something, I want it automatically to open"). Someone who turned on editing in the
/// browser and may edit it also gets Edit beside it; the rest of what it offers sits in its menu.
fn library_row(row: &Report<'_>) -> String {
    let key = escape(row.key);
    let edit = if row.can_edit {
        format!(
            "<a class=\"lib__edit lib__edit--act\" href=\"/reports/{key}/edit\" aria-label=\"Edit {} in the browser\">{}Edit</a>",
            escape(row.title),
            icon("pencil")
        )
    } else {
        String::new()
    };
    let about = if row.description.is_empty() {
        String::new()
    } else {
        format!("<p class=\"lib__about\">{}</p>", escape(row.description))
    };
    format!(
        "<li class=\"lib__row\">{}<div class=\"lib__text\"><h2 class=\"lib__title\"><a href=\"/r/{key}\">{}</a></h2>{about}<p class=\"lib__meta\">{}</p></div><div class=\"lib__side\">{}<span class=\"lib__edit\" aria-hidden=\"true\">{}Open</span>{edit}{}</div></li>",
        library_thumb(row.thumb),
        escape(row.title),
        library_meta(row),
        library_chip(row.kind),
        icon("ext"),
        library_menu(row)
    )
}

/// The quiet line at the foot of the list: what the organization has used of its limits.
fn library_foot(usage: &AccountUsage) -> String {
    let unit = if usage.report_limit == 1 {
        "report"
    } else {
        "reports"
    };
    format!(
        "<p class=\"lib-foot\"><span><strong>{}</strong> of {} {unit}</span><span><strong>{}</strong> of {}</span></p>",
        usage.reports,
        usage.report_limit,
        escape(&mebibytes(usage.bytes)),
        escape(&mebibytes(usage.byte_limit))
    )
}

/// The one list: the person's own reports, their organization's and those shared with them.
pub(super) fn reports(list: &ReportList<'_>) -> String {
    let nav = list.nav;
    let mut body = format!(
        "{}{}{}",
        app_chrome(nav, "reports", list.show, list.query, None),
        library_head(list),
        note(list.notice) + &unsent_notes(list.unsent)
    );
    for invite in list.invites {
        body.push_str(&format!(r#"<form class="note note--info invite" method="post" action="/ui/invitations/{}/accept"><input type="hidden" name="csrf" value="{}"><span>{} invited you to join <strong>{}</strong> as {}.</span><button type="submit">Join {}</button></form>"#, escape(invite.id), escape(nav.csrf), escape(invite.inviter), escape(invite.organization), escape(invite.role), escape(invite.organization)));
    }
    if list.total == 0 {
        match nav.org {
            None => body.push_str(&create_organization(nav.csrf)),
            Some(_) if list.can_publish => {
                let command = format!(
                    "export RICHVIEW_SERVER={}\nexport RICHVIEW_TOKEN=your-token\nrichview publish report.rmd",
                    shell_quote(list.server)
                );
                // An organization still carries the name sign-up gave it, after its owner, until
                // it is renamed; colleagues see that name, so the owner hears where it changes.
                let rename = match nav.org {
                    Some((_, name))
                        if nav.role == Some("Owner")
                            && name == crate::access::first_organization_name(nav.name) =>
                    {
                        format!(
                            "Your organization is “{}” until you rename it in <a href=\"/members#organization\">Organization settings</a>; colleagues see its name on invitations and shared reports. ",
                            escape(name)
                        )
                    }
                    _ => String::new(),
                };
                // The list's place comes first and the set-up second: someone who signs in expects
                // their reports here (Daniel, 16 Nov).
                let colleagues = if nav.single() {
                    "Share reports with people on this server from the report page."
                } else {
                    r#"<a href="/members">Invite your colleagues</a>, then share a report with them from its page."#
                };
                body.push_str(&format!(r#"<ul class="rows report-rows report-rows--none"><li><div class="main"><h2>Your reports are listed here</h2><p class="about">Each with who can open it, its versions and a link to share.</p></div><div class="acts"><a class="act" href="https://richview.ai/showcase/openai-vs-anthropic/">Open an example</a></div></li></ul><section class="first"><h2>Publish your first report</h2><ol><li><p><strong>Install RichView.</strong> The command-line tool your agent uses to write and publish reports.</p><a class="act" href="https://richview.ai/docs/install">Install RichView</a></li><li><p><strong>Create a CLI token.</strong> It lets the tool publish as you. You see it once, with the two lines that set it.</p><a class="act" href="/tokens">Create a CLI token</a></li><li><p><strong>Publish.</strong> Ask your agent to publish a report, or run:</p>{}</li></ol><p class="then">{}{colleagues}</p></section>"#, shell(&command), rename));
            }
            Some(_) => {}
        }
        return body;
    }
    // Someone who only has reports shared with them can still start an organization of their own.
    // They came to read, so the form waits behind one line; while an invitation waits above, joining
    // is the way in and the line goes.
    let start = match nav.org {
        None if list.show == "all" && list.invites.is_empty() => format!(
            "<details class=\"start-own\"><summary>Publish reports of your own</summary>{}</details>",
            create_organization(nav.csrf)
        ),
        _ => String::new(),
    };
    let query = escape(list.query);
    let filter = |id: &str, label: &str| {
        let href = match (id, list.query.is_empty()) {
            ("all", true) => "/".to_owned(),
            ("all", false) => format!("/?q={}", super::encode_value(list.query)),
            (_, true) => format!("/?show={id}"),
            (_, false) => format!("/?show={id}&q={}", super::encode_value(list.query)),
        };
        format!(
            "<a href=\"{}\"{}>{}</a>",
            escape(&href),
            if id == list.show {
                " aria-current=\"true\""
            } else {
                ""
            },
            escape(label)
        )
    };
    // The search box sits in the top bar; a search names what it looked for here.
    let searched = if list.query.is_empty() {
        String::new()
    } else {
        format!(
            "<p class=\"lib-searched\">Titles with “{query}” · <a href=\"{}\">Clear search</a></p>",
            if list.show == "all" {
                "/".to_owned()
            } else {
                format!("/?show={}", escape(list.show))
            }
        )
    };
    body.push_str(&format!(
        "<nav class=\"lib-tabs\" aria-label=\"Show\">{}{}{}{}<p class=\"lib-sort\">Newest first</p></nav>{searched}",
        filter("all", "All"),
        nav.org
            .map_or_else(String::new, |_| filter("mine", "Mine")),
        filter("shared", "Shared with me"),
        nav.org.map_or_else(String::new, |(_, name)| filter("org", name)),
    ));
    let foot = list.usage.map_or_else(String::new, library_foot);
    if list.rows.is_empty() {
        body.push_str(match (list.query.is_empty(), list.show) {
            (false, _) => "<p class=\"lib-none\">No report title matches your search.</p>",
            (true, "mine") => "<p class=\"lib-none\">You haven’t published a report here yet.</p>",
            (true, "shared") => {
                "<p class=\"lib-none\">Nobody has shared a report with you by name yet.</p>"
            }
            _ => "<p class=\"lib-none\">Nothing here yet.</p>",
        });
    } else {
        body.push_str("<ul class=\"lib\">");
        for row in list.rows {
            body.push_str(&library_row(row));
        }
        body.push_str("</ul>");
    }
    body.push_str(&foot);
    body.push_str(&start);
    body
}

/// A person named on a report.
pub(super) struct Person<'a> {
    pub email: &'a str,
    /// Shown only for a member of the report's organization.
    pub name: Option<&'a str>,
    /// `viewer` or `editor`.
    pub role: &'a str,
    pub pending: bool,
}

/// The sharing part of a report page, for someone who may change it.
pub(super) struct Sharing<'a> {
    pub owner_name: &'a str,
    pub owner_email: &'a str,
    pub people: &'a [Person<'a>],
}

pub(super) struct ReportPage<'a> {
    pub nav: &'a Nav<'a>,
    pub key: &'a str,
    pub title: &'a str,
    pub description: &'a str,
    pub owner: &'a str,
    pub organization: &'a str,
    /// `private`, `org` or `public`.
    pub visibility: &'a str,
    /// The person reaches the report because it was shared with them by name.
    pub shared_with_you: bool,
    pub url: &'a str,
    /// Version, date, newest first.
    pub versions: &'a [(String, String)],
    /// The version `url` opens.
    pub latest: &'a str,
    pub sharing: Option<Sharing<'a>>,
    pub can_delete: bool,
    /// How the person changes the report, when they may.
    pub change: Option<Change<'a>>,
    pub notice: &'a str,
}

/// How someone who may edit a report changes it: through their agent first, and in the browser
/// only once they turned that experiment on (Daniel, 29 Nov: "a backup option").
pub(super) struct Change<'a> {
    /// The report's address within its organization, which a new version keeps.
    pub slug: &'a str,
    /// The app's address, where the command line publishes.
    pub server: &'a str,
    /// Whether the person turned on editing in the browser.
    pub editing: bool,
    /// Whether the page opens on the agent's words: the bar's Change asks for them.
    pub open: bool,
}

/// What the docs say about changing a published report, which the agent's words follow.
const CHANGE_DOCS: &str = "https://richview.ai/docs/publishing#change-a-published-report";

/// Words to give a coding agent to change one published report: the shipped command line's own
/// steps, as the publishing docs give them (edit the source, raise the version, check, publish to
/// the same address).
pub(super) fn change_prompt(
    title: &str,
    url: &str,
    slug: &str,
    version: &str,
    server: &str,
) -> String {
    format!(
        "Change my RichView report “{title}” ({url}): [say what to change]. Edit the report.rmd in the folder it was published from, raise its version above {version}, run richview check on it and fix anything it flags, then publish it with: richview publish <that folder> --slug {slug}{}",
        to_server(server)
    )
}

/// Words to give a coding agent to write a new report and publish it here.
pub(super) fn new_report_prompt(server: &str) -> String {
    format!(
        "Run richview learn, then make me a report from [my data, or say what it should show]. Run richview check on it and fix anything it flags, then publish it with: richview publish <its folder>{}",
        to_server(server)
    )
}

/// The command line's server flag for this app, when the app knows its own address.
fn to_server(server: &str) -> String {
    let server = server.trim_end_matches('/');
    if server.is_empty() {
        String::new()
    } else {
        format!(" --server {server}")
    }
}

/// Words for an agent in a box with a Copy button, the docs clipboard runtime's. A flag such as
/// `--server` stays on one line, since a browser would otherwise break it after its hyphens; the
/// copied text is the same.
fn ask_agent(prompt: &str) -> String {
    let words = escape(prompt)
        .split(' ')
        .map(|word| {
            if word.starts_with("--") {
                format!("<span class=\"nb\">{word}</span>")
            } else {
                word.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    format!(
        "<div class=\"rv-report__body ask\"><figure class=\"docs-code\"><figcaption><span>Ask your agent</span><button class=\"cowork-copy\" type=\"button\" data-copy-code aria-label=\"Copy the words for your agent\">Copy</button></figcaption><pre tabindex=\"0\" aria-label=\"Words for your agent\"><code class=\"language-text\">{words}</code></pre></figure></div>"
    )
}

/// `New report` while editing in the browser is off: the agent writes the report and publishes
/// it here, in two steps, and the editor waits behind its switch.
pub(super) fn new_report_with_agent(nav: &Nav<'_>, server: &str) -> String {
    format!(
        "{}<p class=\"back\"><a href=\"/\">Reports</a></p><div class=\"page-head\"><div><h1>New report</h1><p class=\"lede\">Your agent writes the report and publishes it here. It stays private until you share it.</p></div></div><section class=\"first first--agent\"><h2>Write it with your agent</h2><ol><li><p><strong>Install RichView.</strong> The command-line tool your agent uses to write, check and publish reports.</p><a class=\"act\" href=\"https://richview.ai/docs/install\">Install RichView</a></li><li><p><strong>Ask your agent.</strong> Paste this into Claude Code, Codex, Cursor or another coding agent and say what the report should show. The first publish signs the computer in to this server.</p>{}</li></ol><p class=\"then\"><a href=\"{PUBLISH_DOCS}\">How publishing works</a></p><p class=\"then\">Prefer to start from a starter in the browser? Editing in the browser is an experiment you can turn on in <a href=\"/account#editing\">Account</a>.</p></section>",
        report_navigation(nav, "New report"),
        ask_agent(&new_report_prompt(server))
    )
}

/// The docs page that walks through publishing from the command line.
const PUBLISH_DOCS: &str = "https://richview.ai/docs/publishing#publish-to-the-hosted-server";

/// How the notice begins that an editor address shows a person whose editing is off.
pub(super) const EDITING_OFF: &str = "Editing in the browser is off.";

/// The experiment's tag, beside whatever opens the editor.
const EXPERIMENTAL: &str = "<span class=\"exp\">Experimental</span>";

/// A report's way to change: the words for the agent that wrote it, and the editor only for
/// someone who turned it on.
fn change_section(page: &ReportPage<'_>, change: &Change<'_>) -> String {
    let key = escape(page.key);
    let prompt = change_prompt(
        page.title,
        page.url,
        change.slug,
        page.latest,
        change.server,
    );
    let browser = if change.editing {
        format!(
            "<p class=\"change__browser\"><a class=\"docs-button docs-button--secondary\" href=\"/reports/{key}/edit\">{}Edit in the browser</a>{EXPERIMENTAL}</p>",
            icon("pencil")
        )
    } else if page.notice.starts_with(EDITING_OFF) {
        // The notice above already says editing is off and where it is turned on.
        String::new()
    } else {
        "<p class=\"change__browser change__browser--off\">Editing in the browser is an experiment you can turn on in <a href=\"/account#editing\">Account</a>.</p>".to_owned()
    };
    // Folded until asked for: the bar's Change opens it (`?show=change`), as does a notice that
    // editing is off, which points here.
    let open = change.open || page.notice.starts_with(EDITING_OFF);
    format!(
        "<details class=\"fold change\" id=\"change\"{}><summary><span class=\"fold__title\">Change this report</span><span class=\"fold__now\">Ask your agent. It publishes a new version at the same link.</span></summary><div class=\"fold__body\"><p>In the folder the report was published from, paste this into Claude Code, Codex, Cursor or another coding agent and say what to change. <a href=\"{CHANGE_DOCS}\">How changing a report works</a></p>{}{browser}</div></details>",
        if open { " open" } else { "" },
        ask_agent(&prompt)
    )
}

/// A folded part of a report's page: its name and its current state on one line, the controls
/// that change it under the line (Daniel, 4 Dec: the page was "too tedious"; what a reader needs
/// first is the report, its link and who can open it).
fn fold(id: &str, title: &str, now: &str, open: bool, body: &str) -> String {
    format!(
        "<details class=\"fold\" id=\"{id}\"{}><summary><span class=\"fold__title\">{title}</span><span class=\"fold__now\">{now}</span></summary><div class=\"fold__body\">{body}</div></details>",
        if open { " open" } else { "" }
    )
}

/// Who can open a report, as one badge: the class suffix and the words.
fn visibility_badge(kind: &str, organization: &str) -> String {
    let label = match kind {
        "org" => escape(organization),
        "public" => "Public link".to_owned(),
        "you" => "Shared with you".to_owned(),
        _ => "Private".to_owned(),
    };
    let kind = match kind {
        "org" | "public" | "you" => kind,
        _ => "private",
    };
    let glyph = match kind {
        "org" => "org",
        "public" => "globe",
        "you" => "inbox",
        _ => "lock",
    };
    format!(
        "<span class=\"vis vis--{kind}\">{}{label}</span>",
        icon(glyph)
    )
}

fn people_count(count: usize) -> String {
    match count {
        0 => "Not shared with anyone".to_owned(),
        1 => "Shared with 1 person".to_owned(),
        n => format!("Shared with {n} people"),
    }
}

/// One report: its link, who can open it, the people it is shared with, its versions and its removal.
pub(super) fn report(page: &ReportPage<'_>) -> String {
    let key = escape(page.key);
    let csrf = escape(page.nav.csrf);
    let organization = escape(page.organization);
    let date = page
        .versions
        .iter()
        .find(|(version, _)| version == page.latest)
        .map(|(_, date)| format!(" · {}", escape(date)))
        .unwrap_or_default();
    let (badge, who) = match &page.sharing {
        Some(sharing) => (
            visibility_badge(page.visibility, page.organization),
            format!(
                "<span>{}</span><span>{}{}</span>",
                match page.visibility {
                    "org" => format!("Every member of {organization}"),
                    "public" => "Anyone with the link".to_owned(),
                    _ => people_count(sharing.people.len()),
                },
                escape(page.owner),
                and_organization(sharing.owner_name, page.organization)
            ),
        ),
        None => (
            visibility_badge(
                if page.shared_with_you {
                    "you"
                } else {
                    page.visibility
                },
                page.organization,
            ),
            format!(
                "<span>By {}{}</span>",
                escape(page.owner),
                and_organization(page.owner, page.organization)
            ),
        ),
    };
    let description = if page.description.is_empty() {
        String::new()
    } else {
        format!("<p class=\"lede\">{}</p>", escape(page.description))
    };
    let url = escape(page.url);
    let edit = match &page.change {
        Some(Change { editing: true, .. }) => format!(
            "<a class=\"docs-button docs-button--secondary\" href=\"/reports/{key}/edit\">{}Edit</a>",
            icon("pencil")
        ),
        _ => String::new(),
    };
    let mut body = format!(
        "{}<p class=\"back\"><a href=\"/\">Reports</a></p><div class=\"page-head report-head\"><div><h1>{}</h1>{description}<p class=\"state\">{badge}{who}<span>v{}{date}</span></p><div class=\"address\"><a class=\"docs-button\" href=\"/r/{key}\">Open report</a>{edit}<input class=\"url\" readonly value=\"{url}\" aria-label=\"Link to this report\"><figure class=\"docs-code copy-link\"><code hidden>{url}</code><button class=\"act\" type=\"button\" data-copy-code aria-label=\"Copy link to this report\">Copy link</button></figure></div></div></div>{}",
        report_navigation(page.nav, page.title),
        escape(page.title),
        escape(page.latest),
        note(page.notice),
    );
    if let Some(change) = &page.change {
        body.push_str(&change_section(page, change));
    }
    if let Some(sharing) = &page.sharing {
        let way = |value: &str, label: &str, text: &str, button: &str, class: &str| {
            let now = page.visibility == value;
            format!(
                "<div class=\"open-way open-way--{value}{}\"{}>{}<p>{text}</p><div class=\"way-foot\">{}</div></div>",
                if now { " is-now" } else { "" },
                if now { " aria-current=\"true\"" } else { "" },
                visibility_badge(value, label),
                if now {
                    "<span class=\"now\">Current setting</span>".to_owned()
                } else {
                    format!(
                        "<button class=\"docs-button {class}\" type=\"submit\" name=\"visibility\" value=\"{value}\">{button}</button>"
                    )
                }
            )
        };
        // After a change to who can open it or to the people, both stay open to show the result.
        let acted = !page.notice.is_empty() && !page.notice.starts_with(EDITING_OFF);
        let now = match page.visibility {
            "org" => format!("Every member of {organization}"),
            "public" => "Anyone with the link".to_owned(),
            _ => format!("Only you, the admins of {organization} and the people you name"),
        };
        let ways = format!(
            "<p>One of three. A change takes effect at once, and you can change it back.</p><form class=\"open-ways\" method=\"post\" action=\"/ui/share/{key}\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\">{}{}{}</form>",
            way(
                "private",
                page.organization,
                &format!(
                    "Only the owner, the owners and admins of {organization}, and the people named below."
                ),
                "Make private",
                "docs-button--secondary",
            ),
            way(
                "org",
                page.organization,
                &format!(
                    "Every member of {organization} can open it. Nobody outside can, unless you name them below."
                ),
                &format!("Share with {organization}"),
                "docs-button--secondary",
            ),
            way(
                "public",
                page.organization,
                "<strong>Anyone with the link can open the report without signing in, read the original Markdown and save a copy.</strong> Use it only for a report that holds nothing private.",
                "Make public",
                "docs-button--danger",
            ),
        );
        body.push_str(&fold("open", "Who can open it", &now, acted, &ways));
        let group = |who: &str, why: &str, can: &str| {
            format!(
                "<li><div class=\"who\"><strong>{who}</strong><span class=\"quiet\">{why}</span></div><div class=\"cells\">{can}</div><div class=\"acts\"></div></li>"
            )
        };
        let (audience, delivery) = if page.nav.single() {
            (
                "Enter the email of someone with an account on this server.".to_owned(),
                "After saving, send them the report link.",
            )
        } else {
            (
                format!("Name someone to give them this report, inside or outside {organization}."),
                "They get a mail with a link to the report. Someone without an account sets one up from that link and sees this report only.",
            )
        };
        let mut people = format!(
            "<p>{audience}</p><form class=\"share-form\" method=\"post\" action=\"/ui/reports/{key}/people\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><div class=\"field\"><label for=\"share-email\">Email</label><input id=\"share-email\" type=\"email\" name=\"email\" required autocomplete=\"off\"></div><div class=\"field\"><label for=\"share-role\">Can</label><select id=\"share-role\" name=\"role\"><option value=\"viewer\">Read</option><option value=\"editor\">Read and publish versions</option></select></div><button type=\"submit\">Share</button><p class=\"hint\">{delivery}</p></form><ul class=\"rows rows--3\"><li><div class=\"who\"><strong>{}</strong> <span class=\"tag\">Owner</span><span class=\"quiet\">{}</span></div><div class=\"cells\">Everything</div><div class=\"acts\"></div></li>{}",
            escape(sharing.owner_name),
            escape(sharing.owner_email),
            group(
                &format!("Owners and admins of {organization}"),
                "Organization",
                "Everything"
            ),
        );
        if page.visibility != "private" {
            people.push_str(&group(
                &format!("Every member of {organization}"),
                "Organization",
                "Read",
            ));
        }
        if page.visibility == "public" {
            people.push_str(&group("Anyone with the link", "Public link", "Read"));
        }
        // The notice after sharing names the address first; that person's row says what happens next.
        let notice = page.notice.to_lowercase();
        for person in sharing.people {
            let email = escape(person.email);
            let who = person.name.map_or_else(
                || format!("<strong>{email}</strong>"),
                |name| {
                    format!(
                        "<strong>{}</strong><span class=\"quiet\">{email}</span>",
                        escape(name)
                    )
                },
            );
            let just_shared = !page.nav.single()
                && notice.starts_with(&format!("shared with {}.", person.email.to_lowercase()))
                && !notice.contains("could not be sent");
            people.push_str(&format!(
                "<li{}><div class=\"who\">{who}</div><div class=\"cells\">{}{}</div><div class=\"acts\"><form method=\"post\" action=\"/ui/reports/{key}/people/remove\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><input type=\"hidden\" name=\"email\" value=\"{email}\"><button class=\"act--danger\" type=\"submit\" aria-label=\"Remove {email}\">Remove</button></form></div>{}</li>",
                if just_shared { " class=\"is-new\"" } else { "" },
                if person.role == "editor" {
                    "Read and publish versions"
                } else {
                    "Read"
                },
                if person.pending {
                    " <span class=\"tag\">Invited, not opened yet</span>"
                } else {
                    ""
                },
                if just_shared {
                    format!(
                        "<p class=\"row-said\">We’re sending {email} a mail with a link. Until they open it, they show here as invited.</p>"
                    )
                } else {
                    String::new()
                }
            ));
        }
        people.push_str("</ul>");
        let named = match sharing.people.len() {
            0 => "Nobody named yet".to_owned(),
            1 => "1 person named".to_owned(),
            n => format!("{n} people named"),
        };
        body.push_str(&fold("people", "People", &named, acted, &people));
    }
    let mut versions = String::from("<ul class=\"rows rows--3 narrow\">");
    for (version, date) in page.versions {
        let v = escape(version);
        versions.push_str(&format!(
            "<li><div class=\"who\"><strong>v{v}</strong>{}</div><div class=\"cells\">{}</div><div class=\"acts\"><a class=\"act\" href=\"/r/{key}/v/{v}\" aria-label=\"Open version {v}\">Open</a></div></li>",
            if version == page.latest {
                " <span class=\"tag\">Latest</span>"
            } else {
                ""
            },
            escape(date)
        ));
    }
    versions.push_str("</ul>");
    let count = match page.versions.len() {
        1 => "1 version".to_owned(),
        n => format!("{n} versions"),
    };
    body.push_str(&fold(
        "versions",
        "Versions",
        &format!("Latest v{}{date} · {count}", escape(page.latest)),
        false,
        &versions,
    ));
    if page.can_delete {
        let versions = match page.versions.len() {
            1 => "its one version".to_owned(),
            2 => "both versions".to_owned(),
            n if n < 50 => format!("all {n} versions"),
            _ => "every version".to_owned(),
        };
        body.push_str(&format!(
            "<section class=\"danger-zone\"><div><h2>Delete this report</h2><p>Removes {versions} and ends everyone’s access. The address is never used again.</p></div><a class=\"docs-button docs-button--danger\" href=\"/reports/{key}/delete\">Delete report…</a></section>"
        ));
    }
    body
}

pub(super) struct Member<'a> {
    pub person: &'a str,
    pub name: &'a str,
    pub email: &'a str,
    /// `owner`, `admin`, `author` or `reader`.
    pub role: &'a str,
    pub me: bool,
    /// Whether the person looking may change this member's role or remove them.
    pub manageable: bool,
    /// The day they joined.
    pub joined: &'a str,
    /// How many of the organization's reports they own: shown to owners and admins only.
    pub reports: Option<usize>,
}

pub(super) struct PendingInvite<'a> {
    pub id: &'a str,
    pub email: &'a str,
    pub role: &'a str,
    pub inviter: &'a str,
    pub expires: &'a str,
}

pub(super) struct MembersPage<'a> {
    pub nav: &'a Nav<'a>,
    pub members: &'a [Member<'a>],
    /// Empty unless the person looking is an owner or admin.
    pub invites: &'a [PendingInvite<'a>],
    pub manager: bool,
    pub owner: bool,
    /// The roles the person looking may give, highest first.
    pub roles: &'a [&'a str],
    pub notice: &'a str,
    /// The organization's usage, for those who may publish there.
    pub usage: Option<&'a AccountUsage>,
    /// Who takes the person's reports if they leave: the longest-standing other owner. `None`
    /// when they are its only owner, who cannot leave.
    pub heir: Option<&'a str>,
    /// How many of the organization's reports the person looking owns, when known.
    pub own_reports: Option<usize>,
}

pub(super) fn role_label(role: &str) -> &'static str {
    match role {
        "owner" => "Owner",
        "admin" => "Admin",
        "author" => "Author",
        _ => "Reader",
    }
}

/// What a role can do, after its name in a role menu.
fn role_detail(role: &str) -> &'static str {
    match role {
        "owner" => "Everything, including other owners",
        "admin" => "Manages members and every report",
        "author" => "Publishes reports and shares them",
        _ => "Opens what is shared",
    }
}

/// What a role can do, as a sentence under the invitation's role choice.
fn role_sentence(role: &str, organization: &str) -> String {
    match role {
        "owner" => "Owners can do everything, including managing other owners.".to_owned(),
        "admin" => "Admins manage members, invitations and every report.".to_owned(),
        "author" => "Authors publish reports and choose who opens them.".to_owned(),
        _ => format!("Readers open the reports shared with them or with {organization}."),
    }
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// A person's initials in a circle, as the rail shows the person signed in.
fn avatar(name: &str, me: bool) -> String {
    format!(
        "<span class=\"avatar{}\" aria-hidden=\"true\">{}</span>",
        if me { " avatar--me" } else { "" },
        escape(&initials(name))
    )
}

/// A menu that works without script: a details element whose summary is the trigger. While it is
/// open the summary's backdrop covers the page, so a click anywhere closes it; on a phone the menu
/// is a sheet at the bottom of the screen.
fn menu(class: &str, trigger: &str, label: &str, body: &str) -> String {
    format!(
        "<details class=\"pick{class}\"><summary class=\"pick__btn\"{label}>{trigger}</summary>{body}</details>"
    )
}

/// A member's role as a chip whose menu lists the roles the person looking may give; one click on
/// another posts the same `role` field the server reads.
fn role_menu(org: &str, csrf: &str, member: &Member<'_>, roles: &[&str]) -> String {
    let name = escape(member.name);
    let items: String = roles
        .iter()
        .rev()
        .map(|role| {
            let now = *role == member.role;
            format!(
                "<button class=\"pick__item\" type=\"submit\" name=\"role\" value=\"{role}\" aria-pressed=\"{now}\">{}<span><strong>{}</strong><span>{}</span></span></button>",
                icon("check"),
                role_label(role),
                role_detail(role)
            )
        })
        .collect();
    menu(
        "",
        &format!(
            "<span class=\"vh\">Role of {name}: </span>{}{}",
            role_label(member.role),
            icon("chev")
        ),
        "",
        &format!(
            "<form class=\"pick__menu\" method=\"post\" action=\"/ui/orgs/{org}/members/{}/role\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><p class=\"pick__head\">Role of <strong>{name}</strong></p>{items}</form>",
            escape(member.person)
        ),
    )
}

/// A destructive step behind a confirmation that says what happens: the summary opens it, and
/// again closes it.
fn confirm(class: &str, open: &str, close: &str, said: &str, form: &str) -> String {
    format!(
        "<details class=\"confirm{class}\"><summary><span class=\"confirm__open\">{open}</span><span class=\"confirm__close\">{close}</span></summary><div class=\"confirm__body\"><p>{said}</p>{form}</div></details>"
    )
}

/// The role choice of an invitation form, the first role chosen, and what each role may do.
fn invite_roles(roles: &[&str], organization: &str) -> (String, String) {
    let segments = roles
        .iter()
        .enumerate()
        .map(|(at, role)| {
            format!(
                "<input type=\"radio\" id=\"invite-role-{role}\" name=\"role\" value=\"{role}\"{} aria-describedby=\"invite-says-{role}\"><label for=\"invite-role-{role}\">{}</label>",
                if at == 0 { " checked" } else { "" },
                role_label(role)
            )
        })
        .collect();
    let says = roles
        .iter()
        .map(|role| {
            format!(
                "<span id=\"invite-says-{role}\" data-role=\"{role}\">{}</span>",
                role_sentence(role, organization)
            )
        })
        .collect();
    (segments, says)
}

fn invite_bar(page: &MembersPage<'_>, org: &str, csrf: &str, organization: &str) -> String {
    let roles: Vec<&str> = page.roles.iter().rev().copied().collect();
    let (segments, says) = invite_roles(&roles, organization);
    format!(
        "<form class=\"invite\" id=\"invite\" method=\"post\" action=\"/ui/orgs/{org}/invitations\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><div class=\"field invite__email\"><label for=\"invite-email\">Invite by email</label><input id=\"invite-email\" type=\"email\" name=\"email\" required autocomplete=\"off\" inputmode=\"email\" placeholder=\"name@company.com\"></div><fieldset class=\"invite__role\"><legend>Role</legend><div class=\"seg\">{segments}</div></fieldset><button class=\"docs-button\" type=\"submit\">Send invitation</button><p class=\"invite__says\">{says} They get a mail whose link works once within 24 hours; the invitation stays open for a week.</p></form>"
    )
}

/// One person on a single server's People and roles page.
pub(super) struct LocalPerson<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub email: &'a str,
    /// `admin`, `author` or `reader`.
    pub role: &'a str,
    pub disabled: bool,
    pub me: bool,
    /// The day their account was created.
    pub joined: &'a str,
    /// Their CLI tokens: id and name.
    pub tokens: &'a [(String, String)],
}

/// An invitation to a single server that nobody has accepted yet.
pub(super) struct Invited<'a> {
    pub email: &'a str,
    pub role: &'a str,
    /// Whole hours until it expires, rounded up.
    pub hours: u64,
}

/// One event of the audit trail in the words the page shows.
pub(super) struct AuditLine {
    /// The stored timestamp, which the page script shows in the reader's own time zone.
    pub time: String,
    /// The same moment in words, in UTC.
    pub when: String,
    pub who: String,
    /// The person's email, shown on hover. Empty for a caller who is not a person.
    pub email: String,
    /// What happened, in words, after the name of who did it.
    pub what: String,
}

pub(super) struct PeoplePage<'a> {
    pub csrf: &'a str,
    pub organization: &'a str,
    pub notice: &'a str,
    /// Whether the invitation form is open.
    pub inviting: bool,
    /// Whether the server can mail an invitation.
    pub mail: bool,
    pub people: &'a [LocalPerson<'a>],
    pub invited: &'a [Invited<'a>],
    pub audit: &'a [AuditLine],
}

/// The roles a single server's administrator gives, least first.
const SINGLE_ROLES: [&str; 3] = ["reader", "author", "admin"];

/// An entry of a menu with what it does underneath.
fn menu_entry(attributes: &str, label: &str, said: &str) -> String {
    format!(
        "<button class=\"pick__item pick__item--plain\" type=\"submit\"{attributes}><span>{label}<span>{said}</span></span></button>"
    )
}

/// What an administrator may do to one other person: one menu, the destructive step last and
/// behind a confirmation.
fn person_menu(person: &LocalPerson<'_>, hidden: &str) -> String {
    let (id, name, email) = (escape(person.id), escape(person.name), escape(person.email));
    let roles: String = SINGLE_ROLES
        .iter()
        .rev()
        .map(|role| {
            format!(
                "<button class=\"pick__item\" type=\"submit\" name=\"role\" value=\"{role}\" aria-pressed=\"{}\">{}<span><strong>{}</strong><span>{}</span></span></button>",
                *role == person.role,
                icon("check"),
                role_label(role),
                role_detail(role)
            )
        })
        .collect();
    let standing = if person.disabled {
        menu_entry(
            " name=\"action\" value=\"enable\"",
            "Enable",
            "They can sign in again.",
        )
    } else {
        menu_entry(
            " name=\"action\" value=\"disable\"",
            "Disable",
            "Signs them out and blocks sign-in until you enable them.",
        )
    };
    let link = if person.disabled {
        String::new()
    } else {
        format!(
            "<form method=\"post\" action=\"/ui/governance/users/{id}/sign-in-link\">{hidden}{}</form>",
            menu_entry(
                "",
                "Send a new sign-in link",
                "They choose a new password. Their sessions and CLI tokens end only when they do.",
            )
        )
    };
    let tokens: String = person
        .tokens
        .iter()
        .map(|(token, label)| {
            format!(
                "<form method=\"post\" action=\"/ui/governance/users/{id}/tokens/{}/revoke\">{hidden}{}</form>",
                escape(token),
                menu_entry(
                    "",
                    "Revoke CLI token",
                    &format!("{}. Whatever publishes with it stops at once.", escape(label)),
                )
            )
        })
        .collect();
    let remove = confirm(
        " confirm--item",
        "Remove…",
        &format!("Keep {name}"),
        &format!(
            "{name} can no longer sign in, and their CLI tokens stop working. Their reports stay, owned by the server."
        ),
        &format!(
            "<form method=\"post\" action=\"/ui/governance/users/{id}/delete\">{hidden}<button class=\"docs-button docs-button--danger-solid\" type=\"submit\">Remove {name}</button></form>"
        ),
    );
    menu(
        " pick--more",
        &icon("more"),
        &format!(" aria-label=\"More for {name}\""),
        &format!(
            "<div class=\"pick__menu\"><p class=\"pick__head\"><strong>{name}</strong> {email}</p><form method=\"post\" action=\"/ui/governance/users/{id}\">{hidden}<input type=\"hidden\" name=\"action\" value=\"role\">{roles}</form><form method=\"post\" action=\"/ui/governance/users/{id}\">{hidden}{standing}</form>{link}{tokens}{remove}</div>"
        ),
    )
}

/// An open invitation's menu. The link itself is kept only as a digest, so copying it again
/// makes a new one.
fn invited_menu(invite: &Invited<'_>, left: &str, hidden: &str) -> String {
    let email = escape(invite.email);
    menu(
        " pick--more",
        &icon("more"),
        &format!(" aria-label=\"More for the invitation to {email}\""),
        &format!(
            "<div class=\"pick__menu\"><p class=\"pick__head\"><strong>{email}</strong> {left}</p><form method=\"post\" action=\"/ui/governance/users\">{hidden}<input type=\"hidden\" name=\"email\" value=\"{email}\"><input type=\"hidden\" name=\"role\" value=\"{}\">{}</form><form method=\"post\" action=\"/ui/governance/invitations/withdraw\">{hidden}<input type=\"hidden\" name=\"email\" value=\"{email}\"><button class=\"pick__item pick__item--plain pick__item--danger\" type=\"submit\">Withdraw</button></form></div>",
            escape(invite.role),
            menu_entry(
                "",
                "Copy link again",
                "Makes a new link. The one you sent stops working.",
            )
        ),
    )
}

fn audit_trail(lines: &[AuditLine]) -> String {
    let mut body = String::from(
        "<section class=\"audit\" aria-labelledby=\"audit-title\"><h2 id=\"audit-title\">Audit trail</h2>",
    );
    if lines.is_empty() {
        body.push_str("<p>Nothing has happened yet.</p>");
    } else {
        body.push_str("<ul class=\"rows\">");
        for line in lines {
            let who = if line.email.is_empty() {
                format!("<strong>{}</strong>", escape(&line.who))
            } else {
                format!(
                    "<strong title=\"{}\">{}</strong>",
                    escape(&line.email),
                    escape(&line.who)
                )
            };
            body.push_str(&format!(
                "<li><div class=\"who\">{who}<span class=\"quiet\">{}</span></div><div class=\"cells\"><time datetime=\"{}\" data-local-time>{}</time></div></li>",
                escape(&line.what),
                escape(&line.time),
                escape(&line.when)
            ));
        }
        body.push_str("</ul>");
    }
    body.push_str("</section>");
    body
}

/// The people of a single server, its open invitations and its audit trail, without the
/// app's chrome. One filled button: inviting people, or sending the invitation once its form
/// is open.
pub(super) fn people(page: &PeoplePage<'_>) -> String {
    let csrf = escape(page.csrf);
    let organization = escape(page.organization);
    let hidden = format!("<input type=\"hidden\" name=\"csrf\" value=\"{csrf}\">");
    let mut lede = format!(
        "{} in {organization}",
        plural(page.people.len(), "person", "people")
    );
    if !page.invited.is_empty() {
        lede.push_str(&format!(
            " · {} open",
            plural(page.invited.len(), "invitation", "invitations")
        ));
    }
    let action = if page.inviting {
        "<a class=\"docs-button docs-button--secondary\" href=\"/governance\">Cancel</a>"
    } else {
        "<a class=\"docs-button\" href=\"/governance?invite=1\">Invite people</a>"
    };
    let mut body = format!(
        "<div class=\"members\"><div class=\"page-head\"><div><h1>People and roles</h1><p class=\"lede\">{lede}</p></div>{action}</div>{}<div class=\"people\">",
        note(page.notice)
    );
    if page.inviting {
        let (segments, says) = invite_roles(&SINGLE_ROLES, &organization);
        let mail = if page.mail {
            "<label class=\"invite__mail\"><input type=\"checkbox\" name=\"mail\" value=\"yes\"> Email the invitation</label>"
        } else {
            ""
        };
        body.push_str(&format!(
            "<form class=\"invite\" id=\"invite\" method=\"post\" action=\"/ui/governance/users\">{hidden}<div class=\"field invite__email\"><label for=\"invite-email\">Invite by email</label><input id=\"invite-email\" type=\"email\" name=\"email\" required autocomplete=\"off\" inputmode=\"email\" placeholder=\"name@company.com\"></div><fieldset class=\"invite__role\"><legend>Role</legend><div class=\"seg\">{segments}</div></fieldset><button class=\"docs-button\" type=\"submit\">Create invitation link</button><p class=\"invite__says\">{says} You get a link to send them yourself. It works once, within 24 hours.</p>{mail}</form>"
        ));
    }
    body.push_str("<table class=\"people-table people-table--single\"><thead><tr><th scope=\"col\">Name</th><th scope=\"col\" class=\"p-role\">Role</th><th scope=\"col\" class=\"p-standing\">Standing</th><th scope=\"col\" class=\"p-joined\">Joined</th><th scope=\"col\" class=\"p-acts\"><span class=\"vh\">Actions</span></th></tr></thead><tbody>");
    for person in page.people {
        let more = if person.me {
            String::new()
        } else {
            person_menu(person, &hidden)
        };
        body.push_str(&format!(
            "<tr{}><td class=\"p-who\"><div>{}<div><strong>{}</strong>{}<span class=\"p-mail\">{}</span><span class=\"p-meta\">{}</span></div></div></td><td class=\"p-role\"><span class=\"p-role-text\">{}</span></td><td class=\"p-standing\">{}</td><td class=\"p-joined\">{}</td><td class=\"p-acts\">{more}</td></tr>",
            if person.me { " class=\"is-me\"" } else { "" },
            avatar(person.name, person.me),
            escape(person.name),
            if person.me { " <span class=\"tag\">You</span>" } else { "" },
            escape(person.email),
            if person.disabled { "Disabled" } else { "" },
            role_label(person.role),
            if person.disabled { "Disabled" } else { "Active" },
            escape(person.joined)
        ));
    }
    body.push_str("</tbody>");
    if !page.invited.is_empty() {
        body.push_str(&format!(
            "<tbody class=\"p-invited\"><tr class=\"p-group\"><th scope=\"rowgroup\" colspan=\"5\">Invited <span>{}</span></th></tr>",
            page.invited.len()
        ));
        for invite in page.invited {
            let left = if invite.hours <= 1 {
                "Expires within the hour".to_owned()
            } else {
                format!("Expires in {} h", invite.hours)
            };
            body.push_str(&format!(
                "<tr class=\"p-open\"><td class=\"p-who\"><div><span class=\"avatar avatar--invite\" aria-hidden=\"true\">{}</span><div><strong>{}</strong><span class=\"p-mail\">{left}</span></div></div></td><td class=\"p-role\"><span class=\"p-role-text\">{}</span></td><td class=\"p-standing\"></td><td class=\"p-joined\"></td><td class=\"p-acts\">{}</td></tr>",
                icon("mail"),
                escape(invite.email),
                role_label(invite.role),
                invited_menu(invite, &left, &hidden)
            ));
        }
        body.push_str("</tbody>");
    }
    body.push_str("</table></div>");
    body.push_str(&audit_trail(page.audit));
    body.push_str("</div>");
    body
}

/// The people of the current organization, its open invitations and its settings.
pub(super) fn members(page: &MembersPage<'_>) -> String {
    let nav = page.nav;
    let csrf = escape(nav.csrf);
    let Some((org, name)) = nav.org else {
        return format!(
            "{}<h1>Members</h1>{}{}",
            navigation(nav, "members"),
            note(page.notice),
            create_organization(nav.csrf)
        );
    };
    let org = escape(org);
    let organization = escape(name);
    let mut lede = format!(
        "{} of {organization}",
        plural(page.members.len(), "member", "members")
    );
    if !page.invites.is_empty() {
        lede.push_str(&format!(
            " · {} open",
            plural(page.invites.len(), "invitation", "invitations")
        ));
    }
    let mut body = format!(
        "{}<div class=\"members\"><div class=\"page-head\"><div><h1>Members</h1><p class=\"lede\">{lede}</p></div><a class=\"docs-button docs-button--secondary to-settings\" href=\"#organization\">{}<span>Organization settings</span></a></div>{}<div class=\"people\">",
        navigation(nav, "members"),
        icon("org"),
        note(page.notice)
    );
    if page.manager {
        body.push_str(&invite_bar(page, &org, &csrf, &organization));
    }
    // Only owners and admins act on a row, so only they get the report counts and the actions.
    let columns = if page.manager { 5 } else { 3 };
    body.push_str(&format!(
        "<table class=\"people-table\"><thead><tr><th scope=\"col\">Name</th><th scope=\"col\" class=\"p-role\">Role</th>{}<th scope=\"col\" class=\"p-joined\">Joined</th>{}</tr></thead><tbody>",
        if page.manager {
            "<th scope=\"col\" class=\"p-num\">Reports</th>"
        } else {
            ""
        },
        if page.manager {
            "<th scope=\"col\" class=\"p-acts\"><span class=\"vh\">Actions</span></th>"
        } else {
            ""
        }
    ));
    for member in page.members {
        let member_name = escape(member.name);
        let email = escape(member.email);
        let joined = escape(member.joined);
        let role = if member.manageable {
            role_menu(&org, &csrf, member, page.roles)
        } else {
            format!(
                "<span class=\"p-role-text\">{}</span>",
                role_label(member.role)
            )
        };
        let meta = [
            member
                .reports
                .map(|count| plural(count, "report", "reports")),
            (!member.joined.is_empty()).then(|| format!("joined {joined}")),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
        let more = if member.manageable && !member.me {
            let passes = match member.reports {
                Some(0) | None => String::new(),
                Some(count) => {
                    format!(" Their {} pass to you.", plural(count, "report", "reports"))
                }
            };
            menu(
                " pick--more",
                &icon("more"),
                &format!(" aria-label=\"More for {member_name}\""),
                &format!(
                    "<div class=\"pick__menu\"><p class=\"pick__head\"><strong>{member_name}</strong> {email}</p>{}</div>",
                    confirm(
                        " confirm--item",
                        &format!("Remove from {organization}…"),
                        &format!("Keep {member_name}"),
                        &format!(
                            "{member_name} loses access to {organization} at once.{passes} Their CLI tokens for {organization} stop working."
                        ),
                        &format!(
                            "<form method=\"post\" action=\"/ui/orgs/{org}/members/{}/remove\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><button class=\"docs-button docs-button--danger-solid\" type=\"submit\">Remove {member_name}</button></form>",
                            escape(member.person)
                        )
                    )
                ),
            )
        } else {
            String::new()
        };
        body.push_str(&format!(
            "<tr{}><td class=\"p-who\"><div>{}<div><strong>{member_name}</strong>{}<span class=\"p-mail\">{email}</span><span class=\"p-meta\">{meta}</span></div></div></td><td class=\"p-role\">{role}</td>{}<td class=\"p-joined\">{joined}</td>{}</tr>",
            if member.me { " class=\"is-me\"" } else { "" },
            avatar(member.name, member.me),
            if member.me { " <span class=\"tag\">You</span>" } else { "" },
            member
                .reports
                .map_or_else(String::new, |count| format!("<td class=\"p-num\">{count}</td>")),
            if page.manager {
                format!("<td class=\"p-acts\">{more}</td>")
            } else {
                String::new()
            }
        ));
    }
    if page.manager && page.members.len() == 1 && page.invites.is_empty() {
        body.push_str(&format!(
            "<tr class=\"p-alone\"><td colspan=\"{columns}\">Just you so far. Invite a colleague to share reports with them, or to let them publish to {organization}.</td></tr>"
        ));
    }
    body.push_str("</tbody>");
    if !page.invites.is_empty() {
        // The notice after inviting names the address; that row is marked as the new one.
        let notice = page.notice.to_lowercase();
        body.push_str(&format!(
            "<tbody class=\"p-invited\"><tr class=\"p-group\"><th scope=\"rowgroup\" colspan=\"{columns}\">Invited <span>{}</span></th></tr>",
            page.invites.len()
        ));
        for invite in page.invites {
            let id = escape(invite.id);
            let email = escape(invite.email);
            let address = invite.email.to_lowercase();
            let new = (notice.starts_with(&format!("invited {address}."))
                || notice.starts_with(&format!("invited {address} again.")))
                && !notice.contains("could not be sent");
            let again = |class: &str| {
                format!(
                    "<form method=\"post\" action=\"/ui/orgs/{org}/invitations/{id}/resend\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><button class=\"{class}\" type=\"submit\" aria-label=\"Send the invitation to {email} again\">Send again</button></form>"
                )
            };
            let cancel = |class: &str, label: &str| {
                format!(
                    "<form method=\"post\" action=\"/ui/orgs/{org}/invitations/{id}/cancel\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><button class=\"{class}\" type=\"submit\" aria-label=\"Cancel the invitation to {email}\">{label}</button></form>"
                )
            };
            body.push_str(&format!(
                "<tr class=\"p-invite{}\"><td class=\"p-who\"><div><span class=\"avatar avatar--invite\" aria-hidden=\"true\">{}</span><div><strong>{email}</strong><span class=\"p-mail\">Invited by {} · open until {}</span></div></div></td><td class=\"p-role\"><span class=\"p-role-text\">{}</span></td>{}<td class=\"p-joined\"></td><td class=\"p-acts\"><div class=\"acts p-inline\">{}{}</div>{}</td></tr>",
                if new { " is-new" } else { "" },
                icon("mail"),
                escape(invite.inviter),
                escape(invite.expires),
                role_label(invite.role),
                if page.manager { "<td class=\"p-num\"></td>" } else { "" },
                again("act"),
                cancel("act act--quiet-danger", "Cancel"),
                menu(
                    " pick--more",
                    &icon("more"),
                    &format!(" aria-label=\"More for the invitation to {email}\""),
                    &format!(
                        "<div class=\"pick__menu\"><p class=\"pick__head\"><strong>{email}</strong> Open until {}</p>{}{}</div>",
                        escape(invite.expires),
                        again("pick__item pick__item--plain"),
                        cancel("pick__item pick__item--plain pick__item--danger", "Cancel invitation")
                    ),
                )
            ));
        }
        body.push_str("</tbody>");
    }
    body.push_str("</table>");
    if !page.manager {
        body.push_str("<p class=\"roles-key\"><strong>Reader</strong> opens what is shared. <strong>Author</strong> publishes reports. <strong>Admin</strong> manages members and every report. <strong>Owner</strong> does everything, including other owners.</p>");
    }
    body.push_str("</div>");
    body.push_str(&organization_settings(
        page,
        &org,
        &csrf,
        &organization,
        name,
    ));
    body.push_str("</div>");
    body
}

/// Where the hosted service's organizations ask for more room than their limits (Daniel, 29 Nov:
/// "if you need more space, just ping me"). Only the hosted service shows usage, so only it says this.
const MORE_ROOM: &str = "daniel@richview.ai";

/// The organization's own settings, one click from its people: its name, its usage and leaving it.
fn organization_settings(
    page: &MembersPage<'_>,
    org: &str,
    csrf: &str,
    organization: &str,
    raw_name: &str,
) -> String {
    let name = if page.owner {
        format!(
            "<form class=\"setting__form\" method=\"post\" action=\"/ui/orgs/{org}/name\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><label class=\"vh\" for=\"org-name\">Organization name</label><input id=\"org-name\" name=\"name\" required maxlength=\"80\" value=\"{}\"><button class=\"docs-button docs-button--secondary\" type=\"submit\">Rename</button></form>",
            escape(raw_name)
        )
    } else {
        format!("<p class=\"setting__value\">{organization}</p>")
    };
    let usage = page.usage.map_or_else(String::new, |usage| {
        format!(
            "<div class=\"setting\"><div class=\"setting__about\"><h3>Usage</h3><p>Every member’s reports count toward the organization’s limits.</p><p class=\"setting__ask\">Need more space? Write to <a href=\"mailto:{MORE_ROOM}\">{MORE_ROOM}</a>.</p></div>{}</div>",
            meters(usage)
        )
    });
    let leave = match page.heir {
        None => "<p class=\"setting__value setting__value--quiet\">You’re its only owner. Make someone else an owner first, then you can leave.</p>".to_owned(),
        Some(heir) => {
            let passes = match page.own_reports {
                Some(0) | None => String::new(),
                Some(count) => format!(
                    " Your {} pass to {}.",
                    plural(count, "report", "reports"),
                    escape(heir)
                ),
            };
            confirm(
                " confirm--inline",
                &format!("Leave {organization}…"),
                "Stay",
                &format!(
                    "You lose access to {organization}’s reports at once.{passes} Your CLI tokens for {organization} stop working."
                ),
                &format!(
                    "<form method=\"post\" action=\"/ui/orgs/{org}/members/{}/remove\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><button class=\"docs-button docs-button--danger-solid\" type=\"submit\">Leave {organization}</button></form>",
                    escape(&me_person(page))
                ),
            )
        }
    };
    format!(
        "<section class=\"org-settings\" id=\"organization\" aria-labelledby=\"organization-title\"><h2 id=\"organization-title\">Organization</h2><div class=\"settings\"><div class=\"setting\"><div class=\"setting__about\"><h3>Name</h3><p>Shown in the rail, on invitations and on the reports you share.</p></div>{name}</div>{usage}<div class=\"setting setting--danger\"><div class=\"setting__about\"><h3>Leave {organization}</h3><p>Someone can invite you again later.</p></div>{leave}</div></div></section>"
    )
}

fn me_person(page: &MembersPage<'_>) -> String {
    page.members
        .iter()
        .find(|member| member.me)
        .map_or_else(String::new, |member| member.person.to_owned())
}

/// Usage as the mark's bars, as the organization's settings show it.
fn meters(usage: &AccountUsage) -> String {
    let (used, report_limit) = (usage.reports, usage.report_limit);
    let storage = escape(&mebibytes(usage.bytes));
    let limit = escape(&mebibytes(usage.byte_limit));
    let percent = if usage.byte_limit == 0 {
        0
    } else {
        ((usage.bytes as u128 * 100 / usage.byte_limit as u128).min(100)) as u64
    };
    format!(
        r#"<p class="usage"><span>Reports <strong>{used} of {report_limit}</strong></span><progress max="{report_limit}" value="{used}" aria-label="Reports used">{used} of {report_limit}</progress><span>Storage <strong>{storage} of {limit}</strong></span><progress max="100" value="{percent}" aria-label="Storage used">{storage} of {limit}</progress></p>"#
    )
}

/// What an invitation link opens. `token` is validated by the link handler; GET spends nothing.
pub(super) struct InvitePage<'a> {
    pub token: &'a str,
    pub inviter: &'a str,
    pub inviter_email: &'a str,
    pub organization: &'a str,
    /// The membership role in a sentence, for an invitation to the organization.
    pub role: Option<&'a str>,
    /// The report's title, for a shared report.
    pub report: Option<&'a str>,
    pub account_exists: bool,
    pub submitted_name: &'a str,
    pub error: &'a str,
    /// The providers the invited person may accept with instead of a password.
    pub offers: &'a [Offer],
}

/// What an invitation opens and who sent it, for the ink side beside its form, in place of the
/// flagship's card: the page renderer lifts it out of the body (`ui::INVITE_OPENING`). It repeats
/// what the lede says, so assistive technology reads the lede alone.
fn invitation_card(page: &InvitePage<'_>) -> String {
    let (verb, kind, glyph, name, from) = match page.report {
        Some(report) => (
            "shared a report with you",
            "Report",
            "report",
            report,
            (!same_name(page.inviter, page.organization)).then_some(page.organization),
        ),
        None => (
            "invited you to join",
            "Organization",
            "org",
            page.organization,
            None,
        ),
    };
    let from = from.map_or_else(String::new, |org| {
        format!(
            "<p class=\"auth-invite__org\">{}{}</p>",
            icon("org"),
            escape(org)
        )
    });
    format!(
        "<figure class=\"auth-invite\" aria-hidden=\"true\"><p class=\"auth-invite__from\"><span class=\"auth-invite__avatar\">{}</span><span><strong>{}</strong><span>{verb}</span></span></p><p class=\"auth-invite__kind\">{}{kind}</p><p class=\"auth-invite__title\">{}</p>{from}</figure>",
        escape(&initials(page.inviter)),
        escape(page.inviter),
        icon(glyph),
        escape(name)
    )
}

pub(super) fn accept_invite(page: &InvitePage<'_>) -> String {
    let card = invitation_card(page);
    let organization = escape(page.organization);
    let (title, sentence, action, button, hint) = match (page.report, page.role) {
        (Some(report), _) => (
            "Open the shared report".to_owned(),
            format!(
                "{} ({}) shared <strong>{}</strong>{} with you.",
                escape(page.inviter),
                escape(page.inviter_email),
                escape(report),
                if same_name(page.inviter, page.organization) {
                    String::new()
                } else {
                    format!(" from {organization}")
                }
            ),
            "open the report",
            "Create account and open the report",
            true,
        ),
        (None, role) => (
            format!("Join {organization}"),
            format!(
                "{} ({}) invited you to join {organization} on RichView as {}.",
                escape(page.inviter),
                escape(page.inviter_email),
                escape(role.unwrap_or("a member"))
            ),
            "join",
            "Create account and join",
            false,
        ),
    };
    let token = escape(page.token);
    let notice = note(page.error);
    let name_value = if page.submitted_name.is_empty() {
        String::new()
    } else {
        format!(r#" value="{}""#, escape(page.submitted_name))
    };
    // An existing account does not take a provider through its invitation: its owner signs in and
    // connects one on the Account page.
    let providers = if page.account_exists {
        String::new()
    } else {
        provider_forms(page.offers, page.token)
    };
    if page.account_exists {
        return format!(
            r#"{card}<div class="cowork-auth"><h1>{title}</h1><p class="lede">{sentence}</p><form class="panel" method="post" action="/ui/link/{token}"><button type="submit">Accept and sign in</button><p class="fine">You already have a RichView account for this address. Accept, then sign in as usual.</p></form>{providers}</div>"#
        );
    }
    // One terms line, at the foot: under the provider buttons when they are offered.
    let terms = if providers.is_empty() {
        r#"<p class="fine">By creating an account, you agree to the <a href="https://richview.ai/terms">Terms</a> and <a href="https://richview.ai/privacy">Privacy policy</a>.</p>"#
    } else {
        ""
    };
    let hint = if hint {
        format!(r#"<p class="hint">Set up your account to {action}.</p>"#)
    } else {
        String::new()
    };
    format!(
        r#"{card}<div class="cowork-auth"><h1>{title}</h1><p class="lede">{sentence}</p>{hint}{notice}<form class="panel" method="post" action="/ui/link/{token}"><div class="field"><label for="name">Name</label><input id="name" name="name" required autocomplete="name"{name_value}></div><div class="field"><label for="password">Password</label><input id="password" type="password" name="password" required minlength="12" autocomplete="new-password" aria-describedby="password-hint"><p class="hint" id="password-hint">At least 12 characters.</p></div><div class="field"><label for="password-confirm">Confirm password</label><input id="password-confirm" type="password" name="password_confirm" required minlength="12" autocomplete="new-password"></div><button type="submit">{button}</button>{terms}</form>{providers}</div>"#
    )
}

pub(super) fn sign_in(notice: &str, next: Option<&str>, offers: &[Offer]) -> String {
    sign_in_form(notice, next, offers, true, false)
}

pub(super) fn sign_in_form(
    notice: &str,
    next: Option<&str>,
    offers: &[Offer],
    hosted: bool,
    oidc: bool,
) -> String {
    let forgot = if hosted {
        r#"<a class="field__aside" href="/forgot">Forgot password?</a>"#
    } else {
        ""
    };
    let signup = if hosted {
        r#"<p class="ways"><span>New to RichView? <a href="/sign-up">Create account</a></span></p>"#
    } else {
        ""
    };
    let sso = if oidc {
        let query = next.map_or_else(String::new, |next| {
            format!("?next={}", super::encode_value(next))
        });
        format!(
            r#"<p><a class="act" href="/oidc/sign-in{query}">Sign in with your organization</a></p>"#
        )
    } else {
        String::new()
    };
    let providers = provider_links(offers, "Continue", next);
    let next = next.map_or_else(String::new, |value| {
        format!(
            r#"<input type="hidden" name="next" value="{}">"#,
            escape(value)
        )
    });
    format!(
        r#"<div class="cowork-auth"><h1>Sign in to RichView</h1>{}{}{providers}{sso}<form class="panel" method="post" action="/ui/sign-in">{next}<div class="field"><label for="email">Email</label><input id="email" type="email" name="email" required autocomplete="username"></div><div class="field field--password"><label for="password">Password</label><input id="password" type="password" name="password" required autocomplete="current-password">{forgot}</div><button type="submit">Sign in</button></form>{signup}</div>"#,
        // Someone sent here to open a report needs the reason, not the author's pitch.
        if notice == "Sign in to open this report."
            || notice.starts_with("Accepted. Sign in to open")
        {
            ""
        } else {
            r#"<p class="lede">Open the reports your agent published and choose who reads them.</p>"#
        },
        note(notice)
    )
}

pub(super) fn check_mail(manual: bool, sender: Option<&str>) -> String {
    let message = if manual {
        "We’ll send a link to your inbox. In these first days we send links by hand, so it can take a few hours. If nothing arrives, look in your junk or spam folder too.".to_owned()
    } else {
        let from = sender.map_or_else(String::new, |address| {
            format!(" The mail is from {}.", escape(address))
        });
        format!(
            "We sent a link to your inbox.{from} If nothing arrives within a few minutes, look in your junk or spam folder too."
        )
    };
    format!(
        r#"<div class="cowork-auth"><h1>Check your mail</h1><p class="lede">{message}</p><p class="ways"><a href="/">Back to sign in</a></p></div>"#
    )
}

pub(super) fn forgot() -> String {
    r#"<div class="cowork-auth"><h1>Reset password</h1><p class="lede">Enter your email and we’ll send you a link if we can help.</p><form class="panel" method="post" action="/ui/forgot"><div class="field"><label for="email">Email</label><input id="email" type="email" name="email" required autocomplete="email"></div><button type="submit">Send reset link</button></form><p class="ways"><a href="/">Back to sign in</a></p></div>"#.to_owned()
}

/// A provider connected to the account a reset link is for.
pub(super) struct Keep {
    pub slug: &'static str,
    pub name: &'static str,
    pub label: String,
}

/// The reset page's question about each connected provider, every box unticked: a reset
/// disconnects what the person does not tick.
fn keep_boxes(keeps: &[Keep]) -> String {
    if keeps.is_empty() {
        return String::new();
    }
    let boxes: String = keeps
        .iter()
        .map(|keep| {
            format!(
                "<p><label class=\"check\"><input type=\"checkbox\" name=\"keep_{}\" value=\"1\"> Keep {} ({}) connected</label></p>",
                keep.slug,
                escape(keep.name),
                escape(&keep.label)
            )
        })
        .collect();
    format!(
        "<fieldset class=\"field keep-boxes\"><legend>Connected sign-ins</legend><p class=\"hint\">Saving a password disconnects every account below that you leave unticked. Tick only the ones you still trust.</p>{boxes}</fieldset>"
    )
}

/// The link is inspected without consuming it.
pub(super) fn complete_link(token: &str, signup: bool, keeps: &[Keep]) -> String {
    complete_link_with_error(token, signup, "", "", keeps)
}

pub(super) fn complete_link_with_error(
    token: &str,
    signup: bool,
    name: &str,
    error: &str,
    keeps: &[Keep],
) -> String {
    let keeps = keep_boxes(keeps);
    let token = escape(token);
    let notice = note(error);
    let name_value = if name.is_empty() {
        String::new()
    } else {
        format!(r#" value="{}""#, escape(name))
    };
    if signup {
        format!(
            r#"<div class="cowork-auth"><h1>Set up your account</h1><p class="lede">Your address is confirmed. Add your name and choose a password.</p>{notice}<form class="panel" method="post" action="/ui/link/{token}"><div class="field"><label for="name">Name</label><input id="name" name="name" required autocomplete="name"{name_value}></div><div class="field"><label for="password">Password</label><input id="password" type="password" name="password" required minlength="12" autocomplete="new-password" aria-describedby="password-hint"><p class="hint" id="password-hint">At least 12 characters.</p></div><div class="field"><label for="password-confirm">Confirm password</label><input id="password-confirm" type="password" name="password_confirm" required minlength="12" autocomplete="new-password"></div><button type="submit">Create account</button></form></div>"#
        )
    } else {
        format!(
            r#"<div class="cowork-auth"><h1>Choose a new password</h1>{notice}<form class="panel" method="post" action="/ui/link/{token}"><div class="field"><label for="password">Password</label><input id="password" type="password" name="password" required minlength="12" autocomplete="new-password" aria-describedby="password-hint"><p class="hint" id="password-hint">At least 12 characters.</p></div><div class="field"><label for="password-confirm">Confirm password</label><input id="password-confirm" type="password" name="password_confirm" required minlength="12" autocomplete="new-password"></div>{keeps}<button type="submit">Save password</button></form></div>"#
        )
    }
}

pub(super) fn expired_link() -> String {
    r#"<div class="cowork-auth"><h1>Link expired or already used</h1><p class="lede">Request a new link to continue. For an invitation, ask the person who invited you to send it again, or sign in if you have an account: it is waiting on your reports page.</p><p class="cowork-actions"><a class="docs-button" href="/">Sign in</a></p><p class="ways"><a href="/sign-up">Create an account</a><a href="/forgot">Reset password</a></p></div>"#.to_owned()
}

pub(super) fn signups_paused() -> String {
    r#"<div class="cowork-auth"><h1>Sign-ups are paused</h1><p class="lede">We can’t create new accounts right now. Please try again later.</p><p class="ways"><a href="/">Sign in</a></p></div>"#.to_owned()
}

pub(super) fn suspended(nav: &Nav<'_>) -> String {
    format!(
        "{}<div class=\"cowork-text\"><h1>Account unavailable</h1><p>This organization is suspended. <a href=\"https://richview.ai/impressum\">Contact RichView</a> for help.</p></div>",
        navigation(nav, "reports")
    )
}

pub(super) struct Token<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub created: &'a str,
}

/// What the page that confirms a command-line sign-in shows.
pub(super) enum CliSignIn<'a> {
    /// No code yet, or one nothing waits under: ask for it, saying why when asked again.
    Ask {
        problem: Option<&'a str>,
    },
    /// A sign-in waits under this code; `computer` is the command line's own name for itself.
    Confirm {
        code: &'a str,
        computer: &'a str,
    },
    Allowed {
        computer: &'a str,
    },
    Cancelled,
    /// A command line on this computer's loopback asks to sign in as the person; the page is
    /// reached by an address no secret is in. Its fields go back with the answer.
    Authorize {
        request: &'a crate::access::CliAuthRequest,
    },
    /// The address was not one a command line of this version makes, or the answer could not be
    /// given. Nothing was sent to the command line.
    Refused {
        problem: &'a str,
    },
}

/// The page where a signed-in person confirms the code their command line shows. Its address
/// carries the short code only, which is no credential.
pub(super) fn cli_sign_in(nav: &Nav<'_>, state: &CliSignIn<'_>) -> String {
    let csrf = escape(nav.csrf);
    let organization = escape(nav.org.map_or("your organization", |(_, name)| name));
    let body = match state {
        CliSignIn::Ask { problem } => format!(
            "<div class=\"page-head\"><div><h1>Sign in the command line</h1><p class=\"lede\">Enter the code your terminal shows.</p></div></div>{}<form class=\"share-form share-form--one\" method=\"get\" action=\"/cli\"><div class=\"field\"><label for=\"cli-code\">Code</label><input id=\"cli-code\" name=\"code\" required autocomplete=\"off\" autocapitalize=\"characters\" spellcheck=\"false\" placeholder=\"XXXX-XXXX\"></div><button type=\"submit\">Continue</button></form>",
            problem.map_or_else(String::new, |text| format!(
                "<p class=\"note note--error\" role=\"alert\">{}</p>",
                escape(text)
            ))
        ),
        CliSignIn::Confirm { code, computer } => {
            let code = escape(code);
            // The organization the person saw is the one that answers; if their session works in
            // another by the time they press Allow, nothing is signed in.
            let org = escape(nav.org.map_or("", |(code, _)| code));
            let computer = if computer.is_empty() {
                String::new()
            } else {
                format!(
                    "<li>It names its computer as <strong>{}</strong>.</li>",
                    escape(computer)
                )
            };
            format!(
                "<div class=\"page-head\"><div><h1>Let this command line publish as you?</h1><p class=\"lede\">Check that your terminal shows this code.</p></div></div><p class=\"cli-code\"><code>{code}</code></p><ul class=\"cli-facts\">{computer}<li>It will publish to <strong>{organization}</strong> with your role there, until you sign it out or revoke it on <a href=\"/tokens\">CLI tokens</a>.</li></ul><p class=\"note note--info\">Allow only if you started this yourself. If someone sent you this link, cancel.</p><div class=\"cli-acts\"><form method=\"post\" action=\"/ui/cli\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><input type=\"hidden\" name=\"code\" value=\"{code}\"><input type=\"hidden\" name=\"org\" value=\"{org}\"><input type=\"hidden\" name=\"decision\" value=\"allow\"><button type=\"submit\">Allow</button></form><form method=\"post\" action=\"/ui/cli\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><input type=\"hidden\" name=\"code\" value=\"{code}\"><input type=\"hidden\" name=\"org\" value=\"{org}\"><input type=\"hidden\" name=\"decision\" value=\"cancel\"><button class=\"docs-button docs-button--secondary\" type=\"submit\">Cancel</button></form></div>"
            )
        }
        CliSignIn::Allowed { computer } => {
            let token = if computer.is_empty() {
                "Command line".to_owned()
            } else {
                format!("Command line on {}", escape(computer))
            };
            format!(
                "<div class=\"page-head\"><div><h1>The command line is signed in</h1><p class=\"lede\">Return to your terminal; it carries on by itself. It can now publish as you to <strong>{organization}</strong>.</p></div></div><p>To end it, run <code>richview logout</code> there, or revoke “{token}” on <a href=\"/tokens\">CLI tokens</a>.</p><p><a href=\"/\">Go to your reports</a></p>"
            )
        }
        CliSignIn::Cancelled => "<div class=\"page-head\"><div><h1>Cancelled</h1><p class=\"lede\">Nothing was signed in.</p></div></div><p><a href=\"/\">Go to your reports</a></p>".to_owned(),
        CliSignIn::Authorize { request } => {
            let account = format!("{} ({})", nav.name, nav.email);
            let computer = if request.computer.is_empty() {
                "A command line on a computer that did not give its name".to_owned()
            } else {
                format!("RichView on <strong>{}</strong>", escape(&request.computer))
            };
            let field = |name: &str, value: &str| {
                format!(
                    "<input type=\"hidden\" name=\"{name}\" value=\"{}\">",
                    escape(value)
                )
            };
            // The organization the person saw is the one that answers; if their session works in
            // another by the time they press Allow, nothing is signed in.
            let hidden = format!(
                "<input type=\"hidden\" name=\"csrf\" value=\"{csrf}\">{}{}{}{}{}",
                field("redirect_uri", &request.redirect_uri),
                field("state", &request.state),
                field("code_challenge", &request.challenge),
                field("computer", &request.computer),
                field("org", nav.org.map_or("", |(code, _)| code))
            );
            let check = escape(&request.check_code());
            format!(
                "<div class=\"page-head\"><div><h1>Let this command line publish as you?</h1><p class=\"lede\">{computer} is asking to sign in to your account.</p></div></div><p class=\"cli-code\"><code>{check}</code></p><ul class=\"cli-facts\"><li>You are signed in as <strong>{}</strong>.</li><li>It will publish to <strong>{organization}</strong> with your role there, until you sign it out or revoke it on <a href=\"/tokens\">CLI tokens</a>.</li></ul><p class=\"note note--info\">Allow only if your terminal shows this code. If it does not, or someone sent you this link, cancel.</p><div class=\"cli-acts\"><form method=\"post\" action=\"/ui/cli/authorize\">{hidden}<input type=\"hidden\" name=\"decision\" value=\"allow\"><button type=\"submit\">Allow</button></form><form method=\"post\" action=\"/ui/cli/authorize\">{hidden}<input type=\"hidden\" name=\"decision\" value=\"cancel\"><button class=\"docs-button docs-button--secondary\" type=\"submit\">Cancel</button></form></div>",
                escape(&account)
            )
        }
        CliSignIn::Refused { problem } => format!(
            "<div class=\"page-head\"><div><h1>This sign-in cannot be finished</h1><p class=\"lede\">{}</p></div></div><p><a href=\"/\">Go to your reports</a></p>",
            escape(problem)
        ),
    };
    format!("{}{body}", navigation(nav, "tokens"))
}

/// Only the response to token creation receives `secret`; it must never be stored in a URL.
pub(super) fn tokens(
    nav: &Nav<'_>,
    server: &str,
    rows: &[Token<'_>],
    secret: Option<&str>,
) -> String {
    let csrf = escape(nav.csrf);
    let mut body = format!(
        "{}<div class=\"page-head\"><div><h1>CLI tokens</h1><p class=\"lede\">A token lets the RichView command line, and your agent through it, publish to your organization with your role there.</p></div></div>",
        navigation(nav, "tokens")
    );
    if let Some(secret) = secret {
        let command = format!(
            "export RICHVIEW_SERVER={}\nexport RICHVIEW_TOKEN={}",
            shell_quote(server),
            shell_quote(secret)
        );
        body.push_str(&format!("<div class=\"token-ready\"><p class=\"note note--ok\" role=\"status\">Copy this setup command now. The token will not be shown again.</p>{}<p class=\"next\">Then run <code>richview publish report.rmd</code>, or ask your agent to publish.</p></div>", shell(&command)));
    }
    body.push_str(&format!("<section><h2>New token</h2><form class=\"share-form share-form--one\" method=\"post\" action=\"/ui/tokens\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><div class=\"field\"><label for=\"token-name\">Token name</label><input id=\"token-name\" name=\"name\" required aria-describedby=\"token-name-hint\"><p class=\"hint\" id=\"token-name-hint\">Name it after where it runs, such as “laptop” or “CI”.</p></div><button type=\"submit\">Create token</button></form></section><section><h2>Your tokens</h2>"));
    if rows.is_empty() {
        body.push_str("<p>No tokens yet. Create one to publish from the command line.</p>");
    } else {
        body.push_str("<p>Revoking a token stops everything that publishes with it, at once.</p><ul class=\"rows rows--3\">");
        for row in rows {
            let name = escape(row.name);
            body.push_str(&format!("<li><div class=\"who\"><strong>{name}</strong></div><div class=\"cells\">Created {}</div><div class=\"acts\"><form method=\"post\" action=\"/ui/tokens/{}/revoke\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><button class=\"act--danger\" type=\"submit\" aria-label=\"Revoke {name}\">Revoke</button></form></div></li>", escape(row.created), escape(row.id)));
        }
        body.push_str("</ul>");
    }
    body.push_str("</section>");
    body
}

pub(super) struct AccountUsage {
    pub reports: usize,
    pub report_limit: u64,
    pub bytes: u64,
    pub byte_limit: u64,
}

fn mebibytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 MiB".into();
    }
    let value = bytes as f64 / (1024.0 * 1024.0);
    if value < 0.05 {
        "<0.1 MiB".into()
    } else if bytes.is_multiple_of(1024 * 1024) {
        format!("{} MiB", bytes / (1024 * 1024))
    } else {
        format!("{value:.1} MiB")
    }
}

/// One provider on the Account page: whether it is connected, as what and since when.
pub(super) struct Connection<'a> {
    pub slug: &'a str,
    pub name: &'a str,
    /// What the connection is called and when it was made; `None` when it is not connected.
    pub connected: Option<(&'a str, &'a str)>,
}

/// How the person can sign in, on a server that offers providers.
pub(super) struct SignInOptions<'a> {
    pub has_password: bool,
    pub rows: Vec<Connection<'a>>,
    /// Joins whose notice mail has not gone yet: the provider's name and when, in UTC.
    pub unsent: Vec<(&'a str, &'a str)>,
}

fn sign_in_section(nav: &Nav<'_>, options: &SignInOptions<'_>) -> String {
    let csrf = escape(nav.csrf);
    // Without a password, the only connected provider is the only way in: the server refuses to
    // remove it, so the page does not offer to.
    let last_way_in = !options.has_password
        && options
            .rows
            .iter()
            .filter(|row| row.connected.is_some())
            .count()
            <= 1;
    let rows: String = options
        .rows
        .iter()
        .map(|row| {
            let (what, action) = match row.connected {
                Some((label, since)) if last_way_in => {
                    return format!(
                        "<li><div class=\"who\">{}<strong>{}</strong><span>{}</span></div><div class=\"cells\">Connected {}</div><p class=\"row-note\">Your only way to sign in. Set a password or connect another account to disconnect it.</p></li>",
                        logo(row.slug),
                        escape(row.name),
                        escape(label),
                        escape(since)
                    );
                }
                Some((label, since)) => (
                    format!(
                        "<div class=\"who\">{}<strong>{}</strong><span>{}</span></div><div class=\"cells\">Connected {}</div>",
                        logo(row.slug),
                        escape(row.name),
                        escape(label),
                        escape(since)
                    ),
                    format!(
                        "<form method=\"post\" action=\"/ui/connections/{}/disconnect\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><button class=\"act--danger\" type=\"submit\" aria-label=\"Disconnect {}\">Disconnect</button></form>",
                        row.slug,
                        escape(row.name)
                    ),
                ),
                None => (
                    format!(
                        "<div class=\"who\">{}<strong>{}</strong></div><div class=\"cells\">Not connected</div>",
                        logo(row.slug),
                        escape(row.name)
                    ),
                    format!(
                        "<form method=\"post\" action=\"/sign-in/{}/connect\"><input type=\"hidden\" name=\"csrf\" value=\"{csrf}\"><button class=\"act\" type=\"submit\" aria-label=\"Connect {}\">Connect</button></form>",
                        row.slug,
                        escape(row.name)
                    ),
                ),
            };
            format!("<li>{what}<div class=\"acts\">{action}</div></li>")
        })
        .collect();
    format!(
        "<section class=\"narrow\"><h2>Sign-in</h2><p>Sign in with your password or with an account you connect here. Disconnecting one never removes your RichView account.</p><ul class=\"rows rows--3\">{rows}</ul></section>"
    )
}

/// What the Account page shows beyond the person's name, address and sign-in.
#[derive(Clone, Copy, Default)]
pub(super) struct AccountExtras {
    /// A link to the staff access history.
    pub staff_history: bool,
    /// Editing reports in the browser is switched on.
    pub editing: bool,
    /// Seconds left of the person's verification for a deletion, when they verified.
    pub deletion_verified_for: Option<u64>,
}

pub(super) fn account(
    nav: &Nav<'_>,
    email: &str,
    usage: Option<&AccountUsage>,
    sign_in: Option<&SignInOptions<'_>>,
    notice: &str,
    extras: AccountExtras,
) -> String {
    let history = if extras.staff_history {
        "<p><a href=\"/account?view=staff-access\">Staff access history</a></p>"
    } else {
        ""
    };
    let usage = usage.map_or_else(
        || "<p>Usage is temporarily unavailable. Try again later.</p>".to_owned(),
        |usage| {
            let organization = escape(nav.org.map_or("your organization", |(_, name)| name));
            let used = escape(&mebibytes(usage.bytes));
            let limit = escape(&mebibytes(usage.byte_limit));
            let percent = if usage.byte_limit == 0 { 0 } else { (((u128::from(usage.bytes) * 100 + u128::from(usage.byte_limit) / 2) / u128::from(usage.byte_limit)).min(100)) as u64 };
            format!("<p>Usage of {organization}: {} of {} reports · {used} of {limit}</p><p class=\"usage\"><span>Reports <strong>{} of {}</strong></span><progress max=\"{}\" value=\"{}\" aria-label=\"Reports used\">{} of {}</progress><span>Storage <strong>{used} of {limit}</strong></span><progress max=\"100\" value=\"{percent}\" aria-label=\"Storage used\">{used} of {limit}</progress></p>", usage.reports, usage.report_limit, usage.reports, usage.report_limit, usage.report_limit, usage.reports, usage.reports, usage.report_limit)
        },
    );
    // A person who signs in with a provider may have no password yet: the reset link sets one.
    let password = if sign_in.is_some_and(|options| !options.has_password) {
        "Not set · <a href=\"/forgot\">Set a password</a>"
    } else {
        "<a href=\"/forgot\">Change password</a>"
    };
    let providers = sign_in.map_or_else(String::new, |options| sign_in_section(nav, options));
    // A join whose notice mail could not go yet is told here instead, until the mail goes.
    let unsent = unsent_notes(
        sign_in
            .map(|options| options.unsent.as_slice())
            .unwrap_or_default(),
    );
    let notice = format!("{}{unsent}", note(notice));
    format!(
        "{}<div class=\"page-head\"><div><h1>Account</h1></div></div>{notice}<dl class=\"facts narrow\"><dt>Name</dt><dd>{}</dd><dt>Email</dt><dd>{}</dd><dt>Password</dt><dd>{password}</dd></dl>{history}{providers}{}<section class=\"narrow\"><h2>Usage</h2>{usage}</section>{}",
        navigation(nav, "account"),
        escape(nav.name),
        escape(email),
        editing_switch(nav.csrf, extras.editing),
        super::hosted_deletion_pages::hub(extras.deletion_verified_for)
    )
}

/// The switch for editing reports in the browser: an experiment, off until the person turns it
/// on (Daniel, 29 Nov: "by default you should just open the report"). It is a form, so it works
/// without script, and its button says what it is now and what pressing it does.
pub(super) fn editing_switch(csrf: &str, on: bool) -> String {
    let (now, next) = if on { ("On", "off") } else { ("Off", "on") };
    format!(
        "<section class=\"narrow editing\" id=\"editing\"><h2 id=\"editing-title\">Edit in the browser {EXPERIMENTAL}</h2><form class=\"editing__form\" method=\"post\" action=\"/ui/account/editing\"><input type=\"hidden\" name=\"csrf\" value=\"{}\"><p id=\"editing-about\">A source editor beside the report, for a quick fix to a report you may change. It is a backup: your agent stays the way to write and change reports. While it is off, reports open as reports and nothing offers the editor.</p><button class=\"switch\" type=\"submit\" name=\"editing\" value=\"{next}\" role=\"switch\" aria-checked=\"{on}\" aria-labelledby=\"editing-title\" aria-describedby=\"editing-about\"><span class=\"switch__track\" aria-hidden=\"true\"></span><span class=\"switch__now\">{now}</span></button></form></section>",
        escape(csrf)
    )
}

/// The key is supplied by an authorized report lookup, not an unvalidated path.
pub(super) fn delete_confirmation(nav: &Nav<'_>, key: &str, title: &str) -> String {
    let key = escape(key);
    let csrf = nav.csrf;
    format!(
        "{}<div class=\"cowork-auth cowork-confirm\"><h1>Delete report?</h1><p class=\"lede\">Delete <strong>{}</strong> and all its versions? This cannot be undone.</p><ul class=\"destroys\"><li>Every version is removed.</li><li>Everyone it is shared with loses access, and its link stops working.</li><li>The address is never used again.</li></ul><form class=\"cowork-actions\" method=\"post\" action=\"/ui/reports/{key}/delete\"><input type=\"hidden\" name=\"csrf\" value=\"{}\"><button class=\"docs-button docs-button--danger-solid\" type=\"submit\">Delete report</button><a class=\"docs-button docs-button--secondary\" href=\"/reports/{key}\">Keep it</a></form></div>",
        report_navigation(nav, title),
        escape(title),
        escape(csrf)
    )
}

#[cfg(test)]
fn test_nav<'a>(name: &'a str, csrf: &'a str) -> Nav<'a> {
    Nav {
        name,
        email: "alex@example.test",
        csrf,
        org: Some(("ab123456", "Acme")),
        role: Some("Owner"),
        orgs: &[],
    }
}

#[cfg(test)]
mod command_tests {
    use super::*;

    #[test]
    fn token_setup_quotes_shell_values_and_escapes_html() {
        let nav = test_nav("Alex", "csrf");
        let html = tokens(&nav, "https://example.test", &[], Some("abc'<script>"));
        assert!(html.contains(
            "RICHVIEW_SERVER=<wbr><span class=\"shell-value\">&#39;https://example.test&#39;"
        ));
        assert!(html.contains("abc&#39;\\&#39;&#39;&lt;script&gt;"));
        assert!(!html.contains("<script>"));
        assert!(!tokens(&nav, "https://example.test", &[], None).contains("abc"));
    }
}

#[cfg(test)]
mod report_tests {
    use super::*;

    fn list<'a>(nav: &'a Nav<'a>, rows: &'a [Report<'a>], total: usize) -> ReportList<'a> {
        ReportList {
            nav,
            server: "https://app.example",
            rows,
            total,
            show: "all",
            query: "",
            notice: "",
            invites: &[],
            can_publish: true,
            usage: None,
            unsent: &[],
        }
    }

    #[test]
    fn empty_reports_put_the_list_first_then_install_token_publish_and_inviting() {
        let nav = test_nav("Alex", "csrf");
        let html = reports(&list(&nav, &[], 0));
        let listed = html.find("Your reports are listed here").unwrap();
        let install = html.find("https://richview.ai/docs/install").unwrap();
        let token = html.find("Create a CLI token").unwrap();
        let publish = html.find("publish a report").unwrap();
        let invite = html.find("Invite your colleagues").unwrap();
        assert!(listed < install && install < token && token < publish && publish < invite);
    }

    #[test]
    fn a_first_reports_page_names_the_organizations_sign_up_name_and_where_it_changes() {
        let named = crate::access::first_organization_name("Alex");
        let nav = Nav {
            org: Some(("ab123456", &named)),
            ..test_nav("Alex", "csrf")
        };
        let html = reports(&list(&nav, &[], 0));
        assert!(html.contains("Your organization is “Alex’s organization” until you rename it in <a href=\"/members#organization\">Organization settings</a>"));
        // Once renamed, or for someone who cannot rename it, the line goes.
        assert!(!reports(&list(&test_nav("Alex", "csrf"), &[], 0)).contains("until you rename it"));
        let author = Nav {
            role: Some("Author"),
            ..nav
        };
        assert!(!reports(&list(&author, &[], 0)).contains("until you rename it"));
    }

    #[test]
    fn empty_states_say_what_to_do_next_for_each_person() {
        let nav = test_nav("Alex", "csrf");
        let mut reader = list(&nav, &[], 0);
        reader.can_publish = false;
        let html = reports(&reader);
        assert!(html.contains("Reports that colleagues share with Acme or with you appear here."));
        assert!(!html.contains("Create a CLI token"));
        assert!(!html.contains("Your reports are listed here"));
        let alone = Nav {
            org: None,
            ..test_nav("Alex", "csrf")
        };
        let html = reports(&list(&alone, &[], 0));
        assert!(html.contains("action=\"/ui/orgs\""));
        assert!(html.contains("Create organization"));
        let mut searched = list(&nav, &[], 3);
        searched.query = "q<3";
        let html = reports(&searched);
        assert!(html.contains("No report title matches your search."));
        assert!(html.contains("value=\"q&lt;3\""));
    }

    #[test]
    fn a_reader_outside_any_organization_is_offered_one_only_behind_a_line_and_not_while_invited() {
        let alone = Nav {
            org: None,
            ..test_nav("Eve", "csrf")
        };
        let rows = [Report {
            key: "ab123456/report",
            title: "Revenue",
            description: "",
            kind: "you",
            shared: "Shared by Alex",
            can_edit: false,
            can_share: false,
            can_delete: false,
            updated: "11 Nov",
            version: "v1.0.0",
            size: None,
            url: "https://example.test/r/ab123456/report",
            thumb: None,
        }];
        let html = reports(&list(&alone, &rows, 1));
        assert!(html.contains(
            "<details class=\"start-own\"><summary>Publish reports of your own</summary>"
        ));
        assert!(html.contains("action=\"/ui/orgs\""));
        let invites = [Invite {
            id: "i-1",
            organization: "Acme",
            inviter: "Alex",
            role: "an author",
        }];
        let mut invited = list(&alone, &rows, 1);
        invited.invites = &invites;
        let html = reports(&invited);
        assert!(html.contains("action=\"/ui/invitations/i-1/accept\""));
        assert!(!html.contains("start-own") && !html.contains("action=\"/ui/orgs\""));
    }

    #[test]
    fn account_shows_live_usage_and_links_to_help() {
        let nav = test_nav("Alex", "csrf");
        let html = account(
            &nav,
            "a@example.test",
            Some(&AccountUsage {
                reports: 2,
                report_limit: 50,
                bytes: 1_258_291,
                byte_limit: 50 * 1024 * 1024,
            }),
            None,
            "",
            AccountExtras {
                staff_history: true,
                ..AccountExtras::default()
            },
        );
        assert!(html.contains("Staff access history"));
        // Editing in the browser is a switch that is off until the person turns it on; pressing it
        // turns it on, and the page says what it is now.
        assert!(html.contains("action=\"/ui/account/editing\""));
        assert!(
            html.contains("name=\"editing\" value=\"on\" role=\"switch\" aria-checked=\"false\"")
        );
        assert!(html.contains("<span class=\"switch__now\">Off</span>"));
        let on = editing_switch("csrf", true);
        assert!(on.contains("value=\"off\" role=\"switch\" aria-checked=\"true\""));
        assert!(html.contains("Usage of Acme: 2 of 50 reports · 1.2 MiB of 50 MiB"));
        assert!(html.contains("<progress max=\"50\" value=\"2\" aria-label=\"Reports used\">"));
        assert!(html.contains("<progress max=\"100\" value=\"2\" aria-label=\"Storage used\">"));
        assert!(html.contains("href=\"/forgot\">Change password</a>"));
        // The two deletions are on the page, and the old line that sent people to the Impressum is not.
        assert!(html.contains("href=\"/account/delete-data\""));
        assert!(html.contains("href=\"/account/delete-account\""));
        assert!(!html.contains("write to the address in the"));
        assert_eq!(mebibytes(0), "0 MiB");
        assert_eq!(mebibytes(1), "<0.1 MiB");
        assert!(
            account(
                &nav,
                "a@example.test",
                None,
                None,
                "",
                AccountExtras::default()
            )
            .contains("Usage is temporarily unavailable.")
        );
    }

    #[test]
    fn check_mail_points_to_the_junk_folder_in_both_delivery_modes() {
        let automatic = check_mail(false, Some("accounts@richview.ai"));
        assert!(automatic.contains("accounts@richview.ai"));
        assert!(automatic.contains("junk or spam"));
        assert!(
            check_mail(false, Some("custom&sender@example.test"))
                .contains("custom&amp;sender@example.test")
        );
        let manual = check_mail(true, None);
        assert!(manual.contains("send links by hand"));
        assert!(manual.contains("junk or spam"));
        assert!(!manual.contains("accounts@richview.ai"));
    }

    fn row<'a>() -> Report<'a> {
        Report {
            key: "ab123456/report",
            title: "<Revenue>",
            description: "A & B",
            kind: "org",
            shared: "",
            can_edit: true,
            can_share: true,
            can_delete: true,
            updated: "11 Nov",
            version: "v1.0.0",
            size: Some(1_258_291),
            url: "https://example.test/r/ab123456/report",
            thumb: None,
        }
    }

    #[test]
    fn a_row_escapes_what_it_shows_and_gives_its_facts_on_one_line() {
        let nav = test_nav("<Alex>", "a\"b");
        let rows = [Report {
            shared: "Shared with <Jana>",
            ..row()
        }];
        let html = reports(&list(&nav, &rows, 1));
        assert!(html.contains("&lt;Alex&gt;"));
        assert!(html.contains("&lt;Revenue&gt;"));
        assert!(html.contains("A &amp; B"));
        assert!(html.contains("value=\"a&quot;b\""));
        assert!(html.contains(
            "<p class=\"lib__meta\"><span>Edited 11 Nov</span><span>v1.0.0</span><span>1.2 MiB</span><span>Shared with &lt;Jana&gt;</span></p>"
        ));
        assert!(!html.contains("<Revenue>") && !html.contains("<Jana>"));
        // A report without a description or a date leaves no empty line or "Edited" behind.
        let bare = [Report {
            description: "",
            updated: "",
            ..row()
        }];
        let html = reports(&list(&nav, &bare, 1));
        assert!(!html.contains("lib__about") && !html.contains("Edited"));
        assert!(
            html.contains("<p class=\"lib__meta\"><span>v1.0.0</span><span>1.2 MiB</span></p>")
        );
        // A size that could not be measured says so instead of leaving a gap.
        let unmeasured = [Report {
            size: None,
            ..row()
        }];
        let html = reports(&list(&nav, &unmeasured, 1));
        assert!(html.contains("<span>v1.0.0</span><span>Size unavailable</span>"));
    }

    #[test]
    fn the_title_opens_the_report_and_edit_shows_only_with_editing_turned_on() {
        let nav = test_nav("Alex", "csrf");
        // Editing in the browser turned on, and the edit right: the row still opens the report, and
        // Edit is a link of its own beside it and in the menu.
        let html = reports(&list(&nav, &[row()], 1));
        assert!(html.contains(
            "<h2 class=\"lib__title\"><a href=\"/r/ab123456/report\">&lt;Revenue&gt;</a></h2>"
        ));
        assert!(html.contains("</svg>Open</span>"));
        assert!(html.contains(
            "<a class=\"lib__edit lib__edit--act\" href=\"/reports/ab123456/report/edit\" aria-label=\"Edit &lt;Revenue&gt; in the browser\">"
        ));
        assert!(html.contains("</svg>Edit in the browser</a>"));
        // Editing off, or no edit right: nothing in the list leads to the editor.
        let reader = [Report {
            can_edit: false,
            can_share: false,
            can_delete: false,
            ..row()
        }];
        let html = reports(&list(&nav, &reader, 1));
        assert!(html.contains(
            "<h2 class=\"lib__title\"><a href=\"/r/ab123456/report\">&lt;Revenue&gt;</a></h2>"
        ));
        assert!(html.contains("</svg>Open</span>"));
        assert!(!html.contains("/edit") && !html.contains("</svg>Edit"));
    }

    #[test]
    fn a_report_page_gives_its_editor_the_agent_words_and_the_browser_only_when_turned_on() {
        let nav = test_nav("Alex", "csrf");
        let notice = format!(
            "{EDITING_OFF} Ask your agent to change the report, as below, or turn editing on in Account."
        );
        let mut page = page_for(&nav, &[], "private", true, "");
        page.change = Some(Change {
            slug: "report",
            server: "https://app.example/",
            editing: false,
            open: false,
        });
        let html = report(&page);
        // Folded under its one line until asked for.
        assert!(html.contains(
            "<details class=\"fold change\" id=\"change\"><summary><span class=\"fold__title\">Change this report</span>"
        ));
        // The words follow the publishing docs: the same address, a higher version, the app's server.
        assert!(html.contains(
            "Change my RichView report “&lt;Revenue&gt;” (https://example.test/r/ab123456/report): [say what to change]."
        ));
        assert!(html.contains("raise its version above 1.0.0"));
        assert!(html.contains(
            "richview publish &lt;that folder&gt; <span class=\"nb\">--slug</span> report <span class=\"nb\">--server</span> https://app.example</code>"
        ));
        assert!(html.contains(CHANGE_DOCS));
        assert!(!html.contains("/edit\""));
        assert!(html.contains("turn on in <a href=\"/account#editing\">Account</a>"));
        // Sent here from an editor address, the notice says it once; the line under the words goes.
        page.notice = &notice;
        let html = report(&page);
        assert!(!html.contains("/account#editing"));
        assert!(html.contains("Editing in the browser is off."));
        page.notice = "";
        page.change = Some(Change {
            slug: "report",
            server: "",
            editing: true,
            open: false,
        });
        let html = report(&page);
        assert!(html.contains("href=\"/reports/ab123456/report/edit\""));
        assert!(html.contains("Edit in the browser</a><span class=\"exp\">Experimental</span>"));
        assert!(html.contains("<span class=\"nb\">--slug</span> report</code>"));
        // A reader gets neither.
        page.change = None;
        let html = report(&page);
        assert!(!html.contains("Change this report") && !html.contains("/edit\""));
    }

    #[test]
    fn only_the_exceptions_carry_a_mark_and_a_private_report_carries_none() {
        let nav = test_nav("Alex", "csrf");
        for (kind, mark) in [
            (
                "org",
                "<span class=\"chip chip--org\"><svg class=\"ic\" aria-hidden=\"true\"><use href=\"#i-org\"/></svg>Organization</span>",
            ),
            (
                "public",
                "<span class=\"chip chip--public\"><svg class=\"ic\" aria-hidden=\"true\"><use href=\"#i-globe\"/></svg>Public link</span>",
            ),
            (
                "you",
                "<span class=\"chip chip--you\"><svg class=\"ic\" aria-hidden=\"true\"><use href=\"#i-users\"/></svg>Shared with you</span>",
            ),
        ] {
            let rows = [Report { kind, ..row() }];
            assert!(reports(&list(&nav, &rows, 1)).contains(mark), "{kind}");
        }
        let private = [Report {
            kind: "private",
            ..row()
        }];
        let html = reports(&list(&nav, &private, 1));
        assert!(!html.contains("class=\"chip ") && !html.contains(">Private<"));
    }

    #[test]
    fn the_row_menu_opens_copies_shares_and_deletes_by_what_the_person_may_do() {
        let nav = test_nav("Alex", "csrf");
        let html = reports(&list(&nav, &[row()], 1));
        assert!(html.contains("<summary aria-label=\"More for &lt;Revenue&gt;\">"));
        assert!(html.contains(
            "<a href=\"/r/ab123456/report\"><svg class=\"ic\" aria-hidden=\"true\"><use href=\"#i-ext\"/></svg>Open report</a>"
        ));
        // Copy link keeps the docs clipboard runtime's figure, button and hidden link.
        assert!(html.contains(
            "<figure class=\"docs-code copy-link\"><code hidden>https://example.test/r/ab123456/report</code>"
        ));
        assert!(html.contains(
            "<button type=\"button\" data-copy-code aria-label=\"Copy link to &lt;Revenue&gt;\">Copy link</button>"
        ));
        assert!(html.contains("</svg>Sharing and versions</a>"));
        assert!(html.contains("<hr><a href=\"/reports/ab123456/report/delete\">"));
        let reader = [Report {
            can_edit: false,
            can_share: false,
            can_delete: false,
            ..row()
        }];
        let html = reports(&list(&nav, &reader, 1));
        assert!(html.contains("</svg>Details and versions</a>"));
        assert!(html.contains("<a href=\"/reports/ab123456/report\">"));
        assert!(!html.contains("Sharing and versions"));
        assert!(!html.contains("/delete") && !html.contains("<hr>"));
    }

    #[test]
    fn a_row_without_a_card_shows_the_report_icon_and_with_one_its_small_copy() {
        let nav = test_nav("Alex", "csrf");
        let html = reports(&list(&nav, &[row()], 1));
        assert!(html.contains(
            "<span class=\"lib__thumb lib__thumb--none\"><svg class=\"ic\" aria-hidden=\"true\"><use href=\"#i-report\"/></svg></span>"
        ));
        let card = [Report {
            thumb: Some("data:image/png;base64,iVBOR\"x"),
            ..row()
        }];
        let html = reports(&list(&nav, &card, 1));
        assert!(html.contains(
            "<img class=\"lib__thumb\" src=\"data:image/png;base64,iVBOR&quot;x\" alt=\"\" width=\"104\">"
        ));
        assert!(!html.contains("lib__thumb--none"));
    }

    #[test]
    fn the_tabs_are_links_and_the_current_one_is_marked() {
        let nav = test_nav("Alex", "csrf");
        let rows = [row()];
        let mut shown = list(&nav, &rows, 1);
        shown.show = "shared";
        shown.query = "q 3";
        let html = reports(&shown);
        assert!(html.contains(
            "<nav class=\"lib-tabs\" aria-label=\"Show\"><a href=\"/?q=q%203\">All</a><a href=\"/?show=mine&amp;q=q%203\">Mine</a><a href=\"/?show=shared&amp;q=q%203\" aria-current=\"true\">Shared with me</a><a href=\"/?show=org&amp;q=q%203\">Acme</a><p class=\"lib-sort\">Newest first</p></nav>"
        ));
        assert!(html.contains(
            "<p class=\"lib-searched\">Titles with “q 3” · <a href=\"/?show=shared\">Clear search</a></p>"
        ));
    }

    #[test]
    fn the_head_counts_the_reports_and_only_a_publisher_gets_new_report_and_the_usage_foot() {
        let nav = test_nav("Alex", "csrf");
        let usage = AccountUsage {
            reports: 6,
            report_limit: 50,
            bytes: 3_355_443,
            byte_limit: 500_000_000,
        };
        let rows = [row()];
        let mut publisher = list(&nav, &rows, 1);
        publisher.usage = Some(&usage);
        let html = reports(&publisher);
        assert!(html.contains("<div class=\"lib-head\"><div><h1>Reports</h1><p>1 report</p></div><a class=\"lib-new\" href=\"/reports/new\">"));
        assert!(html.contains("<p class=\"lib-foot\"><span><strong>6</strong> of 50 reports</span><span><strong>3.2 MiB</strong> of 476.8 MiB</span></p>"));
        assert!(!html.contains("<progress"));
        let mut reader = list(&nav, &rows, 7);
        reader.can_publish = false;
        let html = reports(&reader);
        assert!(html.contains("<h1>Reports</h1><p>7 reports</p></div></div>"));
        assert!(!html.contains("New report") && !html.contains("lib-foot"));
    }

    fn page_for<'a>(
        nav: &'a Nav<'a>,
        people: &'a [Person<'a>],
        visibility: &'a str,
        sharing: bool,
        notice: &'a str,
    ) -> ReportPage<'a> {
        ReportPage {
            nav,
            key: "ab123456/report",
            title: "<Revenue>",
            description: "",
            owner: "You",
            organization: "A<b>cme",
            visibility,
            shared_with_you: !sharing,
            url: "https://example.test/r/ab123456/report",
            versions: &[],
            latest: "1.0.0",
            sharing: sharing.then_some(Sharing {
                owner_name: "Alex",
                owner_email: "alex@example.test",
                people,
            }),
            can_delete: sharing,
            change: None,
            notice,
        }
    }

    #[test]
    fn a_report_page_offers_the_two_other_visibilities_and_names_people_without_markup() {
        let nav = test_nav("Alex", "csrf");
        let people = [Person {
            email: "eve@example.test",
            name: None,
            role: "viewer",
            pending: true,
        }];
        let html = report(&page_for(&nav, &people, "org", true, ""));
        // The crumb ends with the report, escaped, after a link back to the list.
        assert!(html.contains(
            "<a href=\"/\">Reports</a><span aria-hidden=\"true\">/</span><strong title=\"&lt;Revenue&gt;\">&lt;Revenue&gt;</strong></p>"
        ));
        // The current setting has no button; the other two post the same field the server reads.
        assert!(html.contains("name=\"visibility\" value=\"private\""));
        assert!(html.contains("name=\"visibility\" value=\"public\""));
        assert!(!html.contains("name=\"visibility\" value=\"org\""));
        assert!(html.contains("action=\"/ui/share/ab123456/report\""));
        assert!(
            html.contains(
                "aria-current=\"true\"><span class=\"vis vis--org\"><svg class=\"ic\" aria-hidden=\"true\"><use href=\"#i-org\"/></svg>A&lt;b&gt;cme</span>"
            )
        );
        assert!(html.contains("Every member of A&lt;b&gt;cme can open it."));
        assert!(html.contains("read the original Markdown and save a copy."));
        assert!(!html.contains("<b>cme"));
        assert!(html.contains("Invited, not opened yet"));
        assert!(html.contains("action=\"/ui/reports/ab123456/report/people/remove\""));
        assert!(html.contains("href=\"/reports/ab123456/report/delete\""));
        assert!(!html.contains("row-said"));
    }

    #[test]
    fn the_person_just_shared_with_hears_what_happens_next_unless_the_mail_failed() {
        let nav = test_nav("Alex", "csrf");
        let people = [Person {
            email: "eve@example.test",
            name: None,
            role: "viewer",
            pending: true,
        }];
        let sent = report(&page_for(
            &nav,
            &people,
            "private",
            true,
            "Shared with Eve@example.test. In these first days we send mails by hand, so it can take a few hours.",
        ));
        assert!(sent.contains("<li class=\"is-new\">"));
        assert!(sent.contains("We’re sending eve@example.test a mail with a link."));
        let failed = report(&page_for(
            &nav,
            &people,
            "private",
            true,
            "Shared with eve@example.test. The mail could not be sent right now; send it again later.",
        ));
        assert!(!failed.contains("is-new"));
    }

    #[test]
    fn a_reader_with_the_report_by_name_sees_shared_with_you_and_no_controls() {
        let nav = test_nav("Eve", "csrf");
        let html = report(&page_for(&nav, &[], "private", false, ""));
        assert!(html.contains("<span class=\"vis vis--you\"><svg class=\"ic\" aria-hidden=\"true\"><use href=\"#i-inbox\"/></svg>Shared with you</span>"));
        assert!(!html.contains(">Private<"));
        assert!(!html.contains("/ui/share/"));
        assert!(!html.contains("/delete"));
    }

    #[test]
    fn an_organization_carrying_the_owners_name_is_named_once() {
        let nav = test_nav("Eve", "csrf");
        let mut page = page_for(&nav, &[], "private", false, "");
        page.owner = "Alex Novak";
        page.organization = "Alex Novak";
        assert!(report(&page).contains("<span>By Alex Novak</span>"));
        page.organization = "Acme";
        assert!(report(&page).contains("<span>By Alex Novak · Acme</span>"));
        let mut own = page_for(&nav, &[], "private", true, "");
        own.organization = "alex ";
        assert!(report(&own).contains("<span>You</span>"));
    }

    #[test]
    fn the_report_page_notice_sits_under_its_head() {
        let nav = test_nav("Alex", "csrf");
        let html = report(&page_for(
            &nav,
            &[],
            "public",
            true,
            "Anyone with the link can open the report.",
        ));
        let head = html.find("report-head").unwrap();
        let notice = html.find("note note--ok").unwrap();
        assert!(head < notice);
    }

    fn member<'a>(person: &'a str, name: &'a str, role: &'a str, me: bool) -> Member<'a> {
        Member {
            person,
            name,
            email: "x@example.test",
            role,
            me,
            manageable: true,
            joined: "12 Nov 2026",
            reports: Some(2),
        }
    }

    fn members_page<'a>(
        nav: &'a Nav<'a>,
        rows: &'a [Member<'a>],
        invites: &'a [PendingInvite<'a>],
        manager: bool,
    ) -> MembersPage<'a> {
        MembersPage {
            nav,
            members: rows,
            invites,
            manager,
            owner: manager,
            roles: &["owner", "admin", "author", "reader"],
            notice: "",
            usage: None,
            heir: Some("Alex"),
            own_reports: None,
        }
    }

    #[test]
    fn members_page_shows_controls_only_to_managers() {
        let nav = test_nav("Alex", "csrf");
        let rows = [
            member("u-1", "Alex", "owner", true),
            member("u-2", "<Bo>", "author", false),
        ];
        let html = members(&members_page(&nav, &rows, &[], true));
        // A role is a menu of submit buttons posting the field the server reads; the current one
        // is pressed, and nothing needs a Save button.
        assert!(html.contains("action=\"/ui/orgs/ab123456/members/u-2/role\""));
        assert!(html.contains("name=\"role\" value=\"admin\" aria-pressed=\"false\""));
        assert!(html.contains("name=\"role\" value=\"author\" aria-pressed=\"true\""));
        assert!(!html.contains(">Save<"));
        // Removal waits behind a confirmation that says what happens to the reports.
        let confirm = html.find("Remove from Acme…").unwrap();
        let remove = html
            .find("action=\"/ui/orgs/ab123456/members/u-2/remove\"")
            .unwrap();
        assert!(confirm < remove);
        assert!(
            html.contains("&lt;Bo&gt; loses access to Acme at once. Their 2 reports pass to you.")
        );
        assert!(html.contains("&lt;Bo&gt;") && !html.contains("<Bo>"));
        // Inviting: the role as segments, the first and least one chosen.
        assert!(html.contains("action=\"/ui/orgs/ab123456/invitations\""));
        assert!(html.contains("id=\"invite-role-reader\" name=\"role\" value=\"reader\" checked"));
        assert!(html.contains("<th scope=\"col\" class=\"p-num\">Reports</th>"));
        // The same lifetime the invitation's mail states.
        assert!(html.contains("whose link works once within 24 hours"));
        // Someone who does not manage sees the roles as words and no controls.
        let reader = [
            Member {
                manageable: false,
                reports: None,
                ..member("u-1", "Alex", "owner", false)
            },
            Member {
                manageable: false,
                reports: None,
                ..member("u-3", "Cy", "reader", true)
            },
        ];
        let html = members(&members_page(&nav, &reader, &[], false));
        assert!(!html.contains("/invitations"));
        assert!(!html.contains("/role\""));
        assert!(!html.contains("p-num") && !html.contains("p-acts"));
        assert!(html.contains("<span class=\"p-role-text\">Owner</span>"));
        assert!(html.contains("<strong>Reader</strong> opens what is shared."));
    }

    #[test]
    fn open_invitations_follow_the_members_and_the_new_one_is_marked() {
        let nav = test_nav("Alex", "csrf");
        let rows = [member("u-1", "Alex", "owner", true)];
        let invites = [
            PendingInvite {
                id: "i-1",
                email: "eve@example.test",
                role: "reader",
                inviter: "Alex",
                expires: "24 Nov 2026",
            },
            PendingInvite {
                id: "i-2",
                email: "eve@example.tes",
                role: "author",
                inviter: "Alex",
                expires: "24 Nov 2026",
            },
        ];
        let mut page = members_page(&nav, &rows, &invites, true);
        page.notice = "Invited eve@example.test. If the mail doesn’t arrive within a few minutes, ask them to look in their junk folder.";
        let html = members(&page);
        assert!(html.contains("1 member of Acme · 2 invitations open"));
        assert!(html.contains("<th scope=\"rowgroup\" colspan=\"5\">Invited <span>2</span></th>"));
        // Only the address the notice names, not one that merely starts the same way.
        assert_eq!(html.matches("p-invite is-new").count(), 1);
        let marked = html.find("p-invite is-new").unwrap();
        assert!(html[marked..].starts_with(
            "p-invite is-new\"><td class=\"p-who\"><div><span class=\"avatar avatar--invite\""
        ));
        assert!(
            html[marked..]
                .find("<strong>")
                .map(|at| html[marked + at..].starts_with("<strong>eve@example.test</strong>"))
                == Some(true)
        );
        assert!(html.contains("action=\"/ui/orgs/ab123456/invitations/i-1/resend\""));
        assert!(html.contains("action=\"/ui/orgs/ab123456/invitations/i-2/cancel\""));
        assert!(!html.contains("Just you so far"));
        let alone = members(&members_page(&nav, &rows, &[], true));
        assert!(alone.contains("Just you so far."));
    }

    #[test]
    fn leaving_names_who_takes_the_reports_or_why_it_cannot_happen() {
        let nav = test_nav("Alex", "csrf");
        let rows = [member("u-1", "Alex", "author", true)];
        let mut page = members_page(&nav, &rows, &[], false);
        page.heir = Some("Jana <N>");
        page.own_reports = Some(3);
        let html = members(&page);
        assert!(html.contains("Your 3 reports pass to Jana &lt;N&gt;."));
        assert!(html.contains("action=\"/ui/orgs/ab123456/members/u-1/remove\""));
        assert!(html.contains("href=\"#organization\""));
        assert!(html.contains("id=\"organization\""));
        page.heir = None;
        let html = members(&page);
        assert!(html.contains("You’re its only owner."));
        assert!(!html.contains("/remove\""));
    }
}

#[cfg(test)]
mod auth_page_tests {
    use super::*;

    #[test]
    fn someone_without_an_organization_gets_no_members_or_tokens_tab() {
        let outside = Nav {
            name: "Dana",
            email: "dana@example.test",
            csrf: "csrf",
            org: None,
            role: None,
            orgs: &[],
        };
        let html = navigation(&outside, "reports");
        assert!(!html.contains("href=\"/members\""));
        assert!(!html.contains("href=\"/tokens\""));
        let html = navigation(&test_nav("Alex", "csrf"), "reports");
        assert!(html.contains("href=\"/members\"") && html.contains("href=\"/tokens\""));
    }

    #[test]
    fn sign_in_for_a_report_gives_the_reason_without_the_authors_pitch() {
        let pitch = "Open the reports your agent published";
        assert!(!sign_in("Sign in to open this report.", None, &[]).contains(pitch));
        assert!(!sign_in("Accepted. Sign in to open the report.", None, &[]).contains(pitch));
        assert!(sign_in("", None, &[]).contains(pitch));
        assert!(note("Deleted “Q3 revenue”.").contains("note--ok\" role=\"status"));
    }

    #[test]
    fn notices_have_semantic_kinds_and_escape_text() {
        assert!(note("Saved.").contains("note--ok\" role=\"status"));
        assert!(note("Shared with a@example.test.").contains("note--ok\" role=\"status"));
        assert!(note("Shared with a@example.test. The mail could not be sent right now; send it again later.").contains("note--error\" role=\"alert"));
        assert!(note("Sign in to open this report.").contains("note--info\" role=\"status"));
        // A change of who can open a report, a new organization and a share accepted are
        // successes; a prompt to sign in after accepting is information.
        for done in [
            "Anyone with the link can open the report.",
            "Every member of Acme can open the report.",
            "The report is private: only the owner and the people named here can open it.",
            "Acme is ready.",
            "This report was shared with you.",
        ] {
            assert!(note(done).contains("note--ok\" role=\"status"), "{done}");
        }
        for prompt in [
            "Accepted. Sign in to open the report.",
            "Accepted. Sign in to continue.",
            "Sign in first.",
        ] {
            assert!(
                note(prompt).contains("note--info\" role=\"status"),
                "{prompt}"
            );
        }
        let html = note("Wrong <password>");
        assert!(html.contains("note--error\" role=\"alert"));
        assert!(html.contains("Wrong &lt;password&gt;"));
        assert!(note("").is_empty());
    }

    #[test]
    fn people_and_roles_has_one_filled_action_and_no_password_or_token_fields() {
        let laptop = [("t1".to_owned(), "laptop".to_owned())];
        fn person<'a>(
            id: &'a str,
            name: &'a str,
            role: &'a str,
            standing: (bool, bool),
            tokens: &'a [(String, String)],
        ) -> LocalPerson<'a> {
            LocalPerson {
                id,
                name,
                email: "person@example.test",
                role,
                disabled: standing.0,
                me: standing.1,
                joined: "29 Nov 2026",
                tokens,
            }
        }
        let people_rows = [
            person("u-me", "Morgan Ellis", "admin", (false, true), &[]),
            person("u-alex", "Alex <Rivera>", "reader", (false, false), &laptop),
            person("u-sam", "Sam Okafor", "author", (true, false), &[]),
        ];
        let invited = [Invited {
            email: "new@example.test",
            role: "author",
            hours: 23,
        }];
        let audit = [AuditLine {
            time: "2026-11-29T00:18:31.515Z".into(),
            when: "29 Nov 2026, 00:18 UTC".into(),
            who: "Morgan Ellis".into(),
            email: "morgan@example.test".into(),
            what: "Invited new@example.test as Author".into(),
        }];
        let page = |inviting| {
            people(&PeoplePage {
                csrf: "c",
                organization: "Northline",
                notice: "",
                inviting,
                mail: false,
                people: &people_rows,
                invited: &invited,
                audit: &audit,
            })
        };
        let closed = page(false);
        // The page renderer fills every button without a class, so none is left bare.
        assert!(!closed.contains("<button type="));
        assert_eq!(closed.matches("class=\"docs-button\"").count(), 1);
        assert!(
            closed.contains(
                "<a class=\"docs-button\" href=\"/governance?invite=1\">Invite people</a>"
            )
        );
        assert!(closed.contains("3 people in Northline · 1 invitation open"));
        assert!(!closed.contains("type=\"password\"") && !closed.contains("/tokens\""));
        // The person looking has no menu on their own row.
        assert_eq!(closed.matches("aria-label=\"More for ").count(), 3);
        assert!(!closed.contains("/ui/governance/users/u-me"));
        assert!(closed.contains("Alex &lt;Rivera&gt;") && !closed.contains("<Rivera>"));
        assert!(closed.contains("action=\"/ui/governance/users/u-alex/sign-in-link\""));
        assert!(closed.contains("Their sessions and CLI tokens end only when they do."));
        assert!(closed.contains("action=\"/ui/governance/users/u-alex/tokens/t1/revoke\""));
        assert!(closed.contains("name=\"role\" value=\"reader\" aria-pressed=\"true\""));
        // Someone disabled can be enabled, and gets no sign-in link until then.
        assert!(closed.contains("<td class=\"p-standing\">Disabled</td>"));
        assert!(closed.contains("name=\"action\" value=\"enable\""));
        assert!(!closed.contains("/ui/governance/users/u-sam/sign-in-link"));
        assert!(closed.contains("Invited <span>1</span>") && closed.contains("Expires in 23 h"));
        assert!(closed.contains("Copy link again") && closed.contains(">Withdraw</button>"));
        assert!(closed.contains(
            "<strong title=\"morgan@example.test\">Morgan Ellis</strong><span class=\"quiet\">Invited new@example.test as Author</span>"
        ));
        assert!(closed.contains(
            "<time datetime=\"2026-11-29T00:18:31.515Z\" data-local-time>29 Nov 2026, 00:18 UTC</time>"
        ));
        assert_eq!(closed.matches("<h1>").count(), 1);
        assert!(closed.contains("<section class=\"audit\""));

        // With the form open, sending the invitation is the one filled action.
        let open = page(true);
        assert_eq!(open.matches("class=\"docs-button\"").count(), 1);
        assert!(open.contains(
            "<button class=\"docs-button\" type=\"submit\">Create invitation link</button>"
        ));
        assert!(open.contains("href=\"/governance\">Cancel</a>"));
        assert!(!open.contains("Invite people</a>") && !open.contains("name=\"mail\""));
        assert!(open.contains("id=\"invite-role-reader\" name=\"role\" value=\"reader\" checked"));
    }
}
