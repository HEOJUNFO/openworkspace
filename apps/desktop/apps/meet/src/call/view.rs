//! A call as the person sees it, from its lobby to its end: in the content of the app, or in a window of its own.

use super::{
    Desk, Ending, Room, Stand,
    joining::Way,
    lobby::Lobby,
    look::dark,
    panels::{Panel, Panels},
    stage::Stage,
};
use gpui::{
    App, Context, Div, Entity, FocusHandle, FontWeight, Render, Window, actions, canvas, div,
    prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    spinner::Spinner,
};
use ows_calls::local::{Choice, Control};
use ows_ui::{
    Named, Paints, Route, Words, open,
    parts::{column, icon_button, row},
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

const PANEL: f32 = 360.;
/// Under this width a panel covers the stage, which would have no room beside it.
const BESIDE: f32 = 820.;

pub struct CallView {
    pub(super) room: Entity<Room>,
    /// It is in a window of its own.
    pub(super) apart: bool,
    pub(super) stage: Entity<Stage>,
    /// What stands beside the stage, while the person is in the call.
    pub(super) panels: Option<Panels>,
    pub(super) reacts: bool,
    lobby: Option<Entity<Lobby>>,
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
            panels: None,
            reacts: false,
            lobby: None,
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
            let panels = Panels::new(&self.room, window, cx);
            // What is counted or told of them stands on the bar and over the stage.
            cx.observe(&panels.chat, |_, _, cx| cx.notify()).detach();
            cx.observe(&panels.recording, |_, _, cx| cx.notify())
                .detach();
            self.panels = Some(panels);
            window.focus(&self.focus, cx);
        }
        if matches!(stand, Stand::Over(_)) {
            self.panels = None;
            self.reacts = false;
        }
        self.was = stand;
        cx.notify();
    }

    pub(super) fn opened(&self) -> Option<Panel> {
        self.panels.as_ref()?.open()
    }

    /// Opens a panel, or closes it if it is the one that is open.
    pub(super) fn show(&mut self, panel: Panel, window: &mut Window, cx: &mut Context<Self>) {
        let panel = (self.opened() != Some(panel)).then_some(panel);
        if let Some(panels) = &mut self.panels {
            panels.show(panel, window, cx);
        }
        cx.notify();
    }

    /// The open panel, in the person's own look: it is for reading and writing, not for pictures.
    fn panel(&self, over: bool, cx: &mut Context<Self>) -> Option<Div> {
        let panels = self.panels.as_ref()?;
        let (panel, body) = (panels.open()?, panels.body()?);
        let paint = cx.paint();
        let (_, _, title) = panel.named(self.room.read(cx).is_meeting());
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
                let button = if first { button.primary() } else { button };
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
