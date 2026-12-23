//! Apps, Intelligence: the models the organization uses, what each AI feature may do with them, what they cost, and
//! what the organization learns from its own work.

mod connections;
mod datasets;
pub mod disclosure;
mod features;
pub mod learning;
mod offers;
mod opinions;
pub mod page;
mod policies;
pub mod processes;
pub mod releases;
mod roles;
mod setup;
mod standards;
mod trials;
mod turning;
mod usage;

use crate::common::*;
use ows_api::models::{
    connection_list::Connection, feature_list::Feature, model_list::Model,
    role_get::Model as Named2, use_update::Model as Asked,
};
use ows_client::CallError;

/// A model of a connection in one word, as a choice of a form keeps it.
fn key(connection: &str, model: &str) -> String {
    format!("{connection}/{model}")
}
fn key_of(model: &Named2) -> String {
    key(&model.connection, &model.model)
}
/// The model a choice stands for: its connection has no stroke in its id, its model may.
fn asked(key: &str) -> Option<Asked> {
    let (connection, model) = key.split_once('/')?;
    Some(Asked {
        connection: connection.into(),
        model: model.into(),
    })
}
/// A model as a person knows it: its name and through whom it is reached.
fn label(models: &[Model], model: &Named2) -> String {
    let mut found = models.iter();
    let found = found.find(|one| one.connection == model.connection && one.model == model.model);
    match found {
        Some(one) => format!("{} \u{b7} {}", one.name, one.connection_name),
        None => model.model.clone(),
    }
}
/// What a model must be able to do to take on a role.
fn needs_of(kind: &str, model: &Model) -> &'static [&'static str] {
    match kind {
        "chat" | "fast" => &["chat"],
        "vision" => &["chat", "images-in"],
        "translation" if model.capabilities.iter().any(|one| one == "chat") => &["chat"],
        "translation" => &["translation"],
        "embedding" => &["embedding"],
        "speech" => &["speech"],
        "transcription" => &["transcription"],
        "image" => &["image"],
        _ => &[],
    }
}
/// The models that can be chosen for a use: those that are on, of connections that are on, and able to do it.
fn usable(
    models: &[Model],
    connections: &[Connection],
    kind: &str,
    needs: &[String],
) -> Vec<Choice> {
    let live = needs.iter().any(|need| need.starts_with("live-"));
    let fits = |model: &&Model| {
        let has = |need: &str| model.capabilities.iter().any(|one| one == need);
        let on = connections
            .iter()
            .any(|one| one.enabled && one.id == model.connection);
        let role = live || needs_of(kind, model).iter().all(|need| has(need));
        model.enabled && on && role && needs.iter().all(|need| has(need))
    };
    let models = models.iter().filter(fits);
    let models = models.map(|model| {
        let name = format!("{} \u{b7} {}", model.name, model.connection_name);
        Choice::from((key(&model.connection, &model.model), name))
    });
    models.collect()
}
/// An amount in dollars, with more places where it is less than a cent.
pub fn money(amount: f64) -> String {
    if amount.abs() < 0.01 && amount != 0. {
        format!("${amount:.4}")
    } else {
        format!("${amount:.2}")
    }
}
/// Millionths of a dollar as an amount of money.
fn dollars(micros: i64) -> String {
    let amount = micros.unsigned_abs() as f64 / 1e6;
    let sign = if micros < 0 { "-" } else { "" };
    if amount >= 1000. {
        let whole = ows_ui::texts::grouped(amount as i64);
        return format!("{sign}${whole}{}", &format!("{:.2}", amount.fract())[1..]);
    }
    let written = if amount > 0. && amount < 0.01 {
        format!("{amount:.4}")
    } else {
        format!("{amount:.2}")
    };
    format!("{sign}${written}")
}
/// What nobody may read yet, or not this person, is nothing instead of a page that failed.
fn or_nothing<T: Default>(answer: Answer<T>) -> Answer<T> {
    match answer {
        Err(CallError::Refused(refused))
            if matches!(refused.code.as_str(), "forbidden" | "not_configured") =>
        {
            Ok(T::default())
        }
        answer => answer,
    }
}
/// A feature's name in the reader's language, as its module declares it.
pub fn feature_name(feature: &Feature, cx: &App) -> SharedString {
    let words = said(feature, cx).and_then(|said| said.name.clone());
    words.unwrap_or_else(|| feature.name.clone()).into()
}
fn feature_about(feature: &Feature, cx: &App) -> SharedString {
    let words = said(feature, cx).and_then(|said| said.description.clone());
    words.unwrap_or_else(|| feature.description.clone()).into()
}
fn said<'a>(
    feature: &'a Feature,
    cx: &App,
) -> Option<&'a ows_api::models::feature_list::Translation> {
    let translations = feature.translations.as_ref()?;
    translations.get(cx.language().tag())
}
/// Why a feature cannot be used, as the workspace says it.
pub fn usable_reason(feature: &Feature) -> Option<SharedString> {
    feature.availability.reason.clone().map(Into::into)
}
/// What a feature sends to a model, in words.
fn sends(feature: &Feature, cx: &App) -> SharedString {
    let kinds = feature.sends.iter();
    let kinds = kinds.map(|kind| cx.text(&format!("admin.models.features.send.{kind}")));
    let kinds = kinds.collect::<Vec<_>>().join(", ");
    with("admin.models.features.sends", "what", kinds, cx)
}
/// The state of something of this section, by the words they share.
fn state_name(state: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.models.state.{state}"))
}
fn tone_of(state: &str) -> Tone {
    match state {
        "ready" | "active" | "approved" | "exported" | "completed" | "accepted" | "promoted"
        | "replay_passed" | "evaluated" => Tone::Good,
        "failed" | "rejected" | "replay_failed" | "rolled_back" | "unavailable" => Tone::Bad,
        "not_configured" | "in_review" | "building" | "pending" | "proposed" | "rolling_out" => {
            Tone::Look
        }
        _ => Tone::Plain,
    }
}
fn chip(state: &str, cx: &App) -> AnyElement {
    chip_in(state_name(state, cx), tone_of(state), cx)
}

/// Something the workspace describes only as a value: the words at a place in it.
fn text_at<'a>(value: &'a Value, place: &str) -> &'a str {
    value
        .pointer(place)
        .and_then(Value::as_str)
        .unwrap_or_default()
}
fn number_at(value: &Value, place: &str) -> Option<f64> {
    value.pointer(place).and_then(Value::as_f64)
}
fn count_at(value: &Value, place: &str) -> i64 {
    number_at(value, place).unwrap_or_default() as i64
}
fn is_at(value: &Value, place: &str) -> bool {
    value
        .pointer(place)
        .and_then(Value::as_bool)
        .unwrap_or_default()
}
fn list_at<'a>(value: &'a Value, place: &str) -> &'a [Value] {
    value
        .pointer(place)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}
fn percent(share: f64) -> String {
    format!("{:.0}%", share * 100.)
}
