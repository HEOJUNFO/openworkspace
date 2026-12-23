//! What opens beside a conversation: who is in it, its files, its board, its tasks and its threads.

use crate::{
    book::Book,
    found::{Found, Of},
    message::sender_face,
    place::RoomPlace,
    tasks::Tasks,
    wire::{FindPosts, Post, Room},
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    menu::DropdownMenu,
    scroll::ScrollableElement,
};
use ows_api::chat;
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words, Workspace, open,
    parts::{
        Parts, chip, column, empty, failed, icon_button, menu_item, quiet, row, symbol, toast,
        toast_problem, waiting,
    },
    people::person,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tool {
    Members,
    Files,
    Tasks,
    Threads,
    Board,
}
impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Self::Members => "tool-members",
            Self::Files => "tool-files",
            Self::Tasks => "tool-tasks",
            Self::Threads => "tool-threads",
            Self::Board => "tool-board",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Self::Members => "group",
            Self::Files => "folder_open",
            Self::Tasks => "check_circle",
            Self::Threads => "forum",
            Self::Board => "keep",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Members => "chat.people",
            Self::Files => "chat.sharedFiles",
            Self::Tasks => "chat.tasks.title",
            Self::Threads => "chat.threads",
            Self::Board => "chat.board",
        }
    }
}

/// What a panel shows, as far as it has been read.
enum What {
    Members(Loaded<Vec<chat::member_list::Member>>),
    Files(Loaded<Vec<chat::file_list::File>>),
    Board(Loaded<Board>),
    Tasks(Entity<Tasks>),
    Threads(Entity<Found>),
}
struct Board {
    pins: Vec<chat::pin_list::Pin>,
    /// Messages with a file or a link that nobody put on the board yet, with what to call them.
    offers: Vec<(String, String, bool)>,
}

pub struct Panel {
    book: Entity<Book>,
    pub room: Room,
    pub tool: Tool,
    what: What,
    /// A link that is about to be sent and put on the board.
    link: Entity<InputState>,
    _follows: Option<Subscription>,
}

impl Panel {
    pub fn new(
        book: Entity<Book>,
        room: Room,
        tool: Tool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let what = match tool {
            Tool::Members => What::Members(Loaded::Waiting),
            Tool::Files => What::Files(Loaded::Waiting),
            Tool::Board => What::Board(Loaded::Waiting),
            Tool::Tasks => What::Tasks(cx.new(|cx| Tasks::new(room.clone(), cx))),
            Tool::Threads => {
                let of = Of::Threads(room.id.clone());
                What::Threads(cx.new(|cx| Found::new(book.clone(), of, window, cx)))
            }
        };
        let hint = cx.text("chat.board.link");
        let link = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let kinds: &[&'static str] = match tool {
            Tool::Members => &["chat.member.", "chat.membership.", "chat.conversation."],
            Tool::Files | Tool::Board => &["chat.message."],
            Tool::Tasks | Tool::Threads => &[],
        };
        let mut this = Self {
            book,
            room,
            tool,
            what,
            link,
            _follows: None,
        };
        this.read(cx);
        if !kinds.is_empty() {
            this._follows = Some(cx.follow(kinds, Self::read));
        }
        this
    }

    pub fn read(&mut self, cx: &mut Context<Self>) {
        let conversation = self.room.id.clone();
        match &self.what {
            What::Members(_) => {
                let input = chat::MemberListInput { conversation };
                cx.call::<chat::MemberList>(input, |this, members, _| {
                    if let What::Members(shown) = &mut this.what {
                        shown.take(members);
                    }
                });
            }
            What::Files(_) => {
                let input = chat::FileListInput {
                    conversation,
                    before: None,
                    limit: Some(100),
                };
                cx.call::<chat::FileList>(input, |this, files, _| {
                    if let What::Files(shown) = &mut this.what {
                        shown.take(files);
                    }
                });
            }
            What::Board(_) => self.read_board(cx),
            What::Tasks(_) | What::Threads(_) => {}
        }
    }

