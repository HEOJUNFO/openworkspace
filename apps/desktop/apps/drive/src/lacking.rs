//! Who cannot open which file, before files are sent to people: `platform/client-core/src/files/FileAccessDialog.tsx`
//! and the rules of its `access-logic.ts`. Nothing is given that the person may not give, nor to whom it cannot be.

use crate::form::{Offer, hint, select};
use gpui::{App, Div, SharedString, div, prelude::*, px};
use gpui_component::radio::Radio;
use ows_api::drive::{
    FileAccessCheck, FileAccessCheckInput, FileAccessCheckOutput,
    file_access_check::{CannotOpenItem, Recipient},
};
use ows_client::Api;
use ows_ui::{
    Answer, Named, Words,
    parts::{banner, column, heading, row},
};
use serde_json::{Value, json};
use std::rc::Rc;

const ROLES: [&str; 3] = ["viewer", "commenter", "editor"];

pub struct Check(FileAccessCheckOutput);

impl Check {
    pub fn ask(api: &Api, files: Vec<String>, recipients: Vec<Recipient>) -> Answer<Self> {
        api.call::<FileAccessCheck>(&FileAccessCheckInput { files, recipients })
            .map(Self)
    }
    /// Calls people by the names the person chose them by.
    pub fn name(&mut self, name: impl Fn(&str) -> Option<String>) {
        for one in self
            .0
            .files
            .iter_mut()
            .flat_map(|file| &mut file.cannot_open)
        {
            if let Some(name) = name(&one.id) {
                one.name = Some(name);
            }
        }
    }
    pub fn is_lacking(&self) -> bool {
        self.0.external == Some(true)
            || self.0.files.iter().any(|file| !file.cannot_open.is_empty())
    }
    /// The roles the person may give on every file that can be given, the least first.
    fn roles(&self) -> Vec<&'static str> {
        let given: Vec<_> = self
            .0
            .files
            .iter()
            .filter(|file| file.can_share && file.cannot_open.iter().any(can_be_given))
            .collect();
        if given.is_empty() {
            return vec![];
        }
        ROLES
            .into_iter()
            .filter(|role| {
                given.iter().all(|file| {
                    file.grantable
                        .as_ref()
                        .is_none_or(|roles| roles.iter().any(|one| one == role))
                })
            })
            .collect()
    }
}
fn can_be_given(one: &CannotOpenItem) -> bool {
    one.shareable != Some(false)
}

/// The question, and what is answered to it so far.
pub struct Lacking {
    check: Check,
    roles: Vec<&'static str>,
    /// The role they are given. None gives them nothing.
    role: Option<String>,
}

impl Lacking {
    pub fn new(check: Check) -> Self {
        let roles = check.roles();
        Self {
            role: roles.first().map(|role| (*role).to_owned()),
            roles,
            check,
        }
    }

    /// The input of each grant that is to be made.
    pub fn grants(&self) -> Vec<Value> {
        let Some(role) = &self.role else {
            return vec![];
        };
        self.check
            .0
            .files
            .iter()
            .filter(|file| file.can_share)
            .flat_map(|file| {
                file.cannot_open
                    .iter()
                    .filter(|one| can_be_given(one))
                    .map(|one| {
                        json!({
                            "id": file.file.id, "role": role,
                            "subject": { "kind": one.kind, "id": one.id },
                        })
                    })
            })
            .collect()
    }

    pub fn action(&self, cx: &App) -> SharedString {
        cx.text(if self.role.is_some() {
            "drive.fileAccess.shareAndSend"
        } else {
            "drive.fileAccess.sendAnyway"
        })
    }

