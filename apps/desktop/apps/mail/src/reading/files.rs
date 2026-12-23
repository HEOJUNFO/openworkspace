//! The files that came with a message: listed under it and in the list, looked at, saved, and put into Drive.

mod look;

use crate::known::{Attachment, Card, Listed};
use crate::pages::Key;
use base64::{Engine, engine::general_purpose::STANDARD};
use gpui::{
    AnyElement, App, AppContext, Div, IntoElement, SharedString, Window, div, prelude::*, px,
};
use gpui_component::{WindowExt, menu::DropdownMenu};
use look::Look;
use ows_api::mail::{AttachmentGet, AttachmentGetInput};
use ows_client::{
    Api, CallError,
    transfer::{self, Destination},
};
use ows_ui::{
    Answer, Named, Paints, Route, Words, Workspace, open_link,
    parts::{column, icon_button, menu_item, quiet, row, symbol, toast, toast_problem, toast_with},
    when, work,
};
use std::path::{Path, PathBuf};

/// What the computer's own viewer is given. The name alone decides: what calls itself a document and ends in anything
/// else could be a program, and opening it would run it.
const VIEWED: [&str; 14] = [
    "pdf", "mp4", "webm", "mov", "m4v", "ogv", "mp3", "wav", "ogg", "oga", "m4a", "aac", "flac",
    "opus",
];
const WRITING: [&str; 12] = [
    "txt", "log", "csv", "tsv", "json", "xml", "yaml", "yml", "md", "markdown", "ini", "ics",
];

/// A file of a message, or of a message that is attached to it.
#[derive(Clone)]
pub struct Wanted {
    pub mailbox: String,
    pub message: String,
    pub attachment: String,
    pub part: Option<String>,
    pub name: String,
    pub kind: String,
}
impl Wanted {
    pub fn of(key: &Key, file: &Attachment) -> Self {
        Self {
            mailbox: key.0.clone(),
            message: key.1.clone(),
            attachment: file.blob_id.clone(),
            part: None,
            name: file.name.clone(),
            kind: file.r#type.to_lowercase(),
        }
    }
    fn get(&self, api: &Api) -> Answer<(String, Vec<u8>)> {
        let input = AttachmentGetInput {
            mailbox: self.mailbox.clone(),
            message: self.message.clone(),
            attachment: self.attachment.clone(),
            part: self.part.clone(),
        };
        let file = api.call::<AttachmentGet>(&input)?;
        Ok((file.r#type, bytes(&file.content)?))
    }
    fn extension(&self) -> String {
        let end = self
            .name
            .rsplit_once('.')
            .map(|(_, end)| end.to_lowercase());
        end.unwrap_or_default()
    }
    /// Whether it is a message itself.
    fn is_message(&self) -> bool {
        ["message/rfc822", "application/vnd.ms-outlook"].contains(&self.kind.as_str())
            || ["eml", "msg"].contains(&self.extension().as_str())
    }
    fn is_text(&self) -> bool {
        self.kind.starts_with("text/") && !self.kind.starts_with("text/html")
            || WRITING.contains(&self.extension().as_str())
    }
    pub fn icon(&self) -> &'static str {
        if self.is_message() {
            "mail"
        } else {
            icon(&self.kind, &self.name)
        }
    }
}
pub fn icon(kind: &str, name: &str) -> &'static str {
    let known = transfer::media_type(name).unwrap_or(kind);
    match known.split('/').next() {
        Some("image") => "image",
        Some("video") => "videocam",
        Some("audio") => "volume_up",
        _ if name.to_lowercase().ends_with(".ics") => "event",
        _ => "description",
    }
}
/// The bytes of what an answer carries.
pub fn bytes(content: &str) -> Answer<Vec<u8>> {
    STANDARD
        .decode(content)
        .map_err(|error| CallError::Unreadable(error.to_string()))
}

/// Does something with the workspace beside the interface, and comes back to the window with what came of it.
fn aside<T: Send + 'static>(
    window: &Window,
    cx: &App,
    work: impl FnOnce(&Api) -> Answer<T> + Send + 'static,
    then: impl FnOnce(T, &mut Window, &mut App) + 'static,
) {
    let api = Workspace::of(cx).api.clone();
    let answer = work::apart(move || work(&api));
    window
        .spawn(cx, async move |cx| {
            let Ok(answer) = answer.await else { return };
            let _ = cx.update(|window, cx| match answer {
                Ok(answer) => then(answer, window, cx),
                Err(error) => toast_problem(&error, window, cx),
            });
        })
        .detach();
}
fn unwritten(error: std::io::Error) -> CallError {
    CallError::Unreadable(error.to_string())
}

