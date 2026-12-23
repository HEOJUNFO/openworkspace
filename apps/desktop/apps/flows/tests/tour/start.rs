//! What starts a flow, each kind with its form.

use crate::{Server, begin, choose, edit::make, saved};
use ows_ui::Language;
use std::time::Duration;

fn starters(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-start", look, language) else {
        return;
    };
    let server = Server::new();
    let name = make(&mut tour, "starters");
    for (shot, kind) in [
        ("schedule", "flows.starter.schedule"),
        ("webhook", "flows.starter.incomingWebhook"),
        ("agent", "flows.starter.agent"),
    ] {
        choose(&mut tour, "starter-kind", &language.text(kind));
        saved(&mut tour);
        tour.shot(shot);
    }
    for (shot, words, event) in [
        ("event-file", "file", "files.file.created"),
        (
            "event-message",
            "chat.message.created",
            "chat.message.created",
        ),
        (
            "event-due",
            "calendar.occurrence.due",
            "calendar.occurrence.due",
        ),
        ("event-mail", "mail.message.arrived", "mail.message.arrived"),
    ] {
        if tour.sees("change-event") {
            tour.click("change-event");
        } else {
            choose(
                &mut tour,
                "starter-kind",
                &language.text("flows.catalog.event"),
            );
        }
        tour.wait("search-steps");
        if shot == "event-file" {
            tour.shot("events");
        }
        tour.write(words);
        tour.pass(Duration::from_millis(400));
        tour.wait(&format!("entry {event}"));
        tour.click(&format!("entry {event}"));
        saved(&mut tour);
        tour.shot(shot);
    }
    let (id, _, _) = server.definition(&name);
    server.remove(&id);
}

walks!(starters);
