//! The pages of the two deletions on the hosted Account page: "Delete my data" keeps the account,
//! "Delete my account" closes it. Plain forms; nothing here needs script.
//!
//! The words say only what the server keeps to (`docs/operations/hosted-deletion.md`): what it
//! removes and keeps comes from the server's own preflight, so a change there shows here, and the
//! pages never say the deletion is complete when the server says it is pending.
use super::{
    escape,
    hosted_pages::{Nav, navigation},
};
use serde::Deserialize;
use std::collections::BTreeMap;

/// The address that handles personal content inside other people's reports.
pub(super) const CONTACT: &str = "daniel@richview.ai";

/// How many seconds the verification of a browser session counts for, from the server.
const WINDOW_MINUTES: u64 = 10;

/// The two actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Data,
    Account,
}

impl Kind {
    pub(super) fn parse(word: &str) -> Option<Self> {
        match word {
            "data" => Some(Self::Data),
            "account" => Some(Self::Account),
            _ => None,
        }
    }

    pub(super) fn word(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::Account => "account",
        }
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Data => "Delete my data",
            Self::Account => "Delete my account",
        }
    }

    /// Where the page for this action lives.
    pub(super) fn path(self) -> &'static str {
        match self {
            Self::Data => "/account/delete-data",
            Self::Account => "/account/delete-account",
        }
    }

    /// Where the confirmation form posts.
    fn confirm_path(self) -> &'static str {
        match self {
            Self::Data => "/ui/account/data-deletion",
            Self::Account => "/ui/account/deletion",
        }
    }

    /// The words a person types to confirm. They are compared without case or extra spaces.
    pub(super) fn phrase(self) -> &'static str {
        match self {
            Self::Data => "delete my data",
            Self::Account => "delete my account",
        }
    }
}

/// What the server says an action would do: the body of `GET /api/account/deletion` or
/// `GET /api/account/data-deletion`.
#[derive(Deserialize, Default, Debug)]
pub(super) struct Preflight {
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub plan: Plan,
    /// Reports of a data deletion the person confirmed that are still being removed.
    #[serde(default)]
    pub pending: Option<Vec<String>>,
    /// The title each report goes by, by its address, where one could be read. Filled by the page
    /// handler, never by the server's answer.
    #[serde(skip)]
    pub titles: BTreeMap<String, String>,
}

#[derive(Deserialize, Default, Debug)]
pub(super) struct Plan {
    #[serde(default)]
    pub organizations: Vec<Organization>,
    #[serde(default)]
    pub reports: Vec<String>,
    #[serde(default)]
    pub removes: Vec<String>,
    #[serde(default)]
    pub keeps: Vec<String>,
    #[serde(default, rename = "sharedContentRequest")]
    pub shared_content_request: String,
}

#[derive(Deserialize, Debug)]
pub(super) struct Organization {
    pub id: String,
    pub name: String,
    pub action: String,
    #[serde(default)]
    pub reports: Vec<String>,
    #[serde(default, rename = "successorRequired")]
    pub successor_required: bool,
    #[serde(default, rename = "defaultSuccessor")]
    pub default_successor: Option<String>,
    #[serde(default, rename = "eligibleSuccessors")]
    pub eligible: Vec<Candidate>,
}

#[derive(Deserialize, Debug)]
pub(super) struct Candidate {
    pub id: String,
    pub name: String,
}

/// What an action's page needs to draw its three steps.
pub(super) struct Step<'a> {
    pub kind: Kind,
    pub preflight: &'a Preflight,
    pub csrf: &'a str,
    /// Seconds left of the person's verification in this browser, when they verified.
    pub verified_left: Option<u64>,
    pub has_password: bool,
    /// The providers the person is connected to and could verify with: slug and name.
    pub providers: &'a [(&'a str, &'a str)],
    /// A problem to tell first, in words.
    pub problem: Option<&'a str>,
    /// A problem with the password the person just typed.
    pub password_problem: Option<&'a str>,
}

/// The time left of a verification, rounded up to whole minutes: "8 more minutes".
fn more_minutes(seconds: u64) -> String {
    let minutes = seconds.div_ceil(60).max(1);
    format!(
        "{minutes} more minute{}",
        if minutes == 1 { "" } else { "s" }
    )
}

fn plural(count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        format!("{count} {one}")
    } else {
        format!("{count} {many}")
    }
}

/// The server's lines about what is removed and what stays, in the words these pages use. A line the
/// server words differently, or adds, shows as the server wrote it.
fn plain(line: &str) -> Option<&'static str> {
    Some(match line {
        "applicable invitations, links and currently configured queued mail" => {
            "Invitations and sign-in links, and mail still waiting to be sent"
        }
        "the separate update list and Publish stores"
        | "separate update list and Publish stores" => {
            "Your address on the RichView update list, and stories published on RichView News"
        }
        "external assets and delivered mail" => {
            "Files you host elsewhere, and mail already delivered"
        }
        "external assets, mail and security records" => {
            "Files you host elsewhere, mail already delivered, and security records"
        }
        "security records and operational logs" => "Security records and server logs",
        _ => return None,
    })
}

