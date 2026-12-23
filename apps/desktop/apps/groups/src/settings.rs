//! The settings of a group: what it is called and looks like, who may do what in it, and its mail.

use crate::shared::*;
use ows_api::organization::{
    GroupSettingsUpdate, GroupSettingsUpdateInput, group_create::Settings,
    group_get::Settings as Now,
};
use ows_ui::{CallError, picture::square};
use std::path::Path;

const JOINING: [&str; 3] = ["open", "ask", "invited_only"];
const READING: [&str; 4] = ["owners_only", "managers", "members", "organization"];
const POSTING: [&str; 5] = ["owners", "managers", "members", "organization", "anyone"];
const MODERATION: [&str; 3] = ["none", "new_members", "all_messages"];
/// How wide and high a group's picture is kept.
const SIDE: u32 = 96;

/// A picture from a file as the workspace keeps it. `wrong` is what is said of a file that is none.
pub fn avatar(path: &Path, wrong: &SharedString) -> Answer<String> {
    square(path, SIDE).ok_or_else(|| CallError::Unreadable(wrong.to_string()))
}

/// The fields of who may do what. Someone who does not own an organization's fixed group cannot open it to all.
pub fn policies(form: &mut Making, now: &Now, automatic: bool) {
    let app = form.app();
    let joining = choices("groups.joinPolicy.", JOINING, app);
    let reading = choices("groups.archiveVisibility.", READING, app);
    let posting = choices("groups.postPolicy.", POSTING, app);
    let moderation = choices("groups.moderationPolicy.", MODERATION, app);
    let of = |value: &Option<String>, otherwise: &str| {
        value.clone().unwrap_or_else(|| otherwise.to_owned())
    };
    if !automatic {
        let join = of(&now.join_policy, "invited_only");
        form.one("join", "groups.settings.joinPolicy", &join, joining);
    }
    form.one(
        "read",
        "groups.settings.archiveVisibility",
        &of(&now.archive_visibility, "members"),
        reading,
    )
    .one(
        "post",
        "groups.settings.postPolicy",
        &of(&now.post_policy, "members"),
        posting,
    )
    .one(
        "moderation",
        "groups.settings.moderationPolicy",
        &of(&now.moderation_policy, "none"),
        moderation,
    )
    .yes(
        "discoverable",
        "groups.settings.discoverable",
        now.discoverable == Some(true),
    )
    .yes(
        "inbox",
        "groups.settings.collaborativeInbox",
        now.collaborative_inbox == Some(true),
    )
    .help("groups.inboxHint");
}
pub fn given_policies(given: &Given) -> Settings {
    Settings {
        join_policy: given.some("join"),
        post_policy: given.some("post"),
        archive_visibility: given.some("read"),
        moderation_policy: given.some("moderation"),
        discoverable: Some(given.yes("discoverable")),
        collaborative_inbox: Some(given.yes("inbox")),
        distribution_enabled: None,
    }
}

/// The cards of the page of settings, each with what changes it.
pub fn draw(group: &Group, cx: &mut Context<Board<Detail>>) -> Parts {
    let settings = &group.settings;
    let yes = |on: Option<bool>, cx: &App| {
        cx.text(if on == Some(true) {
            "groups.on"
        } else {
            "groups.off"
        })
    };
    let named = |prefix: &str, value: &Option<String>, cx: &App| {
        cx.text(&format!("{prefix}{}", value.as_deref().unwrap_or_default()))
    };
    let none = || SharedString::from("\u{2014}");
    let text = |value: &Option<String>| value.clone().map_or_else(none, SharedString::from);

    let one = group.clone();
    let details = also(
        "edit-details",
        "groups.change",
        cx,
        move |board, window, cx| {
            change_details(board, &one, window, cx);
        },
    );
    let details = block(cx.text("groups.groupDetails"), None, vec![details], cx)
        .child(row().gap(px(14.)).child(portrait(group, 56.)).child(two(
            group.name.clone(),
            text(&group.description),
            cx,
        )))
        .children(group.department_id.is_some().then(|| {
            note(
                "domain",
                cx.text("groups.departmentManaged"),
                Tone::Plain,
                cx,
            )
        }))
        .into_any_element();

    let one = group.clone();
    let access = also(
        "edit-policies",
        "groups.change",
        cx,
        move |board, window, cx| {
            change_policies(board, &one, window, cx);
        },
    );
    let join = Some(if group.automatic == Some(true) {
        "invited_only".to_owned()
    } else {
        settings.join_policy.clone().unwrap_or_default()
    });
    let rows = vec![
        (
            cx.text("groups.settings.joinPolicy"),
            named("groups.joinPolicy.", &join, cx),
        ),
        (
            cx.text("groups.settings.archiveVisibility"),
            named(
                "groups.archiveVisibility.",
                &settings.archive_visibility,
                cx,
            ),
        ),
        (
            cx.text("groups.settings.postPolicy"),
            named("groups.postPolicy.", &settings.post_policy, cx),
        ),
        (
            cx.text("groups.settings.moderationPolicy"),
            named("groups.moderationPolicy.", &settings.moderation_policy, cx),
        ),
        (
            cx.text("groups.settings.discoverable"),
            yes(settings.discoverable, cx),
        ),
        (
            cx.text("groups.settings.collaborativeInbox"),
            yes(settings.collaborative_inbox, cx),
        ),
    ];
    let access = block(cx.text("groups.joinSettings"), None, vec![access], cx)
        .child(facts(rows, cx))
        .into_any_element();

    let one = group.clone();
    let mail = also(
        "edit-mail",
        "groups.change",
        cx,
        move |board, window, cx| {
            change_mail(board, &one, window, cx);
        },
    );
    let lead = group.email.is_none().then(|| cx.text("groups.noMail"));
    let rows = vec![
        (cx.text("groups.address"), text(&group.email)),
        (
            cx.text("groups.settings.distributionEnabled"),
            yes(
                settings
                    .distribution_enabled
                    .filter(|_| group.email.is_some()),
                cx,
            ),
        ),
    ];
    let mail = block(cx.text("groups.delivery"), lead, vec![mail], cx)
        .child(facts(rows, cx))
        .into_any_element();
    vec![details, access, mail]
}

