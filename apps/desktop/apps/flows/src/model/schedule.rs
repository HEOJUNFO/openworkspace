//! What starts a flow, and how the editor writes it.

use serde_json::{Map, Value, json};

pub const TABLE_RECORD: &str = "automation.table.record.added";
pub const CHAT_MESSAGE: &str = "chat.message.created";
pub const OWN_MENTION: &str = "identity.platform.ownmention.received";
pub const OCCURRENCE_DUE: &str = "calendar.occurrence.due";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Start {
    ByHand,
    Timed,
    Event,
    Webhook,
    Agent,
}
impl Start {
    pub const ALL: [Self; 5] = [
        Self::ByHand,
        Self::Timed,
        Self::Event,
        Self::Webhook,
        Self::Agent,
    ];
    pub fn of(definition: &Value) -> Self {
        if definition
            .pointer("/document/metadata/agentStarter")
            .is_some()
        {
            Self::Agent
        } else if is_webhook(definition) {
            Self::Webhook
        } else if is_timed(definition) {
            Self::Timed
        } else if definition.pointer("/schedule/on").is_some() {
            Self::Event
        } else {
            Self::ByHand
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::ByHand => "flows.starter.manual",
            Self::Timed => "flows.starter.schedule",
            Self::Event => "flows.catalog.event",
            Self::Webhook => "flows.starter.incomingWebhook",
            Self::Agent => "flows.starter.agent",
        }
    }
}

/// The type of the event that starts it, where one does.
pub fn event(definition: &Value) -> Option<&str> {
    definition.pointer("/schedule/on/one/with/type")?.as_str()
}

pub fn is_webhook(definition: &Value) -> bool {
    definition.pointer("/document/metadata/incomingWebhook/enabled") == Some(&Value::Bool(true))
}

pub fn is_timed(definition: &Value) -> bool {
    definition["schedule"]["cron"].is_string()
        || definition.pointer("/schedule/every").is_some()
        || definition.pointer("/schedule/after").is_some()
}

/// The metadata of the document, made where there is none.
pub fn metadata(definition: &mut Value) -> &mut Map<String, Value> {
    let kept = &mut definition["document"]["metadata"];
    if !kept.is_object() {
        *kept = json!({});
    }
    kept.as_object_mut().unwrap()
}

/// Changes what starts the flow; what only the former start needed goes with it. `event` names the event, and `zone`
/// is where a schedule's clock stands.
pub fn choose(definition: &mut Value, start: Start, event: Option<&str>, zone: &str) {
    let mut kept = definition
        .pointer("/document/metadata")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for key in [
        "agentStarter",
        "incomingWebhook",
        "chatMessage",
        "ownMention",
        "sheetRange",
        "calendarOffset",
        "schedule",
    ] {
        kept.shift_remove(key);
    }
    let Some(whole) = definition.as_object_mut() else {
        return;
    };
    let set = match start {
        Start::Agent => {
            whole.shift_remove("input");
            kept.insert("agentStarter".into(), json!({ "condition": "" }));
            Some(json!({ "on": { "any": [] } }))
        }
        Start::Webhook => {
            kept.insert("incomingWebhook".into(), json!({ "enabled": true }));
            whole
                .entry("input")
                .or_insert_with(|| fields(Map::new(), &[]));
            None
        }
        Start::Timed => {
            whole.shift_remove("input");
            let settings = json!({
                "timeZone": zone,
                "dst": { "skipped": "skip", "repeated": "earlier" },
                "expired": "cancel",
            });
            kept.insert("schedule".into(), settings);
            Some(json!({ "cron": USUAL }))
        }
        Start::Event => {
            whole.shift_remove("input");
            Some(json!({ "on": { "one": { "with": { "type": event.unwrap_or_default() } } } }))
        }
        Start::ByHand => None,
    };
    match set {
        Some(schedule) => {
            whole.insert("schedule".into(), schedule);
        }
        None => {
            whole.shift_remove("schedule");
        }
    }
    definition["document"]["metadata"] = Value::Object(kept);
}