    fn read_board(&self, cx: &mut Context<Self>) {
        let conversation = self.room.id.clone();
        let encrypted = self.room.encrypted == Some(true);
        cx.work(
            move |api| {
                let input = chat::PinListInput {
                    conversation: conversation.clone(),
                };
                let pins = api.call::<chat::PinList>(&input)?.pins;
                let input = chat::FileListInput {
                    conversation: conversation.clone(),
                    before: None,
                    limit: Some(30),
                };
                let files = api.call::<chat::FileList>(&input).unwrap_or_default();
                let input = chat::MessageSearchInput {
                    conversation: Some(conversation),
                    r#type: Some("link".into()),
                    limit: Some(10),
                    ..Default::default()
                };
                let links = if encrypted {
                    vec![]
                } else {
                    let found = api.call::<FindPosts>(&input).unwrap_or_default();
                    found.results
                };
                let files = files.into_iter().filter(|one| one.file.state == "ok");
                let files = files.filter_map(|one| Some((one.message, one.file.name?, true)));
                let links = links
                    .into_iter()
                    .map(|post: Post| (post.id.clone(), post.message.text, false));
                let mut offers: Vec<(String, String, bool)> = vec![];
                for offer in files.chain(links) {
                    let known = pins.iter().any(|pin| pin.message == offer.0);
                    let twice = offers.iter().any(|known| known.0 == offer.0);
                    if !known && !twice && !offer.1.is_empty() && offers.len() < 5 {
                        offers.push(offer);
                    }
                }
                Ok(Board { pins, offers })
            },
            |this, board, _| {
                if let What::Board(shown) = &mut this.what {
                    shown.take(board);
                }
            },
        );
    }

