//! The emoji: a color for hands, the packs of pictures, and those an organization adds.

use crate::{Sample, files, open, tours};
use ows_ui::{Language, tour::Tour};
use std::time::Duration;

tours!(emoji);

/// The first emoji the picker shows.
fn first(tour: &mut Tour) -> String {
    tour.pass(Duration::from_millis(900));
    let names = tour.names();
    let mut shown = names.into_iter().filter(|name| name.starts_with("emoji "));
    shown.next().expect("the picker shows an emoji")
}

fn emoji(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    sample.say(&sample.other, "Say it with a picture");
    let mut tour = open("chat-emoji", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    tour.wait("message Say it with a picture");

    // Hands in the color the person has chosen.
    tour.click("emoji");
    tour.wait("emoji-picker");
    tour.click("tone");
    tour.wait("choose \u{1f44b}\u{1f3fd}");
    tour.click("choose \u{1f44b}\u{1f3fd}");
    tour.click("emoji-search");
    tour.write("thumbs up");
    tour.wait("emoji \u{1f44d}\u{1f3fd}");
    tour.shot("tone");
    tour.click("emoji \u{1f44d}\u{1f3fd}");
    if tour.sees("emoji-picker") {
        tour.keys("escape");
    }
    tour.wait_gone("emoji-picker");
    tour.click("field");
    tour.keys("end enter");
    tour.until("the hand on the server", |_| {
        (sample.last()["text"].as_str()?.trim() == "\u{1f44d}\u{1f3fd}").then_some(())
    });

    // The pictures: a large one alone, and one in a line.
    for (pack, words) in [("threeD", ""), ("animated", "Look: ")] {
        tour.click("field");
        tour.write(words);
        tour.click("emoji");
        tour.wait(&format!("emoji-pack {pack}"));
        tour.click(&format!("emoji-pack {pack}"));
        let picked = first(&mut tour);
        tour.shot(pack);
        tour.click(&picked);
        if tour.sees("emoji-picker") {
            tour.keys("escape");
        }
        tour.wait_gone("emoji-picker");
        let before = sample.texts().len();
        tour.click("field");
        tour.keys("end enter");
        tour.until("the picture on the server", |_| {
            (sample.texts().len() > before).then_some(())
        });
    }
    tour.pass(Duration::from_millis(900));
    tour.shot("sent");

    // One of the organization's own, where nothing but this walk uses the workspace.
    if std::env::var("OWS_TOUR_FREE").is_err() {
        return;
    }
    tour.click("emoji");
    tour.wait("emoji-pack org");
    tour.click("emoji-pack org");
    tour.wait("upload-emoji");
    tour.answer([files(mark)[2].clone()]);
    tour.click("upload-emoji");
    tour.wait("emoji-name");
    tour.pass(Duration::from_millis(400));
    tour.click("emoji-name");
    tour.keys("secondary-a");
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    tour.write(&format!("van_{}", now.as_secs()));
    tour.shot("upload");
    tour.click("confirm");
    tour.wait_gone("emoji-name");
}
