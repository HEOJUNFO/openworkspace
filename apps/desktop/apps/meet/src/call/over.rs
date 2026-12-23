//! What of a call is there whichever app is open: somebody who rings, and the strip that leads back to the call the
//! person is in.

use super::{
    At, Desk, Room, Stand, joining,
    look::{Tone, dark, filled, round},
};
use gpui::{
    Anchor, AnyElement, AnyView, AnyWindowHandle, App, AppContext, Context, Div, Entity,
    FontWeight, Render, Role, SharedString, Subscription, Task, Window, anchored, deferred, div,
    point, prelude::*, px,
};
use gpui_component::{Disableable, button::Button};
use ows_api::{
    meet::{
        AttendeeAgentAvailability, AttendeeAgentAvailabilityInput, CallAnswerAgent,
        CallAnswerAgentInput,
    },
    rtc::{CallAnswer, CallAnswerInput, CallRinging, call_ringing::Invitation},
};
use ows_calls::local::{Control, Held};
use ows_ui::{
    Calls as _, Named, Paints, Words, open,
    parts::{column, row, symbol, toast_problem},
    people::person,
};
use std::time::{Duration, SystemTime};

/// How often the chime of an incoming call sounds.
const CHIME: Duration = Duration::from_millis(2500);

pub struct Over {
    desk: Entity<Desk>,
    window: AnyWindowHandle,
    rings: Vec<Invitation>,
    /// The call the chime sounds for, as long as it rings.
    chimes: Option<(String, Task<()>)>,
    agent: Option<String>,
    sends: bool,
    _subscriptions: Vec<Subscription>,
}

/// The view that shows incoming calls and the strip, for `ows_ui::workspace::over`.
pub fn ringing(window: &mut Window, cx: &mut App) -> AnyView {
    super::view::keys(cx);
    // The client may have gone to another workspace, or another person signed in. A call of the one before is over.
    super::leave_all(cx);
    cx.new(|cx| Over::new(window, cx)).into()
}

/// What the shell shows the system's notification of a call under: the link of the server's own notice of it
/// (`modules/notifications/server/sources.ts`).
fn tag(call: &str) -> String {
    format!("/{}", At::Call(call.to_owned()).route())
}

