//! The panel of the chosen step: what it is, where it stands, and what it needs. A step that calls a capability has a
//! file of its own.

use super::{
    Editor,
    fields::{hint, labeled, link, of_reference, reference},
    text::{Kind as Written, Line},
};
use crate::{
    choose::{Offer, choose},
    model::{
        tree::{self, Filter, Kind, Node, Path, STARTER, Slot},
        variables::types,
    },
    words,
};
use gpui::{App, Context, Div, FontWeight, SharedString, Window, div, prelude::*, px};
use ows_ui::{
    Named, Paints, Words,
    parts::{column, icon_button, quiet, row, symbol},
};
use serde_json::json;

/// Every place a step may stand, with the way there. Its own places before and after it are left out.
fn places(nodes: &[Node], moved: &Node, cx: &App) -> Vec<Offer> {
    fn visit(
        nodes: &[Node],
        sequence: &str,
        way: &str,
        moved: &Node,
        own: &Slot,
        offers: &mut Vec<Offer>,
        cx: &App,
    ) {
        for index in 0..=nodes.len() {
            let same = sequence == own.sequence;
            if same && (index == own.index || index == own.index + 1) {
                continue;
            }
            let label = match nodes.get(index) {
                Some(node) => {
                    let words = [("name", node.name.clone().into())];
                    cx.text_with("flows.panel.before", &words)
                }
                None => cx.text("flows.panel.atEnd"),
            };
            offers.push(Offer::new(format!("{sequence}#{index}"), label).line(way.to_owned()));
        }
        for node in nodes.iter().filter(|node| node.pointer != moved.pointer) {
            for (at, (sequence, steps)) in node.inside().into_iter().enumerate() {
                let part = match &node.kind {
                    Kind::Branch(_, paths) => Some(paths[at].label.clone()),
                    Kind::Try(..) if at == 0 => Some(cx.text("flows.chart.tryBody").to_string()),
                    Kind::Try(..) => Some(cx.text("flows.chart.catchBody").to_string()),
                    _ => None,
                };
                let part = part.map(|part| format!(" / {part}")).unwrap_or_default();
                let way = format!("{way} / {}{part}", node.name);
                visit(steps, &sequence, &way, moved, own, offers, cx);
            }
        }
    }
    let own = tree::slot(&moved.pointer);
    let mut offers = vec![];
    let way = cx.text("flows.chart.steps");
    visit(nodes, tree::ROOT, &way, moved, &own, &mut offers, cx);
    offers
}

impl Editor {
    pub(super) fn step_panel(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let panel = column().w_full().gap(px(16.)).p(px(16.));
        let panel = if self.selected == STARTER {
            let icon = words::starter_icon(&self.definition);
            let head = heading(icon, cx.text("flows.chart.starter"), cx);
            panel.child(head).child(self.starter_panel(window, cx))
        } else if let Some(node) = self.node().cloned() {
            panel
                .child(self.step_head(&node, cx))
                .child(self.step_form(&node, window, cx))
        } else {
            panel.child(quiet(cx.text("flows.panel.choose"), cx))
        };
        self.sweep();
        panel
    }

