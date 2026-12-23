//! One field that finds everything: apps and commands of the client at once, then people, conversations, files and
//! mail of the workspace as the person may read them. Arrow keys choose, Enter opens.

use crate::shell::{Appearance, palettes};
use gpui::{
    App, Context, ElementId, Entity, FontWeight, IntoElement, Render, Role, ScrollHandle,
    SharedString, Subscription, Task, Window, actions, div, prelude::*, px,
};
use gpui_component::{
    WindowExt,
    input::{Input, InputEvent, InputState},
    spinner::Spinner,
};
use ows_api::{contacts, drive, mail};
use ows_client::Api;
use ows_ui::{
    Calls, Entry, Named, Paints, Route, Words, Workspace, open,
    parts::{column, quiet, row, symbol},
    people::person as face,
    texts::Language,
};
use std::{rc::Rc, time::Duration};

actions!(search, [Up, Down]);
const CONTEXT: &str = "Search";
/// How long the person pauses before the workspace is asked.
const PAUSE: Duration = Duration::from_millis(160);
const EACH: usize = 6;

pub fn keys(cx: &mut App) {
    cx.bind_keys([
        gpui::KeyBinding::new("up", Up, Some(CONTEXT)),
        gpui::KeyBinding::new("down", Down, Some(CONTEXT)),
    ]);
}

#[derive(Clone)]
enum Act {
    Go(Route),
    Look(Appearance),
}

#[derive(Clone)]
struct Found {
    group: &'static str,
    title: SharedString,
    lead: SharedString,
    face: Face,
    act: Act,
}
#[derive(Clone)]
enum Face {
    Icon(String),
    Person(String, Option<String>),
}

pub struct Search {
    entries: Rc<Vec<Entry>>,
    input: Entity<InputState>,
    here: Vec<Found>,
    there: Vec<Found>,
    chosen: usize,
    asking: usize,
    turn: usize,
    pause: Option<Task<()>>,
    scroll: ScrollHandle,
    _subscription: Subscription,
}

