//! A long conversation: older messages come while one scrolls, a link leads far back, and a button to the latest.

use crate::{Sample, open, tours};
use ows_ui::{Language, Route};
use std::time::{Duration, Instant};

tours!(long);

/// More than the workspace answers with at once, several times over.
const MANY: usize = 110;

fn long(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let mut first = String::new();
    let mut last = String::new();
    for number in 1..=MANY {
        let who = if number % 2 == 0 {
            &sample.me
        } else {
            &sample.other
        };
        let lines = "\nand one more line".repeat(number % 4);
        let said = sample.say(who, &format!("Number {number}{lines}"));
        last = format!("message Number {number}{}", lines.replace('\n', " "));
        if number == 1 {
            first = said["id"].as_str().unwrap().to_owned();
        }
    }
    let mut tour = open("chat-long", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    tour.wait(&last);
    tour.shot("latest");

    // Up through all of it, without a jump: a message that is seen stays where it is while older ones arrive.
    let begin = Instant::now();
    let mut steps = 0;
    while !tour.sees("message Number 1 and one more line") {
        tour.scroll("timeline", -900.);
        tour.pass(Duration::from_millis(60));
        steps += 1;
        assert!(steps < 400, "the beginning did not come");
    }
    eprintln!("{MANY} messages in {steps} steps, {:?}", begin.elapsed());
    tour.wait("latest");
    tour.shot("beginning");

    // Something new does not pull one away from there, and the button leads to it.
    sample.say(&sample.other, "The very latest");
    tour.pass(Duration::from_millis(1500));
    assert!(tour.sees("message Number 1 and one more line"));
    tour.click("latest");
    tour.wait("message The very latest");
    tour.wait_gone("latest");

    // A link leads to a message far back.
    tour.click("go home");
    tour.wait_gone("composer");
    let route = Route::of(["chat", "c", &sample.room, "m", &first]);
    tour.update(|window, cx| ows_ui::open(route, window, cx));
    tour.wait("message Number 1 and one more line");
    tour.wait("latest");
    tour.shot("led-back");
    tour.click("latest");
    tour.wait("message The very latest");
}
