//! The assistant's page: the conversations on the left, and beside them the one that is open or another of its tools.

use crate::{
    approvals::{self, Approvals},
    briefing::Briefing,
    decks::Decks,
    drawn::WIDTH,
    frame::{Frame, Part, board, board_with, is_member},
    gems::Gems,
    images::Images,
    notebooks::Notebooks,
    research::Research,
    scheduled::Scheduled,
    search::Search,
    talk::{Talk, Talked},
    tasks::{self, Tasks},
    tools::Tools,
};
use gpui::{
    AnyElement, AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window, div, prelude::*, px, uniform_list,
};
use gpui_component::Sizable;
use ows_api::copilot::{
    AgentGet, AgentGetInput, AgentStatus, AgentStatusInput, AgentStatusOutput, SessionList,
    SessionListInput, SessionRemove, SessionRemoveInput, session_list::Session,
};
use ows_ui::{
    Answer, Calls, Loaded, Named, Page, Paints, Route, When, Words, Workspace, open, page,
    parts::{
        column, confirm, quiet, row, side, side_button, side_head, side_row, side_section, symbol,
        toast_problem, waiting_rows,
    },
};
use std::ops::Range;

const PARTS: &[Part] = &[
    Part::new("search", "search", "copilot.search.title", page!(Search)),
    Part::new("tasks", "checklist", "copilot.nav.tasks", board!(Tasks)).for_members(),
    Part::new(
        "approvals",
        "fact_check",
        "copilot.nav.approvals",
        board!(Approvals::default()),
    )
    .for_members(),
    Part::new(
        "scheduled",
        "schedule",
        "copilot.scheduled.title",
        board!(Scheduled),
    )
    .for_members(),
    Part::new("tools", "build", "copilot.own.tools", board!(Tools)),
    Part::new(
        "notebooks",
        "menu_book",
        "copilot.notebooks.title",
        board_with!(Notebooks::new),
    )
    .by_address(),
    Part::new("gems", "psychology", "copilot.bp29.mode.gems", board!(Gems)).by_address(),
    Part::new(
        "research",
        "description",
        "copilot.bp29.mode.research",
        board!(Research),
    )
    .by_address(),
    Part::new(
        "briefing",
        "schedule",
        "copilot.bp29.mode.briefing",
        board!(Briefing),
    )
    .by_address(),
    Part::new(
        "images",
        "image",
        "copilot.bp29.mode.images",
        board_with!(Images::new),
    )
    .by_address(),
    Part::new(
        "decks",
        "slideshow",
        "copilot.bp29.mode.decks",
        board_with!(Decks::new),
    )
    .by_address(),
];

pub struct Copilot {
    talk: Entity<Talk>,
    sessions: Loaded<Vec<Session>>,
    /// The parts beside the conversations.
    frame: Frame,
    /// Whether a conversation is open, and none of the parts.
    talks: bool,
    status: Option<AgentStatusOutput>,
    waiting: usize,
    counted: bool,
    /// The address that brought the words in the field.
    brought: Option<Route>,
    _subscriptions: Vec<Subscription>,
}

/// The settings that were a part of this page before the agent had one, for the links people have kept.
fn moved(route: &Route) -> Option<Route> {
    let to = match route.part(1)? {
        "agent" => "profile",
        "profile" => "instructions",
        "connectors" => "apps",
        "skills" => "skills",
        _ => return None,
    };
    let mut path = vec!["agent".to_owned(), to.to_owned()];
    path.extend(route.path.iter().skip(2).cloned());
    let query = route.query.clone();
    Some(Route { path, query })
}

