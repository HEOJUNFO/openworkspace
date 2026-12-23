//! The project's requests for approval: how each stands, who has to decide, and links to those that are elsewhere.

use std::sync::Arc;

use gpui::{
    AnyElement, App, Context, Entity, FontWeight, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Selectable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
};
use ows_api::Value;
use ows_ui::{
    Loaded, Named, Paints, Route, When, Words, open,
    parts::{Ask, Pressed, column, confirm, empty, icon_button, quiet, row, symbol, waiting_rows},
    people::person,
};

use crate::{
    bits::{request_chip, small},
    goal::{Asked, Goal, Record, Request, Step},
    link,
    sources::Kind,
};

const FILTERS: [&str; 4] = ["all", "mine", "others", "closed"];
/// What a preview shows of a request: more is read in the request itself.
const ANSWERS: usize = 3;

pub struct Requests {
    goal: Entity<Goal>,
    filter: &'static str,
    _heard: Subscription,
}
impl Requests {
    pub fn new(goal: Entity<Goal>, cx: &mut Context<Self>) -> Self {
        let heard = cx.observe(&goal, |_, _, cx| cx.notify());
        Self {
            goal,
            filter: "all",
            _heard: heard,
        }
    }

    fn draw_line(&self, one: &Asked, cx: &App) -> AnyElement {
        let paint = cx.paint();
        let line = row()
            .id(SharedString::from(one.binding.id.clone()))
            .relative()
            .min_h(px(52.))
            .gap(px(12.))
            .px(px(10.))
            .border_t_1()
            .border_color(paint.outline_variant);
        let Some(request) = &one.request else {
            return line
                .child(quiet(cx.text("projects.panel.unavailable"), cx))
                .into_any_element();
        };
        let active = request.steps.iter().find(|step| step.status == "active");
        let active = active.filter(|_| request.status == "pending");
        let stage = match active {
            Some(step) => row()
                .gap(px(6.))
                .child(div().min_w_0().truncate().child(step.label.clone()))
                .children(
                    step.assigned_users
                        .iter()
                        .take(3)
                        .map(|user| person(&user.user_id, user.name.clone(), None, 20., cx)),
                ),
            None if request.status == "returned" => row().child(cx.text("projects.approval.edit")),
            None => row().child(quiet("\u{2014}", cx)),
        };
        let (goal, shown) = (self.goal.clone(), one.clone());
        let template = request
            .template_name
            .clone()
            .filter(|name| !name.is_empty());
        line.pressed(paint.focus_ring)
            .hover(|line| line.bg(paint.surface_hover))
            .on_click(move |_, window, cx| preview(&goal, &shown, window, cx))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(request.title.clone()),
                    )
                    .children(template.map(|name| small(name, false, cx))),
            )
            .child(
                row()
                    .w(px(150.))
                    .min_w_0()
                    .gap(px(6.))
                    .child(person(
                        &request.requester_id,
                        request.requester_name.clone(),
                        None,
                        22.,
                        cx,
                    ))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(request.requester_name.clone()),
                    ),
            )
            .child(stage.w(px(170.)).min_w_0())
            .child(quiet(cx.short(request.updated_at), cx).w(px(90.)))
            .child(row().w(px(100.)).child(request_chip(&request.status, cx)))
            .named(format!("request {}", request.title))
            .into_any_element()
    }
}
impl Render for Requests {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let asked = self.goal.read(cx).asked.clone();
        let edits = self
            .goal
            .read(cx)
            .ready()
            .is_some_and(|goal| goal.editable());
        let all = asked.ready().cloned().unwrap_or_default();
        let of = |filter: &str, one: &Asked| {
            filter == "all"
                || one
                    .request
                    .as_ref()
                    .is_some_and(|request| request.bucket() == filter)
        };
        let filters = FILTERS.map(|filter| {
            let count = all.iter().filter(|one| of(filter, one)).count();
            let label = cx.text(&format!("projects.approval.filter.{filter}"));
            Button::new(filter)
                .outline()
                .small()
                .selected(self.filter == filter)
                .label(format!("{label} {count}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.filter = filter;
                    cx.notify();
                }))
                .named(format!("requests {filter}"))
        });
        let (linked, begun) = (self.goal.clone(), self.goal.read(cx).id.clone());
        let acts = edits.then(|| {
            row()
                .gap(px(6.))
                .child(
                    Button::new("link-request")
                        .outline()
                        .small()
                        .icon(symbol("link").size(px(16.)))
                        .label(cx.text("projects.approval.link"))
                        .on_click(move |_, window, cx| {
                            link::open(&linked, Kind::Request, window, cx)
                        })
                        .named("link-request"),
                )
                .child(
                    Button::new("start-request")
                        .primary()
                        .small()
                        .icon(symbol("add").size(px(16.)))
                        .label(cx.text("projects.approval.start"))
                        .on_click(move |_, window, cx| {
                            let to = Route::of(["approvals", "new"]).with("project", &begun);
                            open(to, window, cx);
                        })
                        .named("start-request"),
                )
        });
        let center = Button::new("approval-center")
            .ghost()
            .small()
            .label(cx.text("projects.approval.center"))
            .icon(symbol("chevron_right").size(px(14.)))
            .on_click(|_, window, cx| open(Route::of(["approvals"]), window, cx))
            .named("approval-center");
        let refresh = icon_button(
            "refresh-requests",
            "refresh",
            cx.text("projects.panel.refresh"),
        )
        .on_click(cx.listener(|this, _, _, cx| this.goal.update(cx, |goal, cx| goal.read(cx))))
        .named("refresh-requests");
        let shown = all
            .iter()
            .filter(|one| of(self.filter, one))
            .collect::<Vec<_>>();
        let body = match &asked {
            Loaded::Ready(_) if shown.is_empty() => {
                let words = if all.is_empty() {
                    "projects.approval.empty"
                } else {
                    "projects.approval.none"
                };
                empty("approval", cx.text(words), None, cx)
                    .h(px(260.))
                    .into_any_element()
            }
            Loaded::Ready(_) => {
                let title = |label: &str| small(cx.text(label), false, cx);
                column()
                    .relative()
                    .child(
                        row()
                            .gap(px(12.))
                            .px(px(10.))
                            .pb(px(6.))
                            .child(title("projects.approval.request").flex_1())
                            .child(title("projects.approval.requester").w(px(150.)))
                            .child(title("projects.approval.stage").w(px(170.)))
                            .child(title("projects.approval.updated").w(px(90.)))
                            .child(title("projects.approval.status").w(px(100.))),
                    )
                    .children(shown.iter().map(|one| self.draw_line(one, cx)))
                    .named("requests")
                    .into_any_element()
            }
            _ => waiting_rows(4).into_any_element(),
        };
        column()
            .gap(px(14.))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(row().gap(px(4.)).children(filters))
                    .child(div().flex_1())
                    .child(center)
                    .child(refresh)
                    .children(acts),
            )
            .child(body)
    }
}

