//! One point of the minutes: what it says, the passages behind it, who does it until when, and the form for these.

use super::{clock_of, minutes::Minutes};
use crate::{
    meeting::day_text,
    page::{
        names::chip as person_chip,
        parts::{link, trouble},
    },
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, IntoElement, ParentElement, SharedString, Styled,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    date_picker::{DatePicker, DatePickerEvent, DatePickerState},
    input::{Textarea, TextareaState},
};
use jiff::civil::Date;
use ows_api::minutes::{
    SummaryEdit, SummaryEditInput,
    summary_get::{StructuredResultItem, Summary},
};
use ows_ui::{
    Calls, Named, Paints, Route, Words, open,
    parts::{card, chip, column, field, icon_button, quiet, row, toast_problem},
    pick::{People, Someone},
};

/// A point that is being changed.
pub struct Draft {
    item: usize,
    revision: i64,
    text: Entity<TextareaState>,
    owner: Entity<People>,
    due: Entity<DatePickerState>,
    day: Option<Date>,
    busy: bool,
    _picked: Subscription,
}

/// Who does a point, as it was confirmed or as the meeting named them.
fn owner_of(item: &StructuredResultItem) -> Option<&String> {
    let suggested = item.suggested_owner.as_ref();
    let assigned = item.assignee_id.as_ref();
    assigned.or(suggested.and_then(|owner| owner.user.as_ref()))
}

