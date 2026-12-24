//! What an administrator changes, each done, seen on the screen and taken back again: settings, rules, roles, ways to
//! sign in and what programs are given.

mod support;

use base64::Engine;
use ows_ui::Language;
use support::{Walk, console, own};

fn settings((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-settings", look, language) else {
        return;
    };
    let change = "change files.maxUploadMegabytes";
    tour.go("/files", change);
    tour.click(change);
    tour.wait("value");
    tour.fill("value", "300");
    tour.agree();
    tour.wait("value files.maxUploadMegabytes");
    tour.later("changed");
    tour.click("more files.maxUploadMegabytes");
    tour.step("history", "done", "history");
    tour.click("done");
    tour.click("more files.maxUploadMegabytes");
    tour.click("inherit");
    if tour.sees("confirm") {
        tour.shot("inherit");
        tour.agree();
    }
    tour.later("inherited");
}
walks!(a_setting, settings);

fn labels((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-labels", look, language) else {
        return;
    };
    let name = format!("Contract {}", own(language));
    tour.go("/p/drive.labels", "create-label");
    tour.click("create-label");
    tour.wait("name");
    tour.fill("name", &name);
    tour.agree();
    tour.wait(&format!("record {name}"));
    tour.shot("created");
    tour.click(&format!("menu {name}"));
    tour.step("archive", "confirm", "archive");
    tour.agree();
    tour.later("archived");
}
walks!(a_label, labels);

fn retention((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-retention", look, language) else {
        return;
    };
    let name = format!("Meetings {}", own(language));
    tour.go("/p/console.retention", "add");
    tour.click("add");
    tour.wait("name");
    tour.fill("name", &name);
    tour.choose("app", "admin.retention.app.calendar");
    tour.fill("days", "400");
    tour.shot("rule");
    tour.agree();
    tour.wait(&format!("record {name}"));
    tour.shot("created");
    tour.click(&format!("menu {name}"));
    tour.step("turn", &format!("record {name}"), "turned");
    tour.click(&format!("menu {name}"));
    tour.step("delete", "confirm", "delete");
    tour.agree();
    tour.wait_gone(&format!("record {name}"));
    tour.click("tab check");
    tour.wait("resource");
    tour.fill("resource", "a-message");
    tour.click("check");
    tour.later("checked");
}
walks!(a_retention_rule, retention);

fn roles((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-roles", look, language) else {
        return;
    };
    let name = format!("Help desk {}", own(language));
    tour.go("/p/console.roles/roles", "create");
    tour.click("create");
    tour.wait("name");
    tour.fill("name", &name);
    tour.click("privileges people.manage");
    tour.shot("role");
    tour.agree();
    tour.wait(&format!("record {name}"));
    tour.shot("created");
    tour.step(&format!("record {name}"), "done", "role-open");
    tour.click("done");
    tour.go("/p/console.roles", "assign");
    tour.step("assign", "confirm", "assign");
    tour.click("cancel");
    tour.go("/p/console.roles/roles", &format!("menu {name}"));
    tour.click(&format!("menu {name}"));
    tour.step("delete", "confirm", "delete");
    tour.agree();
    tour.wait_gone(&format!("record {name}"));
}
walks!(a_role, roles);

/// The provider is one that is nowhere: `example.com` belongs to nobody.
fn sign_in((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-sign-in", look, language) else {
        return;
    };
    let name = format!("Partner {}", own(language));
    tour.go("/p/identity.sso", "add");
    tour.click("add");
    tour.wait("protocol oidc");
    tour.click("protocol oidc");
    tour.fill("name", &name);
    tour.fill("issuer", "https://sign-in.example.com");
    tour.fill("client", "workspace-tour");
    tour.shot("provider");
    tour.agree();
    tour.later("provider-added");
    if tour.sees("done") {
        tour.click("done");
    }
    tour.wait(&format!("menu {name}"));
    tour.click(&format!("menu {name}"));
    tour.step("remove", "confirm", "provider-remove");
    tour.agree();
    tour.wait_gone(&format!("record {name}"));

    let name = format!("Staff sync {}", own(language));
    tour.go("/p/identity.scim", "create");
    tour.click("create");
    tour.wait("name");
    tour.fill("name", &name);
    tour.click("confirm");
    tour.wait("copy-secret");
    tour.later("token");
    tour.click("done");
    tour.later("tokens");
}
walks!(a_way_to_sign_in, sign_in);

fn programs((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-programs", look, language) else {
        return;
    };
    let name = format!("Nightly report {}", own(language));
    tour.go("/p/security.apps/accounts", "create");
    tour.click("create");
    tour.wait("name");
    tour.fill("name", &name);
    tour.fill("purpose", "Collects the figures of the day.");
    let person = tour
        .first("responsible ")
        .expect("someone to answer for it");
    tour.click(&person);
    tour.shot("account");
    tour.click("confirm");
    tour.wait("done");
    tour.later("account-secret");
    tour.click("done");
    tour.wait(&format!("menu {name}"));
    tour.step(&format!("menu {name}"), "revoke", "account-menu");
    tour.step("reach", "done", "account-reach");
    tour.click("done");
    tour.click(&format!("menu {name}"));
    tour.step("revoke", "confirm", "account-revoke");
    tour.agree();
    tour.later("account-revoked");
}
walks!(a_program, programs);

