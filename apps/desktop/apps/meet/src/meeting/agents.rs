//! Agents at a meeting: the host's own that hosts it for them, and an invited person's own that goes in their place.

use crate::page::parts::{note, section, trouble};
use gpui::{
    AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, SharedString, Styled,
    Subscription, Window, div, px,
};
use gpui_component::{
    Disableable,
    button::Button,
    input::{Textarea, TextareaState},
};
use ows_api::meet::{
    AgentAppoint, AgentAppointInput, AgentGet, AgentGetInput, AgentGetOutput, AgentStop,
    AgentStopInput, AttendeeAgentSet, AttendeeAgentSetInput, meeting_get::Meeting,
};
use ows_ui::{
    Calls, Named, Paints, Words, Workspace,
    parts::{chip, column, field, quiet, row, toast_problem},
};

/// The longest update an agent reads out for its person.
const LONGEST: usize = 1000;

pub struct Agents {
    meeting: Meeting,
    hosting: Option<AgentGetOutput>,
    update: Entity<TextareaState>,
    busy: bool,
    _followed: Subscription,
}

impl Agents {
    pub fn new(meeting: &Meeting, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("meet.detail.updateHint");
        let me = Workspace::of(cx).me.user.id.clone();
        let said = plan_of(meeting, &me).and_then(|(_, update)| update);
        let update = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 6)
                .placeholder(hint)
                .default_value(said.unwrap_or_default())
        });
        let mut this = Self {
            meeting: meeting.clone(),
            hosting: None,
            update,
            busy: false,
            _followed: cx.follow(&["meet.agent.", "meet.listening."], Self::read),
        };
        this.read(cx);
        this
    }

    pub fn take(&mut self, meeting: &Meeting, cx: &mut Context<Self>) {
        self.meeting = meeting.clone();
        cx.notify();
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = AgentGetInput {
            meeting: Some(self.meeting.id.clone()),
            call: None,
        };
        // Whoever may not know who hosts gets no answer, and then nothing is said about it.
        cx.read::<AgentGet>(&self.meeting.id.clone(), input, |this, answer, _| {
            this.hosting = answer.ok()
        });
    }

    fn appoint(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = true;
        let input = AgentAppointInput {
            meeting: Some(self.meeting.id.clone()),
            ..Default::default()
        };
        cx.call_in::<AgentAppoint>(window, input, |this, answer, window, cx| {
            this.busy = false;
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.read(cx);
        });
        cx.notify();
    }

    fn stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = AgentStopInput {
            meeting: Some(self.meeting.id.clone()),
            ..Default::default()
        };
        cx.call_in::<AgentStop>(window, input, |this, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.read(cx);
        });
    }

    fn attend(&mut self, enabled: bool, window: &mut Window, cx: &mut Context<Self>) {
        let update = self.update.read(cx).value().trim().to_owned();
        self.busy = true;
        let input = AttendeeAgentSetInput {
            meeting: Some(self.meeting.id.clone()),
            call: None,
            enabled,
            update: enabled.then(|| update.chars().take(LONGEST).collect()),
        };
        cx.call_in::<AttendeeAgentSet>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    let agents = this.meeting.attending_agents.get_or_insert_default();
                    agents.retain(|one| one.person != answer.attending.person);
                    agents.push(answer.attending);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }

    fn mark(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        chip(
            cx.text("meet.hosting.mark"),
            paint.tertiary_container,
            paint.on_surface,
        )
    }

    /// The agent that hosts for its person, or the offer to let it.
    fn draw_hosting(&self, cx: &mut Context<Self>) -> Option<Div> {
        let hosting = self.hosting.as_ref()?;
        let reason = hosting.appoint.as_ref().and_then(|it| it.reason.clone());
        let not_mine = ["not_host", "not_meeting", "agent"];
        let mine = !not_mine.contains(&reason.as_deref().unwrap_or_default());
        let waits = hosting.waiting == Some(true);
        if hosting.delegation.is_some() || waits {
            let text = match &hosting.participant {
                Some(agent) => {
                    let name = [("name", (&agent.user.name).into())];
                    cx.text_with("meet.hosting.lobbyHosting", &name)
                }
                None => {
                    let host = self.meeting.host.name.clone().unwrap_or_default();
                    cx.text_with("meet.hosting.lobbyWaiting", &[("host", host.into())])
                }
            };
            let stops = (waits && mine).then(|| {
                Button::new("stop-agent")
                    .outline()
                    .label(cx.text("meet.hosting.cancel"))
                    .on_click(cx.listener(|this, _, window, cx| this.stop(window, cx)))
                    .named("stop-agent")
            });
            return Some(
                column()
                    .gap(px(8.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(self.mark(cx))
                            .child(div().flex_1().min_w_0().child(text)),
                    )
                    .children(stops),
            );
        }
        if !mine {
            return None;
        }
        let refused = hosting.appoint.as_ref().filter(|it| !it.allowed).map(|it| {
            let reason = it.reason.as_deref().unwrap_or_default();
            let known = REFUSALS.contains(&reason);
            match &it.message {
                _ if known => cx.text(&format!("meet.hosting.refusal.{reason}")),
                Some(message) => message.clone().into(),
                None => cx.text("meet.hosting.refusal.not_installed"),
            }
        });
        let lead: SharedString = cx.text("meet.hosting.lobbyLine");
        Some(
            column()
                .gap(px(8.))
                .child(
                    row()
                        .gap(px(8.))
                        .child(self.mark(cx))
                        .child(cx.text("meet.hosting.lobbyTitle")),
                )
                .child(quiet(refused.clone().unwrap_or(lead), cx))
                .child(
                    div().flex().child(
                        Button::new("appoint")
                            .outline()
                            .label(cx.text("meet.hosting.lobbyAppoint"))
                            .loading(self.busy)
                            .disabled(refused.is_some())
                            .on_click(cx.listener(|this, _, window, cx| this.appoint(window, cx)))
                            .named("appoint"),
                    ),
                ),
        )
    }

    /// Sending one's own agent, for whoever is asked to the meeting and does not host it.
    fn draw_attending(&self, cx: &mut Context<Self>) -> Option<Div> {
        let me = &Workspace::of(cx).me;
        let role = me.workspace.as_ref().map(|one| one.role.as_str());
        let guest = role == Some("guest");
        let asked = matches!(self.meeting.you.as_str(), "invited" | "cohost");
        if self.meeting.you == "host" || !(asked || guest) {
            return None;
        }
        let refused = if guest {
            Some("meet.attend.guestDisabled")
        } else if !self.meeting.allow_attending_agents {
            Some("meet.attend.hostDisabled")
        } else {
            None
        };
        let goes = plan_of(&self.meeting, &me.user.id).is_some();
        let head = row()
            .gap(px(8.))
            .child(self.mark(cx))
            .child(cx.text("meet.attend.lobbyTitle"));
        if let Some(refused) = refused {
            return Some(column().gap(px(8.)).child(head).child(note(
                "info",
                cx.text(refused),
                cx,
            )));
        }
        let long = self.update.read(cx).value().chars().count() > LONGEST;
        let label = if goes {
            "meet.attend.save"
        } else {
            "meet.attend.send"
        };
        let cancels = goes.then(|| {
            Button::new("cancel-agent")
                .outline()
                .label(cx.text("meet.attend.cancel"))
                .on_click(cx.listener(|this, _, window, cx| this.attend(false, window, cx)))
                .named("cancel-agent")
        });
        Some(
            column()
                .gap(px(8.))
                .child(head)
                .child(quiet(cx.text("meet.attend.lobbyLine"), cx))
                .child(field(
                    cx.text("meet.attend.updateLabel"),
                    div()
                        .relative()
                        .child(Textarea::new(&self.update))
                        .named("agent-update"),
                    cx,
                ))
                .children(long.then(|| trouble(cx.text("meet.detail.updateLong"), cx)))
                .child(
                    row()
                        .gap(px(8.))
                        .child(
                            Button::new("send-agent")
                                .outline()
                                .label(cx.text(label))
                                .loading(self.busy)
                                .disabled(long)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.attend(true, window, cx);
                                }))
                                .named("send-agent"),
                        )
                        .children(cancels),
                ),
        )
    }

    fn draw_planned(&self, cx: &mut Context<Self>) -> Option<Div> {
        let agents = self.meeting.attending_agents.as_ref()?;
        let planned: Vec<_> = agents
            .iter()
            .filter(|one| one.enabled)
            .map(|one| {
                // The server's label of the two is in its own language.
                let person = one.person_name.as_ref().unwrap_or(&one.person);
                let named = one.agent_name.as_ref().unwrap_or(person);
                let whose = [("name", person.into())];
                row()
                    .gap(px(8.))
                    .child(self.mark(cx))
                    .child(div().min_w_0().truncate().child(named.clone()))
                    .child(quiet(cx.text_with("meet.hosting.attendingFor", &whose), cx))
            })
            .collect();
        (!planned.is_empty()).then(|| {
            field(
                cx.text("meet.attend.plannedHeading"),
                column().gap(px(6.)).children(planned),
                cx,
            )
        })
    }
}

/// Why an agent is not appointed, as the server names it.
const REFUSALS: [&str; 10] = [
    "not_host",
    "not_meeting",
    "organization",
    "no_media",
    "not_installed",
    "no_agent",
    "agent_paused",
    "another_agent",
    "agent",
    "not_in_person",
];

/// Whether someone's agent goes in their place, and with what to say.
fn plan_of(meeting: &Meeting, person: &str) -> Option<(String, Option<String>)> {
    let agents = meeting.attending_agents.as_ref()?;
    let mine = agents
        .iter()
        .find(|one| one.person == person && one.enabled)?;
    Some((mine.person.clone(), mine.update.clone()))
}

impl Render for Agents {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !Workspace::of(cx).has("copilot") {
            return div();
        }
        let parts = [
            self.draw_hosting(cx),
            self.draw_planned(cx),
            self.draw_attending(cx),
        ];
        let parts: Vec<_> = parts.into_iter().flatten().collect();
        if parts.is_empty() {
            return div();
        }
        column()
            .gap(px(12.))
            .child(section(cx.text("meet.detail.agents")))
            .children(parts)
    }
}
