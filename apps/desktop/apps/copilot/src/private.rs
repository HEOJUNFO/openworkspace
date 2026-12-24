//! The conversation with one's own agent: what it told of its own accord, and what is said since. Calls and spoken
//! messages need the microphone and are in the browser.

use crate::{
    drawn::WIDTH,
    notices::{Noticed, Notices},
    sources::{Kind, Source},
    talk::Talk,
};
use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window,
    div, px,
};
use ows_api::copilot::{
    AgentConversationGet, AgentConversationGetInput, AgentConversationGetOutput,
    AgentHighlightsConfigure, AgentHighlightsConfigureInput, SessionRemove, SessionRemoveInput,
};
use ows_ui::{
    Calls, Loaded, Named, Page, Route, Words,
    form::{Choice, Form, ask, choices},
    parts::{
        Ask, column, confirm, failed, heading, icon_button, main_head, row, toast, toast_problem,
        waiting_rows,
    },
    workspace::open_in_browser,
};

const SOURCES: [&str; 3] = ["direct", "mention", "thread"];
const MINUTES: [i64; 4] = [1, 5, 15, 60];

pub struct Private {
    talk: Entity<Talk>,
    notices: Entity<Notices>,
    read: Loaded<AgentConversationGetOutput>,
    _subscriptions: Vec<Subscription>,
}

impl Private {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let talk = cx.new(|cx| Talk::new(true, window, cx));
        let notices = cx.new(|_| Notices::new());
        let answered = cx.subscribe_in(&notices, window, |this, _, said, window, cx| match said {
            Noticed::Answered => this.read(window, cx),
            Noticed::Ask(projects, question) => {
                let projects = projects.iter().map(|project| Source {
                    kind: Kind::Project {
                        id: project.id.clone(),
                        linked_since: None,
                    },
                    name: project.title.clone(),
                    detail: String::new(),
                    icon: "assignment",
                });
                let composer = this.talk.read(cx).composer.clone();
                composer.update(cx, |composer, cx| {
                    composer.ask_about(projects.collect(), question, window, cx);
                });
            }
        });
        let kinds = &["copilot.agent.", "workspace.request."];
        let handle = window.window_handle();
        let changed = cx.follow(kinds, move |this: &mut Self, cx| {
            let view = cx.entity();
            cx.defer(move |cx| {
                _ = handle.update(cx, |_, window, cx| {
                    view.update(cx, |this, cx| this.read(window, cx));
                });
            });
            _ = this;
        });
        let mut this = Self {
            talk,
            notices,
            read: Loaded::Waiting,
            _subscriptions: vec![answered, changed],
        };
        this.read(window, cx);
        this
    }

    fn read(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = AgentConversationGetInput {
            include_notices: Some(true),
        };
        cx.call_in::<AgentConversationGet>(window, input, |this, answer, window, cx| {
            if let Ok(read) = &answer {
                this.notices.update(cx, |notices, cx| {
                    notices.take(read);
                    cx.notify();
                });
                let asked = this.notices.read(cx).asked.is_some();
                let ahead = asked || !read.notices.is_empty();
                let ahead = ahead.then(|| this.notices.clone().into());
                let session = Some(read.session.clone());
                this.talk.update(cx, |talk, cx| {
                    talk.ahead = ahead;
                    talk.show(session, window, cx);
                });
            }
            this.read.take(answer);
            cx.notify();
        });
    }

    fn remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.read.ready().map(|read| read.session.clone()) else {
            return;
        };
        let view = cx.entity();
        confirm(
            cx.text("copilot.private.delete"),
            cx.text("copilot.private.deleteMessage"),
            cx.text("copilot.delete"),
            true,
            move |window, cx| {
                let input = SessionRemoveInput {
                    id: session.clone(),
                };
                view.update(cx, |_, cx| {
                    cx.call_in::<SessionRemove>(window, input, |this, answer, window, cx| {
                        if let Err(error) = answer {
                            return toast_problem(&error, window, cx);
                        }
                        // The conversation keeps its id. What it showed is forgotten first.
                        this.talk.update(cx, |talk, cx| talk.show(None, window, cx));
                        this.read(window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    /// Which messages of Chat the agent points out, and how often.
    fn highlights(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let set = self.read.ready();
        let Some(set) = set.and_then(|read| read.highlight_preferences.clone()) else {
            return;
        };
        let form = Form::new(window, cx, |form| {
            let sources = choices("copilot.highlight.", SOURCES, form.app());
            form.ticks(
                "sources",
                "copilot.highlight.settings",
                set.sources,
                sources,
            );
            let minutes = MINUTES.map(|count| {
                let given = [("count", count.into())];
                let name = form.app().text_with("copilot.highlight.minutes", &given);
                Choice::from((count.to_string(), name))
            });
            let chosen = set.minutes.to_string();
            form.one(
                "minutes",
                "copilot.highlight.frequency",
                &chosen,
                minutes.into(),
            );
        });
        let words = Ask::new(
            cx.text("copilot.highlight.settings"),
            cx.text("copilot.highlight.save"),
        );
        let (view, version) = (cx.entity(), set.version);
        ask(
            words,
            form,
            move |api, given| {
                api.call::<AgentHighlightsConfigure>(&AgentHighlightsConfigureInput {
                    sources: given.many("sources"),
                    minutes: given.whole("minutes").unwrap_or(MINUTES[1]),
                    version,
                })
            },
            move |_, window, cx| {
                toast(cx.text("copilot.highlight.saved"), window, cx);
                view.update(cx, |this, cx| this.read(window, cx));
            },
            window,
            cx,
        );
    }
}

impl Page for Private {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let asked = route.get("notice").map(str::to_owned);
        if asked.is_some() {
            self.talk.update(cx, |talk, cx| talk.show_start(cx));
            // It may have come since the conversation was read.
            self.read(window, cx);
        }
        self.notices.update(cx, |notices, cx| {
            notices.asked = asked;
            cx.notify();
        });
        self.talk
            .read(cx)
            .composer
            .clone()
            .update(cx, |one, cx| one.focus(window, cx));
    }
}

impl Render for Private {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let highlights = self
            .read
            .ready()
            .is_some_and(|read| read.highlight_preferences.is_some());
        let highlights = highlights.then(|| {
            let words = cx.text("copilot.highlight.settings");
            icon_button("highlights", "notifications", words)
                .on_click(cx.listener(|this, _, window, cx| this.highlights(window, cx)))
                .named("highlights")
        });
        let call = icon_button("call", "call", cx.text("copilot.own.call"))
            .on_click(|_, _, cx| open_in_browser(&Route::of(["chat", "agent"]), cx))
            .named("call");
        let remove = icon_button(
            "remove-history",
            "delete",
            cx.text("copilot.private.delete"),
        )
        .on_click(cx.listener(|this, _, window, cx| this.remove(window, cx)))
        .named("remove-history");
        let body = match &self.read {
            Loaded::Waiting => {
                let rows = waiting_rows(5);
                column()
                    .w_full()
                    .max_w(px(WIDTH))
                    .mx_auto()
                    .child(rows)
                    .into_any_element()
            }
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, window, cx| this.read(window, cx));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(_) => self.talk.clone().into_any_element(),
        };
        column()
            .size_full()
            .child(
                main_head(cx)
                    .child(heading(cx.text("copilot.own.talk")).flex_1())
                    .child(
                        row()
                            .flex_none()
                            .gap(px(4.))
                            .children(highlights)
                            .child(call)
                            .child(remove),
                    ),
            )
            .child(div().flex_1().min_h_0().child(body))
    }
}
