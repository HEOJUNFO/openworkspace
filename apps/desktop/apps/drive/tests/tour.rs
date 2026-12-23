//! Drive, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-drive --test tour -- --ignored`.

use gpui::Modifiers;
use ows_shell::testing::tour;
use ows_ui::{Language, tour::Tour};
use std::{path::PathBuf, time::Duration};

/// Something in the names of what a tour makes, so that it finds its own files, and nobody takes them for theirs.
fn mark() -> String {
    let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
    format!("Drive tour {}", now.as_millis() % 100_000_000)
}

fn begin(name: &str, look: &str, language: Language) -> Option<Tour> {
    let mut tour = tour(
        name,
        look,
        language,
        (1280., 800.),
        vec![ows_drive::entry()],
    )?;
    tour.wait("place files");
    Some(tour)
}

/// A folder of its own in the person's files, open.
fn folder(tour: &mut Tour, name: &str) {
    tour.click("place files");
    tour.wait("new");
    tour.click("new");
    tour.wait("new-folder");
    tour.click("new-folder");
    tour.wait("confirm");
    tour.keys("secondary-a");
    tour.write(name);
    tour.keys("enter");
    tour.wait(&format!("file {name}"));
    tour.double_click(&format!("file {name}"));
    tour.wait("step files");
    tour.wait("empty");
}

/// Moves the tour's folder to the trash, and deletes it there for good.
fn clean(tour: &mut Tour, name: &str) {
    tour.click("place files");
    tour.wait(&format!("file {name}"));
    tour.click(&format!("file {name}"));
    tour.click("do trash");
    tour.wait_gone(&format!("file {name}"));
    tour.click("place trash");
    tour.wait(&format!("file {name}"));
    tour.click(&format!("file {name}"));
    tour.click("do delete");
    tour.wait("confirm");
    tour.shot("delete");
    tour.click("confirm");
    tour.wait_gone(&format!("file {name}"));
}

/// Files of the computer to send, in a folder of the test's own.
fn local(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let folder = std::env::temp_dir().join(name);
    for (file, words) in files {
        let path = folder.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, words).unwrap();
    }
    folder
}

fn places(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-places", look, language) else {
        return;
    };
    for place in [
        "home",
        "files",
        "shared-drives",
        "shared",
        "recent",
        "starred",
        "trash",
        "storage",
    ] {
        tour.click(&format!("place {place}"));
        tour.pass(Duration::from_millis(400));
        tour.shot(place);
    }
    tour.click("place files");
    tour.click("layout");
    tour.pass(Duration::from_millis(1500));
    tour.shot("cards");
    tour.click("layout");
}

#[test]
#[ignore = "walks through a running workspace"]
fn places_in_english() {
    places("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn places_in_chinese() {
    places("slack.emerald:dark", Language::Chinese);
}

fn files(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-files", look, language) else {
        return;
    };
    let mark = mark();
    folder(&mut tour, &mark);
    tour.shot("empty");
    // Three files and a folder with two more, dropped from the computer.
    let here = local(
        &mark,
        &[
            ("alpha.txt", "first"),
            ("beta.md", "# Second"),
            ("gamma.csv", "a,b\n1,2"),
            ("Trip/plan.txt", "go"),
            ("Trip/Tickets/one.txt", "seat 1"),
        ],
    );
    let dropped = ["alpha.txt", "beta.md", "gamma.csv", "Trip"].map(|name| here.join(name));
    tour.drop_files(dropped.to_vec(), "files", |tour| tour.shot("dropping"));
    tour.wait("file alpha.txt");
    tour.wait("file Trip");
    tour.wait("transfer one.txt");
    tour.wait("close-transfers");
    tour.shot("uploaded");
    tour.click("close-transfers");
    // The same name once more: both are kept.
    tour.drop_files(vec![here.join("alpha.txt")], "files", |_| {});
    tour.wait("taken-replace");
    tour.shot("taken");
    tour.click("confirm");
    tour.wait("file alpha (1).txt");
    tour.wait("close-transfers");
    tour.click("close-transfers");
    // Choosing: one, one more, a range, all, none.
    tour.click("file alpha.txt");
    let one_more = tour.update(|_, cx| Modifiers::secondary_key(cx));
    tour.click_with("file gamma.csv", one_more);
    tour.shot("two-chosen");
    tour.click_with("file alpha.txt", Modifiers::shift());
    tour.keys("secondary-a");
    tour.shot("all-chosen");
    tour.keys("escape");
    tour.keys("down down enter");
    tour.pass(Duration::from_millis(300));
    std::fs::remove_dir_all(here).unwrap();
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn files_in_english() {
    files("slack:light", Language::English);
}
