//! The controls of a call. Where there is no room for all of them, the lesser ones are in a menu.

use super::{
    CallView, Room, bring_back, devices,
    look::{Tone, dark, round},
    open_apart, share,
    view::Panel,
};
use gpui::{Anchor, App, Context, Div, FontWeight, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, WindowExt,
    button::{Button, ButtonCustomVariant, ButtonVariants},
    menu::{DropdownMenu, PopupMenu},
};
use ows_calls::{
    engine::DeviceKind,
    local::{Control, Held},
};
use ows_ui::{
    Named, Words,
    parts::{Ask, column, menu_item, row},
};

/// The emojis a call knows (`platform/core/src/call.ts`, `REACTION_EMOJIS`).
const EMOJIS: [&str; 9] = [
    "\u{1f496}",
    "\u{1f44d}",
    "\u{1f389}",
    "\u{1f44f}",
    "\u{1f602}",
    "\u{1f62e}",
    "\u{1f622}",
    "\u{1f914}",
    "\u{1f44e}",
];
/// From this width on every control is on the bar itself.
const WIDE: f32 = 880.;
const MIDDLE: f32 = 560.;

impl CallView {
    /// Turns a device on or off, or says why it cannot be.
    pub(super) fn toggle(&mut self, control: Control, cx: &mut Context<Self>) {
        let room = self.room.read(cx);
        let on = room.own.held(control) == Held::On;
        match room.why_not(control).filter(|_| !on) {
            Some(why) => self.refuse(why, cx),
            None => room.toggle(control),
        }
    }

    /// Says over the stage why something cannot be turned on. A message at the foot of the window would cover the
    /// button one leaves with.
    fn refuse(&self, why: &str, cx: &mut Context<Self>) {
        let why = cx.text(why);
        self.room.update(cx, |room, cx| {
            room.problem = Some(why);
            cx.notify();
        });
    }

