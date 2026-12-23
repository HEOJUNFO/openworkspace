//! The frame of the editor: what the flow says about itself on top, the chart with its tools, and one panel beside it.

use super::{Editor, Side, Status, export, sides::drift, test::Test};
use crate::{
    chart::Chart,
    draw::typed,
    flow::{Flow, needs_review},
    model::{schedule::Start, tree::STARTER},
};
use gpui::{
    AnyElement, App, Context, Div, Entity, Render, SharedString, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    menu::{DropdownMenu, PopupMenuItem},
};
use ows_ui::{
    Loaded, Named, Paints, Route, Words, Workspace, open,
    parts::{
        banner, column, failed, icon_button, main_head, menu_item, quiet, row, symbol, waiting,
    },
};
use serde_json::json;

const PANEL: f32 = 400.;

/// The button of the panel that is shown.
fn shown(button: Button, on: bool, cx: &App) -> Button {
    let paint = cx.paint();
    match on {
        true => button
            .bg(paint.primary_container)
            .text_color(paint.on_primary_container),
        false => button,
    }
}

impl Editor {
    /// A strip about the whole flow, with what can be done about it.
    fn strip(icon: &str, text: impl Into<SharedString>, act: Option<Button>, cx: &App) -> Div {
        banner(icon, text, cx).children(act.map(|act| div().flex_none().child(act)))
    }

