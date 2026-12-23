//! What the approvers are given: files beside the one that is asked about, and links.

use super::*;
use ows_ui::Off;

impl Approving {
    /// Files that go with the request: looked for by their names among the person's own.
    pub(super) fn draw_attached(&self, cx: &mut Context<Self>) -> Div {
        let asked = self.looked_for.read(cx).value().trim().to_lowercase();
        let drive = self.drive.read(cx);
        let found: Vec<File> = drive
            .files()
            .filter(|_| !asked.is_empty())
            .into_iter()
            .flat_map(|files| files.kept())
            .filter(|file| {
                !file.is_folder()
                    && file.id != self.file.id
                    && file.name.to_lowercase().contains(&asked)
                    && !self.attached.iter().any(|one| one.id == file.id)
            })
            .take(FOUND)
            .cloned()
            .collect();
        let paint = cx.paint();
        column()
            .gap(px(6.))
            .child(quiet(cx.text("drive.approvals.attachments"), cx))
            .children(self.attached.iter().map(|file| {
                let id = file.id.clone();
                let (icon, color) = file.icon();
                row()
                    .gap(px(8.))
                    .child(symbol(icon).size(px(18.)).text_color(color))
                    .child(div().flex_1().min_w_0().truncate().child(file.name.clone()))
                    .child(
                        icon_button(
                            SharedString::from(format!("detach {id}")),
                            "close",
                            cx.text("drive.labels.remove"),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.attached.retain(|file| file.id != id);
                            cx.notify();
                        }))
                        .named(format!("detach {}", file.name)),
                    )
            }))
            .child(
                div()
                    .relative()
                    .child(Input::new(&self.looked_for).small().off(self.busy, cx))
                    .named("attach"),
            )
            .children(found.into_iter().map(|file| {
                let (icon, color) = file.icon();
                let name = file.name.clone();
                row()
                    .id(SharedString::from(format!("attach {}", file.id)))
                    .relative()
                    .gap(px(8.))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|row| row.bg(paint.surface_container))
                    .child(symbol(icon).size(px(18.)).text_color(color))
                    .child(div().min_w_0().truncate().child(name.clone()))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.attached.push(file.clone());
                        this.looked_for
                            .update(cx, |field, cx| field.set_value("", window, cx));
                        cx.notify();
                    }))
                    .named(format!("attach {name}"))
            }))
    }
}
