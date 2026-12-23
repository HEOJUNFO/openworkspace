//! What the assistant does with a conversation, and the panel beside the mail.

use crate::Walk;
use std::time::Duration;

impl Walk {
    pub fn assistant(&mut self) {
        self.open("Lunch on Thursday?");
        let tour = &mut self.tour;
        tour.click("summarize");
        tour.wait("summary");
        tour.pass(Duration::from_millis(300));
        tour.shot("summary");
        tour.click("close summary");
        tour.wait_gone("summary");
        tour.click("suggest-times");
        tour.wait("times");
        tour.pass(Duration::from_millis(300));
        tour.shot("times");
        tour.click("book 1");
        tour.pass(Duration::from_millis(1200));
        tour.shot("times-booked");
        tour.click("insert-times");
        tour.wait("body");
        tour.pass(Duration::from_millis(500));
        tour.shot("times-reply");
        tour.click("discard");
        tour.wait("confirm");
        tour.click("confirm");
        tour.wait_gone("composer");
        tour.click("close times");
        tour.click("suggest-replies");
        tour.wait("replies");
        tour.pass(Duration::from_millis(300));
        tour.shot("replies");
        tour.click("save-reply 1");
        tour.pass(Duration::from_millis(700));
        tour.shot("reply-saved");
        // The kept answer stands in the conversation as a draft, and is written on from there.
        tour.wait("write-on 1");
        tour.click("write-on 1");
        tour.wait("body");
        tour.pass(Duration::from_millis(500));
        tour.shot("draft-written-on");
        // What was said about the draft goes, and the buttons below it are free.
        tour.pass(Duration::from_secs(6));
        tour.click("discard");
        tour.wait("confirm");
        tour.click("confirm");
        tour.wait_gone("composer");
        tour.wait_gone("write-on 1");
        tour.click("open-reply 1");
        tour.wait("body");
        tour.pass(Duration::from_millis(500));
        tour.shot("reply-opened");
        tour.click("discard");
        tour.wait("confirm");
        tour.click("confirm");
        tour.wait_gone("composer");
        tour.click("assistant-panel");
        tour.wait("question");
        tour.pass(Duration::from_millis(700));
        tour.shot("panel");
        tour.click("question");
        tour.write("Where do we eat on Thursday?");
        tour.click("ask");
        tour.wait("answer");
        tour.pass(Duration::from_millis(300));
        tour.shot("answer");
        tour.click("ask-mailbox");
        tour.click("ask");
        tour.pass(Duration::from_millis(1200));
        tour.shot("answer-mailbox");
        tour.click("close-panel");
        tour.wait_gone("panel");
        self.back();
    }
}