    fn strips(&mut self, flow: &Flow, cx: &mut Context<Self>) -> Vec<Div> {
        let mut strips = vec![];
        if let Some(problem) = &self.problem {
            strips.push(Self::strip("error", problem.clone(), None, cx).named("problem"));
        }
        if !self.is_editable() {
            let words = [("name", (&flow.owner.name).into())];
            let copy = Button::new("make-copy")
                .outline()
                .small()
                .label(cx.text("flows.editor.copy"))
                .on_click(cx.listener(|this, _, window, cx| this.copy(window, cx)))
                .named("make-copy");
            let said = cx.text_with("flows.editor.readOnly", &words);
            strips.push(Self::strip("visibility", said, Some(copy), cx));
        }
        for (at, newer) in flow.node_upgrades.iter().flatten().enumerate() {
            let latest = newer.latest_version;
            let words = [
                ("name", (&newer.node_name).into()),
                ("pinned", newer.pinned_version.into()),
                ("latest", latest.into()),
            ];
            let upgrade = self.is_editable().then(|| {
                let words = [("latest", latest.into())];
                let pointer = format!("{}/with/nodeVersion", newer.pointer);
                let id = SharedString::from(format!("upgrade {at}"));
                Button::new(id.clone())
                    .outline()
                    .small()
                    .label(cx.text_with("flows.datasync.upgradeVersion", &words))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.put(&pointer, Some(json!(latest)), cx);
                        if let Some(flow) = this.flow.ready_mut() {
                            flow.upgraded(&pointer);
                        }
                    }))
                    .named(id)
            });
            let said = cx.text_with("flows.datasync.newerVersionBanner", &words);
            strips.push(Self::strip("info", said, upgrade, cx));
        }
        let paused = flow.paused.as_ref().map(|paused| paused.reason.clone());
        if let Some(reason) = paused.filter(|reason| reason.contains("paused_schema_drift")) {
            strips.extend(self.drifted(reason, cx));
        }
        strips
    }

    /// The flow stopped because the columns it reads are others now: which, and the way to accept them.
    fn drifted(&mut self, reason: String, cx: &mut Context<Self>) -> Vec<Div> {
        let ask = json!({ "flowId": self.id });
        let known = self
            .fact("automation.datasync.schema.list", ask, cx)
            .ready();
        let known = known.as_ref().and_then(|known| known["schemas"].as_array());
        let title = cx.text("flows.datasync.schemaDriftTitle");
        let mut strips = vec![];
        for (step, said) in known.into_iter().flatten().filter_map(|one| drift(one, cx)) {
            let id = SharedString::from(format!("accept {step}"));
            let accept = self.is_editable().then(|| {
                Button::new(id.clone())
                    .primary()
                    .small()
                    .disabled(self.busy)
                    .label(cx.text("flows.datasync.acceptSchemaResume"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.accept_columns(step.clone(), window, cx);
                    }))
                    .named(id)
            });
            strips.push(Self::strip(
                "warning",
                format!("{title}. {said}"),
                accept,
                cx,
            ));
        }
        if strips.is_empty() {
            strips.push(Self::strip(
                "warning",
                format!("{title}. {reason}"),
                None,
                cx,
            ));
        }
        strips
    }

    fn head(&mut self, flow: &Flow, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let editable = self.is_editable();
        let paused = flow.paused.as_ref().map(|paused| {
            let words = [("reason", (&paused.reason).into())];
            quiet(cx.text_with("flows.editor.paused", &words), cx)
                .min_w_0()
                .truncate()
                .text_color(paint.error)
                .named("paused")
        });
        let restore = |id: &'static str, icon: &str, label: &str, back: bool, any: bool| {
            icon_button(id, icon, cx.text(label))
                .disabled(!editable || !any)
                .on_click(cx.listener(move |this, _, window, cx| this.restore(back, window, cx)))
                .named(id)
        };
        let undo = restore(
            "undo",
            "undo",
            "flows.editor.undo",
            true,
            !self.past.is_empty(),
        );
        let redo = restore(
            "redo",
            "redo",
            "flows.editor.redo",
            false,
            !self.future.is_empty(),
        );
        let errors = self.errors();
        let (icon, said) = match self.status {
            Status::Saving => ("progress_activity", cx.text("flows.editor.saving")),
            Status::Checking => ("progress_activity", cx.text("flows.editor.checking")),
            Status::Failed => ("error", cx.text("flows.editor.notSaved")),
            Status::Saved if errors > 0 => {
                let words = [("count", errors.into())];
                ("error", cx.text_with("flows.editor.problems", &words))
            }
            Status::Saved => ("check_circle", cx.text("flows.editor.checksPass")),
        };
        let adding = self.adding.is_some();
        let status = Button::new("checks")
            .ghost()
            .icon(symbol(icon))
            .disabled(self.status != Status::Saved)
            .label(said)
            .on_click(cx.listener(|this, _, window, cx| this.turn_to(Side::Checks, window, cx)));
        let wrong = self.status == Status::Failed || self.status == Status::Saved && errors > 0;
        let status = if wrong {
            status.text_color(paint.error)
        } else {
            status
        };
        let runs = Button::new("runs")
            .ghost()
            .icon(symbol("history"))
            .label(cx.text("flows.editor.side.activity"))
            .on_click(cx.listener(|this, _, window, cx| this.turn_to(Side::Activity, window, cx)));
        row()
            .flex_none()
            .h(px(56.))
            .px(px(12.))
            .gap(px(6.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .child(back(cx))
            .child(
                typed("flow-name", &self.name)
                    .flex_1()
                    .min_w(px(160.))
                    .max_w(px(420.)),
            )
            // Beside the name they stay where they are while the words about saving and checking change.
            .child(undo)
            .child(redo)
            .children(paused)
            .child(div().flex_1())
            .child(shown(status, self.side == Side::Checks && !adding, cx).named("checks"))
            .child(shown(runs, self.side == Side::Activity && !adding, cx).named("runs"))
            .child(self.more(cx))
    }

    fn more(&self, cx: &mut Context<Self>) -> Div {
        let view = cx.entity().downgrade();
        let editable = self.is_editable();
        let item = {
            let view = view.clone();
            move |id: &'static str,
                  icon: &'static str,
                  label: SharedString,
                  act: fn(&mut Self, &mut Window, &mut Context<Self>)|
                  -> PopupMenuItem {
                let view = view.clone();
                menu_item(id, icon, label).on_click(move |_, window, cx| {
                    view.update(cx, |this, cx| act(this, window, cx)).ok();
                })
            }
        };
        let button = icon_button("more", "more_vert", cx.text("flows.editor.more"));
        let button = button.dropdown_menu(move |menu, _, cx| {
            let menu = menu
                .item(item(
                    "versions",
                    "history",
                    cx.text("flows.editor.versions"),
                    |this, window, cx| this.show(Side::Versions, window, cx),
                ))
                .item(item(
                    "export",
                    "download",
                    cx.text("flows.export.button"),
                    |this, window, cx| {
                        let name = this.flow.ready().map(|flow| flow.name.clone());
                        export(
                            &this.id,
                            &name.unwrap_or_default(),
                            this.revision,
                            window,
                            cx,
                        );
                    },
                ));
            if !editable {
                return menu;
            }
            menu.separator().item(item(
                "trash",
                "delete",
                cx.text("flows.editor.trash"),
                |this, window, cx| this.trash(window, cx),
            ))
        });
        div().child(button).named("more")
    }

    /// A button of the head turns its panel on, and off again.
    fn turn_to(&mut self, side: Side, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.side == side && self.adding.is_none();
        self.show(if shown { Side::Step } else { side }, window, cx);
    }

    fn tools(&mut self, flow: &Flow, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let editable = self.is_editable();
        let zoom = self.chart.read(cx).zoom();
        let chart = &self.chart;
        let act = |id: &'static str,
                   icon: &str,
                   label: &str,
                   act: fn(&mut Chart, &mut Context<Chart>)| {
            let chart: Entity<Chart> = chart.clone();
            icon_button(id, icon, cx.text(label)).on_click(move |_, _, cx| chart.update(cx, act))
        };
        let out = act(
            "zoom-out",
            "zoom_out",
            "flows.editor.zoomOut",
            |chart, cx| {
                chart.zoom_by(-1, cx);
            },
        );
        let into = act("zoom-in", "zoom_in", "flows.editor.zoomIn", |chart, cx| {
            chart.zoom_by(1, cx);
        });
        let fit = act("fit", "fit_screen", "flows.editor.fit", Chart::fit);
        let testing = self.side == Side::Test && self.adding.is_none();
        let test = Button::new("test")
            .outline()
            .icon(symbol("science"))
            .disabled(!editable)
            .label(cx.text("flows.editor.test"))
            .on_click(cx.listener(|this, _, window, cx| this.turn_to(Side::Test, window, cx)));
        // What runs as the organization's own account is turned on by those who may review it.
        let reviewed = flow.service.is_some() || needs_review(&self.definition);
        let allowed = !reviewed || Workspace::of(cx).me.administers();
        let turn = Button::new("turn")
            .disabled(self.busy || !editable || !allowed || !flow.enabled && !self.may_run())
            .loading(self.busy)
            .label(cx.text(if flow.enabled {
                "flows.editor.turnOff"
            } else {
                "flows.editor.turnOn"
            }))
            .on_click(cx.listener(|this, _, window, cx| this.turn(window, cx)));
        let turn = if flow.enabled {
            turn.outline()
        } else {
            turn.primary()
        };
        row()
            .flex_none()
            .h(px(56.))
            .px(px(16.))
            .gap(px(4.))
            .border_t_1()
            .border_color(paint.outline_variant)
            .child(out.disabled(zoom <= 30).named("zoom-out"))
            .child(
                row()
                    .w(px(44.))
                    .justify_center()
                    .text_size(px(12.))
                    .child(format!("{zoom}%"))
                    .named("zoom"),
            )
            .child(into.disabled(zoom >= 150).named("zoom-in"))
            .child(fit.named("fit"))
            .child(div().flex_1())
            .child(shown(test, testing, cx).named("test"))
            .child(div().w(px(4.)))
            .child(turn.named("turn"))
    }

    fn panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if let Some(add) = &self.adding {
            return add.clone().into_any_element();
        }
        let shown = match self.side {
            Side::Step => {
                let agent = self.selected == STARTER && Start::of(&self.definition) == Start::Agent;
                let panel = self.step_panel(window, cx);
                let decided = agent.then(|| self.judgments(cx));
                column().w_full().child(panel).children(decided)
            }
            Side::Checks => self.checks_panel(cx),
            Side::Test => {
                let test: Option<Entity<Test>> = self.test.clone();
                div().w_full().children(test)
            }
            Side::Activity => {
                let title = cx.text("flows.editor.side.activity");
                column()
                    .w_full()
                    .child(
                        div()
                            .p(px(16.))
                            .child(super::step::heading("history", title, cx)),
                    )
                    .children(self.aside.clone())
            }
            Side::Versions => div().w_full().children(self.aside.clone()),
        };
        let name = match self.side {
            Side::Step => format!("panel {}", self.selected),
            side => format!("panel {side:?}"),
        };
        // Its own place for each step: another one begins at its top.
        let shown = div()
            .id(SharedString::from(name))
            // A name that is still typed is written before a menu opens, which would else keep the name before it.
            .capture_any_mouse_down(|_, window, cx| window.blur(cx))
            .size_full()
            .overflow_y_scroll()
            .child(shown);
        div()
            .size_full()
            .child(shown)
            .named("panel")
            .into_any_element()
    }
}

