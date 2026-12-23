//! What waits for the managers of a space: people who ask to come in, what the agent proposes, what it flagged, and who
//! has not been there for long. A manager decides each.

use super::{draft::title, small};
use gpui::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement, Render, SharedString, Styled,
    Subscription, Window, div, px,
};
use ows_api::chat;
use ows_ui::{
    Calls, Paints, Words,
    parts::{chip, column, quiet, row, toast_problem},
    people::person,
};
use serde::Deserialize;
use serde_json::{Value, json};

/// A request of the workspace, as far as it is shown here.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Request {
    id: String,
    kind: String,
    asker: Asker,
    capability: Option<String>,
    action: Option<String>,
    resource: Option<Thing>,
    message: Option<String>,
    deciders: Vec<Thing>,
    shown: Shown,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Asker {
    id: String,
    name: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Thing {
    r#type: Option<String>,
    id: Option<String>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Shown {
    advice: Option<Advice>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
struct Advice {
    agent: String,
    summary: String,
}
impl Request {
    fn joins(&self) -> bool {
        self.kind == "access" && self.action.as_deref() == Some("join")
    }
    /// It is about this conversation, and one of the kinds decided here.
    fn is_of(&self, room: &str) -> bool {
        let here = |thing: &Thing| {
            thing.r#type.as_deref() == Some("chat.conversation")
                && thing.id.as_deref() == Some(room)
        };
        let pins = matches!(
            self.capability.as_deref(),
            Some("chat.message.pin" | "chat.message.unpin")
        );
        (self.joins() && self.resource.as_ref().is_some_and(here))
            || (self.kind == "confirmation" && pins && self.deciders.iter().any(here))
    }
}

pub struct Watch {
    room: String,
    /// The agent has the duty of housekeeping, without which nobody is looked for.
    pub keeps: bool,
    requests: Vec<Request>,
    flags: Vec<chat::flag_list::Flag>,
    days: i64,
    away: Vec<chat::inactive_list::Proposal>,
    busy: bool,
    _follows: Subscription,
}
impl Watch {
    pub fn new(room: String, cx: &mut Context<Self>) -> Self {
        let follows = cx.follow(
            &["chat.agent.", "chat.member.", "workspace.request."],
            Self::read,
        );
        let mut this = Self {
            room,
            keeps: false,
            requests: vec![],
            flags: vec![],
            days: 90,
            away: vec![],
            busy: false,
            _follows: follows,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let flags = chat::FlagListInput {
            conversation: self.room.clone(),
        };
        cx.call::<chat::FlagList>(flags, |this, answer, cx| {
            let flags = answer.map(|found| found.flags).unwrap_or_default();
            this.flags = flags
                .into_iter()
                .filter(|flag| flag.state == "open")
                .collect();
            cx.notify();
        });
        let away = chat::InactiveListInput {
            conversation: self.room.clone(),
        };
        cx.call::<chat::InactiveList>(away, |this, answer, cx| {
            if let Ok(found) = answer {
                this.days = found.threshold_days;
                let open = found.proposals.into_iter();
                this.away = open.filter(|one| one.state == "proposed").collect();
            }
            cx.notify();
        });
        let input = json!({ "role": "decider", "states": ["waiting"], "limit": 50 });
        cx.work(
            move |api| api.call_value("workspace.request.list", &input),
            |this, answer, cx| {
                let all: Vec<Request> =
                    Vec::deserialize(answer.unwrap_or_default()).unwrap_or_default();
                let here = all.into_iter().filter(|one| one.is_of(&this.room));
                this.requests = here.collect();
                cx.notify();
            },
        );
    }
    fn act(&mut self, name: &'static str, input: Value, window: &Window, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.busy, true) {
            return;
        }
        cx.work_in(
            window,
            move |api| api.call_value(name, &input),
            |this, answer, window, cx| {
                this.busy = false;
                match answer {
                    Ok(_) => this.read(cx),
                    Err(error) => toast_problem(&error, window, cx),
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    /// The two answers to what waits: each names what it is for the tour, its label, and what it sends.
    fn answers(
        &self,
        answers: [(String, &str, Value); 2],
        capability: &'static str,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let answers = answers.into_iter().map(|(name, label, input)| {
            small(
                name,
                label,
                self.busy,
                cx,
                move |this: &mut Self, window, cx| {
                    this.act(capability, input.clone(), window, cx);
                },
            )
        });
        answers.collect()
    }
    fn requests(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let requests = self.requests.iter().map(|request| {
            let name = &request.asker.name;
            let lead = if request.joins() {
                cx.text_with("chat.governance.joinFrom", &[("name", name.into())])
            } else if request.capability.as_deref() == Some("chat.message.pin") {
                cx.text("chat.governance.pinProposal")
            } else {
                cx.text("chat.governance.unpinProposal")
            };
            let face = person(&request.asker.id, name.clone(), None::<String>, 24., cx);
            let advice = request.shown.advice.as_ref().map(|advice| {
                let paint = cx.paint();
                let by = [("agent", (&advice.agent).into())];
                let by = cx.text_with("chat.governance.adviceBy", &by);
                column()
                    .gap(px(4.))
                    .child(div().flex().child(chip(
                        by,
                        paint.surface_container_high,
                        paint.on_surface_variant,
                    )))
                    .child(quiet(advice.summary.clone(), cx))
            });
            let decide = |what: &str| json!({ "id": request.id, "decision": what });
            let answers = [
                (
                    format!("approve {name}"),
                    "chat.governance.approve",
                    decide("approve"),
                ),
                (
                    format!("decline {name}"),
                    "chat.governance.decline",
                    decide("decline"),
                ),
            ];
            let words = column()
                .child(lead)
                .children(request.message.clone().map(|words| quiet(words, cx)))
                .children(advice);
            line(Some(face.into_any_element()), words)
                .children(self.answers(answers, "workspace.request.decide", cx))
                .into_any_element()
        });
        requests.collect()
    }
    fn flags(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let flags = self.flags.iter().map(|flag| {
            let rule = [("rule", (&flag.rule).into())];
            let words = column()
                .child(cx.text_with("chat.governance.flagRule", &rule))
                .children(flag.message_text.clone())
                .child(quiet(flag.reason.clone(), cx));
            let action =
                |what: &str| json!({ "conversation": self.room, "flag": flag.id, "action": what });
            let answers = [
                (
                    format!("acknowledge {}", flag.rule),
                    "chat.governance.acknowledge",
                    action("acknowledge"),
                ),
                (
                    format!("dismiss {}", flag.rule),
                    "chat.governance.dismiss",
                    action("dismiss"),
                ),
            ];
            line(None, words)
                .children(self.answers(answers, "chat.flag.resolve", cx))
                .into_any_element()
        });
        flags.collect()
    }
    fn away(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let away = self.away.iter().map(|one| {
            let days = [("days", one.inactive_days.into())];
            let words = column()
                .child(one.name.clone())
                .child(quiet(cx.text_with("chat.governance.inactiveFor", &days), cx));
            let decide = |what: &str| {
                json!({ "conversation": self.room, "proposal": one.id, "decision": what })
            };
            let answers = [
                (
                    format!("remove-away {}", one.name),
                    "chat.governance.removeMember",
                    decide("remove"),
                ),
                (
                    format!("keep-away {}", one.name),
                    "chat.governance.dismiss",
                    decide("dismiss"),
                ),
            ];
            let face = person(&one.user, one.name.clone(), None::<String>, 24., cx);
            line(Some(face.into_any_element()), words)
                .children(self.answers(answers, "chat.inactive.decide", cx))
                .into_any_element()
        });
        away.collect()
    }
}

fn line(face: Option<AnyElement>, words: gpui::Div) -> gpui::Div {
    row()
        .gap(px(8.))
        .children(face)
        .child(words.flex_1().min_w_0())
}
/// One of the three lists, with what is said where nothing waits.
fn list(name: SharedString, none: &str, lines: Vec<AnyElement>, cx: &App) -> gpui::Div {
    let none = lines.is_empty().then(|| quiet(cx.text(none), cx));
    column()
        .gap(px(6.))
        .child(div().font_weight(FontWeight::MEDIUM).child(name))
        .children(lines)
        .children(none)
}

impl Render for Watch {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let requests = self.requests(cx);
        let flags = self.flags(cx);
        let away = self.away(cx);
        let input = json!({ "conversation": self.room });
        let scan = small(
            "scan-away".into(),
            "chat.governance.scanInactive",
            self.busy || !self.keeps,
            cx,
            move |this: &mut Self, window, cx| {
                this.act("chat.inactive.scan", input.clone(), window, cx);
            },
        );
        let days = [("days", self.days.into())];
        let days = cx.text_with("chat.governance.inactive", &days);
        let why = (!self.keeps).then(|| quiet(cx.text("chat.governance.needsHousekeeping"), cx));
        column()
            .gap(px(12.))
            .child(title("chat.governance.title", cx))
            .child(quiet(cx.text("chat.governance.means"), cx))
            .child(list(
                cx.text("chat.governance.proposals"),
                "chat.governance.noProposals",
                requests,
                cx,
            ))
            .child(list(
                cx.text("chat.governance.flags"),
                "chat.governance.noFlags",
                flags,
                cx,
            ))
            .child(list(days, "chat.governance.noInactive", away, cx))
            .child(div().flex().child(scan))
            .children(why)
    }
}