impl Search {
    pub fn new(entries: Rc<Vec<Entry>>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("shell.find.placeholder");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let _subscription = cx.subscribe_in(
            &input,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => this.typed(cx),
                InputEvent::PressEnter { .. } => this.choose(this.chosen, window, cx),
                _ => {}
            },
        );
        Self {
            entries,
            input,
            here: vec![],
            there: vec![],
            chosen: 0,
            asking: 0,
            turn: 0,
            pause: None,
            scroll: ScrollHandle::new(),
            _subscription,
        }
    }

    pub fn open(this: &Entity<Self>, window: &mut Window, cx: &mut App) {
        this.update(cx, |search, cx| {
            search
                .input
                .update(cx, |input, cx| input.set_value("", window, cx));
            search.typed(cx);
        });
        let view = this.clone();
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .w(px(640.))
                .margin_top(px(72.))
                .close_button(false)
                .p_0()
                .child(view.clone())
        });
        let input = this.read(cx).input.clone();
        input.update(cx, |input, cx| input.focus(window, cx));
    }

    fn typed(&mut self, cx: &mut Context<Self>) {
        let typed = self.input.read(cx).value().trim().to_owned();
        self.turn += 1;
        self.chosen = 0;
        self.here = self.here(&typed, cx);
        self.there.clear();
        self.asking = 0;
        self.pause = None;
        if !typed.is_empty() {
            let turn = self.turn;
            self.asking = 1;
            self.pause = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(PAUSE).await;
                let _ = this.update(cx, |this, cx| {
                    if this.turn == turn {
                        this.asking = 0;
                        this.ask(typed, cx);
                    }
                });
            }));
        }
        cx.notify();
    }

    /// What the client finds by itself.
    fn here(&self, typed: &str, cx: &App) -> Vec<Found> {
        let lower = typed.to_lowercase();
        let fits = |id: &str| {
            Language::ALL
                .iter()
                .any(|language| language.text(id).to_lowercase().contains(&lower))
        };
        let mut found: Vec<Found> = self
            .entries
            .iter()
            .filter(|entry| fits(entry.name))
            .map(|entry| Found {
                group: "shell.find.apps",
                title: cx.text(entry.name),
                lead: SharedString::default(),
                face: Face::Icon(entry.icon.to_owned()),
                act: Act::Go(Route::of([entry.routes[0]])),
            })
            .collect();
        if fits("shell.settings") {
            found.push(Found {
                group: "shell.find.apps",
                title: cx.text("shell.settings"),
                lead: SharedString::default(),
                face: Face::Icon("settings".into()),
                act: Act::Go(Route::of(["settings"])),
            });
        }
        if typed.is_empty() {
            return found;
        }
        let kept = Appearance::kept(&Workspace::of(cx).store);
        for (id, icon, dark) in [
            ("shell.look.light", "light_mode", Some(false)),
            ("shell.look.dark", "dark_mode", Some(true)),
        ] {
            if fits(id) {
                let palette = kept.palette.clone();
                found.push(self.command(cx.text(id), icon, Appearance { palette, dark }));
            }
        }
        for (palette, name) in palettes(cx) {
            if name.to_lowercase().contains(&lower) || palette.contains(&lower) {
                let look = Appearance {
                    palette: palette.into(),
                    dark: kept.dark,
                };
                let title = cx.text_with("shell.find.palette", &[("name", name.as_ref().into())]);
                found.push(self.command(title, "palette", look));
            }
        }
        found
    }
    fn command(&self, title: SharedString, icon: &str, look: Appearance) -> Found {
        Found {
            group: "shell.find.commands",
            title,
            lead: SharedString::default(),
            face: Face::Icon(icon.to_owned()),
            act: Act::Look(look),
        }
    }

    /// What the workspace finds. Each part answers for itself, so a slow one holds up no other.
    fn ask(&mut self, typed: String, cx: &mut Context<Self>) {
        let workspace = Workspace::of(cx);
        let has = |module: &str| workspace.has(module);
        let clock = workspace.clock.clone();
        type Ask = Box<dyn FnOnce(Api) -> Vec<Found> + Send>;
        let mut asks: Vec<Ask> = vec![];
        if has("contacts") {
            let query = typed.clone();
            asks.push(Box::new(move |api| people(&api, query)));
        }
        if has("chat") {
            let (query, clock) = (typed.clone(), clock.clone());
            asks.push(Box::new(move |api| messages(&api, query, &clock)));
        }
        if has("files") || has("drive") {
            let (query, clock) = (typed.clone(), clock.clone());
            asks.push(Box::new(move |api| files(&api, query, &clock)));
        }
        if has("mail") {
            asks.push(Box::new(move |api| mails(&api, typed, &clock)));
        }
        let turn = self.turn;
        self.asking = asks.len();
        for ask in asks {
            cx.work(ask, move |this, found, _| {
                if this.turn == turn {
                    this.asking -= 1;
                    this.there.extend(found);
                    let order = [
                        "shell.find.people",
                        "shell.find.messages",
                        "shell.find.files",
                        "shell.find.mail",
                    ];
                    this.there
                        .sort_by_key(|found| order.iter().position(|group| *group == found.group));
                }
            });
        }
    }

    fn found(&self) -> impl Iterator<Item = &Found> {
        self.here.iter().chain(&self.there)
    }

    fn walk(&mut self, by: isize, cx: &mut Context<Self>) {
        let count = self.found().count();
        if count > 0 {
            self.chosen = self.chosen.saturating_add_signed(by).min(count - 1);
            self.scroll.scroll_to_item(self.chosen);
            cx.notify();
        }
    }

    fn choose(&mut self, at: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(act) = self.found().nth(at).map(|found| found.act.clone()) else {
            return;
        };
        window.close_dialog(cx);
        match act {
            Act::Go(route) => open(route, window, cx),
            Act::Look(look) => {
                look.keep(&Workspace::of(cx).store);
                look.apply(cx);
            }
        }
    }
}

