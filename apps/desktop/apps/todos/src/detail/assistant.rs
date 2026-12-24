//! What the person's own agent does for a to-do: it finds a time for it by the person's rules, confirms what came out of
//! a meeting, and drafts a document, which the person then reviews. The page's is `TaskAssistant` of
//! `modules/calendar/client`.

use super::Detail;
use crate::rules::{MEETING, PLAN};
use gpui::{Context, Div, FontWeight, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Textarea, TextareaState},
};
use jiff::Timestamp;
use ows_api::{
    Capability,
    copilot::{AgentGet, AgentGetInput},
    todos::{
        ItemDelegate, ItemDelegateInput, ItemGet, ItemGetInput, ItemReview, ItemReviewInput,
        RulesAccept, RulesAcceptInput, RulesSuggest, RulesSuggestInput, RulesUndo, RulesUndoInput,
        item_list::{Item, RuleChange},
        rules_suggest::Proposal,
    },
};
use ows_ui::{
    Calls, Named, Route, When, Words, Workspace, open,
    parts::{Ask, column, quiet, row, symbol},
    people::{Face, agent},
};

/// What a rule offers for the to-do, once the person asked.
pub(super) enum Offer {
    Asked,
    Nothing,
    Failed,
    Found(Proposal),
}

fn changes(item: &Item) -> &[RuleChange] {
    item.rule_changes.as_deref().unwrap_or_default()
}

/// The rule that can say something about a to-do. Whether it does, and may, the workspace decides when it is asked.
fn rule_for(item: &Item) -> Option<&'static str> {
    if item.due.is_none() || item.assigned_to.is_some() || item.parent.is_some() {
        return None;
    }
    let from = item.source.as_ref().map(|source| source.r#type.as_str());
    let same = item.source_changed != Some(true);
    let by_rule = changes(item).iter().any(|change| change.rule == PLAN);
    match item.state.as_str() {
        "pending" if from == Some("minutes.summary") && same => Some(MEETING),
        "open" if item.planned.is_none() || by_rule => Some(PLAN),
        _ => None,
    }
}

impl Detail {
    /// Who would do it. Asking for the agent makes it, for a person who has none yet.
    pub(super) fn meet_agent(&mut self, cx: &mut Context<Self>) {
        let workspace = Workspace::of(cx);
        if self.item.owner.id != workspace.me.user.id || !workspace.has("copilot") {
            return;
        }
        cx.read::<AgentGet>("", AgentGetInput::default(), |this, answer, _| {
            if let Ok(agent) = answer {
                this.agent = Some(agent);
            }
        });
    }

    fn ask_rule(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.offer = Some(Offer::Asked);
        let version = self.item.version;
        let input = RulesSuggestInput {
            item: self.item.id.clone(),
        };
        cx.call_in::<RulesSuggest>(window, input, move |this, answer, _, cx| {
            // The to-do changed meanwhile, and what was offered for it no longer holds.
            if this.item.version != version || !matches!(this.offer, Some(Offer::Asked)) {
                return;
            }
            this.offer = Some(match answer {
                Ok(answer) => answer.proposal.map_or(Offer::Nothing, Offer::Found),
                Err(_) => Offer::Failed,
            });
            this.scroll.scroll_to_bottom();
            cx.notify();
        });
        self.scroll.scroll_to_bottom();
        cx.notify();
    }

