//! Who decides while the person is away, and what the person's own agent may decide for them.

use crate::{
    about::About,
    cover::{Changed, Scope},
    model::{
        AgentDelegation, AgentDelegationList, AgentDelegationSet, Delegate, DelegateGet,
        DelegateSet,
    },
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, FontWeight, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    calendar::Date as Picked,
    checkbox::Checkbox,
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use jiff::{ToSpan, civil::Date};
use ows_api::approvals as api;
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words,
    money::money,
    open,
    parts::{
        column, confirm, failed, field, heading, main_head, pointed, quiet, row, toast,
        toast_problem, waiting_rows,
    },
    pick::{Chosen, People, Someone, choice_button},
};

pub struct Delegations {
    about: Entity<About>,
    away: Loaded<Option<Delegate>>,
    person: Entity<People>,
    from: Entity<DatePickerState>,
    to: Entity<DatePickerState>,
    reason: Entity<InputState>,
    scope: Entity<Scope>,
    agent: Loaded<Vec<AgentDelegation>>,
    template: Option<String>,
    approve: bool,
    decline: bool,
    most: Entity<InputState>,
    currency: Entity<InputState>,
    busy: bool,
    _heard: Vec<Subscription>,
}

impl Delegations {
    pub fn new(about: Entity<About>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let line =
            |hint: SharedString, value: &str, window: &mut Window, cx: &mut Context<Self>| {
                let value = value.to_owned();
                cx.new(|cx| {
                    InputState::new(window, cx)
                        .placeholder(hint)
                        .default_value(value)
                })
            };
        let hint = cx.text("approvals.delegation.delegatePlaceholder");
        let person = cx.new(|cx| People::new(hint, window, cx).one());
        let (from, to) = (
            cx.new(|cx| DatePickerState::new(window, cx)),
            cx.new(|cx| DatePickerState::new(window, cx)),
        );
        let hint = cx.text("approvals.delegation.reasonPlaceholder");
        let reason = line(hint, "", window, cx);
        let most = line("0".into(), "1000", window, cx);
        let currency = line("USD".into(), "USD", window, cx);
        let scope = cx.new(|_| Scope::new(about.clone(), None, false));
        let heard = vec![
            cx.observe(&about, |_, _, cx| cx.notify()),
            cx.subscribe(&person, |_, _, _: &Chosen, cx| cx.notify()),
            cx.subscribe(&from, |_, _, _: &DatePickerEvent, cx| cx.notify()),
            cx.subscribe(&to, |_, _, _: &DatePickerEvent, cx| cx.notify()),
            cx.subscribe(&scope, |_, _, _: &Changed, cx| cx.notify()),
            cx.subscribe(&most, |_, _, _: &InputEvent, cx| cx.notify()),
            cx.follow(&["approvals."], |this, cx| this.read_agent(cx)),
        ];
        let mut this = Self {
            about,
            away: Loaded::Waiting,
            person,
            from,
            to,
            reason,
            scope,
            agent: Loaded::Waiting,
            template: None,
            approve: true,
            decline: false,
            most,
            currency,
            busy: false,
            _heard: heard,
        };
        this.show(None, window, cx);
        this.read(window, cx);
        this.read_agent(cx);
        this
    }

    fn read(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.call_in::<DelegateGet>(
            window,
            api::DelegateGetInput {},
            |this, answer, window, cx| {
                this.away = match answer {
                    Ok(answer) => {
                        this.show(answer.delegate.as_ref(), window, cx);
                        Loaded::Ready(answer.delegate)
                    }
                    Err(error) => Loaded::Failed(error),
                };
                cx.notify();
            },
        );
    }
    fn read_agent(&mut self, cx: &mut Context<Self>) {
        cx.read::<AgentDelegationList>("", api::AgentDelegationListInput {}, |this, answer, _| {
            this.agent.take(answer.map(|answer| answer.delegations));
        });
    }

    /// Fills the fields with what holds, or with a week from today.
    fn show(&mut self, away: Option<&Delegate>, window: &mut Window, cx: &mut Context<Self>) {
        let today = cx.clock().now().date();
        let day = |ms: i64, cx: &Context<Self>| cx.clock().at(ms).date();
        let (from, to) = match away {
            Some(away) => (day(away.starts_at, cx), day(away.ends_at, cx)),
            None => (today, today.checked_add(7.days()).unwrap_or(today)),
        };
        for (field, date) in [(&self.from, from), (&self.to, to)] {
            field.update(cx, |field, cx| {
                field.set_date(Picked::Single(Some(date)), window, cx)
            });
        }
        let person = away.map(|away| {
            let name = away
                .delegate_user_name
                .clone()
                .unwrap_or_else(|| away.delegate_user_id.clone());
            Someone::person(away.delegate_user_id.clone(), name)
        });
        self.person.update(cx, |people, cx| {
            people.set(person.into_iter().collect(), cx)
        });
        let reason = away
            .and_then(|away| away.reason.clone())
            .unwrap_or_default();
        self.reason
            .update(cx, |field, cx| field.set_value(reason, window, cx));
        self.scope.update(cx, |scope, cx| {
            scope.templates = away.and_then(|away| away.template_ids.clone());
            scope.pending = away
                .and_then(|away| away.transfer_pending)
                .unwrap_or_default();
            cx.notify();
        });
    }

