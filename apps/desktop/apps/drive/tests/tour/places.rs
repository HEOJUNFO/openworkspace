//! The places, and files that are sent, chosen, copied, moved and deleted.

use super::*;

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
