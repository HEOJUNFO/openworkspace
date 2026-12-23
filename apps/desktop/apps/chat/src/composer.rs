//! The field a message is written in, with what stands around it: what it answers, the names and emoji it offers while
//! one types, what is attached, and the buttons.

use crate::{
    arrange::arranges,
    attach::Attached,
    book::Book,
    draft::{Draft, Pick, Quoted},
    format::{self, Bold, Bullets, Italic, Line, Link, Strike, Underline},
    mention::Offers,
    picker::{Picked, Picker},
    text::{self, LIMIT, units},
    wire::{Post, Room, again},
};
use gpui::{
    AnyElement, App, AppContext, ClipboardEntry, ClipboardItem, Context, DismissEvent, Entity,
    EventEmitter, ExternalPaths, IntoElement, ParentElement, Pixels, Point, Render, SharedString,
    Styled, Subscription, Task, Window, anchored, deferred, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::Button,
    input::{Enter, Escape, IndentInline, InputEvent, MoveDown, MoveUp, Textarea, TextareaState},
    menu::DropdownMenu,
};
use ows_api::chat;
use ows_ui::{
    Calls, Named, Paints, Words, Workspace,
    parts::{chip, column, icon_button, menu_item, quiet, row, symbol},
};
use std::{collections::HashMap, time::Duration};

mod closed;

/// How long the person pauses before what they wrote is kept and its links are looked up.
const PAUSE: Duration = Duration::from_millis(400);

/// What is to be sent, or how the message `edits` is to read from now on.
pub struct Written {
    pub draft: Draft,
    pub edits: Option<String>,
}
/// Something in the plus menu that opens a dialog of its own.
#[derive(Clone, Copy, PartialEq)]
pub enum Extra {
    Task,
    Poll,
    Survey,
    Meeting,
}

/// What stands in the field until something is written.
fn hint(room: &Room, in_thread: bool, cx: &App) -> SharedString {
    if in_thread {
        return cx.text("chat.replyPlaceholder");
    }
    let name = room.name(cx);
    cx.text_with("chat.messagePlaceholder", &[("name", (&*name).into())])
}

