//! The details of a file: facts, activity, versions, approvals and labels.

use super::*;

/// The details of a file: its facts, what is told about it, its lock, and an approval the second person gives.
fn details(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-details", look, language) else {
        return;
    };
    let (other, mark) = (Person::other(), mark());
    let name = other.name();
    folder(&mut tour, &mark);
    let file = format!("{mark}.txt");
    send(&mut tour, &file, "to be approved");
    tour.click(&format!("file {file}"));
    tour.click("do info");
    tour.wait("details");
    tour.pass(Duration::from_millis(800));
    tour.shot("facts");
    tour.right_click(&format!("file {file}"));
    tour.wait("notify");
    tour.shot("menu");
    tour.click("notify");
    tour.wait("save");
    tour.pass(Duration::from_millis(500));
    tour.click("edits all");
    tour.shot("notify");
    tour.click("save");
    tour.wait_gone("save");
    tour.click("tab-review");
    tour.wait("lock");
    tour.shot("versions");
    tour.click("lock");
    tour.wait("unlock");
    tour.shot("locked");
    tour.click("unlock-reason");
    tour.write("Checked");
    tour.click("unlock");
    tour.wait("lock");
    tour.click("request-approval");
    tour.wait("approver");
    // The dialog is still coming down.
    tour.pass(Duration::from_millis(500));
    tour.click("approver");
    tour.write(&name[..4]);
    tour.click(&format!("found {name}"));
    tour.wait(&format!("approver {name}"));
    tour.click("message");
    tour.write("Please look at the numbers.");
    tour.click("lock-on-request");
    tour.shot("request");
    tour.click("send");
    // The second person cannot open the file yet.
    tour.wait("give");
    tour.shot("lacking");
    tour.click("send");
    tour.wait("cancel-request");
    tour.pass(Duration::from_millis(800));
    tour.shot("pending");
    let id = other.file(&file).expect("the second person has the file")["id"].clone();
    let known = other.call("drive.file.versions", json!({ "id": id }));
    let approval = &known["approvals"][0];
    other.call(
        "drive.approval.decide",
        json!({
            "id": approval["id"], "decision": "approved", "comment": "Fine with me",
            "stepId": approval["actionableStepIds"][0], "expectedVersion": approval["versionNumber"],
        }),
    );
    tour.wait_gone("cancel-request");
    tour.pass(Duration::from_millis(500));
    tour.shot("approved");
    if tour.sees("unlock") {
        tour.click("unlock");
        tour.wait("lock");
    }
    tour.click("close-details");
    tour.wait_gone("details");
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn details_in_english() {
    details("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn details_in_chinese() {
    details("google:dark", Language::Chinese);
}

/// Labels of a file, with the values of their fields. The organization's labels are made before the walk.
fn labels(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-labels", look, language) else {
        return;
    };
    let mark = mark();
    folder(&mut tour, &mark);
    let file = format!("{mark}.txt");
    send(&mut tour, &file, "to be labelled");
    tour.click(&format!("file {file}"));
    tour.click("do info");
    tour.wait("choose-label");
    tour.click("choose-label");
    tour.pass(Duration::from_millis(300));
    tour.shot("choosing");
    let definitions = Person::me().call("drive.label.definition.list", json!({}));
    let id = |name: &str| {
        let all = definitions.as_array().unwrap();
        let found = all.iter().find(|one| one["name"] == name);
        found.unwrap()["id"].as_str().unwrap().to_owned()
    };
    tour.click(&format!("choose {}", id("Confidentiality")));
    tour.wait("field Level");
    // What is required and not given is said before anything is sent.
    tour.scroll("field Level", 900.);
    tour.click("save-label");
    tour.pass(Duration::from_millis(300));
    tour.shot("required");
    tour.click("field Level");
    tour.click("choose secret");
    tour.click("field Copies");
    tour.write("3");
    tour.click("field Reason");
    tour.write("Before the launch");
    tour.scroll("field Reason", 900.);
    tour.click("field-yes");
    tour.shot("filled");
    tour.click("save-label");
    let known = Person::me().file(&file).unwrap();
    let known = known["id"].as_str().unwrap().to_owned();
    let list = || Person::me().call("drive.file.label.list", json!({ "id": known }));
    tour.until("the label is on the file", |_| {
        (list()[0]["values"]["level"] == "secret").then_some(())
    });
    assert_eq!(list()[0]["values"]["copies"], 3);
    assert_eq!(list()[0]["values"]["personal_data"], true);
    tour.wait("edit label Confidentiality");
    tour.shot("labelled");
    tour.click("remove label Confidentiality");
    tour.wait_gone("edit label Confidentiality");
    assert_eq!(list().as_array().unwrap().len(), 0);
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn labels_in_english() {
    labels("google:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn labels_in_chinese() {
    labels("slack:dark", Language::Chinese);
}
