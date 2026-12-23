//! What can be made at once of the projects a notice names: a table to follow them up with, and slides for the talk about
//! them. The person sees every row and slide first; nothing is written before they keep it.

use crate::notices::Notices;
use gpui::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window,
    div, px,
};
use gpui_component::Sizable;
use ows_api::copilot::agent_conversation_get::{AgendaItem, Project};
use ows_ui::{
    Calls, Named, Paints, Route, When, Words,
    board::press,
    cards::{front, line, lines},
    open,
    parts::{Ask, column, heading, quiet, row, toast_problem},
};
use serde_json::{Value, json};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
struct Slide {
    title: String,
    body: Vec<String>,
    notes: Vec<String>,
}
#[derive(Clone, Debug, PartialEq)]
enum Draft {
    Table(Vec<Vec<String>>),
    Slides(Vec<Slide>),
}

/// The time the agent suggests for a task, or why there is none.
pub fn time(slot: &AgendaItem, cx: &App) -> String {
    let at = |text: &str| text.parse::<jiff::Timestamp>().ok();
    let block = slot.block.as_ref();
    let block = block.and_then(|block| Some((at(&block.start_at)?, at(&block.end_at)?)));
    match (block, slot.blocked) {
        (Some((start, end)), _) => {
            let clock = cx.clock();
            clock.span(start.as_millisecond(), end.as_millisecond())
        }
        (None, Some(true)) => cx.text("copilot.projectAlert.blocked").to_string(),
        (None, _) => cx.text("copilot.projectAlert.noTime").to_string(),
    }
}
fn on_one_line(text: &str) -> String {
    text.split(['\r', '\n'])
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(" ")
}
/// Words of a person stay words in a table, also where they look like a formula.
fn literal(text: String) -> String {
    match text.trim_start().starts_with(['=', '+', '@', '-']) {
        true => format!("'{text}"),
        false => text,
    }
}

