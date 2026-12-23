//! What those who have the file may do with it beyond their role.

use super::*;
use crate::access::Setting;

impl Share {
    pub(super) fn settings_button(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        icon_button(
            "share-settings",
            "settings",
            cx.text("drive.share.settings"),
        )
        .on_click(cx.listener(|this, _, _, cx| {
            this.view = View::Settings;
            cx.notify();
        }))
        .named("share-settings")
    }

    pub(super) fn draw_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some(access) = self.access.ready() else {
            return div().into_any_element();
        };
        let may = self.file.capabilities.can_manage_access && !self.busy;
        let view = cx.entity();
        let set = |changes: fn(bool) -> Vec<(&'static str, String)>| {
            let view = view.clone();
            move |on: bool, window: &mut Window, cx: &mut gpui::App| {
                view.update(cx, |this, cx| this.set(changes(on), window, cx));
            }
        };
        let locked = |setting: Option<&Setting>| {
            setting
                .and_then(|setting| setting.locked.as_ref())
                .map(|locked| {
                    let given = [("reason", (&locked.reason).into())];
                    hint(cx.text_with("drive.share.locked", &given), cx)
                })
                .or_else(|| {
                    setting
                        .is_some_and(|setting| setting.by_administrator == Some(true))
                        .then(|| hint(cx.text("drive.share.setByAdministrator"), cx))
                })
        };
        let invite = access.setting("collaborators.invite");
        // Two settings govern taking a copy out: copying the content, and taking the file out. One box sets both.
        let out = [access.setting("take_out"), access.setting("copy")];
        let reach = |role: &str| {
            out.iter()
                .all(|one| one.is_some_and(|one| rank(role) >= rank(&one.value)))
        };
        let may_be = |role: &str| {
            out.iter().all(|one| {
                one.is_some_and(|one| {
                    one.locked.is_none()
                        && one
                            .choices
                            .iter()
                            .any(|choice| choice.value == role && choice.available)
                })
            })
        };
        let (editors, viewers) = (reach("editor"), reach("viewer"));
        let limited = out.iter().flatten().any(|setting| setting.from == "drive");
        let mut list = column()
            .gap(px(8.))
            .child(section(cx.text("drive.share.access")))
            .child(tick(
                "editors-share",
                cx.text("drive.share.editorsCanShare"),
                invite.is_some_and(|invite| rank(&invite.value) <= rank("editor")),
                !may || invite.is_none_or(|invite| invite.locked.is_some()),
                set(|on| {
                    let role = if on { "editor" } else { "manager" };
                    vec![("collaborators.invite", role.to_owned())]
                }),
            ))
            .children(locked(invite))
            .child(section(cx.text("drive.share.whoCanDownload")).mt(px(8.)))
            .child(tick(
                "editors-out",
                cx.text("drive.share.editors"),
                editors,
                !may || !may_be(if editors { "manager" } else { "editor" }),
                set(|on| both(if on { "editor" } else { "manager" })),
            ))
            .child(tick(
                "viewers-out",
                cx.text("drive.share.commentersAndViewers"),
                viewers,
                !may || !editors || !may_be(if viewers { "editor" } else { "viewer" }),
                set(|on| both(if on { "viewer" } else { "editor" })),
            ))
            .children(limited.then(|| hint(cx.text("drive.share.limitedByDrive"), cx)))
            .children(locked(out.iter().flatten().copied().find(|setting| {
                setting.locked.is_some() || setting.by_administrator == Some(true)
            })))
            .child(section(cx.text("drive.share.moreSettings")).mt(px(8.)));
        for (key, text) in [
            ("collaborators.view", "drive.share.setting.view"),
            ("comment", "drive.share.setting.comment"),
        ] {
            let Some(setting) = access.setting(key) else {
                continue;
            };
            let offers = setting
                .choices
                .iter()
                .map(|choice| {
                    let mut text = cx
                        .text(&format!("drive.share.atLeast.{}", choice.value))
                        .to_string();
                    if let Some(by) = &choice.excluded_by {
                        let why = cx.text(&format!("drive.share.excludedBy.{by}"));
                        text = format!("{text} ({why})");
                    }
                    Offer::new(&choice.value, text).allowed(choice.available)
                })
                .collect();
            let from = match setting.from.as_str() {
                "folder" => {
                    let folder =
                        self.folder_name(setting.folder.as_deref().unwrap_or_default(), cx);
                    let given = [("name", folder.as_str().into())];
                    Some(cx.text_with("drive.share.limitedByFolder", &given))
                }
                "policy" => Some(cx.text("drive.share.limitedByPolicy")),
                _ => None,
            };
            let view = view.clone();
            list = list.child(
                row()
                    .gap(px(12.))
                    .child(
                        column()
                            .flex_1()
                            .child(cx.text(text))
                            .children(from.map(|from| hint(from, cx)))
                            .children(locked(Some(setting))),
                    )
                    .child(select(
                        key,
                        &setting.value,
                        offers,
                        !may || setting.locked.is_some(),
                        move |value, window, cx| {
                            view.update(cx, |this, cx| this.set(vec![(key, value)], window, cx));
                        },
                    )),
            );
        }
        if !self.file.capabilities.can_manage_access {
            list = list.child(hint(cx.text("drive.share.onlyManagersChangeSettings"), cx));
        }
        list.into_any_element()
    }
}

/// Both settings that govern taking a copy out.
fn both(role: &str) -> Vec<(&'static str, String)> {
    vec![("take_out", role.to_owned()), ("copy", role.to_owned())]
}
