//! After a meeting: a time it was held, its recordings, what was said, and the minutes of it.

use super::{
    Style, ask, begin, handed, moment, open, prepared, press, press_settled, reach, said,
    until_told, walks,
};
use ows_ui::{Language, Workspace, tour::Tour};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

walks! {
    held: held_in_chinese, held_in_english;
    reading: reading_in_chinese, reading_in_english;
    minutes: minutes_in_chinese, minutes_in_english;
    correcting: correcting_in_chinese, correcting_in_english;
    making: making_in_chinese, making_in_english;
    removing: removing_in_chinese, removing_in_english;
    states: states_in_chinese, states_in_english;
    shared: shared_in_chinese, shared_in_english;
}

/// A place to save something, gone from an earlier walk.
fn place(name: &str) -> PathBuf {
    let file = std::env::temp_dir().join(format!("ows-meet-{name}"));
    let _ = std::fs::remove_file(&file);
    file
}

/// Waits until a file was written, and reads its beginning.
fn written(tour: &mut Tour, file: &PathBuf) -> Vec<u8> {
    for _ in 0..40 {
        match std::fs::read(file) {
            Ok(bytes) if !bytes.is_empty() => return bytes,
            _ => moment(tour),
        }
    }
    panic!("{} was not written", file.display());
}

fn held(style: Style) {
    let (Some(weekly), Some(call)) = (prepared("weekly"), prepared("call")) else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    open(&mut tour, &format!("join/{weekly}"));
    tour.wait("detail");
    tour.click("tab held");
    tour.wait("held");
    tour.shot("history");
    tour.click("held");
    tour.wait("minutes-post");
    tour.wait("attendance-csv");
    tour.shot("held");
    let file = place("attendance.csv");
    tour.answer([file.clone()]);
    tour.click("attendance-csv");
    let kept = String::from_utf8(written(&mut tour, &file)).unwrap();
    assert!(kept.contains("Grace Hopper"), "{kept}");
    if tour.sees("approve") {
        tour.click("approve");
        let asked = json!({ "meeting": weekly, "call": call });
        until_told(&mut tour, "meet.minutes.status", asked, |answer| {
            answer["posts"][0]["state"] == "posted"
        });
    }
    tour.wait("post-chat");
    tour.shot("posted");
    let recording = tour
        .names()
        .into_iter()
        .find(|name| name.starts_with("recording "));
    tour.click(&recording.expect("a recording"));
    tour.wait("recording-facts");
    // Escape goes back the way that led here.
    tour.keys("escape");
    tour.wait("minutes-post");
    tour.keys("escape");
    tour.wait("detail");
    tour.keys("escape");
    tour.wait_gone("detail");
}

fn reading(style: Style) {
    let (Some(ready), Some(many)) = (prepared("ready"), prepared("many")) else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    open(&mut tour, &format!("recording/{many}"));
    tour.wait("passage 3");
    tour.shot("transcript");
    // A search asks the server, and gives its matches in pages.
    tour.click("find");
    tour.write("the");
    tour.keys("enter");
    tour.wait("more-matches");
    tour.shot("matches");
    tour.click("more-matches");
    moment(&mut tour);
    tour.click("clear-search");
    tour.wait("passage 0");
    tour.click("find");
    tour.write("nothing like it");
    tour.keys("enter");
    tour.wait("transcript-empty");
    tour.click("clear-search");
    // Files of the recording, and of what was said.
    let file = place("microphone.ogg");
    tour.answer([file.clone()]);
    tour.click("download");
    moment(&mut tour);
    tour.shot("files");
    let audio = tour.names().into_iter().find(|name| name.ends_with(".ogg"));
    tour.click(&audio.expect("a file of sound"));
    assert_eq!(written(&mut tour, &file)[..4], *b"OggS");
    let file = place("subtitles.vtt");
    tour.answer([file.clone()]);
    tour.click("transcript-more");
    tour.wait("subtitles");
    tour.shot("transcript-menu");
    tour.click("subtitles");
    assert!(written(&mut tour, &file).starts_with(b"WEBVTT"));
    tour.click("play");
    let address = handed(&mut tour);
    assert!(address.contains(&many), "{address}");
    tour.shot("plays-in-browser");
    // Letting someone else have it.
    open(&mut tour, &format!("recording/{ready}"));
    tour.wait("point 0");
    tour.click("share");
    tour.wait("share-person");
    moment(&mut tour);
    tour.click("share-person");
    tour.write("grace");
    moment(&mut tour);
    let found = tour
        .names()
        .into_iter()
        .find(|name| name.starts_with("found Grace"));
    tour.click(&found.expect("Grace is found"));
    tour.click("share-role");
    let plays = format!("choose {}", said(style, "meet.detail.mayPlay"));
    tour.wait(&plays);
    tour.shot("share");
    tour.click(&plays);
    tour.wait_gone(&plays);
    press_settled(&mut tour, "confirm");
    tour.wait_gone("confirm");
    tour.shot("shared");
}

