//! Every form a page of the console opens from a button of its own: that it opens and what it asks. What is sent with
//! one is in the walks of its own part.

mod support;

use ows_ui::{Language, tour::Tour};
use std::time::Duration;
use support::{Walk, console};

/// Where, and the buttons there.
type Forms = &'static [(&'static str, &'static [&'static str])];
const DIRECTORY: Forms = &[
    ("organization.groups", &["create-group", "create-dynamic"]),
    ("organization.audiences", &["create-audience"]),
    ("organization.orgRoles", &["create"]),
    ("organization.orgRoles/holders", &["assign", "import"]),
    ("organization.orgRoles/conflicts", &["forbid"]),
    (
        "organization.directorySettings",
        &["add-field", "change-smallest"],
    ),
    ("notifications.notices", &["write"]),
];
const APPS: Forms = &[
    ("apps.web", &["add"]),
    ("drive.files", &["record Q4 renewal forecast > transfer"]),
    ("drive.team-drives", &["create-drive"]),
    ("drive.labels", &["create-label"]),
    ("calendar.settings", &["add-provider"]),
    ("calendar.resources", &["add-room"]),
    ("calendar.resources/buildings", &["add-building"]),
    ("rtc.settings", &["relays"]),
    ("outbound.settings", &["test"]),
    ("projects.settings", &["policy"]),
    ("approvals.management", &["create"]),
    ("sites.settings", &["designate"]),
    ("contacts.external", &["create", "import"]),
    ("identity.sharedagents", &["create"]),
];
const DOCUMENTS: Forms = &[
    ("office.document-management", &["add"]),
    ("office.document-management/categories", &["category"]),
    ("office.document-branding", &["edit"]),
    ("chat.settings/emoji", &["upload-emoji"]),
    ("notifications.settings/push", &["gateway"]),
    ("drive.protected", &["protect"]),
];
const MAIL: Forms = &[
    ("mail.settings/external", &["providers"]),
    (
        "mail.settings/mailboxes",
        &["give", "give-sender", "new-shared", "new-alias"],
    ),
    (
        "mail.settings/rules",
        &["new-rule", "access", "security", "gateway", "gateway-test"],
    ),
    ("mail.settings/migration", &["start-one", "start-many"]),
    ("mail.settings/delivery", &["records", "check", "send-test"]),
];
const INTELLIGENCE: Forms = &[
    ("models.ai/connections", &["connect"]),
    ("models.learning/datasets", &["dataset"]),
    ("models.learning", &["policy"]),
    (
        "models.releases",
        &["register", "propose", "guards", "roll-out", "compare"],
    ),
    ("models.disclosure", &["change"]),
    ("models.processes/imports", &["import"]),
    ("copilot.agents/cadence", &["change"]),
    ("copilot.agents/pending", &["sweep"]),
];
const CONNECTIONS: Forms = &[
    ("identity.platforms/targets", &["add-webhook"]),
    ("automation.connectors", &["add"]),
    ("automation.connections", &["add"]),
    ("automation.datasync", &["add"]),
    ("automation.datasync/personal", &["prune"]),
];
const SECURITY: Forms = &[
    ("identity.sso", &["add"]),
    ("security.apps/accounts", &["create"]),
    ("identity.scim", &["create"]),
    ("organization.trustedDomains", &["add"]),
    ("console.retention", &["add", "check"]),
    ("console.retention/holds", &["add"]),
    ("console.dataExport", &["start"]),
    ("console.storage", &["change"]),
    ("console.audit", &["filters"]),
];
const ACCOUNT: Forms = &[
    ("organization.account", &["change", "heads", "seats"]),
    (
        "console.brand",
        &["change-names", "change-look", "add-link"],
    ),
    ("console.startPage", &["change", "add-group"]),
    ("console.roles", &["assign", "delegate"]),
    ("console.roles/roles", &["create"]),
    ("organization.domains", &["add-domain"]),
    ("localization.packs", &["manage zh-CN > glossary"]),
    ("region.settings/regions", &["register"]),
    ("region.settings", &["test-policy"]),
    ("console.https", &["change-address", "change-certificate"]),
    ("console.cluster", &["make-token"]),
    ("organization.organizations", &["create-organization"]),
];

/// Opens one form, takes its picture and closes it. Answers what went wrong. `first > button` presses `first` before.
fn open(tour: &mut Tour, path: &str, button: &str) -> Option<String> {
    let wait = |tour: &mut Tour, names: &[&str]| {
        (0..30).any(|_| {
            tour.pass(Duration::from_millis(150));
            names.iter().any(|name| tour.sees(name))
        })
    };
    tour.go(&format!("/p/{path}"), "search-console");
    let button = match button.split_once(" > ") {
        Some((first, button)) => {
            if !tour.reach(first) {
                return Some(format!("{path}: there is no {first}"));
            }
            tour.click(first);
            button
        }
        None => button,
    };
    if !tour.reach(button) {
        tour.shot(&format!("{}-{button}-lost", path.replace('/', "-")));
        return Some(format!("{path}: there is no {button}"));
    }
    tour.click(button);
    if !wait(tour, &["confirm", "close-details"]) {
        tour.shot(&format!("{}-{button}-lost", path.replace('/', "-")));
        return Some(format!("{path}: {button} opens nothing"));
    }
    tour.later(&format!("{}-{button}", path.replace('/', "-")));
    let close = if tour.sees("confirm") {
        "cancel"
    } else {
        "close-details"
    };
    tour.click(close);
    tour.wait_gone(close);
    None
}
fn all(name: &str, forms: Forms, (look, language): (&str, Language)) {
    let Some(mut tour) = console("forms", look, language) else {
        return;
    };
    let mut problems = vec![];
    for (path, buttons) in forms {
        for button in *buttons {
            problems.extend(open(&mut tour, path, button));
        }
    }
    assert!(problems.is_empty(), "{name}: {problems:#?}");
}

macro_rules! forms {
    ($($name:ident $forms:ident)*) => { $(
        mod $name {
            fn walk(look: (&str, ows_ui::Language)) {
                super::all(stringify!($name), super::$forms, look);
            }
            crate::walks!(forms, walk);
        }
    )* };
}
forms!(
    directory DIRECTORY
    apps APPS
    documents DOCUMENTS
    mail MAIL
    intelligence INTELLIGENCE
    connections CONNECTIONS
    security SECURITY
    account ACCOUNT
);
