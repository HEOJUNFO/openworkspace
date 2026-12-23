//! A call as the person sees it, from its lobby to its end: in the content of the app, or in a window of its own.

use super::{
    Desk, Ending, Room, Stand,
    chat::Chat,
    host::Host,
    joining::Way,
    lobby::Lobby,
    look,
    look::{dark, filled},
    people::People,
    stage::Stage,
};
use gpui::{
    AnyElement, App, ClipboardItem, Context, Div, Entity, FocusHandle, FontWeight, Render,
    SharedString, Window, actions, canvas, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    spinner::Spinner,
};
use ows_calls::{
    local::{Choice, Control, Held},
    session::Phase,
};
use ows_ui::{
    Named, Paints, Route, Words, Workspace, open,
    parts::{column, field, icon_button, quiet, row, symbol, toast},
};

actions!(call, [Microphone, Camera, Hand]);
const CONTEXT: &str = "Call";

/// The keys of a call, which are the page's.
pub(super) fn keys(cx: &mut App) {
    cx.bind_keys([
        gpui::KeyBinding::new(ows_ui::main_key!("d"), Microphone, Some(CONTEXT)),
        gpui::KeyBinding::new(ows_ui::main_key!("e"), Camera, Some(CONTEXT)),
        gpui::KeyBinding::new(ows_ui::main_key!("shift-h"), Hand, Some(CONTEXT)),
    ]);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Panel {
    Info,
    People,
    Chat,
    Host,
}

const PANEL: f32 = 360.;
/// Under this width a panel covers the stage, which would have no room beside it.
const BESIDE: f32 = 820.;

pub struct CallView {
    pub(super) room: Entity<Room>,
    /// It is in a window of its own.
    pub(super) apart: bool,
    pub(super) stage: Entity<Stage>,
    pub(super) panel: Option<Panel>,
    pub(super) reacts: bool,
    lobby: Option<Entity<Lobby>>,
    people: Option<Entity<People>>,
    host: Option<Entity<Host>>,
    chat: Option<Entity<Chat>>,
    focus: FocusHandle,
    width: f32,
    was: Stand,
}

impl CallView {
    pub fn new(
        room: Entity<Room>,
        apart: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&room, window, |view, _, window, cx| view.follow(window, cx))
            .detach();
        let desk = Desk::of(cx);
        desk.update(cx, Desk::look);
        let mut view = Self {
            was: Stand::Lobby,
            stage: cx.new(|cx| Stage::new(room.clone(), cx)),
            room,
            apart,
            panel: None,
            reacts: false,
            lobby: None,
            people: None,
            host: None,
            chat: None,
            focus: cx.focus_handle(),
            width: 1200.,
        };
        view.follow(window, cx);
        view
    }

    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let stand = self.room.read(cx).stand;
        match stand {
            Stand::Lobby | Stand::Joining | Stand::Elsewhere if self.lobby.is_none() => {
                let room = self.room.clone();
                if room.read(cx).is_meeting() {
                    self.lobby = Some(cx.new(|cx| Lobby::new(room, cx)));
                }
            }
            Stand::In | Stand::Waiting | Stand::Over(_) => self.lobby = None,
            _ => {}
        }
        if stand == Stand::In && self.was != Stand::In {
            let room = self.room.clone();
            self.chat = Some(cx.new(|cx| Chat::new(room, window, cx)));
            window.focus(&self.focus, cx);
        }
        if matches!(stand, Stand::Over(_)) {
            self.panel = None;
            self.reacts = false;
            self.chat = None;
            self.people = None;
            self.host = None;
        }
        self.was = stand;
        cx.notify();
    }

    pub(super) fn unread(&self, cx: &App) -> usize {
        self.chat.as_ref().map_or(0, |chat| chat.read(cx).unread())
    }

    /// Opens a panel, or closes it if it is the one that is open.
    pub(super) fn show(&mut self, panel: Panel, window: &mut Window, cx: &mut Context<Self>) {
        self.panel = (self.panel != Some(panel)).then_some(panel);
        let room = self.room.clone();
        self.people = None;
        self.host = None;
        match self.panel {
            Some(Panel::People) => {
                self.people = Some(cx.new(|cx| People::new(room, window, cx)));
            }
            Some(Panel::Host) => self.host = Some(cx.new(|cx| Host::new(room, cx))),
            _ => {}
        }
        let whole = matches!(self.panel, Some(Panel::People | Panel::Host));
        self.room
            .update(cx, |room, cx| room.need_everyone(whole, cx));
        if let Some(chat) = &self.chat {
            let open = self.panel == Some(Panel::Chat);
            chat.update(cx, |chat, cx| chat.open(open, window, cx));
        }
        cx.notify();
    }

    // What stands over the stage.

    fn strip(&self, icon: &str, text: SharedString, actions: Vec<AnyElement>, cx: &App) -> Div {
        let paint = dark(cx);
        row()
            .flex_none()
            .max_w_full()
            .min_h(px(36.))
            .px(px(14.))
            .py(px(4.))
            .gap(px(10.))
            .rounded(px(18.))
            .bg(paint.surface_container_high)
            .text_color(paint.on_surface)
            .child(symbol(icon).size(px(18.)))
            .child(div().min_w_0().child(text))
            .children(actions)
    }

    fn action(
        &self,
        id: &'static str,
        text: &str,
        cx: &mut Context<Self>,
        then: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let paint = dark(cx);
        let button = filled(
            Button::new(id),
            paint.primary_container,
            paint.on_primary_container,
            cx,
        );
        div()
            .relative()
            .flex_none()
            .child(
                button
                    .h(px(28.))
                    .rounded(px(14.))
                    .label(cx.text(text))
                    .on_click(cx.listener(move |view, _, window, cx| then(view, window, cx)))
                    .named(id),
            )
            .into_any_element()
    }

    /// What the person has to know now: what does not work and why, who waits, what of theirs others see.
    fn strips(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let room = self.room.read(cx);
        let mut strips = vec![];
        let notice = room.notice();
        let elsewhere = room.elsewhere();
        let stopped = room.stopped_by_host() && elsewhere.is_none();
        let problem = room.problem.clone();
        let device = room.own.problem.as_ref().map(|problem| {
            let what = cx.text(match problem.control {
                Control::Microphone => "meet.devices.microphone",
                Control::Camera => "meet.devices.camera",
                Control::Screen => "meet.share.name",
            });
            let why = look::reason(problem, cx);
            cx.text_with(
                "meet.device.problem",
                &[("what", what.as_ref().into()), ("why", why.as_ref().into())],
            )
        });
        let shares = room.own.screen != Held::Off;
        let rings = room.rings().map(|it| it.name.clone());
        let waits: Vec<_> = room
            .waiting()
            .map(|it| (it.id.clone(), it.user.name.clone()))
            .collect();
        let admits = room.hosts() && !waits.is_empty() && self.panel != Some(Panel::People);
        let moving = room
            .joined
            .as_ref()
            .is_some_and(|it| it.media.state == "ready")
            && matches!(room.media.phase, Phase::Connecting | Phase::Reconnecting);

        if let Some(notice) = notice {
            let text = cx.text(notice);
            let icon = if moving { "sync" } else { "info" };
            strips.push(
                self.strip(icon, text, vec![], cx)
                    .named(format!("notice {notice}")),
            );
        }
        if let Some((elsewhere, offer)) = elsewhere {
            let back = self.action("take-back", offer, cx, |view, _, cx| {
                view.room.update(cx, Room::take_back);
            });
            strips.push(
                self.strip("devices", cx.text(elsewhere), vec![back], cx)
                    .named("taken"),
            );
        }
        if stopped {
            strips.push(
                self.strip("info", cx.text("meet.call.stoppedByHost"), vec![], cx)
                    .named("stopped"),
            );
        }
        if let Some(problem) = problem.or(device) {
            let gone = self.action("forgive", "meet.close", cx, |view, _, cx| {
                view.room.update(cx, Room::forgive);
            });
            strips.push(
                self.strip("error", problem, vec![gone], cx)
                    .named("problem"),
            );
        }
        if shares {
            let stop = self.action(
                "stop-sharing",
                "meet.call.stopPresenting",
                cx,
                |view, _, cx| {
                    view.room.read(cx).stop_sharing();
                },
            );
            let text = cx.text("meet.call.presenting");
            strips.push(
                self.strip("present_to_all-fill", text, vec![stop], cx)
                    .named("presenting"),
            );
        }
        if let Some(name) = rings {
            let text = cx.text_with("meet.call.ringsOut", &[("name", name.into())]);
            strips.push(self.strip("call", text, vec![], cx).named("rings-out"));
        }
        if admits {
            let first = waits[0].clone();
            let count = waits.len() as i64;
            let text = cx.text_with(
                "meet.call.waiting",
                &[("name", first.1.into()), ("count", count.into())],
            );
            let mut actions =
                vec![
                    self.action("see-waiting", "meet.call.view", cx, |view, window, cx| {
                        view.show(Panel::People, window, cx);
                    }),
                ];
            if count == 1 {
                actions.push(self.action(
                    "admit-first",
                    "meet.people.admit",
                    cx,
                    move |view, _, cx| {
                        super::people::admit(&view.room, first.0.clone(), true, cx);
                    },
                ));
            }
            strips.push(
                self.strip("person_add", text, actions, cx)
                    .named("someone-waits"),
            );
        }
        strips
    }

    fn info(&self, cx: &mut Context<Self>) -> Div {
        let room = self.room.read(cx);
        let paint = cx.paint();
        let body = column().p(px(20.)).gap(px(20.));
        let Some(meeting) = room.meeting.ready() else {
            return body.child(
                div()
                    .text_color(paint.on_surface_variant)
                    .child(cx.text("meet.info.call")),
            );
        };
        let code = meeting.code.clone();
        // A workspace that was not told its own address answers with the part after it.
        let link = if meeting.link.contains("://") {
            meeting.link.clone()
        } else {
            format!("{}/{}", Workspace::of(cx).api.address(), meeting.link)
        };
        let host = meeting.host.name.clone().unwrap_or_default();
        let most = room
            .roster
            .as_ref()
            .and_then(|it| it.call.max_duration_minutes);
        let copied = link.clone();
        body.child(field(cx.text("meet.info.host"), div().child(host), cx))
            .child(field(
                cx.text("meet.info.link"),
                div().text_color(paint.primary).child(link),
                cx,
            ))
            .child(field(cx.text("meet.info.code"), div().child(code), cx))
            .children(most.map(|most| {
                let text = cx.text_with("meet.info.most", &[("minutes", most.into())]);
                field(cx.text("meet.info.length"), div().child(text), cx)
            }))
            .child(
                row().child(
                    div().relative().child(
                        Button::new("copy-link")
                            .outline()
                            .icon(symbol("content_copy").size(px(18.)))
                            .label(cx.text("meet.info.copy"))
                            .on_click(move |_, window, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                                toast(cx.text("meet.info.copied"), window, cx);
                            })
                            .named("copy-link"),
                    ),
                ),
            )
            .child(quiet(cx.text("meet.info.files"), cx))
    }

    /// The open panel, in the person's own look: it is for reading and writing, not for pictures.
    fn panel(&self, over: bool, cx: &mut Context<Self>) -> Option<Div> {
        let panel = self.panel?;
        let paint = cx.paint();
        let (title, body) = match panel {
            Panel::Info => ("meet.info.title", self.info(cx).into_any_element()),
            Panel::People => ("meet.people.title", self.people.clone()?.into_any_element()),
            Panel::Chat => ("meet.chat.title", self.chat.clone()?.into_any_element()),
            Panel::Host => ("meet.host.title", self.host.clone()?.into_any_element()),
        };
        Some(
            column()
                .flex_none()
                .h_full()
                .map(|frame| {
                    if over {
                        frame.absolute().size_full().inset_0()
                    } else {
                        frame.w(px(PANEL))
                    }
                })
                .rounded(px(20.))
                .overflow_hidden()
                .bg(paint.surface)
                .text_color(paint.on_surface)
                .child(
                    row()
                        .flex_none()
                        .h(px(56.))
                        .pl(px(20.))
                        .pr(px(12.))
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(18.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(cx.text(title)),
                        )
                        .child(
                            div().relative().child(
                                icon_button("close-panel", "close", cx.text("meet.close"))
                                    .on_click(cx.listener(move |view, _, window, cx| {
                                        view.show(panel, window, cx);
                                    }))
                                    .named("close-panel"),
                            ),
                        ),
                )
                .child(div().flex_1().min_h_0().child(body)),
        )
    }

    fn live(&self, cx: &mut Context<Self>) -> Div {
        let paint = dark(cx);
        let over = self.width < BESIDE;
        let strips = self.strips(cx);
        let panel = self.panel(over, cx);
        let emojis = self
            .reacts
            .then(|| row().flex_none().justify_center().child(self.emojis(cx)));
        column()
            .size_full()
            .bg(paint.page)
            .text_color(paint.on_surface)
            .child(
                row()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .p(px(if over { 8. } else { 16. }))
                    .pb_0()
                    .gap(px(16.))
                    .items_start()
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .gap(px(8.))
                            .children((!strips.is_empty()).then(|| {
                                column()
                                    .flex_none()
                                    .items_center()
                                    .gap(px(6.))
                                    .children(strips)
                            }))
                            .child(div().flex_1().min_h_0().child(self.stage.clone()))
                            .children(emojis),
                    )
                    .children(panel),
            )
            // A panel that covers the stage leaves the controls where they are.
            .child(self.bar(self.width, cx))
    }

    fn quiet_middle(&self, cx: &App) -> Div {
        column()
            .size_full()
            .items_center()
            .justify_center()
            .gap(px(16.))
            .p(px(24.))
            .text_center()
            .text_color(cx.paint().on_surface)
    }

    fn waits(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        self.quiet_middle(cx)
            .child(Spinner::new().large())
            .child(
                div()
                    .text_size(px(22.))
                    .line_height(px(28.))
                    .child(cx.text("meet.waiting.title")),
            )
            .child(
                div()
                    .max_w(px(420.))
                    .text_color(paint.on_surface_variant)
                    .child(cx.text("meet.waiting.lead")),
            )
            .child(
                div().relative().child(
                    Button::new("give-up")
                        .outline()
                        .label(cx.text("meet.waiting.cancel"))
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.room.update(cx, |room, cx| room.leave(false, cx));
                        }))
                        .named("give-up"),
                ),
            )
            .named("asked")
    }

    fn enters(&self, cx: &App) -> Div {
        self.quiet_middle(cx)
            .child(Spinner::new().large())
            .child(cx.text("meet.call.joining"))
            .named("joining")
    }

    fn over(&self, ending: Ending, cx: &mut Context<Self>) -> Div {
        let room = self.room.read(cx);
        let problem = room.problem.clone();
        // Whoever was sent away has no way back in to be offered.
        let again = !matches!(ending, Ending::Removed | Ending::NoAccess);
        let again =
            again && (room.is_meeting() || ending == Ending::Left || ending == Ending::Failed);
        self.quiet_middle(cx)
            .child(
                div()
                    .text_size(px(if self.width < BESIDE { 24. } else { 36. }))
                    .line_height(px(if self.width < BESIDE { 32. } else { 44. }))
                    .child(cx.text(ending.text())),
            )
            .children(problem)
            .child(
                row()
                    .gap(px(8.))
                    .children(again.then(|| {
                        div().relative().child(
                            Button::new("rejoin")
                                .outline()
                                .label(cx.text("meet.ended.rejoin"))
                                .on_click(cx.listener(|view, _, _, cx| {
                                    view.room.update(cx, Room::rejoin);
                                }))
                                .named("rejoin"),
                        )
                    }))
                    .child(
                        div().relative().child(
                            Button::new("home")
                                .primary()
                                .label(cx.text("meet.ended.home"))
                                .on_click(cx.listener(|view, _, window, cx| view.home(window, cx)))
                                .named("home"),
                        ),
                    ),
            )
            .named(format!("over {}", ending.text()))
    }

    fn home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // The call's own window has no home to show: the app has.
        super::put_away(cx);
        if !self.apart {
            open(Route::of(["meet"]), window, cx);
        }
    }
}

