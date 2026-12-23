//! How much room the files take: the person's own on the storage page, and what a shared drive holds over its files.

use crate::{Drive, file::File, go, place::Place};
use gpui::{AnyElement, Context, IntoElement, SharedString, div, prelude::*, px};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    progress::Progress,
};
use ows_api::drive::{
    DriveStorageGet, DriveStorageGetInput, DriveStorageGetOutput, StorageSummaryOutput,
};
use ows_ui::{
    Calls, Named, Paints, Words,
    parts::{banner, column, heading, quiet, row, symbol},
    when,
};

/// The shared drive the open folder is in, with what it holds once the workspace has said so.
#[derive(Default)]
pub struct Holding {
    drive: String,
    known: Option<DriveStorageGetOutput>,
}

/// Whether a status is one to warn of.
fn is_scarce(status: &str) -> bool {
    ["warning", "critical", "exceeded"].contains(&status)
}
fn bytes(size: f64) -> SharedString {
    when::size(size as i64).into()
}

impl Drive {
    /// The shared drive the open folder is, or is in.
    fn drive_here(&self) -> Option<&File> {
        let folder = self.folder()?;
        let top = self.files()?.path(folder).last().unwrap_or(folder);
        top.is_drive().then_some(top)
    }

    /// Reads what the shared drive holds, when another one is opened or something in it changed.
    pub fn keep_holding(&mut self, again: bool, cx: &mut Context<Self>) {
        let here = self.drive_here().map(|drive| drive.id.clone());
        let here = here.unwrap_or_default();
        if self.holding.drive == here && !again {
            return;
        }
        if self.holding.drive != here {
            self.holding = Holding {
                drive: here.clone(),
                known: None,
            };
        }
        if !here.is_empty() {
            let input = DriveStorageGetInput { id: here.clone() };
            cx.call::<DriveStorageGet>(input, move |this, answer, _| {
                if let (Ok(known), true) = (answer, this.holding.drive == here) {
                    this.holding.known = Some(known);
                }
            });
        }
    }

    /// Who is in the shared drive and what it holds, under its name.
    pub fn draw_holding(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let known = self.holding.known.as_ref()?;
        let drive = self.folder().filter(|folder| folder.is_drive())?.clone();
        let used = when::size(known.used_bytes);
        let items = known.item_count.to_string();
        let held = match known.limit_bytes {
            Some(limit) => cx.text_with(
                "drive.teamDrives.storageWithLimit",
                &[
                    ("used", used.into()),
                    ("limit", when::size(limit).into()),
                    ("items", items.into()),
                ],
            ),
            None => cx.text_with(
                "drive.teamDrives.storageSummary",
                &[("used", used.into()), ("items", items.into())],
            ),
        };
        let people = cx.text_with(
            "drive.teamDrives.peopleCount",
            &[("count", known.member_count.into())],
        );
        let may_manage = drive.capabilities.can_manage_access;
        let (seen, managed) = (drive.clone(), drive);
        Some(
            row()
                .flex_none()
                .gap(px(12.))
                .px(px(16.))
                .py(px(8.))
                .child(symbol("folder_shared").size(px(20.)))
                .child(
                    Button::new("drive-people")
                        .link()
                        .small()
                        .label(people)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.manage(&seen, window, cx);
                        }))
                        .named("drive-people"),
                )
                .child(quiet(held, cx).flex_1())
                .children(may_manage.then(|| {
                    Button::new("manage-members")
                        .outline()
                        .small()
                        .label(cx.text("drive.teamDrives.manageMembers"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.manage(&managed, window, cx);
                        }))
                        .named("manage-members")
                }))
                .into_any_element(),
        )
    }

    /// Says that room gets scarce, in the shared drive that is open before the person's own.
    pub fn draw_scarce(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let here = self.holding.known.as_ref();
        let own = self.storage.ready();
        let (family, status, advice, own) =
            if let Some(here) = here.filter(|here| is_scarce(&here.status)) {
                (
                    "drive.teamDrives.quotaAlert.",
                    &here.status,
                    &here.remediation,
                    false,
                )
            } else {
                let own = own.filter(|own| is_scarce(&own.status))?;
                ("drive.storage.", &own.status, &own.remediation, true)
            };
        let title = cx.text(&format!("{family}{status}"));
        let advice = advice.clone().map_or_else(
            || cx.text("drive.storage.alertRemediation"),
            SharedString::from,
        );
        let link = |name: &'static str, text: &str, place: Place, cx: &Context<Self>| {
            Button::new(name)
                .ghost()
                .small()
                .label(cx.text(text))
                .on_click(move |_, window, cx| go(&place, window, cx))
                .named(name)
        };
        let own = own && self.place != Place::Storage;
        Some(
            row()
                .flex_none()
                .pr(px(12.))
                .bg(cx.paint().surface_container)
                .child(
                    div()
                        .flex_1()
                        .child(banner("cloud", format!("{title}. {advice}"), cx)),
                )
                .children(own.then(|| {
                    link(
                        "view-storage",
                        "drive.storage.viewStorage",
                        Place::Storage,
                        cx,
                    )
                }))
                .child(link("view-trash", "drive.page.trash", Place::Trash, cx))
                .named("scarce")
                .into_any_element(),
        )
    }

    /// What the storage page says over the largest files: how much is used, by which app, and of what.
    pub fn draw_usage(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let known: &StorageSummaryOutput = self.storage.ready()?;
        let most = [("quota", bytes(known.effective_quota_bytes).as_ref().into())];
        let part =
            (known.percent_used as f32).clamp(if known.used_bytes > 0. { 1. } else { 0. }, 100.);
        let app = |text: &str, size: f64| {
            let size = [("size", bytes(size).as_ref().into())];
            quiet(cx.text_with(text, &size), cx)
        };
        let pool = &known.org_pool;
        let pool = [
            ("used", bytes(pool.used_bytes).as_ref().into()),
            ("total", bytes(pool.total_bytes).as_ref().into()),
            ("seats", pool.licensed_seats.to_string().into()),
        ];
        Some(
            column()
                .relative()
                .flex_none()
                .gap(px(10.))
                .px(px(16.))
                .py(px(14.))
                .child(
                    row()
                        .items_end()
                        .gap(px(8.))
                        .child(heading(bytes(known.used_bytes)).text_size(px(24.)))
                        .child(quiet(cx.text_with("drive.ofQuotaUsed", &most), cx)),
                )
                .child(Progress::new("usage").value(part).h(px(6.)).max_w(px(640.)))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(20.))
                        .child(app("drive.storage.appDrive", known.by_app.drive))
                        .child(app("drive.storage.appMail", known.by_app.mail))
                        .child(app("drive.storage.appChat", known.by_app.chat))
                        .child(app("drive.storage.appMeet", known.by_app.meet)),
                )
                .child(
                    quiet(cx.text_with("drive.storage.poolSummary", &pool), cx).text_size(px(12.)),
                )
                .named("usage")
                .into_any_element(),
        )
    }
}