/// A server sentence as a list item: its first letter capital, the address a link.
fn sentence(text: &str) -> String {
    if let Some(words) = plain(text) {
        return escape(words);
    }
    let mut letters = text.chars();
    let capital: String = letters
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(letters)
        .collect();
    linked(&escape(&capital))
}

/// The contact address as a link, in text that is already escaped.
pub(super) fn linked(text: &str) -> String {
    text.replace(
        CONTACT,
        &format!("<a href=\"mailto:{CONTACT}\">{CONTACT}</a>"),
    )
}

fn list(class: &str, lines: &[String]) -> String {
    let items: String = lines
        .iter()
        .map(|line| format!("<li>{line}</li>"))
        .collect();
    format!("<ul class=\"del-list {class}\">{items}</ul>")
}

fn note(kind: &str, role: &str, id: &str, text: &str) -> String {
    format!(
        "<p class=\"note note--{kind}\" role=\"{role}\"{}>{text}</p>",
        if id.is_empty() {
            String::new()
        } else {
            format!(" id=\"{id}\"")
        }
    )
}

fn head(kind: Kind, lede: &str) -> String {
    let lede = if lede.is_empty() {
        String::new()
    } else {
        format!("<p class=\"lede\">{lede}</p>")
    };
    format!(
        "<div class=\"page-head\"><div><p class=\"crumb\"><a href=\"/account\">Account</a></p><h1>{}</h1>{lede}</div></div>",
        kind.title()
    )
}

/// The reports a deletion names, shortly: all of them when there are few, a count and a folded
/// list when there are many. Each goes by its title with its address small under it, or by its
/// address alone when no title could be read.
fn report_list(reports: &[String], titles: &BTreeMap<String, String>) -> String {
    let items: String = reports
        .iter()
        .map(|key| match titles.get(key) {
            Some(title) => format!(
                "<li><span class=\"del-title\">{}</span><code class=\"del-address\">{}</code></li>",
                escape(title),
                escape(key)
            ),
            None => format!("<li><code>{}</code></li>", escape(key)),
        })
        .collect();
    let open = if reports.len() <= 5 { " open" } else { "" };
    format!(
        "<details class=\"del-keys\"{open}><summary>{}</summary><ul>{items}</ul></details>",
        plural(reports.len(), "report", "reports")
    )
}

/// The first step: what the action deletes, what stays and why.
fn review(step: &Step<'_>) -> String {
    let plan = &step.preflight.plan;
    let mut out = String::from(
        "<li class=\"del-step\" aria-labelledby=\"del-review\"><h2 id=\"del-review\">What this deletes</h2>",
    );
    match step.kind {
        Kind::Data => {
            if plan.reports.is_empty() {
                out.push_str(&note(
                    "info",
                    "status",
                    "",
                    "You have no reports in an organization where you are the only member, so there is nothing here to delete. Your account stays as it is.",
                ));
                out.push_str("</li>");
                return out;
            }
            out.push_str("<h3>Deleted when you confirm</h3>");
            let removes: Vec<String> = plan.removes.iter().map(|line| sentence(line)).collect();
            out.push_str(&list("del-list--removes", &removes));
            out.push_str("<h3>Your reports in this deletion</h3>");
            out.push_str(&report_list(&plan.reports, &step.preflight.titles));
        }
        Kind::Account => {
            out.push_str("<h3>Your organizations</h3><ul class=\"del-orgs\">");
            for org in &plan.organizations {
                let name = escape(&org.name);
                let body = if org.action == "delete" {
                    format!(
                        "<p>You are the only member, so <strong>{name}</strong> is deleted, with {} and every version and stored attachment.</p>{}",
                        plural(org.reports.len(), "report", "reports"),
                        if org.reports.is_empty() {
                            String::new()
                        } else {
                            report_list(&org.reports, &step.preflight.titles)
                        }
                    )
                } else if org.successor_required {
                    format!(
                        "<p><strong>{name}</strong> has other members and no other owner. It stays, and you choose who owns it next in the last step.</p>"
                    )
                } else {
                    format!(
                        "<p><strong>{name}</strong> has other members and another owner. It stays with them, with its reports.</p>"
                    )
                };
                out.push_str(&format!("<li class=\"del-org\">{body}</li>"));
            }
            out.push_str("</ul><h3>Also deleted when you confirm</h3>");
            let removes: Vec<String> = plan.removes.iter().map(|line| sentence(line)).collect();
            out.push_str(&list("del-list--removes", &removes));
        }
    }
    out.push_str("<h3>What stays</h3>");
    let keeps: Vec<String> = plan.keeps.iter().map(|line| sentence(line)).collect();
    out.push_str(&list("del-list--keeps", &keeps));
    out.push_str(
        "<p class=\"del-why\">Reports shared with an organization belong to the organization. Copies other people already downloaded, backups and the drafts on your other devices are outside what RichView can reach from here.</p>",
    );
    if !plan.shared_content_request.is_empty() {
        out.push_str(&format!(
            "<p class=\"del-why\">{}</p>",
            linked(&escape(&plan.shared_content_request))
        ));
    }
    out.push_str("</li>");
    out
}

