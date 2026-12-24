//! A conversation, its files, and the bodies of all kinds.

use crate::Walk;
use std::time::Duration;

impl Walk {
    /// Opens a message, takes its picture and goes back.
    fn look(&mut self, subject: &str, name: &str) {
        self.open(subject);
        self.tour.pass(Duration::from_millis(600));
        self.tour.shot(name);
        self.back();
    }

    pub fn read(&mut self) {
        self.open("Re: Rollout in January");
        self.tour.shot("conversation");
        self.tour.click("fold");
        self.tour.pass(Duration::from_millis(400));
        self.tour.shot("conversation-unfolded");
        self.tour.scroll("details 4", 5000.);
        self.tour.pass(Duration::from_millis(300));
        self.tour.shot("conversation-plan");
        self.back();
        self.look(
            "\u{5173}\u{4e8e}\u{4e00}\u{6708}\u{57f9}\u{8bad}\u{7684}\u{5b89}\u{6392}",
            "colors",
        );
        self.look("The numbers for November", "table");
        self.look("Photos from the site visit", "pictures");
        self.look("This week at Northwind: five stories", "complex");
        self.layout();
        self.invitation();
        self.remote();
        self.look("A page inside a mail", "hostile");
        self.attached();
        self.files();
    }

    /// The list, a conversation, the assistant beside it and what is being written, in a small window.
    pub fn small(&mut self) {
        self.tour.shot("inbox");
        self.look("Rollout in January", "conversation");
        self.open("Lunch on Thursday?");
        self.tour.shot("message");
        self.tour.click("assistant-panel");
        self.tour.wait("question");
        self.tour.pass(Duration::from_millis(500));
        self.tour.shot("panel");
        self.tour.click("close-panel");
        self.tour.wait("reply");
        self.tour.click("reply");
        self.tour.wait("body");
        self.tour.pass(Duration::from_millis(500));
        self.tour.shot("reply");
        self.tour.click("save-close");
        self.tour.wait_gone("composer");
        self.back();
    }

    /// A conversation with the assistant beside it, in a window that just holds both.
    pub fn narrow(&mut self) {
        self.tour.click("assistant-panel");
        self.tour.wait("question");
        self.look("Lunch on Thursday?", "message");
        self.look("Rollout in January", "conversation");
        self.tour.shot("inbox");
    }

    fn invitation(&mut self) {
        self.open("Invitation: Rollout review");
        self.tour.shot("invitation");
        self.tour.click("invite accepted");
        self.tour.wait("invite-said");
        self.tour.shot("invitation-answered");
        self.back();
    }

    /// The layout opens over the conversation. What a web view draws in it is for `pages`: this window has none.
    fn layout(&mut self) {
        self.open("This week at Northwind: five stories");
        self.tour.click("show-layout");
        self.tour.wait("layout");
        self.tour.keys("escape");
        self.tour.wait_gone("layout");
        self.back();
    }
    fn remote(&mut self) {
        self.open("Your parcel is on its way");
        self.tour.shot("remote");
        let starred =
            |walk: &mut Self| walk.find("Your parcel is on its way", "all")[0]["starred"] == true;
        let before = starred(self);
        self.tour.click("show-images");
        self.tour.wait_gone("show-images");
        self.tour.pass(Duration::from_millis(300));
        self.tour.shot("remote-shown");
        let tour = &mut self.tour;
        tour.click("details 0");
        tour.wait("details");
        tour.shot("details");
        tour.click("details 0");
        tour.click("open star 0");
        tour.click("message-menu 0");
        tour.pass(Duration::from_millis(300));
        tour.shot("message-menu");
        tour.click("show-original");
        tour.wait("original");
        tour.pass(Duration::from_millis(400));
        tour.shot("original");
        let original = self.folder.join("original.eml");
        self.tour.answer([original.clone()]);
        self.tour.click("download-original");
        self.saved(&original);
        assert!(
            std::fs::read_to_string(&original)
                .unwrap()
                .contains("Subject: Your parcel")
        );
        self.tour.keys("escape");
        self.tour.wait_gone("original");
        let tour = &mut self.tour;
        tour.click("message-menu 0");
        tour.click("block");
        tour.wait("confirm");
        tour.shot("block");
        tour.keys("escape");
        tour.wait_gone("confirm");
        tour.click("open unread");
        tour.wait_gone("back");
        assert_eq!(
            self.find("Your parcel is on its way", "all")[0]["unread"],
            true
        );
        assert_ne!(starred(self), before);
    }

    fn attached(&mut self) {
        self.open("Fwd: The attached message");
        self.tour.shot("attached");
        self.tour.click("file The attached message.eml");
        self.tour.wait("look");
        self.tour.pass(Duration::from_millis(500));
        self.tour.shot("attached-message");
        self.tour.keys("escape");
        self.tour.wait_gone("look");
        self.back();
    }

    fn files(&mut self) {
        self.open("Budget, draft 3");
        self.tour.shot("files");
        let tour = &mut self.tour;
        tour.click("file notes.txt");
        tour.wait("look");
        tour.pass(Duration::from_millis(500));
        tour.shot("file-text");
        tour.keys("escape");
        tour.wait_gone("look");
        tour.click("file Budget draft 3.pdf");
        tour.wait("file-view");
        tour.shot("file-pdf");
        tour.click("file-view");
        tour.pass(Duration::from_millis(700));
        assert!(tour.opened().iter().any(|opened| opened.ends_with(".pdf")));
        tour.keys("escape");
        tour.wait_gone("look");
        let path = self.folder.join("notes.txt");
        let tour = &mut self.tour;
        tour.answer([path.clone()]);
        tour.click("file-menu notes.txt");
        tour.pass(Duration::from_millis(300));
        tour.shot("file-menu");
        tour.click("file-save");
        self.saved(&path);
        self.tour.shot("file-saved");
        self.tour.click("file-menu notes.txt");
        self.tour.click("file-drive");
        self.tour.pass(Duration::from_millis(1200));
        self.tour.shot("file-in-drive");
        self.back();
        self.open("Photos from the site visit");
        self.tour.scroll("details 0", 900.);
        self.tour.click("file site-photo.png");
        self.tour.wait("look");
        self.tour.pass(Duration::from_millis(500));
        self.tour.shot("file-picture");
        self.tour.keys("escape");
        self.tour.wait_gone("look");
        self.back();
    }

    /// Waits until a file is there and whole.
    pub fn saved(&mut self, path: &std::path::Path) {
        let there = path.to_owned();
        self.tour.until("a file that is saved", move |_| {
            there
                .metadata()
                .is_ok_and(|about| about.len() > 0)
                .then_some(())
        });
    }
}
