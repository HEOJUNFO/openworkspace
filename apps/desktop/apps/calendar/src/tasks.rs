//! The to-dos among the events: finishing one, opening it where to-dos are, and moving it with the keys.

use crate::{Calendar, drag::Held};
use gpui::{Context, KeyDownEvent, Window};
use ows_api::todos::{ItemComplete, ItemCompleteInput, ItemReopen, ItemReopenInput};
use ows_ui::{
    Answer, Calls, Route, Words, open,
    parts::{toast, toast_problem},
};

impl Calendar {
    /// Finishes a to-do, or opens it again. One with open steps asks about them where to-dos are.
    pub(crate) fn finish(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.todos.iter().find(|item| item.id == id) else {
            return;
        };
        let item_id = item.id.clone();
        if item.state == "done" {
            let input = ItemReopenInput { item: item_id };
            return cx.call_in::<ItemReopen>(window, input, |this, answer, window, cx| {
                this.finished(answer.map(|_| ()), "calendar.tasks.reopened", window, cx);
            });
        }
        if item.steps.total > item.steps.done {
            return self.open_todo(id, window, cx);
        }
        let input = ItemCompleteInput {
            item: item_id,
            ..Default::default()
        };
        cx.call_in::<ItemComplete>(window, input, |this, answer, window, cx| {
            this.finished(answer.map(|_| ()), "calendar.tasks.completed", window, cx);
        });
    }
    fn finished(
        &mut self,
        answer: Answer<()>,
        said: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(()) => toast(cx.text(said), window, cx),
            Err(error) => toast_problem(&error, window, cx),
        }
        self.read_todos(cx);
    }

    /// A to-do has its place in the app To-dos.
    pub(crate) fn open_todo(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let route = Route::of(["tasks", "item", id]);
        window.defer(cx, move |window, cx| open(route, window, cx));
    }

    /// The arrows move a planned to-do by a quarter of an hour or a day; with Shift they move its end.
    pub(crate) fn nudge(
        &mut self,
        held: &Held,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let whole_day = self.is_due_date(held);
        let shift = event.keystroke.modifiers.shift && matches!(held, Held::Plan(_));
        let (days, minutes, longer) = match event.keystroke.key.as_str() {
            "up" if shift => (0, 0, -15),
            "down" if shift => (0, 0, 15),
            "up" if !whole_day => (0, -15, 0),
            "down" if !whole_day => (0, 15, 0),
            "left" => (-1, 0, 0),
            "right" => (1, 0, 0),
            _ => return,
        };
        cx.stop_propagation();
        self.shift(held, days, minutes, longer, window, cx);
    }
    /// Whether it is due on a day, and not at a time.
    fn is_due_date(&self, held: &Held) -> bool {
        let Held::Due(id) = held else { return false };
        self.todos
            .iter()
            .find(|item| item.id == *id)
            .and_then(|item| item.due.as_ref())
            .is_some_and(|due| due.at.is_none())
    }
}