/// A form that carries only the CSRF token and what the server needs to decide.
fn csrf_field(csrf: &str) -> String {
    format!(
        "<input type=\"hidden\" name=\"csrf\" value=\"{}\">",
        escape(csrf)
    )
}

/// The second step: the person proves it is them, or is told they have.
fn verify(step: &Step<'_>) -> String {
    let mut out = String::from(
        "<li class=\"del-step\" aria-labelledby=\"del-verify\"><h2 id=\"del-verify\">Confirm it is you</h2>",
    );
    if let Some(left) = step.verified_left {
        out.push_str(&note(
            "ok",
            "status",
            "",
            &format!(
                "You confirmed it is you. That stays valid for about {}, for either deletion.",
                more_minutes(left)
            ),
        ));
        out.push_str("</li>");
        return out;
    }
    out.push_str(&format!(
        "<p>Before anything is deleted we ask you to prove it is you. It counts for {WINDOW_MINUTES} minutes and for both deletions.</p>"
    ));
    if let Some(problem) = step.password_problem {
        out.push_str(&note(
            "error",
            "alert",
            "del-password-problem",
            &escape(problem),
        ));
    }
    if step.has_password {
        out.push_str(&format!(
            "<form class=\"del-form\" method=\"post\" action=\"/ui/account/deletion/verify\">{}<input type=\"hidden\" name=\"action\" value=\"{}\"><div class=\"field\"><label for=\"del-password\">Your password</label><input id=\"del-password\" type=\"password\" name=\"password\" autocomplete=\"current-password\" required{}></div><button class=\"docs-button\" type=\"submit\">Confirm with my password</button></form>",
            csrf_field(step.csrf),
            step.kind.word(),
            if step.password_problem.is_some() {
                " aria-describedby=\"del-password-problem\" aria-invalid=\"true\""
            } else {
                ""
            }
        ));
    }
    if step.has_password && !step.providers.is_empty() {
        out.push_str("<p class=\"del-or\">or</p>");
    }
    for (slug, name) in step.providers {
        out.push_str(&format!(
            "<form class=\"del-form del-form--provider\" method=\"post\" action=\"/ui/account/deletion/verify/{}\">{}<button class=\"docs-button\" type=\"submit\">Confirm with {}</button></form>",
            escape(slug),
            csrf_field(step.csrf),
            escape(name)
        ));
    }
    if !step.providers.is_empty() {
        out.push_str("<p class=\"del-help\">RichView takes you to the provider and back. If the provider does not say when you last signed in there, we email you a link to open in this browser instead.</p>");
    }
    if !step.has_password && step.providers.is_empty() {
        out.push_str(&note(
            "error",
            "alert",
            "",
            &linked(&format!(
                "We cannot offer a way to confirm it is you on this account. Write to {CONTACT}."
            )),
        ));
    }
    out.push_str("</li>");
    out
}

/// The third step: the deliberate confirmation, once the person is verified.
fn confirm(step: &Step<'_>) -> String {
    let mut out = String::from(
        "<li class=\"del-step\" aria-labelledby=\"del-confirm\"><h2 id=\"del-confirm\">Delete</h2>",
    );
    if step.verified_left.is_none() {
        out.push_str("<p class=\"del-wait\">Available once you have confirmed it is you.</p></li>");
        return out;
    }
    let kind = step.kind;
    let mut blocked = false;
    let mut successors = String::new();
    if kind == Kind::Account {
        for org in step
            .preflight
            .plan
            .organizations
            .iter()
            .filter(|org| org.successor_required)
        {
            let name = escape(&org.name);
            if org.eligible.is_empty() {
                blocked = true;
                successors.push_str(&note(
                    "error",
                    "alert",
                    "",
                    &linked(&format!(
                        "Nobody active can take over <strong>{name}</strong>. Invite someone to it first, or write to {CONTACT}."
                    )),
                ));
                continue;
            }
            let options: String = org
                .eligible
                .iter()
                .map(|person| {
                    let chosen = org.default_successor.as_deref() == Some(person.id.as_str());
                    format!(
                        "<option value=\"{}\"{}>{}</option>",
                        escape(&person.id),
                        if chosen { " selected" } else { "" },
                        escape(&person.name)
                    )
                })
                .collect();
            successors.push_str(&format!(
                "<div class=\"field\"><label for=\"del-owner-{id}\">Who owns {name} next?</label><select id=\"del-owner-{id}\" name=\"successor_{id}\" required>{options}</select><p class=\"del-help\">Nobody else owns it, so you choose who takes it over.</p></div>",
                id = escape(&org.id)
            ));
        }
    }
    let consequence = match kind {
        Kind::Data => "This cannot be undone. Your account stays, and you can publish again.",
        Kind::Account => {
            "This cannot be undone. You are signed out and cannot sign in again. We show you a status key once, to check how the removal is going."
        }
    };
    out.push_str(&format!(
        "<form class=\"del-form\" method=\"post\" action=\"{}\">{}<input type=\"hidden\" name=\"scope\" value=\"{}\">{successors}<p class=\"del-consequence\">{consequence}</p><div class=\"field\"><label for=\"del-phrase\">To confirm, type <code class=\"del-phrase\">“{}”</code></label><input id=\"del-phrase\" type=\"text\" name=\"confirmation\" autocomplete=\"off\" autocapitalize=\"none\" spellcheck=\"false\" required></div><div class=\"cowork-actions\"><button class=\"docs-button docs-button--danger-solid\" type=\"submit\"{}>{}</button><a class=\"docs-button docs-button--secondary\" href=\"/account\">{}</a></div></form></li>",
        kind.confirm_path(),
        csrf_field(step.csrf),
        escape(&step.preflight.scope),
        kind.phrase(),
        if blocked { " disabled" } else { "" },
        kind.title(),
        match kind {
            Kind::Data => "Keep my data",
            Kind::Account => "Keep my account",
        }
    ));
    out
}