fn back(cx: &App) -> impl IntoElement {
    icon_button("back", "arrow_back", cx.text("flows.editor.back"))
        .on_click(|_, window, cx| open(Route::of(["flows", "mine"]), window, cx))
        .named("back")
}

impl Render for Editor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let flow = match &self.flow {
            Loaded::Waiting => return column().size_full().child(waiting(cx)),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.flow = Loaded::Waiting;
                    this.read(cx);
                });
                return column()
                    .size_full()
                    .child(main_head(cx).child(back(cx)))
                    .child(failed(error, again, cx));
            }
            Loaded::Ready(flow) => flow.clone(),
        };
        self.name_shown(&flow, window, cx);
        let strips = self.strips(&flow, cx);
        let head = self.head(&flow, cx);
        let tools = self.tools(&flow, cx);
        let panel = self.panel(window, cx);
        column()
            .size_full()
            .on_key_down(cx.listener(Self::pressed))
            .children(strips)
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(head)
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .min_h_0()
                                    .child(self.chart.clone())
                                    .named("canvas"),
                            )
                            .child(tools),
                    )
                    .child(
                        div()
                            .flex_none()
                            .w(px(PANEL))
                            .h_full()
                            .border_l_1()
                            .border_color(paint.outline_variant)
                            .child(panel),
                    ),
            )
    }
}
