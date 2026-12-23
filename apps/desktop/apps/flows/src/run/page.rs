//! The page of one run: its flow as a chart with what became of each step, and the step that is looked at.

use super::{Moved, Watched, faces};
use crate::{
    chart::{Act, Chart},
    flow::{Flow, Plain},
    model::tree::read,
};
use gpui::{Context, Entity, Render, SharedString, Subscription, Window, div, prelude::*, px};
use gpui_component::button::{Button, ButtonVariants};
use ows_api::automation::FlowGet;
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, Words, open,
    parts::{column, failed, heading, icon_button, main_head, row, symbol, waiting},
};
use serde_json::{Value, json};

/// `#/flows/r/<run>`: a run on a page of its own.
pub struct RunPage {
    watched: Entity<Watched>,
    chart: Entity<Chart>,
    flow: Option<Flow>,
    /// The definition the run used, once it is read.
    definition: Option<Value>,
    _subscriptions: Vec<Subscription>,
}
impl RunPage {
    pub fn new(id: &str, cx: &mut Context<Self>) -> Self {
        let watched = cx.new(|cx| Watched::new(id, cx));
        let chart = cx.new(Chart::new);
        let subscriptions = vec![
            cx.subscribe(&watched, |this, _, _: &Moved, cx| this.moved(cx)),
            cx.subscribe(&chart, |this, _, act, cx| {
                if let Act::Select(pointer) = act {
                    this.look(Some(pointer.clone()), cx);
                }
            }),
        ];
        Self {
            watched,
            chart,
            flow: None,
            definition: None,
            _subscriptions: subscriptions,
        }
    }
    fn look(&mut self, pointer: Option<String>, cx: &mut Context<Self>) {
        self.chart
            .update(cx, |chart, cx| chart.select(pointer.clone(), cx));
        self.watched.update(cx, |watched, cx| {
            watched.selected = pointer;
            cx.notify();
        });
        cx.notify();
    }
    fn moved(&mut self, cx: &mut Context<Self>) {
        let Some(run) = self.watched.read(cx).run.ready().cloned() else {
            return cx.notify();
        };
        if self.definition.is_none() {
            self.definition = Some(Value::Null);
            let input = json!({ "id": run.flow, "revision": run.revision });
            cx.call::<Plain<FlowGet>>(input, |this, answer, cx| {
                if let Some(flow) = answer.ok().and_then(Flow::read) {
                    let nodes = read(&flow.definition);
                    this.watched.update(cx, |watched, _| watched.nodes = nodes);
                    this.definition = Some(flow.definition);
                    this.moved(cx);
                }
            });
            cx.call::<Plain<FlowGet>>(json!({ "id": run.flow }), |this, answer, cx| {
                this.flow = answer.ok().and_then(Flow::read);
                cx.notify();
            });
        }
        if let Some(definition) = self.definition.clone().filter(Value::is_object) {
            let faces = faces(&run, &self.watched.read(cx).nodes, cx);
            self.chart
                .update(cx, |chart, cx| chart.show(&definition, faces, cx));
        }
        if let Some(next) = self.watched.update(cx, |watched, _| watched.next()) {
            self.look(Some(next), cx);
        }
        cx.notify();
    }
}

impl Render for RunPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let back = icon_button("back", "arrow_back", cx.text("flows.nav.activity"))
            .on_click(|_, window, cx| open(Route::of(["flows", "activity"]), window, cx));
        match &self.watched.read(cx).run {
            Loaded::Waiting => return div().size_full().child(waiting(cx)),
            Loaded::Failed(error) => {
                let error = error.clone();
                let again = cx.listener(|this, _, _, cx| {
                    this.watched.update(cx, |watched, cx| watched.read(cx));
                });
                return column()
                    .size_full()
                    .child(main_head(cx).child(back))
                    .child(failed(&error, again, cx));
            }
            Loaded::Ready(_) => {}
        }
        let watched = self
            .watched
            .read(cx)
            .run
            .ready()
            .cloned()
            .unwrap_or_default();
        let name = self
            .flow
            .as_ref()
            .map(|flow| flow.name.clone())
            .or(watched.name);
        let name = name.map_or_else(|| cx.text("flows.run.title"), SharedString::from);
        let flow = self.flow.clone();
        let (summary, detail) = self.watched.update(cx, |watched, cx| {
            (watched.summary(flow.as_ref(), cx), watched.detail(cx))
        });
        let route = flow.map(|flow| Route::of(["flows", "f", &flow.id]));
        let trace = Route::of(["flows", "traces"]).with("run", watched.id);
        column()
            .size_full()
            .child(
                main_head(cx)
                    .child(back.named("back"))
                    .child(heading(name))
                    .child(div().flex_1())
                    .child(
                        Button::new("open-trace")
                            .ghost()
                            .icon(symbol("route"))
                            .label(cx.text("flows.nav.traces"))
                            .on_click(move |_, window, cx| open(trace.clone(), window, cx))
                            .named("open-trace"),
                    )
                    .children(route.map(|route| {
                        Button::new("open-flow")
                            .outline()
                            .label(cx.text("flows.run.openFlow"))
                            .on_click(move |_, window, cx| open(route.clone(), window, cx))
                            .named("open-flow")
                    })),
            )
            .child(
                div()
                    .px(px(16.))
                    .py(px(10.))
                    .border_b_1()
                    .border_color(paint.outline_variant)
                    .children(summary),
            )
            .child(
                row()
                    .items_stretch()
                    .flex_1()
                    .min_h_0()
                    .child(div().flex_1().min_w_0().h_full().child(self.chart.clone()))
                    .child(
                        div()
                            .w(px(400.))
                            .flex_none()
                            .h_full()
                            .border_l_1()
                            .border_color(paint.outline_variant)
                            .child(
                                div()
                                    .id("details")
                                    .size_full()
                                    .overflow_y_scroll()
                                    .p(px(16.))
                                    .child(detail),
                            )
                            .named("detail"),
                    ),
            )
    }
}
