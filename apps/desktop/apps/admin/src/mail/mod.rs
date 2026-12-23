//! Apps, Mail: how people get their mail. The organization's own mail server with its domains, mailboxes and rules, the
//! accounts members connect, bringing old mail in, and what became of the mail that was sent.

mod delivery;
mod external;
mod imports;
mod mailboxes;
mod migration;
mod routing;
mod rules;
mod server;
mod shared;

use crate::common::*;
use ows_api::{
    admin::setting_list::Setting,
    mail::{
        AccessPolicyGet, AccessPolicyGetInput, AccessPolicyGetOutput as Access, AdminOverviewGet,
        AdminOverviewGetInput, AdminOverviewGetOutput as Overview, DeliverabilityCheckOutput,
        ExternalGet, ExternalGetInput, ExternalGetOutput as Rule, ExternalPolicyGet,
        ExternalPolicyGetInput, ExternalPolicyGetOutput as Providers, GatewayGet, GatewayGetInput,
        GatewayGetOutput as Gateway, SecurityPolicyGet, SecurityPolicyGetInput,
        SecurityPolicyGetOutput as Security,
    },
};

type Page = Board<Mail>;

/// The most people a list of this page holds for a choice.
const MANY: i64 = 200;

pub struct Mail {
    settings: [Entity<Settings>; 5],
    accounts: Entity<Records<external::Linked>>,
    mailboxes: Entity<Records<mailboxes::Row>>,
    senders: Entity<Records<ows_api::mail::admin_overview_get::ServiceSender>>,
    shared: Entity<Records<ows_api::mail::shared_list::SharedItem>>,
    aliases: Entity<Records<ows_api::mail::alias_list::Aliase>>,
    filters: Entity<Records<ows_api::mail::org_rule_list::Rule>>,
    jobs: Entity<Records<ows_api::mail::import_job_get::Job>>,
    imports: Entity<Records<ows_api::mail::import_get::Import>>,
    sent: Entity<Records<delivery::Sent>>,
    /// Whose rules for mail from and to outside are shown.
    target: (String, Option<String>),
    /// The last check of a domain's records, which stays while the person looks around.
    report: Option<DeliverabilityCheckOutput>,
}
#[derive(Default)]
pub struct Read {
    overview: Overview,
    providers: Option<Providers>,
    access: Option<Access>,
    security: Option<Security>,
    gateway: Option<Gateway>,
    rule: Option<Rule>,
}

/// The tab a setting of Mail stands on, by its key. Those with a form of their own on a tab are not listed again.
fn tab_of(key: &str) -> Option<&'static str> {
    let own = [
        "mail.external.",
        "mail.externalAccounts.",
        "mail.connect.providers",
        "mail.imap.preset",
    ];
    if own.iter().any(|head| key.starts_with(head)) {
        return None;
    }
    let tabs: [(&str, &[&str]); 4] = [
        (
            "external",
            &[
                "mail.google.",
                "mail.microsoft.",
                "mail.imap.",
                "mail.connect.",
                "mail.sync.",
            ],
        ),
        ("migration", &["mail.import."]),
        ("delivery", &["mail.delivery."]),
        ("server", &["mail.native.", "mail.selfHosted"]),
    ];
    let found = tabs
        .iter()
        .find(|(_, heads)| heads.iter().any(|head| key.starts_with(head)));
    Some(found.map_or("rules", |(tab, _)| *tab))
}
const WITH_SETTINGS: [&str; 5] = ["external", "rules", "migration", "delivery", "server"];

impl Made for Mail {
    fn new(window: &mut Window, cx: &mut Context<Page>) -> Self {
        let settings = WITH_SETTINGS.map(|tab| {
            let keep = move |setting: &Setting| {
                setting.module == "mail" && tab_of(&setting.key) == Some(tab)
            };
            Settings::new(Scope::Organization, keep, window, cx)
        });
        Self {
            settings,
            accounts: external::list(window, cx),
            mailboxes: mailboxes::list(window, cx),
            senders: mailboxes::senders(window, cx),
            shared: shared::list(window, cx),
            aliases: shared::aliases(window, cx),
            filters: rules::list(window, cx),
            jobs: migration::list(window, cx),
            imports: imports::list(window, cx),
            sent: delivery::list(window, cx),
            target: ("organization".into(), None),
            report: None,
        }
    }
}

/// What the capabilities of the mail server answer while there is none is no failure of the page.
fn if_any<T>(answer: Answer<T>) -> Answer<Option<T>> {
    match answer {
        Ok(answer) => Ok(Some(answer)),
        Err(CallError::Refused(_)) => Ok(None),
        Err(error) => Err(error),
    }
}
fn overview(api: &Api, view: &str) -> Answer<Overview> {
    api.call::<AdminOverviewGet>(&AdminOverviewGetInput {
        view: Some(view.into()),
        limit: Some(MANY),
        ..Default::default()
    })
}

