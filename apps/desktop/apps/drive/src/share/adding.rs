//! The people who are being added: what they may do, and whether they are told.

use super::*;

impl Share {
    pub(super) fn draw_adding(&self, cx: &mut Context<Self>) -> AnyElement {
        let view = cx.entity();
        let to_people = self
            .people
            .read(cx)
            .chosen()
            .iter()
            .any(|one| one.kind == "person");
        let ticked = view.clone();
        column()
            .gap(px(12.))
            .child(
                row()
                    .gap(px(8.))
                    .child(quiet(cx.text("drive.share.roleForNew"), cx))
                    .child(select(
                        "new-role",
                        &self.role,
                        self.offers(&self.role, cx),
                        self.busy,
                        move |role, _, cx| {
                            view.update(cx, |this, cx| {
                                this.role = role;
                                cx.notify();
                            });
                        },
                    )),
            )
            .children(
                (to_people && Workspace::of(cx).has("notifications")).then(|| {
                    tick(
                        "notify",
                        cx.text("drive.share.notifyPeople"),
                        self.notify,
                        false,
                        move |on, _, cx| {
                            ticked.update(cx, |this, cx| {
                                this.notify = on;
                                cx.notify();
                            });
                        },
                    )
                }),
            )
            .child(
                row()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        Button::new("cancel")
                            .outline()
                            .label(cx.text("ui.cancel"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.people
                                    .update(cx, |people, cx| people.clear(window, cx));
                                this.view = View::People;
                                cx.notify();
                            }))
                            .named("cancel"),
                    )
                    .child(
                        Button::new("send")
                            .primary()
                            .label(cx.text("drive.share"))
                            .disabled(self.busy)
                            .on_click(cx.listener(|this, _, window, cx| this.send(window, cx)))
                            .named("send"),
                    ),
            )
            .into_any_element()
    }
}