/// The page of one action: what it deletes, the verification, the confirmation.
pub(super) fn page(nav: &Nav<'_>, step: &Step<'_>) -> String {
    let lede = match step.kind {
        Kind::Data => {
            "Removes the reports you alone control and keeps your account. Read what it deletes, confirm it is you, then confirm the deletion."
        }
        Kind::Account => {
            "Closes your account and removes what belongs only to you. Read what it deletes, confirm it is you, then confirm the deletion."
        }
    };
    let mut out = format!("{}{}", navigation(nav, "account"), head(step.kind, lede));
    if let Some(problem) = step.problem {
        out.push_str(&note("error", "alert", "", &linked(&escape(problem))));
    }
    // A data deletion the person already confirmed continues by itself: there is nothing to
    // confirm again, and the page says what is left.
    if step.kind == Kind::Data
        && let Some(pending) = step.preflight.pending.as_ref().filter(|p| !p.is_empty())
    {
        out.push_str(&note(
            "info",
            "status",
            "",
            &format!(
                "A deletion you confirmed is still being carried out: {} left. It continues by itself, even after a restart; you do not need to confirm it again.",
                plural(pending.len(), "report", "reports")
            ),
        ));
        out.push_str(&format!(
            "<div class=\"narrow\">{}</div>",
            report_list(pending, &step.preflight.titles)
        ));
        return out;
    }
    let nothing = step.kind == Kind::Data && step.preflight.plan.reports.is_empty();
    out.push_str("<ol class=\"del-steps narrow\">");
    out.push_str(&review(step));
    if !nothing {
        out.push_str(&verify(step));
        out.push_str(&confirm(step));
    }
    out.push_str("</ol>");
    out
}

/// What the hub on the Account page says about the two actions.
pub(super) fn hub(verified_left: Option<u64>) -> String {
    let verified = verified_left.map_or_else(String::new, |left| {
        note(
            "ok",
            "status",
            "",
            &format!(
                "You confirmed it is you. That stays valid for about {}. Carry on with <a href=\"{}\">Delete my data</a> or <a href=\"{}\">Delete my account</a>.",
                more_minutes(left),
                Kind::Data.path(),
                Kind::Account.path()
            ),
        )
    });
    format!(
        "<section class=\"danger-zone danger-zone--rows narrow\" id=\"delete\" aria-labelledby=\"delete-title\"><div class=\"danger-zone__head\"><h2 id=\"delete-title\">Delete your data or your account</h2><p>Two separate actions. Each one shows you what it deletes, asks you to confirm it is you and then asks you to confirm the deletion. Neither can be undone.</p></div>{verified}<ul class=\"danger-rows\"><li><div><h3>Delete my data</h3><p>Removes your reports in organizations where you are the only member, with every version and attachment. You keep your account.</p></div><a class=\"act--danger\" href=\"{}\">Delete my data…</a></li><li><div><h3>Delete my account</h3><p>Closes your account and signs you out for good. Removes your sign-in and memberships, and the organizations only you belong to, with their reports.</p></div><a class=\"act--danger\" href=\"{}\">Delete my account…</a></li></ul><p class=\"del-help\">Personal content inside other people’s reports is dealt with by email: <a href=\"mailto:{CONTACT}\">{CONTACT}</a>.</p></section>",
        Kind::Data.path(),
        Kind::Account.path()
    )
}

