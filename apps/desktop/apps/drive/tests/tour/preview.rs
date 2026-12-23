//! Files that Drive shows itself: pictures, text, code, Markdown, PDF, archives, and sound for the system's player.

use super::*;

/// A PDF of three pages with a line of text each.
fn letter() -> String {
    let kids: String = (0..3)
        .map(|page| format!("{} 0 R ", 4 + 2 * page))
        .collect();
    let mut pdf = format!(
        "%PDF-1.4\n1 0 obj <</Type/Catalog/Pages 2 0 R>> endobj\n\
         2 0 obj <</Type/Pages/Kids[{kids}]/Count 3>> endobj\n\
         3 0 obj <</Type/Font/Subtype/Type1/BaseFont/Helvetica>> endobj\n"
    );
    for page in 0..3 {
        let words = format!(
            "0.2 0.4 0.8 rg 60 60 475 24 re f 0 g BT /F1 28 Tf 60 740 Td (The trip, page {}) Tj ET",
            page + 1
        );
        let at = 4 + 2 * page;
        pdf += &format!(
            "{at} 0 obj <</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]\
             /Resources<</Font<</F1 3 0 R>>>>/Contents {} 0 R>> endobj\n\
             {} 0 obj <</Length {}>> stream\n{words}\nendstream endobj\n",
            at + 1,
            at + 1,
            words.len()
        );
    }
    pdf + "trailer <</Root 1 0 R>>\n%%EOF"
}

fn preview(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-preview", look, language) else {
        return;
    };
    let mark = mark();
    folder(&mut tour, &mark);
    let long: String = (0..12_000)
        .map(|line| format!("line {line} of the log\n"))
        .collect();
    let code = "/// How far it is.\nfn distance(from: f64, to: f64) -> f64 {\n    (to - from).abs() // never less than nothing\n}\n";
    let notes = "# The trip\n\nLeave at **nine**, with:\n\n- tickets\n- a map\n\n| Who | Seat |\n| --- | --- |\n| Ada | 1 |\n| Grace | 2 |\n\n> Bring water.\n";
    let here = local(
        &mark,
        &[
            ("notes.md", notes),
            ("distance.rs", code),
            ("long.log", &long),
            ("letter.pdf", &letter()),
            ("seats.csv", "Who,Seat\nAda,1\nGrace,2\n"),
            ("broken.pdf", "this is no PDF"),
        ],
    );
    let sea = image::RgbaImage::from_fn(900, 560, |x, y| {
        let light = (x / 5) as u8;
        image::Rgba(if y < 260 {
            [120, 170 + light / 4, 240, 255]
        } else {
            [20, 90 + light / 3, 150, 255]
        })
    });
    sea.save(here.join("sea.png")).unwrap();
    std::fs::write(here.join("trip.zip"), include_bytes!("../files/trip.zip")).unwrap();
    std::fs::write(here.join("wave.mp3"), [0xff, 0xfb, 0x90, 0]).unwrap();
    let names = [
        "notes.md",
        "distance.rs",
        "long.log",
        "letter.pdf",
        "seats.csv",
        "broken.pdf",
        "sea.png",
        "trip.zip",
        "wave.mp3",
    ];
    let dropped = names.map(|name| here.join(name));
    tour.drop_files(dropped.to_vec(), "files", |_| {});
    for name in names {
        tour.wait(&format!("file {name}"));
    }
    tour.wait("close-transfers");
    tour.click("close-transfers");
    let settle = Duration::from_millis(900);
    for (name, shown) in [
        ("sea.png", "picture"),
        ("notes.md", "text"),
        ("distance.rs", "text"),
        ("long.log", "text"),
        ("trip.zip", "archive"),
        ("broken.pdf", "preview-card"),
    ] {
        tour.double_click(&format!("file {name}"));
        tour.wait(shown);
        tour.pass(settle);
        if name == "trip.zip" {
            tour.click("entry plan.md");
            tour.wait("inside plan.md");
            tour.click("entry Pictures/sea.bin");
            tour.wait("inside Pictures/sea.bin");
            tour.pass(settle);
        }
        tour.shot(name.split('.').next().unwrap());
        tour.click("close-preview");
        tour.wait(&format!("file {name}"));
    }
    tour.double_click("file letter.pdf");
    tour.wait("painted 1");
    tour.pass(settle);
    tour.shot("letter");
    tour.click("page-after");
    tour.click("page-after");
    tour.click("larger");
    tour.wait("painted 3");
    tour.pass(settle);
    tour.shot("letter-larger");
    tour.click("fit");
    tour.wait("painted 3");
    tour.click("preview-more");
    tour.wait("info");
    tour.shot("more");
    tour.click("info");
    tour.wait("details");
    tour.pass(settle);
    tour.shot("beside-details");
    tour.click("close-details");
    // Escape leads back to the folder.
    tour.keys("escape");
    tour.wait("file wave.mp3");
    // A sound goes to the system's player, which a test only takes note of.
    tour.double_click("file wave.mp3");
    tour.wait("play");
    tour.shot("wave");
    tour.click("play");
    tour.wait("play");
    tour.pass(settle);
    let played = std::env::temp_dir().join("open-workspace-played/wave.mp3");
    assert!(played.exists());
    tour.click("close-preview");
    // The table is edited in a copy.
    tour.wait("file seats.csv");
    tour.double_click("file seats.csv");
    tour.wait("text");
    tour.pass(settle);
    tour.shot("seats");
    tour.click("edit-copy");
    tour.wait("copy-name");
    tour.pass(settle);
    tour.shot("copy");
    tour.click("make-copy");
    tour.wait_gone("copy-name");
    let me = Person::me();
    let made = me.file("seats").expect("a sheet was made of the table");
    assert_eq!(made["kind"], "sheet");
    std::fs::remove_dir_all(here).unwrap();
    tour.update(|window, cx| open(Route::of(["files"]), window, cx));
    clean(&mut tour, &mark);
}

#[test]
#[ignore = "walks through a running workspace"]
fn preview_in_english() {
    preview("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn preview_in_chinese() {
    preview("google:dark", Language::Chinese);
}
