//! Messages in the reader's own language. It needs a workspace with a translator that knows these two sentences.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

tours!(translated);

fn translated(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let status = ask(&sample.me, "translation.status.get", json!({}));
    if status["message"]["state"] != "ready" {
        eprintln!("nothing translates messages here");
        return;
    }
    sample.say(&sample.other, "La clé est sous le tapis.");
    let mut tour = open("chat-translated", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    let said = "message La clé est sous le tapis.";
    tour.wait(said);
    tour.right_click(said);
    tour.wait("act translate");
    tour.click("act translate");
    tour.wait("translation");
    tour.shot("asked");
    tour.click("translation");
    tour.pass(Duration::from_millis(300));
    tour.shot("original");
    tour.click("translation");

    // Everything others write arrives in the reader's language, once they want it so.
    tour.click("chat-settings");
    tour.wait("setting-translation");
    tour.pass(Duration::from_millis(400));
    tour.click("setting-translation");
    tour.pass(Duration::from_millis(600));
    tour.shot("setting");
    tour.keys("escape");
    tour.wait_gone("setting-translation");
    sample.say(&sample.other, "On part à midi.");
    tour.wait("message On part à midi.");
    tour.pass(Duration::from_millis(1500));
    tour.shot("automatic");
    let status = ask(&sample.me, "translation.status.get", json!({}));
    let own = &status["automatic"];
    assert_eq!(own["value"], true);
    let back = json!({ "value": false, "expectedVersion": own["version"] });
    ask(&sample.me, "translation.automatic.set", back);
}
