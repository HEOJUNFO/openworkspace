//! Invitations, where the organization lets nobody be added without asking them.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::json;
use std::time::Duration;

tours!(invited);

fn invited(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let names = ["yes", "no"].map(|word| format!("{} {word}", sample.name));
    for name in &names {
        let people = [&sample.ada];
        let made = json!({ "kind": "space", "name": name, "people": people });
        ask(&sample.other, "chat.conversation.create", made);
    }
    let invitations = || ask(&sample.me, "chat.invitation.list", json!({}));
    if invitations().as_array().is_none_or(Vec::is_empty) {
        eprintln!("this organization adds people without asking them");
        return;
    }
    let mut tour = open("chat-invited", look, language).unwrap();
    let [yes, no] = &names;
    tour.wait(&format!("accept {yes}"));
    tour.pass(Duration::from_millis(400));
    tour.shot("asked");
    tour.click(&format!("decline {no}"));
    tour.wait_gone(&format!("decline {no}"));
    tour.click(&format!("accept {yes}"));
    tour.wait(&format!("room {yes}"));
    tour.wait("field");
    assert_eq!(invitations(), json!([]));
    tour.pass(Duration::from_millis(400));
    tour.shot("accepted");
}
