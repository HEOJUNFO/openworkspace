//! What can be done: with the chosen files, in their menu and over the list, and in the New menu. What the person may
//! not do is there and cannot be clicked, as on the page, so that they know to ask.

use crate::{
    Drive,
    convert::{ask_for_copy, edit_in},
    details::Part,
    file::{File, MADE, editors, look},
    place::Place,
};
use gpui::{App, Context, Entity, SharedString, Window};
use gpui_component::menu::{PopupMenu, PopupMenuItem};
use ows_ui::{Words, parts::menu_item, workspace::open_in_browser};
use std::rc::Rc;

pub type Act = Rc<dyn Fn(&mut Drive, &mut Window, &mut Context<Drive>)>;

pub struct Action {
    pub name: &'static str,
    pub icon: &'static str,
    pub text: SharedString,
    pub allowed: bool,
    /// Whether it stands over the list as well, and not in the menu alone.
    pub handy: bool,
    /// Whether a line stands before it in the menu.
    pub apart: bool,
    pub act: Act,
}

fn action(
    name: &'static str,
    icon: &'static str,
    text: SharedString,
    act: impl Fn(&mut Drive, &mut Window, &mut Context<Drive>) + 'static,
) -> Action {
    Action {
        name,
        icon,
        text,
        allowed: true,
        handy: false,
        apart: false,
        act: Rc::new(act),
    }
}
impl Action {
    fn allowed(mut self, allowed: bool) -> Self {
        self.allowed = allowed;
        self
    }
    fn handy(mut self) -> Self {
        self.handy = true;
        self
    }
    fn apart(mut self) -> Self {
        self.apart = true;
        self
    }
}

