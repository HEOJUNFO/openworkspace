//! Contacts, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-contacts --test tour --
//! --ignored`. It changes what it made itself and nothing else. With `OWS_TOUR_ALONE=1` the workspace is the tour's
//! own: then it also begins a conversation and a call, merges every match and empties the trash.

use ows_shell::testing::tour;
use ows_ui::{Language, Workspace, tour::Tour};
use serde_json::json;
use std::{
    path::PathBuf,
    sync::Mutex,
    time::{Duration, SystemTime},
};

fn alone() -> bool {
    std::env::var_os("OWS_TOUR_ALONE").is_some()
}

struct Walk {
    tour: Tour,
    /// Stands in the name of all that the tour makes.
    mark: String,
    folder: PathBuf,
}

impl Walk {
    fn begin(look: &str, language: Language, mark: &str) -> Option<Self> {
        let entries = vec![ows_contacts::entry()];
        let mut tour = tour("contacts", look, language, (1360., 860.), entries)?;
        let now = SystemTime::UNIX_EPOCH.elapsed().unwrap().as_secs();
        let mark = format!("{mark}{}", now % 1_000_000);
        let folder = std::env::temp_dir().join(format!("ows-contacts-{mark}"));
        std::fs::create_dir_all(&folder).unwrap();
        tour.wait("card contacts");
        tour.click("card contacts");
        tour.wait("place mine");
        Some(Self { tour, mark, folder })
    }
    fn name(&self, name: &str) -> String {
        format!("{name} {}", self.mark)
    }
    fn write_in(&mut self, field: &str, text: &str) {
        self.tour.click(field);
        self.tour.write(text);
    }
    fn call(&mut self, id: &str, input: serde_json::Value) -> serde_json::Value {
        self.tour
            .update(|_, cx| Workspace::of(cx).api.call_value(id, &input).unwrap())
    }
    fn choose(&mut self, button: &str, choice: &str) {
        self.tour.click(button);
        self.tour.click(&format!("choose {choice}"));
        self.tour.pass(Duration::from_millis(200));
    }

    fn write_one(&mut self) {
        let nora = self.name("Nora Field");
        let picture = self.folder.join("nora.png");
        image::RgbImage::from_fn(400, 300, |x, y| {
            image::Rgb([(x / 2) as u8, (y / 2) as u8, 160])
        })
        .save(&picture)
        .unwrap();
        let tour = &mut self.tour;
        tour.click("new-label");
        tour.wait("confirm");
        tour.write(&format!("Label {}", self.mark));
        tour.shot("new-label");
        tour.keys("enter");
        tour.wait(&format!("label Label {}", self.mark));
        tour.click("create");
        tour.shot("create");
        tour.click("create-one");
        tour.wait("save");
        tour.answer([picture]);
        tour.click("choose-photo");
        tour.wait("remove-photo");
        self.write_in("full", &nora);
        self.write_in("given", "Nora");
        self.write_in("family", "Field");
        self.write_in("company", "Field & Sons");
        self.write_in("job", "Gardener");
        let mark = self.mark.clone();
        self.write_in("email 0", &format!("nora{mark}@field.example"));
        let tour = &mut self.tour;
        tour.click("add-email");
        tour.wait("email 1");
        tour.write(&format!("office{mark}@field.example"));
        tour.click("calling 0");
        tour.pass(Duration::from_millis(300));
        tour.write("+44");
        tour.pass(Duration::from_millis(400));
        tour.shot("calling-codes");
        // On to the United Kingdom.
        tour.keys("down down down enter");
        self.write_in("phone 0", "20 7946 0100");
        self.tour.shot("editor");
        let tour = &mut self.tour;
        tour.scroll("full", 900.);
        tour.click("add-address");
        tour.wait("country 0");
        tour.scroll("country 0", 900.);
        tour.pass(Duration::from_millis(200));
        tour.click("country 0");
        tour.pass(Duration::from_millis(300));
        tour.write("fr +33");
        tour.pass(Duration::from_millis(300));
        tour.keys("enter");
        self.write_in("locality 0", "Lyon");
        self.write_in("lines 0", "4 Rue des Champs");
        self.write_in("postcode 0", "69001");
        self.tour.scroll("lines 0", 900.);
        self.choose("month", "5");
        self.tour.click("day");
        self.tour.keys(&["down"; 18].join(" "));
        self.tour.keys("enter");
        self.write_in("year", "1988");
        self.tour.click(&format!("with-label Label {mark}"));
        self.write_in("notes", "Knows every tree in the park.");
        self.tour.scroll("notes", 900.);
        self.tour.click("add-field");
        self.tour.scroll("notes", 900.);
        self.write_in("field 0", "Favorite tree");
        self.write_in("value 0", "Elm");
        self.tour.shot("editor-end");
        // Leaving asks first.
        self.tour.click("leave");
        self.tour.wait("confirm");
        self.tour.shot("discard");
        self.tour.click("cancel");
        self.tour.wait_gone("confirm");
        self.tour.keys("secondary-enter");
        self.tour.wait("detail");
        self.tour.wait(&format!("fact nora{mark}@field.example"));
        self.tour.shot("detail");
    }