/// Asks where to put a file and saves it there. `get` is called once the place is known.
pub fn save(
    name: &str,
    get: impl FnOnce(&Api) -> Answer<Vec<u8>> + Send + 'static,
    window: &Window,
    cx: &App,
) {
    ows_ui::files::ask_place(name, window, cx, move |path, window, cx| {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        aside(
            window,
            cx,
            move |api| std::fs::write(&path, get(api)?).map_err(unwritten),
            move |(), window, cx| {
                toast(
                    cx.text_with("mail.files.saved", &[("name", name.into())]),
                    window,
                    cx,
                );
            },
        );
    });
}

impl Wanted {
    fn save(&self, window: &Window, cx: &App) {
        let file = self.clone();
        save(&self.name, move |api| Ok(file.get(api)?.1), window, cx);
    }

    /// Puts it into the person's Drive.
    fn to_drive(&self, window: &Window, cx: &App) {
        let (file, name) = (self.clone(), self.name.clone());
        aside(
            window,
            cx,
            move |api| {
                let folder = folder()?;
                let path = file.keep(folder.path(), api)?;
                let to = Destination {
                    name: Some(file.name.clone()),
                    media_type: Some(file.kind.clone()).filter(|kind| !kind.is_empty()),
                    ..Default::default()
                };
                transfer::upload(api, &path, &to, |_, _| true)
            },
            move |id, window, cx| {
                let text = cx.text_with("mail.files.inDrive", &[("name", name.into())]);
                let place = Route::of(["file", id.unwrap_or_default().as_str()]);
                let open = cx.text("mail.files.open");
                let show = move |window: &mut Window, cx: &mut App| {
                    ows_ui::open(place.clone(), window, cx);
                };
                toast_with(text, open, show, window, cx);
            },
        );
    }

    /// Opens a document, a sound or a film in the computer's own viewer.
    fn view(&self, window: &Window, cx: &App) {
        let file = self.clone();
        aside(
            window,
            cx,
            // The viewer reads the file for as long as it likes: the system clears the folder away later.
            move |api| file.keep(&folder()?.keep(), api),
            |path, _, cx| ows_ui::files::view(&path, cx),
        );
    }
    fn keep(&self, folder: &Path, api: &Api) -> Answer<PathBuf> {
        let path = folder.join(ows_ui::files::plain(&self.name));
        std::fs::write(&path, self.get(api)?.1).map_err(unwritten)?;
        Ok(path)
    }
}
/// A folder of its own that only the person can read, for a file on its way.
fn folder() -> Answer<tempfile::TempDir> {
    tempfile::Builder::new()
        .prefix("open-workspace-")
        .tempdir()
        .map_err(unwritten)
}

/// The files of a line in the list: the first one, and how many more there are.
pub fn pills(message: &Listed, key: &Key, cx: &App) -> Vec<AnyElement> {
    let files = message.attachments.as_deref().unwrap_or_default();
    let cards = message.cards.as_deref().unwrap_or_default();
    let cards: Vec<_> = cards.iter().filter(|card| card.access == "open").collect();
    let many = files.len() + cards.len();
    let paint = cx.paint();
    let pill = |icon: &str, name: String| {
        row()
            .id(SharedString::from(format!("file {name}")))
            .relative()
            .flex_none()
            .max_w(px(150.))
            .h(px(26.))
            .px(px(8.))
            .gap(px(4.))
            .rounded_full()
            .border_1()
            .border_color(paint.outline_variant)
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .text_size(px(12.))
            .hover(|pill| pill.bg(paint.surface_hover))
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(symbol(icon).size(px(16.)).flex_none())
            .child(div().min_w_0().truncate().child(name.clone()))
    };
    let first = match (files.first(), cards.first()) {
        (Some(file), _) => {
            let wanted = Wanted::of(key, file);
            Some(
                pill(wanted.icon(), file.name.clone())
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        look(wanted.clone(), window, cx);
                    })
                    .named(format!("row file {}", file.name)),
            )
        }
        (None, Some(card)) => {
            let link = card.link.clone();
            let name = card.name.clone().unwrap_or_default();
            Some(pill("draft", name).on_click(move |_, window, cx| {
                cx.stop_propagation();
                open_link(&link, window, cx);
            }))
        }
        _ => None,
    };
    let mut out: Vec<_> = first
        .map(IntoElement::into_any_element)
        .into_iter()
        .collect();
    if many > 1 {
        out.push(
            quiet(format!("+{}", many - 1), cx)
                .flex_none()
                .into_any_element(),
        );
    }
    out
}

