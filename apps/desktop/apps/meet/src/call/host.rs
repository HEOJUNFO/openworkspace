//! What a host decides for everyone in the meeting. Each switch says what the server has, and is moved by its answer.

use super::Room;
use gpui::{Context, Div, Entity, FontWeight, Render, SharedString, Window, div, prelude::*, px};
use gpui_component::{Disableable, scroll::ScrollableElement, switch::Switch};
use ows_api::{
    meet::{MeetingUpdate, MeetingUpdateInput},
    rtc::{CallUpdate, CallUpdateInput, call_update::Publish},
};
use ows_ui::{
    Named, Words,
    parts::{column, quiet, row},
    pick::choice_button,
};

pub struct Host {
    room: Entity<Room>,
}

/// Who may send something.
fn who(everyone: bool) -> Option<String> {
    Some(if everyone { "everyone" } else { "hosts" }.to_owned())
}

impl Host {
    pub fn new(room: Entity<Room>, cx: &mut Context<Self>) -> Self {
        cx.observe(&room, |_, _, cx| cx.notify()).detach();
        Self { room }
    }

    fn update(&self, change: impl FnOnce(&mut CallUpdateInput), cx: &mut Context<Self>) {
        self.room.update(cx, |room, cx| {
            let Some(call) = room.id().map(str::to_owned) else {
                return;
            };
            let mut input = CallUpdateInput {
                call,
                ..Default::default()
            };
            change(&mut input);
            room.act::<CallUpdate>(input, cx);
        });
    }

    fn change(
        room: &Entity<Room>,
        change: impl FnOnce(&mut MeetingUpdateInput),
        cx: &mut gpui::App,
    ) {
        room.update(cx, |room, cx| {
            let Some(meeting) = room.meeting.ready() else {
                return;
            };
            let mut input = MeetingUpdateInput {
                meeting: meeting.id.clone(),
                expected_revision: Some(meeting.revision),
                ..Default::default()
            };
            change(&mut input);
            room.act::<MeetingUpdate>(input, cx);
        });
    }

    fn switch(
        &self,
        id: &'static str,
        text: SharedString,
        on: bool,
        cx: &mut Context<Self>,
        then: impl Fn(&mut Self, bool, &mut Context<Self>) + 'static,
    ) -> Div {
        row()
            .min_h(px(40.))
            .gap(px(16.))
            .justify_between()
            .child(div().min_w_0().child(text.clone()))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .child(
                        Switch::new(id)
                            .checked(on)
                            .disabled(self.room.read(cx).roster.is_none())
                            .accessibility_label(text)
                            .on_click(
                                cx.listener(move |host, on: &bool, _, cx| then(host, *on, cx)),
                            ),
                    )
                    .named(format!("{id} {}", if on { "on" } else { "off" })),
            )
    }
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let room = self.room.read(cx);
        let policy = room
            .roster
            .as_ref()
            .map(|roster| roster.call.policy.clone());
        let policy = policy.unwrap_or_default();
        let reactions = room.reactions_on;
        let meeting = room.meeting.ready().cloned();
        let everyone = |who: &str| who == "everyone";
        let (audio, video, screen) = (
            everyone(&policy.publish.audio),
            everyone(&policy.publish.video),
            everyone(&policy.publish.screen),
        );
        let title = |text: SharedString| div().font_weight(FontWeight::MEDIUM).child(text);
        let lock = self.switch(
            "lock",
            cx.text("meet.host.lock"),
            policy.locked,
            cx,
            |host, on, cx| {
                host.update(|input| input.locked = Some(on), cx);
            },
        );
        let audio = self.switch(
            "audio",
            cx.text("meet.host.audio"),
            audio,
            cx,
            |host, on, cx| {
                let publish = Publish {
                    audio: who(on),
                    ..Default::default()
                };
                host.update(|input| input.publish = Some(publish), cx);
            },
        );
        let video = self.switch(
            "video",
            cx.text("meet.host.video"),
            video,
            cx,
            |host, on, cx| {
                let publish = Publish {
                    video: who(on),
                    ..Default::default()
                };
                host.update(|input| input.publish = Some(publish), cx);
            },
        );
        let screen = self.switch(
            "screen",
            cx.text("meet.host.screen"),
            screen,
            cx,
            |host, on, cx| {
                let publish = Publish {
                    screen: who(on),
                    ..Default::default()
                };
                host.update(|input| input.publish = Some(publish), cx);
            },
        );
        let react = cx.text("meet.host.reactions");
        let reactions = self.switch("reactions", react, reactions, cx, |host, on, cx| {
            host.room.update(cx, |room, cx| room.let_react(on, cx));
        });
        let about = meeting.map(|meeting| {
            let choices = [
                ("open", "meet.host.access.open"),
                ("trusted", "meet.host.access.trusted"),
                ("restricted", "meet.host.access.restricted"),
            ];
            let choices = choices.map(|(value, text)| (value.to_owned(), cx.text(text)));
            let room = self.room.clone();
            let access = choice_button(
                "access",
                &meeting.access,
                choices.to_vec(),
                move |access, _, cx| {
                    Self::change(&room, |input| input.access = Some(access), cx);
                },
            );
            let guests = cx.text("meet.host.guests");
            let guests = self.switch("guests", guests, meeting.guests, cx, |host, on, cx| {
                Self::change(&host.room, |input| input.guests = Some(on), cx);
            });
            let agents = cx.text("meet.host.agents");
            let agents = self.switch(
                "agents",
                agents,
                meeting.allow_attending_agents,
                cx,
                |host, on, cx| {
                    Self::change(
                        &host.room,
                        |input| input.allow_attending_agents = Some(on),
                        cx,
                    );
                },
            );
            column()
                .gap(px(8.))
                .child(title(cx.text("meet.host.access.title")))
                .child(row().child(access))
                .child(guests)
                .child(agents)
        });
        div().size_full().overflow_y_scrollbar().child(
            column()
                .px(px(20.))
                .pb(px(20.))
                .gap(px(20.))
                .child(quiet(cx.text("meet.host.intro"), cx))
                .child(lock)
                .child(
                    column()
                        .child(title(cx.text("meet.host.everyone")))
                        .child(screen)
                        .child(reactions)
                        .child(audio)
                        .child(video),
                )
                .children(about),
        )
    }
}