/// The values a person is asked for, as the `input` of a definition.
pub fn fields(properties: Map<String, Value>, required: &[String]) -> Value {
    let kept: Vec<_> = required
        .iter()
        .filter(|name| properties.contains_key(*name))
        .collect();
    json!({ "schema": { "format": "json", "document": {
        "type": "object", "properties": properties, "required": kept,
    } } })
}

/// Weekdays at nine: what a new schedule says until its author says something else.
pub const USUAL: &str = "0 9 * * 1-5";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repeat {
    Daily,
    Weekdays,
    Weekly,
    Monthly,
    Custom,
    Every,
    After,
}
impl Repeat {
    pub const ALL: [Self; 7] = [
        Self::Daily,
        Self::Weekdays,
        Self::Weekly,
        Self::Monthly,
        Self::Custom,
        Self::Every,
        Self::After,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Daily => "flows.schedule.mode.daily",
            Self::Weekdays => "flows.schedule.mode.weekdays",
            Self::Weekly => "flows.schedule.mode.weekly",
            Self::Monthly => "flows.schedule.mode.monthly",
            Self::Custom => "flows.schedule.mode.custom",
            Self::Every => "flows.schedule.mode.every",
            Self::After => "flows.schedule.mode.after",
        }
    }
}

/// A schedule as its form shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Timing {
    pub repeat: Repeat,
    pub hour: u8,
    pub minute: u8,
    /// Sunday is 0, as cron counts.
    pub weekday: u8,
    pub day: u8,
    pub cron: String,
}

impl Timing {
    pub fn of(definition: &Value) -> Self {
        let schedule = &definition["schedule"];
        let cron = schedule["cron"].as_str().unwrap_or(USUAL).trim();
        let mut timing = Self {
            repeat: Repeat::Custom,
            hour: 9,
            minute: 0,
            weekday: 1,
            day: 1,
            cron: cron.to_owned(),
        };
        for (key, repeat) in [("every", Repeat::Every), ("after", Repeat::After)] {
            if schedule.get(key).is_some() {
                timing.repeat = repeat;
                timing.cron = USUAL.to_owned();
                return timing;
            }
        }
        let parts: Vec<_> = cron.split_whitespace().collect();
        let [minute, hour, day, "*", weekday] = parts[..] else {
            return timing;
        };
        let number = |text: &str, most: u8| {
            let plain = text.len() <= 2 && text.bytes().all(|digit| digit.is_ascii_digit());
            text.parse::<u8>()
                .ok()
                .filter(|number| plain && *number <= most)
        };
        let (Some(minute), Some(hour)) = (number(minute, 59), number(hour, 23)) else {
            return timing;
        };
        let repeat = match (day, weekday) {
            ("*", "*") => Repeat::Daily,
            ("*", "1-5") => Repeat::Weekdays,
            ("*", weekday) => match number(weekday, 7) {
                Some(weekday) => {
                    timing.weekday = weekday % 7;
                    Repeat::Weekly
                }
                None => return timing,
            },
            (day, "*") => match number(day, 28).filter(|day| *day > 0) {
                Some(day) => {
                    timing.day = day;
                    Repeat::Monthly
                }
                None => return timing,
            },
            _ => return timing,
        };
        Self {
            repeat,
            hour,
            minute,
            ..timing
        }
    }

    /// The cron expression of the form's choices.
    pub fn cron(&self) -> String {
        let Self { hour, minute, .. } = self;
        match self.repeat {
            Repeat::Daily => format!("{minute} {hour} * * *"),
            Repeat::Weekdays => format!("{minute} {hour} * * 1-5"),
            Repeat::Weekly => format!("{minute} {hour} * * {}", self.weekday),
            Repeat::Monthly => format!("{minute} {hour} {} * *", self.day),
            _ => self.cron.clone(),
        }
    }