pub struct Composer {
    pub book: Entity<Book>,
    pub room: Room,
    pub thread: Option<String>,
    pub field: Entity<TextareaState>,
    hint: SharedString,
    quote: Option<Quoted>,
    /// The message that is written anew, and what was being written before.
    editing: Option<(String, Draft)>,
    pub files: Vec<Attached>,
    pub meeting: bool,
    pub offers: Option<Offers>,
    formats: bool,
    emoji: Option<(Point<Pixels>, Entity<Picker>, Vec<Subscription>)>,
    /// The cards of links to things of the workspace, and the preview of the first address outside.
    pub cards: HashMap<String, chat::message_get::Card>,
    preview: Option<chat::message_get::LinkPreview>,
    /// Addresses whose card or preview the person took away.
    dismissed: Vec<String>,
    /// The message waits for an answer about who can open its files.
    pub busy: bool,
    looking: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<Written> for Composer {}
impl EventEmitter<Extra> for Composer {}

impl Composer {
    pub fn new(
        book: Entity<Book>,
        room: Room,
        thread: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = hint(&room, thread.is_some(), cx);
        let placeholder = hint.clone();
        let field = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 10)
                .submit_on_enter(true)
                .placeholder(placeholder)
        });
        let typed = cx.subscribe_in(&field, window, |this, _, event, window, cx| match event {
            InputEvent::Change => this.changed(window, cx),
            InputEvent::Blur => {
                this.offers = None;
                cx.notify();
            }
            _ => {}
        });
        let left = cx.on_release(|this: &mut Self, cx| this.keep(cx));
        let mut this = Self {
            book,
            room,
            thread,
            field,
            hint,
            quote: None,
            editing: None,
            files: vec![],
            meeting: false,
            offers: None,
            formats: false,
            emoji: None,
            cards: HashMap::new(),
            preview: None,
            dismissed: vec![],
            busy: false,
            looking: None,
            _subscriptions: vec![typed, left],
        };
        let kept: Option<Draft> = Workspace::of(cx).store.choice(&this.place());
        if let Some(kept) = kept {
            this.show(kept, window, cx);
        }
        this.field.update(cx, |field, cx| field.focus(window, cx));
        this
    }

    /// Under which name the client keeps what is written here.
    fn place(&self) -> String {
        let thread = self.thread.as_deref().unwrap_or_default();
        format!("chat.draft/{}/{thread}", self.room.id)
    }
    /// What an ephemeral conversation says is never kept.
    fn keep(&self, cx: &gpui::App) {
        if self.room.kind() == "ephemeral" {
            return;
        }
        let draft = match &self.editing {
            Some((_, before)) => before.clone(),
            None => self.draft(cx),
        };
        let draft = Some(draft).filter(|draft| !draft.is_empty() || draft.quote.is_some());
        Workspace::of(cx).store.choose(&self.place(), &draft);
    }

    /// What is written now.
    pub fn draft(&self, cx: &gpui::App) -> Draft {
        let field = self.field.read(cx);
        let picks = field.tokens().iter().map(|token| Pick {
            id: token.token().id().to_string(),
            start: token.range().start,
            length: token.range().len(),
        });
        let away = |url: &str| self.dismissed.iter().any(|gone| gone == url);
        let text = field.value().to_string();
        let links = self.cards.iter().filter(|(url, _)| text.contains(*url));
        let links: Vec<_> = links.collect();
        let keeps = links.iter().any(|(url, _)| away(url)).then(|| {
            let kept = links.iter().filter(|(url, _)| !away(url));
            let kept = kept.map(|(url, card)| chat::message_edit::Link {
                url: (*url).clone(),
                r#ref: again(&card.r#ref),
                target: card.target.as_ref().map(again),
            });
            kept.collect()
        });
        let outside = text::first_outside(&text, &Workspace::of(cx).api.address().to_string());
        Draft {
            picks: picks.collect(),
            quote: self.quote.clone(),
            files: self.files.iter().filter_map(Attached::ready).collect(),
            meeting: self.meeting,
            links: keeps,
            preview: match (&self.preview, outside) {
                (_, Some(url)) if away(&url) => Some(None),
                (Some(preview), Some(url)) if preview.url == url => Some(Some(again(preview))),
                _ => None,
            },
            text,
        }
    }

    /// Puts a draft into the field.
    pub fn show(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Self>) {
        self.field.update(cx, |field, cx| {
            let end = draft.text.len();
            field.set_value(draft.content(), window, cx);
            field.set_selected_range(end..end, cx);
        });
        self.quote = draft.quote;
        self.files = draft.files.into_iter().map(Attached::there).collect();
        self.meeting = draft.meeting;
        self.offers = None;
        self.look_up(window, cx);
        cx.notify();
    }

    /// Begins a message with what is already written.
    pub fn start(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Self>) {
        self.show(draft, window, cx);
        self.field.update(cx, |field, cx| field.focus(window, cx));
    }
    pub fn quote(&mut self, quoted: Quoted, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_editing(window, cx);
        self.quote = Some(quoted);
        self.field.update(cx, |field, cx| field.focus(window, cx));
        self.keep(cx);
        cx.notify();
    }
    pub fn edit(&mut self, post: &Post, window: &mut Window, cx: &mut Context<Self>) {
        self.stop_editing(window, cx);
        let before = self.draft(cx);
        self.show(Draft::of(post), window, cx);
        self.editing = Some((post.id.clone(), before));
        self.field.update(cx, |field, cx| field.focus(window, cx));
    }
    /// Goes back to what was being written before a message was written anew.
    pub fn stop_editing(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some((_, before)) = self.editing.take() else {
            return false;
        };
        self.show(before, window, cx);
        true
    }
    fn give_up(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let quoted = self.quote.is_some() && self.editing.is_none();
        if quoted {
            self.quote = None;
            self.keep(cx);
            cx.notify();
        }
        quoted || self.stop_editing(window, cx)
    }

    pub fn changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.offer(cx);
        self.look_up(window, cx);
        cx.notify();
    }

    /// After a pause: keeps the draft, and asks what the links in it lead to.
    fn look_up(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.looking = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            this.update(cx, |this, cx| {
                this.keep(cx);
                this.resolve(cx);
            })
            .ok();
        }));
    }
    fn resolve(&mut self, cx: &mut Context<Self>) {
        if self.room.kind() == "ephemeral" {
            return;
        }
        let text = self.field.read(cx).value();
        let address = Workspace::of(cx).api.address().to_string();
        let own = text::addresses(&text).into_iter().map(|place| &text[place]);
        let own = own.filter(|url| url.starts_with(&address) && !self.cards.contains_key(*url));
        let urls: Vec<_> = own.take(5).map(str::to_owned).collect();
        if !urls.is_empty() {
            let input = chat::LinkResolveInput {
                urls: urls.clone(),
                conversation: Some(self.room.id.clone()),
            };
            cx.call::<chat::LinkResolve>(input, |this, answer, _| {
                for card in answer.map(|answer| answer.cards).unwrap_or_default() {
                    if let Some(url) = card.url.clone() {
                        this.cards.insert(url, card);
                    }
                }
            });
        }
        let outside = text::first_outside(&text, &address);
        let shows = self.book.read(cx).settings.outside_link_previews != Some(false);
        let Some(url) = outside.filter(|url| shows && !self.dismissed.contains(url)) else {
            self.preview = None;
            return cx.notify();
        };
        if self
            .preview
            .as_ref()
            .is_some_and(|preview| preview.url == url)
        {
            return;
        }
        let input = chat::LinkPreviewInput {
            url,
            conversation: Some(self.room.id.clone()),
        };
        cx.call::<chat::LinkPreview>(input, |this, answer, _| {
            this.preview = answer.ok().and_then(|answer| answer.preview);
        });
    }

    pub fn is_editing(&self) -> bool {
        self.editing.is_some()
    }
    pub fn is_over(&self, cx: &gpui::App) -> bool {
        units(&self.field.read(cx).value()) > LIMIT
    }
    fn can_send(&self, cx: &gpui::App) -> bool {
        let nothing = self.field.read(cx).value().trim().is_empty();
        let more = self.editing.is_none() && (!self.files.is_empty() || self.meeting);
        let settled =
            self.editing.is_some() || self.files.iter().all(|file| file.ready().is_some());
        !self.busy && settled && (!nothing || more) && !self.is_over(cx) && self.room.allows("post")
    }

    pub fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_send(cx) {
            return;
        }
        let mut draft = self.draft(cx);
        if let Some((message, _)) = &self.editing {
            let edits = Some(message.clone());
            draft.files.clear();
            return cx.emit(Written { draft, edits });
        }
        self.check(draft, window, cx);
    }
    /// Lets a message go, once nothing speaks against it, and begins the next.
    pub fn let_go(&mut self, draft: Draft, window: &mut Window, cx: &mut Context<Self>) {
        self.show(Draft::default(), window, cx);
        self.dismissed.clear();
        self.preview = None;
        self.keep(cx);
        cx.emit(Written { draft, edits: None });
    }

    /// Writes something where the cursor is.
    pub fn insert(&mut self, words: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.field.update(cx, |field, cx| {
            field.replace(words.to_owned(), window, cx);
            field.focus(window, cx);
        });
        self.changed(window, cx);
    }

    fn open_emoji(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        let picker = cx.new(|cx| Picker::new(window, cx));
        let picked = cx.subscribe_in(&picker, window, |this, _, picked: &Picked, window, cx| {
            this.emoji = None;
            this.insert(&picked.0, window, cx);
        });
        let gone = cx.subscribe_in(&picker, window, |this, _, _: &DismissEvent, _, cx| {
            this.emoji = None;
            cx.notify();
        });
        self.emoji = Some((at, picker, vec![picked, gone]));
        cx.notify();
    }

    fn paste(&mut self, item: &ClipboardItem, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let files = item.entries.iter().find_map(|entry| match entry {
            ClipboardEntry::ExternalPaths(paths) => Some(paths.paths().to_vec()),
            _ => None,
        });
        if let Some(files) = files {
            self.attach(files, window, cx);
            return true;
        }
        // Words that were copied with a picture of them are pasted as words.
        if item.text().is_some_and(|text| !text.trim().is_empty()) {
            return false;
        }
        let pictures = item.entries.iter().filter_map(|entry| match entry {
            ClipboardEntry::Image(image) => Some(image),
            _ => None,
        });
        let pictures: Vec<_> = pictures.cloned().collect();
        self.attach_pictures(&pictures, window, cx) > 0
    }

    /// The message that is answered, or the word that one is written anew.
    fn above(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (icon, words, cancel) = match (&self.editing, &self.quote) {
            (Some(_), _) => ("edit", cx.text("chat.editingMessage"), "chat.cancel"),
            (None, Some(quote)) => {
                let words = format!("{}: {}", quote.name, quote.words);
                ("format_quote", words.into(), "chat.quote.cancel")
            }
            _ => return None,
        };
        let cancel = icon_button("give-up", "close", cx.text(cancel))
            .on_click(cx.listener(|this, _, window, cx| _ = this.give_up(window, cx)));
        let strip = row()
            .relative()
            .gap(px(8.))
            .pl(px(8.))
            .pb(px(4.))
            .child(symbol(icon).size(px(16.)))
            .child(quiet(words, cx).flex_1().min_w_0().truncate())
            .child(cancel.named("give-up"));
        Some(strip.named("above-field").into_any_element())
    }

    /// The cards the message will carry, each with a way to leave it out.
    fn cards(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let text = self.field.read(cx).value();
        let paint = cx.paint();
        let there =
            |url: &str| text.contains(url) && !self.dismissed.iter().any(|gone| gone == url);
        let cards = self.cards.values().filter_map(|card| {
            let url = card.url.clone().filter(|url| there(url))?;
            let name = card.name.clone().unwrap_or_else(|| url.clone());
            Some((url, "link", name))
        });
        let preview = self.preview.iter().filter(|preview| there(&preview.url));
        let preview = preview.map(|one| (one.url.clone(), "open_in_new", one.title.clone()));
        let all: Vec<_> = cards.chain(preview).collect();
        let shown = all.into_iter().map(|(url, icon, name)| {
            let away = icon_button(
                ("away", text.len()),
                "close",
                cx.text("chat.linkPreview.remove"),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.dismissed.push(url.clone());
                this.look_up(window, cx);
                cx.notify();
            }));
            row()
                .relative()
                .max_w(px(320.))
                .gap(px(6.))
                .pl(px(8.))
                .border_1()
                .border_color(paint.outline_variant)
                .rounded(px(6.))
                .child(symbol(icon).size(px(16.)))
                .child(div().min_w_0().truncate().child(name.clone()))
                .child(away.named(format!("away {name}")))
                .named(format!("card {name}"))
        });
        let shown: Vec<_> = shown.collect();
        let strip = row().flex_wrap().gap(px(6.)).p(px(4.)).children(shown);
        (!self.cards.is_empty() || self.preview.is_some()).then(|| strip.into_any_element())
    }

    fn plus(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        let shares = self.room.may("shareFiles", cx).err();
        let makes = self.thread.is_none() && self.editing.is_none() && self.room.is_group();
        let arranges = self.editing.is_none() && arranges(&self.room);
        let label = cx.text("chat.add");
        let meets = Workspace::of(cx).has("meet") && self.editing.is_none();
        let tasks = self.room.is_space() && Workspace::of(cx).has("todos");
        let button = icon_button("add", "add", label);
        div()
            .relative()
            .named("add")
            .child(Button::dropdown_menu(button, move |menu, _, cx| {
                let closed = shares.is_some();
                let (upload, drive) = (view.clone(), view.clone());
                let menu = menu
                    .item(
                        menu_item("add-file", "attach_file", cx.text("chat.uploadFromDevice"))
                            .disabled(closed)
                            .on_click(move |_, window, cx| {
                                upload.update(cx, |this, cx| this.ask_files(window, cx));
                            }),
                    )
                    .item(
                        menu_item("add-drive", "folder_open", cx.text("chat.addFromDrive"))
                            .disabled(closed)
                            .on_click(move |_, window, cx| {
                                drive.update(cx, |this, cx| this.ask_drive(window, cx));
                            }),
                    );
                let menu = if meets {
                    let view = view.clone();
                    let item = menu_item("add-meeting", "videocam", cx.text("chat.meeting"));
                    menu.item(item.on_click(move |_, _, cx| {
                        view.update(cx, |this, cx| {
                            this.meeting = true;
                            cx.notify();
                        });
                    }))
                } else {
                    menu
                };
                let extras = [
                    (tasks, "add-task", "task_alt", "chat.tasks.new", Extra::Task),
                    (makes, "add-poll", "ballot", "chat.poll.create", Extra::Poll),
                    (
                        makes,
                        "add-survey",
                        "description",
                        "chat.survey.create",
                        Extra::Survey,
                    ),
                    (
                        arranges,
                        "add-times",
                        "event",
                        "chat.meeting.arrange",
                        Extra::Meeting,
                    ),
                ];
                let extras = extras.into_iter().filter(|extra| extra.0);
                extras.fold(menu, |menu, (_, name, icon, label, extra)| {
                    let view = view.clone();
                    let item = menu_item(name, icon, cx.text(label));
                    menu.item(
                        item.on_click(move |_, _, cx| view.update(cx, |_, cx| cx.emit(extra))),
                    )
                })
            }))
    }

    fn buttons(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let plain = self.room.kind() == "ephemeral";
        let editing = self.editing.is_some();
        let format = icon_button("format", "text_format", cx.text("chat.formatting"))
            .selected(self.formats)
            .on_click(cx.listener(|this, _, _, cx| {
                this.formats = !this.formats;
                cx.notify();
            }));
        let emoji = icon_button("emoji", "mood", cx.text("chat.addEmoji")).on_click(cx.listener(
            |this, event: &gpui::ClickEvent, window, cx| {
                this.open_emoji(event.position(), window, cx);
            },
        ));
        let (icon, label) = if editing {
            ("check", "chat.saveEdit")
        } else {
            ("send", "chat.send")
        };
        let left = LIMIT as i64 - units(&self.field.read(cx).value()) as i64;
        let paint = cx.paint();
        let left = (left < 200).then(|| {
            let count = div().text_size(px(12.)).child(left.to_string());
            count.when(left < 0, |count| count.text_color(paint.error))
        });
        let send = icon_button("send", icon, cx.text(label))
            .disabled(!self.can_send(cx))
            .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx)));
        row()
            .w_full()
            .gap(px(2.))
            .children((!plain && !editing).then(|| self.plus(cx)))
            .children((!plain).then(|| format.named("format")))
            .child(emoji.named("emoji"))
            .child(div().flex_1())
            .children(left)
            .child(send.named(if self.thread.is_some() {
                "thread-send"
            } else {
                "send"
            }))
    }
}