fn groups((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-groups", look, language) else {
        return;
    };
    let name = format!("Reviewers {}", own(language));
    tour.go("/p/organization.groups", "create-group");
    tour.click("create-group");
    tour.wait("name");
    tour.fill("name", &name);
    tour.agree();
    // Who makes a group goes on in it.
    tour.wait("add-members");
    tour.shot("created");
    tour.click("all-groups");
    tour.wait(&format!("record {name}"));
    tour.later("list");
    tour.click(&format!("record {name}"));
    tour.wait("add-members");
    tour.step("add-members", "confirm", "add");
    tour.click("who");
    tour.write("marcus");
    tour.wait("found Marcus Chen · Demo");
    tour.click("found Marcus Chen · Demo");
    tour.agree();
    tour.later("members");
    tour.step("delete-group", "confirm", "delete");
    tour.agree();
    tour.later("deleted");
    tour.go("/p/organization.groups", "create-dynamic");
    tour.click("create-dynamic");
    tour.wait("add-condition");
    tour.shot("dynamic");
}
walks!(a_group, groups);

fn drives((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-drives", look, language) else {
        return;
    };
    tour.go("/p/drive.team-drives", "record Policies");
    tour.click("record Policies");
    tour.wait("add-member");
    tour.later("drive");
    for button in ["add-member", "limit", "governance"] {
        tour.step(button, "confirm", button);
        tour.click("cancel");
        tour.wait_gone("cancel");
    }
}
walks!(a_shared_drive, drives);

fn regions((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-regions", look, language) else {
        return;
    };
    let region = format!("test-{}", own(language));
    tour.go("/p/region.settings/regions", "register");
    tour.step("register", "confirm", "register");
    tour.fill("id", &region);
    tour.fill("name", "Test region");
    tour.fill("place", "On this computer");
    tour.agree();
    let remove = format!("remove {region}");
    tour.wait(&remove);
    tour.shot("registered");
    tour.click("tab move");
    tour.wait("plan");
    tour.step("plan", "confirm", "plan");
    tour.choose("target", &region);
    tour.agree();
    tour.wait("cancel-move");
    tour.later("planned");
    tour.click("cancel-move");
    tour.wait_gone("cancel-move");
    tour.shot("cancelled");
    tour.click("tab regions");
    tour.wait(&remove);
    tour.step(&remove, "confirm", "remove");
    tour.agree();
    tour.wait_gone(&remove);
}
walks!(a_region, regions);

fn company_home((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-company-home", look, language) else {
        return;
    };
    let link = format!("Handbook {}", own(language));
    tour.go("/p/sites.settings", "designate");
    if !tour.sees("look") {
        tour.step("designate", "confirm", "designate");
        let site = tour.first("site ").expect("the organization has a Site");
        tour.click(&site);
        tour.agree();
        tour.wait("look");
    }
    tour.later("designated");
    tour.step("look", "confirm", "look");
    tour.fill("name", "Northstar");
    tour.agree();
    tour.wait("link");
    tour.step("link", "confirm", "link");
    tour.fill("label", &link);
    tour.fill("page", "index.html");
    tour.agree();
    tour.later("linked");
}
walks!(the_company_home, company_home);

/// A green square of 64 by 64 dots.
const PICTURE: &str = "iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAIAAAAlC+aJAAAAT0lEQVR42u3PQQkAAAgEsEthKGta1Ai+hcEKLDX9WgQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQELgvTNzDxMK+3UQAAAABJRU5ErkJggg==";

fn emoji((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-emoji", look, language) else {
        return;
    };
    let name = format!("green_{}", own(language));
    let path = std::env::temp_dir().join(format!("{name}.png"));
    let picture = base64::engine::general_purpose::STANDARD.decode(PICTURE);
    std::fs::write(&path, picture.unwrap()).unwrap();
    tour.go("/p/chat.settings/emoji", "upload-emoji");
    tour.answer([path.clone()]);
    tour.step("upload-emoji", "confirm", "upload");
    tour.agree();
    let _ = std::fs::remove_file(path);
    tour.wait(&format!("record {name}"));
    tour.later("uploaded");
    tour.click(&format!("menu {name}"));
    tour.step("remove", "confirm", "remove");
    tour.agree();
    tour.wait_gone(&format!("record {name}"));
    tour.go("/p/notifications.settings/push", "gateway");
    tour.click("gateway");
    tour.later("gateway");
}
walks!(an_emoji, emoji);
