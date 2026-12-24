//! Templates: one made quickly, and one with branches and sections.

use crate::common::*;
use ows_ui::Language;

/// The pane of the designer, and where the first step of a route stands in it.
const DESIGN: &str = "design";
const NODE: &str = "/chainSpec/nodes/0";

#[test]
#[ignore = "needs a workspace that runs"]
fn makes_a_template_quickly() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-templates", look, language) else {
            return;
        };
        let chinese = language == Language::Chinese;
        tour.click("templates");
        tour.wait("templates-page");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("all");
        let starter = if chinese { "简易请假" } else { "Time off" };
        reach(&mut tour, "templates-page", &format!("customize {starter}"));
        tour.shot("starters");
        press(&mut tour, "templates-page", &format!("customize {starter}"));
        tour.wait(DESIGN);
        settle(&mut tour);
        tour.shot("simple");
        let name = of_now("Tour leave");
        tour.click("at /name");
        tour.keys("cmd-a");
        tour.write(&name);
        press(&mut tour, DESIGN, "route");
        settle(&mut tour);
        tour.shot("routes");
        let users = if chinese {
            "指定成员"
        } else {
            "Specific people"
        };
        tour.click(&format!("choose {users}"));
        settle(&mut tour);
        reach(&mut tour, DESIGN, &format!("at {NODE}/target/userIds"));
        tour.shot("gap");
        tour.click(&format!("at {NODE}/target/userIds"));
        tour.write("grace");
        tour.wait("found Grace Hopper");
        tour.click("found Grace Hopper");
        settle(&mut tour);
        tour.click("simulate");
        opens(&mut tour, "trial-requester");
        settle(&mut tour);
        tour.shot("trial");
        tour.click("confirm");
        tour.wait("trial-result");
        settle(&mut tour);
        tour.shot("tried");
        tour.keys("escape");
        tour.wait_gone("trial-requester");
        tour.click("save-draft");
        settle(&mut tour);
        tour.shot("kept");
        tour.wait_gone("discard-design");
        tour.click("publish");
        opens(&mut tour, "review");
        settle(&mut tour);
        tour.shot("review");
        tour.keys("escape");
        tour.wait_gone("review");
        tour.click("leave-design");
        press(&mut tour, "templates-page", &format!("publish {name}"));
        opens(&mut tour, "review");
        settle(&mut tour);
        tour.click("confirm");
        tour.wait(&format!("start {name}"));
        settle(&mut tour);
        tour.shot("published");
        press(&mut tour, "templates-page", &format!("archive {name}"));
        opens(&mut tour, "confirm");
        tour.shot("archive");
        tour.click("confirm");
        tour.wait_gone(&format!("start {name}"));
        settle(&mut tour);
        tour.shot("archived");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn designs_a_template() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-designer", look, language) else {
            return;
        };
        let word = |chinese: &'static str, english: &'static str| {
            if language == Language::Chinese {
                chinese
            } else {
                english
            }
        };
        tour.click("templates");
        tour.wait("new-template");
        tour.click("new-template");
        tour.wait(DESIGN);
        if tour.sees("discard-design") {
            tour.click("discard-design");
        }
        settle(&mut tour);
        tour.click("at /name");
        tour.write(&of_now("Tour venue"));
        tour.click("setup");
        settle(&mut tour);
        tour.shot("advanced");
        press(&mut tour, DESIGN, "add-field");
        settle(&mut tour);
        pick(
            &mut tour,
            DESIGN,
            "at /formSchema/fields/2/type",
            word("金额", "Currency"),
        );
        press(&mut tour, DESIGN, "at /formSchema/fields/2/label");
        tour.keys("cmd-a");
        tour.write("Cost");
        press(&mut tour, DESIGN, "add-field");
        pick(
            &mut tour,
            DESIGN,
            "at /formSchema/fields/3/type",
            word("单选", "Multiple choice"),
        );
        settle(&mut tour);
        press(&mut tour, DESIGN, "add-section");
        settle(&mut tour);
        reach(&mut tour, DESIGN, "add-field");
        tour.shot("fields");
        pick(&mut tour, DESIGN, "at /formSchema/amountFieldId", "Cost");
        settle(&mut tour);
        reach(&mut tour, DESIGN, "at /formSchema/amountFieldId");
        tour.shot("sections");
        pick(
            &mut tour,
            DESIGN,
            "insert /chainSpec/nodes 1",
            word("添加条件分支", "Add condition branch"),
        );
        settle(&mut tour);
        press(
            &mut tour,
            DESIGN,
            "at /chainSpec/nodes/1/branches/0/when/value",
        );
        tour.write("5000");
        press(&mut tour, DESIGN, "add /chainSpec/nodes/1/branches/0/when");
        settle(&mut tour);
        press(
            &mut tour,
            DESIGN,
            "at /chainSpec/nodes/1/branches/0/when/conditions/1/value",
        );
        tour.write("Fair");
        settle(&mut tour);
        tour.shot("branch");
        // A trial offers the values the route turns on.
        tour.click("simulate");
        opens(&mut tour, "trial-requester");
        tour.wait("sample 1");
        tour.click("sample 1");
        settle(&mut tour);
        tour.click("confirm");
        tour.wait("trial-result");
        settle(&mut tour);
        tour.shot("sample");
        tour.keys("escape");
        tour.wait_gone("trial-requester");
        reach(&mut tour, DESIGN, "insert /chainSpec/nodes 2");
        tour.shot("otherwise");
        tour.click("undo");
        settle(&mut tour);
        tour.click("redo");
        settle(&mut tour);
        // Another step, moved up and down, and a department with a route of its own.
        press(&mut tour, DESIGN, "insert /chainSpec/nodes 2");
        settle(&mut tour);
        let step = word("组织业务负责人", "Organization business head");
        tour.click(&format!("choose {step}"));
        settle(&mut tour);
        let names = tour.names();
        let mut steps = names.iter().filter(|name| name.starts_with("up "));
        let last = steps.next_back().expect("a step that can move").clone();
        press(&mut tour, DESIGN, &last);
        settle(&mut tour);
        press(&mut tour, DESIGN, &last.replacen("up", "down", 1));
        settle(&mut tour);
        pick(&mut tour, DESIGN, "add-route", "Engineering");
        settle(&mut tour);
        reach(&mut tour, DESIGN, "remove-route Engineering");
        tour.shot("department");
        tour.click("remove-route Engineering");
        tour.wait_gone("remove-route Engineering");
        press(&mut tour, DESIGN, "add-option 4");
        settle(&mut tour);
        tour.shot("option");
        press(&mut tour, DESIGN, "remove-field 4");
        tour.wait_gone("remove-field 4");
        press(&mut tour, DESIGN, "remove-section 1");
        tour.wait_gone("remove-section 1");
        settle(&mut tour);
        tour.shot("fewer");
        reach(&mut tour, DESIGN, "at /specialCases/noApproverFound");
        tour.shot("rules");
        tour.click("assistant");
        opens(&mut tour, "goal");
        tour.shot("assistant");
        tour.keys("escape");
        tour.wait_gone("goal");
        tour.click("publish");
        opens(&mut tour, "review");
        settle(&mut tour);
        tour.shot("review");
        tour.keys("escape");
        tour.wait_gone("review");
        tour.click("leave-design");
        tour.wait("new-template");
    }
}
