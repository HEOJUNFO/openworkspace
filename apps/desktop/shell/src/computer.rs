//! What the person decides about this computer: whether the client starts with it and goes on without a window, the
//! command line, and updates. The same choices are offered once, when the client is new here, with a way past them.

use crate::updates::{State, Updates};
use gpui::{
    AnyElement, ClipboardItem, Context, Div, Entity, EventEmitter, FontWeight, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    notification::Notification,
    switch::Switch,
};
use ows_client::Store;
use ows_computer::{command_line, start_up};
use ows_ui::{
    Named, Paints, Route, Words, Workspace,
    offer::leave,
    parts::{column, icon_button, quiet, row, symbol, toast},
    texts::Given,
    work,
    workspace::open_in_browser,
};
use std::io;

const KEEP: &str = "keepRunning";
const OFFERED: &str = "computerOffered";

/// Whether closing the window leaves the client running. That is how every application of macOS behaves.
pub fn keeps_running(store: &Store) -> bool {
    store.choice(KEEP).unwrap_or(cfg!(target_os = "macos"))
}

/// One decision: what it is, what it means, and its control, which the tour finds by `name`.
pub(crate) fn line(
    label: SharedString,
    lead: Option<SharedString>,
    control: impl IntoElement,
    name: impl Into<String>,
    cx: &gpui::App,
) -> Div {
    let paint = cx.paint();
    row()
        .justify_between()
        .gap(px(16.))
        .py(px(10.))
        .border_b_1()
        .border_color(paint.outline_variant)
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(label)
                .children(lead.map(|lead| {
                    div()
                        .text_size(px(12.))
                        .text_color(paint.on_surface_variant)
                        .child(lead)
                })),
        )
        .child(div().relative().flex_none().child(control).named(name))
}

fn keep_text(cx: &gpui::App) -> SharedString {
    cx.text(if cfg!(target_os = "macos") {
        "shell.computer.keep.lead.mac"
    } else {
        "shell.computer.keep.lead.other"
    })
}

/// This computer's part of the settings.
pub struct Computer {
    starts: bool,
    /// None until it was looked up.
    command: Option<command_line::State>,
    updates: Entity<Updates>,
    _subscription: Subscription,
}