    pub fn write(&self, definition: &mut Value) {
        let before = definition["schedule"].clone();
        let length = |key: &str| before[key].as_str().unwrap_or("PT1H").to_owned();
        definition["schedule"] = match self.repeat {
            Repeat::Every => json!({ "every": length("every") }),
            Repeat::After => json!({ "after": length("after") }),
            _ => json!({ "cron": self.cron() }),
        };
        // A business calendar only skips the days of a cron expression.
        if matches!(self.repeat, Repeat::Every | Repeat::After)
            && let Some(Value::Object(settings)) = metadata(definition).get_mut("schedule")
        {
            settings.shift_remove("calendar");
        }
    }
}

/// A length of time: whole days, which are not always 24 hours, and the rest in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Length {
    pub days: i64,
    pub seconds: f64,
}

impl Length {
    /// From an ISO 8601 duration, or the parts the language of definitions allows.
    pub fn of(value: &Value) -> Option<Self> {
        if let Some(text) = value.as_str() {
            let mut length = Self::default();
            let (date, time) = match text.strip_prefix('P')?.split_once('T') {
                Some((_, "")) => return None,
                Some((date, time)) => (date, time),
                None => (text.strip_prefix('P')?, ""),
            };
            if date.is_empty() && time.is_empty() {
                return None;
            }
            for (part, units) in [
                (date, &[('W', 604_800.), ('D', 86_400.)][..]),
                (time, &[('H', 3600.), ('M', 60.), ('S', 1.)][..]),
            ] {
                let mut rest = part;
                let mut units = units.iter();
                while !rest.is_empty() {
                    let end = rest.find(|letter: char| letter.is_ascii_alphabetic())?;
                    let unit = rest[end..].chars().next()?;
                    let (_, size) = units.find(|(name, _)| *name == unit)?;
                    let number: f64 = rest[..end].parse().ok()?;
                    if *size >= 86_400. {
                        length.days += (number * size / 86_400.) as i64;
                    } else {
                        length.seconds += number * size;
                    }
                    rest = &rest[end + 1..];
                }
            }
            return Some(length);
        }
        let parts = value.as_object().filter(|parts| !parts.is_empty())?;
        let mut length = Self::default();
        for (name, value) in parts {
            let number = value.as_f64().filter(|number| *number >= 0.)?;
            match name.as_str() {
                "days" => length.days = number as i64,
                "hours" => length.seconds += number * 3600.,
                "minutes" => length.seconds += number * 60.,
                "seconds" => length.seconds += number,
                "milliseconds" => length.seconds += number / 1000.,
                _ => return None,
            }
        }
        Some(length)
    }
}

/// The units a length is given in by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Minutes,
    Hours,
    Days,
}
impl Unit {
    pub const ALL: [Self; 3] = [Self::Minutes, Self::Hours, Self::Days];
    pub fn label(self) -> &'static str {
        match self {
            Self::Minutes => "flows.panel.unit.minutes",
            Self::Hours => "flows.panel.unit.hours",
            Self::Days => "flows.panel.unit.days",
        }
    }
    pub fn written(self, count: u32) -> String {
        match self {
            Self::Minutes => format!("PT{count}M"),
            Self::Hours => format!("PT{count}H"),
            Self::Days => format!("P{count}D"),
        }
    }
    /// The count and unit a length reads as, where whole numbers of one unit say it.
    pub fn of(length: Length) -> (u32, Self) {
        let seconds = length.days as f64 * 86_400. + length.seconds;
        if length.days > 0 && length.seconds == 0. {
            (length.days as u32, Self::Days)
        } else if length.days == 0 && seconds % 3600. == 0. {
            (seconds as u32 / 3600, Self::Hours)
        } else {
            ((seconds / 60.).round() as u32, Self::Minutes)
        }
    }
}