    fn dates(&self, cx: &Context<Self>) -> Option<(Date, Date)> {
        let (from, to) = (
            self.from.read(cx).date().start()?,
            self.to.read(cx).date().start()?,
        );
        (from <= to).then_some((from, to))
    }
    fn is_whole(&self, cx: &Context<Self>) -> bool {
        self.dates(cx).is_some()
            && !self.person.read(cx).chosen().is_empty()
            && !self.scope.read(cx).is_open()
    }

    /// Names the person and the days before it holds.
    fn ask(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some((from, to)), Some(person)) = (
            self.dates(cx),
            self.person.read(cx).chosen().first().cloned(),
        ) else {
            return;
        };
        let clock = cx.clock();
        let words = [
            ("name", person.name.clone().into()),
            ("from", clock.date_of(from).into()),
            ("to", clock.date_of(to).into()),
        ];
        let lead = cx.text_with(
            if self.scope.read(cx).pending {
                "approvals.away.leadPending"
            } else {
                "approvals.away.lead"
            },
            &words,
        );
        let view = cx.entity();
        confirm(
            cx.text_with("approvals.away.title", &words[..1]),
            lead,
            cx.text("approvals.action.save"),
            false,
            move |window, cx| {
                view.update(cx, |this, cx| {
                    this.save(person.id.clone(), from, to, window, cx)
                })
            },
            window,
            cx,
        );
    }
    fn save(
        &mut self,
        person: String,
        from: Date,
        to: Date,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let zone = cx.clock().zone.clone();
        let begin = |date: Date| {
            let zoned = date.at(0, 0, 0, 0).to_zoned_datetime(zone.clone()).ok()?;
            Some(zoned.timestamp().as_millisecond())
        };
        let reason = self.reason.read(cx).value().trim().to_owned();
        let scope = self.scope.read(cx);
        let input = api::DelegateSetInput {
            template_ids: scope.templates.clone(),
            transfer_pending: Some(scope.pending),
            delegate_user_id: Some(Some(person)),
            starts_at: begin(from),
            // The last day counts as a whole.
            ends_at: to.tomorrow().ok().and_then(begin).map(|end| end - 1),
            reason: (!reason.is_empty()).then_some(reason),
            active: Some(true),
        };
        self.set(input, "approvals.delegation.saved", window, cx);
    }
    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = api::DelegateSetInput {
            active: Some(false),
            ..Default::default()
        };
        self.set(input, "approvals.delegation.cleared", window, cx);
    }
    fn set(
        &mut self,
        input: api::DelegateSetInput,
        said: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = true;
        cx.notify();
        cx.call_in::<DelegateSet>(window, input, move |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    let away = answer.delegate.filter(|away| away.active);
                    this.show(away.as_ref(), window, cx);
                    this.away = Loaded::Ready(away);
                    toast(cx.text(said), window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
    }

    /// Lets the person's agent decide requests of a template. It acts in the person's name, so it is asked about.
    fn grant(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((template, name)) = self.chosen(cx) else {
            return;
        };
        let most = self.most.read(cx).value().trim().replace(',', "");
        let currency = self.currency.read(cx).value().trim().to_uppercase();
        let input = api::AgentDelegationSetInput {
            template_id: template,
            allow_approve: Some(self.approve),
            allow_decline: Some(self.decline),
            max_amount: Some(most.parse().ok()),
            currency: Some(Some(if currency.is_empty() {
                "USD".into()
            } else {
                currency
            })),
            active: Some(true),
            ..Default::default()
        };
        let view = cx.entity();
        confirm(
            cx.text_with("approvals.agentGrant.title", &[("name", name.into())]),
            cx.text("approvals.agentGrant.lead"),
            cx.text("approvals.delegation.grant"),
            false,
            move |window, cx| {
                view.update(cx, |this, cx| {
                    this.set_agent(input.clone(), "approvals.delegation.agentSaved", window, cx)
                });
            },
            window,
            cx,
        );
    }
    fn set_agent(
        &mut self,
        input: api::AgentDelegationSetInput,
        said: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = true;
        cx.call_in::<AgentDelegationSet>(window, input, move |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(_) => {
                    toast(cx.text(said), window, cx);
                    this.read_agent(cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            cx.notify();
        });
    }
    /// The template the agent is to decide, the first until another is chosen.
    fn chosen(&self, cx: &Context<Self>) -> Option<(String, String)> {
        let all = self.about.read(cx).published();
        let known = all
            .iter()
            .find(|template| Some(&template.id) == self.template.as_ref());
        known
            .or(all.first())
            .map(|template| (template.id.clone(), template.title(cx)))
    }

    fn draw_away(&self, cx: &mut Context<Self>) -> AnyElement {
        let away = match &self.away {
            Loaded::Waiting => return waiting_rows(4).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, window, cx| this.read(window, cx));
                return failed(error, again, cx).into_any_element();
            }
            Loaded::Ready(away) => away.as_ref(),
        };
        let leave = away
            .and_then(|away| away.leave_request_id.clone())
            .map(|id| {
                row().child(
                    Button::new("leave-request")
                        .link()
                        .label(cx.text("approvals.cover.source"))
                        .on_click(move |_, window, cx| {
                            open(Route::of(["approvals", &id]), window, cx)
                        })
                        .named("leave-request"),
                )
            });
        let day = |state: &Entity<DatePickerState>, name: &'static str| {
            div()
                .relative()
                .w(px(200.))
                .child(DatePicker::new(state).disabled(self.busy))
                .named(name)
        };
        let clear = away.map(|_| {
            Button::new("clear-delegate")
                .outline()
                .label(cx.text("approvals.delegation.clear"))
                .disabled(self.busy)
                .on_click(cx.listener(|this, _, window, cx| this.clear(window, cx)))
                .named("clear-delegate")
        });
        let person = div()
            .relative()
            .child(self.person.clone())
            .named("delegate");
        let reason = div()
            .relative()
            .child(Input::new(&self.reason).disabled(self.busy))
            .named("delegate-reason");
        column()
            .gap(px(16.))
            .children(leave)
            .child(field(
                cx.text("approvals.delegation.delegatePerson"),
                person,
                cx,
            ))
            .child(
                row()
                    .gap(px(16.))
                    .child(field(
                        cx.text("approvals.delegation.startDate"),
                        day(&self.from, "delegate-from"),
                        cx,
                    ))
                    .child(field(
                        cx.text("approvals.delegation.endDate"),
                        day(&self.to, "delegate-to"),
                        cx,
                    )),
            )
            .child(field(cx.text("approvals.delegation.reason"), reason, cx))
            .child(self.scope.clone())
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        Button::new("save-delegate")
                            .primary()
                            .label(cx.text("approvals.action.save"))
                            .disabled(self.busy || !self.is_whole(cx))
                            .on_click(cx.listener(|this, _, window, cx| this.ask(window, cx)))
                            .named("save-delegate"),
                    )
                    .children(clear),
            )
            .into_any_element()
    }

    fn draw_grant(&self, cx: &mut Context<Self>) -> Option<Div> {
        let (chosen, _) = self.chosen(cx)?;
        let templates = self.about.read(cx).published();
        let templates = templates
            .iter()
            .map(|one| (one.id.clone(), one.title(cx).into()))
            .collect();
        let this = cx.entity();
        let template = choice_button(
            "agent-template",
            &chosen,
            templates,
            move |template, _, cx| {
                this.update(cx, |this, cx| {
                    this.template = Some(template);
                    cx.notify();
                });
            },
        );
        let tick = |id: &'static str,
                    label: &str,
                    on: bool,
                    set: fn(&mut Self, bool),
                    cx: &mut Context<Self>| {
            let tick = Checkbox::new(id)
                .label(cx.text(label))
                .checked(on)
                .on_click(cx.listener(move |this, on: &bool, _, cx| {
                    set(this, *on);
                    cx.notify();
                }));
            pointed(tick, id)
        };
        let most = self.most.read(cx).value().trim().replace(',', "");
        let fits = most.is_empty() || most.parse::<f64>().is_ok_and(|most| most >= 0.);
        let amount = div()
            .relative()
            .w(px(160.))
            .child(Input::new(&self.most))
            .named("agent-most");
        let currency = div()
            .relative()
            .w(px(90.))
            .child(Input::new(&self.currency))
            .named("agent-currency");
        Some(
            column()
                .gap(px(14.))
                .child(field(
                    cx.text("approvals.new.template"),
                    row().child(template),
                    cx,
                ))
                .child(
                    row()
                        .gap(px(20.))
                        .child(tick(
                            "agent-approve",
                            "approvals.delegation.allowApprove",
                            self.approve,
                            |this, on| this.approve = on,
                            cx,
                        ))
                        .child(tick(
                            "agent-decline",
                            "approvals.delegation.allowDecline",
                            self.decline,
                            |this, on| this.decline = on,
                            cx,
                        )),
                )
                .child(
                    row()
                        .gap(px(16.))
                        .child(field(cx.text("approvals.delegation.maxAmount"), amount, cx))
                        .child(field(
                            cx.text("approvals.delegation.currency"),
                            currency,
                            cx,
                        )),
                )
                .child(
                    row().child(
                        Button::new("grant")
                            .outline()
                            .label(cx.text("approvals.delegation.grant"))
                            .disabled(self.busy || !fits || !(self.approve || self.decline))
                            .on_click(cx.listener(|this, _, window, cx| this.grant(window, cx)))
                            .named("grant"),
                    ),
                ),
        )
    }
    fn draw_granted(&self, one: &AgentDelegation, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let named = self
            .about
            .read(cx)
            .published()
            .into_iter()
            .find(|template| template.id == one.template_id);
        let name = named
            .map(|template| template.title(cx))
            .or(one.template_name.clone())
            .unwrap_or(one.template_id.clone());
        let rights = [
            (one.allow_approve, "approvals.delegation.allowApprove"),
            (one.allow_decline, "approvals.delegation.allowDecline"),
        ];
        let rights = rights
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, word)| cx.text(word).to_string());
        let most = one.max_amount.map(|most| {
            let most = money(most, Some(one.currency.as_deref().unwrap_or("USD")), cx);
            cx.text_with(
                "approvals.delegation.limitLabel",
                &[("amount", most.as_ref().into())],
            )
            .to_string()
        });
        let words = rights.chain(most).collect::<Vec<_>>().join(" \u{b7} ");
        let id = one.template_id.clone();
        row()
            .gap(px(10.))
            .py(px(8.))
            .border_t_1()
            .border_color(paint.outline_variant)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(name.clone()),
                    )
                    .child(quiet(words, cx)),
            )
            .child(
                Button::new(SharedString::from(format!("revoke {id}")))
                    .outline()
                    .small()
                    .label(cx.text("approvals.delegation.revoke"))
                    .disabled(self.busy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let input = api::AgentDelegationSetInput {
                            template_id: id.clone(),
                            active: Some(false),
                            ..Default::default()
                        };
                        this.set_agent(input, "approvals.delegation.agentRevoked", window, cx);
                    }))
                    .named(format!("revoke {name}")),
            )
    }
    fn draw_agent(&self, cx: &mut Context<Self>) -> AnyElement {
        match &self.agent {
            Loaded::Waiting => waiting_rows(2).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| this.read_agent(cx));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(granted) => {
                let granted: Vec<_> = granted
                    .iter()
                    .map(|one| self.draw_granted(one, cx))
                    .collect();
                column()
                    .gap(px(16.))
                    .children(self.draw_grant(cx))
                    .child(column().children(granted))
                    .into_any_element()
            }
        }
    }
}

