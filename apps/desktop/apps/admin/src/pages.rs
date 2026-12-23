//! Every page of the console with its place, and who may open it. The modules of the workspace declare theirs in the same
//! words, so that the two are easy to hold side by side.

use crate::{
    account::roles::Roles,
    apps::{agents::SharedAgents, web::WebApps},
    catalog::{
        For::{Any, Holders, Whole},
        Section::{Account, Apps, Billing, Connections, Directory, Reporting, Security},
        Spec, page, sheet,
    },
    connections::platforms::Platforms,
    directory::{
        audiences::Audiences, chart::Chart, duties::Duties, groups::Groups, import::Import,
        people::People, sharing::Sharing, units::Units,
    },
    home::Services,
    reporting::{audit::Audit, feedback::Feedback, reports::Reports, tasks::Tasks},
    security::{
        access::Access,
        alerts::Alerts,
        bring::Imports,
        export::Exports,
        posture::Posture,
        programs::Programs,
        retention::Retention,
        scim::Provisioning,
        signin::{Authentication, Domains, Passwords, Sessions, Transport},
        sso::Providers,
    },
    storage::Storage,
};

/// Who may read some incident: each is for whoever may do something about it.
const ALERTS: &[&str] = &[
    admin!("incidents.manage"),
    admin!("emergencystop.manage"),
    admin!("security.manage"),
    "mail.policy.manage",
    admin!("storage.manage"),
    admin!("tasks.manage"),
    "models.connections.manage",
    admin!("retention.manage"),
    "automation.connections.manage",
    "workspace.services.manage",
    admin!("setup.manage"),
];

#[rustfmt::skip]
pub static SPECS: &[Spec] = &[
    page("organization.users", Directory, "", 10, Holders(&["people.manage"]), sheet::<People>),
    page("organization.csvImport", Directory, "", 15, Holders(&["people.manage"]), sheet::<Import>),
    page("organization.groups", Directory, "", 20, Holders(&["organization.groups.manage"]), sheet::<Groups>),
    page("organization.audiences", Directory, "", 25, Holders(&["organization.groups.manage"]), sheet::<Audiences>),
    page("organization.units", Directory, "", 30, Any, sheet::<Units>),
    page("organization.orgRoles", Directory, "", 32, Holders(&["organization.roles.manage"]), sheet::<Duties>),
    page("organization.orgchart", Directory, "", 35, Any, sheet::<Chart>),
    page("organization.directorySettings", Directory, "", 40, Holders(&["organization.directory.manage"]), sheet::<Sharing>),
    page("console.apps", Apps, "", 0, Holders(&["workspace.services.manage"]), sheet::<Services>),
    page("apps.web", Apps, "", 20, Holders(&["identity.sso.manage"]), sheet::<WebApps>),
    page("identity.sharedagents", Apps, "", 46, Holders(&["identity.sharedagents.manage", "identity.serviceaccounts.manage"]), sheet::<SharedAgents>),
    page("identity.platforms", Connections, "", 10, Holders(&["identity.apps.manage"]), sheet::<Platforms>),
    page("organization.accessReview", Security, "access", 24, Holders(&["authorization.review.read", "audit.read"]), sheet::<Access>),
    page("identity.authentication", Security, "signIn", 10, Holders(&["identity.apps.manage"]), sheet::<Authentication>),
    page("identity.passwords", Security, "signIn", 15, Holders(&["identity.apps.manage"]), sheet::<Passwords>),
    page("identity.sessions", Security, "signIn", 25, Holders(&["identity.sessions.manage"]), sheet::<Sessions>),
    page("identity.sso", Security, "signIn", 29, Holders(&["identity.sso.manage"]), sheet::<Providers>),
    page("security.apps", Security, "access", 30, Holders(&["identity.apps.manage"]), sheet::<Programs>),
    page("identity.scim", Security, "signIn", 32, Holders(&["identity.scim.manage"]), sheet::<Provisioning>),
    page("organization.trustedDomains", Security, "protection", 22, Holders(&["organization.trusteddomains.manage"]), sheet::<Domains>),
    page("identity.transport", Security, "protection", 28, Holders(&["identity.transport.read"]), sheet::<Transport>),
    page("console.posture", Security, "", 12, Holders(&[admin!("security.manage")]), sheet::<Posture>),
    page("console.alerts", Security, "", 15, Holders(ALERTS), sheet::<Alerts>),
    page("console.retention", Security, "protection", 28, Holders(&[admin!("retention.manage")]), sheet::<Retention>),
    page("console.dataExport", Security, "protection", 29, Holders(&[admin!("export.manage")]), sheet::<Exports>),
    page("console.dataImport", Security, "protection", 30, Whole, sheet::<Imports>),
    page("console.storage", Billing, "", 20, Holders(&[admin!("storage.manage")]), sheet::<Storage>),
    page("console.audit", Reporting, "", 10, Holders(&["audit.read", "reports.read"]), sheet::<Audit>),
    page("console.tasks", Reporting, "", 15, Holders(&[admin!("tasks.manage"), admin!("events.read")]), sheet::<Tasks>),
    page("console.reports", Reporting, "", 20, Holders(&[admin!("reports.read"), "reports.read"]), sheet::<Reports>),
    page("console.feedback", Reporting, "", 28, Holders(&[admin!("reports.read")]), sheet::<Feedback>),
    page("console.roles", Account, "", 20, Holders(&[admin!("roles.manage"), "adminscopes.manage"]), sheet::<Roles>),
];