    fn change_one(&mut self) {
        let nora = self.name("Nora Field");
        let tour = &mut self.tour;
        tour.click("star");
        tour.wait("unstar");
        tour.click("edit");
        tour.wait("save");
        tour.click("job");
        tour.keys("end");
        tour.write(" and baker");
        tour.click("save");
        tour.wait("toast-action");
        tour.shot("saved");
        // And back to what it was.
        tour.click("toast-action");
        tour.wait_gone("toast-action");
        tour.pass(Duration::from_millis(600));
        tour.click("detail-menu");
        tour.wait("print");
        tour.shot("detail-menu");
        tour.click("print");
        assert!(tour.opened()[0].contains("/#/contacts/"));
        tour.click("mail");
        assert!(tour.opened()[0].contains("composeTo="));
        tour.click("schedule");
        assert!(tour.opened()[0].contains("#/calendar?invite="));
        tour.click("close-detail");
        tour.wait(&format!("contact {nora}"));
        tour.shot("book");
    }

    fn several(&mut self) {
        let mark = self.mark.clone();
        let (ben, eva, twin) = (
            self.name("Ben Hall"),
            self.name("Eva Stone"),
            self.name("Nora F."),
        );
        let tour = &mut self.tour;
        tour.click("create");
        tour.click("create-many");
        tour.wait("confirm");
        tour.write(&format!(
            "{ben}\n{eva} <eva{mark}@stone.example>\n{twin} <nora{mark}@field.example>"
        ));
        tour.shot("create-many");
        tour.click("confirm");
        tour.wait_gone("confirm");
        look_for(tour, &mark);
        tour.wait(&format!("contact {twin}"));
        tour.wait(&format!("contact {ben}"));
        tour.shot("search");
        // Copy an address from the line.
        tour.hover(&format!("contact {eva}"));
        tour.click(&format!("copy {eva}"));
        let copied = tour.update(|_, cx| cx.read_from_clipboard().and_then(|copied| copied.text()));
        assert_eq!(copied, Some(format!("eva{mark}@stone.example")));
        // Two at once.
        tour.click(&format!("tick {ben}"));
        tour.click(&format!("tick {eva}"));
        tour.wait("assign");
        tour.shot("chosen");
        tour.click("write");
        assert!(tour.opened()[0].contains("composeTo=eva"));
        tour.click("assign");
        tour.wait("confirm");
        self.choose("label", &format!("Label {mark}"));
        self.tour.shot("assign");
        self.tour.click("confirm");
        self.tour.wait_gone("confirm");
        self.tour.wait_gone("assign");
        // By its label, with everybody chosen.
        let tour = &mut self.tour;
        tour.click(&format!("label Label {mark}"));
        tour.wait(&format!("contact {ben}"));
        tour.click("choose-all");
        tour.wait("export-chosen");
        tour.shot("label");
        let file = self.folder.join("chosen.csv");
        tour.click("export-chosen");
        tour.wait("confirm");
        tour.shot("export");
        tour.answer([file.clone()]);
        tour.click("confirm");
        tour.until("the exported file", |_| file.exists().then_some(()));
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(
            text.contains(&format!("nora{mark}@field.example")),
            "{text}"
        );
        tour.shot("exported");
        tour.click("clear");
        tour.wait_gone("export-chosen");
        // Taken off again.
        tour.click(&format!("tick {ben}"));
        tour.click("assign");
        tour.wait("take");
        tour.click("take");
        self.choose("label", &format!("Label {mark}"));
        self.tour.click("confirm");
        self.tour.wait_gone(&format!("contact {ben}"));
    }

