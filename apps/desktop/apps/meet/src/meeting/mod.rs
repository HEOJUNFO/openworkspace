//! One meeting, beside the list: what it is, what its host decides, its agenda, and the times it was held.

mod about;
mod agenda;
mod agents;
mod controls;
pub mod guests;
mod history;
mod item;
pub use item::day_text;
mod people;

use crate::page::{
    Go,
    files::FileCards,
    meetings::{hosts, title_of},
    names::Names,
    parts::{is_narrow, tab},
};
pub use agenda::AgendaPane;
use agents::Agents;
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, IntoElement, ParentElement, Render,
    Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::scroll::ScrollableElement;
use guests::{External, GuestLink};
use history::History;
use ows_api::{
    chat::{ConversationList, ConversationListInput, conversation_list::Conversation},
    meet::{
        AgendaGetInput, MeetingGet, MeetingGetInput, MeetingUpdate, MeetingUpdateInput,
        meeting_get::Meeting,
    },
};
use ows_ui::{
    CallError, Calls, Loaded, Named, Paints, Words, Workspace,
    parts::{column, empty, failed, heading, icon_button, main_head, toast_problem, waiting_rows},
    pick::{Chosen, People},
};

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    About,
    Agenda,
    Held,
}

pub struct Detail {
    id: String,
    names: Entity<Names>,
    meeting: Loaded<Meeting>,
    tab: Tab,
    /// People to add, where the meeting is in no calendar that invites them.
    invites: Entity<People>,
    guests: Option<(Entity<GuestLink>, Entity<External>)>,
    agents: Option<Entity<Agents>>,
    agenda: Option<Entity<AgendaPane>>,
    history: Option<(Entity<History>, Subscription)>,
    files: Entity<FileCards>,
    /// The conversations minutes can be posted to, read once the host sees the choice.
    conversations: Loaded<Vec<Conversation>>,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<Go> for Detail {}

impl Detail {
    pub fn new(
        id: String,
        names: Entity<Names>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.text("meet.people.add");
        let me = Workspace::of(cx).me.user.id.clone();
        let invites = cx.new(|cx| People::new(search, window, cx).without([me]));
        let subscriptions = vec![
            cx.observe(&names, |_, _, cx| cx.notify()),
            cx.subscribe_in(&invites, window, |this, _, _: &Chosen, window, cx| {
                this.invite(window, cx);
            }),
            cx.follow(
                &[
                    "meet.meeting.",
                    "meet.host.",
                    "meet.external.",
                    "meet.attendee.",
                    "rtc.call.",
                ],
                Self::read,
            ),
        ];
        let mut this = Self {
            id,
            names,
            meeting: Loaded::Waiting,
            tab: Tab::About,
            invites,
            guests: None,
            agents: None,
            agenda: None,
            history: None,
            files: cx.new(|_| FileCards::new("meet.files.title")),
            conversations: Loaded::Waiting,
            _subscriptions: subscriptions,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = MeetingGetInput {
            meeting: Some(self.id.clone()),
            lobby: Some(true),
            ..Default::default()
        };
        cx.read::<MeetingGet>(&self.id.clone(), input, |this, answer, cx| {
            this.meeting.take(answer.map(|answer| answer.meeting));
            this.taken(cx);
        });
    }

    /// Hands what was read to the parts that show it.
    fn taken(&mut self, cx: &mut Context<Self>) {
        let Some(meeting) = self.meeting.ready().cloned() else {
            return;
        };
        let people = [&meeting.cohosts, &meeting.invitees].into_iter().flatten();
        let people: Vec<_> = people.chain(&meeting.host.id).cloned().collect();
        let known = people.clone();
        self.names.update(cx, |names, cx| names.want(people, cx));
        self.invites
            .update(cx, |invites, _| invites.leave_out(known));
        self.files.update(cx, |files, cx| {
            files.show(meeting.files.clone().unwrap_or_default(), cx);
        });
        if let Some((link, external)) = &self.guests {
            link.update(cx, |link, cx| link.take(&meeting, cx));
            external.update(cx, |external, cx| external.take(&meeting, cx));
        }
        if let Some(agents) = &self.agents {
            agents.update(cx, |agents, cx| agents.take(&meeting, cx));
        }
        if let Some(agenda) = &self.agenda {
            agenda.update(cx, |agenda, cx| {
                agenda.runs(meeting.call.is_some(), hosts(&meeting), cx);
            });
        }
        if hosts(&meeting) && Workspace::of(cx).has("chat") && self.conversations.ready().is_none()
        {
            let input = ConversationListInput::default();
            cx.read::<ConversationList>("", input, |this, answer, _| {
                this.conversations.take(answer.map(|answer| {
                    let whole = answer.into_iter().filter_map(ows_api::OrId::whole);
                    whole.filter(|one| one.encrypted != Some(true)).collect()
                }));
            });
        }
        cx.notify();
    }

    /// Changes something about the meeting, and shows what the server made of it.
    fn change(
        &mut self,
        make: impl FnOnce(&mut MeetingUpdateInput),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut input = MeetingUpdateInput {
            meeting: self.id.clone(),
            ..Default::default()
        };
        make(&mut input);
        cx.call_in::<MeetingUpdate>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => this.changed(answer.meeting, cx),
            Err(error) => {
                toast_problem(&error, window, cx);
                this.read(cx);
            }
        });
    }

