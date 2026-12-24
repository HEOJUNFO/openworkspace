//! Apps, Chat: its policies, the conversations with their members and never their messages, what may leave the
//! workspace, the organization's emoji, and whether the message server runs.

use super::forwarding::{self, Rules};
use crate::common::*;
use base64::Engine as _;
use ows_api::chat::{
    AdminConversationDelete, AdminConversationDeleteInput, AdminConversationList,
    AdminConversationListInput, AdminEmojiReview, AdminEmojiReviewInput, AdminManagerAdd,
    AdminManagerAddInput, AdminMemberRemove, AdminMemberRemoveInput, AdminOverviewGet,
    AdminOverviewGetInput, AdminOverviewGetOutput as Overview, EmojiList, EmojiListInput,
    EmojiUpload, EmojiUploadInput, RetentionSweep, RetentionSweepInput,
    admin_conversation_list::{Conversation, Member},
    emoji_list::Item as Emoji,
};
use ows_ui::{files, parts::toast, picture::picture, route::encode};
use std::path::PathBuf;

/// What the policies are made of, in the page's order. Who may write to whom from outside is theirs, too.
const POLICIES: &[&str] = &[
    "chat.readReceipts",
    "chat.historyDefault",
    "chat.historyDefaultLocked",
    "chat.historyToggleAllowedBy",
    "chat.historyOffExpiryHours",
    "chat.messageExpiryDays",
    "chat.autoAcceptInvitations",
    "chat.externalMessaging",
    "chat.externalSpaces",
    "chat.fileSharing",
    "chat.externalFileSharing",
    "chat.messageTakeBack",
    "chat.recall",
    "chat.messageEdit",
    "chat.messageDelete",
    "chat.ephemeral.",
    "chat.linkCards.",
    "chat.linkPreviews.",
    "chat.retention.",
    "chat.history.",
];
/// Apps, guests and agents: what connects from outside.
const CONNECTIONS: &[&str] = &[
    "chat.thirdPartyApps",
    "chat.guests.",
    "chat.agents.",
    "chat.forward.outsideScope",
    "chat.forward.roomsWithGuests",
    "chat.forward.maxCopyBytes",
];
const EMOJI: &[&str] = &["chat.emojiUploads", "chat.emojiReview"];
const SERVICE: &[&str] = &[
    "chat.provider",
    "chat.matrix.",
    "chat.messages.",
    "chat.voiceMessages",
    "chat.screen",
    "chat.video",
    "chat.notification",
    "chat.quickReactions",
];
/// How many conversations are read at once.
const PAGE: i64 = 50;
/// The largest picture that can be an emoji.
const MOST: u64 = 256 * 1024;

pub struct Chat {
    spaces: Entity<Records<Conversation>>,
    emoji: Entity<Records<Emoji>>,
    rules: Entity<Records<Rules>>,
    policies: Entity<Settings>,
    connections: Entity<Settings>,
    of_emoji: Entity<Settings>,
    service: Entity<Settings>,
}

fn kind_name(kind: &str, cx: &App) -> SharedString {
    cx.text(match kind {
        "space" => "admin.chat.adminSpace",
        "group" => "admin.chat.adminGroup",
        "self" => "admin.chat.adminSelf",
        _ => "admin.chat.adminDirect",
    })
}
fn room_name(room: &Conversation, cx: &App) -> SharedString {
    if room.name.is_empty() {
        kind_name(&room.kind, cx)
    } else {
        room.name.clone().into()
    }
}

