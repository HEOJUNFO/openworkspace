//! The lobby of a meeting: how the person looks and sounds before anyone sees or hears them. Every device is off until
//! the person turns it on (docs/ui/meet.md, "The green room").

use super::{
    Desk, Room, Stand, devices,
    joining::Way,
    look::{self, Tone, dark, round},
    picture::{Manner, Picture},
};
use gpui::{
    App, AppContext, Context, Div, Entity, FontWeight, Render, SharedString, Task, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
};
use ows_calls::{
    engine::{Camera, DeviceKind, Failure, Microphone, Track, Watch},
    local::{Choice, Control},
};
use ows_ui::{
    Loaded, Named, Paints, Words, Workspace,
    parts::{avatar, column, failed, row, symbol, toast, waiting},
    people::person,
};
use std::{sync::Arc, time::Duration};

const NARROW: f32 = 900.;
/// The level is drawn this often while the microphone is on.
const LEVELS: Duration = Duration::from_millis(80);

/// A device that is tried here.
#[derive(Default)]
struct Trial {
    on: bool,
    track: Option<Arc<dyn Track>>,
    problem: Option<Failure>,
    /// Raised by each start: one that was overtaken gives its device back.
    turn: usize,
}

pub struct Lobby {
    room: Entity<Room>,
    choice: Choice,
    microphone: Trial,
    camera: Trial,
    picture: Option<Entity<Picture>>,
    level: Option<(Watch, Task<()>)>,
    chimes: bool,
    was: Stand,
    pub width: f32,
}

impl Lobby {
    pub fn new(room: Entity<Room>, cx: &mut Context<Self>) -> Self {
        cx.observe(&room, |lobby, room, cx| {
            let now = room.read(cx).stand;
            // Joining gave the devices to the call. It did not come about, so they are tried here again.
            if lobby.was == Stand::Joining && now == Stand::Lobby {
                lobby.start(Control::Microphone, cx);
                lobby.start(Control::Camera, cx);
            }
            lobby.was = now;
            cx.notify();
        })
        .detach();
        let desk = Desk::of(cx);
        desk.update(cx, Desk::look);
        cx.observe(&desk, |_, _, cx| cx.notify()).detach();
        Self {
            was: room.read(cx).stand,
            room,
            choice: Choice::default(),
            microphone: Trial::default(),
            camera: Trial::default(),
            picture: None,
            level: None,
            chimes: false,
            width: 1200.,
        }
    }

    fn trial(&mut self, control: Control) -> &mut Trial {
        match control {
            Control::Camera => &mut self.camera,
            _ => &mut self.microphone,
        }
    }

    pub fn toggle(&mut self, control: Control, cx: &mut Context<Self>) {
        let trial = self.trial(control);
        trial.on = !trial.on;
        trial.problem = None;
        if trial.on {
            self.start(control, cx);
        } else {
            self.stop(control);
        }
        cx.notify();
    }