impl Computer {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let updates = Updates::of(cx);
        let _subscription = cx.observe(&updates, |_, _, cx| cx.notify());
        let mut this = Self {
            starts: start_up::starts(),
            command: None,
            updates,
            _subscription,
        };
        this.look(cx);
        this
    }

    fn look(&mut self, cx: &mut Context<Self>) {
        let state = work::aside(command_line::state);
        cx.spawn(async move |this, cx| {
            let Ok(state) = state.await else { return };
            let _ = this.update(cx, |this, cx| {
                this.command = Some(state);
                cx.notify();
            });
        })
        .detach();
    }

    fn starts_with_it(&mut self, on: bool, window: &mut Window, cx: &mut Context<Self>) {
        match start_up::set(on) {
            Ok(()) => self.starts = on,
            Err(error) => refused(&error, window, cx),
        }
        cx.notify();
    }

    fn command_line(&mut self, on: bool, window: &Window, cx: &mut Context<Self>) {
        let done = work::aside(move || {
            if on {
                command_line::put()
            } else {
                command_line::remove().map(|()| command_line::state())
            }
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(done) = done.await else { return };
            let _ = this.update_in(cx, |this, window, cx| {
                match done {
                    Ok(state) => this.command = Some(state),
                    Err(error) => refused(&error, window, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn command_part(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        use command_line::State;
        let title = cx.text("shell.computer.command");
        let lead = match self.command.as_ref()? {
            State::Absent => return None,
            State::Ready => cx.text("shell.computer.command.lead"),
            State::Placed { .. } => cx.text("shell.computer.command.placed"),
            State::Other(path) => {
                let path = path.display().to_string();
                cx.text_with(
                    "shell.computer.command.other",
                    &[("path", path.as_str().into())],
                )
            }
        };
        let placed = matches!(self.command, Some(State::Placed { .. }));
        let control = Switch::new("command")
            .checked(placed)
            .disabled(matches!(self.command, Some(State::Other(_))))
            .accessibility_label(title.clone())
            .on_click(
                cx.listener(|this, on: &bool, window, cx| this.command_line(*on, window, cx)),
            );
        let missing = match &self.command {
            Some(State::Placed { line, .. }) => line.clone(),
            _ => None,
        };
        let paint = cx.paint();
        let missing = missing.map(|line| {
            let copied = line.clone();
            column()
                .gap(px(6.))
                .py(px(10.))
                .child(quiet(cx.text("shell.computer.command.path"), cx))
                .child(
                    row()
                        .justify_between()
                        .gap(px(8.))
                        .px(px(10.))
                        .py(px(6.))
                        .rounded(px(6.))
                        .bg(paint.surface_container)
                        .child(div().font_family(MONO).text_size(px(12.)).child(line))
                        .child(
                            icon_button("copy-line", "content_copy", cx.text("shell.copy"))
                                .xsmall()
                                .on_click(move |_, window, cx| copy(copied.clone(), window, cx)),
                        ),
                )
        });
        Some(
            column()
                .child(line(title, Some(lead), control, "switch command", cx))
                .children(missing)
                .into_any_element(),
        )
    }

    fn update_part(&self, cx: &mut Context<Self>) -> Div {
        let state = self.updates.read(cx).state.clone();
        let with = |id: &str, version: &str, cx: &Context<Self>| {
            cx.text_with(id, &[("version", version.into())])
        };
        let look = |updates: &Entity<Updates>| {
            let updates = updates.clone();
            Button::new("look")
                .outline()
                .label(cx.text("shell.update.look"))
                .on_click(move |_, _, cx| updates.update(cx, |updates, cx| updates.look(cx)))
                .named("update look")
        };
        let (lead, control) = match &state {
            State::Never => (cx.text("shell.update.never"), None),
            State::Current => (cx.text("shell.update.current"), Some(look(&self.updates))),
            State::Looking => (cx.text("shell.update.looking"), None),
            State::Fetching { version, part } => {
                let part = i64::try_from(*part).unwrap_or(100);
                let names = [("version", version.into()), ("part", Given::Count(part))];
                (cx.text_with("shell.update.fetching", &names), None)
            }
            State::Ready { version, .. } => (
                with("shell.update.ready", version, cx),
                Some(restart_button(&self.updates, cx)),
            ),
            State::ByHand { version } => (
                with("shell.update.byHand", version, cx),
                Some(
                    Button::new("page")
                        .outline()
                        .icon(symbol("open_in_new"))
                        .label(cx.text("shell.update.page"))
                        .on_click(|_, _, cx| open_in_browser(&Route::of(["desktop"]), cx)),
                ),
            ),
            State::Failed(why) => (cx.text(why), Some(look(&self.updates))),
        };
        line(
            with("shell.computer.version", ows_client::VERSION, cx),
            Some(lead),
            div().children(control),
            "update",
            cx,
        )
    }
}

/// What the text of a command is set in.
pub(crate) const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(windows) {
    "Consolas"
} else {
    "monospace"
};

fn copy(text: String, window: &mut Window, cx: &mut gpui::App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    toast(cx.text("shell.copied"), window, cx);
}

/// The system did not let it happen. Its own words say why, in the person's language as far as the system has it.
fn refused(error: &io::Error, window: &mut Window, cx: &mut gpui::App) {
    let text = cx.text_with(
        "shell.computer.refused",
        &[("reason", error.to_string().as_str().into())],
    );
    window.push_notification(Notification::error(text), cx);
}

pub(crate) fn restart_button(updates: &Entity<Updates>, cx: &gpui::App) -> Button {
    let updates = updates.clone();
    Button::new("restart")
        .primary()
        .label(cx.text("shell.update.restart"))
        .on_click(move |_, window, cx| {
            let updates = updates.clone();
            leave(window, cx, move |window, cx| {
                updates.update(cx, |updates, cx| updates.restart(window, cx));
            });
        })
        .named("update restart")
}

impl Render for Computer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let store = Workspace::of(cx).store.clone();
        let (start, keep) = (
            cx.text("shell.computer.start"),
            cx.text("shell.computer.keep"),
        );
        let starts = Switch::new("start")
            .checked(self.starts)
            .accessibility_label(start.clone())
            .on_click(cx.listener(|this, on: &bool, window, cx| {
                this.starts_with_it(*on, window, cx);
            }));
        let keeps = Switch::new("keep")
            .checked(keeps_running(&store))
            .accessibility_label(keep.clone())
            .on_click(cx.listener(move |_, on: &bool, _, cx| {
                store.choose(KEEP, on);
                cx.notify();
            }));
        column()
            .child(self.update_part(cx))
            .child(line(
                start,
                Some(cx.text("shell.computer.start.lead")),
                starts,
                "switch start",
                cx,
            ))
            .child(line(keep, Some(keep_text(cx)), keeps, "switch keep", cx))
            .children(self.command_part(cx))
    }
}

/// The person is done with what is offered on a new computer.
pub struct Offered;

/// What is offered once on a new computer. Nothing changes before the person says so.
pub struct Setup {
    store: Store,
    starts: bool,
    command: Option<bool>,
}
impl EventEmitter<Offered> for Setup {}

impl Setup {
    /// None where the person has seen it already.
    pub fn due(store: &Store, cx: &mut gpui::App) -> Option<Entity<Self>> {
        if store.choice(OFFERED).unwrap_or(false) {
            return None;
        }
        let store = store.clone();
        Some(cx.new(|cx| {
            let state = work::aside(command_line::state);
            cx.spawn(async move |this: gpui::WeakEntity<Self>, cx| {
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
            }
        }))
    }

    fn end(&mut self, take: bool, window: &mut Window, cx: &mut Context<Self>) {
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
        cx.emit(Offered);
    }
}

impl Render for Setup {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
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
        row()
            .size_full()
            .justify_center()
            .bg(paint.page)
            .text_color(paint.on_surface)
            .text_size(px(14.))
            .line_height(px(20.))
            .child(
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
                    .child(
                        column()
                            .child(line(
                                start,
                                Some(cx.text("shell.computer.start.lead")),
                                starts,
                                "setup start",
                                cx,
                            ))
                            .children(command),
                    )
                    .child(
                        row()
                            .gap(px(12.))
                            .pt(px(8.))
                            .child(
                                div().flex_1().relative().child(
                                    Button::new("skip")
                                        .outline()
                                        .large()
                                        .w_full()
                                        .label(cx.text("shell.setup.skip"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.end(false, window, cx);
                                        }))
                                        .named("setup skip"),
                                ),
                            )
                            .child(
                                div().flex_1().relative().child(
                                    Button::new("done")
                                        .primary()
                                        .large()
                                        .w_full()
                                        .label(cx.text("shell.setup.done"))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.end(true, window, cx);
                                        }))
                                        .named("setup done"),
                                ),
                            ),
                    ),
            )
    }
}
