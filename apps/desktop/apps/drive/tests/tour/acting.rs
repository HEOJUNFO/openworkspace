//! What is done with files: names, stars, copies, places, the trash, downloads, and transfers that are held up.

use super::*;
use gpui::App;
use ows_ui::Workspace;

const SETTLE: Duration = Duration::from_millis(500);

/// Waits for what the workspace says of a file, not for what is on the screen.
fn on_the_server(tour: &mut Tour, name: &str, is: impl Fn(&Value) -> bool) {
    let me = Person::me();
    tour.until(&format!("the workspace has {name} so"), |_| {
        me.file(name).filter(&is).map(|_| ())
    });
}
fn menu(tour: &mut Tour, file: &str, act: &str) {
    tour.right_click(&format!("file {file}"));
    tour.wait(act);
    tour.click(act);
}
fn enter(tour: &mut Tour, mark: &str) {
    tour.click("place files");
    tour.double_click(&format!("file {mark}"));
    tour.wait("step files");
    tour.pass(SETTLE);
}
/// Nothing goes to the person's own Downloads.
fn downloads_to(tour: &mut Tour, folder: &std::path::Path) {
    let folder = folder.to_owned();
    tour.update(|_, cx: &mut App| {
        Workspace::of(cx).store.choose("downloads folder", &folder);
    });
}