/// Everything that can be done with these files.
fn actions(drive: &Drive, files: &[File], cx: &App) -> Vec<Action> {
    let all = files.to_vec();
    let every = |may: fn(&File) -> bool| files.iter().all(may);
    let mut out = vec![];
    if files.is_empty() {
        return out;
    }
    if drive.place == Place::Trash || files.iter().any(|file| file.trashed_at.is_some()) {
        let restored = all.clone();
        out.push(
            action(
                "restore",
                "history",
                cx.text("drive.restore"),
                move |this, window, cx| this.restore(restored.clone(), window, cx),
            )
            .allowed(every(|file| file.capabilities.can_trash))
            .handy(),
        );
        out.push(
            action(
                "delete",
                "delete_forever",
                cx.text("drive.deleteForever"),
                move |this, window, cx| this.ask_to_delete(all.clone(), window, cx),
            )
            .allowed(every(|file| file.capabilities.can_delete))
            .handy(),
        );
        return out;
    }
    let one = match files {
        [file] => Some(file.clone()),
        _ => None,
    };
    if let Some(file) = one.clone() {
        let opened = file.clone();
        out.push(action(
            "open",
            if file.is_folder() {
                "folder"
            } else {
                "visibility"
            },
            cx.text("drive.open"),
            move |this, window, cx| this.open_file(&opened, window, cx),
        ));
        if !file.is_folder() {
            let shown = file.clone();
            out.push(action(
                "browser",
                "open_in_new",
                cx.text("drive.openInBrowser"),
                move |_, _, cx| crate::acts::open_in_the_browser(&shown, cx),
            ));
        }
        for (kind, name) in editors(&file).iter().zip(["edit-copy", "edit-other-copy"]) {
            let edited = file.clone();
            out.push(
                action(
                    name,
                    look(kind).0,
                    edit_in(kind, cx),
                    move |_, window, cx| {
                        ask_for_copy(&edited, kind, window, cx);
                    },
                )
                .allowed(file.capabilities.can_duplicate && file.capabilities.can_download),
            );
        }
        if file.is_drive() {
            let managed = file.clone();
            out.push(
                action(
                    "manage",
                    "group",
                    cx.text("drive.teamDrives.manage"),
                    move |this, window, cx| this.manage(&managed, window, cx),
                )
                .handy(),
            );
        }
        let renamed = file.clone();
        out.push(
            action(
                "rename",
                "edit",
                cx.text("drive.rename"),
                move |this, window, cx| this.rename(&renamed, window, cx),
            )
            .allowed(file.capabilities.can_edit)
            .apart(),
        );
        if !file.is_folder() {
            let copied = file.clone();
            out.push(
                action(
                    "copy",
                    "content_copy",
                    cx.text("drive.makeACopy"),
                    move |this, window, cx| this.copy(&copied, window, cx),
                )
                .allowed(file.capabilities.can_duplicate),
            );
        }
        let informed = file.clone();
        out.push(
            action(
                "info",
                "info",
                cx.text("drive.fileInformation"),
                move |this, window, cx| this.inform(&informed, Part::Facts, window, cx),
            )
            .handy(),
        );
        if !file.is_folder() {
            let reviewed = file.clone();
            out.push(action(
                "versions",
                "history",
                cx.text("drive.approvals.versionsMenu"),
                move |this, window, cx| this.inform(&reviewed, Part::Review, window, cx),
            ));
            let asked = file.clone();
            if file.capabilities.can_edit && file.source.is_none() {
                out.push(action(
                    "approval",
                    "approval",
                    cx.text("drive.approvals.requestAction"),
                    move |this, window, cx| this.ask_for_approval(&asked, window, cx),
                ));
            }
            if file.source.is_none() {
                let published = file.clone();
                out.push(action(
                    "publish",
                    "send",
                    cx.text("drive.publish.action"),
                    move |this, window, cx| this.publish(&published, window, cx),
                ));
            }
            let told = file.clone();
            out.push(action(
                "notify",
                "notifications",
                cx.text("drive.notificationSettings"),
                move |this, window, cx| this.ask_what_to_tell(&told, window, cx),
            ));
        }
        // Who has a shared drive are its members.
        if !file.is_drive() {
            let shared = file.clone();
            out.push(
                action(
                    "share",
                    "person_add",
                    cx.text("drive.share"),
                    move |this, window, cx| this.share(&shared, window, cx),
                )
                .allowed(file.capabilities.can_see_access)
                .handy()
                .apart(),
            );
        }
        out.push(action(
            "link",
            "link",
            cx.text("drive.copyLink"),
            move |this, window, cx| this.copy_link(&file, window, cx),
        ));
    }
    if !files.iter().any(File::is_drive) {
        let moved = all.clone();
        out.push(
            action(
                "move",
                "drive_file_move",
                cx.text("drive.move"),
                move |this, window, cx| this.ask_where(moved.clone(), window, cx),
            )
            .allowed(every(|file| file.capabilities.can_move))
            .handy()
            .apart(),
        );
    }
    let starred = every(File::is_starred);
    let stars = all.clone();
    out.push(
        action(
            "star",
            if starred { "star-fill" } else { "star" },
            cx.text(if starred {
                "drive.removeFromStarred"
            } else {
                "drive.addToStarred"
            }),
            move |this, window, cx| this.star(stars.clone(), !starred, window, cx),
        )
        .handy(),
    );
    let downloaded = all.clone();
    out.push(
        action(
            "download",
            "download",
            cx.text("drive.download"),
            move |this, window, cx| this.download(downloaded.clone(), window, cx),
        )
        .allowed(every(|file| file.capabilities.can_download))
        .handy(),
    );
    out.push(
        action(
            "trash",
            "delete",
            cx.text("drive.moveToTrash"),
            move |this, window, cx| this.trash(all.clone(), window, cx),
        )
        .allowed(every(|file| file.capabilities.can_trash))
        .handy()
        .apart(),
    );
    out
}

/// Those that stand over the list.
pub fn toolbar(drive: &Drive, files: &[File], cx: &App) -> Vec<Action> {
    let mut actions = actions(drive, files, cx);
    actions.retain(|action| action.handy);
    actions
}

fn item(action: &Action, view: &Entity<Drive>) -> PopupMenuItem {
    let (act, view) = (action.act.clone(), view.clone());
    menu_item(action.name, action.icon, action.text.clone())
        .disabled(!action.allowed)
        .on_click(move |_, window, cx| view.update(cx, |this, cx| act(this, window, cx)))
}

/// The menu of the chosen files, or of the place where none is.
pub fn on_chosen(
    menu: PopupMenu,
    view: &Entity<Drive>,
    window: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let drive = view.read(cx);
    let chosen = drive.chosen();
    if chosen.is_empty() {
        return new_files(menu, view, window, cx);
    }
    on_files(menu, view, &chosen, cx)
}

