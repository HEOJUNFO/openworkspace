//! How often agents wake by themselves, and what that is expected to cost and to wait for.

use super::{Page, Read, controls::place};
use crate::{common::*, intelligence::money};
use ows_api::{
    admin::{SettingChange, SettingChangeInput, setting_list::Setting},
    copilot::{WakePreview, WakePreviewInput, WakePreviewOutput as Preview},
};
use ows_ui::texts::grouped;
use serde_json::json;

const MINUTES: &str = "copilot.agentWakeMinutes";
const LEAST: &str = "copilot.agentWakeMinMinutes";
const AT_ONCE: &str = "copilot.agentWakeConcurrency";
const SCHEDULE: &str = "copilot.agentWakeSchedule";
pub const KEYS: [&str; 4] = [MINUTES, LEAST, AT_ONCE, SCHEDULE];
/// The longest pause between two wakes: a day.
const LONGEST: i64 = 1440;
const MOST_AT_ONCE: i64 = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cadence {
    pub minutes: i64,
    pub least: i64,
    pub at_once: i64,
}
impl Cadence {
    /// As the settings say: what is set here, then what applies from above, then what the workspace ships with.
    pub fn of(settings: &[Setting]) -> Self {
        let own = |key: &str| found(settings, key)?.own.as_ref()?.value.as_ref()?.as_i64();
        let effective = |key: &str| found(settings, key)?.effective.value.as_ref()?.as_i64();
        let schedule = found(settings, SCHEDULE);
        let schedule =
            schedule.and_then(|setting| minutes_of(setting.effective.value.as_ref()?.as_str()?));
        Self {
            minutes: own(MINUTES)
                .or(schedule)
                .or_else(|| effective(MINUTES))
                .unwrap_or(10),
            least: effective(LEAST).unwrap_or(10),
            at_once: effective(AT_ONCE).unwrap_or(4),
        }
    }
}
fn found<'a>(settings: &'a [Setting], key: &str) -> Option<&'a Setting> {
    settings.iter().find(|setting| setting.key == key)
}
/// The minutes between two times of a rule such as `FREQ=HOURLY;INTERVAL=2`, which older settings hold.
fn minutes_of(rule: &str) -> Option<i64> {
    let rule = rule.trim().to_ascii_uppercase();
    let mut parts = rule.split(';');
    let each = match parts.next()?.strip_prefix("FREQ=")? {
        "MINUTELY" => 1,
        "HOURLY" => 60,
        "DAILY" => 1440,
        "WEEKLY" => 7 * 1440,
        _ => return None,
    };
    match parts.next() {
        None => Some(each),
        Some(every) => Some(each * every.strip_prefix("INTERVAL=")?.parse::<i64>().ok()?),
    }
}

pub fn draw(read: &Read, cx: &mut Context<Page>) -> Parts {
    let now = Cadence::of(&read.cadence);
    let minutes = |count: i64| cx.text_with("admin.assistant.minutes", &[("count", count.into())]);
    let text = |id: &str| cx.text(&format!("admin.copilot.adminControls.cadence.{id}"));
    let set = facts(
        vec![
            (text("intervalLabel"), minutes(now.minutes)),
            (text("minIntervalLabel"), minutes(now.least)),
            (text("concurrencyLabel"), now.at_once.to_string().into()),
        ],
        cx,
    );
    let change = also("change", "admin.assistant.change", cx, change);
    let part = block(text("settingsHeading"), None, vec![change], cx).child(set);
    let mut parts = vec![
        quiet(text("lead"), cx).into_any_element(),
        part.into_any_element(),
    ];
    if let Some(preview) = &read.preview {
        let title = text("previewHeading");
        let lead = Some(text("idleGuarantee"));
        let part = block(title, lead, vec![], cx).child(facts(expected(preview, cx), cx));
        parts.push(part.into_any_element());
    }
    parts
}
fn expected(preview: &Preview, cx: &App) -> Vec<(SharedString, SharedString)> {
    let text = |id: &str| cx.text(&format!("admin.copilot.adminControls.cadence.{id}"));
    let number = |number: f64| SharedString::from(((number * 100.).round() / 100.).to_string());
    let peak = with(
        "admin.assistant.perMinute",
        "count",
        number(preview.peak_wakes_per_minute).to_string(),
        cx,
    );
    let wait = with(
        "admin.assistant.seconds",
        "count",
        number(preview.estimated_queue_wait_seconds).to_string(),
        cx,
    );
    vec![
        (
            text("affectedPeople"),
            preview.affected_people.to_string().into(),
        ),
        (
            text("wakesPerMonth"),
            grouped(preview.total_wakes_per_month as i64).into(),
        ),
        (
            text("estimatedSpend"),
            money(preview.estimated_monthly_spend_usd).into(),
        ),
        (text("peakRate"), peak),
        (
            text("recommendedConcurrency"),
            number(preview.recommended_concurrency as f64),
        ),
        (text("queueWait"), wait),
    ]
}