impl Minutes {
    fn edit(
        &mut self,
        at: usize,
        item: &StructuredResultItem,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(revision) = self.summary.ready().map(|summary| summary.revision) else {
            return;
        };
        let words = item.text.clone();
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(2, 8)
                .default_value(words)
        });
        let hint = cx.text("meet.minutes.chooseOwner");
        let owner = owner_of(item).map(|id| {
            let name = self.names.read(cx).name(id, cx);
            Someone::person(id, name)
        });
        let owner = cx.new(|cx| {
            People::new(hint, window, cx)
                .one()
                .having(owner.into_iter().collect())
        });
        let day = item.due_date.as_deref().and_then(|day| day.parse().ok());
        let due = cx.new(|cx| {
            let mut due = DatePickerState::new(window, cx);
            if let Some(day) = day {
                due.set_date(day, window, cx);
            }
            due
        });
        let picked = cx.subscribe(&due, |this, _, event, cx| {
            let DatePickerEvent::Change(value) = event;
            if let Some(draft) = &mut this.draft {
                draft.day = value.start().map(|start| start.date());
                cx.notify();
            }
        });
        text.update(cx, |text, cx| text.focus(window, cx));
        self.draft = Some(Draft {
            item: at,
            revision,
            text,
            owner,
            due,
            day,
            busy: false,
            _picked: picked,
        });
        cx.notify();
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(draft), Some(summary)) = (&mut self.draft, self.summary.ready()) else {
            return;
        };
        let Some(item) = summary.structured_result.get(draft.item) else {
            return;
        };
        let text = draft.text.read(cx).value().trim().to_owned();
        if text.is_empty() {
            return;
        }
        let acts = item.kind == "action";
        let owner = draft.owner.read(cx).ids().pop();
        let due = draft.day.map(|day| day.to_string());
        let input = SummaryEditInput {
            summary: summary.id.clone(),
            expected_revision: draft.revision,
            item: draft.item as i64,
            text,
            // Whoever the meeting named is confirmed by saving, and none by taking them out.
            assignee_id: (acts && owner != item.assignee_id).then_some(owner),
            due_date: (acts && due != item.due_date).then_some(due),
        };
        draft.busy = true;
        cx.call_in::<SummaryEdit>(window, input, |this, answer, window, cx| {
            match answer {
                Ok(_) => this.draft = None,
                Err(error) => {
                    if let Some(draft) = &mut this.draft {
                        draft.busy = false;
                    }
                    toast_problem(&error, window, cx);
                }
            }
            this.read(cx);
        });
        cx.notify();
    }

    pub(super) fn draw_point(
        &self,
        at: usize,
        item: &StructuredResultItem,
        summary: &Summary,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let chosen = self.chosen == Some(at);
        let acts = item.kind == "action";
        let kind = chip(
            cx.text(&format!("meet.minutes.kind.{}", item.kind)),
            paint.surface_container_high,
            paint.on_surface_variant,
        );
        let edited = item
            .edited
            .is_some()
            .then(|| quiet(cx.text("meet.minutes.edited"), cx));
        let confirmed = (item.confirmed_in_meeting == Some(true))
            .then(|| quiet(cx.text("meet.agenda.confirmed"), cx));
        let drafting = self.draft.as_ref().filter(|draft| draft.item == at);
        let may = summary.you.as_ref().is_some_and(|you| you.edit);
        let edits = (may && self.draft.is_none()).then(|| {
            let known = item.clone();
            let label = if acts && owner_of(item).is_none() {
                "meet.minutes.chooseOwner"
            } else {
                "meet.minutes.edit"
            };
            icon_button("edit-point", "edit", cx.text(label))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.edit(at, &known, window, cx);
                }))
                .named(format!("edit point {at}"))
        });
        let body = match drafting {
            Some(draft) => self.draw_draft(draft, item, cx),
            None => column()
                .gap(px(6.))
                .child(item.text.clone())
                .children(acts.then(|| self.draw_doing(item, cx)))
                .children(self.draw_cited(item, cx)),
        };
        card(cx)
            .id(("point", at))
            .relative()
            .p(px(12.))
            .gap(px(6.))
            .when(chosen, |card| card.border_color(paint.primary))
            .child(
                row()
                    .min_h(px(28.))
                    .gap(px(8.))
                    .child(kind)
                    .children(edited)
                    .children(confirmed)
                    .child(div().flex_1())
                    .children(edits),
            )
            .child(body)
            .named(format!("point {at}"))
            .into_any_element()
    }

    /// Who does it, until when, and the to-do it became.
    fn draw_doing(&self, item: &StructuredResultItem, cx: &mut Context<Self>) -> Div {
        let suggested = item.suggested_owner.as_ref();
        let named = |id: &str, label: &str, cx: &mut Context<Self>| {
            row()
                .gap(px(6.))
                .child(quiet(cx.text(label), cx))
                .child(person_chip(&self.names, id, cx))
        };
        let owner = match (&item.assignee_id, suggested) {
            (Some(id), _) => named(id, "meet.minutes.owner", cx),
            (None, Some(owner)) => match &owner.user {
                Some(id) => named(id, "meet.minutes.proposedOwner", cx),
                None => row()
                    .gap(px(6.))
                    .child(quiet(cx.text("meet.minutes.proposedOwner"), cx))
                    .child(owner.name.clone()),
            },
            _ => quiet(cx.text("meet.minutes.noOwner"), cx),
        };
        let due = match (&item.due_date, &item.suggested_due) {
            (Some(day), _) => {
                let label = cx.text("meet.minutes.dueDate");
                quiet(format!("{label} {}", day_text(day, cx)), cx)
            }
            (None, Some(due)) => {
                let phrase = [("phrase", (&due.phrase).into())];
                quiet(cx.text_with("meet.minutes.quotedDate", &phrase), cx)
            }
            _ => quiet(cx.text("meet.minutes.noDate"), cx),
        };
        let todo = item.todo.as_ref().map(|todo| {
            let route = Route::of(["tasks", "item", todo]);
            row().child(
                link(
                    SharedString::from(todo.clone()),
                    cx.text("meet.minutes.openTask"),
                    move |_, window, cx| open(route.clone(), window, cx),
                    cx,
                )
                .named("open-todo"),
            )
        });
        column()
            .gap(px(3.))
            .text_size(px(13.))
            .child(owner)
            .child(due)
            .children(todo)
    }

    /// The passages a point rests on. Each leads to its place in the transcript.
    fn draw_cited(&self, item: &StructuredResultItem, cx: &mut Context<Self>) -> Option<Div> {
        let cited = self.cited(item, cx);
        if cited.is_empty() {
            return None;
        }
        let paint = cx.paint();
        let cited = cited.into_iter().map(|segment| {
            let id = segment.segment_id.clone();
            row()
                .id(SharedString::from(format!("cite {id}")))
                .role(gpui::Role::Link)
                .aria_label(segment.text.clone())
                .relative()
                .gap(px(8.))
                .px(px(8.))
                .py(px(4.))
                .rounded(px(6.))
                .cursor_pointer()
                .bg(paint.surface_container)
                .hover(|row| row.bg(paint.surface_container_high))
                .text_size(px(13.))
                .child(
                    div()
                        .flex_none()
                        .text_color(paint.primary)
                        .child(clock_of(segment.start_ms)),
                )
                .child(div().min_w_0().truncate().child(segment.text.clone()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.speech.update(cx, |speech, cx| speech.focus(&id, cx));
                }))
                .named(format!("cite {}", segment.segment_id))
        });
        let cited: Vec<_> = cited.collect();
        Some(column().gap(px(4.)).children(cited))
    }

    fn draw_draft(
        &self,
        draft: &Draft,
        item: &StructuredResultItem,
        cx: &mut Context<Self>,
    ) -> Div {
        let acts = item.kind == "action";
        let stale = self
            .summary
            .ready()
            .is_some_and(|summary| summary.revision != draft.revision);
        let suggested = item.suggested_due.as_ref();
        let suggested = suggested.and_then(|due| due.date.as_ref()?.parse::<Date>().ok());
        let uses = suggested.filter(|day| draft.day != Some(*day)).map(|day| {
            link(
                "use-date",
                cx.text("meet.minutes.useDate"),
                cx.listener(move |this, _, window, cx| {
                    if let Some(draft) = &mut this.draft {
                        draft.day = Some(day);
                        draft
                            .due
                            .update(cx, |due, cx| due.set_date(day, window, cx));
                        cx.notify();
                    }
                }),
                cx,
            )
            .named("use-date")
        });
        let doing = acts.then(|| {
            let owner = draft.owner.clone();
            let clears = (!owner.read(cx).chosen().is_empty()).then(|| {
                let owner = owner.clone();
                icon_button(
                    "clear-owner",
                    "person_off",
                    cx.text("meet.minutes.clearOwner"),
                )
                .on_click(move |_, window, cx| {
                    owner.update(cx, |owner, cx| owner.clear(window, cx));
                })
                .named("clear-owner")
            });
            column()
                .gap(px(10.))
                .child(field(
                    cx.text("meet.minutes.owner"),
                    row()
                        .items_start()
                        .gap(px(4.))
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .child(owner)
                                .named("point-owner"),
                        )
                        .children(clears),
                    cx,
                ))
                .child(field(
                    cx.text("meet.minutes.dueDate"),
                    column()
                        .gap(px(4.))
                        .child(
                            div()
                                .relative()
                                .child(DatePicker::new(&draft.due).cleanable(true))
                                .named("point-due"),
                        )
                        .children(uses),
                    cx,
                ))
        });
        let unsaid = draft.text.read(cx).value().trim().is_empty();
        column()
            .gap(px(10.))
            .child(
                div()
                    .relative()
                    .child(Textarea::new(&draft.text))
                    .named("point-text"),
            )
            .children(doing)
            .children(stale.then(|| trouble(cx.text("meet.detail.stale"), cx)))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        Button::new("save-point")
                            .small()
                            .primary()
                            .label(cx.text("meet.minutes.save"))
                            .loading(draft.busy)
                            .disabled(unsaid || stale)
                            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)))
                            .named("save-point"),
                    )
                    .child(
                        Button::new("leave-point")
                            .small()
                            .outline()
                            .label(cx.text("ui.cancel"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.draft = None;
                                cx.notify();
                            }))
                            .named("leave-point"),
                    ),
            )
    }
}