    /// Lets a rule change the to-do, or takes such a change back, and shows the to-do as it is then.
    fn by_rule<C: Capability>(&mut self, input: C::Input, window: &Window, cx: &mut Context<Self>)
    where
        C::Input: Send + 'static,
    {
        self.busy = true;
        let item = ItemGetInput {
            item: self.item.id.clone(),
            time_zone: self.zone(cx),
        };
        cx.work_in(
            window,
            move |api| {
                api.call::<C>(&input)?;
                api.call::<ItemGet>(&item)
            },
            |this, answer, window, cx| {
                this.busy = false;
                this.took(answer, Some("todos.ruleUpdated"), window, cx);
                cx.notify();
            },
        );
        cx.notify();
    }
    fn accept_offer(&mut self, offer: Proposal, window: &Window, cx: &mut Context<Self>) {
        let input = RulesAcceptInput {
            item: offer.item,
            expected_version: offer.expected_version,
            rule: offer.rule,
            start: offer.start,
            end: offer.end,
        };
        self.by_rule::<RulesAccept>(input, window, cx);
    }
    fn undo_rule(&mut self, rule: String, window: &Window, cx: &mut Context<Self>) {
        let input = RulesUndoInput {
            item: self.item.id.clone(),
            expected_version: self.item.version,
            rule: Some(rule),
        };
        self.by_rule::<RulesUndo>(input, window, cx);
    }