impl Render for CallView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let stand = self.room.read(cx).stand;
        let paint = if self.apart { dark(cx) } else { cx.paint() };
        if let Some(lobby) = &self.lobby {
            let width = self.width;
            lobby.update(cx, |lobby, _| lobby.width = width);
        }
        let content = match (stand, &self.lobby) {
            (Stand::In, _) => self.live(cx).into_any_element(),
            (Stand::Waiting, _) => self.waits(cx).into_any_element(),
            (Stand::Over(ending), _) => self.over(ending, cx).into_any_element(),
            (_, Some(lobby)) => lobby.clone().into_any_element(),
            (Stand::Elsewhere, None) => self.elsewhere(cx).into_any_element(),
            (_, None) => self.enters(cx).into_any_element(),
        };
        let view = cx.weak_entity();
        div()
            .relative()
            .size_full()
            .bg(paint.page)
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|view, _: &Microphone, _, cx| {
                view.press(Control::Microphone, cx);
            }))
            .on_action(cx.listener(|view, _: &Camera, _, cx| {
                view.press(Control::Camera, cx);
            }))
            .on_action(cx.listener(|view, _: &Hand, _, cx| {
                if view.room.read(cx).stand == Stand::In {
                    view.room.update(cx, Room::hand);
                }
            }))
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let width = f32::from(bounds.size.width);
                        let view = view.clone();
                        window.defer(cx, move |_, cx| {
                            let _ = view.update(cx, |view, cx| {
                                if view.width != width {
                                    view.width = width;
                                    cx.notify();
                                }
                            });
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .child(content)
    }
}