    fn members(&self, members: &[chat::member_list::Member], cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let me = Workspace::of(cx).me.user.id.clone();
        let roles = self.room.allows("manageRoles");
        let removes = self.room.allows("removeMembers");
        let lines = members.iter().map(|member| {
            let owner = member.is_owner == Some(true);
            let manager = member.role == "manager";
            let outside = member.external == Some(true);
            let role = if owner {
                Some("chat.owner")
            } else {
                manager.then_some("chat.manager")
            };
            let who: SharedString = if member.id == me {
                format!("{} {}", member.name, cx.text("chat.youMark")).into()
            } else {
                member.name.clone().into()
            };
            let mut acts: Vec<(&str, &str)> = vec![];
            if roles && member.id != me && !outside {
                acts.push(if manager {
                    ("member", "chat.removeManager")
                } else {
                    ("manager", "chat.makeManager")
                });
                acts.push(("owner", "chat.transferOwner"));
            }
            if removes && member.id != me && !owner && (!manager || roles) {
                acts.push(("remove", "chat.removeFromSpace"));
            }
            let menu = (!acts.is_empty()).then(|| {
                let (view, name) = (cx.entity(), member.name.clone());
                let (member, label) = (member.clone(), cx.text("chat.moreOptions"));
                let acts: Vec<_> = acts
                    .into_iter()
                    .map(|(act, label)| (act.to_owned(), cx.text(label)))
                    .collect();
                let button = icon_button(
                    SharedString::from(format!("menu {}", member.id)),
                    "more_vert",
                    label,
                );
                let button = button.small().dropdown_menu(move |menu, _, _| {
                    acts.iter().fold(menu, |menu, (act, label)| {
                        let (view, member, act) = (view.clone(), member.clone(), act.clone());
                        let entry = menu_item(format!("member {act}"), "", label.clone());
                        menu.item(entry.on_click(move |_, window, cx| {
                            view.update(cx, |this, cx| this.change(&member, &act, window, cx));
                        }))
                    })
                });
                div()
                    .relative()
                    .child(button)
                    .named(format!("member-menu {name}"))
            });
            let sources = member.sources.as_ref().map(|sources| {
                let groups = sources
                    .groups
                    .iter()
                    .map(|name| cx.text_with("chat.sources.group", &[("name", name.into())]));
                let mut words: Vec<SharedString> = groups.collect();
                if sources.hidden {
                    words.push(cx.text("chat.sources.hidden"));
                }
                words.join(", ")
            });
            let sources = sources.filter(|words| !words.is_empty());
            row()
                .w_full()
                .gap(px(10.))
                .px(px(12.))
                .py(px(6.))
                .child(person(
                    &member.id,
                    member.name.clone(),
                    member.picture.clone(),
                    32.,
                    cx,
                ))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().child(who))
                        .children(
                            member
                                .email
                                .clone()
                                .map(|email| quiet(email, cx).truncate()),
                        )
                        .children(sources.map(|words| quiet(words, cx).truncate())),
                )
                .children(outside.then(|| {
                    chip(
                        cx.text("chat.external"),
                        paint.warning_container,
                        paint.on_warning_container,
                    )
                }))
                .children(role.map(|role| quiet(cx.text(role), cx)))
                .children(menu)
                .into_any_element()
        });
        let lines: Parts = lines.collect();
        let room = self.room.clone();
        let add = (self.room.is_group() && self.room.allows("addMembers")).then(|| {
            let button = Button::new("add-people")
                .outline()
                .icon(symbol("person_add"))
                .label(cx.text("chat.addPeople"));
            button
                .on_click(move |_, window, cx| crate::manage::ask_people(&room, window, cx))
                .named("panel-add-people")
        });
        column()
            .gap(px(4.))
            .children(add.map(|add| div().px(px(12.)).py(px(6.)).child(add)))
            .children(crate::agent::agent_member(&self.room, cx))
            .children(lines)
            .into_any_element()
    }
    fn change(
        &mut self,
        member: &chat::member_list::Member,
        act: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (conversation, user) = (self.room.id.clone(), member.id.clone());
        if act == "remove" {
            let input = chat::MemberRemoveInput { conversation, user };
            cx.call_in::<chat::MemberRemove>(window, input, |this, answer, window, cx| {
                this.changed(answer.map(|_| ()), window, cx);
            });
            return;
        }
        let input = chat::MemberUpdateInput {
            conversation,
            user,
            role: act.to_owned(),
        };
        if act != "owner" {
            cx.call_in::<chat::MemberUpdate>(window, input, |this, answer, window, cx| {
                this.changed(answer.map(|_| ()), window, cx);
            });
            return;
        }
        let (view, title) = (cx.entity(), cx.text("chat.transferOwner"));
        let lead = cx.text_with("chat.confirmOwner", &[("name", (&member.name).into())]);
        let then = move |window: &mut Window, cx: &mut App| {
            let input = input.clone();
            view.update(cx, |_, cx| {
                cx.call_in::<chat::MemberUpdate>(window, input, |this, answer, window, cx| {
                    this.changed(answer.map(|_| ()), window, cx);
                });
            });
        };
        ows_ui::parts::confirm(title.clone(), lead, title, true, then, window, cx);
    }
    fn changed(&mut self, answer: ows_ui::Answer<()>, window: &mut Window, cx: &mut Context<Self>) {
        if let Err(error) = answer {
            toast_problem(&error, window, cx);
        }
        let id = self.room.id.clone();
        self.book.update(cx, |book, cx| book.again(&id, cx));
        self.read(cx);
    }

    fn files(&self, files: &[chat::file_list::File], cx: &mut Context<Self>) -> AnyElement {
        let lines = files.iter().map(|one| {
            let place = RoomPlace::of(&self.room.id)
                .thread(one.thread.as_deref())
                .message(&one.message);
            let place = place.route();
            let who = one
                .sender
                .as_ref()
                .map(|sender| sender.name.clone())
                .unwrap_or_default();
            let at = one
                .sent_at
                .map(|at| cx.clock().short(at))
                .unwrap_or_default();
            let there = icon_button(
                SharedString::from(format!("there {}", one.message)),
                "chat",
                cx.text("chat.goToMessage"),
            )
            .small()
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                open(place.clone(), window, cx);
            });
            crate::card::line(&one.file, format!("{who} \u{b7} {at}").into(), cx)
                .child(there.named(format!(
                    "there {}",
                    one.file.name.clone().unwrap_or_default()
                )))
                .into_any_element()
        });
        column()
            .children(lines.collect::<Vec<_>>())
            .into_any_element()
    }

    fn board(&self, board: &Board, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let me = Workspace::of(cx).me.user.id.clone();
        let mine = self.room.people().iter().find(|person| person.id == me);
        let may_pin = mine.is_none_or(|person| person.external != Some(true));
        let title = |words: &str| {
            div()
                .px(px(12.))
                .pt(px(12.))
                .pb(px(4.))
                .font_weight(FontWeight::BOLD)
                .child(cx.text(words))
        };
        let pins = board.pins.iter().map(|pin| {
            let place = RoomPlace::of(&self.room.id)
                .thread(pin.thread.as_deref())
                .message(&pin.message);
            let first = pin
                .files
                .as_ref()
                .and_then(|files| files.first()?.name.clone());
            let words = crate::text::snippet(&pin.text, 160);
            let words = if words.is_empty() {
                first.unwrap_or_else(|| cx.text("chat.attachment").to_string())
            } else {
                words
            };
            let by_agent = pin
                .by_agent
                .is_some()
                .then(|| format!(" \u{b7} {}", cx.text("chat.pin.byAgent")));
            let at = format!(
                "{}{}",
                cx.clock().short(pin.pinned_at),
                by_agent.unwrap_or_default()
            );
            let takes_off = self.room.role.as_deref() == Some("manager") || pin.pinned_by == me;
            let off = takes_off.then(|| {
                let message = pin.message.clone();
                icon_button(
                    SharedString::from(format!("unpin {message}")),
                    "keep_off",
                    cx.text("chat.pin.unpin"),
                )
                .small()
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    let input = chat::MessageUnpinInput {
                        conversation: Some(this.room.id.clone()),
                        message: message.clone(),
                    };
                    cx.call_in::<chat::MessageUnpin>(window, input, |this, answer, window, cx| {
                        this.changed(answer.map(|_| ()), window, cx);
                    });
                }))
                .named(format!("unpin {words}"))
            });
            row()
                .id(SharedString::from(pin.message.clone()))
                .relative()
                .w_full()
                .items_start()
                .gap(px(10.))
                .px(px(12.))
                .py(px(8.))
                .cursor_pointer()
                .hover(|line| line.bg(paint.surface_hover))
                .child(sender_face(&pin.sender, 28., cx))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .truncate()
                                .child(pin.sender.name.clone()),
                        )
                        .child(div().line_clamp(3).child(words.clone()))
                        .children(pin.note.clone().map(|note| quiet(note, cx)))
                        .child(quiet(at, cx)),
                )
                .children(off)
                .on_click(move |_, window, cx| open(place.route(), window, cx))
                .named(format!("pin {words}"))
        });
        let pins: Vec<_> = pins.collect();
        let nothing = pins.is_empty().then(|| {
            let lead = Some(cx.text("chat.board.hint"));
            empty("keep", cx.text("chat.noPins"), lead, cx).h(px(180.))
        });
        let offers = board.offers.iter().map(|(message, words, is_file)| {
            let message = message.clone();
            let icon = if *is_file { "draft" } else { "link" };
            row()
                .id(SharedString::from(format!("offer {message}")))
                .relative()
                .gap(px(8.))
                .px(px(12.))
                .py(px(6.))
                .child(symbol(icon).size(px(18.)))
                .child(div().flex_1().truncate().child(words.clone()))
                .when(may_pin, |line| {
                    line.cursor_pointer()
                        .hover(|line| line.bg(paint.surface_hover))
                        .child(symbol("add").size(px(18.)))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.pin(message.clone(), window, cx)
                        }))
                })
                .named(format!("offer {words}"))
        });
        let offers: Vec<_> = offers.collect();
        let none = offers
            .is_empty()
            .then(|| quiet(cx.text("chat.board.empty"), cx).px(px(12.)));
        let shares = may_pin && self.room.allows("post") && self.room.encrypted != Some(true);
        let add = shares.then(|| {
            let send = Button::new("board-post")
                .small()
                .primary()
                .label(cx.text("chat.board.post"));
            let send = send.on_click(cx.listener(|this, _, window, cx| this.share(window, cx)));
            column()
                .px(px(12.))
                .py(px(8.))
                .gap(px(6.))
                .child(quiet(cx.text("chat.board.disclose"), cx))
                .child(
                    div()
                        .relative()
                        .child(Input::new(&self.link))
                        .named("board-link"),
                )
                .child(row().justify_end().child(send.named("board-post")))
        });
        column()
            .child(title("chat.pins"))
            .children(nothing)
            .children(pins)
            .child(title("chat.board.suggestions"))
            .children(none)
            .children(offers)
            .child(title("chat.board.add"))
            .children(add)
            .into_any_element()
    }
    fn pin(&mut self, message: String, window: &mut Window, cx: &mut Context<Self>) {
        let input = chat::MessagePinInput {
            conversation: Some(self.room.id.clone()),
            message,
            ..Default::default()
        };
        cx.call_in::<chat::MessagePin>(window, input, |this, answer, window, cx| {
            this.changed(answer.map(|_| ()), window, cx);
        });
    }
    /// Sends the link to the conversation and puts it on the board.
    fn share(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let link = self.link.read(cx).value().trim().to_owned();
        if !(link.starts_with("https://") || link.starts_with("http://")) || link.len() < 10 {
            return toast(cx.text("chat.board.invalid"), window, cx);
        }
        let conversation = self.room.id.clone();
        self.link
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.work_in(
            window,
            move |api| {
                let input = chat::MessageSendInput {
                    conversation: conversation.clone(),
                    text: Some(link),
                    ..Default::default()
                };
                let sent = api.call::<crate::wire::SendPost>(&input)?;
                let input = chat::MessagePinInput {
                    conversation: Some(conversation),
                    message: sent.id.clone(),
                    ..Default::default()
                };
                api.call::<chat::MessagePin>(&input).map(|_| ())
            },
            |this, answer, window, cx| this.changed(answer, window, cx),
        );
    }
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        fn part<T>(
            this: &Panel,
            loaded: &Loaded<T>,
            draw: impl FnOnce(&Panel, &T, &mut Context<Panel>) -> AnyElement,
            cx: &mut Context<Panel>,
        ) -> AnyElement {
            match loaded {
                Loaded::Waiting => waiting(cx).into_any_element(),
                Loaded::Failed(error) => {
                    failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx)
                        .into_any_element()
                }
                Loaded::Ready(read) => {
                    let body = draw(this, read, cx);
                    div()
                        .size_full()
                        .pb(px(12.))
                        .child(body)
                        .overflow_y_scrollbar()
                        .into_any_element()
                }
            }
        }
        let body = match &self.what {
            What::Members(members) => part(
                self,
                members,
                |this, members, cx| this.members(members, cx),
                cx,
            ),
            What::Files(files) => part(
                self,
                files,
                |this, files, cx| {
                    if files.is_empty() {
                        return empty("folder_open", cx.text("chat.noFiles"), None, cx)
                            .into_any_element();
                    }
                    this.files(files, cx)
                },
                cx,
            ),
            What::Board(board) => part(self, board, |this, board, cx| this.board(board, cx), cx),
            What::Tasks(tasks) => tasks.clone().into_any_element(),
            What::Threads(threads) => threads.clone().into_any_element(),
        };
        div().size_full().child(body)
    }
}
