//! How a request is drawn while it is written: the form on the left and its way on the right.

use super::{Of, Paper, Said};
use crate::preview;
use gpui::{
    AnyElement, App, Context, Div, FontWeight, IntoElement, Render, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::Input,
    scroll::ScrollableElement,
};
use ows_ui::{
    Loaded, Named, Paints, Words,
    parts::{
        chip, column, failed, field, heading, icon_button, main_head, quiet, row, waiting_rows,
    },
};

impl Paper {
    fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let title = match &self.of {
            Of::New(template) => template.title(cx),
            Of::Again(request) => request.title.clone(),
        };
        main_head(cx)
            .child(
                icon_button(
                    "leave-paper",
                    "arrow_back",
                    cx.text("approvals.action.cancel"),
                )
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Said::Left)))
                .named("leave-paper"),
            )
            .child(div().flex_1().min_w_0().child(heading(title)))
    }
    fn draw_kept(&self, cx: &mut Context<Self>) -> Option<Div> {
        let word = if self.restored {
            "approvals.chooser.restored"
        } else {
            "approvals.chooser.kept"
        };
        let kept = self.project.is_none() && matches!(self.of, Of::New(_));
        (self.dirty && kept).then(|| {
            row()
                .justify_between()
                .child(quiet(cx.text(word), cx))
                .child(
                    Button::new("discard")
                        .ghost()
                        .label(cx.text("approvals.chooser.discard"))
                        .on_click(cx.listener(|this, _, window, cx| this.discard(window, cx)))
                        .named("discard"),
                )
        })
    }
    fn draw_about(&self, cx: &App) -> Option<Div> {
        let Of::New(template) = &self.of else {
            return Some(quiet(cx.text("approvals.detail.resubmitHeading"), cx));
        };
        let category = template
            .published_category
            .as_ref()
            .unwrap_or(&template.category);
        let category = self.about.read(cx).category(category);
        let category = quiet(
            cx.text_with(
                "approvals.categoryLabel",
                &[("name", category.as_str().into())],
            ),
            cx,
        );
        let about = template.about(cx);
        Some(
            column()
                .gap(px(4.))
                .children((!about.is_empty()).then(|| div().child(about)))
                .child(category),
        )
    }
    fn draw_preview(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let version = self.preview.ready().map(|preview| {
            let words = cx.text_with(
                "approvals.versionBadge",
                &[("version", preview.template_version.into())],
            );
            chip(
                words,
                paint.surface_container_high,
                paint.on_surface_variant,
            )
        });
        let body: AnyElement = match &self.preview {
            Loaded::Waiting => waiting_rows(3).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.preview = Loaded::Waiting;
                    this.look_ahead(cx);
                    cx.notify();
                });
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(preview) => div()
                .when(!self.current, |old| old.opacity(0.6))
                .child(preview::draw(preview, cx))
                .into_any_element(),
        };
        column()
            .w(px(320.))
            .flex_none()
            .h_full()
            .border_l_1()
            .border_color(paint.outline_variant)
            .bg(paint.surface_container)
            .child(
                row()
                    .flex_none()
                    .justify_between()
                    .px(px(16.))
                    .h(px(44.))
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child(cx.text("approvals.preview.title")),
                    )
                    .children(version),
            )
            .child(
                div()
                    .id("way")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(16.))
                    .pb(px(16.))
                    .child(body),
            )
            .relative()
            .named("preview")
    }
}

impl Render for Paper {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let again = matches!(self.of, Of::Again(_));
        let whole = self
            .cover
            .as_ref()
            .is_none_or(|cover| cover.read(cx).is_whole(cx));
        // A form with gaps can be sent: that shows where they are. A way that cannot be found stops it here.
        let stopped = self.preview.ready().is_none_or(|preview| {
            preview.blocking_errors.iter().any(|message| {
                !preview
                    .field_errors
                    .iter()
                    .any(|error| error.message == *message)
            })
        });
        let title = div()
            .relative()
            .child(Input::new(&self.title).disabled(self.busy))
            .named("request-title");
        let copy = (!again).then(|| {
            let people = div()
                .relative()
                .child(self.copy_to.clone())
                .named("copy-to");
            field(cx.text("approvals.new.copyTo"), people, cx)
        });
        let note = again.then(|| {
            let note = div()
                .relative()
                .child(Input::new(&self.note))
                .named("resubmit-note");
            field(cx.text("approvals.detail.resubmitNote"), note, cx)
        });
        let send = if again {
            "approvals.action.resubmit"
        } else {
            "approvals.action.submit"
        };
        // A request of a project rests on what the project links.
        let materials = self.project.is_none().then(|| {
            let heading = cx.text("approvals.materials.heading");
            field(heading, self.materials.clone(), cx)
        });
        let form = column()
            .max_w(px(720.))
            .mx_auto()
            .gap(px(18.))
            .p(px(20.))
            .children(self.draw_kept(cx))
            .children(self.draw_about(cx))
            .child(field(cx.text("approvals.new.customTitle"), title, cx))
            .child(self.form.clone())
            .children(self.cover.clone())
            .children(self.project.clone())
            .children(materials)
            .children(copy)
            .children(note);
        column().size_full().child(self.draw_head(cx)).child(
            row()
                .flex_1()
                .min_h_0()
                .items_stretch()
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .child(
                            div()
                                .relative()
                                .flex_1()
                                .min_h_0()
                                .child(div().size_full().overflow_y_scrollbar().child(form))
                                .named("paper"),
                        )
                        .child(
                            row()
                                .flex_none()
                                .gap(px(8.))
                                .px(px(16.))
                                .py(px(10.))
                                .border_t_1()
                                .border_color(paint.outline_variant)
                                .child(
                                    Button::new("send")
                                        .primary()
                                        .label(cx.text(send))
                                        .loading(self.busy)
                                        .disabled(self.busy || !whole || !self.current || stopped)
                                        .on_click(
                                            cx.listener(|this, _, window, cx| {
                                                this.send(window, cx)
                                            }),
                                        )
                                        .named("send"),
                                )
                                .child(
                                    Button::new("cancel-paper")
                                        .outline()
                                        .label(cx.text("approvals.action.cancel"))
                                        .disabled(self.busy)
                                        .on_click(cx.listener(|_, _, _, cx| cx.emit(Said::Left)))
                                        .named("cancel-paper"),
                                ),
                        ),
                )
                .child(self.draw_preview(cx)),
        )
    }
}