impl CallView {
    /// A key turns the device on or off, in the lobby as in the call.
    fn press(&mut self, control: Control, cx: &mut Context<Self>) {
        match (&self.lobby, self.room.read(cx).stand) {
            (Some(lobby), Stand::Lobby) => {
                lobby.update(cx, |lobby, cx| lobby.toggle(control, cx));
            }
            (_, Stand::In) => self.toggle(control, cx),
            _ => {}
        }
    }

    /// A call without a lobby in which another device of the person speaks.
    fn elsewhere(&self, cx: &mut Context<Self>) -> Div {
        let here = Way {
            handover: true,
            ..Way::default()
        };
        let listens = Way {
            listens: true,
            ..Way::default()
        };
        let button =
            |id: &'static str, text: &str, way: Way, first: bool, cx: &mut Context<Self>| {
                let button = Button::new(id).label(cx.text(text));
                let button = if first {
                    button.primary()
                } else {
                    button.outline()
                };
                div().relative().child(
                    button
                        .on_click(cx.listener(move |view, _, _, cx| {
                            let way = way.clone();
                            view.room.update(cx, |room, cx| {
                                room.enter(way, vec![], Choice::default(), cx)
                            });
                        }))
                        .named(id),
                )
            };
        self.quiet_middle(cx)
            .child(div().max_w(px(420.)).child(cx.text("meet.lobby.elsewhere")))
            .child(
                row()
                    .gap(px(8.))
                    .child(button("listen", "meet.lobby.listen", listens, false, cx))
                    .child(button("move-here", "meet.lobby.moveHere", here, true, cx)),
            )
            .named("elsewhere")
    }
}