    fn twice_the_same(&mut self) {
        let mark = self.mark.clone();
        let (nora, twin) = (self.name("Nora Field"), self.name("Nora F."));
        let tour = &mut self.tour;
        tour.click("place mine");
        look_for(tour, &mark);
        tour.click(&format!("contact {nora}"));
        tour.wait("mail");
        tour.pass(Duration::from_millis(700));
        tour.scroll("mail", 900.);
        tour.wait(&format!("review {twin}"));
        tour.shot("matches");
        tour.click(&format!("review {twin}"));
        tour.wait("confirm");
        tour.shot("review");
        tour.click("confirm");
        tour.wait("toast-action");
        tour.wait_gone(&format!("contact {twin}"));
        tour.shot("merged");
        tour.click("toast-action");
        tour.wait(&format!("contact {twin}"));
        tour.keys("escape");
        // The chosen are merged the same way.
        tour.click(&format!("tick {nora}"));
        tour.click(&format!("tick {twin}"));
        tour.click("merge");
        tour.wait("confirm");
        tour.shot("merge-chosen");
        tour.click("cancel");
        tour.click("place fix");
        let either = [format!("pair {twin}"), format!("pair {nora}")];
        let pair = either_of(tour, &either);
        tour.shot("fix");
        if alone() {
            tour.click("merge-all");
            tour.wait("confirm");
            tour.shot("merge-all");
            tour.click("confirm");
            tour.wait("toast-action");
            tour.click("toast-action");
            tour.wait(&pair);
        }
        let one = pair.trim_start_matches("pair ").to_owned();
        tour.click(&format!("merge-pair {one}"));
        tour.wait_gone(&pair);
        tour.wait("toast-action");
        tour.click("toast-action");
        tour.wait(&pair);
        tour.click(&format!("dismiss-pair {one}"));
        tour.wait_gone(&pair);
        tour.shot("fixed");
    }

    fn files(&mut self) {
        let mark = self.mark.clone();
        let vcard = self.folder.join("people.vcf");
        let card = |name: &str, email: &str| {
            format!(
                "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:{name} {mark}\r\nEMAIL:{email}{mark}@ink.example\r\nEND:VCARD\r\n"
            )
        };
        std::fs::write(&vcard, card("Ida Ink", "ida") + &card("Olaf Ink", "olaf")).unwrap();
        let csv = self.folder.join("google.csv");
        let row = format!("Paul Ink {mark},paul{mark}@ink.example\r\n");
        std::fs::write(&csv, format!("Name,E-mail 1 - Value\r\n{row}")).unwrap();
        let big = self.folder.join("big.vcf");
        std::fs::write(&big, vec![b'x'; 300 * 1024]).unwrap();
        let tour = &mut self.tour;
        tour.click("import");
        tour.wait("choose-file");
        tour.answer([big]);
        tour.click("choose-file");
        tour.wait("import-problem");
        tour.shot("import-too-large");
        tour.answer([vcard]);
        tour.click("choose-file");
        tour.wait("file people.vcf");
        tour.shot("import");
        tour.click("confirm");
        tour.wait_gone("choose-file");
        tour.pass(Duration::from_millis(800));
        tour.click("import");
        tour.wait("import-place");
        tour.drop_files(vec![csv], "import-place", |_| {});
        tour.wait("file google.csv");
        tour.click("confirm");
        tour.wait_gone("choose-file");
        tour.shot("imported");
        look_for(tour, &format!("Ink {mark}"));
        for name in ["Ida Ink", "Olaf Ink", "Paul Ink"] {
            tour.wait(&format!("contact {name} {mark}"));
        }
        tour.click("sync");
        tour.wait("confirm");
        tour.shot("sync");
        tour.click("confirm");
        tour.wait_gone("confirm");
        let copied = tour.update(|_, cx| cx.read_from_clipboard().and_then(|copied| copied.text()));
        assert!(copied.unwrap().ends_with("/workspace-api/carddav/"));
    }