/// A page that tells the outcome of a deletion that was attempted: a heading, the words, and
/// what the person can do next.
pub(super) fn outcome(
    nav: &Nav<'_>,
    kind: Kind,
    heading: &str,
    message: &str,
    next: &[(&str, &str)],
) -> String {
    let links: String = next
        .iter()
        .map(|(href, label)| {
            format!(
                "<a class=\"docs-button docs-button--secondary\" href=\"{href}\">{}</a>",
                escape(label)
            )
        })
        .collect();
    format!(
        "{}{}<div class=\"narrow del-outcome\"><h2>{}</h2>{message}<div class=\"cowork-actions\">{links}</div></div>",
        navigation(nav, "account"),
        head(kind, ""),
        escape(heading)
    )
}

/// Data deleted: how many reports went, and what stays.
pub(super) fn data_done(nav: &Nav<'_>, reports: u64, keeps: &[String]) -> String {
    let message = format!(
        "<p class=\"del-lede\">{} deleted, with every version and stored attachment. Your account is still open.</p><h3>What stays</h3>{}<p class=\"del-why\">Copies other people downloaded and backups stay outside what RichView can reach from here. {}</p>",
        plural(reports as usize, "report was", "reports were"),
        list(
            "del-list--keeps",
            &keeps.iter().map(|line| sentence(line)).collect::<Vec<_>>()
        ),
        linked(&format!("Questions about shared reports: {CONTACT}."))
    );
    outcome(
        nav,
        Kind::Data,
        "Your data is deleted",
        &message,
        &[("/", "Go to my reports"), ("/account", "Back to Account")],
    )
}

/// A data deletion the server accepted and is still carrying out.
pub(super) fn data_pending(nav: &Nav<'_>) -> String {
    outcome(
        nav,
        Kind::Data,
        "Deleting is under way",
        "<p class=\"del-lede\">Some of your reports are still being removed. It continues by itself, even after a restart, so you do not have to stay or confirm again.</p><p class=\"del-why\">Open Delete my data to see which reports are left. A report that is being removed stops being shared while it goes.</p>",
        &[
            (Kind::Data.path(), "See what is left"),
            ("/account", "Back to Account"),
        ],
    )
}

/// A data deletion whose outcome the server could not tell: some reports may be gone already.
pub(super) fn data_unknown(nav: &Nav<'_>) -> String {
    outcome(
        nav,
        Kind::Data,
        "Deleting may have started",
        "<p class=\"del-lede\">Some of your data may already be deleted. The server could not tell how far it got.</p><p class=\"del-why\">Open Delete my data to see which reports are left. A deletion that started continues by itself, even after a restart.</p>",
        &[
            (Kind::Data.path(), "See what is left"),
            ("/account", "Back to Account"),
        ],
    )
}

/// An account deletion whose outcome the server could not tell. `message` is the server's own
/// sentence; the page offers no sign-in and no promise that nothing happened.
pub(super) fn account_unknown(nav: &Nav<'_>, message: &str) -> String {
    outcome(
        nav,
        Kind::Account,
        "Closing your account may have started",
        &format!("<p class=\"del-lede\">{}</p>", linked(&escape(message))),
        &[("/account", "Back to Account")],
    )
}

/// The signed-out page a closed account ends on: the status key, shown once.
pub(super) fn account_done(token: &str, keeps: &[String]) -> String {
    format!(
        "<div class=\"cowork-auth\"><!--auth-plain--><h1>Your account is closed</h1><p class=\"lede\">You are signed out and cannot sign in again. Removing your reports and other records continues on the server by itself, even after a restart. It is not finished yet.</p><h2 class=\"del-h\">Check how it is going</h2><p>This status key is shown once, here. For the next 24 hours it lets you see what is still being removed. It cannot open your account or any report. Keep it somewhere private if you want it.</p><div class=\"field\"><label for=\"status-key\">Status key</label><textarea id=\"status-key\" class=\"del-token\" rows=\"2\" readonly autocomplete=\"off\" autocapitalize=\"off\" spellcheck=\"false\">{}</textarea></div><form method=\"post\" action=\"/account/deletion-status\"><input type=\"hidden\" name=\"token\" value=\"{}\"><button type=\"submit\">Check now</button></form><p class=\"del-help\">Later, enter the key on the <a href=\"/account/deletion-status\">status page</a>.</p><h2 class=\"del-h\">What stays</h2>{}<p class=\"del-help\">Drafts in this browser were cleared. Other devices keep theirs: clear RichView’s site data there. {}</p></div>",
        escape(token),
        escape(token),
        list(
            "del-list--keeps",
            &keeps.iter().map(|line| sentence(line)).collect::<Vec<_>>()
        ),
        linked(&format!(
            "Questions, or personal content in shared reports: {CONTACT}."
        ))
    )
}

