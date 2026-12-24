//! What stands over the stage: what the person has to know now, and what they can do about it.

use super::{
    CallView, Room,
    look::{self, dark, filled},
    panels::{Panel, Recording, admit},
};
use gpui::{
    AnyElement, App, Context, Div, IntoElement, ParentElement, SharedString, Styled, Window, div,
    px,
};
use gpui_component::button::Button;
use ows_calls::{
    local::{Control, Held},
    session::Phase,
};
use ows_ui::{
    Named, Words,
    parts::{row, symbol},
};

impl CallView {
    fn strip(&self, icon: &str, text: SharedString, actions: Vec<AnyElement>, cx: &App) -> Div {
        self.strip_of(symbol(icon).size(px(18.)), text, actions, cx)
    }

    fn strip_of(
        &self,
        icon: impl IntoElement,
        text: SharedString,
        actions: Vec<AnyElement>,
        cx: &App,
    ) -> Div {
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
            .child(icon)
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
    pub(super) fn strips(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let room = self.room.read(cx);
        let mut strips = vec![];
        let panels = self.panels.as_ref().map(|it| it.recording.read(cx));
        let lost = panels.and_then(|recording| recording.trouble(cx));
        let told = panels.and_then(|recording| recording.told());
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
        let admits = room.hosts() && !waits.is_empty() && self.opened() != Some(Panel::People);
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
        // Everyone sees that they are recorded, for as long as they are.
        if let Some(told) = told {
            let paint = dark(cx);
            let dot = symbol("radio_button_checked")
                .size(px(18.))
                .text_color(paint.error);
            strips.push(
                self.strip_of(dot, cx.text(told), vec![], cx)
                    .named("recorded"),
            );
        }
        if let Some(lost) = lost {
            let mut actions = vec![];
            if lost == "meet.call.recordingLost" {
                actions.push(
                    self.action("forgive-recording", "meet.close", cx, |view, _, cx| {
                        if let Some(panels) = &view.panels {
                            panels.recording.update(cx, Recording::forgive);
                        }
                    }),
                );
            } else if self.opened() != Some(Panel::Recording) {
                actions.push(self.action(
                    "see-recording",
                    "meet.call.view",
                    cx,
                    |view, window, cx| {
                        view.show(Panel::Recording, window, cx);
                    },
                ));
            }
            strips.push(
                self.strip("error", cx.text(lost), actions, cx)
                    .named("recording-lost"),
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
                        admit(&view.room, first.0.clone(), true, cx);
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
}