    pub fn draw(
        &self,
        busy: bool,
        change: impl Fn(&dyn Fn(&mut Self), &mut App) + 'static,
        cx: &App,
    ) -> Div {
        let change = Rc::new(change);
        let files = || {
            let files = self.check.0.files.iter();
            files.filter(|file| !file.cannot_open.is_empty())
        };
        let outside = self.check.0.external == Some(true);
        let unknown = |one: &&CannotOpenItem| one.unknown == Some(true);
        let title = if outside {
            "drive.fileAccess.externalTitle"
        } else if !self.roles.is_empty() {
            "drive.fileAccess.title"
        } else if files().any(|file| !file.cannot_open.iter().all(|one| unknown(&one))) {
            "drive.fileAccess.cannotTitle"
        } else {
            "drive.fileAccess.unknownTitle"
        };
        let names = |all: Vec<&CannotOpenItem>| -> String {
            all.iter()
                .map(|one| one.name.as_deref().unwrap_or(&one.id))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let lines = files().map(|file| {
            let name = file.file.name.as_deref().unwrap_or(&file.file.id);
            let (unsure, cannot): (Vec<_>, Vec<_>) = file.cannot_open.iter().partition(unknown);
            let kept: Vec<_> = file
                .cannot_open
                .iter()
                .filter(|one| !can_be_given(one))
                .collect();
            let say = |id: &str, people: Vec<&CannotOpenItem>| {
                let given = [("name", name.into()), ("people", names(people).into())];
                div().child(cx.text_with(id, &given))
            };
            column()
                .gap(px(2.))
                .when(!cannot.is_empty(), |line| {
                    line.child(say("drive.fileAccess.cannotOpen", cannot))
                })
                .when(!unsure.is_empty(), |line| {
                    line.child(say("drive.fileAccess.unknown", unsure))
                })
                .when(!file.can_share, |line| {
                    line.child(hint(cx.text("drive.fileAccess.cannotShare"), cx))
                })
                .when(file.can_share && !kept.is_empty(), |line| {
                    let people = names(kept);
                    let text =
                        cx.text_with("drive.fileAccess.notFromHere", &[("people", people.into())]);
                    line.child(hint(text, cx))
                })
        });
        let body = column()
            .gap(px(12.))
            .child(heading(cx.text(title)))
            .when(outside, |body| {
                body.child(banner("warning", cx.text("drive.fileAccess.external"), cx))
            })
            .children(lines);
        if self.roles.is_empty() {
            let none = files().next().is_some() && files().all(|file| !file.can_share);
            return body.when(none, |body| {
                body.child(hint(cx.text("drive.fileAccess.cannotShareAny"), cx))
            });
        }
        let first = self.roles[0];
        let radio = |name: &'static str, text: &str, given: bool| {
            let change = change.clone();
            div()
                .relative()
                .child(
                    Radio::new(name)
                        .label(cx.text(text))
                        .checked(self.role.is_some() == given)
                        .disabled(busy)
                        .on_click(move |_, _, cx| {
                            change(&|this| this.role = given.then(|| first.to_owned()), cx);
                        }),
                )
                .named(name)
        };
        let (given, nothing) = (
            radio("give", "drive.fileAccess.shareWithThem", true),
            radio("give-nothing", "drive.fileAccess.dontShare", false),
        );
        let role = self.role.clone().map(|role| {
            let offers = self
                .roles
                .iter()
                .map(|role| Offer::new(*role, cx.text(&format!("drive.fileAccess.role.{role}"))))
                .collect();
            row()
                .gap(px(8.))
                .pl(px(24.))
                .child(cx.text("drive.fileAccess.role"))
                .child(select(
                    "given-role",
                    &role,
                    offers,
                    busy,
                    move |role, _, cx| {
                        change(&|this| this.role = Some(role.clone()), cx);
                    },
                ))
        });
        body.child(heading(cx.text("drive.fileAccess.giveAccess")).text_size(px(13.)))
            .child(given)
            .children(role)
            .child(nothing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(value: Value) -> Check {
        Check(serde_json::from_value(value).unwrap())
    }

    #[test]
    fn nothing_is_given_that_may_not_be() {
        let who = json!([
            { "kind": "user", "id": "a" }, { "kind": "user", "id": "b", "shareable": false },
        ]);
        let asked = check(json!({ "files": [
            { "file": { "id": "one" }, "canShare": true, "cannotOpen": who, "grantable": ["viewer", "commenter"] },
            { "file": { "id": "two" }, "canShare": false, "cannotOpen": who },
            { "file": { "id": "three" }, "canShare": true, "cannotOpen": [] },
        ]}));
        assert!(asked.is_lacking());
        let mut lacking = Lacking::new(asked);
        assert_eq!(lacking.roles, ["viewer", "commenter"]);
        let grants = lacking.grants();
        assert_eq!(grants.len(), 1);
        assert_eq!(grants[0]["id"], "one");
        assert_eq!(grants[0]["subject"]["id"], "a");
        lacking.role = None;
        assert!(lacking.grants().is_empty());
    }

    #[test]
    fn nobody_is_asked_about_where_everyone_can_open_all() {
        let asked = check(json!({ "files": [
            { "file": { "id": "one" }, "canShare": true, "cannotOpen": [] },
        ]}));
        assert!(!asked.is_lacking() && asked.roles().is_empty());
        assert!(check(json!({ "files": [], "external": true })).is_lacking());
    }
}
