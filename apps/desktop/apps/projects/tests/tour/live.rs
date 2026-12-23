//! What reaches the screen by itself, and what the keyboard does.

use crate::common::*;
use ows_ui::Workspace;
use serde_json::json;

#[test]
#[ignore = "needs a workspace that runs"]
fn follows_what_happens_meanwhile() {
    for (look, language) in LOOKS {
        let Some(mut tour) = begin("projects-live", look, language) else {
            return;
        };
        tour.wait("project Atlas launch");
        tour.click("find-project");
        let title = of_now("Tour from afar");
        tour.write("tour from afar");
        settle(&mut tour);
        // Someone else's program begins a project as the same person: it comes into the list by itself.
        let id = tour.update(|_, cx| {
            let api = Workspace::of(cx).api.clone();
            let input = json!({ "title": title, "participants": [] });
            let made = api.call_value("projects.project.create", &input);
            let made = made.expect("a project");
            made["id"].as_str().unwrap().to_owned()
        });
        tour.wait(&format!("project {title}"));
        settle(&mut tour);
        tour.keys("down");
        settle(&mut tour);
        tour.shot("arrived");
        tour.keys("enter");
        tour.wait("section progress");
        section(&mut tour, "progress");
        // A task that is made and linked elsewhere stands in the open schedule.
        tour.update(|_, cx| {
            let api = Workspace::of(cx).api.clone();
            let task = api.call_value("todos.item.create", &json!({ "title": "Made elsewhere" }));
            let task = task.expect("a task")["id"].clone();
            let workspace = Workspace::of(cx).me.workspace.clone().unwrap().id;
            let link = json!({
                "projectId": id,
                "resource": { "workspace": workspace, "type": "todos.item", "id": task },
                "bindingRole": "supporting",
            });
            api.call_value("projects.project.bind", &link)
                .expect("a link");
        });
        tour.wait("item Made elsewhere");
        settle(&mut tour);
        tour.shot("linked");
        clear(&mut tour);
    }
}
