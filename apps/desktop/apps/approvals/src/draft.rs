//! What a person began and did not send, kept on this computer for each version of a template, and the templates they
//! use most.

use crate::model::{Answers, Attachment, Cover, Template};
use gpui::App;
use ows_ui::Workspace;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub title: String,
    pub answers: Answers,
    pub cover: Option<Cover>,
    pub files: Vec<Attachment>,
    pub requests: Vec<String>,
    pub copy_to: Vec<(String, String)>,
}

const FAVORITES: &str = "approvals favorites";
const RECENT: &str = "approvals recent";

/// A template that changed asks for other things, so its version is a part of the name.
fn name_of(template: &Template) -> String {
    format!(
        "approvals draft {} {}",
        template.id, template.active_version
    )
}
fn read<T: serde::de::DeserializeOwned>(name: &str, cx: &App) -> Option<T> {
    let workspace = Workspace::of(cx);
    workspace.store.answer(&workspace.account(), name)
}
fn write(name: &str, value: &impl Serialize, cx: &App) {
    let workspace = Workspace::of(cx);
    workspace.store.keep(&workspace.account(), name, value);
}

pub fn of(template: &Template, cx: &App) -> Option<Draft> {
    read::<Option<Draft>>(&name_of(template), cx).flatten()
}
pub fn keep(template: &Template, draft: Option<&Draft>, cx: &App) {
    write(&name_of(template), &draft, cx);
}

pub fn favorites(cx: &App) -> Vec<String> {
    read(FAVORITES, cx).unwrap_or_default()
}
pub fn star(template: &str, cx: &App) {
    let mut all = favorites(cx);
    match all.iter().position(|id| id == template) {
        Some(at) => drop(all.remove(at)),
        None => all.push(template.to_owned()),
    }
    write(FAVORITES, &all, cx);
}
pub fn recent(cx: &App) -> Vec<String> {
    read(RECENT, cx).unwrap_or_default()
}
pub fn used(template: &str, cx: &App) {
    let others = recent(cx).into_iter().filter(|id| id != template);
    let all: Vec<_> = std::iter::once(template.to_owned())
        .chain(others)
        .take(5)
        .collect();
    write(RECENT, &all, cx);
}
