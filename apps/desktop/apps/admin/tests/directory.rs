//! Directory: people, groups, departments and roles.

mod support;

use ows_ui::Language;
use support::{Walk, console};

/// What a walk writes is told apart by its language and by when it ran: each leaves what it made.
fn own(language: Language) -> String {
    let language = match language {
        Language::Chinese => "zh",
        _ => "en",
    };
    let since = std::time::SystemTime::UNIX_EPOCH.elapsed();
    format!(
        "{language}{}",
        since.map_or(0, |since| since.as_secs() % 100_000)
    )
}

fn people((look, language): (&str, Language)) {
    let Some(mut tour) = console("admin-people", look, language) else {
        return;
    };
    let guest = format!("mira.{}@example.com", own(language));
    tour.go("/p/organization.users", "record Grace Hopper");
    tour.shot("list");
    tour.step("menu Hannah Meyer · Demo", "suspend", "menu");
    tour.keys("escape");
    tour.click("search");
    tour.write("marcus");
    tour.step("record Marcus Chen · Demo", "suspend-one", "person");
    tour.step("change-role", "confirm", "role");
    tour.click("cancel");
    tour.step("place", "confirm", "place");
    tour.click("cancel");
    tour.step("profile", "confirm", "profile");
    tour.fill("location", "Lisbon");
    tour.agree();
    tour.shot("profile-saved");
    tour.step("suspend-one", "confirm", "suspend");
    tour.agree();
    tour.shot("suspended");
    tour.click("suspend-one");
    tour.settle("back");
    tour.step("depart", "confirm", "depart");
    tour.click("cancel");
    tour.step("remove", "confirm", "remove");
    tour.click("cancel");
    tour.click("close-details");
    tour.step("invite", "confirm", "invite");
    tour.step("confirm", "problem", "invite-missing");
    tour.fill("email", &guest);
    tour.choose("role", "guest");
    tour.step("confirm", "done", "invited");
    tour.click("done");
    tour.step("tab invitations", &format!("menu {guest}"), "invitations");
    tour.click(&format!("menu {guest}"));
    tour.step("revoke", "confirm", "revoke");
    tour.agree();
    tour.shot("revoked");
    tour.click("tab former");
    tour.later("former");
}
walks!(users, people);

fn units((look, language): (&str, Language)) {
    let Some(mut tour) = console("admin-units", look, language) else {
        return;
    };
    let new = format!("Field {}", own(language));
    tour.go("/p/organization.units", "unit Sales");
    tour.shot("tree");
    tour.click("unit Sales");
    tour.wait("edit");
    tour.later("unit");
    tour.step("add-below", "confirm", "create");
    tour.fill("name", &new);
    tour.agree();
    tour.wait(&format!("unit {new}"));
    tour.shot("created");
    tour.step("edit", "confirm", "edit");
    tour.fill("code", "FIELD");
    tour.agree();
    tour.drag(&format!("unit {new}"), "unit Finance", |tour| {
        tour.shot("dragged")
    });
    tour.later("moved");
    tour.step("move", "confirm", "move");
    tour.click("cancel");
    tour.step("archive", "confirm", "archive");
    tour.agree();
    tour.shot("archived");
    tour.click("unit Sales");
    tour.wait("heads");
    tour.step("heads", "confirm", "heads");
    tour.click("cancel");
    tour.step("space", "confirm", "space");
    tour.click("cancel");
    tour.step("tab members", "record Marcus Chen · Demo", "members");
    tour.step("assign", "confirm", "assign");
    tour.click("cancel");
    tour.step("record Marcus Chen · Demo", "close-details", "member");
    tour.click("close-details");
    tour.click("tab policies");
    tour.later("policies");
}
walks!(departments, units);

fn chart((look, language): (&str, Language)) {
    let Some(mut tour) = console("admin-chart", look, language) else {
        return;
    };
    tour.go("/p/organization.orgchart", "tile Elena Vance · Demo");
    tour.shot("top");
    tour.click("tile Elena Vance · Demo");
    tour.later("person");
    tour.step("focus", "confirm", "focus");
}
walks!(org_chart, chart);

fn import((look, language): (&str, Language)) {
    let Some(mut tour) = console("admin-import", look, language) else {
        return;
    };
    let person = format!("noor.{}@example.com", own(language));
    tour.go("/p/organization.csvImport", "preview");
    tour.click("text");
    tour.write(&format!(
        "email,name,title\n{person},Noor Idris,Analyst\nnobody,,"
    ));
    tour.click("preview");
    tour.later("wrong");
    tour.fill(
        "text",
        &format!("email,name,title\n{person},Noor Idris,Analyst"),
    );
    tour.click("preview");
    tour.wait("apply");
    tour.shot("preview");
    tour.click("apply");
    tour.wait_gone("apply");
    tour.later("applied");
    tour.click("tab departments");
    tour.wait("preview");
    tour.click("text");
    tour.write("department_path,department_code\n/Support/Night,NIGHT");
    tour.click("preview");
    tour.wait("apply");
    tour.shot("departments");
}
walks!(csv, import);
