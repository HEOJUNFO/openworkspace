//! The field.

use crate::{Sample, ask, files, open, tours};
use ows_ui::Language;
use serde_json::json;

tours!(write);

/// Writes messages in every way the field offers.
fn write(look: &str, language: Language, mark: &str) {
    let Some(sample) = Sample::new(mark) else {
        return;
    };
    sample.say(&sample.other, "Write to me");
    let mut tour = open("chat", look, language).unwrap();
    let room = format!("room {}", sample.name);
    tour.wait(&room);
    tour.click(&room);
    tour.wait("message Write to me");

    // Someone is named, by the list and the keys.
    tour.write("Hello @gra");
    tour.wait("offer Grace Hopper");
    tour.shot("offers");
    tour.keys("enter");
    tour.wait_gone("offer Grace Hopper");
    tour.write("look: ");
    tour.keys("secondary-b");
    tour.write("today");
    tour.keys("end");
    tour.write(" :rocket");
    tour.wait("offer \u{1f680}");
    tour.keys("down up enter shift-enter");
    tour.write("Second line");
    tour.shot("written");
    tour.keys("enter");
    let said = "Hello @Grace Hopper look: *today* \u{1f680}\nSecond line";
    tour.wait("message Hello @Grace Hopper look: today \u{1f680} Second line");
    tour.pass(std::time::Duration::from_millis(500));
    let message = sample.last();
    assert_eq!(message["text"], said);
    let named = &message["mentions"][0];
    assert_eq!(named["ref"]["id"], sample.grace, "{message}");
    assert_eq!((&named["start"], &named["length"]), (&json!(6), &json!(13)));

    // The bar with the formats, and a link by its dialog.
    tour.click("format");
    tour.wait("formats");
    tour.click("bullets");
    tour.write("First");
    tour.keys("shift-enter");
    tour.click("link");
    tour.wait("link-text");
    tour.click("link-text");
    tour.write("Plan");
    tour.click("link-address");
    tour.keys("secondary-a");
    tour.write("https://example.invalid/plan");
    tour.shot("link");
    tour.click("confirm");
    tour.wait_gone("link-text");
    tour.shot("formats");
    tour.click("send");
    tour.until("the list on the server", |_| {
        (sample.last()["text"] == "- First\n[Plan](https://example.invalid/plan)").then_some(())
    });
    tour.click("format");

    // Files: chosen, dropped, one of them taken out again.
    let files = files(mark);
    tour.answer([files[0].clone()]);
    tour.click("add");
    tour.wait("add-file");
    tour.shot("plus");
    tour.click("add-file");
    tour.wait("attached plan.svg");
    tour.drop_files(files[..2].to_vec(), "composer", |_| {});
    tour.wait("attached notes.txt");
    tour.click("take-out plan.svg");
    tour.write("With files");
    tour.shot("attached");
    tour.keys("enter");
    // Grace cannot open them yet: the message goes once that is settled.
    tour.wait("access");
    tour.shot("access");
    tour.click("confirm");
    tour.wait_gone("access");
    let sent = tour.until("the files on the server", |_| {
        let last = sample.last();
        (last["text"] == "With files").then_some(last)
    });
    assert_eq!(sent["files"].as_array().map(Vec::len), Some(2), "{sent}");
    let input = json!({ "conversation": sample.room, "message": sent["id"] });
    let seen = ask(&sample.other, "chat.message.get", input);
    assert_eq!(seen["files"][0]["state"], "ok", "{seen}");
    tour.pass(std::time::Duration::from_millis(600));
    tour.shot("files");

    // The picture grows, and both go to this computer.
    tour.click("picture plan.svg");
    tour.wait("picture-viewer");
    tour.pass(std::time::Duration::from_millis(600));
    tour.shot("viewer");
    tour.click("zoom-in");
    tour.click("zoom-in");
    tour.wait("zoom 200%");
    tour.shot("viewer-large");
    tour.keys("0");
    tour.wait("zoom 100%");
    for (button, file) in [("save-picture", &files[0]), ("save notes.txt", &files[1])] {
        let kept = file.with_file_name(format!("kept {button}"));
        tour.answer([kept.clone()]);
        tour.click(button);
        let saved = tour.until("the saved file", |_| {
            std::fs::read(&kept).ok().filter(|saved| !saved.is_empty())
        });
        assert_eq!(saved, std::fs::read(file).unwrap(), "{button}");
        if tour.sees("picture-viewer") {
            tour.keys("escape");
            tour.wait_gone("picture-viewer");
        }
    }
    tour.click("file notes.txt");
    tour.wait("picture-viewer");
    tour.wait_gone("zoom-in");
    tour.pass(std::time::Duration::from_millis(600));
    tour.shot("viewer-text");
    tour.keys("escape");
    tour.wait_gone("picture-viewer");
    tour.pass(std::time::Duration::from_millis(400));
    tour.click("field");

    // What is half written waits for its writer.
    tour.write("Half a thou");
    tour.pass(std::time::Duration::from_millis(600));
    tour.click("go home");
    tour.wait_gone("composer");
    tour.click(&room);
    tour.wait("composer");
    tour.write("ght");
    tour.keys("enter");
    tour.wait("message Half a thought");
}