impl Made for Chat {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            spaces: spaces(window, cx),
            emoji: emoji(window, cx),
            rules: forwarding::rules(window, cx),
            policies: Settings::named(POLICIES, window, cx),
            connections: Settings::named(CONNECTIONS, window, cx),
            of_emoji: Settings::named(EMOJI, window, cx),
            service: Settings::named(SERVICE, window, cx),
        }
    }
}
fn spaces(window: &mut Window, cx: &mut Context<Board<Chat>>) -> Entity<Records<Conversation>> {
    let opened = on(
        cx,
        |board: &mut Board<Chat>, room: Conversation, window, cx| {
            let list = board.sheet.spaces.clone();
            list.update(cx, |list, cx| list.mark(Some(room.id.clone()), cx));
            board.beside::<Room>(room.id.clone(), window, cx, |_, _| Room { id: room.id });
        },
    );
    let kinds = vec![
        (String::new(), cx.text("admin.chatRooms.all")),
        ("space".into(), kind_name("space", cx)),
        ("group".into(), kind_name("group", cx)),
        ("direct".into(), kind_name("direct", cx)),
    ];
    cx.new(|cx| {
        Records::<Conversation>::new(
            |room| room.id.clone(),
            |api, query| {
                let rooms = api.call::<AdminConversationList>(&AdminConversationListInput {
                    summary: Some(true),
                    after: query.after.clone(),
                    limit: Some(PAGE),
                    ..Default::default()
                })?;
                let more = rooms.len() as i64 == PAGE;
                let next = rooms.last().filter(|_| more).map(|room| room.id.clone());
                Ok(Batch { rows: rooms, next })
            },
            window,
            cx,
        )
        .column("admin.chat.adminName", room_name)
        .column("admin.chat.adminKind", |room, cx| {
            let kind = kind_name(&room.kind, cx);
            if room.allows_guests == Some(true) {
                format!("{kind} \u{b7} {}", cx.text("admin.chat.external")).into()
            } else {
                kind
            }
        })
        .wide(220.)
        .column("admin.chat.adminActivity", |room, cx| {
            when(room.last_activity_at.map(|at| at as f64), cx)
        })
        .by(|room| room.last_activity_at.unwrap_or_default() as f64)
        .wide(170.)
        .searched("admin.chatRooms.search", window, cx)
        .filtered("kind", kinds)
        .fits(|room, query, _| query.get("kind").is_none_or(|kind| room.kind == kind))
        .opens(move |room, window, cx| opened(room.clone(), window, cx))
        .saves("conversations.csv")
        .says("forum", "admin.chat.adminNone", None)
    })
}
fn emoji(window: &mut Window, cx: &mut Context<Board<Chat>>) -> Entity<Records<Emoji>> {
    let approve = on_one(cx, |board: &mut Board<Chat>, one: Emoji, window, cx| {
        review(board, one, "approve", window, cx);
    });
    let reject = on_one(cx, |board: &mut Board<Chat>, one: Emoji, window, cx| {
        review(board, one, "reject", window, cx);
    });
    let remove = on_one(cx, |board: &mut Board<Chat>, one: Emoji, window, cx| {
        let words = (
            cx.text("admin.chatEmoji.removeTitle"),
            with("admin.chat.emoji.removeConfirm", "name", &one.name, cx),
            cx.text("admin.chat.remove"),
        );
        let input = AdminEmojiReviewInput {
            id: one.id,
            action: "remove".into(),
        };
        let said = "admin.chatEmoji.removed";
        board.sure(words, true, said, window, cx, move |api| {
            api.call::<AdminEmojiReview>(&input)
        });
    });
    let waiting = |one: &Emoji, _: &App| one.status == "pending";
    cx.new(|cx| {
        Records::<Emoji>::new(
            |one| one.id.clone(),
            |api, _| Ok(api.call::<EmojiList>(&EmojiListInput {})?.items.into()),
            window,
            cx,
        )
        .column("admin.chat.emoji.name", |one, _| one.name.clone().into())
        .drawn(|one, _| {
            let (id, name) = (one.id.clone(), one.name.clone());
            row()
                .gap(px(12.))
                .child(Face {
                    id,
                    name: name.clone(),
                })
                .child(format!(":org_{name}:"))
                .into_any_element()
        })
        .column("admin.operations.state", |one, cx| {
            cx.text(if one.status == "pending" {
                "admin.chat.emoji.pending"
            } else {
                "admin.chatEmoji.published"
            })
        })
        .wide(180.)
        .searched("admin.chatEmoji.search", window, cx)
        .act("approve", "check", "admin.chat.emoji.approve", approve)
        .may(waiting)
        .act("reject", "close", "admin.chat.emoji.reject", reject)
        .may(waiting)
        .act("remove", "delete", "admin.chat.remove", remove)
        .may(|one, _| one.status == "approved")
        .says("add_reaction", "admin.chatEmoji.none", None)
        .follows(&["chat.emoji"], cx)
    })
}
/// The picture of an emoji, which is read when it is seen.
#[derive(IntoElement)]
struct Face {
    id: String,
    name: String,
}
impl gpui::RenderOnce for Face {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (name, id) = (encode(&self.name), encode(&self.id));
        let path = format!("/workspace-api/chat/emoji/{name}?preview={id}");
        div()
            .size(px(24.))
            .flex_none()
            .children(picture(&path, window, cx).map(|face| face.size(px(24.))))
    }
}
fn review(
    board: &mut Board<Chat>,
    one: Emoji,
    action: &str,
    window: &mut Window,
    cx: &mut Context<Board<Chat>>,
) {
    let input = AdminEmojiReviewInput {
        id: one.id,
        action: action.to_owned(),
    };
    board.act("ui.saved", window, cx, move |api| {
        api.call::<AdminEmojiReview>(&input)
    });
}
fn choose_emoji(window: &mut Window, cx: &mut Context<Board<Chat>>) {
    files::choose(
        false,
        window,
        cx,
        |board, paths: Vec<PathBuf>, window, cx| {
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let fits = std::fs::metadata(&path).is_ok_and(|file| file.len() <= MOST);
            let Some(content) = std::fs::read(&path).ok().filter(|_| fits) else {
                return toast(cx.text("admin.chat.emoji.hint"), window, cx);
            };
            let name = path.file_stem().unwrap_or_default().to_string_lossy();
            // What the server takes: small letters, digits, and lines between them.
            let name = name.to_lowercase();
            let name = name.split(|letter: char| !letter.is_ascii_alphanumeric());
            let name: Vec<_> = name.filter(|part| !part.is_empty()).collect();
            let name: String = name.join("_").chars().take(32).collect();
            let form = Form::new(window, cx, |form| {
                form.line("name", "admin.chat.emoji.name", &name)
                    .needed()
                    .help("admin.chat.emoji.hint");
            });
            let ask = asking("admin.chat.emoji.upload", "admin.chat.emoji.upload", cx);
            let content = base64::engine::general_purpose::STANDARD.encode(content);
            let said = "admin.chatEmoji.uploaded";
            board.ask(ask, form, said, window, cx, move |api, given| {
                api.call::<EmojiUpload>(&EmojiUploadInput {
                    name: given.text("name"),
                    content: content.clone(),
                })
            });
        },
    );
}