fn change(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let Some(read) = board.read.ready() else {
        return;
    };
    let now = Cadence::of(&read.cadence);
    let (kind, id) = place(&board.sheet.scope);
    let whole = kind == "organization";
    let settings = read.cadence.clone();
    let scheduled = found(&settings, SCHEDULE);
    let scheduled = scheduled
        .is_some_and(|setting| setting.own.as_ref().is_some_and(|own| own.value.is_some()));
    let target = id.clone();
    let try_out = move |api: &Api, given: &Given| {
        let asked = asked(given, now);
        api.call::<WakePreview>(&WakePreviewInput {
            scope: Some(kind.into()),
            target_id: target.clone(),
            wake_minutes: asked.minutes,
            concurrency: Some(asked.at_once),
        })
    };
    let say = |preview: Preview, cx: &App| {
        let said = expected(&preview, cx).into_iter();
        let said = said.map(|(label, value)| format!("{label}: {value}"));
        SharedString::from(said.collect::<Vec<_>>().join("\n"))
    };
    let form = Form::new(window, cx, |form| {
        form.note("admin.copilot.adminControls.cadence.idleGuarantee")
            .number(
                "minutes",
                "admin.copilot.adminControls.cadence.intervalLabel",
                Some(now.minutes),
            )
            .needed()
            .number(
                "least",
                "admin.copilot.adminControls.cadence.minIntervalLabel",
                Some(now.least),
            )
            .needed();
        if whole {
            form.number(
                "at-once",
                "admin.copilot.adminControls.cadence.concurrencyLabel",
                Some(now.at_once),
            )
            .needed();
        }
        form.check("preview", "admin.assistant.tryOut", try_out, say);
    });
    let wrong = cx.text("admin.copilot.adminControls.cadence.invalidMinutes");
    let title = "admin.copilot.adminControls.cadence.settingsHeading";
    let ask = asking(title, "ui.save", cx).width(560.);
    let said = "admin.copilot.adminControls.saved";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let new = asked(given, now);
        let fits = |minutes: i64| (1..=LONGEST).contains(&minutes);
        if !fits(new.minutes) || !fits(new.least) || !(1..=MOST_AT_ONCE).contains(&new.at_once) {
            return Err(gone(wrong.clone()));
        }
        let set = |key: &str, value: Option<Value>| {
            let own = found(&settings, key).and_then(|setting| setting.own.as_ref());
            api.call::<SettingChange>(&SettingChangeInput {
                key: key.to_owned(),
                department_id: id.clone().filter(|_| kind == "department"),
                group_id: id.clone().filter(|_| kind == "group"),
                value,
                expected_version: own.map_or(0, |own| own.version),
                ..Default::default()
            })
        };
        // The least pause goes first: an interval below it is refused. Where nobody changed it, it gives way.
        let least = if new.least != now.least {
            Some(new.least)
        } else {
            (whole && new.minutes < now.least).then_some(new.minutes)
        };
        if let Some(least) = least {
            set(LEAST, Some(json!(least)))?;
        }
        // The rule of an older version would win over the minutes.
        if scheduled {
            set(SCHEDULE, None)?;
        }
        set(MINUTES, Some(json!(new.minutes)))?;
        if whole && new.at_once != now.at_once {
            set(AT_ONCE, Some(json!(new.at_once)))?;
        }
        Ok(())
    });
}
fn asked(given: &Given, now: Cadence) -> Cadence {
    Cadence {
        minutes: given.whole("minutes").unwrap_or(now.minutes),
        least: given.whole("least").unwrap_or(now.least),
        at_once: given.whole("at-once").unwrap_or(now.at_once),
    }
}

#[cfg(test)]
mod tests {
    use super::minutes_of;

    #[test]
    fn a_rule_of_an_older_version_is_so_many_minutes() {
        assert_eq!(minutes_of("FREQ=MINUTELY;INTERVAL=15"), Some(15));
        assert_eq!(minutes_of("freq=hourly;interval=2"), Some(120));
        assert_eq!(minutes_of("FREQ=DAILY"), Some(1440));
        assert_eq!(minutes_of("FREQ=YEARLY"), None);
        assert_eq!(minutes_of("every day"), None);
    }
}
