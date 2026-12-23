//! People ask each other for access: who is asked decides, who asked takes it back, and both see where it stands.

use super::*;

/// Grace asks for one file and is let in, and for another and is not.
fn access(how: How) {
    let Some((grace, _)) = other() else { return };
    let Some(mut tour) = open("notices-access", how) else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let names = [own("budget"), own("plan")];
    let files = names.clone().map(|name| made.file(&ada, &name));
    let wanted = files.clone().map(|file| {
        let input = json!({ "id": file, "role": "editor", "message": "For the review on Friday" });
        text(&ask(&grace, "drive.access.request", input), "id")
    });
    for id in &wanted {
        forget(&ada, &mut made, id);
    }
    put_away(tour);
    put_away(tour);

    go(tour, "#/requests");
    let row = format!("request {}", wanted[0]);
    tour.wait(&row);
    tour.wait(&format!("request {}", wanted[1]));
    tour.shot("waiting");
    tour.click(&row);
    tour.wait("approve");
    tour.shot("asked");
    tour.click("approve");
    tour.wait("state approved");
    tour.shot("approved");
    let access = ask(&grace, "drive.access.explain", json!({ "id": files[0] }));
    assert_eq!(access["role"], "editor");

    // The other is declined, and she is told why.
    go(tour, &format!("#/requests/{}", wanted[1]));
    tour.wait("add-reason");
    tour.click("add-reason");
    tour.wait("reason");
    tour.click("reason");
    tour.write("It is not ready to be read.");
    tour.shot("reason");
    tour.click("decline");
    tour.wait("state declined");
    tour.shot("declined");
    let now = request(&grace, &wanted[1]);
    assert_eq!(now["state"], "declined");
    assert!(now.to_string().contains("It is not ready to be read."));

    tour.click("back");
    tour.wait("requests");
    tour.click("list decided");
    tour.wait(&row);
    tour.shot("decided");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn access_light_in_chinese() {
    access(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn access_dark_in_english() {
    access(DARK);
}

/// What one asked oneself: it changes on the screen as the other decides, and can be taken back until then.
fn mine(how: How) {
    let Some((grace, _)) = other() else { return };
    let Some(mut tour) = open("notices-mine", how) else {
        return;
    };
    let tour = &mut tour;
    let (ada, mut made) = (api(tour), Made::default());
    let files = [own("draft"), own("notes")].map(|name| made.file(&grace, &name));
    let wanted = files.map(|file| {
        let input = json!({ "id": file, "role": "viewer" });
        text(&ask(&ada, "drive.access.request", input), "id")
    });
    go(tour, "#/requests?role=asker");
    let row = format!("request {}", wanted[0]);
    tour.wait(&row);
    tour.shot("list");
    tour.click(&row);
    tour.wait("take-back");
    tour.shot("asked");
    tour.click("take-back");
    tour.wait("state cancelled");
    tour.shot("taken-back");
    assert_eq!(request(&ada, &wanted[0])["state"], "cancelled");

    go(tour, &format!("#/requests/{}", wanted[1]));
    tour.wait("state waiting");
    let input = json!({ "id": wanted[1], "decision": "decline", "reason": "Ask me on Monday." });
    ask(&grace, "workspace.request.decide", input);
    tour.wait("state declined");
    tour.wait("declined-because");
    tour.shot("declined");
    for id in &wanted {
        forget(&ada, &mut made, id);
        forget(&grace, &mut made, id);
    }
}
#[test]
#[ignore = "needs a workspace that runs"]
fn mine_light_in_chinese() {
    mine(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn mine_dark_in_english() {
    mine(DARK);
}

/// A request that is not there, and one of others.
fn missing(how: How) {
    let Some(mut tour) = open_at(
        "notices-missing",
        how,
        "#/requests/00000000-0000-4000-8000-000000000000",
    ) else {
        return;
    };
    tour.wait("missing");
    tour.shot("missing");
    tour.click("back");
    tour.wait_gone("missing");
    tour.shot("back");
}
#[test]
#[ignore = "needs a workspace that runs"]
fn missing_light_in_chinese() {
    missing(LIGHT);
}
#[test]
#[ignore = "needs a workspace that runs"]
fn missing_dark_in_english() {
    missing(DARK);
}
