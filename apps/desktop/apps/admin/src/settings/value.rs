//! What a setting is called, how its value is written, and the field that changes it.

use crate::known::Known;
use gpui::{App, SharedString};
use ows_api::admin::setting_list::Setting;
use ows_ui::{
    Words, Workspace,
    form::{Choice, Given, Making},
};
use serde_json::Value;

/// The languages of the interface, each by its own name.
pub const LANGUAGES: [(&str, &str); 19] = [
    ("en-US", "English"),
    ("zh-CN", "\u{7b80}\u{4f53}\u{4e2d}\u{6587}"),
    ("zh-TW", "\u{7e41}\u{9ad4}\u{4e2d}\u{6587}"),
    (
        "zh-HK",
        "\u{7e41}\u{9ad4}\u{4e2d}\u{6587}\u{ff08}\u{9999}\u{6e2f}\u{ff09}",
    ),
    ("ja-JP", "\u{65e5}\u{672c}\u{8a9e}"),
    ("ko-KR", "\u{d55c}\u{ad6d}\u{c5b4}"),
    ("fr-FR", "Fran\u{e7}ais"),
    ("de-DE", "Deutsch"),
    ("es-ES", "Espa\u{f1}ol"),
    ("ca-ES", "Catal\u{e0}"),
    ("it-IT", "Italiano"),
    ("pt-BR", "Portugu\u{ea}s (Brasil)"),
    ("ru-RU", "\u{420}\u{443}\u{441}\u{441}\u{43a}\u{438}\u{439}"),
    ("pl-PL", "Polski"),
    ("sk-SK", "Sloven\u{10d}ina"),
    ("id-ID", "Bahasa Indonesia"),
    ("vi-VN", "Ti\u{1ebf}ng Vi\u{1ec7}t"),
    ("ar-SA", "\u{627}\u{644}\u{639}\u{631}\u{628}\u{64a}\u{629}"),
    ("fa-IR", "\u{641}\u{627}\u{631}\u{633}\u{6cc}"),
];
const START_PAGES: [&str; 7] = [
    "chat",
    "drive",
    "mail",
    "tasks",
    "meet",
    "sites",
    "workbench",
];
const UNITS: [&str; 6] = ["MINUTELY", "HOURLY", "DAILY", "WEEKLY", "MONTHLY", "YEARLY"];

fn translated<'a>(
    setting: &'a Setting,
    cx: &App,
    take: impl Fn(&'a ows_api::admin::setting_list::Translation) -> Option<&'a String>,
) -> Option<&'a String> {
    let language = Workspace::of(cx).clock.language.tag();
    setting.translations.as_ref()?.get(language).and_then(take)
}
pub fn label(setting: &Setting, cx: &App) -> SharedString {
    translated(setting, cx, |words| words.label.as_ref())
        .unwrap_or(&setting.label)
        .clone()
        .into()
}
pub fn description(setting: &Setting, cx: &App) -> SharedString {
    translated(setting, cx, |words| words.description.as_ref())
        .unwrap_or(&setting.description)
        .clone()
        .into()
}
pub fn module_name(setting: &Setting, cx: &App) -> SharedString {
    let language = Workspace::of(cx).clock.language.tag();
    let Some(display) = &setting.module_display else {
        return setting.module.clone().into();
    };
    let translated = display.translations.as_ref();
    translated
        .and_then(|names| names.get(language))
        .unwrap_or(&display.name)
        .clone()
        .into()
}
fn option(setting: &Setting, option: &str, cx: &App) -> SharedString {
    let own = setting
        .option_labels
        .as_ref()
        .and_then(|labels| labels.get(option));
    translated(setting, cx, |words| {
        words.options.as_ref().and_then(|names| names.get(option))
    })
    .or(own)
    .map_or(option, String::as_str)
    .to_owned()
    .into()
}

/// The apps the workspace can open with, and the organization's own page where it has one.
pub fn start_pages(company: bool, cx: &App) -> Vec<Choice> {
    let company = company.then(|| {
        let name = cx.text("admin.startPage.companyHome");
        Choice::from(("company", name))
    });
    let apps = START_PAGES.map(|app| {
        let name = cx.text(&format!("admin.settings.app.{app}"));
        Choice::from((app, name))
    });
    company.into_iter().chain(apps).collect()
}

/// The choices of a setting whose values name something: a language, an app, a department.
pub fn known_choices(setting: &Setting, cx: &App) -> Option<Vec<Choice>> {
    match setting.key.as_str() {
        "localization.uiLocale" | "localization.allowedUiLocales" => {
            Some(LANGUAGES.map(Choice::from).into())
        }
        "workspace.startPage" => Some(start_pages(true, cx)),
        "localization.timeZone" => {
            let zones = jiff::tz::db().available();
            let mut zones: Vec<_> = zones.map(|zone| zone.as_str().to_owned()).collect();
            zones.sort();
            Some(
                zones
                    .into_iter()
                    .map(|zone| (zone.clone(), zone).into())
                    .collect(),
            )
        }
        "organization.directory.visibleDepartments" => Some(Known::of(cx).departments.clone()),
        "workspace.servicesOff" => {
            let settings = Known::of(cx).settings.ready()?;
            let mut services: Vec<Choice> = vec![];
            for setting in settings.iter() {
                if services.iter().all(|one| one.value != setting.module) {
                    services.push((setting.module.clone(), module_name(setting, cx)).into());
                }
            }
            Some(services)
        }
        _ => None,
    }
}

/// `FREQ=DAILY;INTERVAL=2`: the unit, and how many of them.
fn interval(value: &str) -> (&str, &str) {
    let part = |name: &str| {
        value
            .split(';')
            .find_map(|part| part.strip_prefix(name)?.strip_prefix('='))
    };
    (
        part("FREQ").unwrap_or("DAILY"),
        part("INTERVAL").unwrap_or("1"),
    )
}