    fn looks(&mut self) {
        let tour = &mut self.tour;
        tour.click("place mine");
        tour.click("list-settings");
        tour.wait("compact");
        tour.click("compact");
        tour.click("column 1");
        tour.pass(Duration::from_millis(300));
        tour.shot("list-settings");
        tour.keys("down down down enter");
        tour.pass(Duration::from_millis(300));
        tour.click("confirm");
        tour.wait_gone("confirm");
        tour.shot("compact");
    }

    fn others(&mut self) {
        let mark = self.mark.clone();
        for name in ["Tove", "Karl"] {
            let email = format!("{}{mark}@fjord.example", name.to_lowercase());
            self.call(
                "contacts.other.record",
                json!({ "email": email, "name": format!("{name} {mark}") }),
            );
        }
        let tour = &mut self.tour;
        tour.click("place frequent");
        tour.pass(Duration::from_millis(500));
        tour.shot("frequent");
        tour.click("place other");
        tour.wait(&format!("other Tove {mark}"));
        tour.click(&format!("other Tove {mark}"));
        tour.wait("add-card");
        tour.shot("other");
        tour.keys("escape");
        tour.click(&format!("add Tove {mark}"));
        tour.wait_gone(&format!("other Tove {mark}"));
        tour.click(&format!("dismiss Karl {mark}"));
        tour.wait_gone(&format!("other Karl {mark}"));
        tour.click("place directory");
        tour.wait("group");
        tour.pass(Duration::from_millis(400));
        tour.shot("directory");
        if tour.sees("department") {
            tour.click("department");
            tour.pass(Duration::from_millis(300));
            tour.shot("departments");
            tour.keys("down down enter");
            tour.wait("below");
            tour.click("below");
            tour.shot("department");
        }
        tour.click("place directory");
        look_for(tour, "Elena");
        tour.click("member Elena Vance \u{b7} Demo");
        tour.wait("add-card");
        tour.shot("member");
        if alone() {
            tour.click("chat");
            leads_to(tour, "#/chat/c/");
            tour.click("video");
            leads_to(tour, "#/meet/call/");
        }
        tour.click("place external");
        tour.wait("manage");
        tour.pass(Duration::from_millis(300));
        tour.shot("external");
        tour.click("manage");
        assert!(tour.opened()[0].contains("#/admin/p/contacts.external"));
        // Quickly to anybody.
        tour.click("lookup");
        tour.write(&format!("Eva Stone {mark}"));
        tour.wait(&format!("found Eva Stone {mark}"));
        tour.shot("lookup");
        tour.keys("enter");
        tour.wait("detail");
        tour.wait(&format!("fact eva{mark}@stone.example"));
        // The address the search leads to.
        let route = ows_ui::Route::of(["contacts", "person", "local-user"]);
        tour.update(|window, cx| ows_ui::open(route, window, cx));
        tour.wait("detail");
        tour.pass(Duration::from_millis(600));
        tour.shot("person");
    }