fn save(
    board: &mut Board<Detail>,
    title: &str,
    form: Entity<Form>,
    window: &mut Window,
    cx: &mut Context<Board<Detail>>,
    make: impl Fn(&Given) -> Answer<GroupSettingsUpdateInput> + Send + Sync + 'static,
) {
    let ask = asking(title, "groups.save", cx);
    board.ask(ask, form, "groups.saved", window, cx, move |api, given| {
        api.call::<GroupSettingsUpdate>(&make(given)?)
    });
}
fn change_details(
    board: &mut Board<Detail>,
    group: &Group,
    window: &mut Window,
    cx: &mut Context<Board<Detail>>,
) {
    // What a department's group is called comes from the department.
    let own = group.department_id.is_none();
    let form = Form::new(window, cx, |form| {
        if own {
            form.line("name", "groups.name", &group.name)
                .needed()
                .lines(
                    "description",
                    "groups.description",
                    group.description.as_deref().unwrap_or_default(),
                );
        }
        form.file("avatar", "groups.avatar")
            .help("groups.avatarHint");
        if group.picture.is_some() {
            form.yes("reset", "groups.resetAvatar", false);
        }
    });
    let id = group.id.clone();
    let wrong = cx.text("groups.avatarError");
    save(
        board,
        "groups.groupDetails",
        form,
        window,
        cx,
        move |given| {
            let chosen = given.file("avatar");
            let chosen = chosen.map(|path| avatar(&path, &wrong)).transpose()?;
            let reset = given.yes("reset").then_some(None);
            Ok(GroupSettingsUpdateInput {
                id: id.clone(),
                name: given.some("name"),
                description: own.then(|| given.some("description")),
                avatar_png: chosen.map(Some).or(reset),
                ..Default::default()
            })
        },
    );
}
fn change_policies(
    board: &mut Board<Detail>,
    group: &Group,
    window: &mut Window,
    cx: &mut Context<Board<Detail>>,
) {
    let automatic = group.automatic == Some(true);
    let form = Form::new(window, cx, |form| {
        policies(form, &group.settings, automatic)
    });
    let id = group.id.clone();
    save(
        board,
        "groups.joinSettings",
        form,
        window,
        cx,
        move |given| {
            Ok(GroupSettingsUpdateInput {
                id: id.clone(),
                settings: Some(given_policies(given)),
                ..Default::default()
            })
        },
    );
}
fn change_mail(
    board: &mut Board<Detail>,
    group: &Group,
    window: &mut Window,
    cx: &mut Context<Board<Detail>>,
) {
    let own = group.department_id.is_none();
    let form = Form::new(window, cx, |form| {
        if own {
            let hint = form.app().text("groups.app.emailPlaceholder");
            form.line(
                "email",
                "groups.address",
                group.email.as_deref().unwrap_or_default(),
            )
            .hint(hint)
            .help("groups.noMail");
        }
        form.yes(
            "delivers",
            "groups.settings.distributionEnabled",
            group.settings.distribution_enabled == Some(true),
        );
    });
    let id = group.id.clone();
    save(board, "groups.delivery", form, window, cx, move |given| {
        Ok(GroupSettingsUpdateInput {
            id: id.clone(),
            email: own.then(|| given.some("email")),
            settings: Some(Settings {
                distribution_enabled: Some(given.yes("delivers")),
                ..Default::default()
            }),
            ..Default::default()
        })
    });
}