/// The public page that takes a status key.
pub(super) fn status_form() -> String {
    "<div class=\"cowork-auth\"><!--auth-plain--><h1>Check a deletion</h1><p class=\"lede\">Enter the status key shown when your account was closed. It shows what is still being removed for 24 hours.</p><form class=\"panel\" method=\"post\" action=\"/account/deletion-status\"><div class=\"field\"><label for=\"status-token\">Status key</label><input id=\"status-token\" type=\"text\" name=\"token\" autocomplete=\"off\" spellcheck=\"false\" required></div><button type=\"submit\">Check status</button></form><p class=\"ways\"><a href=\"/\">Back to sign in</a></p></div>".to_owned()
}

/// What a status key says. `pending` is the stores still being removed; `None` is no record.
/// While something is pending the page carries the key it was asked about in a hidden field, so
/// checking again is one click: the page is `no-store` and the key goes in a body, never an address.
/// With no record the key is not echoed, and the person types it again.
pub(super) fn status_result(pending: Option<&[&str]>, token: &str) -> String {
    let (body, form) = match pending {
        Some(stores) => {
            let lines: Vec<String> = stores.iter().map(|store| escape(&store_words(store))).collect();
            (
                format!(
                    "<h1>Still being removed</h1><p class=\"lede\">The removal has not finished. It continues by itself. These parts are still waiting:</p>{}<p class=\"del-help\">This key stops working when the removal finishes, or after 24 hours.</p>",
                    list("del-list--pending", &lines)
                ),
                format!("<input type=\"hidden\" name=\"token\" value=\"{}\">", escape(token.trim())),
            )
        }
        None => (
            "<h1>No record for this key</h1><p class=\"lede\">Either the removal has finished, the key expired after 24 hours or it was typed wrongly. This page cannot tell which, so it does not prove that everything is gone.</p>".to_owned(),
            "<div class=\"field\"><label for=\"status-token\">Status key</label><input id=\"status-token\" type=\"text\" name=\"token\" autocomplete=\"off\" spellcheck=\"false\" required></div>".to_owned(),
        ),
    };
    format!(
        "<div class=\"cowork-auth\"><!--auth-plain-->{body}<form class=\"panel\" method=\"post\" action=\"/account/deletion-status\">{form}<button type=\"submit\">Check again</button></form><p class=\"ways\"><a href=\"/\">Back to sign in</a></p></div>"
    )
}

/// A status page that could not look: the person may try again.
pub(super) fn status_unavailable() -> String {
    "<div class=\"cowork-auth\"><!--auth-plain--><h1>Status is unavailable</h1><p class=\"lede\">Nothing is wrong with the removal; this page just could not look. Try again in a moment.</p><p class=\"ways\"><a href=\"/account/deletion-status\">Try again</a></p></div>".to_owned()
}