/// A part of the page: what it is, what it means, and its fields.
fn part(
    title: SharedString,
    lead: SharedString,
    body: AnyElement,
    cx: &Context<Delegations>,
) -> Div {
    let paint = cx.paint();
    column()
        .gap(px(14.))
        .p(px(18.))
        .border_1()
        .border_color(paint.outline_variant)
        .rounded(px(10.))
        .child(
            column()
                .gap(px(4.))
                .child(div().font_weight(FontWeight::BOLD).child(title))
                .child(quiet(lead, cx)),
        )
        .child(body)
}

impl Render for Delegations {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (away, agent) = (self.draw_away(cx), self.draw_agent(cx));
        let away = part(
            cx.text("approvals.delegation.awayTab"),
            cx.text("approvals.delegation.awayHelp"),
            away,
            cx,
        );
        let agent = part(
            cx.text("approvals.delegation.agentTab"),
            cx.text("approvals.delegation.agentHelp"),
            agent,
            cx,
        );
        let body = column()
            .max_w(px(680.))
            .mx_auto()
            .gap(px(20.))
            .p(px(20.))
            .pb(px(88.))
            .child(away)
            .child(agent);
        column()
            .size_full()
            .child(main_head(cx).child(heading(cx.text("approvals.delegation.title"))))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(div().size_full().overflow_y_scrollbar().child(body))
                    .named("delegations-page"),
            )
    }
}