    fn start(&mut self, control: Control, cx: &mut Context<Self>) {
        self.stop(control);
        let Some(engine) = super::library(cx) else {
            let trial = self.trial(control);
            if trial.on {
                trial.on = false;
                trial.problem = Some(Failure::Unsupported);
            }
            return;
        };
        let choice = self.choice.clone();
        let trial = self.trial(control);
        if !trial.on {
            return;
        }
        let turn = trial.turn;
        let opened = if control == Control::Camera {
            engine.camera(Camera {
                device: choice.camera,
            })
        } else {
            engine.microphone(Microphone {
                device: choice.microphone,
                quiet: true,
            })
        };
        cx.spawn(async move |lobby, cx| {
            let opened = opened.await;
            let _ = lobby.update(cx, |lobby, cx| {
                let trial = lobby.trial(control);
                if trial.turn != turn {
                    if let Ok(track) = opened {
                        track.stop();
                    }
                    return;
                }
                match opened {
                    Ok(track) => {
                        trial.track = Some(track.clone());
                        if control == Control::Camera {
                            let manner = Manner {
                                mirrored: true,
                                whole: false,
                                corner: 16.,
                            };
                            lobby.picture = Some(cx.new(|cx| Picture::new(&track, manner, cx)));
                        } else {
                            let drawn = cx.spawn(async move |lobby, cx| {
                                loop {
                                    cx.background_executor().timer(LEVELS).await;
                                    if lobby.update(cx, |_, cx| cx.notify()).is_err() {
                                        break;
                                    }
                                }
                            });
                            lobby.level = Some((engine.measure(track), drawn));
                        }
                    }
                    Err(failure) => {
                        trial.on = false;
                        trial.problem = Some(failure);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn stop(&mut self, control: Control) {
        let trial = self.trial(control);
        trial.turn += 1;
        if let Some(track) = trial.track.take() {
            track.stop();
        }
        if control == Control::Camera {
            self.picture = None;
        } else {
            self.level = None;
        }
    }

    fn choose(&mut self, kind: DeviceKind, device: Option<String>, cx: &mut Context<Self>) {
        match kind {
            DeviceKind::Microphone => {
                self.choice.microphone = device;
                self.start(Control::Microphone, cx);
            }
            DeviceKind::Camera => {
                self.choice.camera = device;
                self.start(Control::Camera, cx);
            }
            DeviceKind::Speaker => self.choice.speaker = device,
        }
        cx.notify();
    }

    fn chime(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(engine) = super::library(cx) else {
            return;
        };
        self.chimes = true;
        let device = self.choice.speaker.clone();
        let played = ows_ui::work::aside(move || engine.chime(device.as_deref()));
        cx.spawn_in(window, async move |lobby, cx| {
            let played = played.await;
            let _ = lobby.update_in(cx, |lobby, window, cx| {
                lobby.chimes = false;
                if !matches!(played, Ok(Ok(()))) {
                    toast(cx.text("meet.devices.testFailed"), window, cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Goes in, with what is on here on there as well.
    pub fn join(&mut self, way: Way, cx: &mut Context<Self>) {
        let on = [Control::Microphone, Control::Camera].into_iter();
        let on: Vec<_> = on.filter(|control| self.trial(*control).on).collect();
        // Some systems give a device to one at a time, so it is free before the call asks for it.
        self.stop(Control::Microphone);
        self.stop(Control::Camera);
        let choice = self.choice.clone();
        self.room
            .update(cx, |room, cx| room.enter(way, on, choice, cx));
    }

    fn preview(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let paint = dark(cx);
        let me = &Workspace::of(cx).me.user;
        let (id, name) = (me.id.clone(), me.name.clone());
        let height = width * 9. / 16.;
        let shows = self
            .picture
            .as_ref()
            .filter(|picture| picture.read(cx).shows());
        let face = person(&id, name.clone(), me.picture.clone(), height * 0.32, cx);
        let toggle = |control, on: bool, cx: &mut Context<Self>| {
            let (icon, text, id) = match (control, on) {
                (Control::Camera, true) => ("videocam-fill", "meet.control.cameraOff", "camera"),
                (Control::Camera, false) => {
                    ("videocam_off-fill", "meet.control.cameraOn", "camera")
                }
                (_, true) => ("mic-fill", "meet.control.micOff", "microphone"),
                (_, false) => ("mic_off-fill", "meet.control.micOn", "microphone"),
            };
            let tone = if on { Tone::Plain } else { Tone::Off };
            div().relative().child(
                round(id, icon, cx.text(text), tone, (56., 48.), cx)
                    .on_click(cx.listener(move |lobby, _, _, cx| lobby.toggle(control, cx)))
                    .named(id),
            )
        };
        let (microphone, camera) = (self.microphone.on, self.camera.on);
        let level = self.microphone.track.as_ref().map(|track| track.level());
        div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(px(16.))
            .overflow_hidden()
            .bg(paint.surface_container)
            .text_color(paint.on_surface)
            .map(|frame| match shows {
                Some(picture) => frame
                    .child(div().absolute().size_full().child(picture.clone()))
                    .named("seen myself"),
                None => frame.child(
                    column()
                        .size_full()
                        .items_center()
                        .justify_center()
                        .gap(px(12.))
                        .child(face)
                        .child(cx.text(if camera {
                            "meet.lobby.cameraStarts"
                        } else {
                            "meet.lobby.cameraOff"
                        })),
                ),
            })
            .child(
                div()
                    .absolute()
                    .top(px(16.))
                    .left(px(16.))
                    .px(px(8.))
                    .py(px(2.))
                    .rounded(px(12.))
                    .bg(gpui::black().opacity(0.5))
                    .text_color(gpui::white())
                    .font_weight(FontWeight::MEDIUM)
                    .child(name),
            )
            .child(
                row()
                    .absolute()
                    .bottom(px(16.))
                    .w_full()
                    .justify_center()
                    .gap(px(16.))
                    .child(toggle(Control::Microphone, microphone, cx))
                    .child(toggle(Control::Camera, camera, cx)),
            )
            .children(level.map(|level| {
                div().absolute().left(px(16.)).bottom(px(28.)).child(meter(
                    level,
                    paint.primary,
                    paint.surface_container_high,
                ))
            }))
    }

    fn device(
        &self,
        id: &'static str,
        icon: &'static str,
        kind: DeviceKind,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let now = match kind {
            DeviceKind::Microphone => &self.choice.microphone,
            DeviceKind::Camera => &self.choice.camera,
            DeviceKind::Speaker => &self.choice.speaker,
        }
        .clone();
        let desk = Desk::of(cx);
        let mut found = desk.read(cx).devices(kind);
        let name = found.find(|device| Some(&device.id) == now.as_ref());
        let name = name.map(|device| device.name.clone().into());
        let name: SharedString = name.unwrap_or_else(|| cx.text("meet.devices.system"));
        let lobby = cx.entity();
        div()
            .relative()
            .child(
                Button::new(id)
                    .ghost()
                    .rounded_full()
                    .icon(symbol(icon).size(px(18.)))
                    .label(name)
                    .dropdown_caret(true)
                    .max_w(px(220.))
                    .dropdown_menu(move |menu, _, cx| {
                        let lobby = lobby.clone();
                        let chosen = move |device, cx: &mut App| {
                            lobby.update(cx, |lobby, cx| lobby.choose(kind, device, cx));
                        };
                        devices::list(menu, kind, now.as_deref(), chosen, cx)
                    }),
            )
            .named(id)
    }

    /// Who is there already, in a sentence and their faces.
    fn others(&self, cx: &App) -> Div {
        let paint = cx.paint();
        let room = self.room.read(cx);
        let meeting = room.meeting.ready();
        let there = meeting.and_then(|meeting| meeting.lobby.as_ref());
        let people = there.map_or(&[][..], |lobby| &lobby.people);
        let total = there.map_or(0, |lobby| lobby.count.max(0) as usize);
        let started = meeting.and_then(|meeting| meeting.call.as_ref()?.state.as_deref());
        let started = started.is_some_and(|state| !["ended", "failed"].contains(&state));
        let first = &people[..people.len().min(3)];
        let names = first.iter().map(|it| it.name.clone()).collect::<Vec<_>>();
        let names = names.join(&cx.text("meet.lobby.between"));
        let more = total.saturating_sub(first.len());
        let text = if first.is_empty() && !started {
            cx.text("meet.lobby.nobody")
        } else if first.is_empty() {
            cx.text("meet.lobby.started")
        } else if more == 0 {
            cx.text_with("meet.lobby.here", &[("names", names.into())])
        } else {
            let more = more as i64;
            cx.text_with(
                "meet.lobby.hereMore",
                &[("names", names.into()), ("count", more.into())],
            )
        };
        let faces = first
            .iter()
            .map(|it| avatar(it.name.clone(), it.picture.clone(), 32.));
        column()
            .items_center()
            .gap(px(8.))
            .children((!first.is_empty()).then(|| row().gap(px(4.)).children(faces)))
            .child(
                div()
                    .text_center()
                    .text_color(paint.on_surface_variant)
                    .child(text),
            )
    }

    fn enter(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let room = self.room.read(cx);
        let joins = room.stand == Stand::Joining;
        let problem = room.problem.clone();
        // Whoever has to be let in is told so before they ask, by what the meeting lets in.
        let asks = room
            .meeting
            .ready()
            .is_some_and(|meeting| meeting.access == "restricted" && meeting.you == "none");
        let elsewhere = room.stand == Stand::Elsewhere;
        let title = room.title(cx);
        let button =
            |id: &'static str, text: &str, way: Way, first: bool, cx: &mut Context<Self>| {
                let button = Button::new(id)
                    .label(cx.text(text))
                    .w(px(246.))
                    .h(px(56.))
                    .rounded(px(28.))
                    .text_size(px(16.))
                    .loading(joins && first)
                    .disabled(joins)
                    .on_click(cx.listener(move |lobby, _, _, cx| lobby.join(way.clone(), cx)));
                let button = if first {
                    button.primary()
                } else {
                    button.outline()
                };
                div().relative().child(button.named(id))
            };
        let ways = if elsewhere {
            let here = Way {
                handover: true,
                ..Way::default()
            };
            let listens = Way {
                listens: true,
                ..Way::default()
            };
            column()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .text_center()
                        .max_w(px(300.))
                        .text_color(paint.on_surface_variant)
                        .child(cx.text("meet.lobby.elsewhere")),
                )
                .child(button("move-here", "meet.lobby.moveHere", here, true, cx))
                .child(button("listen", "meet.lobby.listen", listens, false, cx))
        } else {
            let text = if asks {
                "meet.lobby.ask"
            } else {
                "meet.lobby.join"
            };
            column().child(button("join", text, Way::default(), true, cx))
        };
        column()
            .w(px(330.))
            .items_center()
            .gap(px(20.))
            .child(
                column()
                    .items_center()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(px(28.))
                            .line_height(px(36.))
                            .child(cx.text("meet.lobby.ready")),
                    )
                    .child(
                        div()
                            .max_w(px(320.))
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    ),
            )
            .child(self.others(cx))
            .child(ways)
            .children(problem.map(|problem| {
                div()
                    .text_center()
                    .text_color(paint.error)
                    .child(problem)
                    .named("lobby-problem")
            }))
    }
}

/// How loud somebody is: a few bars that fill from the left.
fn meter(level: f32, on: gpui::Hsla, off: gpui::Hsla) -> Div {
    // The ear hears a tenth of the loudest as about half of it.
    let filled = (level.clamp(0., 1.).sqrt() * 5.).ceil() as usize;
    row().gap(px(3.)).children((0..5).map(|at| {
        div()
            .w(px(5.))
            .h(px(24.))
            .rounded(px(3.))
            .bg(if at < filled { on } else { off })
    }))
}

impl Render for Lobby {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let room = self.room.clone();
        match &self.room.read(cx).meeting {
            Loaded::Waiting => return div().size_full().child(waiting(cx)).into_any_element(),
            Loaded::Failed(error) => {
                let again = move |_: &_, _: &mut Window, cx: &mut App| {
                    room.update(cx, Room::read_meeting);
                };
                let failed = failed(error, again, cx);
                return div().size_full().child(failed).into_any_element();
            }
            Loaded::Ready(_) => {}
        }
        let paint = cx.paint();
        let narrow = self.width < NARROW;
        let wide = if narrow {
            (self.width - 48.).clamp(240., 560.)
        } else {
            (self.width - 330. - 160.).clamp(360., 740.)
        };
        let problems = [&self.microphone.problem, &self.camera.problem];
        let problems: Vec<_> = problems
            .into_iter()
            .flatten()
            .map(|failure| cx.text(look::failed(failure, false)))
            .collect();
        let seen = if self.camera.on {
            "meet.lobby.seen"
        } else {
            "meet.lobby.named"
        };
        let left = column()
            .items_center()
            .gap(px(12.))
            .child(self.preview(wide, cx))
            .child(
                row()
                    .flex_wrap()
                    .justify_center()
                    .gap(px(4.))
                    .child(self.device("microphones", "mic", DeviceKind::Microphone, cx))
                    .child(self.device("speakers", "volume_up", DeviceKind::Speaker, cx))
                    .child(self.device("cameras", "videocam", DeviceKind::Camera, cx))
                    .child(
                        div().relative().child(
                            Button::new("chime")
                                .ghost()
                                .rounded_full()
                                .label(cx.text(if self.chimes {
                                    "meet.devices.testing"
                                } else {
                                    "meet.devices.test"
                                }))
                                .disabled(self.chimes)
                                .on_click(cx.listener(|lobby, _, window, cx| {
                                    lobby.chime(window, cx);
                                }))
                                .named("chime"),
                        ),
                    ),
            )
            .children(problems.into_iter().map(|problem| {
                div()
                    .max_w(px(wide))
                    .text_center()
                    .text_color(paint.error)
                    .child(problem)
            }))
            .child(
                div()
                    .max_w(px(wide))
                    .text_center()
                    .text_size(px(12.))
                    .text_color(paint.on_surface_variant)
                    .child(cx.text(seen)),
            );
        let both = if narrow { column() } else { row() };
        div()
            .id("lobby")
            .size_full()
            .overflow_y_scroll()
            .child(
                both.min_h_full()
                    .w_full()
                    .items_center()
                    .justify_center()
                    .gap(px(if narrow { 24. } else { 56. }))
                    .p(px(24.))
                    .child(left)
                    .child(self.enter(cx)),
            )
            .named("lobby")
            .into_any_element()
    }
}