fn people(api: &Api, query: String) -> Vec<Found> {
    let input = contacts::AddressbookSearchInput {
        query: Some(query),
        limit: Some(EACH as i64),
        ..Default::default()
    };
    let Ok(answer) = api.call::<contacts::AddressbookSearch>(&input) else {
        return vec![];
    };
    let found = answer.results.into_iter().map(|person| Found {
        group: "shell.find.people",
        act: Act::Go(Route::of(["contacts", "person", person.id.as_str()])),
        title: person.name.into(),
        lead: person.title.or(person.email).unwrap_or_default().into(),
        face: Face::Person(person.id, person.picture),
    });
    found.collect()
}

/// What a conversation is called: its name, or the people in it.
fn name_of(conversation: &ows_api::chat::conversation_list::Conversation) -> String {
    match &conversation.name {
        Some(name) if !name.is_empty() => name.clone(),
        _ => {
            let names = conversation.people.iter().flatten();
            let names: Vec<_> = names.map(|person| person.name.as_str()).collect();
            names.join(", ")
        }
    }
}

fn messages(api: &Api, query: String, clock: &ows_ui::when::Clock) -> Vec<Found> {
    use ows_api::chat;
    let conversations: Vec<_> = api
        .call::<chat::ConversationList>(&chat::ConversationListInput::default())
        .unwrap_or_default()
        .into_iter()
        .filter_map(ows_api::OrId::whole)
        .collect();
    let lower = query.to_lowercase();
    let named = conversations
        .iter()
        .filter(|conversation| name_of(conversation).to_lowercase().contains(&lower))
        .take(EACH)
        .map(|conversation| Found {
            group: "shell.find.messages",
            title: name_of(conversation).into(),
            lead: conversation.description.clone().unwrap_or_default().into(),
            face: Face::Icon("tag".into()),
            act: Act::Go(Route::of(["chat", "c", conversation.id.as_str()])),
        });
    let mut found: Vec<Found> = named.collect();
    let input = chat::MessageSearchInput {
        query: Some(query),
        limit: Some(EACH as i64),
        ..Default::default()
    };
    if let Ok(answer) = api.call::<chat::MessageSearch>(&input) {
        found.extend(answer.results.into_iter().map(|message| {
            let place = conversations
                .iter()
                .find(|conversation| conversation.id == message.conversation)
                .map(name_of)
                .unwrap_or_default();
            Found {
                group: "shell.find.messages",
                title: message.text.into(),
                lead: format!(
                    "{} · {place} · {}",
                    message.sender.name,
                    clock.short(message.sent_at)
                )
                .into(),
                face: Face::Person(message.sender.id, message.sender.picture),
                act: Act::Go(Route::of([
                    "chat",
                    "c",
                    message.conversation.as_str(),
                    "m",
                    message.id.as_str(),
                ])),
            }
        }));
    }
    found
}

fn files(api: &Api, query: String, clock: &ows_ui::when::Clock) -> Vec<Found> {
    let input = drive::FileSearchInput {
        q: Some(query),
        limit: Some(EACH as i64),
        ..Default::default()
    };
    let Ok(answer) = api.call::<drive::FileSearch>(&input) else {
        return vec![];
    };
    let found = answer.files.into_iter().map(|file| Found {
        group: "shell.find.files",
        lead: clock.long(file.modified_at as i64).into(),
        face: Face::Icon(
            if file.kind == "folder" {
                "folder"
            } else {
                "description"
            }
            .into(),
        ),
        act: Act::Go(Route::of(["file", file.id.as_str()])),
        title: file.name.into(),
    });
    found.collect()
}