/// Removes what expired by the policies, or says what it would remove.
fn sweep(board: &mut Board<Chat>, window: &mut Window, cx: &mut Context<Board<Chat>>) {
    let look = |api: &Api| {
        api.call::<RetentionSweep>(&RetentionSweepInput {
            dry_run: Some(true),
        })
    };
    board.act_then(window, cx, look, |board, found, window, cx| {
        let given = [
            ("checked", found.checked.into()),
            ("removed", found.removed.into()),
            ("held", found.preserved_by_hold.into()),
            ("ruled", found.preserved_by_rule.into()),
        ];
        let said = cx.text_with("admin.chatSweep.found", &given);
        if found.removed == 0 {
            return toast(said, window, cx);
        }
        let words = (
            cx.text("admin.chatSweep.title"),
            said,
            cx.text("admin.chatSweep.remove"),
        );
        let done = "admin.chatSweep.done";
        board.sure(words, true, done, window, cx, |api| {
            api.call::<RetentionSweep>(&RetentionSweepInput {
                dry_run: Some(false),
            })
        });
    });
}

impl Sheet for Chat {
    type Read = Overview;
    const FOLLOWS: &'static [&'static str] = &["chat.policy", admin!("setting.")];

    fn read(&self, _: &Route, _: &App) -> Reading<Overview> {
        reading(|api| api.call::<AdminOverviewGet>(&AdminOverviewGetInput {}))
    }
    fn title(&self, _: Option<&Overview>, cx: &App) -> SharedString {
        cx.text("admin.page.chat.settings")
    }
    fn tabs(&self, _: &Overview) -> Vec<(&'static str, &'static str)> {
        vec![
            ("policy", "admin.chat.admin.tabs.policy"),
            ("spaces", "admin.chat.admin.tabs.spaces"),
            ("connections", "admin.chat.admin.tabs.connections"),
            ("emoji", "admin.chat.admin.tabs.emoji"),
            ("service", "admin.chat.admin.tabs.service"),
        ]
    }
    fn actions(board: &Board<Self>, _: &Overview, cx: &mut Context<Board<Self>>) -> Parts {
        match board.tab() {
            "policy" => vec![also("sweep", "admin.chatSweep.look", cx, sweep)],
            "emoji" => {
                let label = "admin.chat.emoji.upload";
                vec![first("upload-emoji", label, cx, |_, window, cx| {
                    choose_emoji(window, cx);
                })]
            }
            "connections" => {
                let label = "admin.chat.admin.platforms";
                vec![also("platforms", label, cx, |_, window, cx| {
                    go("identity.platforms", window, cx);
                })]
            }
            _ => vec![],
        }
    }
    fn draw(
        board: &Board<Self>,
        read: &Overview,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let sheet = &board.sheet;
        match board.tab() {
            "spaces" => {
                let above = vec![lead("admin.chatRooms.lead", cx)];
                filling(above, sheet.spaces.clone())
            }
            "emoji" => filling(
                vec![sheet.of_emoji.clone().into_any_element()],
                sheet.emoji.clone(),
            ),
            "connections" => {
                let mut parts = forwarding::draw(board, cx);
                let rules = div().h(px(320.)).child(sheet.rules.clone());
                parts.push(
                    block(cx.text("admin.chat.rules.title"), None, vec![], cx)
                        .child(rules)
                        .into_any_element(),
                );
                parts.push(sheet.connections.clone().into_any_element());
                Body::Parts(parts)
            }
            "service" => Body::Parts(vec![
                draw_service(read, cx),
                sheet.service.clone().into_any_element(),
            ]),
            _ => Body::Parts(vec![
                lead("admin.chat.policy.lead", cx),
                sheet.policies.clone().into_any_element(),
            ]),
        }
    }
    fn went(board: &mut Board<Self>, _: &mut Window, cx: &mut Context<Board<Self>>) {
        if board.is_beside().is_none() {
            let list = board.sheet.spaces.clone();
            list.update(cx, |list, cx| list.mark(None, cx));
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.spaces.update(cx, |list, cx| list.again(cx));
        self.emoji.update(cx, |list, cx| list.again(cx));
        self.rules.update(cx, |list, cx| list.again(cx));
    }
}
fn draw_service(read: &Overview, cx: &App) -> AnyElement {
    let server = &read.provider;
    let state = cx.text(if server.configured != Some(true) {
        "admin.chat.adminNotConfigured"
    } else if server.ready == Some(true) {
        "admin.chat.adminRunning"
    } else {
        "admin.chat.adminNotAnswering"
    });
    let state = match &server.reason {
        Some(reason) => format!("{state} ({reason})").into(),
        None => state,
    };
    let version = [&server.server, &server.version]
        .into_iter()
        .flatten()
        .cloned();
    let version = version.collect::<Vec<_>>().join(" ");
    let version = if version.is_empty() {
        cx.text("admin.chat.adminUnknown")
    } else {
        version.into()
    };
    let given = [
        ("conversations", read.conversations.into()),
        ("messages", read.messages.into()),
    ];
    let backup = read.last_backup.map(|at| when(Some(at as f64), cx));
    let rows = vec![
        (cx.text("admin.chat.adminServer"), state),
        (cx.text("admin.chat.adminVersion"), version),
        (
            cx.text("admin.chat.adminHolds"),
            cx.text_with("admin.chat.adminCounts", &given),
        ),
        (
            cx.text("admin.chat.adminBackup"),
            backup.unwrap_or_else(|| cx.text("admin.chat.adminNoBackup")),
        ),
    ];
    block(cx.text("admin.chat.admin.tabs.service"), None, vec![], cx)
        .child(facts(rows, cx))
        .into_any_element()
}

