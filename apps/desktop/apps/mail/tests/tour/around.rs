//! The mailboxes, the folders, the labels, the list and the search.

use crate::{MINE, Walk};
use serde_json::json;
use std::time::Duration;

impl Walk {
    pub fn around(&mut self) {
        let tour = &mut self.tour;
        tour.shot("inbox");
        tour.hover("message Budget, draft 3");
        tour.shot("inbox-over");
        // A long way down, and back.
        tour.scroll("message Budget, draft 3", 9000.);
        tour.pass(Duration::from_millis(900));
        tour.shot("inbox-far");
        self.folder("sent");
        self.tour.shot("sent");
        self.folder("all");
        self.tour.shot("all");
        self.folder("spam");
        self.tour.shot("spam-folder");
        self.folder("trash");
        self.tour.shot("trash-folder");
        self.folder("drafts");
        self.tour.shot("drafts-empty");
        let tour = &mut self.tour;
        tour.click("mailboxes");
        tour.wait("mailbox support@openworkspace.test");
        tour.pass(Duration::from_millis(300));
        tour.shot("mailboxes");
        tour.click("mailbox support@openworkspace.test");
        tour.pass(Duration::from_millis(600));
        tour.shot("shared-mailbox");
        tour.click("mailboxes");
        tour.click("mailbox __all__");
        tour.pass(Duration::from_millis(900));
        tour.shot("all-inboxes");
        tour.click("mailboxes");
        tour.click(&format!("mailbox {MINE}"));
        tour.wait("message Budget, draft 3");
        // With the keys alone: down to the third, choose it, let go of it, open it, close it.
        tour.click("choose-all");
        tour.wait("clear");
        tour.shot("all-chosen");
        tour.click("clear");
        tour.wait_gone("clear");
    }

    /// Several messages at once: marked, archived, taken back, thrown away and brought back.
    pub fn several(&mut self) {
        let subjects: Vec<_> = (1..4).map(|n| format!("Pile {n} {}", self.mark)).collect();
        for subject in &subjects {
            let input = json!({ "mailbox": MINE, "to": [MINE], "subject": subject, "text": "One of a pile." });
            self.call("mail.message.send", input);
        }
        for subject in &subjects {
            self.tour.wait(&format!("message {subject}"));
        }
        let tour = &mut self.tour;
        for subject in &subjects {
            tour.click(&format!("tick {subject}"));
        }
        tour.wait("all read");
        tour.shot("several");
        tour.click("all read");
        tour.wait_gone("clear");
        for subject in &subjects {
            tour.click(&format!("tick {subject}"));
        }
        tour.click("all archive");
        tour.wait_gone(&format!("message {}", subjects[0]));
        tour.shot("several-archived");
        tour.click("toast-action");
        tour.wait(&format!("message {}", subjects[0]));
        self.tour.click(&format!("star {}", subjects[0]));
        self.tour.pass(Duration::from_millis(400));
        assert_eq!(self.find(&subjects[0], "inbox")[0]["starred"], true);
        let tour = &mut self.tour;
        for subject in &subjects {
            tour.click(&format!("tick {subject}"));
        }
        tour.click("all trash");
        tour.wait_gone(&format!("message {}", subjects[0]));
        self.folder("trash");
        let tour = &mut self.tour;
        for subject in &subjects {
            tour.click(&format!("tick {subject}"));
        }
        tour.shot("trash-chosen");
        tour.click("all to-inbox");
        tour.wait_gone(&format!("message {}", subjects[0]));
        self.folder("inbox");
        self.tour.wait(&format!("message {}", subjects[0]));
        self.tour.click(&format!("tick {}", subjects[2]));
        self.tour.click("all spam");
        self.tour.wait_gone(&format!("message {}", subjects[2]));
        self.tour.shot("one-spam");
        assert_eq!(self.find(&subjects[2], "spam").len(), 1);
    }

    pub fn labels(&mut self) {
        let name = format!("Label {}", self.mark);
        let tour = &mut self.tour;
        tour.click("new-label");
        tour.wait("label-name");
        tour.write(&name);
        tour.shot("new-label");
        tour.keys("enter");
        tour.wait(&format!("label {name}"));
        tour.click("tick Budget, draft 3");
        tour.click("tick The numbers for November");
        tour.click("all label");
        tour.pass(Duration::from_millis(300));
        tour.shot("label-menu");
        tour.click(&format!("put-label {name}"));
        tour.pass(Duration::from_millis(700));
        tour.shot("labeled");
        tour.click(&format!("label {name}"));
        tour.wait_gone("message Photos from the site visit");
        tour.pass(Duration::from_millis(500));
        tour.shot("label");
        tour.hover(&format!("label {name}"));
        tour.click(&format!("label-menu {name}"));
        tour.pass(Duration::from_millis(300));
        tour.shot("label-actions");
        tour.click("rename-label");
        tour.wait("label-name");
        tour.keys("secondary-a");
        tour.write(&format!("Renamed {}", self.mark));
        tour.keys("enter");
        let name = format!("Renamed {}", self.mark);
        tour.wait(&format!("label {name}"));
        tour.hover(&format!("label {name}"));
        tour.click(&format!("label-menu {name}"));
        tour.click("delete-label");
        tour.wait("confirm");
        tour.shot("delete-label");
        tour.click("confirm");
        tour.wait_gone(&format!("label {name}"));
        self.folder("inbox");
    }

    pub fn search(&mut self) {
        let tour = &mut self.tour;
        tour.click("search");
        tour.write("from:mara budget");
        tour.keys("enter");
        tour.wait_gone("message Photos from the site visit");
        tour.pass(Duration::from_millis(700));
        tour.shot("search");
        tour.click("search-options");
        tour.wait("options-search");
        tour.shot("search-options");
        tour.keys("escape");
        tour.click("search");
        tour.keys("secondary-a");
        tour.write("zebra crossing nowhere");
        tour.keys("enter");
        tour.wait("nothing");
        tour.shot("search-nothing");
        self.folder("inbox");
    }
}