/// The menu of these files.
pub fn on_files(
    menu: PopupMenu,
    view: &Entity<Drive>,
    files: &[File],
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let actions = actions(view.read(cx), files, cx);
    let all_allowed = actions.iter().all(|action| action.allowed);
    let mut menu = menu.max_h(gpui::px(560.)).scrollable(true);
    for action in &actions {
        if action.apart {
            menu = menu.separator();
        }
        menu = menu.item(item(action, view));
    }
    if !all_allowed {
        menu = menu.separator().label(cx.text("drive.askForAccess"));
    }
    menu
}

/// The New menu: a folder, uploads, and every kind of file. What the organization turned off says why.
pub fn new_files(
    menu: PopupMenu,
    view: &Entity<Drive>,
    _: &mut Window,
    cx: &mut Context<PopupMenu>,
) -> PopupMenu {
    let drive = view.read(cx);
    let creation = drive.creation.ready().cloned();
    let may_add = drive.may_add();
    let may_make_drives = creation
        .as_ref()
        .is_none_or(|policy| policy.allow_shared_drive_creation);
    let refused = |kind: &str| -> Option<String> {
        let policy = creation.as_ref()?;
        if !policy.allow_file_creation {
            return Some(policy.reason.clone().unwrap_or_default());
        }
        policy.disabled_kinds.get(kind).cloned()
    };
    let modules = &ows_ui::Workspace::of(cx).modules;
    let kinds: Vec<&'static str> = MADE
        .into_iter()
        .filter(|kind| match *kind {
            "form" => modules.contains("forms"),
            "site" => modules.contains("sites"),
            _ => modules.contains("office"),
        })
        .collect();
    let act = |act: fn(&mut Drive, &mut Window, &mut Context<Drive>)| {
        let view = view.clone();
        move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| act(this, window, cx));
        }
    };
    let entry = |name: &'static str, icon, id: &str, kind: &str| {
        menu_item(name, icon, cx.text(id)).disabled(!may_add || refused(kind).is_some())
    };
    let mut menu = menu
        .max_h(gpui::px(560.))
        .scrollable(true)
        .item(
            entry("new-folder", "folder", "drive.newFolder", "folder")
                .on_click(act(Drive::new_folder)),
        )
        .separator()
        .item(
            entry("upload-files", "upload", "drive.fileUpload", "upload")
                .on_click(act(Drive::choose_files)),
        )
        .item(
            entry("upload-folder", "folder", "drive.folderUpload", "upload")
                .on_click(act(Drive::choose_folder)),
        )
        .item(
            menu_item(
                "from-template",
                "grid_view",
                cx.text("drive.orgTemplates.fromTemplate"),
            )
            .disabled(
                !may_add
                    || !modules.contains("office")
                    || creation
                        .as_ref()
                        .is_some_and(|policy| !policy.allow_file_creation),
            )
            .on_click(act(Drive::choose_template)),
        )
        .item(
            menu_item("import", "open_in_new", cx.text("drive.importInBrowser"))
                .on_click(|_, _, cx| open_in_browser(&Place::Mine.route(), cx)),
        )
        .separator();
    for kind in &kinds {
        let (view, kind) = (view.clone(), *kind);
        menu = menu.item(
            menu_item(
                format!("new {kind}"),
                look(kind).0,
                cx.text(&format!("drive.kind.{kind}")),
            )
            .disabled(!may_add || refused(kind).is_some())
            .on_click(move |_, window, cx| {
                view.update(cx, |this, cx| this.make(kind, window, cx));
            }),
        );
    }
    menu = menu.separator().item(
        menu_item("new-drive", "folder_shared", cx.text("drive.newProject"))
            .disabled(!may_make_drives)
            .on_click(act(Drive::new_drive)),
    );
    let reasons: std::collections::BTreeSet<String> = kinds
        .iter()
        .filter_map(|kind| refused(kind))
        .filter(|reason| !reason.is_empty())
        .collect();
    for reason in reasons {
        menu = menu.separator().label(reason);
    }
    menu
}
