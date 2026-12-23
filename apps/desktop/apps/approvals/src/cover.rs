//! Who decides for someone while they are away, and how much of it: chosen beside a leave request, and on its own page.

use crate::{
    about::About,
    model::{Cover, DelegateGet},
};
use gpui::{
    App, AppContext, Context, Entity, EventEmitter, IntoElement, Render, Subscription, Window, div,
    prelude::*, px,
};
use gpui_component::checkbox::Checkbox;
use ows_api::approvals as api;
use ows_ui::{
    Calls, Named, Paints, When, Words,
    parts::{column, field, quiet, row},
    pick::{Chosen, People, Someone},
};

/// Said when anything about it changed.
pub struct Changed;

/// Which requests are covered: all of them or those of some templates, and whether those that wait already are too.
pub struct Scope {
    about: Entity<About>,
    pub templates: Option<Vec<String>>,
    pub pending: bool,
}
impl EventEmitter<Changed> for Scope {}
impl Scope {
    pub fn new(about: Entity<About>, templates: Option<Vec<String>>, pending: bool) -> Self {
        Self {
            about,
            templates,
            pending,
        }
    }
    /// Some templates are asked for, and none is chosen.
    pub fn is_open(&self) -> bool {
        self.templates.as_ref().is_some_and(Vec::is_empty)
    }
}
impl Render for Scope {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let limited = Checkbox::new("limit")
            .label(cx.text("approvals.cover.limit"))
            .checked(self.templates.is_some())
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.templates = on.then(Vec::new);
                cx.emit(Changed);
                cx.notify();
            }));
        let templates = self.templates.clone().map(|chosen| {
            let ticks = self.about.read(cx).published().into_iter().map(|template| {
                let (id, name) = (template.id.clone(), template.title(cx));
                let tick = Checkbox::new(gpui::SharedString::from(id.clone()))
                    .label(name.clone())
                    .checked(chosen.contains(&id))
                    .on_click(cx.listener(move |this, on: &bool, _, cx| {
                        let chosen = this.templates.get_or_insert_default();
                        chosen.retain(|known| *known != id);
                        if *on {
                            chosen.push(id.clone());
                        }
                        cx.emit(Changed);
                        cx.notify();
                    }));
                row().relative().child(tick).named(format!("cover {name}"))
            });
            let ticks: Vec<_> = ticks.collect();
            let none = self
                .is_open()
                .then(|| quiet(cx.text("approvals.cover.choose"), cx));
            column()
                .id("templates")
                .max_h(px(180.))
                .overflow_y_scroll()
                .pl(px(24.))
                .gap(px(6.))
                .children(ticks)
                .children(none)
        });
        let pending = Checkbox::new("pending")
            .label(cx.text("approvals.cover.transfer"))
            .checked(self.pending)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.pending = *on;
                cx.emit(Changed);
                cx.notify();
            }));
        column()
            .gap(px(8.))
            .child(row().relative().child(limited).named("cover-limit"))
            .children(templates)
            .child(row().relative().child(pending).named("cover-pending"))
    }
}

/// The part of a leave request that names who decides meanwhile.
pub struct LeaveCover {
    on: bool,
    person: Entity<People>,
    scope: Entity<Scope>,
    /// Whether someone covers for this person already.
    taken: bool,
    _heard: [Subscription; 2],
}
impl EventEmitter<Changed> for LeaveCover {}
impl LeaveCover {
    pub fn new(
        cover: Option<Cover>,
        about: Entity<About>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let on = cover.is_some();
        let cover = cover.unwrap_or_default();
        let hint = cx.text("approvals.delegation.delegatePlaceholder");
        let id = cover.delegate_user_id;
        let chosen = (!id.is_empty()).then(|| {
            let name = about
                .read(cx)
                .person(&id)
                .cloned()
                .unwrap_or_else(|| id.clone());
            Someone::person(id.clone(), name)
        });
        let person = cx.new(|cx| {
            People::new(hint, window, cx)
                .one()
                .having(chosen.into_iter().collect())
        });
        let scope = cx.new(|_| {
            Scope::new(
                about,
                cover.template_ids,
                cover.transfer_pending.unwrap_or_default(),
            )
        });
        let heard = [
            cx.subscribe(&person, |_, _, _: &Chosen, cx| cx.emit(Changed)),
            cx.subscribe(&scope, |_, _, _: &Changed, cx| cx.emit(Changed)),
        ];
        cx.call::<DelegateGet>(api::DelegateGetInput {}, |this: &mut Self, answer, cx| {
            let now = cx.clock().now().timestamp().as_millisecond();
            let away = answer.ok().and_then(|answer| answer.delegate);
            this.taken = away.is_some_and(|away| away.active && away.ends_at >= now);
            cx.notify();
        });
        Self {
            on,
            person,
            scope,
            taken: false,
            _heard: heard,
        }
    }
    pub fn value(&self, cx: &App) -> Option<Cover> {
        let scope = self.scope.read(cx);
        self.on.then(|| Cover {
            delegate_user_id: self.person.read(cx).ids().pop().unwrap_or_default(),
            template_ids: scope.templates.clone(),
            transfer_pending: Some(scope.pending),
        })
    }
    /// Whether it says enough to be sent.
    pub fn is_whole(&self, cx: &App) -> bool {
        !self.on || (!self.person.read(cx).chosen().is_empty() && !self.scope.read(cx).is_open())
    }
}
impl Render for LeaveCover {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let tick = Checkbox::new("cover")
            .label(cx.text("approvals.cover.title"))
            .checked(self.on)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.on = *on;
                cx.emit(Changed);
                cx.notify();
            }));
        let rest = self.on.then(|| {
            let person = div()
                .relative()
                .child(self.person.clone())
                .named("cover-person");
            column()
                .gap(px(10.))
                .child(quiet(cx.text("approvals.cover.hint"), cx))
                .children(self.taken.then(|| {
                    div()
                        .text_color(paint.error)
                        .child(cx.text("approvals.cover.conflict"))
                }))
                .child(field(
                    cx.text("approvals.delegation.delegatePerson"),
                    person,
                    cx,
                ))
                .child(self.scope.clone())
        });
        column()
            .gap(px(10.))
            .p(px(12.))
            .border_1()
            .border_color(paint.outline_variant)
            .rounded(px(8.))
            .child(row().relative().child(tick).named("cover"))
            .children(rest)
    }
}