    /// Takes a meeting an answer carried. It says nothing about who is there now, which stays as it was read.
    fn changed(&mut self, mut meeting: Meeting, cx: &mut Context<Self>) {
        if let Some(known) = self.meeting.ready() {
            meeting.lobby = meeting.lobby.or(known.lobby.clone());
        }
        self.meeting = Loaded::Ready(meeting);
        self.taken(cx);
    }

    /// Makes what the open tab shows, the first time it is shown.
    fn prepare(&mut self, meeting: &Meeting, window: &mut Window, cx: &mut Context<Self>) {
        let (host, runs) = (hosts(meeting), meeting.call.is_some());
        let (id, names) = (self.id.clone(), self.names.clone());
        match self.tab {
            Tab::Agenda if self.agenda.is_none() => {
                let of = AgendaGetInput {
                    meeting: Some(id),
                    call: None,
                };
                self.agenda = Some(cx.new(|cx| AgendaPane::new(of, host, runs, names, window, cx)));
            }
            Tab::Held if self.history.is_none() => {
                let history = cx.new(|cx| History::new(id, cx));
                let heard = cx.subscribe(&history, |_, _, go: &Go, cx| cx.emit(go.clone()));
                self.history = Some((history, heard));
            }
            _ => {}
        }
    }

    fn draw_tabs(&self, cx: &mut Context<Self>) -> Div {
        let tabs = [
            (Tab::About, "about", "meet.detail.about"),
            (Tab::Agenda, "agenda", "meet.panel.agenda"),
            (Tab::Held, "held", "meet.detail.held"),
        ];
        let tabs = tabs.map(|(one, id, label)| {
            tab(id, cx.text(label), self.tab == one, cx).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.tab = one;
                    cx.notify();
                },
            ))
        });
        gpui::div()
            .flex()
            .flex_none()
            .px(px(6.))
            .border_b_1()
            .border_color(cx.paint().outline_variant)
            .children(tabs)
    }

    fn draw_body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let meeting = match &self.meeting {
            Loaded::Waiting => return waiting_rows(6).into_any_element(),
            Loaded::Failed(CallError::Refused(refused)) if refused.code == "not_found" => {
                let gone = cx.text("meet.detail.gone");
                let gone = empty("link_off", gone, None, cx).relative();
                return gone.named("gone").into_any_element();
            }
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.read(cx));
                return failed(error, again, cx).into_any_element();
            }
            Loaded::Ready(meeting) => meeting.clone(),
        };
        self.prepare(&meeting, window, cx);
        let body = match self.tab {
            Tab::About => self.draw_about(&meeting, window, cx).into_any_element(),
            Tab::Agenda => div().children(self.agenda.clone()).into_any_element(),
            Tab::Held => {
                let history = self.history.as_ref().map(|(history, _)| history.clone());
                div().children(history).into_any_element()
            }
        };
        column()
            .size_full()
            .overflow_y_scrollbar()
            .p(px(16.))
            .child(body)
            .into_any_element()
    }
}

impl Render for Detail {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = self
            .meeting
            .ready()
            .map(|meeting| title_of(meeting, cx))
            .unwrap_or_default();
        let whole = is_narrow(window);
        column()
            .relative()
            .when(whole, |pane| pane.flex_1().min_w_0())
            .when(!whole, |pane| pane.w(px(400.)).flex_none())
            .h_full()
            .border_l_1()
            .border_color(cx.paint().outline_variant)
            .child(
                main_head(cx)
                    .child(div().flex_1().min_w_0().child(heading(title).truncate()))
                    .child(
                        icon_button("close", "close", cx.text("ui.close"))
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(Go::Back)))
                            .named("close-detail"),
                    ),
            )
            .children((!matches!(self.meeting, Loaded::Failed(_))).then(|| self.draw_tabs(cx)))
            .child(div().flex_1().min_h_0().child(self.draw_body(window, cx)))
            .named("detail")
    }
}