impl Copilot {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let talk = cx.new(|cx| Talk::new(false, window, cx));
        let welcome = cx.new(|cx| Welcome::new(talk.clone(), cx));
        talk.update(cx, |talk, _| talk.welcome = Some(welcome.into()));
        let told = cx.subscribe(&talk, |this, _, _: &Talked, cx| this.read(cx));
        let changed = cx.follow(&["copilot.run.", "copilot.session."], Self::read);
        let kinds = &["copilot.", "workspace.request."];
        let counts = cx.follow(kinds, Self::count);
        let mut this = Self {
            talk,
            sessions: Loaded::Waiting,
            frame: Frame::new("copilot", PARTS),
            talks: true,
            status: None,
            waiting: 0,
            counted: false,
            brought: None,
            _subscriptions: vec![told, changed, counts],
        };
        this.read(cx);
        this.count(cx);
        this
    }

    /// Reads what the agent does and what waits for the person. What happens while it is read is read once more.
    fn count(&mut self, cx: &mut Context<Self>) {
        if self.counted || !is_member(cx) {
            return;
        }
        self.counted = true;
        cx.work(
            |api| {
                let agent = api.call::<AgentGet>(&AgentGetInput::default())?;
                let status = api.call::<AgentStatus>(&AgentStatusInput::default())?;
                Ok((status, approvals::requests(&api, &agent.id)?.len()))
            },
            |this, answer: Answer<_>, _| {
                this.counted = false;
                if let Ok((status, waiting)) = answer {
                    (this.status, this.waiting) = (Some(status), waiting);
                }
            },
        );
    }

    /// Opens the conversation an address is about, with what it brings: `conversation=<id>` or `new=1`, and what
    /// another app asks about: `prompt=<words>`, `project=<id>`, more than once for several, and `file=<id>`. Nothing
    /// is sent: the person changes the words, and asks.
    fn converse(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let composer = self.talk.read(cx).composer.clone();
        let projects = route.query.iter().filter(|(name, _)| name == "project");
        let projects: Vec<_> = projects.map(|(_, id)| id.clone()).collect();
        let words = route.get("prompt").unwrap_or_default().to_owned();
        let brings = !words.is_empty() || !projects.is_empty();
        // Back at an address whose words are still in the field: the person may have changed them.
        if brings && self.brought.as_ref() == Some(route) && !composer.read(cx).text(cx).is_empty()
        {
            return composer.update(cx, |composer, cx| composer.focus(window, cx));
        }
        self.brought = brings.then(|| route.clone());
        if let Some(session) = route.get("conversation") {
            let session = Some(session.to_owned());
            self.talk
                .update(cx, |talk, cx| talk.show(session, window, cx));
        } else if route.get("new").is_some() || !projects.is_empty() {
            self.talk.update(cx, |talk, cx| talk.show(None, window, cx));
        }
        composer.update(cx, |composer, cx| {
            composer.begin(projects, words, window, cx);
            if let Some(file) = route.get("file") {
                composer.take_file(file, window, cx);
            }
        });
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<SessionList>("", SessionListInput::default(), |this, answer, _| {
            this.sessions.take(answer);
        });
    }

    fn remove(&mut self, session: Session, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity().downgrade();
        let named = [("title", (&session.title).into())];
        confirm(
            cx.text_with("copilot.deleteConversation", &named),
            cx.text("copilot.deleteConversation.lead"),
            cx.text("copilot.delete"),
            true,
            move |window, cx| {
                let id = session.id.clone();
                _ = view.update(cx, |_, cx| {
                    let input = SessionRemoveInput { id: id.clone() };
                    cx.call_in::<SessionRemove>(window, input, move |this, answer, window, cx| {
                        if let Err(error) = answer {
                            return toast_problem(&error, window, cx);
                        }
                        if this.talk.read(cx).session.as_ref() == Some(&id) {
                            this.talk.update(cx, |talk, cx| talk.show(None, window, cx));
                        }
                        this.read(cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    fn history(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let open_now = self.talks.then(|| self.talk.read(cx).session.clone());
        let open_now = open_now.flatten();
        let sessions = self.sessions.ready().map_or(&[][..], Vec::as_slice);
        let rows = range.filter_map(|at| {
            let session = sessions.get(at)?.clone();
            let is_open = open_now.as_ref() == Some(&session.id);
            let named = [("title", (&session.title).into())];
            let label = cx.text_with("copilot.deleteConversation", &named);
            let gone = session.clone();
            let away = side_button(("remove", at), "delete", label, cx)
                .xsmall()
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.remove(gone.clone(), window, cx);
                }));
            let title = session.title.clone();
            let line = side_row(("session", at), is_open, cx)
                .group("session")
                .child(div().flex_1().min_w_0().truncate().child(title.clone()))
                // The time gives way to what can be done with the conversation.
                .child(
                    div()
                        .text_size(px(12.))
                        .flex_none()
                        .opacity(0.8)
                        .group_hover("session", |time| time.opacity(0.))
                        .child(cx.clock().short(session.updated_at as i64)),
                )
                .child(
                    div()
                        .absolute()
                        .right(px(4.))
                        .invisible()
                        .group_hover("session", |away| away.visible())
                        .child(away.named(format!("remove {title}"))),
                )
                .on_click(move |_, window, cx| {
                    let route = Route::of(["copilot"]).with("conversation", &session.id);
                    open(route, window, cx);
                });
            let line = line.named(format!("session {title}"));
            Some(div().w_full().child(line).into_any_element())
        });
        rows.collect()
    }

    fn side(&mut self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let new = side_button("new", "add", cx.text("copilot.newConversation"), cx)
            .on_click(|_, window, cx| open(Route::of(["copilot"]).with("new", "1"), window, cx));
        let list = match &self.sessions {
            Loaded::Waiting => waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.read(cx));
                let retry = side_button("retry", "refresh", cx.text("ui.retry"), cx);
                let line = row().items_start().gap(px(8.)).px(px(16.)).py(px(8.));
                let problem = div().flex_1().min_w_0().text_size(px(13.));
                line.child(problem.child(cx.problem(error)))
                    .child(retry.on_click(again).named("retry"))
                    .into_any_element()
            }
            Loaded::Ready(sessions) => {
                uniform_list("history", sessions.len(), cx.processor(Self::history))
                    .size_full()
                    .into_any_element()
            }
        };
        let running = self
            .status
            .as_ref()
            .map_or(0, |status| status.current.len());
        let parts = self.frame.rows(
            |part| match part {
                "tasks" => running,
                "approvals" => self.waiting,
                _ => 0,
            },
            cx,
        );
        side(cx)
            .child(side_head(cx.text("copilot.name"), new.named("new")))
            .child(column().flex_none().children(parts))
            .child(side_section(cx.text("copilot.history")))
            .child(div().flex_1().min_h_0().child(list))
    }
}

impl Page for Copilot {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(to) = moved(route) {
            return open(to, window, cx);
        }
        self.talks = !self.frame.go(route, window, cx);
        if self.talks {
            self.converse(route, window, cx);
        }
        cx.notify();
    }
}

impl Render for Copilot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = self.frame.view(cx).unwrap_or_else(|| {
            let summary = self.status.as_ref();
            let summary = summary.and_then(|status| tasks::summary(status, cx));
            column()
                .size_full()
                .children(summary)
                .child(div().flex_1().min_h_0().child(self.talk.clone()))
                .into_any_element()
        });
        row()
            .size_full()
            .items_stretch()
            .child(self.side(cx))
            .child(div().flex_1().min_w_0().h_full().child(body))
    }
}

