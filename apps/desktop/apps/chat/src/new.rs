//! What begins something: a conversation, a space, an ephemeral chat, a section, or finding a chat that is there.

use crate::{
    Chat,
    form::Form,
    place::RoomPlace,
    wire::{MakeRoom, OwnRoom, Room},
};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    WindowExt,
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use ows_api::chat;
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, Workspace, open,
    parts::{chip, column, empty, failed, quiet, row, toast_problem, waiting},
    people::person,
    pick::{People, Someone},
};

pub fn open_room(room: &str, window: &mut Window, cx: &mut App) {
    open(RoomPlace::of(room).route(), window, cx);
}

/// A field for the people of a conversation. Guests are found where the organization lets one write to them.
pub fn people_field(
    without: Vec<String>,
    guests: bool,
    window: &mut Window,
    cx: &mut App,
) -> Entity<People> {
    let label = cx.text("chat.addPeopleField");
    let mut without = without;
    without.push(Workspace::of(cx).me.user.id.clone());
    let sources: &[&str] = if guests {
        &["directory", "external", "group"]
    } else {
        &["directory", "group"]
    };
    cx.new(|cx| {
        let people = People::new(label, window, cx).patient();
        let people = people.finds(&["person", "group"], sources).without(without);
        if guests {
            people
        } else {
            people.members_only()
        }
    })
}

/// Whether someone from outside is chosen, who will be labeled so.
pub fn from_outside(form: &Form, cx: &App) -> bool {
    let chosen = form.chosen("people", cx);
    chosen.iter().any(is_outside)
}
fn is_outside(one: &Someone) -> bool {
    one.guest || one.source == "external"
}