fn mails(api: &Api, query: String, clock: &ows_ui::when::Clock) -> Vec<Found> {
    let mailboxes = api
        .call::<mail::MailboxList>(&Default::default())
        .map(|answer| answer.mailboxes)
        .unwrap_or_default();
    let mut found = vec![];
    for mailbox in mailboxes {
        let input = mail::MessageSearchInput {
            mailbox: mailbox.address.clone(),
            text: Some(query.clone()),
            limit: Some(EACH as i64),
            ..Default::default()
        };
        let Ok(answer) = api.call::<mail::MessageSearch>(&input) else {
            continue;
        };
        found.extend(answer.messages.into_iter().map(|message| Found {
            group: "shell.find.mail",
            title: message.subject.into(),
            lead: format!("{} · {}", message.from, clock.short(message.received_at)).into(),
            face: Face::Icon("mail".into()),
            act: Act::Go(Route::of(["mail", "m", message.id.as_str()])),
        }));
    }
    found.truncate(EACH);
    found
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let mut group = "";
        let mut rows = vec![];
        for (at, found) in self
            .found()
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .enumerate()
        {
            let head = (found.group != group).then(|| {
                quiet(cx.text(found.group), cx)
                    .px(px(16.))
                    .pt(px(10.))
                    .pb(px(4.))
            });
            group = found.group;
            let face = match &found.face {
                Face::Icon(icon) => row()
                    .justify_center()
                    .size(px(28.))
                    .child(
                        symbol(icon)
                            .size(px(20.))
                            .text_color(paint.on_surface_variant),
                    )
                    .into_any_element(),
                Face::Person(id, picture) => {
                    face(id, found.title.clone(), picture.clone(), 28., cx).into_any_element()
                }
            };
            let chosen = self.chosen == at;
            rows.push(
                column().children(head).child(
                    row()
                        .id(ElementId::Integer(at as u64))
                        .role(Role::ListBoxOption)
                        .aria_label(found.title.clone())
                        .aria_selected(chosen)
                        .relative()
                        .mx(px(8.))
                        .px(px(8.))
                        .py(px(6.))
                        .gap(px(10.))
                        .rounded(px(6.))
                        .cursor_pointer()
                        .when(chosen, |row| row.bg(paint.surface_container))
                        .child(face)
                        .child(
                            column()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    div()
                                        .truncate()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(found.title.clone()),
                                )
                                .when(!found.lead.is_empty(), |text| {
                                    text.child(quiet(found.lead.clone(), cx).truncate())
                                }),
                        )
                        .named(format!("found {}", found.title))
                        .on_mouse_move(cx.listener(move |this, _, _, cx| {
                            if this.chosen != at {
                                this.chosen = at;
                                cx.notify();
                            }
                        }))
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.choose(at, window, cx)),
                        ),
                ),
            );
        }
        let nothing = rows.is_empty() && self.asking == 0;
        column()
            .key_context(CONTEXT)
            .on_action(cx.listener(|this, _: &Up, _, cx| this.walk(-1, cx)))
            .on_action(cx.listener(|this, _: &Down, _, cx| this.walk(1, cx)))
            .text_color(paint.on_surface)
            .child(
                row()
                    .h(px(52.))
                    .px(px(16.))
                    .gap(px(10.))
                    .border_b_1()
                    .border_color(paint.outline_variant)
                    .child(symbol("search").size(px(20.)))
                    .child(
                        div().flex_1().child(
                            Input::new(&self.input)
                                .appearance(false)
                                .aria_label(cx.text("shell.find")),
                        ),
                    )
                    .when(self.asking > 0, |bar| bar.child(Spinner::new())),
            )
            .child(
                column()
                    .id("results")
                    .role(Role::ListBox)
                    .max_h(px(440.))
                    .pb(px(8.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .children(rows)
                    .when(nothing, |list| {
                        list.child(
                            quiet(cx.text("shell.find.none"), cx)
                                .p(px(24.))
                                .text_center()
                                .named("nothing found"),
                        )
                    }),
            )
            .named("search")
    }
}
