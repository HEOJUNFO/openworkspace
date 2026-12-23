//! A group that is open: its conversations, the messages that wait for a manager, its members, what it is, how its
//! mail reaches the person, and its settings.

use crate::{
    conversations::Conversations,
    list::{favor, join, leave, may_join, may_leave},
    members::Members,
    moderation::Moderation,
    settings,
    shared::*,
    spaces::Spaces,
};
use ows_api::organization::{GroupGet, GroupGetInput};

pub struct Detail {
    id: String,
    conversations: Entity<Conversations>,
    members: Entity<Members>,
    moderation: Entity<Moderation>,
    spaces: Entity<Spaces>,
    administers: bool,
}

impl Detail {
    pub fn new(id: String, window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let seen = id.clone();
        // A group that cannot be marked as seen is none the less shown.
        cx.work(
            move |api| prefer(&api, &seen, |input| input.visit = Some(true)),
            |_, _, _| {},
        );
        let board = cx.weak_entity();
        let conversations = cx.new(|cx| Conversations::new(id.clone(), board, window, cx));
        let board = cx.weak_entity();
        let members = cx.new(|cx| Members::new(id.clone(), board, window, cx));
        let board = cx.weak_entity();
        let moderation = cx.new(|cx| Moderation::new(id.clone(), board, cx));
        let board = cx.weak_entity();
        let spaces = cx.new(|cx| Spaces::new(id.clone(), board, cx));
        Self {
            id,
            conversations,
            members,
            moderation,
            spaces,
            administers: Workspace::of(cx).me.administers(),
        }
    }
}

impl Sheet for Detail {
    type Read = Group;
    const FOLLOWS: &'static [&'static str] = &["organization."];

    fn read(&self, _: &Route, _: &App) -> Reading<Group> {
        let id = self.id.clone();
        reading(move |api| api.call::<GroupGet>(&GroupGetInput { id }))
    }
    fn title(&self, read: Option<&Group>, _: &App) -> SharedString {
        read.map(|group| group.name.clone().into())
            .unwrap_or_default()
    }
    fn tabs(&self, group: &Group) -> Vec<(&'static str, &'static str)> {
        let rights = Rights::new(group, self.administers);
        let mut tabs = vec![(
            "conversations",
            if group.settings.collaborative_inbox == Some(true) {
                "groups.app.tabInbox"
            } else {
                "groups.app.tabConversations"
            },
        )];
        if rights.manages && rights.reads {
            tabs.push(("moderation", "groups.app.tabModeration"));
        }
        tabs.push(("members", "groups.members"));
        tabs.push(("about", "groups.about"));
        if is_mailed(group) {
            tabs.push(("subscription", "groups.mySettings"));
        }
        if rights.manages {
            tabs.push(("settings", "groups.app.tabSettings"));
        }
        tabs
    }
    fn actions(_: &Board<Self>, group: &Group, cx: &mut Context<Board<Self>>) -> Parts {
        let favorite = preference(group).favorite == Some(true);
        let icon = if favorite { "star-fill" } else { "star" };
        let one = group.clone();
        let mut parts = vec![
            icon_button("favorite", icon, cx.text("groups.favorite"))
                .on_click(cx.listener(move |board, _, window, cx| {
                    favor(board, one.clone(), window, cx);
                }))
                .named("favorite")
                .into_any_element(),
        ];
        if group.has_pending_join_request == Some(true) {
            parts.push(chip_in(
                cx.text("groups.app.pendingRequest"),
                Tone::Look,
                cx,
            ));
        }
        if may_leave(group, cx) {
            let one = group.clone();
            parts.push(also(
                "leave",
                "groups.app.leave",
                cx,
                move |board, window, cx| {
                    leave(board, one.clone(), window, cx);
                },
            ));
        }
        if may_join(group, cx) {
            let one = group.clone();
            let label = if group.settings.join_policy.as_deref() == Some("open") {
                "groups.app.join"
            } else {
                "groups.app.requestJoin"
            };
            parts.push(first("join", label, cx, move |board, window, cx| {
                join(board, one.clone(), window, cx);
            }));
        }
        parts
    }
    fn draw(
        board: &Board<Self>,
        group: &Group,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let sheet = &board.sheet;
        let whole = |view: AnyElement| {
            Body::Whole(
                column()
                    .size_full()
                    .child(draw_what(group, cx))
                    .child(div().flex_1().min_h_0().child(view))
                    .into_any_element(),
            )
        };
        match board.tab() {
            "members" => whole(sheet.members.clone().into_any_element()),
            "moderation" => whole(sheet.moderation.clone().into_any_element()),
            "about" => Body::Parts(vec![draw_about(group, cx)]),
            "subscription" => Body::Parts(vec![draw_subscription(group, cx)]),
            "settings" => {
                let mut parts: Parts = vec![];
                if group.department_id.is_none() {
                    parts.push(sheet.spaces.clone().into_any_element());
                }
                parts.extend(settings::draw(group, cx));
                Body::Parts(parts)
            }
            _ => whole(sheet.conversations.clone().into_any_element()),
        }
    }
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        let topic = board.at.part(1).map(str::to_owned);
        if board.at.part(0) == Some("conversations") {
            let conversations = board.sheet.conversations.clone();
            conversations.update(cx, |list, cx| list.turn_to(topic, window, cx));
        }
        if board.at.get("add").is_some() {
            let members = board.sheet.members.clone();
            members.update(cx, |members, cx| members.ask_add(window, cx));
        }
        if let Some(space) = board.at.get("space").map(str::to_owned) {
            let spaces = board.sheet.spaces.clone();
            spaces.update(cx, |spaces, _| spaces.begin_with(space));
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.conversations.update(cx, |list, cx| list.again(cx));
        self.members.update(cx, |list, cx| list.again(cx));
        self.moderation.update(cx, |list, cx| list.again(cx));
    }
}

