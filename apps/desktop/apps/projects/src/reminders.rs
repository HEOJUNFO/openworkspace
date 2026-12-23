//! The reminders of a project: at a time, or when a file of it changes.

use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable, WindowExt,
    button::{Button, ButtonVariants},
    date_picker::{DatePicker, DatePickerState},
    input::InputState,
};
use jiff::civil::Time;
use ows_api::projects::{self as api, project_watch_list::Watch};
use ows_ui::{
    Calls, Loaded, Named, When, Words,
    parts::{Ask, card, column, failed, field, quiet, row, symbol, waiting_rows},
    pick::{choice_button, time_button},
};
use serde_json::json;

use crate::{
    bits::{head, line, plain_chip, small},
    form::written,
    goal::{Goal, Record, WatchCreate, zone},
    sources::{FILE, ms, stamp},
};

pub struct Reminders {
    goal: Entity<Goal>,
    watches: Loaded<Vec<Watch>>,
    _heard: [Subscription; 2],
}
impl Reminders {
    pub fn new(goal: Entity<Goal>, cx: &mut Context<Self>) -> Self {
        let heard = [
            cx.observe(&goal, |_, _, cx| cx.notify()),
            cx.follow(&["projects."], |this, cx| this.read(cx)),
        ];
        let mut reminders = Self {
            goal,
            watches: Loaded::Waiting,
            _heard: heard,
        };
        reminders.read(cx);
        reminders
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = api::ProjectWatchListInput {
            project_id: self.goal.read(cx).id.clone(),
            status: None,
        };
        cx.call::<api::ProjectWatchList>(input, |this, answer, _| {
            this.watches.take(answer.map(|answer| answer.watches));
        });
    }
    /// Those that came true and wait for someone to act.
    pub fn due(&self) -> Vec<Watch> {
        let all = self.watches.ready().into_iter().flatten();
        all.filter(|watch| watch.status == "triggered")
            .cloned()
            .collect()
    }
    fn dismiss(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.goal.update(cx, |goal, cx| {
            let input = api::ProjectWatchDismissInput {
                project_id: goal.id.clone(),
                watch_id: id,
            };
            goal.change::<api::ProjectWatchDismiss>(input, window, cx, |_, _, _, _| {});
        });
    }
    fn draw_watch(&self, watch: &Watch, edits: bool, cx: &mut Context<Self>) -> AnyElement {
        let paint_urgent = watch.status == "triggered";
        let at = watch.target["triggerAt"].as_str().and_then(ms);
        let kind = cx.text(&format!("projects.workspace.watchKind.{}", watch.kind));
        let status = cx.text(&format!("projects.workspace.watchStatus.{}", watch.status));
        let under = match at {
            Some(at) => format!("{kind} \u{b7} {}", cx.long(at)),
            None => kind.to_string(),
        };
        let state = if paint_urgent {
            small(status, true, cx).into_any_element()
        } else {
            plain_chip(status, cx).into_any_element()
        };
        let id = watch.id.clone();
        let dismiss = (edits && watch.status == "watching").then(|| {
            Button::new(SharedString::from(format!("dismiss {id}")))
                .ghost()
                .xsmall()
                .label(cx.text("projects.workspace.dismissWatch"))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.dismiss(id.clone(), window, cx);
                }))
                .named(format!("dismiss {}", watch.condition_summary))
        });
        line(
            format!("reminder {}", watch.condition_summary),
            symbol("schedule").size(px(18.)),
            watch.condition_summary.clone(),
            Some(small(under, false, cx).into_any_element()),
            Some(
                row()
                    .gap(px(6.))
                    .child(state)
                    .children(dismiss)
                    .into_any_element(),
            ),
            None,
            cx,
        )
    }
}
impl Render for Reminders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let edits = self
            .goal
            .read(cx)
            .ready()
            .is_some_and(|goal| goal.editable());
        let add = edits.then(|| {
            Button::new("new-reminder")
                .outline()
                .small()
                .icon(symbol("add").size(px(16.)))
                .label(cx.text("projects.workspace.addWatchToggle"))
                .on_click(cx.listener(|this, _, window, cx| ask(&this.goal, window, cx)))
                .named("new-reminder")
        });
        let title = cx.text("projects.watchList");
        let body = match &self.watches {
            Loaded::Waiting => waiting_rows(1),
            Loaded::Failed(error) => failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx),
            Loaded::Ready(watches) if watches.is_empty() => {
                quiet(cx.text("projects.noReminders"), cx)
            }
            Loaded::Ready(watches) => {
                let lines = watches.iter().map(|one| self.draw_watch(one, edits, cx));
                column().children(lines.collect::<Vec<_>>())
            }
        };
        card(cx)
            .relative()
            .p(px(16.))
            .gap(px(8.))
            .child(head(title, row().children(add)))
            .child(body)
            .named("reminders")
    }
}

