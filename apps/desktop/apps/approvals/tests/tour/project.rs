//! A new request for a project, as the project opens it. The walk needs a project named "Atlas launch" with a file,
//! "Supplier offer.txt", and an approved request.

use crate::common::*;
use ows_ui::{Route, Workspace, open};
use serde_json::json;

#[test]
#[ignore = "needs a workspace that runs"]
fn asks_for_a_project() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("approvals-project", look, language) else {
            return;
        };
        let project = tour.update(|_, cx| {
            let api = Workspace::of(cx).api.clone();
            let all = api.call_value("projects.project.list", &json!({ "limit": 200 }));
            let all = all.expect("the projects");
            let all = all["goals"].as_array().cloned().unwrap_or_default();
            let atlas = all.iter().find(|one| one["title"] == "Atlas launch");
            atlas.expect("Atlas launch")["id"]
                .as_str()
                .unwrap()
                .to_owned()
        });
        let to = Route::of(["approvals", "new"]).with("project", project.as_str());
        tour.update(|window, cx| open(to, window, cx));
        tour.wait("find-template");
        settle(&mut tour);
        tour.click("find-template");
        tour.write("time with");
        tour.wait("template Time with a customer");
        settle(&mut tour);
        tour.keys("enter");
        tour.wait("paper");
        tour.wait("project file Supplier offer.txt");
        settle(&mut tour);
        tour.shot("paper");
        press(&mut tour, "paper", "field Customer");
        tour.write("South Rail");
        press(&mut tour, "paper", "field Cost");
        tour.write("240");
        press(&mut tour, "paper", "field Day");
        settle(&mut tour);
        let field = tour.wait("field Day");
        tour.click_at(gpui::point(
            field.left() + gpui::px(94.),
            field.top() + gpui::px(170.),
        ));
        settle(&mut tour);
        press(&mut tour, "paper", "project file Supplier offer.txt");
        settle(&mut tour);
        pick(
            &mut tour,
            "paper",
            "earlier-request",
            "Atlas: supplier deposit",
        );
        settle(&mut tour);
        pick(&mut tour, "paper", "earlier-target", "Why");
        settle(&mut tour);
        tour.shot("chosen");
        press(&mut tour, "paper", "insert-request");
        settle(&mut tour);
        tour.shot("filled");
        press(&mut tour, "paper", "request-title");
        tour.keys("cmd-a");
        let title = of_now("Act of a project");
        tour.write(&title);
        tour.click("send");
        tour.wait(&format!("request {title}"));
        tour.wait("request-menu");
        settle(&mut tour);
        tour.shot("sent");
    }
}
