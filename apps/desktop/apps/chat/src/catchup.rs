//! What a reader missed, summed up for them alone at the line where the unread messages begin. It is posted nowhere,
//! and each point leads to the messages it rests on.

use crate::{place::RoomPlace, timeline::Timeline};
use gpui::{
    AnyElement, App, AppContext, Context, FontWeight, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::{Capability, chat};
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, open,
    parts::{card, column, icon_button, quiet, row, symbol},
};
use serde_json::Value;
use std::time::Duration;

/// How long the messages stay unread for the reader to choose a summary, as long as on the page.
const CHOICE: Duration = Duration::from_millis(1350);

/// Asks the workspace whether something that needs a model can be used now, and answers why not.
pub fn usable<V: 'static>(
    capability: &'static str,
    unsaid: &'static str,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, Option<SharedString>, &mut Context<V>) + 'static,
) {
    cx.work(
        move |api| {
            let path = format!("/workspace-api/capabilities?availability={capability}");
            api.get::<Value>(&path)
        },
        move |this, answer, cx| {
            let state = answer.map(|all| all[0]["availability"].clone());
            let state = state.unwrap_or_default();
            let ready = state["state"] == "ready";
            let why = (!ready).then(|| match state["reason"].as_str() {
                Some(reason) => reason.to_owned().into(),
                None => cx.text(unsaid),
            });
            then(this, why, cx);
            cx.notify();
        },
    );
}

