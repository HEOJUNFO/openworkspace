//! What the person's own agent brought back from the meetings it went to for them. Nobody else sees it.

use crate::page::parts::section;
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Render, SharedString, Styled, Subscription,
    Window, div, px,
};
use gpui_component::scroll::ScrollableElement;
use ows_api::meet::{AttendeeNotesList, AttendeeNotesListInput, attendee_notes_list::Note};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{
        card, chip, column, empty, failed, heading, main_head, quiet, row, symbol, waiting_rows,
    },
};

/// The most the page lists.
const RECENT: i64 = 10;

pub struct Notes {
    notes: Loaded<Vec<Note>>,
    _followed: Subscription,
}

impl Notes {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            notes: Loaded::Waiting,
            _followed: cx.follow(&["meet.attendee."], Self::read),
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = AttendeeNotesListInput {
            limit: Some(RECENT),
        };
        cx.read::<AttendeeNotesList>("", input, |this, answer, _| {
            this.notes.take(answer.map(|answer| answer.notes));
        });
    }

    fn draw_note(&self, note: &Note, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let title: SharedString = match &note.meeting_title {
            Some(title) => title.clone().into(),
            None => cx.text("meet.home.untitled"),
        };
        let agent = [("agent", (&note.agent_name).into())];
        let left = (note.left_reason.as_deref() == Some("person_joined"))
            .then(|| quiet(cx.text("meet.attend.notesPersonJoined"), cx));
        let spoke = note
            .spoke_update
            .then(|| quiet(cx.text("meet.attend.notesSpoke"), cx));
        let items = note.items.iter().map(|item| {
            let kind = cx.text(&format!("meet.attend.notesKind.{}", item.kind));
            let speaker = item.speaker.clone().map(|speaker| quiet(speaker, cx));
            row()
                .items_start()
                .gap(px(10.))
                .child(chip(
                    kind,
                    paint.surface_container_high,
                    paint.on_surface_variant,
                ))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(item.text.clone())
                        .children(speaker),
                )
        });
        card(cx)
            .relative()
            .p(px(16.))
            .gap(px(10.))
            .child(
                row()
                    .gap(px(8.))
                    .child(div().flex_1().min_w_0().child(section(title)))
                    .child(quiet(cx.long(note.created_at), cx)),
            )
            .child(
                row()
                    .gap(px(12.))
                    .child(quiet(cx.text_with("meet.attend.notesAgent", &agent), cx))
                    .children(spoke)
                    .children(left),
            )
            .child(note.summary.clone())
            .children(items.collect::<Vec<_>>())
            .named(format!("note {}", note.id))
            .into_any_element()
    }
}

impl Render for Notes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.notes {
            Loaded::Waiting => waiting_rows(4).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(notes) if notes.is_empty() => empty(
                "smart_toy",
                cx.text("meet.attend.noNotes"),
                Some(cx.text("meet.attend.lobbyLine")),
                cx,
            )
            .relative()
            .named("no-notes")
            .into_any_element(),
            Loaded::Ready(notes) => {
                let notes: Vec<_> = notes.iter().map(|note| self.draw_note(note, cx)).collect();
                column()
                    .size_full()
                    .overflow_y_scrollbar()
                    .gap(px(12.))
                    .p(px(16.))
                    .children(notes)
                    .into_any_element()
            }
        };
        column()
            .size_full()
            .child(
                main_head(cx)
                    .child(heading(cx.text("meet.attend.notesHeading")))
                    .child(symbol("lock").size(px(16.)))
                    .child(quiet(cx.text("meet.attend.notesPrivacy"), cx)),
            )
            .child(div().flex_1().min_h_0().child(body))
    }
}