/// The files under a message.
pub fn draw(files: &[&Attachment], key: &Key, cx: &App) -> Option<Div> {
    if files.is_empty() {
        return None;
    }
    let paint = cx.paint();
    let cards = files.iter().map(|file| {
        let wanted = Wanted::of(key, file);
        let (looked, saved) = (wanted.clone(), wanted.clone());
        let label = cx.text_with("mail.read.openMessage", &[("name", (&file.name).into())]);
        row()
            .id(SharedString::from(file.blob_id.clone()))
            .relative()
            .w(px(260.))
            .h(px(52.))
            .pl(px(12.))
            .pr(px(6.))
            .gap(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(paint.outline_variant)
            .cursor_pointer()
            .role(gpui::Role::Button)
            .aria_label(label)
            .hover(|card| card.bg(paint.surface_hover))
            .on_click(move |_, window, cx| look(looked.clone(), window, cx))
            .child(
                symbol(wanted.icon())
                    .size(px(24.))
                    .text_color(paint.primary)
                    .flex_none(),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(div().w_full().truncate().child(file.name.clone()))
                    .child(quiet(when::size(file.size), cx)),
            )
            .child(
                div()
                    .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(more(saved, cx)),
            )
            .named(format!("file {}", file.name))
    });
    Some(
        column()
            .pt(px(14.))
            .gap(px(8.))
            .child(quiet(cx.text("mail.web.attachments"), cx))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .children(cards.collect::<Vec<_>>()),
            ),
    )
}

/// What can be done with a file without looking at it.
fn more(file: Wanted, cx: &App) -> impl IntoElement {
    let name = format!("file-menu {}", file.name);
    let button = icon_button("file-menu", "more_vert", cx.text("mail.files.actionsFor"));
    div()
        .relative()
        .named(name)
        .child(button.dropdown_menu(move |menu, _, cx| {
            let entry = |name, icon, text, act: fn(&Wanted, &Window, &App)| {
                let file = file.clone();
                menu_item(name, icon, cx.text(text))
                    .on_click(move |_, window, cx| act(&file, window, cx))
            };
            menu.item(entry(
                "file-save",
                "download",
                "mail.files.save",
                Wanted::save,
            ))
            .item(entry(
                "file-drive",
                "drive_file_move",
                "mail.files.toDrive",
                Wanted::to_drive,
            ))
        }))
}

/// The workspace's files a message links to, each as the reader may see it now.
pub fn draw_cards(cards: &[Card], cx: &App) -> Option<Div> {
    if cards.is_empty() {
        return None;
    }
    let paint = cx.paint();
    let cards = cards.iter().map(|card| {
        let shut = card.access != "open";
        let (icon, name) = if shut {
            ("lock", cx.text("mail.card.restricted"))
        } else {
            ("draft", card.name.clone().unwrap_or_default().into())
        };
        let link = card.link.clone();
        row()
            .id(SharedString::from(card.file.clone()))
            .relative()
            .w(px(260.))
            .h(px(52.))
            .px(px(12.))
            .gap(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(paint.outline_variant)
            .cursor_pointer()
            .role(gpui::Role::Link)
            .aria_label(name.clone())
            .hover(|card| card.bg(paint.surface_hover))
            .on_click(move |_, window, cx| open_link(&link, window, cx))
            .child(symbol(icon).size(px(24.)).flex_none().text_color(if shut {
                paint.on_surface_variant
            } else {
                paint.primary
            }))
            .child(div().flex_1().min_w_0().truncate().child(name.clone()))
            .named(format!("card {name}"))
    });
    Some(
        column()
            .pt(px(14.))
            .gap(px(8.))
            .child(quiet(cx.text("mail.card.files"), cx))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .children(cards.collect::<Vec<_>>()),
            ),
    )
}

/// Shows a file over the window.
pub fn look(file: Wanted, window: &mut Window, cx: &mut App) {
    let title = file.name.clone();
    let look = cx.new(|cx| Look::new(file, cx));
    window.open_dialog(cx, move |dialog, window, _| {
        let height = f32::from(window.viewport_size().height) - 160.;
        dialog
            .w(px(860.))
            .title(div().pr(px(32.)).truncate().child(title.clone()))
            .child(div().h(px(height.clamp(240., 760.))).child(look.clone()))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, kind: &str) -> Wanted {
        Wanted {
            mailbox: String::new(),
            message: String::new(),
            attachment: String::new(),
            part: None,
            name: name.into(),
            kind: kind.into(),
        }
    }

    #[test]
    fn a_name_decides_what_may_open_outside() {
        assert!(
            !VIEWED.contains(
                &file("plan.pdf.command", "application/pdf")
                    .extension()
                    .as_str()
            )
        );
        assert!(
            VIEWED.contains(
                &file("Plan.PDF", "application/octet-stream")
                    .extension()
                    .as_str()
            )
        );
    }

    #[test]
    fn a_file_is_shown_by_its_kind() {
        assert!(file("forwarded.eml", "application/octet-stream").is_message());
        assert!(file("numbers.csv", "application/vnd.ms-excel").is_text());
        assert!(!file("page.html", "text/html").is_text());
        assert_eq!(file("photo.png", "image/png").icon(), "image");
    }
}