impl Chat {
    /// A direct message with one person, or a group with several.
    pub fn new_conversation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let guests = self.book.read(cx).guests;
        let people = people_field(vec![], guests, window, cx);
        let form = Form::new()
            .people("people", cx.text("chat.people"), people)
            .note(cx.text("chat.addingGuests"))
            .only_if(from_outside);
        form.open(
            cx.text("chat.startConversation"),
            cx.text("chat.start"),
            |form, window, cx| {
                let chosen = form.chosen("people", cx);
                if chosen.is_empty() {
                    return;
                }
                let guests = chosen.iter().any(is_outside);
                form.expand(chosen, window, cx, move |form, people, window, cx| {
                    let several = people.len() > 1;
                    let input = chat::ConversationCreateInput {
                        kind: if several { "group" } else { "direct" }.into(),
                        people,
                        allows_guests: (several && guests).then_some(true),
                        ..Default::default()
                    };
                    form.send::<MakeRoom>(input, window, cx, |room, window, cx| {
                        open_room(&room.id, window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    pub fn new_space(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let guests =
            (!self.book.read(cx).guest_spaces).then(|| cx.text("chat.why.externalSpacesOff"));
        let people = people_field(vec![], guests.is_none(), window, cx);
        let form = Form::new()
            .line("space-name", cx.text("chat.spaceName"), "", window, cx)
            .line(
                "space-about",
                cx.text("chat.spaceDescription"),
                "",
                window,
                cx,
            )
            .people("people", cx.text("chat.addPeople"), people)
            .note(cx.text("chat.addingGuests"))
            .only_if(from_outside)
            .switch(
                "space-guests",
                cx.text("chat.allowGuests"),
                false,
                Some(cx.text("chat.allowGuestsMeans")),
                guests,
            )
            .note(cx.text("chat.why.noGuests"))
            .only_if(|form, cx| from_outside(form, cx) && !form.is("space-guests"))
            .switch(
                "space-open",
                cx.text("chat.discoverable"),
                false,
                Some(cx.text("chat.discoverableMeans")),
                None,
            )
            .only_if(|form, _| !form.is("space-guests"));
        form.open(
            cx.text("chat.createSpace"),
            cx.text("chat.create"),
            |form, window, cx| {
                let name = form.text("space-name", cx);
                if name.is_empty() {
                    return;
                }
                let about = form.text("space-about", cx);
                let (guests, open_to_all) = (form.is("space-guests"), form.is("space-open"));
                let chosen = form.chosen("people", cx);
                form.expand(chosen, window, cx, move |form, people, window, cx| {
                    let input = chat::ConversationCreateInput {
                        kind: "space".into(),
                        people,
                        name: Some(name),
                        description: Some(about),
                        allows_guests: Some(guests),
                        discoverable: Some(open_to_all && !guests),
                        ..Default::default()
                    };
                    form.send::<MakeRoom>(input, window, cx, |room, window, cx| {
                        open_room(&room.id, window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    /// The conversation with oneself: notes nobody else reads.
    pub fn own_room(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = chat::ConversationSelfInput::default();
        cx.call_in::<OwnRoom>(window, input, |_, answer, window, cx| match answer {
            Ok(room) => open_room(&room.id, window, cx),
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    /// A conversation with one person whose messages vanish.
    pub fn new_ephemeral(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(limits) = self.book.read(cx).status.ephemeral.clone() else {
            return;
        };
        let me = Workspace::of(cx).me.user.id.clone();
        let label = cx.text("chat.ephemeral.personLabel");
        let people = cx.new(|cx| People::new(label, window, cx).patient().one().without([me]));
        let form = Form::new()
            .note(cx.text("chat.ephemeral.dialogLead"))
            .people("people", cx.text("chat.ephemeral.personLabel"), people);
        let form =
            timers(form, &limits, None, window, cx).note(cx.text("chat.ephemeral.bannerLimits"));
        form.open(
            cx.text("chat.ephemeral.dialogTitle"),
            cx.text("chat.start"),
            |form, window, cx| {
                let Some(person) = form.chosen("people", cx).pop() else {
                    return;
                };
                let input = chat::EphemeralCreateInput {
                    person: person.id,
                    read_seconds: form.number("read-seconds", cx),
                    unread_seconds: form.number("unread-seconds", cx),
                };
                type Begin = crate::wire::As<chat::EphemeralCreate, Room>;
                form.send::<Begin>(input, window, cx, |room, window, cx| {
                    open_room(&room.id, window, cx);
                });
            },
            window,
            cx,
        );
    }

    /// Asks for the name of a section, and moves a conversation into a new one.
    pub fn name_section(
        &mut self,
        section: Option<chat::section_list::Section>,
        room: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let name = section.as_ref().map(|section| section.name.clone());
        let label = cx.text("chat.sections.nameLabel");
        let form = Form::new().line("section-name", label, &name.unwrap_or_default(), window, cx);
        let (title, action) = match section {
            Some(_) => ("chat.sections.renameTitle", "chat.save"),
            None => ("chat.sections.createTitle", "chat.sections.createAction"),
        };
        let book = self.book.clone();
        form.open(
            cx.text(title),
            cx.text(action),
            move |form, window, cx| {
                let name = form.text("section-name", cx);
                if name.is_empty() {
                    return;
                }
                let book = book.clone();
                let read = |book: &Entity<crate::book::Book>, cx: &mut App| {
                    book.update(cx, |book, cx| book.read_sections(cx));
                };
                if let Some(section) = &section {
                    let input = chat::SectionUpdateInput {
                        section: section.id.clone(),
                        name: Some(name),
                        collapsed: None,
                    };
                    form.send::<chat::SectionUpdate>(input, window, cx, move |_, _, cx| {
                        read(&book, cx)
                    });
                    return;
                }
                let room = room.clone();
                let input = chat::SectionCreateInput { name };
                form.send::<chat::SectionCreate>(input, window, cx, move |section, window, cx| {
                    match room {
                        Some(room) => book.update(cx, |book, cx| {
                            book.sections.push(section.clone());
                            book.put(&room, &section.id, window, cx);
                        }),
                        None => read(&book, cx),
                    }
                });
            },
            window,
            cx,
        );
    }

    /// Finds a person or a conversation by name, and opens the chat with them.
    pub fn find_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let find = cx
            .new(|cx| Recipients::new(&["me", "member", "conversation"], Finds::Chat, window, cx));
        let label = cx.text("chat.find.title");
        let picked = window.subscribe(
            &find,
            cx,
            |_, found: &chat::recipient_search::Result, window, cx| {
                window.close_dialog(cx);
                reach(found.clone(), window, cx);
            },
        );
        let kept = std::rc::Rc::new(picked);
        window.open_dialog(cx, move |dialog, _, _| {
            let _ = &kept;
            dialog.w(px(520.)).title(label.clone()).child(find.clone())
        });
    }
}

/// How long messages of an ephemeral conversation live, within the organization's limits.
pub fn timers(
    form: Form,
    limits: &chat::policy_get::Ephemeral,
    now: Option<(i64, i64)>,
    window: &mut Window,
    cx: &mut App,
) -> Form {
    let hint = |from: i64, to: i64, now: i64, cx: &App| {
        let long = |seconds| span(seconds, cx).to_string();
        let (min, max, current) = (long(from), long(to), long(now));
        cx.text_with(
            "chat.ephemeral.rangeHint",
            &[
                ("min", (&min).into()),
                ("max", (&max).into()),
                ("current", (&current).into()),
            ],
        )
    };
    let (read, unread) =
        now.unwrap_or((limits.default_read_seconds, limits.default_unread_seconds));
    let read_hint = hint(limits.min_read_seconds, limits.max_read_seconds, read, cx);
    let unread_hint = hint(
        limits.min_unread_seconds,
        limits.max_unread_seconds,
        unread,
        cx,
    );
    let (read, unread) = (read.to_string(), unread.to_string());
    form.line(
        "read-seconds",
        cx.text("chat.ephemeral.readTimerLabel"),
        &read,
        window,
        cx,
    )
    .note(read_hint)
    .line(
        "unread-seconds",
        cx.text("chat.ephemeral.unreadLifetimeLabel"),
        &unread,
        window,
        cx,
    )
    .note(unread_hint)
}
/// A time in the largest unit it is a whole number of.
pub fn span(seconds: i64, cx: &App) -> SharedString {
    let units = [
        (86_400, "chat.ephemeral.unitDays"),
        (3600, "chat.ephemeral.unitHours"),
        (60, "chat.ephemeral.unitMinutes"),
        (1, "chat.ephemeral.unitSeconds"),
    ];
    let whole = |unit: &&(i64, &str)| seconds >= unit.0 && seconds % unit.0 == 0;
    let (length, name) = units.iter().find(whole).unwrap_or(&units[3]);
    cx.text_with(name, &[("count", (seconds / length).into())])
}

/// Opens the chat with whoever was found: one that is there, or a new one.
pub fn reach(found: chat::recipient_search::Result, window: &mut Window, cx: &mut App) {
    if let Some(room) = room_of(&found) {
        return open_room(&room, window, cx);
    }
    let own = found.kind == "me";
    let person = found.account.or(found.id).unwrap_or_default();
    let window_handle = window.window_handle();
    let api = Workspace::of(cx).api.clone();
    let made = ows_ui::work::aside(move || {
        if own {
            return api.call::<OwnRoom>(&chat::ConversationSelfInput::default());
        }
        let input = chat::ConversationCreateInput {
            kind: "direct".into(),
            people: vec![person],
            ..Default::default()
        };
        api.call::<MakeRoom>(&input)
    });
    cx.spawn(async move |cx| {
        let Ok(answer) = made.await else { return };
        let _ = window_handle.update(cx, |_, window, cx| match answer {
            Ok(room) => open_room(&room.id, window, cx),
            Err(error) => toast_problem(&error, window, cx),
        });
    })
    .detach();
}
/// The conversation a result stands for.
pub fn room_of(found: &chat::recipient_search::Result) -> Option<String> {
    let target = found.target.as_ref().map(|target| target.id.clone());
    target
        .or_else(|| found.id.clone())
        .filter(|_| found.kind == "conversation")
}

/// What recipients are found for: the workspace leaves out, or says why not, where it may not go.
#[derive(Clone)]
pub enum Finds {
    Chat,
    /// One message of a conversation.
    Forward {
        from: String,
        message: String,
    },
    /// Every new message of a conversation.
    Rule {
        from: String,
    },
}

/// People and conversations one can write to, found by name.
pub struct Recipients {
    input: Entity<InputState>,
    kinds: Vec<String>,
    finds: Finds,
    pub hits: Loaded<Vec<chat::recipient_search::Result>>,
    at: usize,
    turn: usize,
    _typed: Subscription,
}
impl EventEmitter<chat::recipient_search::Result> for Recipients {}
impl Recipients {
    pub fn new(kinds: &[&str], finds: Finds, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let label = cx.text("chat.find.label");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(label));
        input.update(cx, |input, cx| input.focus(window, cx));
        let typed = cx.subscribe(&input, |this, _, event, cx| match event {
            InputEvent::Change => this.read(cx),
            InputEvent::PressEnter { .. } => this.take(this.at, cx),
            _ => {}
        });
        let mut this = Self {
            input,
            kinds: kinds.iter().map(|kind| (*kind).to_owned()).collect(),
            finds,
            hits: Loaded::Waiting,
            at: 0,
            turn: 0,
            _typed: typed,
        };
        this.read(cx);
        this
    }
    fn take(&mut self, at: usize, cx: &mut Context<Self>) {
        let hit = self.hits.ready().and_then(|hits| hits.get(at));
        if let Some(hit) = hit.filter(|hit| hit.unavailable.is_none()).cloned() {
            cx.emit(hit);
        }
    }
    fn walk(&mut self, by: isize, cx: &mut Context<Self>) {
        let count = self.hits.ready().map_or(0, Vec::len) as isize;
        if count > 0 {
            self.at = (self.at as isize + by).rem_euclid(count) as usize;
            cx.stop_propagation();
            cx.notify();
        }
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let (turn, query) = (self.turn, self.input.read(cx).value().trim().to_owned());
        let (purpose, from, message) = match self.finds.clone() {
            Finds::Chat => (None, None, None),
            Finds::Forward { from, message } => (Some("forward"), Some(from), Some(message)),
            Finds::Rule { from } => (Some("rule"), Some(from), None),
        };
        let input = chat::RecipientSearchInput {
            query: Some(query),
            kinds: Some(self.kinds.clone()),
            purpose: purpose.map(str::to_owned),
            from,
            message,
            me_name: Some(Workspace::of(cx).me.user.name.clone()),
            limit: Some(20),
            ..Default::default()
        };
        cx.call::<chat::RecipientSearch>(input, move |this, answer, _| {
            if turn == this.turn {
                this.at = 0;
                this.hits = match answer {
                    Ok(found) => Loaded::Ready(found.results),
                    Err(error) => Loaded::Failed(error),
                };
            }
        });
    }
}
impl Render for Recipients {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let body = match &self.hits {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(hits) if hits.is_empty() => {
                empty("search", cx.text("chat.noOneFound"), None, cx).into_any_element()
            }
            Loaded::Ready(hits) => {
                let rows = hits.iter().enumerate().map(|(at, hit)| {
                    let id = hit
                        .account
                        .as_deref()
                        .or(hit.id.as_deref())
                        .unwrap_or_default();
                    let closed = hit.unavailable.is_some();
                    let face = if hit.kind == "conversation" {
                        crate::faces::found_face(hit, 28., cx)
                    } else {
                        person(id, hit.name.clone(), hit.picture.clone(), 28., cx)
                            .into_any_element()
                    };
                    let outside = hit.external == Some(true);
                    let mark = outside.then(|| {
                        let words = cx.text("chat.external");
                        chip(words, paint.warning_container, paint.on_warning_container)
                    });
                    row()
                        .id(at)
                        .relative()
                        .gap(px(10.))
                        .px(px(8.))
                        .h(px(44.))
                        .rounded(px(6.))
                        .when(at == self.at, |line| line.bg(paint.surface_hover))
                        .when(closed, |line| line.opacity(0.5))
                        .when(!closed, |line| {
                            line.cursor_pointer()
                                .hover(|line| line.bg(paint.surface_hover))
                        })
                        .child(face)
                        .child(
                            column()
                                .min_w_0()
                                .child(div().truncate().child(hit.name.clone()))
                                .children(
                                    hit.detail.clone().map(|lead| quiet(lead, cx).truncate()),
                                ),
                        )
                        .children(mark)
                        .on_click(cx.listener(move |this, _, _, cx| this.take(at, cx)))
                        .named(format!("found {}", hit.name))
                });
                let rows: Vec<_> = rows.collect();
                column().children(rows).into_any_element()
            }
        };
        use gpui_component::input::{MoveDown, MoveUp};
        column()
            .gap(px(8.))
            .capture_action(cx.listener(|this, _: &MoveUp, _, cx| this.walk(-1, cx)))
            .capture_action(cx.listener(|this, _: &MoveDown, _, cx| this.walk(1, cx)))
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.input))
                    .named("find-chat"),
            )
            .child(div().h(px(320.)).overflow_y_scrollbar().child(body))
    }
}