impl Sheet for Mail {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["mail.", admin!("setting"), "organization.domain"];

    fn read(&self, at: &Route, _: &App) -> Reading<Read> {
        let tab = at.part(0).unwrap_or("overview").to_owned();
        let (scope, id) = self.target.clone();
        reading(move |api| {
            let view = match tab.as_str() {
                "mailboxes" | "migration" => "mailboxes",
                "external" => "external",
                _ => "summary",
            };
            let mut read = Read {
                overview: overview(api, view)?,
                ..Default::default()
            };
            let ready = read.overview.ready;
            match tab.as_str() {
                "external" | "setup" => {
                    let input = ExternalPolicyGetInput {};
                    read.providers = if_any(api.call::<ExternalPolicyGet>(&input))?;
                }
                "rules" if ready => {
                    let input = AccessPolicyGetInput::default();
                    read.access = if_any(api.call::<AccessPolicyGet>(&input))?;
                    let input = SecurityPolicyGetInput {};
                    read.security = if_any(api.call::<SecurityPolicyGet>(&input))?;
                    let input = GatewayGetInput {};
                    read.gateway = if_any(api.call::<GatewayGet>(&input))?;
                    let input = ExternalGetInput { scope, id };
                    read.rule = if_any(api.call::<ExternalGet>(&input))?;
                }
                _ => {}
            }
            Ok(read)
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.page.mail.settings")
    }
    fn tabs(&self, _: &Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("overview", "admin.mail.admin.tabs.overview"),
            ("domains", "admin.mail.admin.tabs.domains"),
            ("external", "admin.mail.admin.tabs.external"),
            ("mailboxes", "admin.mail.admin.tabs.mailboxes"),
            ("rules", "admin.mail.admin.tabs.rules"),
            ("migration", "admin.mail.admin.tabs.migration"),
            ("delivery", "admin.mail.admin.tabs.delivery"),
            ("server", "admin.mail.admin.tabs.server"),
        ]
    }
    fn draw(board: &Page, read: &Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        let tab = board.tab();
        let help = cx.text(&format!("admin.mail.admin.tabs.{tab}Help"));
        let mut parts = vec![quiet(help, cx).into_any_element()];
        let needs_server = matches!(tab, "mailboxes" | "migration" | "rules");
        if needs_server && !read.overview.ready {
            parts.push(server::draw_needed(cx));
        } else {
            parts.extend(match tab {
                "domains" => server::draw_domains(read, cx),
                "external" => external::draw(board, read, cx),
                "mailboxes" => {
                    let mut parts = mailboxes::draw(board, read, cx);
                    parts.extend(shared::draw(board, read, cx));
                    parts
                }
                "rules" => {
                    let mut parts = routing::draw(read, cx);
                    parts.extend(rules::draw(board, read, cx));
                    parts
                }
                "migration" => {
                    let mut parts = migration::draw(board, read, cx);
                    parts.extend(imports::draw(board, read, cx));
                    parts
                }
                "delivery" => delivery::draw(board, read, cx),
                "server" => server::draw_connection(read, cx),
                _ => server::draw_setup(read, cx),
            });
        }
        let settings = WITH_SETTINGS.iter().position(|one| *one == tab);
        if let Some(at) = settings {
            parts.extend(managed(&board.sheet.settings[at], cx));
        }
        Body::Parts(parts)
    }
    fn went(board: &mut Page, _: &mut Window, _: &mut Context<Page>) {
        // Each tab asks the mail server for something else.
        board.read = Default::default();
    }
    fn again(&mut self, cx: &mut Context<Page>) {
        self.accounts.update(cx, |list, cx| list.again(cx));
        self.mailboxes.update(cx, |list, cx| list.again(cx));
        self.senders.update(cx, |list, cx| list.again(cx));
        self.shared.update(cx, |list, cx| list.again(cx));
        self.aliases.update(cx, |list, cx| list.again(cx));
        self.filters.update(cx, |list, cx| list.again(cx));
        self.jobs.update(cx, |list, cx| list.again(cx));
        self.imports.update(cx, |list, cx| list.again(cx));
    }
}

/// A list that stands between other parts of a tab.
fn within<R: Clone + std::marker::Send + 'static>(list: &Entity<Records<R>>, height: f32) -> Div {
    div().h(px(height)).child(list.clone())
}

#[cfg(test)]
mod tests {
    use super::tab_of;

    #[test]
    fn a_setting_stands_on_the_tab_its_key_names() {
        assert_eq!(tab_of("mail.google.clientId"), Some("external"));
        assert_eq!(tab_of("mail.import.url"), Some("migration"));
        assert_eq!(tab_of("mail.native.mode"), Some("server"));
        assert_eq!(tab_of("mail.delivery.retentionDays"), Some("delivery"));
        assert_eq!(tab_of("mail.send.undo"), Some("rules"));
        assert_eq!(tab_of("mail.external.inbound"), None);
    }
}