/// One conversation beside the list: who is in it, and never what they wrote.
struct Room {
    id: String,
}
impl Sheet for Room {
    type Read = Conversation;
    const FOLLOWS: &'static [&'static str] = &["chat.member", "chat.conversation"];

    fn read(&self, _: &Route, _: &App) -> Reading<Conversation> {
        let id = self.id.clone();
        reading(move |api| {
            // The members come in pages: all of them are read, since they are few beside the messages.
            let mut room: Option<Conversation> = None;
            loop {
                let before = room.as_ref().map_or(0, |room| room.members.len()) as i64;
                let read = api.call::<AdminConversationList>(&AdminConversationListInput {
                    conversation: Some(id.clone()),
                    member_offset: Some(before),
                    member_limit: Some(PAGE),
                    ..Default::default()
                })?;
                let Some(part) = read.into_iter().next() else {
                    return Ok(room.unwrap_or_default());
                };
                let more = part.more_members == Some(true) && !part.members.is_empty();
                match &mut room {
                    Some(room) => room.members.extend(part.members),
                    None => room = Some(part),
                }
                if !more {
                    return Ok(room.unwrap_or_default());
                }
            }
        })
    }
    fn title(&self, read: Option<&Conversation>, cx: &App) -> SharedString {
        read.map(|room| room_name(room, cx)).unwrap_or_default()
    }
    fn actions(_: &Board<Self>, room: &Conversation, cx: &mut Context<Board<Self>>) -> Parts {
        if room.kind != "space" {
            return vec![];
        }
        let room = room.clone();
        let label = "admin.chat.deleteSpace";
        vec![also("delete-space", label, cx, move |board, window, cx| {
            let words = (
                with(
                    "admin.chatRooms.deleteTitle",
                    "name",
                    room_name(&room, cx),
                    cx,
                ),
                counted("admin.chatRooms.deleteLead", room.members.len(), cx),
                cx.text("admin.chat.deleteSpace"),
            );
            let input = AdminConversationDeleteInput {
                conversation: room.id.clone(),
            };
            let said = "admin.chatRooms.deleted";
            board.sure(words, true, said, window, cx, move |api| {
                api.call::<AdminConversationDelete>(&input)
            });
        })]
    }
    fn draw(
        board: &Board<Self>,
        room: &Conversation,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let rows = vec![
            (cx.text("admin.chat.adminKind"), kind_name(&room.kind, cx)),
            (
                cx.text("admin.chatRooms.created"),
                when(room.created_at.map(|at| at as f64), cx),
            ),
            (
                cx.text("admin.chat.adminActivity"),
                when(room.last_activity_at.map(|at| at as f64), cx),
            ),
        ];
        let about = block(cx.text("admin.files.about"), None, vec![], cx)
            .child(facts(rows, cx))
            .into_any_element();
        let people = room
            .members
            .iter()
            .map(|member| draw_member(board, room, member, cx));
        let people: Vec<_> = people.collect();
        let title = cx.text("admin.chat.adminMembers");
        let members = block(title, None, vec![], cx)
            .child(lines(people, cx))
            .into_any_element();
        Body::Parts(vec![about, members])
    }
}
fn draw_member(
    board: &Board<Room>,
    room: &Conversation,
    member: &Member,
    cx: &mut Context<Board<Room>>,
) -> AnyElement {
    let id = member.id.clone().unwrap_or_default();
    let name = SharedString::from(member.name.clone().unwrap_or_else(|| id.clone()));
    let is_manager = member.role.as_deref() == Some("manager");
    let is_guest = member.external == Some(true);
    let manager = is_manager.then(|| cx.text("admin.chat.manager"));
    let guest = is_guest.then(|| cx.text("admin.chat.external"));
    let mut back: Parts = vec![];
    if room.kind == "space" && !is_manager && !is_guest {
        let input = AdminManagerAddInput {
            conversation: room.id.clone(),
            user: id.clone(),
        };
        let label = "admin.chat.makeManager";
        back.push(tool(
            format!("manager {id}"),
            "shield_person",
            label,
            board,
            cx,
            move |board, window, cx| {
                let input = input.clone();
                board.act("admin.chatRooms.promoted", window, cx, move |api| {
                    api.call::<AdminManagerAdd>(&input)
                });
            },
        ));
    }
    if room.kind != "direct" && room.kind != "self" {
        let input = AdminMemberRemoveInput {
            conversation: room.id.clone(),
            user: id.clone(),
        };
        let (label, title) = ("admin.chat.remove", name.clone());
        back.push(tool(
            format!("remove {id}"),
            "person_remove",
            label,
            board,
            cx,
            move |board, window, cx| {
                let words = (
                    with("admin.chatRooms.removeTitle", "name", title.clone(), cx),
                    cx.text("admin.chatRooms.removeLead"),
                    cx.text("admin.chat.remove"),
                );
                let input = input.clone();
                let said = "admin.chatRooms.removed";
                board.sure(words, true, said, window, cx, move |api| {
                    api.call::<AdminMemberRemove>(&input)
                });
            },
        ));
    }
    let face = ows_ui::people::person(&id, name.clone(), None::<String>, 28., cx);
    let under = manager.into_iter().chain(guest);
    line(Some(face.into_any_element()), name, under, back, cx).into_any_element()
}
