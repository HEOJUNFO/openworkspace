//! Every text the app asks for is there, in both languages.

#[test]
fn every_text_is_there_and_used() {
    ows_ui::texts::check(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
        &[
            include_str!("lib.rs"),
            include_str!("act.rs"),
            include_str!("body/draw.rs"),
            include_str!("compose.rs"),
            include_str!("compose/attach.rs"),
            include_str!("compose/editor/bar.rs"),
            include_str!("compose/cards.rs"),
            include_str!("compose/draw.rs"),
            include_str!("compose/editor.rs"),
            include_str!("compose/keeping.rs"),
            include_str!("compose/merge.rs"),
            include_str!("compose/cards/picker.rs"),
            include_str!("compose/sending.rs"),
            include_str!("compose/writing.rs"),
            include_str!("help.rs"),
            include_str!("help/panel.rs"),
            include_str!("list.rs"),
            include_str!("list/rows.rs"),
            include_str!("outbox.rs"),
            include_str!("reading.rs"),
            include_str!("reading/delivery.rs"),
            include_str!("reading/files.rs"),
            include_str!("reading/invite.rs"),
            include_str!("reading/letter.rs"),
            include_str!("reading/files/look.rs"),
            include_str!("reading/message.rs"),
            include_str!("search.rs"),
            include_str!("settings.rs"),
            include_str!("settings/access.rs"),
            include_str!("settings/blocked.rs"),
            include_str!("settings/imports.rs"),
            include_str!("settings/vacation.rs"),
            include_str!("side.rs"),
        ],
        &["mail."],
    );
}

/// Texts whose names are put together while the app runs: each that can be asked for is there in both languages.
#[test]
fn every_made_up_name_has_its_text() {
    let folders = ["inbox", "sent", "drafts", "all", "spam", "trash"];
    let answers = ["accepted", "tentative", "declined"];
    let moves = ["inbox", "archive", "spam", "trash"];
    let families: [(&str, &[&str]); 17] = [
        ("mail.folder", &folders),
        ("mail.web.empty", &folders),
        ("mail.web.moved", &moves),
        ("mail.web.movedMany", &moves),
        ("mail.invite", &answers),
        ("mail.invite.responded", &answers),
        (
            "mail.ai.refine",
            &["formalize", "elaborate", "shorten", "polish"],
        ),
        (
            "mail.ai.tone",
            &["professional", "friendly", "concise", "direct"],
        ),
        ("mail.blocked.action", &["spam", "trash"]),
        ("mail.compose.size", &["small", "normal", "large", "huge"]),
        (
            "mail.delivery",
            &["queued", "retrying", "delivered", "accepted", "bounced"],
        ),
        ("mail.files.role", &["viewer", "commenter", "editor"]),
        (
            "mail.import.jobState",
            &[
                "queued",
                "running",
                "paused",
                "completed",
                "completed_with_errors",
                "failed",
                "cancelled",
            ],
        ),
        ("mail.import.personal.kind", &["mbox", "eml"]),
        ("mail.provider", &["native", "gmail", "microsoft", "imap"]),
        (
            "mail.web.connect",
            &["denied", "unknown", "expired", "failed"],
        ),
        ("mail.web.empty", &["label"]),
    ];
    for texts in [
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    ] {
        let texts: std::collections::HashMap<String, String> = serde_json::from_str(texts).unwrap();
        for (family, names) in families {
            for name in names {
                let text = texts.get(&format!("{family}.{name}"));
                assert!(text.is_some_and(|text| !text.is_empty()), "{family}.{name}");
            }
        }
    }
}
