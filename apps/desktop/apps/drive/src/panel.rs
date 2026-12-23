//! The panel in the corner that shows the files on their way.

use crate::transfers::{State, Transfer, Transfers, Way};
use gpui::{AnyElement, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    progress::Progress,
    scroll::ScrollableElement,
};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, icon_button, quiet, row, symbol},
    when,
};

impl Transfers {
    fn title(&self, cx: &Context<Self>) -> SharedString {
        let going = |way: Way| {
            self.list
                .iter()
                .filter(|transfer| transfer.job.way == way && !transfer.state.is_over())
                .count()
        };
        let (up, down) = (going(Way::Up), going(Way::Down));
        let done = self
            .list
            .iter()
            .filter(|transfer| transfer.state == State::Done)
            .count();
        match (up, down) {
            (0, 0) => cx.text_with("drive.transfers.done", &[("count", done.into())]),
            (up, 0) => cx.text_with("drive.transfers.up", &[("count", up.into())]),
            (0, down) => cx.text_with("drive.transfers.down", &[("count", down.into())]),
            (up, down) => cx.text_with("drive.transfers.both", &[("count", (up + down).into())]),
        }
    }

    fn line(&self, transfer: &Transfer, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let id = transfer.id;
        let paused = transfer.is_paused();
        let sizes = [
            ("sent", when::size(transfer.had() as i64).into()),
            ("total", when::size(transfer.total() as i64).into()),
        ];
        let state = match &transfer.state {
            State::Waiting => cx.text("drive.transfers.waiting"),
            State::Going if paused => cx.text("drive.transfers.paused"),
            State::Going => cx.text_with("drive.transfers.part", &sizes),
            State::Done => cx.text(match transfer.job.way {
                Way::Up => "drive.transfers.uploaded",
                Way::Down => "drive.transfers.downloaded",
            }),
            State::Stopped => cx.text("drive.transfers.stopped"),
            State::Failed(error) => cx.problem(error),
        };
        let button = |name: &'static str, icon, text: &str| {
            icon_button(
                SharedString::from(format!("{name} {id}")),
                icon,
                cx.text(text),
            )
            .small()
        };
        let name = &transfer.job.name;
        let mut actions: Vec<AnyElement> = vec![];
        match &transfer.state {
            State::Waiting | State::Going => {
                let (icon, text) = if paused {
                    ("play_arrow", "drive.transfers.resume")
                } else {
                    ("pause", "drive.transfers.pause")
                };
                actions.push(
                    button("pause", icon, text)
                        .on_click(cx.listener(move |this, _, _, cx| this.pause(id, !paused, cx)))
                        .named(format!("pause {name}"))
                        .into_any_element(),
                );
                actions.push(
                    button("stop", "close", "drive.transfers.stop")
                        .on_click(cx.listener(move |this, _, _, cx| this.stop(id, cx)))
                        .named(format!("stop {name}"))
                        .into_any_element(),
                );
            }
            State::Failed(_) | State::Stopped => actions.push(
                button("again", "refresh", "ui.retry")
                    .on_click(cx.listener(move |this, _, _, cx| this.again(id, cx)))
                    .named(format!("again {name}"))
                    .into_any_element(),
            ),
            State::Done => {
                if let (Way::Down, Some(path)) = (transfer.job.way, transfer.made.path.clone()) {
                    let shown = path.clone();
                    actions.push(
                        button("reveal", "folder", "drive.transfers.reveal")
                            .on_click(move |_, _, cx| cx.reveal_path(&shown))
                            .named(format!("reveal {name}"))
                            .into_any_element(),
                    );
                }
            }
        }
        let (icon, ink) = match &transfer.state {
            State::Done => ("check_circle", paint.success),
            State::Failed(_) => ("error", paint.error),
            _ if transfer.job.way == Way::Up => ("upload", paint.on_surface_variant),
            _ => ("download", paint.on_surface_variant),
        };
        column()
            .flex_none()
            .relative()
            .gap(px(4.))
            .px(px(12.))
            .py(px(8.))
            .child(
                row()
                    .gap(px(10.))
                    .child(symbol(icon).size(px(18.)).flex_none().text_color(ink))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().child(name.clone()))
                            .child(quiet(state, cx).text_size(px(12.))),
                    )
                    .children(actions),
            )
            .when(!transfer.state.is_over(), |line| {
                line.child(
                    Progress::new(SharedString::from(format!("part {id}")))
                        .value(transfer.part() * 100.)
                        .h(px(3.)),
                )
            })
            .named(format!("transfer {name}"))
            .into_any_element()
    }
}

impl Render for Transfers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        if !self.shown || self.list.is_empty() {
            return div();
        }
        let going = self.going();
        // The newest first: with a whole folder on its way that is what a person looks for.
        let lines: Vec<_> = self
            .list
            .iter()
            .rev()
            .take(200)
            .collect::<Vec<_>>()
            .into_iter()
            .map(|transfer| self.line(transfer, cx))
            .collect();
        let (fold, fold_text) = if self.folded {
            ("keyboard_arrow_up", "drive.expand")
        } else {
            ("keyboard_arrow_down", "drive.collapse")
        };
        div()
            .absolute()
            .right(px(20.))
            // Above the place where notes about what was done appear.
            .bottom(px(76.))
            .w(px(360.))
            .rounded(px(12.))
            .border_1()
            .border_color(paint.outline_variant)
            .bg(paint.surface)
            .shadow_lg()
            .occlude()
            .child(
                row()
                    .h(px(44.))
                    .pl(px(12.))
                    .pr(px(6.))
                    .gap(px(2.))
                    .child(
                        div()
                            .flex_1()
                            .truncate()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child(self.title(cx)),
                    )
                    .children((going > 1).then(|| {
                        Button::new("stop-all")
                            .ghost()
                            .small()
                            .label(cx.text("drive.transfers.stopAll"))
                            .on_click(cx.listener(|this, _, _, cx| this.stop_all(cx)))
                            .named("stop-all")
                    }))
                    .child(
                        icon_button("fold", fold, cx.text(fold_text))
                            .small()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.folded = !this.folded;
                                cx.notify();
                            }))
                            .named("fold"),
                    )
                    .children((going == 0).then(|| {
                        icon_button("close-transfers", "close", cx.text("drive.close"))
                            .small()
                            .on_click(cx.listener(|this, _, _, cx| this.close(cx)))
                            .named("close-transfers")
                    })),
            )
            .when(!self.folded, |panel| {
                panel.child(
                    div()
                        .h(px((lines.len() as f32 * 62.).min(260.)))
                        .child(column().size_full().overflow_y_scrollbar().children(lines)),
                )
            })
            .named("transfers")
    }
}
