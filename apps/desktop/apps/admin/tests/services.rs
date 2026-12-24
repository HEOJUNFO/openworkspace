//! What reaches beyond the workspace itself, against stand-ins on this computer: models, the workspace's agent, the
//! mail server and what is taken out of the workspace. Nothing here is a real service.

mod support;

use ows_ui::Language;
use support::{Walk, console, own};

fn models((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-models", look, language) else {
        return;
    };
    tour.go("/p/models.ai", "search-console");
    tour.later("roles");
    tour.go("/p/models.ai/connections", "connect");
    tour.later("connections");
    tour.go("/p/models.ai/features", "turn drive.search.semantic");
    tour.later("features");
    let feature = "turn copilot.assistant";
    if tour.sees(feature) {
        tour.click(feature);
        tour.later("turned");
        if tour.sees("confirm") {
            tour.agree();
        }
        tour.click(feature);
        tour.later("turned-back");
        if tour.sees("confirm") {
            tour.agree();
        }
    }
    if tour.sees("details copilot.assistant") {
        tour.step("details copilot.assistant", "close-details", "feature");
        tour.click("close-details");
    }
}
walks!(ai_models, models);

fn agent((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-agent", look, language) else {
        return;
    };
    tour.go("/p/copilot.agents/cadence", "change");
    tour.step("change", "confirm", "cadence");
    tour.fill("minutes", "45");
    tour.click("preview");
    tour.wait("preview said");
    tour.later("cadence-tried");
    tour.agree();
    tour.later("cadence-saved");
    tour.go("/p/copilot.skills", "own");
    tour.later("skills");
}
walks!(the_agent, agent);

fn mail((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-mail", look, language) else {
        return;
    };
    let name = format!("Invoices {}", own(language));
    tour.go("/p/mail.settings/rules", "access");
    assert!(tour.reach("new-rule"));
    tour.click("new-rule");
    tour.wait("name");
    tour.fill("name", &name);
    tour.fill("subject", "invoice");
    tour.shot("rule");
    tour.agree();
    tour.wait(&format!("record {name}"));
    tour.later("rules");
    tour.click(&format!("menu {name}"));
    tour.step("delete", "confirm", "rule-delete");
    tour.agree();
    tour.wait_gone(&format!("record {name}"));
    let alias = format!("sales-{}@openworkspace.test", own(language));
    tour.go("/p/mail.settings/mailboxes", "give");
    assert!(tour.reach("new-alias"));
    tour.later("mailboxes");
    tour.click("new-alias");
    tour.wait("alias");
    tour.fill("alias", &alias);
    tour.choose("mailbox", "alice@openworkspace.test");
    tour.shot("alias");
    tour.agree();
    tour.wait(&format!("record {alias}"));
    tour.click(&format!("menu {alias}"));
    tour.step("remove", "confirm", "alias-remove");
    tour.agree();
    tour.wait_gone(&format!("record {alias}"));
}
walks!(mail_server, mail);

fn exports((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-export", look, language) else {
        return;
    };
    tour.go("/p/console.dataExport", "start");
    tour.step("start", "confirm", "form");
    tour.agree();
    tour.later("started");
    tour.go("/p/console.posture", "evaluate");
    tour.click("evaluate");
    tour.later("posture");
    tour.go("/p/console.alerts/patrol", "patrol");
    tour.click("patrol");
    tour.later("patrol");
    if tour.sees("confirm") {
        tour.agree();
        tour.later("patrolled");
    }
}
walks!(taking_data_out, exports);

/// Where a gateway would be: nothing listens there, and the test of it has to say so.
fn gateway((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-gateway", look, language) else {
        return;
    };
    tour.go("/p/mail.settings/rules", "access");
    assert!(tour.reach("gateway"));
    tour.step("gateway", "confirm", "form");
    tour.click("on");
    tour.fill("host", "127.0.0.1");
    tour.fill("port", "3329");
    tour.fill("from", "noreply@openworkspace.test");
    tour.agree();
    assert!(tour.reach("gateway-test"));
    tour.later("saved");
    tour.step("gateway-test", "done", "tested");
    tour.click("done");
    tour.click("gateway");
    tour.wait("confirm");
    tour.click("on");
    tour.agree();
    tour.wait_gone("gateway-test");
    tour.shot("off");
}
walks!(a_mail_gateway, gateway);

fn releases((look, language): (&str, Language)) {
    let Some(mut tour) = console("do-releases", look, language) else {
        return;
    };
    let name = format!("Careful tone {}", own(language));
    tour.go("/p/models.releases", "propose");
    for turn in ["first", "second"] {
        tour.click("propose");
        tour.wait("confirm");
        tour.fill("name", &format!("{name} {turn}"));
        tour.fill("key", "expense_pre_review");
        tour.fill("prompt", "Check the receipt before the amount.");
        tour.agree();
    }
    tour.wait("compare");
    tour.later("proposed");
    for (what, picture) in [("cost ", "cost"), ("try ", "tried")] {
        let button = tour.first(what).expect("a release that can be tried");
        tour.step(&button, "done", picture);
        tour.click("done");
        tour.wait_gone("done");
    }
    tour.click("compare");
    tour.later("compare");
    if tour.sees("cancel") {
        tour.click("cancel");
    } else if tour.sees("done") {
        tour.click("done");
    }
    if tour.first("promote ").is_some() {
        tour.step("roll-out", "confirm", "roll-out");
        tour.click("cancel");
        tour.wait_gone("cancel");
        let button = tour.first("promote ").expect("a release that passed");
        tour.step(&button, "confirm", "promote");
        tour.agree();
        tour.later("promoted");
        let button = tour.first("back ").expect("a release that is in use");
        tour.step(&button, "confirm", "roll-back");
        tour.agree();
        tour.later("rolled-back");
    }
    tour.click("guards");
    tour.later("guards");
}
walks!(ai_releases, releases);
