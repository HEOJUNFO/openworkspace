//! The assistant's draft of a template. The model is a stand-in that is told what to answer, so the walk shows the
//! wait, the draft, taking it over, a question back, a refusal, an answer that is none, and what there is without one.

use crate::common::*;
use ows_ui::tour::Tour;
use serde_json::json;

fn begin_design(tour: &mut Tour) {
    tour.click("templates");
    tour.wait("new-template");
    tour.click("new-template");
    tour.wait("design");
    if tour.sees("discard-design") {
        tour.click("discard-design");
    }
    settle(tour);
}
/// Asks for a change in a dialog that is open.
fn ask(tour: &mut Tour, words: &str) {
    tour.click("goal");
    tour.keys("cmd-a");
    tour.write(words);
    settle(tour);
    tour.click("generate");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn drafts_with_a_model() {
    for (look, language) in LOOKS {
        let name = of_now("Tour lunch");
        let goal = format!("Lunches of a team, over 500 a second level. Call it {name}");
        let step = json!({ "id": "second", "kind": "step", "label": "Second level", "mode": "all",
            "target": { "kind": "manager", "level": 2 } });
        let branch = json!({ "id": "price", "kind": "branch", "label": "Price", "defaultSteps": [], "branches": [{
            "id": "high", "label": "Over 500", "steps": [step],
            "when": { "kind": "leaf", "field": "cost", "op": "gt", "value": 500 } }] });
        let cost = json!({ "id": "cost", "label": "Cost", "type": "currency", "required": true });
        let draft = json!({ "questions": [], "edits": [
            { "action": "rename", "name": name },
            { "action": "addField", "field": cost },
            { "action": "insert", "node": branch },
        ] });
        if !has_model() || !answers(&goal, [busy(), json!({ "text": draft.to_string() })]) {
            return println!("approvals-model was left out: OWS_TOUR_MODEL or a model is missing");
        }
        let Some(mut tour) = begin("approvals-model", look, language) else {
            return;
        };
        begin_design(&mut tour);
        tour.click("assistant");
        opens(&mut tour, "goal");
        ask(&mut tour, &goal);
        settle(&mut tour);
        tour.shot("waiting");
        opens(&mut tour, "proposal");
        tour.shot("draft");
        // Taking it over changes the design and publishes nothing.
        tour.click("confirm");
        tour.wait_gone("goal");
        settle(&mut tour);
        tour.shot("taken");
        press(&mut tour, "design", "edit Price");
        reach(&mut tour, "design", "at /chainSpec/nodes/1/label");
        settle(&mut tour);
        tour.shot("route");
        tour.click("undo");
        settle(&mut tour);

        tour.click("assistant");
        opens(&mut tour, "goal");
        let goal = of_now("Lunches again");
        let question = "Who decides when the manager eats along?";
        let back = json!({ "edits": [], "questions": [question] });
        answers(
            &goal,
            [
                json!({ "text": back.to_string() }),
                json!({ "status": 500 }),
                json!({ "text": "I would rather not." }),
            ],
        );
        ask(&mut tour, &goal);
        opens(&mut tour, "proposal");
        tour.shot("question");
        // A question is no draft: there is nothing to take over.
        tour.click("confirm");
        settle(&mut tour);
        assert!(tour.sees("goal"));
        tour.click("generate");
        opens(&mut tour, "problem");
        tour.shot("refused");
        tour.click("generate");
        tour.wait_gone("problem");
        opens(&mut tour, "problem");
        tour.shot("unusable");
        tour.keys("escape");
        tour.wait_gone("goal");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn says_that_there_is_no_model() {
    for (look, language) in LOOKS {
        if has_model() {
            return println!("approvals-no-model was left out: the workspace has a model");
        }
        let Some(mut tour) = begin("approvals-no-model", look, language) else {
            return;
        };
        begin_design(&mut tour);
        tour.click("assistant");
        opens(&mut tour, "goal");
        ask(&mut tour, "Lunches of a team");
        opens(&mut tour, "problem");
        tour.shot("asked");
    }
}