fn minutes(style: Style) {
    let (Some(ready), Some(summary)) = (prepared("ready"), prepared("summary")) else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    let read = json!({ "summary": summary });
    open(&mut tour, &format!("recording/{ready}"));
    tour.wait("point 0");
    tour.shot("minutes");
    // A passage a point rests on is shown where it was said.
    let cited = tour
        .names()
        .into_iter()
        .find(|name| name.starts_with("cite "));
    tour.click(&cited.expect("a passage"));
    tour.shot("cited");
    press(&mut tour, "minutes", "edit point 3");
    tour.wait("point-text");
    tour.click("point-text");
    tour.keys("secondary-a");
    let words = format!("Prepare the staffing forecast, {}", style.0);
    tour.write(&words);
    reach(&mut tour, "minutes", "point-owner");
    if tour.sees("clear-owner") {
        tour.click("clear-owner");
        moment(&mut tour);
    }
    tour.click("point-owner");
    tour.write("grace");
    moment(&mut tour);
    let found = tour
        .names()
        .into_iter()
        .find(|name| name.starts_with("found Grace"));
    tour.click(&found.expect("Grace is found"));
    reach(&mut tour, "minutes", "save-point");
    tour.shot("point-edited");
    tour.click("save-point");
    until_told(&mut tour, "minutes.summary.get", read.clone(), |answer| {
        let point = &answer["structuredResult"][3];
        point["text"] == words.as_str() && point["assigneeId"].is_string()
    });
    tour.wait("edit point 3");
    tour.shot("point-saved");
    let file = place("minutes.md");
    tour.answer([file.clone()]);
    tour.click("minutes-more");
    tour.wait("markdown");
    tour.shot("minutes-menu");
    tour.click("markdown");
    let kept = String::from_utf8(written(&mut tour, &file)).unwrap();
    // Markdown has its own way with punctuation.
    assert!(kept.contains("Prepare the staffing forecast"), "{kept}");
    // Who may read what the minutes rest on.
    for shared in [true, false] {
        tour.click("minutes-more");
        tour.wait("evidence");
        moment(&mut tour);
        tour.click("evidence");
        tour.wait("evidence-person");
        moment(&mut tour);
        tour.click("evidence-person");
        tour.write("grace");
        moment(&mut tour);
        let found = tour
            .names()
            .into_iter()
            .find(|name| name.starts_with("found Grace"));
        tour.click(&found.expect("Grace is found"));
        tour.wait("unshare");
        if shared {
            tour.shot("evidence");
        }
        press_settled(&mut tour, if shared { "confirm" } else { "unshare" });
        tour.wait_gone("evidence-person");
    }
    tour.shot("evidence-removed");
    // To-dos of the points, a document, and what the person thinks of them. What was said last lies over these.
    tour.pass(Duration::from_secs(6));
    let end = |tour: &mut Tour| {
        for _ in 0..8 {
            tour.scroll("minutes", 300.);
        }
        moment(tour);
    };
    end(&mut tour);
    tour.shot("minutes-end");
    for name in ["propose", "create-doc"] {
        if tour.sees(name) {
            tour.click(name);
            tour.shot(name);
            tour.pass(Duration::from_secs(6));
            end(&mut tour);
        }
    }
    tour.wait("open-doc");
    tour.click("good");
    tour.shot("judged");
    tour.pass(Duration::from_secs(6));
    // The same again takes it back.
    tour.click("good");
    moment(&mut tour);
}

/// A passage is corrected, and an earlier version is read again.
fn correcting(style: Style) {
    let Some(many) = prepared("many") else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    let recording = ask(
        &mut tour,
        "recording.recording.get",
        json!({ "recording": many }),
    );
    let find = json!({ "recording": many, "sourceRevision": recording["revision"] });
    let id = ask(&mut tour, "transcription.transcript.find", find)["transcript"].clone();
    let read = json!({ "transcript": id });
    let revision = |answer: &Value| answer["revision"].as_i64().unwrap();
    let before = revision(&ask(
        &mut tour,
        "transcription.transcript.get",
        read.clone(),
    ));
    open(&mut tour, &format!("recording/{many}"));
    tour.wait("passage 3");
    tour.click("passage 1");
    tour.wait("correct");
    tour.shot("passage");
    tour.click("correct");
    tour.wait("words");
    tour.click("words");
    tour.keys("secondary-a");
    let words = format!("We need two reviewers for draft {before}.");
    tour.write(&words);
    // An earlier walk may have said already who spoke.
    if !tour.sees("chosen Grace Hopper") {
        tour.click("speaker");
        tour.write("grace");
        moment(&mut tour);
        let found = tour
            .names()
            .into_iter()
            .find(|name| name.starts_with("found Grace"));
        tour.click(&found.expect("Grace is found"));
    }
    tour.shot("correcting");
    tour.click("save-words");
    until_told(&mut tour, "transcription.transcript.get", read, |answer| {
        revision(answer) == before + 1 && answer["segments"][1]["text"] == words.as_str()
    });
    tour.wait("revision-before");
    tour.shot("corrected");
    tour.click("revision-before");
    tour.shot("before-the-correction");
    tour.click("revision-after");
    moment(&mut tour);
}