    fn away(&mut self) {
        let mark = self.mark.clone();
        let eva = self.name("Eva Stone");
        let tour = &mut self.tour;
        tour.click("place mine");
        look_for(tour, &mark);
        tour.click(&format!("contact {eva}"));
        tour.wait("detail-menu");
        tour.click("detail-menu");
        tour.click("hide");
        tour.wait_gone(&format!("contact {eva}"));
        tour.shot("hidden");
        tour.wait("choose-all");
        tour.click("choose-all");
        tour.click("delete");
        tour.wait("confirm");
        tour.shot("delete");
        tour.click("confirm");
        tour.wait("nothing");
        tour.wait("toast-action");
        tour.shot("deleted");
        tour.click("toast-action");
        tour.wait(&format!("contact Ida Ink {mark}"));
        tour.click("choose-all");
        tour.click("delete");
        tour.wait("confirm");
        tour.click("confirm");
        tour.wait("nothing");
        tour.click("place trash");
        tour.wait(&format!("trashed Ida Ink {mark}"));
        tour.shot("trash");
        tour.click(&format!("recover Ida Ink {mark}"));
        tour.wait_gone(&format!("trashed Ida Ink {mark}"));
        look_for(tour, &mark);
        tour.pass(Duration::from_millis(400));
        tour.click("choose-all");
        tour.wait("purge");
        tour.shot("trash-chosen");
        tour.click("purge");
        tour.wait("confirm");
        tour.shot("purge");
        tour.click("confirm");
        tour.wait("empty");
        // The last one goes the whole way too.
        tour.click("place mine");
        look_for(tour, &mark);
        tour.click(&format!("contact Ida Ink {mark}"));
        tour.wait("detail-menu");
        tour.click("detail-menu");
        tour.click("delete-one");
        tour.wait("confirm");
        tour.click("confirm");
        tour.wait("nothing");
        tour.click("place trash");
        tour.wait(&format!("trashed Ida Ink {mark}"));
        if alone() {
            tour.click("empty-trash");
        } else {
            tour.click(&format!("trashed Ida Ink {mark}"));
            tour.click("purge");
        }
        tour.wait("confirm");
        tour.click("confirm");
        tour.wait_gone(&format!("trashed Ida Ink {mark}"));
        tour.shot("trash-empty");
        let label = format!("Label {mark}");
        tour.click(&format!("label-menu {label}"));
        tour.wait("rename-label");
        tour.shot("label-menu");
        tour.click("rename-label");
        tour.wait("confirm");
        tour.write(&format!("{label}x"));
        tour.keys("enter");
        tour.wait(&format!("label {label}x"));
        tour.click(&format!("label-menu {label}x"));
        tour.click("delete-label");
        tour.wait("confirm");
        tour.shot("delete-label");
        tour.click("confirm");
        tour.wait_gone(&format!("label {label}x"));
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// Whichever of two names is there.
fn either_of(tour: &mut Tour, names: &[String; 2]) -> String {
    for _ in 0..100 {
        if let Some(name) = names.iter().find(|name| tour.sees(name)) {
            return name.clone();
        }
        tour.pass(Duration::from_millis(100));
    }
    panic!("neither {names:?} is there: {:?}", tour.names());
}
/// Searches the list, and waits until it shows what fits.
fn look_for(tour: &mut Tour, words: &str) {
    tour.click("search");
    tour.write(words);
    tour.pass(Duration::from_millis(900));
}
/// Waits until a place was handed to the browser.
fn leads_to(tour: &mut Tour, part: &str) {
    for _ in 0..100 {
        if tour.opened().iter().any(|address| address.contains(part)) {
            return;
        }
        tour.pass(Duration::from_millis(100));
    }
    panic!("{part} was not opened");
}

/// One walk at a time: merging every match and emptying the trash concern the other's contacts too.
static ALONE: Mutex<()> = Mutex::new(());

fn walk(look: &str, language: Language, mark: &str) {
    let _alone = ALONE.lock();
    let Some(mut walk) = Walk::begin(look, language, mark) else {
        return;
    };
    walk.write_one();
    walk.change_one();
    walk.several();
    walk.twice_the_same();
    walk.files();
    walk.looks();
    walk.others();
    walk.away();
}

#[test]
#[ignore = "needs a workspace that runs"]
fn light_in_chinese() {
    walk("slack:light", Language::Chinese, "A");
}

#[test]
#[ignore = "needs a workspace that runs"]
fn dark_in_english() {
    walk("slack.emerald:dark", Language::English, "B");
}