impl Render for Composer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The conversation may have another name by now.
        let words = hint(&self.room, self.thread.is_some(), cx);
        if words != self.hint {
            self.hint = words.clone();
            self.field
                .update(cx, |field, cx| field.set_placeholder(words, window, cx));
        }
        let paint = cx.paint();
        let frame = column().flex_none().px(px(20.)).pb(px(16.)).pt(px(4.));
        if let Some(closed) = self.closed(cx) {
            return frame.child(closed);
        }
        let view = cx.entity();
        let field = Textarea::new(&self.field)
            .appearance(false)
            .bordered(false)
            .aria_label(cx.text("chat.messageField"))
            .token(|token, _, cx| {
                let paint = cx.paint();
                div()
                    .px(px(2.))
                    .rounded(px(4.))
                    .bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
                    .child(token.token().label().clone())
            })
            .on_paste(move |item, window, cx| {
                view.update(cx, |this, cx| this.paste(item, window, cx))
            });
        let name = if self.thread.is_some() {
            "thread-field"
        } else {
            "field"
        };
        let takes = self.room.allows("shareFiles") && self.editing.is_none();
        let ground = paint.primary_container;
        let boxed = column()
            .relative()
            .p(px(6.))
            .gap(px(2.))
            .border_1()
            .border_color(paint.outline)
            .rounded(px(8.))
            .when(takes, |frame| {
                frame
                    .drag_over::<ExternalPaths>(move |frame, _, _, _| frame.bg(ground))
                    .on_drop(cx.listener(|this, dropped: &ExternalPaths, window, cx| {
                        this.attach(dropped.paths().to_vec(), window, cx);
                    }))
            })
            .children(self.formats.then(|| self.formats(cx)))
            .children(self.attached(window, cx))
            .child(div().relative().w_full().child(field).named(name))
            .children(self.cards(cx))
            .child(self.buttons(cx))
            .children(self.offered(cx))
            .named("composer");
        let emoji = self.emoji.as_ref().map(|(at, picker, _)| {
            let place = anchored().position(*at).snap_to_window_with_margin(px(8.));
            deferred(place.child(picker.clone())).with_priority(2)
        });
        frame
            .key_context(format::CONTEXT)
            .capture_action(cx.listener(|this, _: &MoveUp, _, cx| this.walk(-1, cx)))
            .capture_action(cx.listener(|this, _: &MoveDown, _, cx| this.walk(1, cx)))
            .capture_action(cx.listener(|this, enter: &Enter, window, cx| {
                // Enter goes no further: the field would hand it on, and the system write a line break of its own.
                if !enter.shift {
                    if !this.take(window, cx) {
                        this.submit(window, cx);
                    }
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &IndentInline, window, cx| {
                // Tab goes on to the buttons, as everywhere else.
                if !this.take(window, cx) {
                    window.focus_next(cx);
                }
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &Escape, window, cx| {
                if this.offers.take().is_some() || this.give_up(window, cx) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &Bold, window, cx| this.wrap("*", "*", window, cx)))
            .on_action(cx.listener(|this, _: &Italic, window, cx| this.wrap("_", "_", window, cx)))
            .on_action(cx.listener(|this, _: &Strike, window, cx| this.wrap("~", "~", window, cx)))
            .on_action(cx.listener(|this, _: &Underline, window, cx| {
                this.wrap("[u]", "[/u]", window, cx);
            }))
            .on_action(cx.listener(|this, _: &Bullets, window, cx| {
                this.line(Line::Bullet, window, cx);
            }))
            .on_action(cx.listener(|this, _: &Link, window, cx| this.ask_link(window, cx)))
            .children(self.above(cx))
            .child(boxed)
            .children(emoji)
            .children(self.meeting.then(|| {
                let words = cx.text("chat.meeting");
                let leave = icon_button("no-meeting", "close", cx.text("chat.removeMeeting"));
                let leave = leave.small().on_click(cx.listener(|this, _, _, cx| {
                    this.meeting = false;
                    this.keep(cx);
                    cx.notify();
                }));
                row()
                    .gap(px(4.))
                    .pt(px(6.))
                    .child(chip(words, paint.surface_container, paint.on_surface))
                    .child(leave.named("no-meeting"))
            }))
    }
}
