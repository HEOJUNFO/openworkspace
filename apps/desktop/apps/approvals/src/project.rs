//! What a request of a project takes from it: the versions of its files that are linked, and the approvals it had
//! before. The project links the request, so it is sent through the project.

use crate::{
    form::Form,
    model::{Attachment, Request, RequestGet},
};
use gpui::{Context, Entity, IntoElement, Render, SharedString, Window, prelude::*, px};
use gpui_component::{Disableable, Sizable, button::Button, checkbox::Checkbox};
use ows_api::{Capability, Value, approvals as api};
use ows_client::{Api, api::Answer};
use ows_ui::{
    Calls, Loaded, Named, Words,
    parts::{column, failed, field, pointed, quiet, row, waiting_rows},
    pick::choice_button,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

/// Sends a request for a project, which links it.
pub struct Start;
impl Capability for Start {
    const ID: &'static str = "projects.project.approval.start";
    type Input = Value;
    type Output = Started;
}
#[derive(Clone, Debug, Deserialize)]
pub struct Started {
    pub approval: Request,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Binding {
    id: String,
    resource: Resource,
    pinned_revision: Option<String>,
    pinned_native_revision: Option<i64>,
    communication: Option<Value>,
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
struct Resource {
    r#type: String,
    id: String,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Record {
    title: String,
    bindings: Vec<Binding>,
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Version {
    id: String,
    version_number: i64,
    content_revision: i64,
    note: Option<String>,
    approvals: Vec<Stamp>,
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Stamp {
    status: String,
    version_number: Option<i64>,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Versions {
    file_name: String,
    versions: Vec<Version>,
}

/// A linked file with the saved version its link means, where there is one.
#[derive(Clone, Debug, PartialEq)]
struct Linked {
    binding: Binding,
    name: Option<String>,
    version: Option<Version>,
}
#[derive(Debug)]
struct Known {
    title: String,
    files: Vec<Linked>,
    /// The approved requests of the project, by id and title.
    earlier: Vec<(String, String)>,
}

fn revision(words: &str) -> Option<i64> {
    let (_, number) = words.split_once("collab:")?;
    let digits = number.chars().take_while(char::is_ascii_digit);
    digits.collect::<String>().parse().ok()
}
/// The version of the Drive a link means. The numbers of saved versions, of contents and of an editor's revisions are
/// three rows of their own, and are never taken for each other.
fn meant<'a>(binding: &Binding, versions: &'a [Version]) -> Option<&'a Version> {
    let token = binding.pinned_revision.as_deref();
    let native = binding.pinned_native_revision.or(token.and_then(revision));
    let by_editor = native.is_some() || token.is_some_and(|token| token.starts_with("collab:"));
    versions.iter().find(|version| {
        if by_editor {
            native.is_some() && version.note.as_deref().and_then(revision) == native
        } else {
            token.is_some_and(|token| version.content_revision.to_string() == token)
        }
    })
}

fn record(api: &Api, id: &str) -> Answer<Record> {
    let answer = api.call_value("projects.project.get", &json!({ "projectId": id }))?;
    serde_json::from_value(answer)
        .map_err(|error| ows_client::CallError::Unreadable(error.to_string()))
}
fn linked(api: &Api, bindings: &[Binding]) -> Vec<Linked> {
    let files = bindings.iter().filter(|one| {
        matches!(one.resource.r#type.as_str(), "drive.file" | "file") && one.communication.is_none()
    });
    let files = files.cloned().collect::<Vec<_>>();
    let mut all = vec![];
    for some in files.chunks(4) {
        std::thread::scope(|scope| {
            let asked = some.iter().map(|binding| {
                scope.spawn(move || {
                    let input = json!({ "id": binding.resource.id });
                    let answer = api.call_value("drive.file.versions", &input).ok();
                    let known =
                        answer.and_then(|answer| serde_json::from_value::<Versions>(answer).ok());
                    let version = known
                        .as_ref()
                        .and_then(|known| meant(binding, &known.versions));
                    Linked {
                        binding: binding.clone(),
                        version: version.cloned(),
                        name: known.map(|known| known.file_name),
                    }
                })
            });
            let asked = asked.collect::<Vec<_>>();
            all.extend(asked.into_iter().filter_map(|one| one.join().ok()));
        });
    }
    all
}
fn read(api: &Api, id: &str) -> Answer<Arc<Known>> {
    let record = record(api, id)?;
    let own = format!("{}.request", "approvals");
    let requests = record
        .bindings
        .iter()
        .filter(|one| one.resource.r#type == own);
    let earlier = requests.filter_map(|one| {
        let input = api::RequestGetInput {
            id: one.resource.id.clone(),
        };
        let request = api.call::<RequestGet>(&input).ok()?;
        (request.status == "approved").then_some((request.id, request.title))
    });
    Ok(Arc::new(Known {
        title: record.title.clone(),
        earlier: earlier.collect(),
        files: linked(api, &record.bindings),
    }))
}

pub struct OfProject {
    pub id: String,
    form: Entity<Form>,
    known: Loaded<Arc<Known>>,
    /// The links whose files go along.
    checked: Vec<String>,
    /// The earlier request that is inserted, and the field it goes into.
    earlier: String,
    target: String,
    pub busy: bool,
}
impl OfProject {
    pub fn new(id: String, form: Entity<Form>, cx: &mut Context<Self>) -> Self {
        cx.observe(&form, |_, _, cx| cx.notify()).detach();
        let mut this = Self {
            id,
            form,
            known: Loaded::Waiting,
            checked: vec![],
            earlier: String::new(),
            target: String::new(),
            busy: false,
        };
        this.look(cx);
        this
    }
    fn look(&mut self, cx: &mut Context<Self>) {
        let id = self.id.clone();
        cx.work(
            move |api| read(&api, &id),
            |this, answer, _| this.known.take(answer),
        );
    }
    /// What the request is called unless the person says otherwise.
    pub fn title(&self) -> Option<SharedString> {
        self.known.ready().map(|known| known.title.clone().into())
    }
    /// Looks at the chosen files once more, since a project goes on while a form is filled in. `None` where one is not
    /// what was chosen any more.
    pub fn checked(&self) -> impl FnOnce(&Api) -> Answer<Option<Vec<Attachment>>> + use<> {
        let known = self.known.ready().cloned();
        let (id, checked) = (self.id.clone(), self.checked.clone());
        move |api| {
            let Some(known) = known.filter(|_| !checked.is_empty()) else {
                return Ok(Some(vec![]));
            };
            let mut now = record(api, &id)?.bindings;
            now.retain(|binding| checked.contains(&binding.id));
            let now = linked(api, &now);
            let attached = checked.iter().map(|id| {
                let of = |all: &[Linked]| all.iter().find(|one| one.binding.id == *id).cloned();
                let (shown, live) = (of(&known.files)?, of(&now)?);
                let same = |a: &Linked, b: &Linked| {
                    let id = |one: &Linked| one.version.as_ref().map(|version| version.id.clone());
                    a.binding.resource == b.binding.resource && a.name == b.name && id(a) == id(b)
                };
                let version = live.version.as_ref()?.version_number;
                same(&shown, &live).then(|| Attachment {
                    file_id: live.binding.resource.id.clone(),
                    name: live.name.clone(),
                    version_number: Some(version),
                })
            });
            Ok(attached.collect())
        }
    }

    fn draw_file(&self, file: &Linked, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let id = file.binding.id.clone();
        let approved = |version: &Version| {
            version.approvals.iter().any(|stamp| {
                stamp.status == "approved" && stamp.version_number == Some(version.version_number)
            })
        };
        let detail = match &file.version {
            Some(version) => {
                let words = if approved(version) {
                    "approvals.project.approved"
                } else {
                    "approvals.project.version"
                };
                cx.text_with(words, &[("version", version.version_number.into())])
            }
            None => cx.text("approvals.project.unmapped"),
        };
        let name = file.name.clone();
        let name = name.unwrap_or_else(|| cx.text("approvals.project.unavailable").to_string());
        let called = name.clone();
        let tick = Checkbox::new(SharedString::from(format!("project file {id}")))
            .label(name)
            .checked(self.checked.contains(&id))
            .disabled(self.busy || file.version.is_none())
            .on_click(cx.listener(move |this, on: &bool, _, cx| {
                this.checked.retain(|one| *one != id);
                if *on {
                    this.checked.push(id.clone());
                }
                cx.notify();
            }));
        row()
            .gap(px(8.))
            .child(pointed(tick, format!("project file {called}")))
            .child(quiet(detail, cx))
    }
    fn draw_earlier(
        &self,
        known: &Known,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let fields = self.form.read(cx).blank_texts();
        if known.earlier.is_empty() || fields.is_empty() {
            return None;
        }
        let mut requests = vec![(String::new(), cx.text("approvals.project.pick"))];
        requests.extend(
            known
                .earlier
                .iter()
                .map(|(id, title)| (id.clone(), title.clone().into())),
        );
        let this = cx.entity().downgrade();
        let request = choice_button(
            "earlier-request",
            &self.earlier,
            requests,
            move |id: String, _, cx| {
                let _ = this.update(cx, |this, cx| {
                    this.earlier = id;
                    cx.notify();
                });
            },
        );
        let into = (!self.earlier.is_empty()).then(|| {
            let mut targets = vec![(String::new(), cx.text("approvals.project.target"))];
            targets.extend(
                fields
                    .iter()
                    .map(|(id, label)| (id.clone(), label.clone().into())),
            );
            let there = fields.iter().any(|(id, _)| *id == self.target);
            let target = if there {
                self.target.clone()
            } else {
                String::new()
            };
            let this = cx.entity().downgrade();
            let choose = choice_button(
                "earlier-target",
                &target,
                targets,
                move |id: String, _, cx| {
                    let _ = this.update(cx, |this, cx| {
                        this.target = id;
                        cx.notify();
                    });
                },
            );
            let off = self.busy || target.is_empty();
            let insert = Button::new("insert-request")
                .outline()
                .small()
                .label(cx.text("approvals.project.insert"))
                .disabled(off)
                .on_click(cx.listener(move |this, _, window, cx| {
                    let link = format!("#/approvals/{}", ows_ui::route::encode(&this.earlier));
                    let target = target.clone();
                    this.form
                        .update(cx, |form, cx| form.put(&target, link, window, cx));
                    (this.earlier, this.target) = (String::new(), String::new());
                    cx.notify();
                }))
                .named("insert-request");
            row().gap(px(8.)).child(choose).child(insert)
        });
        let words = into
            .is_some()
            .then(|| quiet(cx.text("approvals.project.private"), cx));
        Some(field(
            cx.text("approvals.project.earlier"),
            column()
                .gap(px(6.))
                .child(row().flex_wrap().gap(px(8.)).child(request).children(into))
                .children(words),
            cx,
        ))
    }
}
impl Render for OfProject {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let known = match &self.known {
            Loaded::Waiting => return column().child(waiting_rows(2)),
            Loaded::Failed(error) => {
                let error = error.clone();
                let again = cx.listener(|this, _, _, cx| this.look(cx));
                return column().child(failed(&error, again, cx));
            }
            Loaded::Ready(known) => known.clone(),
        };
        let files = known.files.iter().map(|file| self.draw_file(file, cx));
        let files = files.collect::<Vec<_>>();
        let files = (!files.is_empty()).then(|| {
            field(
                cx.text("approvals.project.files"),
                column()
                    .gap(px(6.))
                    .children(files)
                    .child(quiet(cx.text("approvals.project.filesHelp"), cx)),
                cx,
            )
        });
        column()
            .gap(px(18.))
            .children(self.draw_earlier(&known, cx))
            .children(files)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_means_one_saved_version() {
        let version = |number: i64, content: i64, note: Option<&str>| Version {
            id: number.to_string(),
            version_number: number,
            content_revision: content,
            note: note.map(str::to_owned),
            approvals: vec![],
        };
        let versions = [
            version(1, 1_700, None),
            version(2, 1_800, Some("saved at collab:7")),
        ];
        let pinned = |revision: Option<&str>, native: Option<i64>| Binding {
            pinned_revision: revision.map(str::to_owned),
            pinned_native_revision: native,
            ..Binding::default()
        };
        let number = |binding: &Binding| meant(binding, &versions).map(|one| one.version_number);
        assert_eq!(number(&pinned(Some("1700"), None)), Some(1));
        assert_eq!(number(&pinned(Some("collab:7"), None)), Some(2));
        assert_eq!(number(&pinned(None, Some(7))), Some(2));
        assert_eq!(number(&pinned(Some("1800"), Some(9))), None);
        assert_eq!(number(&pinned(None, None)), None);
    }
}
