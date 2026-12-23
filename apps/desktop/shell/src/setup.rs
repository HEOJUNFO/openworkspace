//! What is offered once on a new computer: the client's own choices, and what the apps have to set up. Nothing changes
//! before the person says so, and all of it can be passed.

use crate::computer::{line, refused};
use gpui::{
    AnyElement, AnyView, App, Context, Div, Entity, EventEmitter, FontWeight, Render, WeakEntity,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    switch::Switch,
};
use ows_client::Store;
use ows_computer::{command_line, start_up};
use ows_ui::{
    Named, Paints, Route, Words,
    parts::{column, icon_button, quiet, row, symbol},
    setup::{Place, SetupPart, Stands},
    work,
};

const OFFERED: &str = "computerOffered";

/// The person is done with it, and may go on in an app.
pub struct Offered(pub Option<Route>);

pub struct Setup {
    store: Store,
    starts: bool,
    command: Option<bool>,
    /// What an app has the person set up on the page itself.
    within: Option<(SetupPart, AnyView)>,
}
impl EventEmitter<Offered> for Setup {}

impl Setup {
    /// None where the person has seen it already.
    pub fn due(store: &Store, cx: &mut App) -> Option<Entity<Self>> {
        if store.choice(OFFERED).unwrap_or(false) {
            return None;
        }
        let store = store.clone();
        Some(cx.new(|cx| {
            let state = work::aside(command_line::state);
            cx.spawn(async move |this: WeakEntity<Self>, cx| {
                if let Ok(command_line::State::Ready) = state.await {
                    let _ = this.update(cx, |this, cx| {
                        this.command = Some(false);
                        cx.notify();
                    });
                }
            })
            .detach();
            Self {
                store,
                starts: true,
                command: None,
                within: None,
            }
        }))
    }

    fn end(
        &mut self,
        take: bool,
        then: Option<Route>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if take {
            if self.starts
                && let Err(error) = start_up::set(true)
            {
                refused(&error, window, cx);
            }
            if self.command == Some(true) {
                drop(work::aside(command_line::put));
            }
        }
        self.store.choose(OFFERED, &true);
        cx.emit(Offered(then));
    }

    fn set_up(&mut self, part: &SetupPart, window: &mut Window, cx: &mut Context<Self>) {
        match &part.place {
            Place::Here(view) => self.within = Some((part.clone(), view(window, cx))),
            Place::App(route) => self.end(true, Some(route()), window, cx),
        }
        cx.notify();
    }

    /// The client's own choices about this computer.
    fn draw_computer(&self, cx: &mut Context<Self>) -> Div {
        let start = cx.text("shell.computer.start");
        let starts = Switch::new("start")
            .checked(self.starts)
            .accessibility_label(start.clone())
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.starts = *on;
                cx.notify();
            }));
        let command = self.command.map(|on| {
            let label = cx.text("shell.computer.command");
            let switch = Switch::new("command")
                .checked(on)
                .accessibility_label(label.clone())
                .on_click(cx.listener(|this, on: &bool, _, cx| {
                    this.command = Some(*on);
                    cx.notify();
                }));
            let lead = cx.text("shell.computer.command.lead");
            line(label, Some(lead), switch, "setup command", cx)
        });
        let lead = cx.text("shell.computer.start.lead");
        column()
            .child(line(start, Some(lead), starts, "setup start", cx))
            .children(command)
    }

    fn draw_part(&self, part: SetupPart, stands: Stands, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let control: AnyElement = if stands == Stands::Done {
            row()
                .gap(px(6.))
                .text_color(paint.on_surface_variant)
                .child(symbol("check").size(px(18.)))
                .child(cx.text("shell.setup.isDone"))
                .into_any_element()
        } else {
            let part = part.clone();
            Button::new(part.id)
                .label(cx.text("shell.setup.start"))
                .accessibility_label(cx.text_with(
                    "shell.setup.startOf",
                    &[("name", cx.text(part.name).as_str().into())],
                ))
                .on_click(cx.listener(move |this, _, window, cx| this.set_up(&part, window, cx)))
                .into_any_element()
        };
        let (name, lead) = (cx.text(part.name), cx.text(part.lead));
        row()
            .gap(px(12.))
            .child(symbol(part.icon).size(px(20.)).flex_none())
            .child(
                line(name, Some(lead), control, format!("setup {}", part.id), cx)
                    .flex_1()
                    .min_w_0(),
            )
    }

    fn draw_foot(&self, cx: &mut Context<Self>) -> Div {
        let half = || div().flex_1().relative();
        let button = |id: &'static str| Button::new(id).large().w_full();
        row()
            .gap(px(12.))
            .pt(px(8.))
            .child(
                half().child(
                    button("skip")
                        .label(cx.text("shell.setup.skip"))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.end(false, None, window, cx)),
                        )
                        .named("setup skip"),
                ),
            )
            .child(
                half().child(
                    button("done")
                        .primary()
                        .label(cx.text("shell.setup.done"))
                        .on_click(
                            cx.listener(|this, _, window, cx| this.end(true, None, window, cx)),
                        )
                        .named("setup done"),
                ),
            )
    }

    /// What an app sets up here, with the way back to the rest.
    fn draw_within(&self, part: &SetupPart, view: &AnyView, cx: &mut Context<Self>) -> Div {
        let back = cx.listener(|this, _, _, cx| {
            this.within = None;
            cx.notify();
        });
        column()
            .size_full()
            .min_h_0()
            .items_center()
            .child(
                row()
                    .relative()
                    .w(px(760.))
                    .max_w_full()
                    .p(px(16.))
                    .gap(px(8.))
                    .child(
                        icon_button("setup-back", "arrow_back", cx.text("shell.back"))
                            .on_click(back)
                            .named("setup back"),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(cx.text("shell.setup")),
                    ),
            )
            .child(
                div()
                    .id(part.id)
                    .flex_1()
                    .min_h_0()
                    .w(px(760.))
                    .max_w_full()
                    .overflow_y_scroll()
                    .child(view.clone()),
            )
    }
}

impl Render for Setup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let page = row()
            .size_full()
            .justify_center()
            .bg(paint.page)
            .text_color(paint.on_surface)
            .text_size(px(14.))
            .line_height(px(20.));
        if let Some((part, view)) = &self.within {
            return page.child(self.draw_within(part, view, cx));
        }
        let parts = SetupPart::all(cx);
        let parts: Vec<_> = parts
            .into_iter()
            .map(|(part, stands)| self.draw_part(part, stands, cx))
            .collect();
        page.child(
            column()
                .w(px(560.))
                .p(px(32.))
                .gap(px(16.))
                .rounded(px(16.))
                .border_1()
                .border_color(paint.outline_variant)
                .bg(paint.surface)
                .child(
                    div()
                        .text_size(px(24.))
                        .line_height(px(32.))
                        .font_weight(FontWeight::BOLD)
                        .child(cx.text("shell.setup")),
                )
                .child(quiet(cx.text("shell.setup.lead"), cx))
                .child(self.draw_computer(cx))
                .when(!parts.is_empty(), |page| {
                    page.child(column().children(parts))
                })
                .child(self.draw_foot(cx)),
        )
    }
}
