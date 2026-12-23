//! What the agent of a space sums up every day or week. The managers say how often and where it goes; anyone may ask
//! for their own, which only they see.

use super::draft::title;
use crate::place::RoomPlace;
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Render, SharedString, Styled,
    Subscription, Window, div, px,
};
use gpui_component::{Disableable, WindowExt, checkbox::Checkbox, radio::Radio};
use ows_api::{Capability, chat};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words, open,
    parts::{chip, column, field, icon_button, quiet, row, toast_problem},
    pick::choice_button,
};
use serde_json::{Value, json};

pub struct Digest {
    room: String,
    manages: bool,
    found: Loaded<chat::DigestGetOutput>,
    /// Why a manager cannot set it, once that is known.
    refused: Option<SharedString>,
    busy: bool,
    _follows: Subscription,
}
impl Digest {
    pub fn new(room: String, manages: bool, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            room,
            manages,
            found: Loaded::Waiting,
            refused: None,
            busy: false,
            _follows: cx.follow(&["chat.digest.", "chat.agent."], Self::read),
        };
        this.read(cx);
        if manages {
            let capability = chat::DigestSet::ID;
            crate::catchup::usable(capability, "chat.digest.unavailable", cx, |this, why, _| {
                this.refused = why;
            });
        }
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let input = chat::DigestGetInput {
            conversation: self.room.clone(),
        };
        cx.call::<chat::DigestGet>(input, |this, answer, cx| {
            this.found.take(answer);
            this.busy = false;
            cx.notify();
        });
    }
    fn act(&mut self, name: &'static str, input: Value, window: &Window, cx: &mut Context<Self>) {
        self.busy = true;
        cx.work_in(
            window,
            move |api| api.call_value(name, &input),
            |this, answer, window, cx| {
                if let Err(error) = answer {
                    toast_problem(&error, window, cx);
                }
                this.read(cx);
            },
        );
        cx.notify();
    }
    fn set(&mut self, frequency: &str, to: Option<&str>, window: &Window, cx: &mut Context<Self>) {
        let mut input = json!({ "conversation": self.room, "frequency": frequency });
        if let Some(to) = to {
            input["delivery"] = to.into();
        }
        self.act("chat.digest.set", input, window, cx);
    }

    /// How often, and where it goes: the managers'.
    fn choices(&self, found: &chat::DigestGetOutput, cx: &mut Context<Self>) -> AnyElement {
        let fixed = self.busy || self.refused.is_some();
        let often = found.frequency.clone().unwrap_or("off".into());
        let to = found.delivery.clone();
        let how_often = if fixed {
            div().child(cx.text(&format!("chat.digest.{often}")))
        } else {
            let choices = ["off", "daily", "weekly"];
            let choices =
                choices.map(|one| (one.to_owned(), cx.text(&format!("chat.digest.{one}"))));
            let (view, to) = (cx.entity(), to.clone());
            let choice = choice_button(
                "digest-often",
                &often,
                choices.into(),
                move |often, window, cx| {
                    view.update(cx, |this, cx| this.set(&often, to.as_deref(), window, cx));
                },
            );
            div().flex().child(choice)
        };
        let where_to = (often != "off").then(|| {
            let places = ["posted", "private"].map(|place| {
                let often = often.clone();
                let radio = Radio::new(place)
                    .label(cx.text(&format!("chat.digest.{place}")))
                    .checked(to.as_deref() == Some(place))
                    .disabled(fixed)
                    .on_click(cx.listener(move |this, _: &bool, window, cx| {
                        this.set(&often, Some(place), window, cx);
                    }));
                div()
                    .relative()
                    .child(radio)
                    .named(format!("digest-{place}"))
            });
            let places = column().gap(px(6.)).children(places);
            field(cx.text("chat.digest.delivery"), places, cx)
        });
        column()
            .gap(px(8.))
            .child(field(cx.text("chat.digest.frequency"), how_often, cx))
            .children(self.refused.clone().map(|why| quiet(why, cx)))
            .children(where_to)
            .into_any_element()
    }
    /// The last one that was made for the person alone.
    fn own(&self, own: &chat::digest_get::MineItem, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let items = own.items.iter().enumerate().map(|(at, item)| {
            let mut place = RoomPlace::of(&self.room);
            place.thread = Some(item.thread.clone());
            let label = cx.text("chat.digest.openThread");
            let link = icon_button(("digest-thread", at), "forum", label)
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    open(place.route(), window, cx);
                })
                .named(format!("digest-thread {}", at + 1));
            let kind = cx.text(&format!("chat.digest.kind.{}", item.kind));
            let kind = chip(kind, paint.surface_container_high, paint.on_surface_variant);
            row()
                .gap(px(8.))
                .child(kind.flex_none())
                .child(div().flex_1().min_w_0().child(item.text.clone()))
                .child(link)
        });
        let period = [("period", (&own.period).into())];
        ows_ui::parts::card(cx)
            .p(px(12.))
            .child(
                column()
                    .gap(px(8.))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(cx.text_with("chat.digest.mine", &period)),
                    )
                    .child(quiet(cx.text("chat.catchUp.private"), cx))
                    .children(items)
                    .child(quiet(cx.long(own.at), cx)),
            )
            .into_any_element()
    }
}
impl Render for Digest {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = column()
            .gap(px(8.))
            .child(title("chat.digest.title", cx))
            .child(quiet(cx.text("chat.digest.means"), cx));
        let Some(found) = self.found.ready().cloned() else {
            let words = match &self.found {
                Loaded::Failed(error) => cx.problem(error),
                _ => cx.text("chat.loading"),
            };
            return body.child(quiet(words, cx));
        };
        let set = found.frequency.is_some();
        let body = body.child(if self.manages {
            self.choices(&found, cx)
        } else {
            let words = cx.text(&match &found.frequency {
                Some(often) => format!("chat.digest.is.{often}"),
                None => "chat.digest.none".into(),
            });
            words.into_any_element()
        });
        let goes = set.then(|| {
            let goes = found.goes.as_deref().unwrap_or("private");
            let at = found.at.clone().unwrap_or_default();
            let zone = found.time_zone.clone().unwrap_or_default();
            let words = [("time", (&at).into()), ("zone", (&zone).into())];
            quiet(
                cx.text_with(&format!("chat.digest.goes.{goes}"), &words),
                cx,
            )
        });
        let ask = set.then(|| {
            let room = self.room.clone();
            let check = Checkbox::new("digest-mine")
                .label(cx.text("chat.digest.subscribe"))
                .checked(found.subscribed)
                .disabled(self.busy)
                .on_click(cx.listener(move |this, on: &bool, window, cx| {
                    let input = json!({ "conversation": room, "subscribed": on });
                    this.act("chat.digest.subscribe", input, window, cx);
                }));
            column()
                .child(div().relative().child(check).named("digest-mine"))
                .child(quiet(cx.text("chat.digest.subscribeMeans"), cx).pl(px(24.)))
        });
        let own = found.mine.first().map(|own| self.own(own, cx));
        body.children(goes).children(ask).children(own)
    }
}