pub struct CatchUp {
    room: String,
    /// Why there are no summaries now, once that is known.
    refused: Option<Option<SharedString>>,
    /// The reader still has the time to choose.
    choosing: bool,
    busy: bool,
    found: Option<Loaded<chat::AgentCatchupOutput>>,
}
impl CatchUp {
    pub fn new(room: String, cx: &mut Context<Self>) -> Self {
        let capability = chat::AgentCatchup::ID;
        usable(
            capability,
            "chat.catchUp.unavailable",
            cx,
            |this: &mut Self, why, _| {
                this.refused = Some(why);
            },
        );
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(CHOICE).await;
            this.update(cx, |this, cx| {
                this.choosing = false;
                cx.notify();
            })
            .ok();
        })
        .detach();
        Self {
            room,
            refused: None,
            choosing: true,
            busy: false,
            found: None,
        }
    }
    /// What is summed up is what is unread: until the summary is there, or was not wanted, nothing is marked as read.
    pub fn holds(&self) -> bool {
        let refused = matches!(self.refused, Some(Some(_)));
        self.busy || (self.choosing && self.found.is_none() && !refused)
    }
    fn ask(&mut self, cx: &mut Context<Self>) {
        self.busy = true;
        let input = chat::AgentCatchupInput {
            conversation: self.room.clone(),
        };
        cx.call::<chat::AgentCatchup>(input, |this, answer, cx| {
            this.busy = false;
            this.found = Some(match answer {
                Ok(found) => Loaded::Ready(found),
                Err(error) => Loaded::Failed(error),
            });
            cx.notify();
        });
        cx.notify();
    }
    fn offer(&self, cx: &mut Context<Self>) -> AnyElement {
        let why = self.refused.clone().flatten();
        let ready = matches!(self.refused, Some(None));
        let label = cx.text(if self.busy {
            "chat.catchUp.working"
        } else {
            "chat.catchUp.offer"
        });
        let button = Button::new("catch-up")
            .outline()
            .small()
            .icon(symbol("wand_stars"))
            .label(label)
            .disabled(self.busy || !ready)
            .on_click(cx.listener(|this, _, _, cx| this.ask(cx)));
        row()
            .gap(px(10.))
            .child(div().relative().child(button).named("catch-up"))
            .children(why.map(|why| quiet(why, cx).relative().named("catch-up-why")))
            .into_any_element()
    }
    fn summary(&self, found: &chat::AgentCatchupOutput, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let points = found.points.iter().enumerate().map(|(at, point)| {
            let links = point.links.iter().enumerate().map(|(number, link)| {
                let mut place = RoomPlace::of(&self.room).message(&link.message);
                // The message a thread began with stands in the conversation itself.
                place.thread = link.thread.clone().filter(|thread| *thread != link.message);
                let number = number as i64 + 1;
                let label = cx.text_with("chat.catchUp.source", &[("number", number.into())]);
                Button::new(("catch-up-link", at * 100 + number as usize))
                    .ghost()
                    .xsmall()
                    .label(number.to_string())
                    .tooltip(label)
                    .on_click(move |_, window, cx| open(place.route(), window, cx))
                    .named(format!("catch-up-source {} {number}", at + 1))
            });
            row()
                .items_start()
                .gap(px(6.))
                .child("\u{2022}")
                .child(div().flex_1().min_w_0().child(point.text.clone()))
                .children(links)
        });
        let points: Vec<_> = points.collect();
        let none = points
            .is_empty()
            .then(|| quiet(cx.text("chat.catchUp.nothing"), cx));
        let from = (found.count > 0).then(|| {
            let from = cx.text_with("chat.catchUp.from", &[("count", found.count.into())]);
            let more = (found.more == Some(true)).then(|| cx.text("chat.catchUp.more"));
            quiet(format!("{from} {}", more.unwrap_or_default()), cx)
        });
        let notices = found.notices.iter().flatten();
        let notices = notices.map(|notice| quiet(notice.clone(), cx));
        let close = icon_button("close-catch-up", "close", cx.text("chat.close"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.found = None;
                cx.notify();
            }))
            .named("close-catch-up");
        let head = row()
            .gap(px(8.))
            .child(symbol("wand_stars").text_color(paint.primary).size(px(18.)))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(cx.text("chat.catchUp.title")),
            )
            .child(
                symbol("lock")
                    .text_color(paint.on_surface_variant)
                    .size(px(14.)),
            )
            .child(
                quiet(cx.text("chat.catchUp.private"), cx)
                    .flex_1()
                    .min_w_0(),
            )
            .child(close);
        card(cx)
            .relative()
            .w_full()
            .p(px(12.))
            .child(
                column()
                    .gap(px(8.))
                    .child(head)
                    .children(points)
                    .children(none)
                    .children(from)
                    .children(notices),
            )
            .named("catch-up-card")
            .into_any_element()
    }
}
impl Render for CatchUp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.found {
            Some(Loaded::Ready(found)) => {
                let found = found.clone();
                self.summary(&found, cx)
            }
            Some(Loaded::Failed(error)) => {
                let why = div().text_color(cx.paint().error).child(cx.problem(error));
                let offer = self.offer(cx);
                column()
                    .gap(px(4.))
                    .child(offer)
                    .child(why)
                    .into_any_element()
            }
            _ => self.offer(cx),
        };
        div().w_full().px(px(20.)).py(px(6.)).child(body)
    }
}

impl Timeline {
    /// An agent that makes summaries offers one at the line where the unread messages begin.
    pub fn offer_summary(&mut self, cx: &mut Context<Self>) {
        let sums = self.room.agent.as_ref();
        let sums = sums.is_some_and(|agent| agent.summaries == Some(true));
        let of_space = self.room.is_space() && self.thread.is_none();
        let sealed = self.room.encrypted == Some(true);
        if self.catchup.is_some() || !sums || !of_space || sealed {
            return;
        }
        let room = self.room.id.clone();
        let catchup = cx.new(|cx| CatchUp::new(room, cx));
        let drawn = cx.observe(&catchup, |this, _, cx| this.measure_new(cx));
        self.catchup = Some((catchup, drawn));
    }
    /// The reader still may want what is unread summed up.
    pub fn sums_up(&self, cx: &App) -> bool {
        let catchup = self.catchup.as_ref();
        catchup.is_some_and(|(catchup, _)| catchup.read(cx).holds())
    }
}