/// Asks what to be reminded of, and when.
struct Reminder {
    words: Entity<InputState>,
    /// The file whose change reminds. Without one it is a time.
    file: String,
    files: Vec<(String, SharedString)>,
    day: Entity<DatePickerState>,
    time: Time,
}
fn ask(goal: &Entity<Goal>, window: &mut Window, cx: &mut App) {
    let known = goal.read(cx).files.ready().cloned().unwrap_or_default();
    let mut files = vec![(String::new(), cx.text("projects.watchTime"))];
    files.extend(known.iter().map(|(id, file)| {
        let words = cx.text_with(
            "projects.watchChanges",
            &[("name", file.name.clone().into())],
        );
        (id.clone(), words)
    }));
    let hint = cx.text("projects.workspace.watchPlaceholder");
    let words = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
    words.update(cx, |words, cx| words.focus(window, cx));
    let day = cx.new(|cx| DatePickerState::new(window, cx));
    if let Ok(tomorrow) = cx.clock().now().date().tomorrow() {
        day.update(cx, |day, cx| day.set_date(tomorrow, window, cx));
    }
    let reminder = cx.new(|_| Reminder {
        words,
        file: String::new(),
        files,
        day,
        time: Time::constant(9, 0, 0, 0),
    });
    let (goal, shown) = (goal.clone(), reminder.clone());
    Ask::new(
        cx.text("projects.workspace.addWatchToggle"),
        cx.text("projects.workspace.addWatchSubmit"),
    )
    .width(520.)
    .open(
        move |_, _| shown.clone().into_any_element(),
        move |window, cx| {
            let asked = reminder.read(cx);
            let words = asked.words.read(cx).value().trim().to_owned();
            let (kind, target) = if asked.file.is_empty() {
                let at = asked.day.read(cx).date().start().and_then(|day| {
                    let at = day.to_datetime(asked.time);
                    at.to_zoned_datetime(zone(cx)).ok()
                });
                let Some(at) = at else { return false };
                let at = stamp(at.timestamp().as_millisecond());
                ("date", json!({ "triggerAt": at }))
            } else {
                let target = json!({ "resourceType": FILE, "resourceId": asked.file });
                ("file_change", target)
            };
            if words.is_empty() {
                asked
                    .words
                    .clone()
                    .update(cx, |words, cx| words.focus(window, cx));
                return false;
            }
            goal.update(cx, |goal, cx| {
                let input = json!({
                    "projectId": goal.id, "kind": kind, "target": target, "conditionSummary": words,
                });
                goal.change::<WatchCreate>(input, window, cx, |_, _, window, cx| {
                    window.close_dialog(cx);
                });
            });
            false
        },
        window,
        cx,
    );
}
impl Render for Reminder {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity().downgrade();
        let when = (self.files.len() > 1).then(|| {
            let this = this.clone();
            let choose = choice_button(
                "remind-when",
                &self.file,
                self.files.clone(),
                move |id, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.file = id;
                        cx.notify();
                    });
                },
            );
            field(cx.text("projects.watchTarget"), row().child(choose), cx)
        });
        let time = self.file.is_empty().then(|| {
            let time = time_button("remind-time", Some(self.time), None, move |time, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.time = time.unwrap_or(this.time);
                    cx.notify();
                });
            });
            let day = div()
                .relative()
                .w(px(220.))
                .child(DatePicker::new(&self.day))
                .named("remind-day");
            field(
                cx.text("projects.workspace.watchDateLabel"),
                row().gap(px(8.)).child(day).child(time),
                cx,
            )
        });
        column()
            .gap(px(14.))
            .child(written(&self.words, "remind-words", false))
            .children(when)
            .children(time)
    }
}