    fn device(&self, control: Control, cx: &mut Context<Self>) -> Div {
        let room = self.room.read(cx);
        let own = &room.own;
        let on = own.held(control) == Held::On;
        let camera = control == Control::Camera;
        let (id, icon, text) = match (camera, on) {
            (true, true) => ("camera", "videocam-fill", "meet.control.cameraOff"),
            (true, false) => ("camera", "videocam_off-fill", "meet.control.cameraOn"),
            (false, true) => ("microphone", "mic-fill", "meet.control.micOff"),
            (false, false) => ("microphone", "mic_off-fill", "meet.control.micOn"),
        };
        let why = room.why_not(control).filter(|_| !on);
        let label = cx.text(why.unwrap_or(text));
        let tone = if on { Tone::Plain } else { Tone::Off };
        let busy = own.busy.contains(&control);
        let paint = dark(cx);
        let choose = if camera {
            "choose-camera"
        } else {
            "choose-sound"
        };
        let title = cx.text(if camera {
            "meet.control.videoSettings"
        } else {
            "meet.control.audioSettings"
        });
        let menu = self.room.clone();
        let list = move |of: PopupMenu, _: &mut Window, cx: &mut Context<PopupMenu>| {
            let chosen = menu.read(cx).own.chosen.clone();
            let entry = |kind, now: Option<String>, of: PopupMenu, cx: &mut App| {
                let room = menu.clone();
                let then = move |device, cx: &mut App| match kind {
                    DeviceKind::Microphone => room.read(cx).choose(Control::Microphone, device),
                    DeviceKind::Camera => room.read(cx).choose(Control::Camera, device),
                    DeviceKind::Speaker => room.read(cx).play_on(device),
                };
                devices::list(of, kind, now.as_deref(), then, cx)
            };
            if camera {
                return entry(DeviceKind::Camera, chosen.camera, of, cx);
            }
            let of = entry(DeviceKind::Microphone, chosen.microphone, of, cx).separator();
            entry(DeviceKind::Speaker, chosen.speaker, of, cx)
        };
        row()
            .rounded(px(24.))
            .bg(paint.surface_container)
            .child(
                div()
                    .relative()
                    .child(
                        round(
                            choose,
                            "keyboard_arrow_up",
                            title,
                            Tone::Bare,
                            (36., 48.),
                            cx,
                        )
                        .dropdown_menu_with_anchor(Anchor::BottomLeft, list),
                    )
                    .named(choose),
            )
            .child(
                div().relative().child(
                    round(id, icon, label, tone, (52., 48.), cx)
                        .loading(busy)
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.toggle(control, cx);
                        }))
                        .named(if on {
                            format!("{id} on")
                        } else {
                            format!("{id} off")
                        }),
                ),
            )
    }

    pub(super) fn share(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let room = self.room.read(cx);
        if room.own.screen != Held::Off {
            return room.stop_sharing();
        }
        match room.why_not(Control::Screen) {
            Some(why) => self.refuse(why, cx),
            None => share::ask(&self.room, window, cx),
        }
    }

    pub(super) fn hang_up(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let room = self.room.clone();
        if !room.read(cx).may_end() {
            return room.update(cx, |room, cx| room.leave(false, cx));
        }
        // Whoever may end it says which of the two they mean. Leaving is the lesser of them, so Enter does that.
        let end = room.clone();
        Ask::new(cx.text("meet.hangup.title"), cx.text("meet.hangup.leave"))
            .width(440.)
            .open(
                move |_, cx| {
                    let end = end.clone();
                    column()
                        .items_start()
                        .gap(px(16.))
                        .child(cx.text("meet.hangup.lead"))
                        .child(
                            div().relative().child(
                                Button::new("end-for-all")
                                    .outline()
                                    .label(cx.text("meet.hangup.end"))
                                    .on_click(move |_, window, cx| {
                                        window.close_dialog(cx);
                                        end.update(cx, |room, cx| room.leave(true, cx));
                                    })
                                    .named("end-for-all"),
                            ),
                        )
                        .into_any_element()
                },
                move |_, cx| {
                    room.update(cx, |room, cx| room.leave(false, cx));
                    true
                },
                window,
                cx,
            );
    }

    /// The emojis, over the bar.
    pub(super) fn emojis(&self, cx: &mut Context<Self>) -> Div {
        let paint = dark(cx);
        row()
            .h(px(44.))
            .px(px(6.))
            .gap(px(2.))
            .rounded(px(36.))
            .bg(paint.surface_container)
            .children(EMOJIS.into_iter().map(|emoji| {
                div().relative().child(
                    Button::new(SharedString::from(format!("react {emoji}")))
                        .custom(
                            ButtonCustomVariant::new(cx)
                                .hover(paint.surface_container_high)
                                .active(paint.surface_container_high),
                        )
                        .size(px(36.))
                        .rounded_full()
                        .label(emoji)
                        .text_size(px(20.))
                        .on_click(cx.listener(move |view, _, _, cx| {
                            view.room.update(cx, |room, cx| room.react(emoji, cx));
                        }))
                        .named(format!("react {emoji}")),
                )
            }))
            .named("emojis")
    }

    fn toggle_layout(&mut self, cx: &mut Context<Self>) {
        self.stage.update(cx, |stage, cx| {
            stage.speaker = !stage.speaker;
            cx.notify();
        });
        cx.notify();
    }

    /// The controls that have no place on a narrow bar.
    fn more(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let (view, room) = (cx.entity(), self.room.clone());
        let (speaker, apart) = (self.stage.read(cx).speaker, self.apart);
        let menu = move |menu: PopupMenu, _: &mut Window, cx: &mut Context<PopupMenu>| {
            let now = room.read(cx);
            let mut items = vec![];
            if width < WIDE {
                if now.reactions_on {
                    items.push(("emojis-shown", "add_reaction", "meet.control.react"));
                }
                if now.captions_why.is_none() {
                    items.push(if now.captions_on {
                        ("captions", "closed_caption-fill", "meet.captions.turnOff")
                    } else {
                        ("captions", "closed_caption", "meet.captions.turnOn")
                    });
                }
            }
            if width < MIDDLE {
                let raised = now.yourself().is_some_and(|own| own.hand.is_some());
                items.push(if raised {
                    ("hand", "back_hand-fill", "meet.control.lowerHand")
                } else {
                    ("hand", "back_hand", "meet.control.raiseHand")
                });
                items.push(("info", "info", "meet.info.title"));
                items.push(("people", "group", "meet.people.title"));
                items.push(("chat", "chat", "meet.chat.title"));
                if now.hosts() && now.is_meeting() {
                    items.push(("host", "security", "meet.host.title"));
                }
            }
            items.push(if speaker {
                ("layout", "grid_view", "meet.layout.grid")
            } else {
                ("layout", "view_sidebar", "meet.layout.speaker")
            });
            items.push(if apart {
                ("window", "pip_exit", "meet.window.back")
            } else {
                ("window", "pip", "meet.window.open")
            });
            if now.may("call.end") {
                items.push(("end", "call_end-fill", "meet.hangup.end"));
            }
            items.into_iter().fold(menu, |menu, (id, icon, text)| {
                let view = view.clone();
                let act = move |_: &_, window: &mut Window, cx: &mut App| {
                    view.update(cx, |view, cx| view.command(id, window, cx));
                };
                menu.item(menu_item(format!("more {id}"), icon, cx.text(text)).on_click(act))
            })
        };
        div()
            .relative()
            .child(
                round(
                    "more",
                    "more_vert",
                    cx.text("meet.control.more"),
                    Tone::Plain,
                    (36., 48.),
                    cx,
                )
                .dropdown_menu_with_anchor(Anchor::BottomRight, menu),
            )
            .named("more")
    }

    fn command(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let room = self.room.clone();
        match id {
            "emojis-shown" => self.reacts = !self.reacts,
            "captions" => room.update(cx, Room::toggle_captions),
            "hand" => room.update(cx, Room::hand),
            "info" => self.show(Panel::Info, window, cx),
            "people" => self.show(Panel::People, window, cx),
            "chat" => self.show(Panel::Chat, window, cx),
            "host" => self.show(Panel::Host, window, cx),
            "layout" => self.toggle_layout(cx),
            "window" if self.apart => bring_back(cx),
            "window" => open_apart(cx),
            "end" => room.update(cx, |room, cx| room.leave(true, cx)),
            _ => {}
        }
        cx.notify();
    }

    fn command_button(
        &self,
        id: &'static str,
        icon: &str,
        text: SharedString,
        tone: Tone,
        cx: &mut Context<Self>,
    ) -> Button {
        let size = if tone == Tone::Bare { 48. } else { 52. };
        round(id, icon, text, tone, (size, 48.), cx)
            .on_click(cx.listener(move |view, _, window, cx| view.command(id, window, cx)))
    }

    /// The buttons for the panels, at the right of the bar.
    fn panels(&self, cx: &mut Context<Self>) -> Div {
        let room = self.room.read(cx);
        let paint = dark(cx);
        let (people, waiting) = (room.people().count(), room.waiting().count());
        let people = super::tiles::count(people, room.complete);
        let host = room.hosts() && room.is_meeting();
        let unread = self.unread(cx);
        let button = |id, icon, text: &str, panel, mark: Option<String>, cx: &mut Context<Self>| {
            let tone = if self.panel == Some(panel) {
                Tone::Plain
            } else {
                Tone::Bare
            };
            div()
                .relative()
                .child(
                    self.command_button(id, icon, cx.text(text), tone, cx)
                        .named(id),
                )
                .children(mark.map(|mark| {
                    row()
                        .absolute()
                        .top(px(2.))
                        .right(px(0.))
                        .h(px(18.))
                        .min_w(px(18.))
                        .px(px(5.))
                        .justify_center()
                        .rounded_full()
                        .bg(paint.primary)
                        .text_color(paint.on_primary)
                        .text_size(px(11.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(mark)
                }))
        };
        let count = if waiting > 0 {
            format!("+{waiting}")
        } else {
            people
        };
        let unread = (unread > 0).then(|| unread.min(99).to_string());
        let mut buttons = row()
            .child(button(
                "info",
                "info",
                "meet.info.title",
                Panel::Info,
                None,
                cx,
            ))
            .child(button(
                "people",
                "group",
                "meet.people.title",
                Panel::People,
                Some(count),
                cx,
            ))
            .child(button(
                "chat",
                "chat",
                "meet.chat.title",
                Panel::Chat,
                unread,
                cx,
            ));
        if host {
            buttons = buttons.child(button(
                "host",
                "security",
                "meet.host.title",
                Panel::Host,
                None,
                cx,
            ));
        }
        buttons
    }

    pub(super) fn bar(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let room = self.room.read(cx);
        let shares = room.own.screen != Held::Off;
        let raised = room.yourself().is_some_and(|own| own.hand.is_some());
        let captions = room.captions_on;
        let captions_why = room.captions_why.clone();
        let (captions_busy, reactions) = (room.captions_busy, room.reactions_on);
        let screen = room.why_not(Control::Screen).filter(|_| !shares);
        let title = room.title(cx);
        let on = |on| if on { Tone::On } else { Tone::Plain };
        let share = cx.text(match screen {
            Some(why) => why,
            None if shares => "meet.control.stopScreen",
            None => "meet.control.shareScreen",
        });
        let icon = |on, name: &'static str, filled: &'static str| if on { filled } else { name };

        let mut middle = row()
            .flex_none()
            .gap(px(8.))
            .child(self.device(Control::Microphone, cx))
            .child(self.device(Control::Camera, cx))
            .child(
                div().relative().child(
                    round(
                        "share",
                        icon(shares, "present_to_all", "present_to_all-fill"),
                        share,
                        on(shares),
                        (52., 48.),
                        cx,
                    )
                    .on_click(cx.listener(|view, _, window, cx| view.share(window, cx)))
                    .named("share"),
                ),
            );
        if width >= WIDE {
            let react = cx.text(if reactions {
                "meet.control.react"
            } else {
                "meet.control.reactOff"
            });
            let caption = captions_why.clone().unwrap_or_else(|| {
                cx.text(if captions {
                    "meet.captions.turnOff"
                } else {
                    "meet.captions.turnOn"
                })
            });
            middle = middle
                .child(
                    div().relative().child(
                        self.command_button(
                            "emojis-shown",
                            "add_reaction",
                            react,
                            on(self.reacts),
                            cx,
                        )
                        .disabled(!reactions)
                        .named("emojis-shown"),
                    ),
                )
                .child(
                    div().relative().child(
                        self.command_button(
                            "captions",
                            icon(captions, "closed_caption", "closed_caption-fill"),
                            caption,
                            on(captions),
                            cx,
                        )
                        .loading(captions_busy)
                        .disabled(captions_why.is_some())
                        .named(if captions {
                            "captions on"
                        } else {
                            "captions off"
                        }),
                    ),
                );
        }
        if width >= MIDDLE {
            let text = cx.text(if raised {
                "meet.control.lowerHand"
            } else {
                "meet.control.raiseHand"
            });
            let hand = icon(raised, "back_hand", "back_hand-fill");
            middle = middle.child(
                div().relative().child(
                    self.command_button("hand", hand, text, on(raised), cx)
                        .named(if raised { "hand up" } else { "hand down" }),
                ),
            );
        }
        middle = middle.child(self.more(width, cx)).child(
            div().relative().child(
                round(
                    "leave",
                    "call_end-fill",
                    cx.text("meet.control.leave"),
                    Tone::Leave,
                    (72., 48.),
                    cx,
                )
                .on_click(cx.listener(|view, _, window, cx| view.hang_up(window, cx)))
                .named("leave"),
            ),
        );
        let side = || row().flex_1().min_w_0();
        let bar = row().flex_none().h(px(80.)).px(px(16.)).gap(px(12.));
        if width < MIDDLE {
            return bar.justify_center().px(px(8.)).child(middle.gap(px(6.)));
        }
        let name = (width >= WIDE + 160.).then(|| {
            div()
                .truncate()
                .text_size(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .child(title)
        });
        bar.child(side().children(name))
            .child(middle)
            .child(side().justify_end().child(self.panels(cx)))
    }
}
