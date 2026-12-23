//! What happens to a message while there is no line to the workspace, and what is written meanwhile.

use crate::{Sample, line::Line, open_at, tours};
use ows_ui::{Language, tour::Tour};
use std::time::Duration;

tours!(unsent);

fn unsent(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let line = Line::to(&Tour::at().unwrap().0);
    sample.say(&sample.other, "Are you on the train?");
    let mut tour = open_at(&line.address, "chat-unsent", look, language);
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    tour.wait("message Are you on the train?");
    tour.pass(Duration::from_millis(400));

    line.cut();
    tour.wait("banner-offline");
    tour.click("field");
    tour.write("In a tunnel");
    tour.keys("enter");
    tour.wait("send-again In a tunnel");
    // A second try while the line is still cut changes nothing.
    tour.click("send-again In a tunnel");
    tour.click("field");
    tour.write("Never mind");
    tour.keys("enter");
    tour.wait("send-again Never mind");
    tour.write("Out of it again");
    tour.keys("enter");
    tour.wait("send-again Out of it again");
    tour.pass(Duration::from_millis(800));
    tour.shot("cut");
    let texts = sample.texts();
    assert!(!texts.iter().any(|text| text == "In a tunnel"), "{texts:?}");
    sample.say(&sample.other, "Hello?");

    tour.click("drop-unsent Never mind");
    tour.wait_gone("drop-unsent Never mind");

    // The line is back: what was missed arrives, and what waited goes out by itself, once and in its order.
    line.mend();
    tour.wait_gone("banner-offline");
    tour.wait("message Hello?");
    tour.wait("message In a tunnel");
    tour.wait("message Out of it again");
    tour.wait_gone("send-again Out of it again");
    tour.pass(Duration::from_millis(400));
    tour.shot("back");
    let texts = sample.texts();
    let own = |text: &&String| ["In a tunnel", "Never mind", "Out of it again"].contains(&&***text);
    let sent: Vec<_> = texts.iter().filter(own).collect();
    assert_eq!(sent, ["In a tunnel", "Out of it again"], "{texts:?}");
}