fn drafts(projects: &[Project], agenda: &[AgendaItem], cx: &App) -> Vec<Draft> {
    let head = ["project", "issue", "target", "action", "time", "source"];
    let head = head.map(|name| cx.text(&format!("copilot.material.{name}")).to_string());
    let mut rows = vec![head.to_vec()];
    let mut slides = vec![];
    let mut covered: HashSet<&str> = HashSet::new();
    let titled = |id: &str, title: &str| cx.text_with(id, &[("title", title.into())]).to_string();
    let task = |id: &str| Route::of(["calendar", "tasks", "item", id]).to_string();
    for project in projects {
        let page = Route::of(["projects", "p", &project.id]).with("section", "progress");
        let (mut body, mut notes) = (vec![], vec![]);
        for item in &project.items {
            let date = item.date.parse::<jiff::civil::Date>();
            let date = date.map_or(item.date.clone(), |date| cx.clock().date_of(date));
            let given = [("title", (&item.title).into()), ("date", date.into())];
            let issue = format!("copilot.projectAlert.{}", item.kind);
            let mut issue = cx.text_with(&issue, &given).to_string();
            if item.count > 1 {
                let more = [("count", (item.count - 1).into())];
                issue.push(' ');
                issue.push_str(&cx.text_with("copilot.projectAlert.more", &more));
            }
            let action = match (&item.overlap_with, &item.prerequisite, &item.open_task) {
                (Some(next), ..) => titled("copilot.material.compare", &next.title),
                (_, Some(next), _) => titled("copilot.material.verify", &next.title),
                (.., Some(next)) => titled("copilot.material.check", &next.title),
                _ if item.task_id.is_some() => titled("copilot.material.check", &item.title),
                _ => cx.text("copilot.material.confirm").to_string(),
            };
            let first = item.prerequisite.as_ref().or(item.open_task.as_ref());
            let first = first.map(|task| &task.id).or(item.task_id.as_ref());
            let slot = agenda.iter().find(|slot| Some(&slot.task_id) == first);
            let when = slot.map_or(String::new(), |slot| {
                match covered.insert(slot.task_id.as_str()) {
                    true => time(slot, cx),
                    false => titled("copilot.material.sameBlock", &slot.title),
                }
            });
            let source = item.task_id.as_deref().map_or(page.to_string(), task);
            let cells = [&project.title, &issue, &item.date, &action, &when, &source];
            rows.push(cells.into_iter().cloned().map(literal).collect());
            body.push(on_one_line(&issue));
            let said = [on_one_line(&action), when];
            let said: Vec<_> = said.into_iter().filter(|text| !text.is_empty()).collect();
            notes.push(said.join(" \u{b7} "));
        }
        for slot in agenda.iter().filter(|slot| slot.project_id == project.id) {
            if covered.insert(slot.task_id.as_str()) {
                let action = titled("copilot.material.check", &slot.title);
                let cells = [
                    &project.title,
                    &slot.title,
                    "",
                    &action,
                    &time(slot, cx),
                    &task(&slot.task_id),
                ];
                rows.push(cells.map(|cell| literal(cell.to_owned())).to_vec());
            }
        }
        if !body.is_empty() {
            let rest = body.split_off(body.len().min(3));
            slides.push(Slide {
                title: on_one_line(&project.title),
                body,
                notes: rest
                    .into_iter()
                    .chain(notes)
                    .filter(|note| !note.is_empty())
                    .collect(),
            });
        }
    }
    // One task that is late needs no talk. A deadline, or more than one project, does.
    let pressing = ["deadline", "approaching", "today", "milestone", "missed"];
    let mut items = projects.iter().flat_map(|project| &project.items);
    let review = projects.len() > 1 || items.any(|item| pressing.contains(&item.kind.as_str()));
    let mut drafts = vec![];
    if rows.len() > 2 || review {
        drafts.push(Draft::Table(rows));
    }
    if review && !slides.is_empty() {
        let first = |slide: &Slide| format!("{} \u{b7} {}", slide.title, slide.body[0]);
        let order: Vec<_> = slides.iter().map(first).collect();
        let times = agenda.iter().filter(|slot| slot.block.is_some()).take(3);
        let times =
            times.map(|slot| format!("{} \u{b7} {}", on_one_line(&slot.title), time(slot, cx)));
        let times: Vec<_> = times.collect();
        let body = match times.is_empty() {
            true => order.iter().take(3).cloned().collect(),
            false => {
                let lead = cx.text("copilot.material.suggested").to_string();
                std::iter::once(lead).chain(times).collect()
            }
        };
        let title = cx.text("copilot.material.brief").to_string();
        let cover = Slide {
            title,
            body,
            notes: order,
        };
        drafts.push(Draft::Slides(
            std::iter::once(cover).chain(slides).collect(),
        ));
    }
    drafts
}

impl Draft {
    fn name(&self, cx: &App) -> SharedString {
        cx.text(match self {
            Self::Table(_) => "copilot.material.tracker",
            Self::Slides(_) => "copilot.material.brief",
        })
    }
    fn count(&self, cx: &App) -> SharedString {
        match self {
            Self::Table(rows) => {
                let count = [("count", (rows.len() - 1).into())];
                cx.text_with("copilot.material.rows", &count)
            }
            Self::Slides(slides) => {
                let count = [("count", slides.len().into())];
                cx.text_with("copilot.material.slides", &count)
            }
        }
    }
    /// The draft as the workspace makes a file of it.
    fn file(&self, name: &str) -> Value {
        match self {
            Self::Table(rows) => json!({ "kind": "sheet", "name": name, "rows": rows }),
            Self::Slides(slides) => {
                let slides = slides.iter().map(|slide| {
                    let (body, notes) = (slide.body.join("\n"), slide.notes.join("\n"));
                    json!({ "title": slide.title, "body": body, "notes": notes })
                });
                let slides: Vec<_> = slides.collect();
                json!({ "kind": "slide", "name": name, "slides": slides })
            }
        }
    }
    fn preview(&self, cx: &App) -> AnyElement {
        let paint = cx.paint();
        let framed = |inner: gpui::Div| {
            inner
                .border_1()
                .border_color(paint.outline_variant)
                .rounded(px(8.))
        };
        match self {
            Self::Table(rows) => {
                // The last column is where it is from, which a person does not read.
                let rows = rows.iter().enumerate().map(|(at, cells)| {
                    let cells = cells.iter().take(cells.len() - 1);
                    let cells = cells.map(|cell| {
                        let cell = SharedString::from(cell);
                        div().flex_1().min_w_0().px(px(8.)).py(px(6.)).child(cell)
                    });
                    let line = row().items_start().text_size(px(13.)).children(cells);
                    match at {
                        0 => line
                            .bg(paint.surface_container)
                            .font_weight(FontWeight::MEDIUM),
                        _ => line.border_t_1().border_color(paint.outline_variant),
                    }
                });
                framed(column().children(rows)).into_any_element()
            }
            Self::Slides(slides) => {
                let count = slides.len();
                let slides = slides.iter().enumerate().map(|(at, slide)| {
                    let points = slide.body.iter().map(|point| {
                        let words = div().flex_1().min_w_0().child(SharedString::from(point));
                        row()
                            .items_start()
                            .gap(px(8.))
                            .child("\u{2022}")
                            .child(words)
                    });
                    framed(column())
                        .p(px(12.))
                        .gap(px(6.))
                        .child(quiet(format!("{} / {count}", at + 1), cx))
                        .child(heading(slide.title.clone()))
                        .children(points)
                        .child(quiet(slide.notes.join("\n"), cx))
                });
                column().gap(px(10.)).children(slides).into_any_element()
            }
        }
    }
}

