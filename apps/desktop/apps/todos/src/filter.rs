//! Which to-dos a view shows, as the page has them, and when one is due.

use gpui::App;
use jiff::{Timestamp, ZonedDateTime, civil::Date};
use ows_api::todos::item_list::Item;
use ows_ui::{When, Words, Workspace};

/// The views, and their icons.
pub const VIEWS: [(&str, &str); 10] = [
    ("all", "checklist"),
    ("today", "today"),
    ("upcoming", "event_upcoming"),
    ("overdue", "event_busy"),
    ("starred", "star"),
    ("pending", "pending_actions"),
    ("assigned", "assignment_ind"),
    ("shared", "group"),
    ("undated", "inbox"),
    ("done", "task_alt"),
];

/// The day a to-do is due on, in the person's time zone.
pub fn day_of(item: &Item) -> Option<String> {
    item.due.as_ref().map(|due| due.date.clone())
}

pub fn is_shown(item: &Item, view: &str, cx: &App) -> bool {
    let me = &Workspace::of(cx).me.user.id;
    let today = || cx.clock().now().date().to_string();
    let open = item.state == "open";
    let to_me = item.assigned_to.as_ref().is_some_and(|to| to.id == *me);
    match view {
        "all" => open || item.state == "done",
        "pending" => item.state == "pending" && (to_me || item.owner.id == *me),
        "overdue" => open && item.overdue,
        "today" => open && day_of(item).is_some_and(|day| day == today()),
        "upcoming" => open && day_of(item).is_some_and(|day| day > today()),
        "undated" => open && item.due.is_none(),
        "assigned" => {
            to_me
                || item.owner.id == *me && item.assigned_by.as_ref().is_some_and(|by| by.id != *me)
        }
        "shared" => item.owner.id != *me && item.related.iter().any(|one| one.id == *me),
        "starred" => open && item.starred,
        "done" => item.state == "done",
        _ => false,
    }
}

fn day_word(date: Date, cx: &App) -> String {
    let clock = cx.clock();
    match (date - clock.now().date()).get_days() {
        0 => cx.text("todos.today").into(),
        1 => cx.text("todos.tomorrow").into(),
        -1 => cx.text("todos.yesterday").into(),
        _ => clock.date_of(date),
    }
}
/// A moment as the clock here shows it, wherever the time was chosen.
pub fn here(at: &str, cx: &App) -> Option<ZonedDateTime> {
    let at: Timestamp = at.parse().ok()?;
    Some(cx.clock().at(at.as_millisecond()))
}

/// `Today`, `Dec 24, 5:00 PM`.
pub fn due_text(item: &Item, cx: &App) -> Option<String> {
    let due = item.due.as_ref()?;
    if let Some(at) = due.at.as_deref().and_then(|at| here(at, cx)) {
        return Some(format!(
            "{} {}",
            day_word(at.date(), cx),
            cx.clock().time_of(&at)
        ));
    }
    Some(day_word(due.date.parse().ok()?, cx))
}
/// `Today 9:00 \u{2013} 9:30 AM`: when it is to be done.
pub fn plan_text(item: &Item, cx: &App) -> Option<String> {
    let planned = item.planned.as_ref()?;
    let (start, end) = (here(&planned.start_at, cx)?, here(&planned.end_at, cx)?);
    let times = cx.clock().times(start.time(), end.time());
    Some(format!("{} {times}", day_word(start.date(), cx)))
}
