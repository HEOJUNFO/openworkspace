//! Which to-dos a view shows, as the page has them, and when one is due.

use gpui::App;
use jiff::civil::Date;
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

/// `Today`, `Dec 24, 5:00 PM`.
pub fn due_text(item: &Item, cx: &App) -> Option<String> {
    let due = item.due.as_ref()?;
    let date: Date = due.date.parse().ok()?;
    let clock = cx.clock();
    let today = clock.now().date();
    let day = match (date - today).get_days() {
        0 => cx.text("todos.today").to_string(),
        1 => cx.text("todos.tomorrow").to_string(),
        -1 => cx.text("todos.yesterday").to_string(),
        _ => clock.date_of(date),
    };
    let time = due
        .time
        .as_deref()
        .and_then(|time| time.parse::<jiff::civil::Time>().ok())
        .and_then(|time| {
            date.to_datetime(time)
                .to_zoned_datetime(clock.zone.clone())
                .ok()
        });
    Some(match time {
        Some(time) => format!("{day} {}", clock.time_of(&time)),
        None => day,
    })
}