fn acting(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-acting", look, language) else {
        return;
    };
    let mark = mark();
    folder(&mut tour, &mark);
    let number = mark.rsplit(' ').next().unwrap().to_owned();
    let (alpha, omega) = (format!("alpha{number}.txt"), format!("omega{number}.txt"));
    let beta = format!("beta{number}.md");
    let here = local(
        &mark,
        &[
            (&alpha, "The first of them."),
            (
                &beta,
                "# Second\n\nA longer text than the first, by some words.",
            ),
            ("Trip/plan.txt", "go"),
        ],
    );
    let dropped = [&alpha, &beta, "Trip"].map(|name| here.join(name));
    tour.drop_files(dropped.to_vec(), "files", |_| {});
    tour.wait("file Trip");
    tour.wait(&format!("file {beta}"));
    tour.wait("close-transfers");
    tour.click("close-transfers");

    // Its name and its star.
    tour.right_click(&format!("file {alpha}"));
    tour.wait("rename");
    tour.shot("menu");
    tour.click("rename");
    tour.wait("confirm");
    tour.pass(SETTLE);
    tour.keys("secondary-a");
    tour.write(&omega);
    tour.shot("rename");
    tour.keys("enter");
    tour.wait(&format!("file {omega}"));
    on_the_server(&mut tour, &omega, |_| true);
    tour.pass(SETTLE);
    menu(&mut tour, &omega, "star");
    on_the_server(&mut tour, &omega, |file| file["starred"] == true);
    menu(&mut tour, &omega, "copy");
    let copied = |names: &[String]| {
        let named = |name: &&String| name.starts_with("file ") && name.contains(&omega);
        names.iter().filter(named).count() == 2
    };
    for _ in 0..60 {
        if copied(&tour.names()) {
            break;
        }
        tour.pass(Duration::from_millis(100));
    }
    assert!(copied(&tour.names()), "{:?}", tour.names());
    tour.shot("starred-and-copied");

    // The order, and one kind alone.
    tour.click("clear-chosen");
    tour.click("sort");
    tour.wait("size");
    tour.shot("sort");
    tour.click("size");
    tour.pass(SETTLE);
    tour.click("reverse");
    tour.pass(SETTLE);
    tour.shot("smallest-first");

    // To another folder: chosen in a list, taken back, and dragged there.
    tour.click(&format!("file {beta}"));
    tour.click("do move");
    tour.wait("into Trip");
    tour.pass(SETTLE);
    tour.shot("move");
    tour.click("into Trip");
    tour.pass(SETTLE);
    tour.click("confirm");
    tour.wait_gone(&format!("file {beta}"));
    tour.wait("undo");
    tour.shot("moved");
    tour.click("undo");
    tour.wait(&format!("file {beta}"));
    tour.pass(Duration::from_millis(1500));
    let folder_of = |name: &str| Person::me().file(name).unwrap()["parentId"].clone();
    let (trip, id) = (
        Person::me().file("Trip").unwrap()["id"].clone(),
        Person::me().file(&beta).unwrap()["id"].clone(),
    );
    assert_ne!(folder_of(&beta), trip);
    tour.drag(&format!("file {beta}"), "file Trip", |tour| {
        tour.pass(Duration::from_millis(900));
        tour.shot("dragging");
    });
    tour.wait_gone(&format!("file {beta}"));
    on_the_server(&mut tour, &beta, |file| file["parentId"] == trip);
    // What was dragged lies ready for another program, had the drag left the window.
    let ready = std::env::temp_dir().join("open-workspace-dragged");
    let ready = ready.join(id.as_str().unwrap()).join(&beta);
    assert!(std::fs::read_to_string(ready).unwrap().contains("Second"));

    tour.click("file Trip");
    tour.click("do info");
    tour.wait("close-details");
    tour.pass(SETTLE);
    tour.shot("folder-details");
    tour.click("close-details");

    // To the computer: a file, and a folder with what is in it.
    let into = std::env::temp_dir().join(format!("{mark} downloads"));
    std::fs::create_dir_all(&into).unwrap();
    downloads_to(&mut tour, &into);
    tour.click(&format!("file {omega}"));
    let one_more = tour.update(|_, cx| Modifiers::secondary_key(cx));
    tour.click_with("file Trip", one_more);
    tour.click("do download");
    tour.wait(&format!("transfer {beta}"));
    tour.wait(&format!("reveal {beta}"));
    tour.wait("close-transfers");
    tour.shot("downloaded");
    let words = |path: &std::path::Path| std::fs::read_to_string(path).unwrap();
    assert_eq!(words(&into.join(&omega)), "The first of them.");
    assert_eq!(words(&into.join("Trip").join("plan.txt")), "go");
    std::fs::remove_dir_all(&into).unwrap();
    tour.click("close-transfers");

    // To the trash and back.
    tour.keys("escape");
    tour.click(&format!("file {omega}"));
    tour.keys("delete");
    tour.wait_gone(&format!("file {omega}"));
    on_the_server(&mut tour, &omega, |file| file["trashedAt"].is_number());
    tour.click("place trash");
    tour.wait(&format!("file {omega}"));
    tour.pass(SETTLE);
    tour.shot("trash");
    tour.click(&format!("file {omega}"));
    tour.click("do restore");
    on_the_server(&mut tour, &omega, |file| file["trashedAt"].is_null());
    enter(&mut tour, &mark);
    tour.wait(&format!("file {omega}"));
    tour.click("place starred");
    tour.wait(&format!("file {omega}"));
    tour.shot("starred");
    std::fs::remove_dir_all(here).unwrap();
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn acting_in_english() {
    acting("google:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn acting_in_chinese() {
    acting("slack:dark", Language::Chinese);
}

/// One large file: held, let go on, stopped, and sent again.
fn transfers(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-transfers", look, language) else {
        return;
    };
    let mark = mark();
    folder(&mut tour, &mark);
    let here = local(&mark, &[("words.txt", "small")]);
    let large = here.join("large.bin");
    let bytes: Vec<u8> = (0..96 * 1024 * 1024u32).map(|at| (at >> 7) as u8).collect();
    std::fs::write(&large, bytes).unwrap();
    tour.drop_files(vec![large, here.join("words.txt")], "files", |_| {});
    tour.click("pause large.bin");
    tour.pass(Duration::from_millis(1500));
    tour.shot("paused");
    // It goes on, is held once more, and is given up. To a workspace on the same machine it would be there too soon.
    tour.click("pause large.bin");
    tour.click("pause large.bin");
    tour.click("stop large.bin");
    tour.wait("again large.bin");
    tour.shot("stopped");
    assert_eq!(Person::me().file("large.bin"), None);
    tour.click("again large.bin");
    for _ in 0..600 {
        if tour.sees("file large.bin") {
            break;
        }
        tour.pass(Duration::from_millis(100));
    }
    tour.wait("file large.bin");
    tour.wait("close-transfers");
    tour.shot("sent");
    tour.click("close-transfers");
    std::fs::remove_dir_all(here).unwrap();
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn transfers_in_english() {
    transfers("google:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn transfers_in_chinese() {
    transfers("slack:dark", Language::Chinese);
}

/// Every kind the New menu offers is made and opened, and an Office file becomes a document as it is sent.
fn making(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-making", look, language) else {
        return;
    };
    let mark = mark();
    folder(&mut tour, &mark);
    tour.click("new");
    tour.wait("new doc");
    tour.shot("new");
    let kinds: Vec<String> = tour
        .names()
        .into_iter()
        .filter_map(|name| name.strip_prefix("new ").map(str::to_owned))
        .filter(|kind| kind != "drive")
        .collect();
    tour.keys("escape");
    assert!(kinds.len() >= 7, "{kinds:?}");
    for kind in &kinds {
        enter(&mut tour, &mark);
        tour.click("new");
        tour.wait(&format!("new {kind}"));
        tour.click(&format!("new {kind}"));
        for _ in 0..100 {
            if tour.names().iter().any(|name| name.starts_with("shown ")) {
                break;
            }
            tour.pass(Duration::from_millis(100));
        }
        let shown = tour.names();
        let shown = shown.iter().find_map(|name| name.strip_prefix("shown "));
        let shown = shown.unwrap_or_else(|| panic!("no {kind} was opened"));
        let files: Vec<Value> = Person::me().0.get("/workspace-api/files").unwrap();
        let made = files.iter().find(|file| file["id"] == *shown).unwrap();
        assert_eq!(made["kind"], **kind);
        tour.update(|window, cx| open(Route::of(["drive"]), window, cx));
        tour.wait("place files");
    }
    enter(&mut tour, &mark);
    tour.shot("made");
    tour.click("layout");
    tour.pass(Duration::from_millis(1500));
    tour.shot("made-cards");
    tour.click("layout");
    tour.click("preferences");
    tour.wait("converts");
    tour.pass(SETTLE);
    tour.click("converts");
    tour.shot("settings");
    tour.click("done");
    tour.pass(SETTLE);
    let here = local(&mark, &[("Letter.docx", "not really one")]);
    tour.drop_files(vec![here.join("Letter.docx")], "files", |_| {});
    tour.wait("file Letter");
    on_the_server(&mut tour, "Letter", |file| file["kind"] == "doc");
    tour.click("preferences");
    tour.wait("converts");
    tour.pass(SETTLE);
    tour.click("converts");
    tour.click("done");
    tour.pass(SETTLE);
    tour.drop_files(vec![here.join("Letter.docx")], "files", |_| {});
    tour.wait("file Letter.docx");
    tour.wait("sent-copy");
    tour.shot("offered");
    std::fs::remove_dir_all(here).unwrap();
    // Only a workspace of the tour's own gets a template, since everyone would be offered it.
    let me = Person::me();
    let template = std::env::var("OWS_TOUR_MODEL").ok().map(|_| {
        let template = json!({
            "title": format!("{mark} letter"), "kind": "doc", "category": "Letters",
            "description": "How we write to those who travel with us.", "text": "Dear traveler,",
        });
        me.call("office.template.org.publish", template)
    });
    tour.click("new");
    tour.wait("from-template");
    tour.click("from-template");
    tour.pass(Duration::from_millis(1200));
    tour.shot("templates");
    if let Some(template) = template {
        tour.click(&format!("use {mark} letter"));
        on_the_server(&mut tour, &format!("{mark} letter"), |file| {
            file["kind"] == "doc"
        });
        me.call(
            "office.template.org.delete",
            json!({ "id": template["id"] }),
        );
        tour.update(|window, cx| open(Route::of(["drive"]), window, cx));
        tour.wait("place files");
    } else {
        tour.keys("escape");
    }
    tour.pass(SETTLE);
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn making_in_english() {
    making("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn making_in_chinese() {
    making("google:dark", Language::Chinese);
}
