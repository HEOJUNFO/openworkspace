//! What on this page has a name with the words the person typed, and what in the workspace says them.

use crate::{
    activity::Kind,
    overview::Overview,
    rows::{card, copy, head, line, note, tag},
};
use gpui::{Context, Div, SharedString, div, prelude::*, px};
use ows_api::knowledge::{Search, SearchInput};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{column, row, waiting_rows},
};
use std::time::Duration;

/// How long the person pauses before the workspace is asked.
const PAUSE: Duration = Duration::from_millis(350);
const PASSAGES: i64 = 20;

/// A thing with a name on this page.
pub struct Name {
    title: String,
    link: String,
    /// The card it is in.
    place: &'static str,
}

#[derive(Default)]
pub struct Found {
    names: Vec<Name>,
    passages: Loaded<Vec<Passage>>,
    turn: usize,
}
/// Words of something in the workspace.
struct Passage {
    text: String,
    link: String,
    at: i64,
}

impl Overview {
    fn words(&self, cx: &gpui::App) -> String {
        self.query.read(cx).value().trim().to_lowercase()
    }

    /// Looks for what was typed: at once on this page, and after a pause in the workspace.
    pub(crate) fn look(&mut self, cx: &mut Context<Self>) {
        self.found_names(cx);
        self.found.turn += 1;
        self.found.passages = Loaded::Waiting;
        let (turn, words) = (self.found.turn, self.words(cx));
        cx.notify();
        if words.is_empty() || !self.has("knowledge", cx) {
            self.found.passages = Loaded::Ready(vec![]);
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PAUSE).await;
            let _ = this.update(cx, |this, cx| {
                if this.found.turn != turn {
                    return;
                }
                let input = SearchInput {
                    query: words,
                    limit: Some(PASSAGES),
                    ..Default::default()
                };
                cx.call::<Search>(input, move |this, answer, _| {
                    if this.found.turn != turn {
                        return;
                    }
                    let passages = answer.map(|answer| {
                        let passages = answer.passages.into_iter();
                        let passages = passages.filter_map(|one| {
                            let resource = format!("{}/{}", one.resource.r#type, one.resource.id);
                            Some(Passage {
                                link: place_of(&resource)?,
                                text: one.text,
                                at: one.updated_at,
                            })
                        });
                        passages.collect()
                    });
                    this.found.passages.take(passages);
                });
            });
        })
        .detach();
    }

    pub(crate) fn found_names(&mut self, cx: &mut Context<Self>) {
        let words = self.words(cx);
        self.found.names.clear();
        if words.is_empty() {
            return;
        }
        let data = &self.data;
        let mut all: Vec<Name> = vec![];
        let mut add = |title: &str, link: &str, place: &'static str| {
            if title.to_lowercase().contains(&words) && !all.iter().any(|one| one.link == link) {
                all.push(Name {
                    title: title.to_owned(),
                    link: link.to_owned(),
                    place,
                });
            }
        };
        for (_, row) in self.task_rows(cx) {
            add(&row.title, &row.link, "tasks");
        }
        for (rows, place) in [
            (&data.approvals, "approvals"),
            (&data.sent, "approvals"),
            (&data.approved, "approvals"),
            (&data.flows, "flows"),
        ] {
            for row in rows.ready().into_iter().flat_map(|rows| &rows.rows) {
                add(&row.title, &row.link, place);
            }
        }
        for row in data.agenda.ready().into_iter().flat_map(|(rows, _)| rows) {
            add(&row.title, &row.link, "calendar");
        }
        for project in data.projects.ready().into_iter().flatten() {
            add(&project.title, &project.link, "projects");
        }
        for group in data.groups.ready().into_iter().flatten() {
            let link = format!("#/groups/{}", ows_ui::route::encode(&group.id));
            add(&group.name, &link, "groups");
        }
        for room in data.chat.ready().into_iter().flatten() {
            add(&room.title, &room.link, "chat");
        }
        for file in data.files.ready().into_iter().flatten() {
            add(&file.name, &file.link(), "drive");
        }
        for record in &self.worked.records {
            let place = record.kind.map_or("tasks", Kind::id);
            add(&record.title, &record.link, place);
        }
        all.truncate(60);
        self.found.names = all;
    }

    pub(crate) fn draw_found(&self, cx: &mut Context<Self>) -> Div {
        let names = self.found.names.iter().enumerate();
        let names: Vec<_> = names
            .map(|(at, one)| {
                let place = cx.text(&format!("workbench.title.{}", one.place));
                line(("found", at), &one.link, cx)
                    .child(copy(one.title.clone(), None, cx))
                    .child(tag(place, cx.paint().primary, cx))
                    .named(format!("found {}", one.title))
            })
            .collect();
        let none = names.is_empty();
        let reading = self.is_reading() && none;
        let passages = self.found.passages.ready();
        let said: Vec<_> = passages
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(at, one)| {
                let text: SharedString = one.text.replace('\n', " ").into();
                line(("passage", at), &one.link, cx)
                    .min_h(px(48.))
                    .child(copy(text, Some(cx.short(one.at).into()), cx))
                    .named(format!("passage {at}"))
            })
            .collect();
        let waits = matches!(self.found.passages, Loaded::Waiting);
        let failed = matches!(self.found.passages, Loaded::Failed(_));
        column()
            .w_full()
            .gap(px(16.))
            .child(
                card("found", cx)
                    .child(head(cx.text("workbench.results"), None, cx))
                    .children(reading.then(|| waiting_rows(3)))
                    .children((none && !reading).then(|| note(cx.text("workbench.noMatch"), cx)))
                    .children(names),
            )
            .children((waits || failed || !said.is_empty()).then(|| {
                card("passages", cx)
                    .child(head(cx.text("workbench.passages"), None, cx))
                    .children(waits.then(|| waiting_rows(3)))
                    .children(failed.then(|| {
                        row()
                            .gap(px(8.))
                            .child(div().child(cx.text("workbench.unavailable")))
                    }))
                    .children(said)
            }))
    }
}

/// Where something of the workspace is opened, by its type.
fn place_of(resource: &str) -> Option<String> {
    let (kind, id) = resource.split_once('/')?;
    let id = ows_ui::route::encode(id);
    Some(match kind {
        "drive.file" => format!("#/file/{id}"),
        "drive.folder" => format!("#/folder/{id}"),
        "chat.conversation" => format!("#/chat/c/{id}"),
        "calendar.event" => format!("#/calendar?event={id}"),
        "todos.item" => format!("#/tasks/item/{id}"),
        "projects.project" => format!("#/projects/p/{id}"),
        "approvals.request" => format!("#/approvals/{id}"),
        "meet.meeting" => format!("#/meet/{id}"),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_found_leads_to_its_place() {
        assert_eq!(place_of("drive.file/a b").as_deref(), Some("#/file/a%20b"));
        assert_eq!(place_of("mail.message/x"), None);
    }
}