    /// Asks the person's own agent for a draft, or for a change to the one it made.
    fn ask_draft(&mut self, revise: bool, window: &mut Window, cx: &mut Context<Self>) {
        let (title, action, hint) = if revise {
            ("todos.revise", "todos.revise", "todos.feedback")
        } else {
            ("todos.draft", "todos.askDraft", "todos.instruction")
        };
        let hint = cx.text(hint);
        let words = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 8)
                .placeholder(hint)
        });
        let (shown, this) = (words.clone(), cx.entity());
        Ask::new(cx.text(title), cx.text(action)).open(
            move |_, _| Textarea::new(&shown).into_any_element(),
            move |window, cx| {
                let words = words.read(cx).value().trim().to_owned();
                if revise && words.is_empty() {
                    return false;
                }
                this.update(cx, |this, cx| {
                    if revise {
                        return this.review("revise", Some(words), window, cx);
                    }
                    let input = ItemDelegateInput {
                        item: this.item.id.clone(),
                        expected_version: this.item.version,
                        instruction: (!words.is_empty()).then_some(words),
                    };
                    cx.call_in::<ItemDelegate>(window, input, |this, answer, window, cx| {
                        this.took(answer, None, window, cx);
                    });
                });
                true
            },
            window,
            cx,
        );
    }
    fn review(
        &mut self,
        decision: &str,
        feedback: Option<String>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let input = ItemReviewInput {
            item: self.item.id.clone(),
            expected_version: self.item.version,
            decision: decision.into(),
            feedback,
        };
        cx.call_in::<ItemReview>(window, input, |this, answer, window, cx| {
            this.took(answer, None, window, cx);
        });
    }

    /// The agent's part of the to-do, or none where it has nothing to do with it.
    pub(super) fn draw_assistant(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.item.owner.id != Workspace::of(cx).me.user.id {
            return None;
        }
        let active = self.agent.as_ref().filter(|agent| agent.state == "active");
        let rule = rule_for(&self.item).filter(|_| active.is_some());
        let may_ask =
            active.is_some() && self.item.can_delegate == Some(true) && self.item.state == "open";
        let work = self.draw_work(cx);
        if rule.is_none() && !may_ask && work.is_none() && changes(&self.item).is_empty() {
            return None;
        }
        let asked = matches!(self.offer, Some(Offer::Asked));
        let suggest = rule.map(|rule| {
            let label = if rule == PLAN {
                "todos.rulePreview"
            } else {
                "todos.meetingPreview"
            };
            Button::new("suggest")
                .small()
                .label(cx.text(label))
                .loading(asked)
                .disabled(self.busy || asked)
                .on_click(cx.listener(|this, _, window, cx| {
                    if this.offer.take().is_some() {
                        return cx.notify();
                    }
                    this.ask_rule(window, cx);
                }))
                .named("suggest")
        });
        let draft = may_ask.then(|| {
            Button::new("draft")
                .small()
                .label(cx.text("todos.draft"))
                .disabled(self.busy || asked)
                .on_click(cx.listener(|this, _, window, cx| this.ask_draft(false, window, cx)))
                .named("draft")
        });
        let face = self.agent.as_ref().map(|one| {
            let face = Face {
                shape: one.face.shape.clone(),
                color: one.face.color.clone(),
                eyes: one.face.eyes.clone(),
            };
            let state = self
                .item
                .agent_work
                .as_ref()
                .map(|work| work.state.as_str());
            let state = match state {
                Some("queued") => "thinking",
                Some("working") => "working",
                Some("in_review") => "waiting",
                Some("accepted") => "done",
                Some("failed") => "blocked",
                _ => "idle",
            };
            agent(&one.id, one.name.clone(), Some(face), state, 28.)
        });
        let name = self.agent.as_ref().map(|agent| agent.name.clone().into());
        let offer = rule.and_then(|rule| self.draw_offer(rule, cx));
        let actions = suggest.is_some() || draft.is_some();
        Some(
            column()
                .relative()
                .gap(px(8.))
                .child(
                    row().gap(px(8.)).children(face).child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(name.unwrap_or_else(|| cx.text("todos.assistant"))),
                    ),
                )
                .children(actions.then(|| {
                    row()
                        .flex_wrap()
                        .gap(px(8.))
                        .children(suggest)
                        .children(draft)
                }))
                .children(self.draw_changes(cx))
                .children(offer)
                .children(work)
                .named("assistant"),
        )
    }

    /// What the agent did by a rule, and the way back.
    fn draw_changes(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let changes = changes(&self.item).iter().map(|change| {
            let agent = change.agent.name.clone();
            let agent = agent.unwrap_or_else(|| cx.text("todos.assistant").into());
            let said = format!("todos.ruleBy.{}", change.rule);
            let rule = change.rule.clone();
            let undo = change.can_undo.then(|| {
                row().child(
                    Button::new(gpui::SharedString::from(format!("undo {rule}")))
                        .small()
                        .label(cx.text("todos.ruleUndo"))
                        .loading(self.busy)
                        .disabled(self.busy)
                        .named(format!("undo {rule}"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.undo_rule(rule.clone(), window, cx);
                        })),
                )
            });
            column()
                .relative()
                .gap(px(6.))
                .child(cx.text_with(&said, &[("agent", agent.into())]))
                .children(undo)
                .named(format!("by {}", change.rule))
        });
        changes.collect()
    }

    fn draw_offer(&self, rule: &str, cx: &mut Context<Self>) -> Option<Div> {
        let said = |id: &str, cx: &mut Context<Self>| quiet(cx.text(id), cx);
        Some(match self.offer.as_ref()? {
            Offer::Asked => said(
                if rule == PLAN {
                    "todos.findOpening"
                } else {
                    "todos.ruleLoading"
                },
                cx,
            ),
            Offer::Nothing => div()
                .relative()
                .child(said("todos.ruleNone", cx))
                .named("no-offer"),
            Offer::Failed => column()
                .relative()
                .gap(px(6.))
                .child(said("todos.ruleFailed", cx))
                .child(
                    row().child(
                        Button::new("suggest-again")
                            .small()
                            .label(cx.text("ui.retry"))
                            .on_click(cx.listener(|this, _, window, cx| this.ask_rule(window, cx)))
                            .named("suggest-again"),
                    ),
                )
                .named("offer-failed"),
            Offer::Found(offer) => {
                let at = |text: &Option<String>| {
                    let at: Timestamp = text.as_deref()?.parse().ok()?;
                    Some(at.as_millisecond())
                };
                let opening = at(&offer.start).zip(at(&offer.end));
                let taken = offer.clone();
                column()
                    .relative()
                    .gap(px(6.))
                    .map(|part| match opening {
                        Some((start, end)) => part
                            .child(cx.clock().span(start, end))
                            .child(said("todos.firstOpening", cx)),
                        None => part.child(cx.text("todos.ruleConfirm")),
                    })
                    .child(
                        row().child(
                            Button::new("accept-offer")
                                .small()
                                .primary()
                                .label(cx.text("todos.ruleAccept"))
                                .loading(self.busy)
                                .disabled(self.busy)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.accept_offer(taken.clone(), window, cx);
                                }))
                                .named("accept-offer"),
                        ),
                    )
                    .named("offer")
            }
        })
    }

    /// The draft the agent was asked for.
    fn draw_work(&self, cx: &mut Context<Self>) -> Option<Div> {
        let work = self.item.agent_work.as_ref()?;
        let known = ["queued", "working", "in_review", "accepted", "failed"];
        let state = known.iter().find(|state| **state == work.state)?;
        let file = work.file.clone().map(|file| {
            Button::new("open-draft")
                .label(cx.text("todos.openDraft"))
                .on_click(move |_, window, cx| open(Route::of(["file", &file]), window, cx))
                .named("open-draft")
        });
        let review = (work.state == "in_review").then(|| {
            row()
                .gap(px(8.))
                .child(
                    Button::new("revise")
                        .label(cx.text("todos.revise"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.ask_draft(true, window, cx);
                        }))
                        .named("revise"),
                )
                .child(
                    Button::new("accept")
                        .primary()
                        .label(cx.text("todos.accept"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.review("accept", None, window, cx);
                        }))
                        .named("accept"),
                )
        });
        Some(
            column()
                .gap(px(8.))
                .child(
                    row()
                        .gap(px(6.))
                        .child(symbol("smart_toy").size(px(18.)))
                        .child(cx.text(&format!("todos.work.{state}"))),
                )
                .children(work.error.clone().map(|error| quiet(error, cx)))
                .children(file.map(|file| row().child(file)))
                .children(review),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(what: serde_json::Value) -> Item {
        let mut whole = serde_json::json!({
            "id": "one", "list": "mine", "owner": {"id": "me"}, "title": "Prepare the launch notes", "state": "open",
            "due": {"date": "2026-12-25"}, "overdue": false, "busy": false, "starred": false, "position": 1,
            "steps": {"total": 0, "done": 0}, "related": [], "membersCanEdit": false,
            "createdBy": {"kind": "person", "id": "me"}, "version": 1, "access": "manage",
            "createdAt": "2026-12-24T00:00:00.000Z", "updatedAt": "2026-12-24T00:00:00.000Z",
        });
        for (name, value) in what.as_object().expect("an object") {
            whole[name] = value.clone();
        }
        serde_json::from_value(whole).expect("a to-do")
    }

    /// As `taskRuleFor` of the page.
    #[test]
    fn a_rule_speaks_of_what_it_is_for() {
        let json = |text: &str| serde_json::from_str(text).expect("JSON");
        let rule = |text: &str| rule_for(&item(json(text)));
        assert_eq!(rule("{}"), Some(PLAN));
        assert_eq!(rule(r#"{"due": null}"#), None);
        assert_eq!(rule(r#"{"parent": "other"}"#), None);
        assert_eq!(rule(r#"{"assignedTo": {"id": "her"}}"#), None);
        assert_eq!(rule(r#"{"state": "done"}"#), None);
        let planned = r#""planned": {"start": "2026-12-25T09:00", "end": "2026-12-25T09:30", "timeZone": "UTC",
            "startAt": "2026-12-25T09:00:00Z", "endAt": "2026-12-25T09:30:00Z", "afterDue": false}"#;
        assert_eq!(rule(&format!("{{{planned}}}")), None);
        let change = r#""ruleChanges": [{"rule": "weeklyPlan", "agent": {"id": "a"}, "at": "", "canUndo": true}]"#;
        assert_eq!(rule(&format!("{{{planned}, {change}}}")), Some(PLAN));
        let from = r#""state": "pending", "source": {"type": "minutes.summary", "id": "m", "available": true}"#;
        assert_eq!(rule(&format!("{{{from}}}")), Some(MEETING));
        assert_eq!(rule(&format!(r#"{{{from}, "sourceChanged": true}}"#)), None);
        assert_eq!(rule(r#"{"state": "pending"}"#), None);
    }
}