/// A value in words.
pub fn shown(setting: &Setting, value: Option<&Value>, set: bool, cx: &App) -> SharedString {
    if setting.r#type == "secret" {
        return cx.text(if set {
            "admin.secretSet"
        } else {
            "admin.secretNotSet"
        });
    }
    let named = |one: &str| {
        known_choices(setting, cx)
            .into_iter()
            .flatten()
            .find(|choice| choice.value == one)
            .map(|choice| choice.name)
    };
    match value {
        None | Some(Value::Null) => cx.text("admin.notSet"),
        Some(Value::Bool(on)) => cx.text(if *on { "admin.on" } else { "admin.off" }),
        Some(Value::String(text)) if setting.repeat_interval.is_some() => {
            let (unit, count) = interval(text);
            let unit = cx.text(&format!("admin.repeat.{unit}"));
            cx.text_with(
                "admin.repeat.every",
                &[("interval", format!("{count} {unit}").into())],
            )
        }
        Some(Value::String(text)) if text.is_empty() => cx.text("admin.notSet"),
        Some(Value::String(text)) if setting.r#type == "enum" => option(setting, text, cx),
        Some(Value::String(text)) => named(text).unwrap_or_else(|| text.clone().into()),
        Some(Value::Array(many)) if many.is_empty() => cx.text("admin.none"),
        Some(Value::Array(many)) => many
            .iter()
            .map(|one| match one {
                Value::String(text) if setting.option_labels.is_some() => {
                    option(setting, text, cx).to_string()
                }
                Value::String(text) => named(text).unwrap_or_else(|| text.clone().into()).into(),
                other => other.to_string(),
            })
            .collect::<Vec<_>>()
            .join(", ")
            .into(),
        Some(Value::Number(number)) => match number.as_i64() {
            Some(whole) => ows_ui::texts::grouped(whole).into(),
            None => number.to_string().into(),
        },
        Some(other) => other.to_string().into(),
    }
}

fn plain(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.clone(),
        Some(Value::Array(many)) => many
            .iter()
            .map(|one| one.as_str().map_or_else(|| one.to_string(), str::to_owned))
            .collect::<Vec<_>>()
            .join(", "),
        None | Some(Value::Null) => String::new(),
        Some(other) => other.to_string(),
    }
}
fn several(value: Option<&Value>) -> Vec<String> {
    let many = value.and_then(Value::as_array);
    many.into_iter()
        .flatten()
        .filter_map(|one| one.as_str().map(str::to_owned))
        .collect()
}

/// The field a setting's type asks for. It is named `value`.
pub fn field(setting: &Setting, making: &mut Making<'_, '_>) {
    let value = setting
        .own
        .as_ref()
        .and_then(|own| own.value.as_ref())
        .or(setting.effective.value.as_ref())
        .cloned();
    let value = value.as_ref();
    let title = "admin.settings.value";
    if setting.repeat_interval.is_some() {
        let text = plain(value);
        let (unit, count) = interval(&text);
        let units = ows_ui::form::choices("admin.repeat.", UNITS, making.app());
        making
            .number("count", "admin.repeat.count", Some(count))
            .needed()
            .one("unit", "admin.repeat.unit", unit, units);
        return;
    }
    let choices = known_choices(setting, making.app());
    match (setting.r#type.as_str(), choices) {
        ("list", Some(choices)) => {
            making.ticks("value", title, several(value), choices);
        }
        ("list", None) if setting.options.is_some() => {
            let choices = options(setting, making.app());
            making.ticks("value", title, several(value), choices);
        }
        ("list", None) => {
            making
                .lines("value", title, &plain(value))
                .help("admin.listHint");
        }
        (_, Some(choices)) => {
            making.pick("value", title, &plain(value), choices).needed();
        }
        ("boolean", _) => {
            let on = value.and_then(Value::as_bool).unwrap_or_default();
            making.yes("value", "admin.settings.turnedOn", on);
        }
        ("enum", _) => {
            let choices = options(setting, making.app());
            making.open("value", title, &plain(value), choices);
        }
        ("integer" | "number", _) => {
            making.number("value", title, Some(plain(value)));
            let range = match (setting.minimum, setting.maximum) {
                (Some(least), Some(most)) => making.app().text_with(
                    "admin.settings.range",
                    &[
                        ("least", least.to_string().into()),
                        ("most", most.to_string().into()),
                    ],
                ),
                _ => return,
            };
            making.hint(range);
        }
        ("secret", _) => {
            making.secret("value", title).help("admin.secretHint");
        }
        _ => {
            making.line("value", title, &plain(value));
        }
    }
}
fn options(setting: &Setting, cx: &App) -> Vec<Choice> {
    let options = setting.options.iter().flatten();
    options
        .map(|one| (one.clone(), option(setting, one, cx)).into())
        .collect()
}

/// What was filled in, as the workspace takes it. None where nothing is to be sent, such as a secret that stays.
pub fn taken(kind: &str, repeats: bool, given: &Given) -> Option<Value> {
    if repeats {
        let (unit, count) = (given.text("unit"), given.text("count"));
        return Some(format!("FREQ={unit};INTERVAL={count}").into());
    }
    match kind {
        "boolean" => Some(given.yes("value").into()),
        "integer" => given.whole("value").map(Value::from),
        "number" => given.number("value").map(Value::from),
        "secret" => given.some("value").map(Value::from),
        "list" => {
            let ticked = given.many("value");
            let words = if ticked.is_empty() {
                given.apart("value")
            } else {
                ticked
            };
            Some(words.into())
        }
        _ => Some(given.text("value").into()),
    }
}
