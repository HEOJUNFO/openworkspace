//! Where events are sent as they happen, and how each sending went.

use super::Page;
use crate::common::*;
use ows_api::workspace::{
    DeliveryList, DeliveryListInput, SubscriptionGet, SubscriptionGetInput, SubscriptionList,
    SubscriptionListInput, SubscriptionTest, SubscriptionTestInput, SubscriptionUpdate,
    SubscriptionUpdateInput, TaskGet, TaskGetInput, delivery_list::Delivery,
    subscription_get::Subscription,
};
use std::{thread, time::Duration};

const PAGE: usize = 50;
/// A sending that is tried out is asked after this often, and this many times.
const PAUSE: Duration = Duration::from_millis(1500);
const TRIES: usize = 20;

fn chip(one: &Subscription, cx: &App) -> AnyElement {
    let tone = match one.state.as_str() {
        "active" => Tone::Good,
        "paused" => Tone::Look,
        _ => Tone::Plain,
    };
    let state = cx.text(&format!("admin.developer.subscription.{}", one.state));
    chip_in(state, tone, cx)
}
fn name(one: &Subscription) -> String {
    let said = one.description.clone().filter(|said| !said.is_empty());
    said.unwrap_or_else(|| one.address.clone())
}
fn owner(one: &Subscription) -> String {
    let app = one.owner.app.as_ref().map(|app| app.name.as_str());
    let names = [Some(one.owner.user.name.as_str()), app];
    names
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Subscription>> {
    let opened = on(cx, |board: &mut Page, one: Subscription, window, cx| {
        open_one(board, one.id, window, cx);
    });
    cx.new(|cx| {
        Records::<Subscription>::new(
            |one| one.id.clone(),
            |api, query| {
                let rows = api.call::<SubscriptionList>(&SubscriptionListInput {
                    kind: Some("subscription".into()),
                    before: query.after.clone(),
                    limit: Some(PAGE as i64),
                    ..Default::default()
                })?;
                let full = rows.len() == PAGE;
                let next = rows.last().map(|last| last.id.clone()).filter(|_| full);
                Ok(Batch { rows, next })
            },
            window,
            cx,
        )
        .column("admin.developer.destination", |one, _| name(one).into())
        .drawn(|one, cx| two(name(one), one.address.clone(), cx))
        .column("admin.developer.owner", |one, _| owner(one).into())
        .wide(180.)
        .column("admin.developer.eventTypes", |one, _| {
            one.types.join(", ").into()
        })
        .column("admin.tasks.state", |one, _| one.state.clone().into())
        .drawn(chip)
        .wide(110.)
        .searched("ui.search", window, cx)
        .opens(move |one, window, cx| opened(one.clone(), window, cx))
        .says("link", "admin.developer.noSubscriptions", None)
    })
}
pub fn open_one(board: &mut Page, id: String, window: &mut Window, cx: &mut Context<Page>) {
    let list = &board.sheet.subscriptions;
    list.update(cx, |list, cx| list.mark(Some(id.clone()), cx));
    board.beside::<One>(id.clone(), window, cx, |window, cx| {
        One::new(id, window, cx)
    });
}

/// A subscription beside the list: whether it is on, and each time something was sent to it.
struct One {
    id: String,
    sent: Entity<Records<Delivery>>,
}
impl One {
    fn new(id: String, window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let subscription = id.clone();
        let sent = cx.new(|cx| {
            Records::<Delivery>::new(
                |one| one.id.clone(),
                move |api, query| {
                    let rows = api.call::<DeliveryList>(&DeliveryListInput {
                        subscription: subscription.clone(),
                        before: query.after.clone(),
                        limit: Some(PAGE as i64),
                    })?;
                    let full = rows.len() == PAGE;
                    let next = rows.last().map(|last| last.id.clone()).filter(|_| full);
                    Ok(Batch { rows, next })
                },
                window,
                cx,
            )
            .column("admin.developer.eventType", |one, _| {
                one.r#type.clone().into()
            })
            .drawn(draw_sent)
            .column("admin.audit.outcome", |one, cx| {
                cx.text(&format!("admin.developer.delivery.{}", one.outcome))
            })
            .drawn(|one, cx| {
                let tone = match one.outcome.as_str() {
                    "delivered" => Tone::Good,
                    "retrying" => Tone::Look,
                    _ => Tone::Bad,
                };
                chip_in(
                    cx.text(&format!("admin.developer.delivery.{}", one.outcome)),
                    tone,
                    cx,
                )
            })
            .wide(100.)
            .says("send", "admin.developer.noDeliveries", None)
        });
        Self { id, sent }
    }
}
fn draw_sent(one: &Delivery, cx: &App) -> AnyElement {
    let status = match one.status {
        Some(status) => format!("HTTP {status}").into(),
        None => cx.text("admin.developer.noStatus"),
    };
    let attempt = cx.text("admin.developer.attempt");
    let mut under = format!(
        "{} \u{b7} {attempt} {} \u{b7} {status}",
        when(Some(one.at), cx),
        one.attempt
    );
    if one.test == Some(true) {
        under = format!("{} \u{b7} {under}", cx.text("admin.developer.testDelivery"));
    }
    if let Some(at) = one.retry_at {
        let next = with(
            "admin.developer.retryAt",
            "time",
            when(Some(at), cx).to_string(),
            cx,
        );
        under = format!("{under} \u{b7} {next}");
    }
    let mut cell = column().child(two(one.r#type.clone(), under, cx));
    if let Some(error) = &one.error {
        cell = cell.child(quiet(error.clone(), cx).truncate());
    }
    cell.into_any_element()
}
impl Sheet for One {
    type Read = Subscription;
    const FOLLOWS: &'static [&'static str] = &["workspace.subscription"];

    fn read(&self, _: &Route, _: &App) -> Reading<Subscription> {
        let input = SubscriptionGetInput {
            id: self.id.clone(),
        };
        reading(move |api| api.call::<SubscriptionGet>(&input))
    }
    fn title(&self, one: Option<&Subscription>, _: &App) -> SharedString {
        one.map(name).unwrap_or_default().into()
    }
    fn draw(
        board: &Board<Self>,
        one: &Subscription,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut acts = vec![];
        if one.kind == "subscription" {
            let (id, label, to) = match one.state.as_str() {
                "active" => ("pause", "admin.developer.pause", "paused"),
                _ => ("resume", "admin.developer.resume", "active"),
            };
            if one.state != "ended" {
                let press = press(id, label, cx).disabled(board.busy);
                let press = press.on_click(cx.listener(move |board, _, window, cx| {
                    turn(board, to, window, cx);
                }));
                acts.push(press.into_any_element());
            }
            let press = press("test", "admin.developer.sendTest", cx).disabled(board.busy);
            let press = press.on_click(cx.listener(|board, _, window, cx| test(board, window, cx)));
            acts.push(press.into_any_element());
        }
        let head = column()
            .items_start()
            .gap(px(6.))
            .px(px(16.))
            .pt(px(10.))
            .child(chip(one, cx))
            .children(
                one.paused
                    .as_ref()
                    .map(|paused| words(paused.message.clone())),
            )
            .child(quiet(one.address.clone(), cx))
            .child(quiet(one.types.join(", "), cx))
            .child(row().flex_wrap().gap_2().children(acts))
            .children(
                board
                    .busy
                    .then(|| quiet(cx.text("admin.developer.testPending"), cx)),
            );
        filling(vec![head.into_any_element()], board.sheet.sent.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.sent.update(cx, |list, cx| list.again(cx));
    }
}
fn turn(
    board: &mut Board<One>,
    to: &'static str,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let input = SubscriptionUpdateInput {
        id: board.sheet.id.clone(),
        state: Some(to.into()),
        ..Default::default()
    };
    board.act("ui.saved", window, cx, move |api| {
        api.call::<SubscriptionUpdate>(&input)
    });
}
/// Sends an event that is only a test, and says how it went once that is known.
fn test(board: &mut Board<One>, window: &mut Window, cx: &mut Context<Board<One>>) {
    let input = SubscriptionTestInput {
        id: board.sheet.id.clone(),
        ..Default::default()
    };
    let is_over = |state: &str| matches!(state, "done" | "failed" | "cancelled");
    let arrived = |output: Option<&Value>| {
        let delivered = output.and_then(|output| output.get("delivered"));
        delivered.and_then(Value::as_bool) == Some(true)
    };
    let work = move |api: &Api| {
        let asked = api.call::<SubscriptionTest>(&input)?;
        let (mut over, mut done) = (is_over(&asked.state), arrived(asked.output.as_ref()));
        for _ in 0..TRIES {
            if over {
                break;
            }
            thread::sleep(PAUSE);
            let task = api.call::<TaskGet>(&TaskGetInput {
                id: asked.id.clone(),
            })?;
            (over, done) = (is_over(&task.state), arrived(task.output.as_ref()));
        }
        Ok((over, done))
    };
    board.act_then(window, cx, work, |_, how, window, cx| {
        let said = match how {
            (_, true) => "admin.developer.testDelivered",
            (true, _) => "admin.developer.testFailed",
            _ => "admin.developer.testPending",
        };
        toast(cx.text(said), window, cx);
    });
}