/// What a new conversation begins with: a greeting, and a few things to ask.
struct Welcome {
    talk: Entity<Talk>,
}
impl Welcome {
    fn new(talk: Entity<Talk>, cx: &mut Context<Self>) -> Self {
        cx.observe(&talk, |_, _, cx| cx.notify()).detach();
        Self { talk }
    }
}
impl Render for Welcome {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let name = Workspace::of(cx).me.user.name.clone();
        let first = name.split_whitespace().next().unwrap_or(&name).to_owned();
        let greeting = cx.text_with("copilot.greeting", &[("name", first.into())]);
        let mut asks: Vec<(SharedString, SharedString, bool)> = [
            "copilot.suggest.whatCanYouDo",
            "copilot.suggest.recentFiles",
            "copilot.suggest.newSheet",
        ]
        .map(|id| (cx.text(id), SharedString::default(), true))
        .into();
        let composer = self.talk.read(cx).composer.clone();
        // A skill is named in the field, for the person to say what it is used on.
        asks.extend(composer.read(cx).skills().iter().take(2).map(|skill| {
            let words = format!("@{} ", skill.name);
            (words.into(), skill.description.clone().into(), false)
        }));
        let cards = asks.into_iter().map(|(words, lead, whole)| {
            let talk = self.talk.clone();
            let name = format!("suggest {}", words.trim());
            let said = words.to_string();
            column()
                .id(SharedString::from(name.clone()))
                .relative()
                .w(px(230.))
                .gap(px(6.))
                .p(px(14.))
                .rounded(px(12.))
                .border_1()
                .border_color(paint.outline_variant)
                .cursor_pointer()
                .hover(|card| card.bg(paint.surface_hover))
                .child(
                    symbol(if whole { "lightbulb" } else { "bolt" })
                        .size(px(18.))
                        .text_color(paint.primary),
                )
                .child(div().child(words.clone()))
                .when(!lead.is_empty(), |card| {
                    card.child(quiet(lead, cx).line_clamp(2).text_ellipsis())
                })
                .on_click(move |_, window, cx| {
                    talk.update(cx, |talk, cx| {
                        if whole {
                            talk.say(said.clone(), window, cx);
                        } else {
                            let composer = talk.composer.clone();
                            composer.update(cx, |one, cx| one.write(&said, window, cx));
                        }
                    });
                })
                .named(name)
        });
        let cards: Vec<_> = cards.collect();
        column()
            .size_full()
            .items_center()
            .justify_center()
            .px(px(20.))
            .child(
                column()
                    .relative()
                    .w_full()
                    .max_w(px(WIDTH))
                    .gap(px(24.))
                    .child(
                        div()
                            .text_size(px(28.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(greeting),
                    )
                    .child(
                        row()
                            .items_stretch()
                            .flex_wrap()
                            .gap(px(12.))
                            .children(cards),
                    )
                    .named("welcome"),
            )
    }
}