/// The first answers that are plain words or numbers, with the question of each.
fn answers(request: &Request) -> Vec<(String, String)> {
    let schema = &request.form_schema;
    let list = |name: &str| {
        schema[name]
            .as_array()
            .filter(|all| !all.is_empty())
            .cloned()
    };
    let fields = list("fields").or(list("questions")).unwrap_or_default();
    let written = |field: &Value| {
        let value = &request.form_values[field["id"].as_str()?];
        let words = match field["type"].as_str()? {
            "number" => value.as_f64()?.to_string(),
            "paragraph" | "short_text" | "short_answer" => value.as_str()?.trim().to_owned(),
            _ => return None,
        };
        let label = field["label"].as_str().or(field["title"].as_str())?;
        // A link within the workspace says nothing here.
        (!words.is_empty() && !words.starts_with("#/")).then(|| (label.to_owned(), words))
    };
    fields.iter().filter_map(written).take(ANSWERS).collect()
}

fn draw_step(step: &Step, cx: &App) -> impl IntoElement + use<> {
    let paint = cx.paint();
    let decided = step.decisions.iter().map(|one| {
        let known = step
            .assigned_users
            .iter()
            .find(|user| user.user_id == one.user_id);
        let name = one
            .user_name
            .clone()
            .or(known.map(|user| user.name.clone()));
        let name = name.unwrap_or_default();
        let how = cx.text(&format!("projects.approval.step.{}", one.decision));
        column()
            .gap(px(2.))
            .child(
                row()
                    .gap(px(6.))
                    .child(person(&one.user_id, name.clone(), None, 20., cx))
                    .child(div().child(name))
                    .child(small(how, false, cx))
                    .child(small(cx.long(one.decided_at), false, cx)),
            )
            .children(
                one.comment
                    .clone()
                    .filter(|words| !words.is_empty())
                    .map(|words| div().pl(px(26.)).child(words)),
            )
    });
    let decided = decided.collect::<Vec<_>>();
    let waits = step
        .assigned_users
        .iter()
        .filter(|_| decided.is_empty())
        .map(|user| {
            row()
                .gap(px(6.))
                .child(person(&user.user_id, user.name.clone(), None, 20., cx))
                .child(div().child(user.name.clone()))
        });
    let waits = waits.collect::<Vec<_>>();
    let state = cx.text(&format!("projects.approval.step.{}", step.status));
    column()
        .gap(px(6.))
        .pl(px(12.))
        .border_l_2()
        .border_color(if step.status == "active" {
            paint.primary
        } else {
            paint.outline_variant
        })
        .child(
            row()
                .justify_between()
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(step.label.clone()),
                )
                .child(small(state, false, cx)),
        )
        .child(row().flex_wrap().gap(px(12.)).children(waits))
        .children(decided)
}

