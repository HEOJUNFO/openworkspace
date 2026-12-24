//! What a model does for a project: the brief, a report, a review and what a check finds. It is a stand-in that is
//! told what to answer, so each walk shows the wait, the answer, a refusal and what remains without a model.

use crate::common::*;
use ows_ui::tour::Tour;
use serde_json::json;

fn left_out(name: &str) {
    println!("{name} was left out: OWS_TOUR_MODEL, or a workspace that has a model, is missing");
}
fn ask_for_report(tour: &mut Tour, words: &str) {
    press(tour, "project overview", "new-report");
    opens(tour, "report-assist");
    tour.click("report-audience");
    tour.write("The board");
    tour.click("report-prompt");
    tour.write(words);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn writes_reports_with_a_model() {
    for (look, language) in LOOKS {
        let words = of_now("Say first what is late, stamp");
        if !has_model() || !answers(&words, [busy()]) {
            return left_out("projects-model-report");
        }
        let Some(mut tour) = begin("projects-model-report", look, language) else {
            return;
        };
        quay(&mut tour);
        reach(&mut tour, "project overview", "brief");
        settle(&mut tour);
        tour.shot("brief");

        ask_for_report(&mut tour, &words);
        for format in ["slide", "site", "smartdoc"] {
            tour.click(&format!("format {format}"));
        }
        tour.shot("asked");
        tour.click("confirm");
        settle(&mut tour);
        tour.shot("waiting");
        opens(&mut tour, "report-made");
        tour.shot("written");
        tour.click("open-report");
        led(&mut tour, "#/");
        tour.wait_gone("report-made");
        settle(&mut tour);

        // The model refuses: the records alone make the report, and it can be asked again.
        let words = of_now("Refuse this one, stamp");
        answers(&words, [json!({ "status": 500 }), busy()]);
        ask_for_report(&mut tour, &words);
        tour.click("confirm");
        opens(&mut tour, "retry-report");
        tour.shot("refused");
        tour.click("retry-report");
        settle(&mut tour);
        assert!(tour.sees("report-made"));
        tour.shot("again");
        tour.wait_gone("retry-report");
        settle(&mut tour);
        tour.shot("then");
        tour.keys("escape");
        tour.wait_gone("report-made");

        // Whoever wants no model unticks it.
        press(&mut tour, "project overview", "new-report");
        opens(&mut tour, "report-assist");
        tour.click("report-assist");
        tour.wait_gone("report-prompt");
        settle(&mut tour);
        tour.shot("without");
        tour.keys("escape");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn reviews_with_a_model() {
    for (look, language) in LOOKS {
        let words = of_now("The permit was late because the crane was not measured, stamp");
        if !has_model() || !answers(&words, [json!({ "status": 500 }), busy()]) {
            return left_out("projects-model-review");
        }
        let Some(mut tour) = begin("projects-model-review", look, language) else {
            return;
        };
        quay(&mut tour);
        section(&mut tour, "review");
        tour.click("review-notes");
        tour.write(&words);
        tour.click("write-review");
        tour.wait("review-fallback");
        settle(&mut tour);
        settle(&mut tour);
        // What was written stays where the model did not take it, to be tried once more.
        tour.shot("refused");
        tour.click("write-review");
        settle(&mut tour);
        tour.shot("waiting");
        tour.wait("review-made");
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("written");
        let review = first(&mut tour, "share ");
        tour.click(&review);
        opens(&mut tour, "confirm");
        tour.shot("share");
        tour.click("confirm");
        led(&mut tour, "#/drive/share/");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn checks_with_a_model() {
    for (look, language) in LOOKS {
        let title = of_now("No one answers for the crane");
        let finding = json!({ "findings": [{ "kind": "missing_input", "severity": "warning", "title": title,
            "summary": "The harbor office asked twice about the crane and nobody has the task. Give it to someone." }] });
        // The check is asked about the project by its name and says how many findings are open.
        let answer = json!({ "text": finding.to_string() });
        if !has_model() || !answers("openFindingCount", [answer]) {
            return left_out("projects-model-check");
        }
        let Some(mut tour) = begin("projects-model-check", look, language) else {
            return;
        };
        quay(&mut tour);
        // Where nothing is open, the check stands with the records.
        if !tour.sees("check-now") {
            press(&mut tour, "project overview", "records");
            settle(&mut tour);
        }
        press(&mut tour, "project overview", "check-now");
        for _ in 0..4 {
            settle(&mut tour);
        }
        // What was found stands at the top. An answer that an earlier walk did not take comes first, so the title may
        // be that one's.
        tour.scroll("project overview", -5000.);
        settle(&mut tour);
        let finding = first(&mut tour, "finding No one answers for the crane");
        reach(&mut tour, "project overview", &finding);
        tour.shot("found");
        let solved = finding.replacen("finding", "solved", 1);
        press(&mut tour, "project overview", &solved);
        settle(&mut tour);
        settle(&mut tour);
        tour.shot("solved");
    }
}

#[test]
#[ignore = "needs a workspace that runs"]
fn does_without_a_model() {
    for (look, language) in LOOKS {
        if has_model() {
            return println!("projects-no-model was left out: the workspace has a model");
        }
        let Some(mut tour) = begin("projects-no-model", look, language) else {
            return;
        };
        quay(&mut tour);
        reach(&mut tour, "project overview", "brief");
        settle(&mut tour);
        tour.shot("brief");
        press(&mut tour, "project overview", "new-report");
        opens(&mut tour, "report-audience");
        settle(&mut tour);
        assert!(!tour.sees("report-assist"));
        tour.shot("report");
        tour.keys("escape");
        settle(&mut tour);
        section(&mut tour, "review");
        tour.shot("review");
    }
}