impl Over {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let desk = Desk::of(cx);
        let seen = cx.observe(&desk, |_, _, cx| cx.notify());
        let followed = cx.follow(&["rtc.invitation.", "rtc.call."], Self::read);
        let mut over = Self {
            desk,
            window: window.window_handle(),
            rings: vec![],
            chimes: None,
            agent: None,
            sends: false,
            _subscriptions: vec![seen, followed],
        };
        over.read(cx);
        over
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.call::<CallRinging>(joining::ringing(), |over, answer, cx| {
            let Ok(answer) = answer else { return };
            // The call the person is in, or is entering, does not ring them.
            let room = over.desk.read(cx).room.clone();
            let here = room.and_then(|room| room.read(cx).id().map(str::to_owned));
            let rings = answer.invitations.into_iter();
            over.rings = rings.filter(|it| Some(&it.call) != here.as_ref()).collect();
            let (window, over) = (over.window, cx.entity());
            cx.defer(move |cx| {
                let _ = window.update(cx, |_, window, cx| {
                    over.update(cx, |over, cx| over.ring(window, cx));
                });
            });
        });
    }

    /// Sounds, and tells whoever looks elsewhere.
    fn ring(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let now = self.rings.first().cloned();
        let known = self.chimes.as_ref().map(|(call, _)| call.clone());
        if known.as_deref() == now.as_ref().map(|it| it.call.as_str()) {
            return;
        }
        if let Some(call) = known {
            cx.dismiss_system_notification(&tag(&call)).detach();
        }
        self.chimes = None;
        self.agent = None;
        let Some(now) = now else {
            return;
        };
        if !window.is_window_active() {
            window.request_attention();
        }
        cx.call::<AttendeeAgentAvailability>(
            AttendeeAgentAvailabilityInput::default(),
            |over, answer, _| {
                let answer = answer.ok().filter(|answer| answer.available);
                over.agent = answer.map(|answer| answer.agent_name.unwrap_or_default());
            },
        );
        // A second call does not sound over the one the person is talking in.
        let talks = self.desk.read(cx).room.clone();
        let talks = talks.is_some_and(|room| room.read(cx).goes_on());
        let engine = super::library(cx).filter(|_| !talks);
        let ends = now.expires_at;
        let sounds = cx.spawn_in(window, async move |over, cx| {
            loop {
                if let Some(engine) = engine.clone() {
                    let _ = ows_ui::work::aside(move || engine.chime(None)).await;
                }
                cx.background_executor().timer(CHIME).await;
                // It ends by itself when its time is over, even where no event says so.
                let time = SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default();
                if time.as_millis() as i64 > ends + 500 {
                    let _ = over.update_in(cx, |over, _, cx| {
                        over.rings.retain(|it| it.expires_at != ends);
                        over.read(cx);
                        cx.notify();
                    });
                }
            }
        });
        self.chimes = Some((now.call, sounds));
    }

    fn name(ring: &Invitation, cx: &App) -> SharedString {
        let name = ring.invited_by_name.clone().filter(|name| !name.is_empty());
        name.map_or_else(|| cx.text("meet.captions.unknown"), Into::into)
    }

    fn gone(&mut self, call: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.rings.retain(|it| it.call != call);
        self.ring(window, cx);
        cx.notify();
    }

    fn accept(&mut self, call: String, window: &mut Window, cx: &mut Context<Self>) {
        self.gone(&call, window, cx);
        open(At::Call(call).route().with("answer", "1"), window, cx);
    }

    fn decline(&mut self, call: String, window: &mut Window, cx: &mut Context<Self>) {
        self.gone(&call, window, cx);
        let input = CallAnswerInput {
            call,
            accept: false,
            ..Default::default()
        };
        cx.call_in::<CallAnswer>(window, input, |over, answer, window, cx| {
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
                over.read(cx);
            }
        });
    }

    fn send_agent(&mut self, call: String, window: &mut Window, cx: &mut Context<Self>) {
        self.sends = true;
        let input = CallAnswerAgentInput {
            call: call.clone(),
            update: None,
        };
        cx.call_in::<CallAnswerAgent>(window, input, move |over, answer, window, cx| {
            over.sends = false;
            match answer {
                Ok(_) => over.gone(&call, window, cx),
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }

    fn card(&self, ring: &Invitation, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let name = Self::name(ring, cx);
        let busy = self
            .desk
            .read(cx)
            .room
            .clone()
            .is_some_and(|room| room.read(cx).goes_on());
        let answer = if busy {
            "meet.ring.leaveAndAccept"
        } else {
            "meet.ring.accept"
        };
        let picture = ring.invited_by_picture.clone();
        let (accepts, declines, sends) = (ring.call.clone(), ring.call.clone(), ring.call.clone());
        let answers = |id, icon: &str, text: SharedString, ground: gpui::Hsla, ink: gpui::Hsla| {
            filled(Button::new(id), ground, ink, cx)
                .h(px(40.))
                .flex_1()
                .rounded_full()
                .icon(symbol(icon))
                .label(text)
        };
        let agent = self.agent.as_ref().map(|agent| {
            let text = cx.text_with("meet.ring.sendAgent", &[("agent", agent.into())]);
            div().relative().child(
                answers(
                    "send-agent",
                    "smart_toy",
                    text,
                    paint.secondary_container,
                    paint.on_secondary_container,
                )
                .w_full()
                .loading(self.sends)
                .on_click(cx.listener(move |over, _, window, cx| {
                    over.send_agent(sends.clone(), window, cx);
                }))
                .named("send-agent"),
            )
        });
        let title = cx.text("meet.ring.incoming");
        column()
            .id("ring")
            .role(Role::AlertDialog)
            .aria_label(SharedString::from(format!("{name}, {title}")))
            .w(px(340.))
            .p(px(20.))
            .gap(px(16.))
            .rounded(px(24.))
            .shadow_xl()
            .occlude()
            .bg(paint.surface_container_high)
            .text_color(paint.on_surface)
            .child(
                row()
                    .gap(px(14.))
                    .child(person(&ring.invited_by, name.clone(), picture, 48., cx))
                    .child(
                        column()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(20.))
                                    .line_height(px(28.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(name),
                            )
                            .child(div().text_color(paint.on_surface_variant).child(title)),
                    ),
            )
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        div().relative().flex_1().flex().child(
                            answers(
                                "decline",
                                "call_end-fill",
                                cx.text("meet.ring.decline"),
                                paint.error,
                                paint.surface,
                            )
                            .on_click(cx.listener(move |over, _, window, cx| {
                                over.decline(declines.clone(), window, cx);
                            }))
                            .named("decline"),
                        ),
                    )
                    .child(
                        div().relative().flex_1().flex().child(
                            answers(
                                "accept",
                                "call",
                                cx.text(answer),
                                paint.success,
                                paint.surface,
                            )
                            .on_click(cx.listener(move |over, _, window, cx| {
                                over.accept(accepts.clone(), window, cx);
                            }))
                            .named("accept"),
                        ),
                    ),
            )
            .children(agent)
            .named("ring")
            .into_any_element()
    }

    fn strip(&self, room: &Entity<Room>, cx: &mut Context<Self>) -> Div {
        let paint = dark(cx);
        let now = room.read(cx);
        let title = now.title(cx);
        let waits = now.stand == Stand::Waiting;
        let place = now.at.route();
        let device = |control: Control, cx: &mut Context<Self>| {
            let now = room.read(cx);
            let on = now.own.held(control) == Held::On;
            let (id, icon, text) = match (control, on) {
                (Control::Camera, true) => {
                    ("strip-camera", "videocam-fill", "meet.control.cameraOff")
                }
                (Control::Camera, false) => {
                    ("strip-camera", "videocam_off-fill", "meet.control.cameraOn")
                }
                (_, true) => ("strip-microphone", "mic-fill", "meet.control.micOff"),
                (_, false) => ("strip-microphone", "mic_off-fill", "meet.control.micOn"),
            };
            let why = now.why_not(control).filter(|_| !on);
            let text = cx.text(why.unwrap_or(text));
            let tone = if on { Tone::Plain } else { Tone::Off };
            let room = room.clone();
            div().relative().child(
                round(id, icon, text, tone, (40., 40.), cx)
                    .disabled(why.is_some())
                    .loading(now.own.busy.contains(&control))
                    .on_click(move |_, _, cx| room.read(cx).toggle(control))
                    .named(id),
            )
        };
        let (microphone, camera) = (device(Control::Microphone, cx), device(Control::Camera, cx));
        let leaves = room.clone();
        row()
            .flex_none()
            .h(px(64.))
            .px(px(16.))
            .gap(px(12.))
            .bg(paint.surface_container)
            .text_color(paint.on_surface)
            .child(div().flex_none().size(px(8.)).rounded_full().bg(if waits {
                paint.warning
            } else {
                paint.success
            }))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .max_w(px(280.))
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    )
                    .children(waits.then(|| {
                        div()
                            .text_size(px(12.))
                            .text_color(paint.on_surface_variant)
                            .child(cx.text("meet.waiting.title"))
                    })),
            )
            .children((!waits).then_some(microphone))
            .children((!waits).then_some(camera))
            .child(
                div().relative().child(
                    round(
                        "strip-window",
                        "pip",
                        cx.text("meet.window.open"),
                        Tone::Plain,
                        (40., 40.),
                        cx,
                    )
                    .on_click(|_, _, cx| super::open_apart(cx))
                    .named("strip-window"),
                ),
            )
            .child(
                div().relative().child(
                    filled(
                        Button::new("back-to-call"),
                        paint.primary_container,
                        paint.on_primary_container,
                        cx,
                    )
                    .h(px(40.))
                    .rounded_full()
                    .label(cx.text("meet.strip.back"))
                    .on_click(move |_, window, cx| open(place.clone(), window, cx))
                    .named("back-to-call"),
                ),
            )
            .child(
                div().relative().child(
                    round(
                        "strip-leave",
                        "call_end-fill",
                        cx.text("meet.control.leave"),
                        Tone::Leave,
                        (56., 40.),
                        cx,
                    )
                    // Ending it for everyone is asked where the call is seen: here it is only left.
                    .on_click(move |_, _, cx| leaves.update(cx, |room, cx| room.leave(false, cx)))
                    .named("strip-leave"),
                ),
            )
            .named("strip")
    }
}

impl Render for Over {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let desk = self.desk.read(cx);
        let away = !desk.shown && desk.window.is_none();
        let room = desk
            .room
            .clone()
            .filter(|room| away && room.read(cx).goes_on());
        let strip = room.map(|room| self.strip(&room, cx));
        let card = self.rings.first().cloned().map(|ring| self.card(&ring, cx));
        // The card stands in the upper corner, and what the shell says shortly in the lower one.
        let corner = point(window.viewport_size().width - px(16.), px(56.));
        let card = card.map(|card| {
            let place = anchored().anchor(Anchor::TopRight).position(corner);
            deferred(place.child(card)).with_priority(1)
        });
        column().flex_none().children(card).children(strip)
    }
}
