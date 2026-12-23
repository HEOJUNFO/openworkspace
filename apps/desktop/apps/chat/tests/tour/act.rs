//! What can be done with a message.

use crate::{Sample, ask, open, tours};
use ows_ui::Language;
use serde_json::json;

tours!(act);

/// Does everything that can be done with a message.
fn act(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    let first = sample.say(&sample.other, "Who brings the projector?");
    let first = first["id"].as_str().unwrap().to_owned();
    let mut tour = open("chat", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    let asked = "message Who brings the projector?";
    tour.wait(asked);

    // A reaction from the buttons, one from the picker, and the first taken back.
    tour.hover(asked);
    tour.wait("more");
    tour.shot("toolbar");
    tour.click("quick \u{1f44d}");
    tour.wait("reaction \u{1f44d}");
    tour.hover(asked);
    tour.click("add-reaction");
    tour.wait("emoji-picker");
    tour.write("rocket");
    tour.wait("emoji \u{1f680}");
    tour.shot("emoji");
    tour.click("emoji \u{1f680}");
    tour.wait("reaction \u{1f680}");
    tour.wait_gone("emoji-picker");
    tour.click("reaction \u{1f44d}");
    tour.wait_gone("reaction \u{1f44d}");
    let given = sample.message(&first)["reactions"].clone();
    assert_eq!(given.as_array().map(Vec::len), Some(1), "{given}");

    // The menu, by the right button.
    tour.right_click(asked);
    tour.wait("act star");
    tour.shot("menu");
    tour.click("act star");
    tour.until("the star on the server", |_| {
        (sample.message(&first)["starred"] == true).then_some(())
    });
    tour.right_click(asked);
    tour.wait("act pin");
    tour.click("act pin");
    tour.until("the pin on the server", |_| {
        let pins = ask(
            &sample.me,
            "chat.pin.list",
            json!({ "conversation": sample.room }),
        );
        (pins["pins"][0]["message"] == first).then_some(())
    });

    // An answer that quotes, written anew afterwards, and recalled in the end.
    tour.hover(asked);
    tour.click("button act quote");
    tour.wait("above-field");
    tour.write("I do");
    tour.shot("quoting");
    tour.keys("enter");
    tour.wait("message I do");
    tour.wait("quote Who brings the projector?");
    tour.hover("message I do");
    tour.click("button act edit");
    tour.wait("above-field");
    tour.keys("end");
    tour.write(", and the cables");
    tour.keys("enter");
    tour.wait("message I do, and the cables");
    tour.wait_gone("above-field");
    assert!(sample.texts().contains(&"I do, and the cables".to_owned()));
    assert!(
        !sample.texts().contains(&"I do".to_owned()),
        "edited, not sent again"
    );

    // A thread, with an answer from each side.
    tour.hover(asked);
    tour.click("button act thread");
    tour.wait("thread-field");
    tour.write("Which one?");
    tour.keys("enter");
    tour.until("the reply on the server", |_| {
        let replies = sample.replies(&first);
        replies
            .iter()
            .any(|reply| reply["text"] == "Which one?")
            .then_some(())
    });
    assert!(
        !sample.texts().contains(&"Which one?".to_owned()),
        "only in the thread"
    );
    let input = json!({ "conversation": sample.room, "thread": first, "text": "The small one" });
    ask(&sample.other, "chat.message.send", input);
    tour.wait("message The small one");
    tour.wait("replies 2");
    // The thread is in sight, so nothing in it is new any more.
    tour.wait_gone("replies-new");
    tour.shot("thread");
    tour.click("close-thread");
    tour.wait_gone("thread");

    tour.right_click("message I do, and the cables");
    tour.wait("act remove");
    tour.click("act remove");
    tour.wait_gone("message I do, and the cables");
    tour.pass(std::time::Duration::from_millis(400));
    tour.shot("removed");
}