/// The parts of a removal in words a person follows.
fn store_words(store: &str) -> String {
    match store {
        "organization storage" => "Your organizations’ reports and files".to_owned(),
        "links" => "Links and invitations".to_owned(),
        "queued mail" => "Mail waiting to be sent".to_owned(),
        "account state" => "Your account’s own records".to_owned(),
        "issuance audit" => "The record that this key was issued".to_owned(),
        other => other.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nav() -> Nav<'static> {
        Nav {
            name: "Alice",
            email: "alice@example.test",
            csrf: "csrf-token",
            org: Some(("org1", "Alice")),
            role: Some("Owner"),
            orgs: &[],
        }
    }

    fn preflight(json: serde_json::Value) -> Preflight {
        serde_json::from_value(json).unwrap()
    }

    fn data_plan() -> Preflight {
        preflight(serde_json::json!({
            "scope": "scope-1",
            "plan": {
                "reports": ["org1/quarter", "org1/<b>forecast</b>"],
                "removes": ["listed reports and all their versions and stored attachments", "pending invitations to those reports"],
                "keeps": ["your account", "shared organization reports", "downloads and browser caches"],
                "sharedContentRequest": "Email daniel@richview.ai to request erasure or restriction of personal content in shared reports."
            },
            "pending": null
        }))
    }

    fn step<'a>(
        kind: Kind,
        preflight: &'a Preflight,
        verified_left: Option<u64>,
        providers: &'a [(&'a str, &'a str)],
    ) -> Step<'a> {
        Step {
            kind,
            preflight,
            csrf: "csrf-token",
            verified_left,
            has_password: true,
            providers,
            problem: None,
            password_problem: None,
        }
    }

    #[test]
    fn the_data_page_lists_what_goes_and_what_stays_from_the_servers_plan() {
        let plan = data_plan();
        let html = page(&nav(), &step(Kind::Data, &plan, None, &[]));
        assert!(html.contains("<h1>Delete my data</h1>"));
        assert!(html.contains("Listed reports and all their versions and stored attachments"));
        assert!(html.contains("Pending invitations to those reports"));
        assert!(html.contains("Your account"));
        assert!(html.contains("Downloads and browser caches"));
        // Reports are named by address, and what they hold is escaped.
        assert!(html.contains("<code>org1/quarter</code>"));
        assert!(html.contains("&lt;b&gt;forecast&lt;/b&gt;"));
        assert!(!html.contains("<b>forecast</b>"));
        // The contact address is a link, and the page promises nothing the server does not.
        assert!(html.contains("<a href=\"mailto:daniel@richview.ai\">daniel@richview.ai</a>"));
        for promise in ["GDPR", "everything is gone", "immediately", "within "] {
            assert!(!html.contains(promise), "{promise}");
        }
    }

    #[test]
    fn the_confirmation_waits_for_the_verification() {
        let plan = data_plan();
        let before = page(&nav(), &step(Kind::Data, &plan, None, &[]));
        assert!(before.contains("action=\"/ui/account/deletion/verify\""));
        assert!(before.contains("type=\"password\""));
        assert!(before.contains("Available once you have confirmed it is you."));
        assert!(!before.contains("name=\"scope\""));
        assert!(!before.contains("name=\"confirmation\""));
        let after = page(&nav(), &step(Kind::Data, &plan, Some(421), &[]));
        assert!(after.contains("stays valid for about 8 more minutes, for either deletion"));
        assert!(after.contains("action=\"/ui/account/data-deletion\""));
        assert!(after.contains("name=\"scope\" value=\"scope-1\""));
        assert!(after.contains("name=\"confirmation\""));
        assert!(after.contains("type <code class=\"del-phrase\">“delete my data”</code>"));
        assert!(!after.contains("type=\"password\""));
    }

    #[test]
    fn a_person_with_nothing_to_delete_is_told_so_and_gets_no_form() {
        let empty = preflight(
            serde_json::json!({"scope":"s","plan":{"reports":[],"removes":[],"keeps":["your account"]},"pending":null}),
        );
        let html = page(&nav(), &step(Kind::Data, &empty, None, &[]));
        assert!(html.contains("nothing here to delete"));
        assert!(!html.contains("action=\"/ui/account/"));
        assert!(!html.contains("name=\"confirmation\""));
    }

    #[test]
    fn a_deletion_that_is_still_running_says_so_and_asks_for_nothing() {
        let mut plan = data_plan();
        plan.pending = Some(vec!["org1/quarter".into()]);
        let html = page(&nav(), &step(Kind::Data, &plan, None, &[]));
        assert!(html.contains("still being carried out: 1 report left"));
        assert!(!html.contains("action=\"/ui/account/"));
        assert!(!html.contains("name=\"confirmation\""));
    }

    #[test]
    fn the_account_page_asks_for_a_successor_only_where_the_server_needs_one() {
        let plan = preflight(serde_json::json!({
            "scope": "scope-2",
            "plan": {
                "organizations": [
                    {"id":"solo","name":"Alice","action":"delete","reports":["solo/a"],"successorRequired":false,"defaultSuccessor":null,"eligibleSuccessors":[]},
                    {"id":"team","name":"Team <X>","action":"retain","reports":[],"successorRequired":true,"defaultSuccessor":"p2","eligibleSuccessors":[{"id":"p1","name":"Bo"},{"id":"p2","name":"Cy"}]},
                    {"id":"firm","name":"Firm","action":"retain","reports":[],"successorRequired":false,"defaultSuccessor":"p3","eligibleSuccessors":[{"id":"p3","name":"Di"}]}
                ],
                "removes": ["account, credentials, sessions and memberships"],
                "keeps": ["shared organization reports under another owner"],
                "sharedContentRequest": "Email daniel@richview.ai to request erasure."
            }
        }));
        let html = page(&nav(), &step(Kind::Account, &plan, Some(500), &[]));
        assert!(html.contains("is deleted, with 1 report"));
        // One choice, for the organization that has no other owner, with the server's default chosen.
        assert_eq!(html.matches("name=\"successor_").count(), 1);
        assert!(html.contains("name=\"successor_team\""));
        assert!(html.contains("<option value=\"p2\" selected>Cy</option>"));
        assert!(html.contains("Team &lt;X&gt;"));
        assert!(!html.contains("Team <X>"));
        assert!(html.contains("type <code class=\"del-phrase\">“delete my account”</code>"));
        assert!(html.contains("action=\"/ui/account/deletion\""));
        // The sentence about the status key does not promise more than the server does.
        assert!(html.contains("status key once"));
    }

    #[test]
    fn nobody_to_take_over_an_organization_blocks_the_button() {
        let plan = preflight(serde_json::json!({
            "scope": "s",
            "plan": {"organizations":[{"id":"t","name":"T","action":"retain","reports":[],"successorRequired":true,"defaultSuccessor":null,"eligibleSuccessors":[]}],"removes":[],"keeps":[]}
        }));
        let html = page(&nav(), &step(Kind::Account, &plan, Some(500), &[]));
        assert!(html.contains("Nobody active can take over"));
        assert!(html.contains("type=\"submit\" disabled"));
    }

    #[test]
    fn a_provider_account_gets_a_form_for_each_connected_provider() {
        let plan = data_plan();
        let mut with_providers = step(Kind::Data, &plan, None, &[("github", "GitHub")]);
        with_providers.has_password = false;
        let html = page(&nav(), &with_providers);
        assert!(html.contains("action=\"/ui/account/deletion/verify/github\""));
        assert!(html.contains("Confirm with GitHub"));
        assert!(!html.contains("type=\"password\""));
        assert!(html.contains("email you a link to open in this browser"));
    }

    #[test]
    fn the_hub_names_both_actions_and_shows_a_standing_verification() {
        let quiet = hub(None);
        assert!(quiet.contains("href=\"/account/delete-data\""));
        assert!(quiet.contains("href=\"/account/delete-account\""));
        assert!(quiet.contains("Delete my data…"));
        assert!(!quiet.contains("You confirmed it is you"));
        let verified = hub(Some(61));
        assert!(verified.contains("about 2 more minutes"));
    }

    #[test]
    fn the_closed_account_page_shows_the_key_once_and_does_not_say_it_is_finished() {
        let html = account_done("rvd_secret", &["downloads and browser caches".to_owned()]);
        // The key shows in a box that wraps, and the check form carries it in a body field.
        assert!(html.contains(">rvd_secret</textarea>"));
        assert!(html.contains("value=\"rvd_secret\""));
        assert!(html.contains("It is not finished yet."));
        assert!(html.contains("Downloads and browser caches"));
        // The key goes in a form body, never into a link.
        assert!(!html.contains("href=\"/account/deletion-status?"));
        assert!(!html.contains("href=\"/account/deletion-status#"));
        assert!(!html.contains("is complete") && !html.contains("completed"));
    }

    #[test]
    fn a_status_with_no_record_does_not_claim_success() {
        let gone = status_result(None, "rvd_typed");
        assert!(gone.contains("No record for this key"));
        assert!(gone.contains("does not prove that everything is gone"));
        let waiting = status_result(Some(&["links", "account state"]), "rvd_typed");
        assert!(waiting.contains("Links and invitations"));
        assert!(waiting.contains("Your account’s own records"));
    }

    #[test]
    fn checking_again_is_one_click_while_something_is_pending_and_the_key_is_not_echoed_otherwise()
    {
        let waiting = status_result(Some(&["links"]), " rvd_typed ");
        assert!(waiting.contains("<input type=\"hidden\" name=\"token\" value=\"rvd_typed\">"));
        assert!(!waiting.contains("id=\"status-token\""));
        assert!(waiting.contains(">Check again</button>"));
        let gone = status_result(None, "rvd_typed");
        assert!(!gone.contains("rvd_typed"));
        assert!(gone.contains("id=\"status-token\""));
        // A key that tries to leave its attribute is escaped.
        let hostile = status_result(Some(&["links"]), "\"><script>");
        assert!(!hostile.contains("<script>"));
    }

    #[test]
    fn the_lists_use_plain_words_and_pass_unknown_lines_through() {
        let plan = preflight(serde_json::json!({
            "scope": "s",
            "plan": {
                "organizations": [],
                "removes": ["applicable invitations, links and currently configured queued mail", "a line the server added"],
                "keeps": [
                    "the separate update list and Publish stores",
                    "external assets and delivered mail",
                    "security records and operational logs",
                    "separate update list and Publish stores",
                    "external assets, mail and security records"
                ],
                "sharedContentRequest": ""
            }
        }));
        let html = page(&nav(), &step(Kind::Account, &plan, None, &[]));
        for words in [
            "Invitations and sign-in links, and mail still waiting to be sent",
            "A line the server added",
            "Your address on the RichView update list, and stories published on RichView News",
            "Files you host elsewhere, and mail already delivered",
            "Security records and server logs",
            "Files you host elsewhere, mail already delivered, and security records",
        ] {
            assert!(html.contains(words), "{words}");
        }
        for jargon in [
            "queued mail",
            "Publish stores",
            "operational logs",
            "External assets",
        ] {
            assert!(!html.contains(jargon), "{jargon}");
        }
    }

    #[test]
    fn a_report_goes_by_its_title_with_its_address_small_under_it() {
        let mut plan = data_plan();
        plan.titles
            .insert("org1/quarter".to_owned(), "Q3 <results>".to_owned());
        let html = page(&nav(), &step(Kind::Data, &plan, None, &[]));
        assert!(html.contains("<span class=\"del-title\">Q3 &lt;results&gt;</span><code class=\"del-address\">org1/quarter</code>"));
        // A report with no readable title is listed by its address alone.
        assert!(html.contains("<li><code>org1/&lt;b&gt;forecast&lt;/b&gt;</code></li>"));
    }

    #[test]
    fn a_failed_data_deletion_says_some_data_may_be_gone_without_promising_either_way() {
        let html = data_unknown(&nav());
        assert!(html.contains(
            "Some of your data may already be deleted. The server could not tell how far it got."
        ));
        assert!(!html.contains("Do not assume"));
    }
}