/// The walk's own recording of those that were prepared for one language each.
fn own(style: Style, name: &str) -> Option<String> {
    let mark = match style.1 {
        Language::Chinese => "Zh",
        Language::English => "En",
    };
    prepared(&format!("{name}{mark}"))
}

/// A transcript is asked for, and the minutes of it.
fn making(style: Style) {
    let Some(id) = own(style, "talk") else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    open(&mut tour, &format!("recording/{id}"));
    tour.wait("generate-transcript");
    tour.shot("no-transcript");
    tour.click("generate-transcript");
    tour.shot("transcribing");
    tour.wait("passage 1");
    tour.wait("generate-minutes");
    tour.shot("no-minutes");
    tour.click("generate-minutes");
    tour.wait("point 0");
    tour.shot("made");
}

/// A recording is deleted, once the person said so twice.
fn removing(style: Style) {
    let Some(id) = own(style, "spare") else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    open(&mut tour, &format!("recording/{id}"));
    tour.wait("delete");
    tour.click("delete");
    tour.wait("confirm");
    tour.shot("deleting");
    press_settled(&mut tour, "confirm");
    tour.wait("new-meeting");
    tour.shot("deleted");
    open(&mut tour, &format!("recording/{id}"));
    tour.wait("gone");
    tour.shot("no-recording");
}

/// Recordings that are being made, failed, or have no transcript or no minutes.
fn states(style: Style) {
    let names = [
        "partial",
        "failed",
        "recording",
        "finalizing",
        "plain",
        "vain",
    ];
    let ids = names.map(prepared);
    if ids.iter().any(Option::is_none) {
        return;
    }
    let Some(mut tour) = begin(style) else {
        return;
    };
    for (name, id) in names.into_iter().zip(ids.into_iter().flatten()) {
        open(&mut tour, &format!("recording/{id}"));
        tour.wait("recording-facts");
        moment(&mut tour);
        tour.shot(name);
    }
}

/// Someone the recording was shared with is offered what they may do, and no more. Walked as another person than the
/// one who walks `reading`.
fn shared(style: Style) {
    let (Some(ready), Some(weekly)) = (prepared("ready"), prepared("weekly")) else {
        return;
    };
    let Some(mut tour) = begin(style) else {
        return;
    };
    let recording = ask(
        &mut tour,
        "recording.recording.get",
        json!({ "recording": ready }),
    );
    open(&mut tour, &format!("recording/{ready}"));
    tour.wait("recording-facts");
    let owns = recording["you"]["role"] == "owner";
    tour.wait(if owns { "passage 1" } else { "no-transcript" });
    moment(&mut tour);
    for (name, right) in [
        ("download", "export"),
        ("share", "share"),
        ("delete", "delete"),
    ] {
        assert_eq!(recording["you"][right], tour.sees(name), "{name}");
    }
    tour.shot("shared-with-me");
    // Its transcript is shared by itself, with the minutes it stands for. The workspace names it to its owner alone, so
    // the others come to it by a link.
    if let Some(transcript) = prepared("transcript") {
        let api = tour.update(|_, cx| Workspace::of(cx).api.clone());
        let input = json!({ "transcript": transcript });
        let read = api.call_value("transcription.transcript.get", &input);
        open(
            &mut tour,
            &format!("transcript/{transcript}/3?segment=mic-1%3A1"),
        );
        tour.wait(if read.is_ok() { "passage 1" } else { "gone" });
        moment(&mut tour);
        tour.shot(if read.is_ok() {
            "evidence-shared-with-me"
        } else {
            "evidence-not-shared"
        });
    }
    let hosts = super::meeting(&mut tour, &weekly)["you"] == "host";
    open(&mut tour, &format!("join/{weekly}"));
    tour.wait("detail");
    tour.shot("as-invited");
    tour.click("tab held");
    tour.wait("held");
    tour.click("held");
    tour.wait("back");
    moment(&mut tour);
    assert_eq!(
        hosts,
        tour.sees("attendance-csv"),
        "only the host reads who was there"
    );
    tour.shot("held-as-invited");
}