/// The drafts under a notice. None where there is nothing worth a file.
pub fn material(
    projects: &[Project],
    agenda: &[AgendaItem],
    cx: &mut Context<Notices>,
) -> Option<AnyElement> {
    let drafts = drafts(projects, agenda, cx);
    if drafts.is_empty() {
        return None;
    }
    let rows = drafts.into_iter().map(|draft| {
        let (icon, named) = match draft {
            Draft::Table(_) => ("table_chart", "look at tracker"),
            Draft::Slides(_) => ("slideshow", "look at briefing"),
        };
        let (name, count) = (draft.name(cx), draft.count(cx));
        let look = press("look-at-draft", "copilot.sheetAi.preview", cx)
            .small()
            .on_click(cx.listener(move |_, _, window, cx| keep(draft.clone(), window, cx)))
            .named(named);
        let actions = vec![look.into_any_element()];
        line(Some(front(icon, cx)), name, [count], actions, cx).into_any_element()
    });
    let rows = rows.collect();
    let prepared = column()
        .gap(px(6.))
        .child(heading(cx.text("copilot.material.prepared")))
        .child(lines(rows, cx));
    Some(prepared.into_any_element())
}

/// Shows a draft whole, and makes the file once the person says so.
fn keep(draft: Draft, window: &mut Window, cx: &mut Context<Notices>) {
    let name = draft.name(cx);
    let view = cx.entity();
    let shown = draft.clone();
    Ask::new(name.clone(), cx.text("copilot.material.save"))
        .width(720.)
        .open(
            move |_, cx| shown.preview(cx),
            move |window, cx| {
                let file = draft.file(&name);
                view.update(cx, |_, cx| {
                    cx.work_in(
                        window,
                        move |api| api.call_value("office.document.create", &file),
                        |_, made, window, cx| match made {
                            Ok(made) => {
                                let id = made["id"].as_str().unwrap_or_default();
                                open(Route::of(["file", id]), window, cx);
                            }
                            Err(error) => toast_problem(&error, window, cx),
                        },
                    );
                });
                true
            },
            window,
            cx,
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_looks_like_a_formula_stays_words() {
        assert_eq!(literal("=SUM(A1)".into()), "'=SUM(A1)");
        assert_eq!(literal(" -5".into()), "' -5");
        assert_eq!(literal("Line 4".into()), "Line 4");
    }

    #[test]
    fn a_slide_keeps_its_points_and_notes() {
        let slide = Slide {
            title: "Line 4".into(),
            body: vec!["Late".into(), "Open".into()],
            notes: vec!["Ask Lin".into()],
        };
        let file = Draft::Slides(vec![slide]).file("Briefing");
        assert_eq!(file["slides"][0]["body"], "Late\nOpen");
        assert_eq!(file["kind"], "slide");
    }
}