/// What the group is, over its tabs: its address, its words, and the person's part in it.
fn draw_what(group: &Group, cx: &App) -> AnyElement {
    let rights = Rights::of(group, cx);
    let words = [&group.email, &group.description];
    let words: Vec<_> = words.into_iter().flatten().cloned().collect();
    let role = group
        .my_role
        .as_ref()
        .map(|role| chip_in(cx.text(&format!("groups.role.{role}")), Tone::Plain, cx));
    let inbox = (group.settings.collaborative_inbox == Some(true))
        .then(|| chip_in(cx.text("groups.app.collaborativeBadge"), Tone::Plain, cx));
    let fixed = rights
        .fixed
        .then(|| quiet(cx.text("groups.managedMembers"), cx).truncate());
    row()
        .flex_none()
        .min_w_0()
        .gap(px(10.))
        .px(px(16.))
        .py(px(10.))
        .child(portrait(group, 32.))
        .children((!words.is_empty()).then(|| quiet(words.join(" \u{b7} "), cx).truncate()))
        .children(role)
        .children(inbox)
        .children(fixed)
        .into_any_element()
}
fn draw_about(group: &Group, cx: &App) -> AnyElement {
    let policy = |label: &str, prefix: &str, value: &Option<String>| {
        let value = value.as_deref().unwrap_or_default();
        (cx.text(label), cx.text(&format!("{prefix}{value}")))
    };
    let settings = &group.settings;
    let count = [("count", (group.member_count as i64).into())];
    let mut rows = vec![(
        cx.text("groups.members"),
        cx.text_with("groups.app.memberCount", &count),
    )];
    if let Some(joined) = group.joined_at {
        rows.push((cx.text("groups.joinDate"), day(joined, cx)));
    }
    if let Some(email) = &group.email {
        rows.push((cx.text("groups.address"), email.clone().into()));
    }
    if let Some(words) = &group.description {
        rows.push((cx.text("groups.description"), words.clone().into()));
    }
    rows.push(policy(
        "groups.settings.joinPolicy",
        "groups.joinPolicy.",
        &settings.join_policy,
    ));
    rows.push(policy(
        "groups.settings.postPolicy",
        "groups.postPolicy.",
        &settings.post_policy,
    ));
    rows.push(policy(
        "groups.settings.archiveVisibility",
        "groups.archiveVisibility.",
        &settings.archive_visibility,
    ));
    rows.push(policy(
        "groups.settings.moderationPolicy",
        "groups.moderationPolicy.",
        &settings.moderation_policy,
    ));
    block(cx.text("groups.groupDetails"), None, vec![], cx)
        .child(facts(rows, cx))
        .into_any_element()
}
fn draw_subscription(group: &Group, cx: &mut Context<Board<Detail>>) -> AnyElement {
    let now = subscription(group);
    let options = SUBSCRIPTIONS.map(|option| {
        (
            option.to_owned(),
            cx.text(&format!("groups.subscription.{option}")),
        )
    });
    let (board, id) = (cx.weak_entity(), group.id.clone());
    let choose = choice_button(
        "subscription",
        &now,
        options.into(),
        move |to, window, cx| {
            let id = id.clone();
            let _ = board.update(cx, |board, cx| {
                board.act("groups.saved", window, cx, move |api| {
                    prefer(api, &id, |input| input.subscription = Some(to))
                });
            });
        },
    );
    block(
        cx.text("groups.delivery"),
        Some(cx.text("groups.subscriptionHint")),
        vec![],
        cx,
    )
    .child(
        row()
            .justify_between()
            .child(cx.text("groups.subscription"))
            .child(choose),
    )
    .into_any_element()
}
