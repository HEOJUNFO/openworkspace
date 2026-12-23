//! Every page of the console and every tab of it, one after the other: that it opens, reads what it shows and does not
//! fail. What is done on a page is in the walks of its own part.

mod support;

use ows_ui::{Language, tour::Tour};
use std::time::Duration;
use support::{Walk, console};

/// The pages, by the parts of the console, with their tabs. The first tab is the one a page opens with.
const DIRECTORY: &[(&str, &[&str])] = &[
    ("organization.users", &["invitations", "former"]),
    ("organization.csvImport", &["departments"]),
    ("organization.groups", &[]),
    ("organization.audiences", &[]),
    ("organization.units", &[]),
    ("organization.orgRoles", &["holders", "conflicts"]),
    ("organization.orgchart", &[]),
    ("organization.directorySettings", &[]),
    ("notifications.notices", &[]),
];
const APPS: &[(&str, &[&str])] = &[
    ("console.apps", &[]),
    ("apps.web", &[]),
    ("drive.files", &[]),
    ("drive.team-drives", &[]),
    ("drive.labels", &[]),
    ("calendar.settings", &["abilities", "settings"]),
    ("calendar.resources", &["buildings"]),
    ("rtc.settings", &[]),
    ("outbound.settings", &[]),
    ("projects.settings", &[]),
    ("automation.flows", &["times"]),
    ("approvals.management", &[]),
    ("sites.settings", &[]),
    ("contacts.external", &[]),
    ("identity.sharedagents", &[]),
];
const TALK: &[(&str, &[&str])] = &[
    (
        "mail.settings",
        &[
            "domains",
            "external",
            "mailboxes",
            "rules",
            "migration",
            "delivery",
            "server",
        ],
    ),
    (
        "chat.settings",
        &["spaces", "connections", "emoji", "service"],
    ),
    (
        "notifications.settings",
        &["attention", "alerts", "metrics", "push"],
    ),
];
const DOCUMENTS: &[(&str, &[&str])] = &[
    ("exchange.settings", &[]),
    ("office.document-management", &["categories"]),
    ("office.document-branding", &[]),
    (
        "knowledge",
        &["search", "terms", "mappings", "conflicts", "settings"],
    ),
];
const INTELLIGENCE: &[(&str, &[&str])] = &[
    (
        "models.ai",
        &["connections", "models", "features", "policies", "usage"],
    ),
    ("models.learning", &["feedback", "datasets", "trials"]),
    ("models.releases", &[]),
    ("models.disclosure", &["audit", "inspect"]),
    (
        "copilot.agents",
        &["cadence", "meetings", "spaces", "pending", "activity"],
    ),
    ("copilot.skills", &[]),
    ("copilot.setup", &[]),
    ("models.processes", &["traces", "imports"]),
];
const CONNECTIONS: &[(&str, &[&str])] = &[
    ("identity.platforms", &["platforms"]),
    (
        "automation.connectors",
        &["waiting", "added", "presets", "usage"],
    ),
    ("automation.connections", &["waiting", "health", "agents"]),
    ("automation.datasync", &["nodes", "personal"]),
    ("console.developers", &["events", "apps", "subscriptions"]),
];
const SECURITY: &[(&str, &[&str])] = &[
    (
        "organization.accessReview",
        &["subject", "resource", "policies"],
    ),
    ("identity.authentication", &["groups", "help"]),
    ("identity.passwords", &[]),
    ("identity.sessions", &["people"]),
    ("drive.protected", &["browsers"]),
    ("identity.sso", &[]),
    ("security.apps", &["accounts"]),
    ("identity.scim", &[]),
    ("organization.trustedDomains", &[]),
    ("identity.transport", &[]),
    ("console.posture", &[]),
    ("console.alerts", &["incidents", "patrol"]),
    ("console.access", &[]),
];
const DATA: &[(&str, &[&str])] = &[
    ("console.retention", &["holds"]),
    ("console.dataExport", &[]),
    ("console.dataImport", &["history"]),
    ("console.storage", &["members", "drives", "cleanup"]),
    ("console.audit", &[]),
    ("console.tasks", &["queues"]),
    ("console.reports", &["apps", "activity"]),
    ("console.feedback", &[]),
    ("region.operations", &[]),
    ("console.restore", &[]),
];
const ACCOUNT: &[(&str, &[&str])] = &[
    ("organization.account", &[]),
    ("organization.starterPacks", &[]),
    ("workspace.featureSuites", &[]),
    ("console.brand", &[]),
    ("console.interface", &[]),
    ("console.startPage", &[]),
    ("console.roles", &["roles"]),
    ("organization.domains", &[]),
    ("localization.packs", &[]),
    ("region.settings", &["services", "departments", "regions"]),
    ("console.https", &[]),
    ("console.cluster", &[]),
    ("organization.organizations", &[]),
];

fn show(tour: &mut Tour, path: &str, problems: &mut Vec<String>) {
    // A page of the console's own has a dot in its name; without one it is the page of a module's settings.
    let way = if path.contains('.') { "/p" } else { "" };
    tour.go(&format!("{way}/{path}"), "search-console");
    let mut waited = 0;
    loop {
        tour.pass(Duration::from_millis(250));
        waited += 1;
        // What a page asks for once it has read its own part comes after the first answer.
        if (waited > 2 && !tour.sees("waiting")) || waited > 40 {
            break;
        }
    }
    tour.shot(&path.replace('/', "-"));
    if tour.sees("waiting") {
        problems.push(format!("{path} still waits"));
    }
    if tour.sees("retry") {
        problems.push(format!("{path} was not read"));
    }
    if tour.sees("lost") {
        problems.push(format!("{path} is not there"));
    }
}
fn all(pages: &[(&str, &[&str])], (look, language): (&str, Language)) {
    let Some(mut tour) = console("all", look, language) else {
        return;
    };
    let mut problems = vec![];
    for (page, tabs) in pages {
        show(&mut tour, page, &mut problems);
        for tab in *tabs {
            show(&mut tour, &format!("{page}/{tab}"), &mut problems);
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

macro_rules! galleries {
    ($($name:ident $pages:ident)*) => { $(
        mod $name {
            fn walk(look: (&str, ows_ui::Language)) {
                super::all(super::$pages, look);
            }
            crate::walks!(pages, walk);
        }
    )* };
}
galleries!(
    directory DIRECTORY
    apps APPS
    talk TALK
    documents DOCUMENTS
    intelligence INTELLIGENCE
    connections CONNECTIONS
    security SECURITY
    data DATA
    account ACCOUNT
);