/// A request at a glance. It is decided and changed in Approvals, where all of it is.
pub fn preview(goal: &Entity<Goal>, one: &Asked, window: &mut Window, cx: &mut App) {
    let Some(request) = one.request.clone().map(Arc::new) else {
        return;
    };
    let record = goal.read(cx).ready();
    let editable = record.as_ref().is_some_and(|goal| goal.editable());
    let held = record.is_some_and(|goal| goal.keeps() == Some(true));
    let act = match request.bucket() {
        "mine" => "projects.approval.process",
        _ => "projects.approval.view",
    };
    let (goal, binding) = (goal.clone(), one.binding.clone());
    let to = Route::of(["approvals", request.id.as_str()]);
    let shown = request.clone();
    Ask::new(request.title.clone(), cx.text(act))
        .width(560.)
        .open(
            move |_, cx| {
                let request = &shown;
                // What was taken back or returned keeps its route, where nobody is asked any more.
                let pending = request.status == "pending";
                let steps = request
                    .steps
                    .iter()
                    .filter(|step| pending || step.status != "active" && step.status != "waiting");
                let steps = steps.map(|step| draw_step(step, cx)).collect::<Vec<_>>();
                let said = answers(request).into_iter().map(|(label, words)| {
                    column()
                        .gap(px(2.))
                        .child(quiet(label, cx))
                        .child(div().line_clamp(4).child(words))
                });
                let unlink = (editable && !held).then(|| {
                    let (goal, binding, title) =
                        (goal.clone(), binding.clone(), request.title.clone());
                    Button::new("unlink-request")
                        .outline()
                        .small()
                        .label(cx.text("projects.panel.unlink"))
                        .on_click(move |_, window, cx| {
                            window.close_dialog(cx);
                            let (goal, binding) = (goal.clone(), binding.clone());
                            confirm(
                                cx.text_with(
                                    "projects.approval.unlinkConfirm",
                                    &[("title", title.clone().into())],
                                ),
                                cx.text("projects.approval.unlinkNote"),
                                cx.text("projects.approval.unlinkNow"),
                                true,
                                move |window, cx| {
                                    goal.update(cx, |goal, cx| goal.unlink(&binding, window, cx));
                                },
                                window,
                                cx,
                            );
                        })
                        .named("unlink-request")
                });
                column()
                    .gap(px(14.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(request_chip(&request.status, cx))
                            .child(person(
                                &request.requester_id,
                                request.requester_name.clone(),
                                None,
                                22.,
                                cx,
                            ))
                            .child(div().child(request.requester_name.clone()))
                            .child(quiet(cx.long(request.created_at), cx)),
                    )
                    .children(said)
                    .children((!steps.is_empty()).then(|| {
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child(cx.text("projects.approval.steps"))
                    }))
                    .child(
                        column()
                            .id("steps")
                            .gap(px(12.))
                            .max_h(px(320.))
                            .overflow_y_scroll()
                            .children(steps),
                    )
                    .children(
                        (editable && held).then(|| quiet(cx.text("projects.head.protected"), cx)),
                    )
                    .children(unlink.map(|unlink| row().child(unlink)))
                    .into_any_element()
            },
            move |window, cx| {
                window.close_dialog(cx);
                open(to.clone(), window, cx);
                false
            },
            window,
            cx,
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_preview_shows_plain_answers() {
        let request = Request {
            form_schema: json!({ "fields": [
                { "id": "a", "label": "Reason", "type": "paragraph" },
                { "id": "b", "label": "Nights", "type": "number" },
                { "id": "c", "label": "Files", "type": "attachment" },
                { "id": "d", "label": "Earlier", "type": "short_text" },
                { "id": "e", "label": "Empty", "type": "short_text" },
            ] }),
            form_values: json!({ "a": " A visit ", "b": 2, "c": "x", "d": "#/approvals/1", "e": " " }),
            ..Request::default()
        };
        let shown = answers(&request);
        let expected = [("Reason", "A visit"), ("Nights", "2")];
        assert_eq!(shown, expected.map(|(a, b)| (a.to_owned(), b.to_owned())));
    }
}
