//! Mail's settings, each changed and put back.

use crate::{MINE, Walk};
use serde_json::json;
use std::time::Duration;

impl Walk {
    fn setting(&mut self, name: &str) {
        self.tour.click("mail-settings");
        self.tour.pass(Duration::from_millis(250));
        self.tour.click(name);
        self.tour.pass(Duration::from_millis(900));
    }
    fn close_setting(&mut self) {
        self.tour.click("close-settings");
        self.tour.wait_gone("close-settings");
    }

    pub fn settings(&mut self) {
        self.tour.click("mail-settings");
        self.tour.wait("settings-undo");
        self.tour.pass(Duration::from_millis(250));
        self.tour.shot("settings");
        self.tour.click("settings-undo");
        self.tour.wait("undo-time");
        self.tour.shot("undo-time");
        self.choose(
            "undo-time",
            if self.chinese {
                "20 \u{79d2}"
            } else {
                "20 seconds"
            },
        );
        self.tour.click("confirm");
        self.tour.wait_gone("confirm");
        let known = self.call("mail.undo.preference.get", json!({}));
        assert_eq!(known["personalSeconds"], 20, "{known}");

        self.setting("settings-signature");
        self.tour.click("signature");
        self.tour.keys("secondary-a");
        self.tour.write(&format!("Ada, {}", self.mark));
        self.tour.shot("signature");
        self.tour.click("confirm");
        self.tour.wait_gone("confirm");
        let known = self.call("mail.signature.get", json!({ "mailbox": MINE }));
        assert_eq!(known["text"], format!("Ada, {}", self.mark));
        self.tour.click("compose");
        self.tour.wait("body");
        self.tour.pass(Duration::from_millis(500));
        self.tour.shot("signed");
        self.tour.click("save-close");
        self.tour.wait_gone("composer");
        let input = json!({ "mailbox": MINE, "expectedState": known["state"], "text": "" });
        self.call("mail.signature.update", input);

        self.vacation();
        self.blocked();

        self.setting("settings-access");
        self.tour.shot("access");
        self.tour.click("password-name");
        self.tour.write(&format!("Laptop {}", self.mark));
        self.tour.click("create-password");
        self.tour.wait("new-password");
        self.tour.click("copy-password");
        self.tour.pass(Duration::from_millis(200));
        assert!(self.tour.sees(&format!("revoke Laptop {}", self.mark)));
        self.tour.click(&format!("revoke Laptop {}", self.mark));
        self.tour.wait_gone(&format!("revoke Laptop {}", self.mark));
        self.close_setting();
        self.setting("settings-aliases");
        self.tour.wait("aliases");
        self.tour.shot("aliases");
        self.close_setting();

        self.imports();
    }

    fn vacation(&mut self) {
        self.setting("settings-vacation");
        self.tour.shot("vacation-off");
        self.tour.click("vacation-on");
        self.tour.pass(Duration::from_millis(200));
        self.tour.click("vacation-subject");
        self.tour.keys("secondary-a");
        self.tour.write("Away until Monday");
        self.tour.click("vacation-text");
        self.tour.keys("secondary-a");
        self.tour.write("I answer when I am back.");
        self.tour.click("vacation-last");
        self.tour.pass(Duration::from_millis(400));
        self.tour.shot("vacation-calendar");
        self.tour.keys("escape");
        self.tour.pass(Duration::from_millis(300));
        self.tour.shot("vacation");
        self.tour.click("confirm");
        self.tour.wait_gone("confirm");
        let known = self.call("mail.vacation.get", json!({ "mailbox": MINE }));
        assert_eq!(known["enabled"], true, "{known}");
        assert_eq!(known["text"], "I answer when I am back.");
        self.setting("settings-vacation");
        self.tour.click("vacation-off");
        self.tour.click("confirm");
        self.tour.wait_gone("confirm");
        let known = self.call("mail.vacation.get", json!({ "mailbox": MINE }));
        assert_eq!(known["enabled"], false, "{known}");
    }

    fn blocked(&mut self) {
        let sender = format!("loud{}@noise.example", self.mark);
        self.setting("settings-blocked");
        self.tour.click("blocked-entry");
        self.tour.write(&sender);
        self.tour.click("block-sender");
        self.tour
            .wait(&format!("unblock {}", sender.to_lowercase()));
        self.tour.shot("blocked");
        self.tour
            .click(&format!("unblock {}", sender.to_lowercase()));
        self.tour
            .wait_gone(&format!("unblock {}", sender.to_lowercase()));
        self.close_setting();
    }

    fn imports(&mut self) {
        let subject = format!("Old mail {}", self.mark);
        let old = self.folder.join("old.eml");
        let written = format!(
            "From: Mara Quill <mara@northwind.example>\r\nTo: {MINE}\r\nSubject: {subject}\r\nDate: Wed, 02 Dec 2026 \
             09:00:00 +0000\r\nMessage-ID: <{}@old.example>\r\n\r\nFrom long ago.\r\n",
            self.mark
        );
        std::fs::write(&old, written).unwrap();
        self.setting("settings-import");
        self.tour.shot("import");
        self.tour.answer([old]);
        self.tour.click("import-file");
        self.tour.pass(Duration::from_millis(400));
        self.tour.shot("import-file");
        self.tour.click("import-start");
        self.tour.wait("import-said");
        self.tour.shot("import-done");
        self.close_setting();
        assert_eq!(self.find(&subject, "all").len(), 1);
    }
}