    fn step_head(&mut self, node: &Node, cx: &mut Context<Self>) -> Div {
        let head = heading(words::node_icon(node), words::node_title(node, cx), cx);
        let problem = self
            .findings
            .iter()
            .flatten()
            .find(|finding| finding.error && finding.pointer == node.pointer);
        let problem = problem.map(|finding| {
            super::fields::wrong(format!("{} {}", finding.message, finding.fix), cx)
        });
        let head = column().w_full().gap(px(8.)).child(head).children(problem);
        if !self.is_editable() {
            return head;
        }
        let own = tree::slot(&node.pointer);
        let button =
            |id: &'static str, icon: &str, label: &str| icon_button(id, icon, cx.text(label));
        let up = button("move-up", "arrow_upward", "flows.panel.moveUp");
        let down = button("move-down", "arrow_downward", "flows.panel.moveDown");
        let copy = button("copy-step", "content_copy", "flows.more.copyStep");
        let remove = button("remove-step", "delete", "flows.panel.remove");
        let step = |by: usize, up: bool| {
            let (pointer, own) = (node.pointer.clone(), own.clone());
            move |this: &mut Self,
                  _: &gpui::ClickEvent,
                  window: &mut Window,
                  cx: &mut Context<Self>| {
                let index = if up {
                    own.index.checked_sub(by)
                } else {
                    Some(own.index + by)
                };
                if let Some(index) = index {
                    let sequence = own.sequence.clone();
                    this.shift(&pointer, &Slot { sequence, index }, window, cx);
                }
            }
        };
        let offers = places(&self.nodes, node, cx);
        let view = cx.entity();
        let pointer = node.pointer.clone();
        let place = link("move-to", "drive_file_move", cx.text("flows.panel.moveTo"));
        let place = place.on_click(move |_, window, cx| {
            let (view, pointer) = (view.clone(), pointer.clone());
            let chosen = move |place: String, window: &mut Window, cx: &mut App| {
                let Some((sequence, index)) = place.rsplit_once('#') else {
                    return;
                };
                let slot = Slot {
                    sequence: sequence.to_owned(),
                    index: index.parse().unwrap_or_default(),
                };
                view.update(cx, |this, cx| this.shift(&pointer, &slot, window, cx));
            };
            let title = cx.text("flows.panel.moveTo");
            let hint = cx.text("flows.add.search");
            choose(title, hint, offers.clone(), chosen, window, cx);
        });
        let (copied, removed) = (node.pointer.clone(), node.pointer.clone());
        head.child(
            row()
                .gap(px(2.))
                .child(place.named("move-to"))
                .child(div().flex_1())
                .child(up.on_click(cx.listener(step(1, true))).named("move-up"))
                .child(
                    down.on_click(cx.listener(step(2, false)))
                        .named("move-down"),
                )
                .child(
                    copy.on_click(cx.listener(move |this, _, window, cx| {
                        this.duplicate(&copied, window, cx);
                    }))
                    .named("copy-step"),
                )
                .child(
                    remove
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.remove(&removed, window, cx);
                        }))
                        .named("remove-step"),
                ),
        )
    }

    fn step_form(&mut self, node: &Node, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let at = |key: &str| format!("{}/{key}", node.pointer);
        let form = column().w_full().gap(px(16.));
        match &node.kind {
            Kind::Call(function) => self.call_panel(node, function, window, cx),
            Kind::Branch(_, paths) => {
                let form = form.child(div().child(cx.text("flows.panel.checkIfLead")));
                self.paths(form, node, paths, window, cx)
            }
            Kind::Loop(_) => {
                let place = at("for/in");
                let value = self.at(&place);
                let over = match reference(&value) {
                    Some(over) => self.chip(&place, &over, cx, {
                        let place = place.clone();
                        move |this, _, cx| {
                            this.put(&place, Some(super::faces::NO_LIST.into()), cx);
                        }
                    }),
                    None => {
                        let lists = self.variables.iter();
                        let lists = lists.filter(|one| types(&one.schema).contains(&"array"));
                        let lists = lists.cloned().collect();
                        let write = place.clone();
                        let choice = self.choice_of(&place, lists, false, cx, {
                            move |this, one, _, cx| {
                                this.put(&write, Some(of_reference(&one)), cx);
                            }
                        });
                        div().children(choice)
                    }
                };
                form.child(div().child(cx.text("flows.panel.loopLead")))
                    .child(
                        labeled(cx.text("flows.panel.loopOver"), over, cx)
                            .children(self.problem_at(&place, cx)),
                    )
            }
            Kind::Set => match Filter::of(&node.task) {
                Some(filter) => self.filter(&node.pointer, &filter, window, cx),
                None => {
                    let open = json!({ "type": "object", "additionalProperties": {} });
                    form.child(self.object(&at("set"), None, &open, true, window, cx))
                }
            },
            Kind::Wait => {
                let place = at("wait");
                let write = place.clone();
                let length = self.length(&place, window, cx, move |this, text, cx| {
                    this.put(&write, Some(text.into()), cx);
                });
                form.child(div().child(cx.text("flows.panel.waitLead")))
                    .child(
                        labeled(cx.text("flows.panel.waitFor"), length, cx)
                            .children(self.problem_at(&place, cx)),
                    )
            }
            Kind::Listen(event) => {
                let form = form.child(div().child(cx.text("flows.panel.listenLead")));
                self.listening(form, node, event.as_deref(), window, cx)
            }
            Kind::Try(..) => form.child(div().child(cx.text("flows.panel.tryLead"))),
            Kind::Group(_) | Kind::Raise | Kind::Unknown(_) => {
                let task = serde_json::to_string_pretty(&node.task).unwrap_or_default();
                form.child(crate::draw::code(task, cx))
            }
        }
    }

    /// The paths of a choice, each with its name and its condition. The last is taken when none before it is.
    fn paths(
        &mut self,
        mut form: Div,
        node: &Node,
        paths: &[Path],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        let editable = self.is_editable();
        for (index, path) in paths.iter().enumerate() {
            // The task of a path is the one that holds its steps.
            let task = path.sequence.trim_end_matches("/do").to_owned();
            let key = format!("label {}", path.name);
            let line = Line::new(&key, Written::Plain, path.label.clone().into());
            let name = self.plain(line, window, cx, move |this, label, cx| {
                this.put(&format!("{task}/metadata/label"), Some(label.into()), cx);
            });
            let mut card = column()
                .w_full()
                .gap(px(12.))
                .p(px(12.))
                .rounded(px(12.))
                .border_1()
                .border_color(paint.outline_variant)
                .child(labeled(cx.text("flows.panel.pathName"), name, cx));
            card = match &path.when {
                Some(when) => {
                    let words = [("name", path.label.clone().into())];
                    let label = cx.text_with("flows.panel.pathCondition", &words);
                    let (pointer, name) = (node.pointer.clone(), path.name.clone());
                    let key = format!("when {}", path.name);
                    let rules = self.condition(
                        &key,
                        when,
                        move |this, when, cx| {
                            let what = format!("{pointer} {name}");
                            this.change(
                                &what,
                                |definition| {
                                    tree::set_condition(definition, &pointer, &name, &when);
                                },
                                cx,
                            );
                        },
                        window,
                        cx,
                    );
                    card.child(labeled(label, rules, cx))
                }
                None => card.child(hint(cx.text("flows.panel.otherwise"), cx)),
            };
            if editable && paths.len() > 2 && path.when.is_some() {
                let (pointer, name) = (node.pointer.clone(), path.name.clone());
                let id = format!("remove-path {}", path.name);
                let remove = link(id.clone(), "delete", cx.text("flows.panel.removePath"));
                let remove = remove.on_click(cx.listener(move |this, _, _, cx| {
                    this.change(
                        "",
                        |definition| _ = tree::remove_path(definition, &pointer, &name),
                        cx,
                    );
                }));
                card = card.child(row().child(remove.named(id)));
            }
            form = form.child(card);
            if editable && index + 2 == paths.len() {
                let pointer = node.pointer.clone();
                let label = cx.text("flows.panel.newPath");
                let add = link("add-path", "add", cx.text("flows.panel.addPath"));
                let add = add.on_click(cx.listener(move |this, _, _, cx| {
                    this.change(
                        "",
                        |definition| _ = tree::add_path(definition, &pointer, &label),
                        cx,
                    );
                }));
                form = form.child(row().child(add.named("add-path")));
            }
        }
        form
    }

    fn listening(
        &mut self,
        form: Div,
        node: &Node,
        event: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let editable = self.is_editable();
        let pointer = node.pointer.clone();
        let name = match event {
            None | Some("") => cx.text("flows.panel.listenChoose"),
            Some(kind) => {
                let known = self.catalog.read(cx).event(kind).cloned();
                let said = known.as_ref().map(|known| known.description.as_str());
                words::of_event(kind, said, cx)
            }
        };
        let which = if editable {
            let choose = link("listen-event", "notifications", name);
            let choose = choose.on_click(cx.listener(move |this, _, window, cx| {
                let pointer = pointer.clone();
                this.choose_event(window, cx, move |this, event, cx| {
                    let listen = json!({ "to": { "one": { "with": { "type": event } } } });
                    this.put(&format!("{pointer}/listen"), Some(listen), cx);
                });
            }));
            row().child(choose.named("listen-event"))
        } else {
            div().child(name)
        };
        let after = format!("{}/timeout/after", node.pointer);
        let own = !self.at(&after).is_null();
        let timeout = format!("{}/timeout", node.pointer);
        let label = cx.text("flows.panel.customTimeout");
        let limited = self.tick("own-limit", label, own, cx, move |this, on, cx| {
            let mut kept = this.at(&timeout);
            if on {
                if !kept.is_object() {
                    kept = json!({});
                }
                kept["after"] = "P1D".into();
            }
            this.put(&timeout, on.then_some(kept), cx);
        });
        let form = form
            .child(
                labeled(cx.text("flows.panel.listenEvent"), which, cx)
                    .children(self.problem_at(&format!("{}/listen", node.pointer), cx)),
            )
            .child(limited);
        let form = if own {
            let write = after.clone();
            let length = self.length(&after, window, cx, move |this, text, cx| {
                this.put(&write, Some(text.into()), cx);
            });
            form.child(labeled(cx.text("flows.panel.listenTimeout"), length, cx))
        } else {
            form.child(hint(cx.text("flows.step.defaultLimit"), cx))
        };
        form.child(hint(cx.text("flows.panel.listenTimeoutHint"), cx))
            .children(self.problem_at(&format!("{}/timeout", node.pointer), cx))
    }
}

pub fn heading(icon: &str, title: impl Into<SharedString>, cx: &App) -> Div {
    let paint = cx.paint();
    row()
        .w_full()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(36.))
                .rounded(px(10.))
                .bg(paint.primary_container)
                .text_color(paint.on_primary_container)
                .child(symbol(icon).size(px(20.))),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .child(title.into()),
        )
}
