//! What the designer shows: the name and who may ask, the short list of fields, the bars above and below.

use super::{Designer, Kind, Said};
use crate::{
    edit::{is_on, list, text},
    model::Named as Entry,
    starters, tools,
};
use gpui::{Context, Div, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_api::Value;
use ows_ui::{
    Named, Paints, Words,
    parts::{column, field, heading, icon_button, main_head, part, quiet, row, symbol},
};
use serde_json::json;

impl Designer {
    pub(super) fn draw_basics(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let name = self.line("/name", Kind::Text, "", window, cx);
        let categories = self
            .about
            .read(cx)
            .categories()
            .iter()
            .filter(|one| one.enabled);
        let categories = categories
            .map(|one| (one.id.clone(), SharedString::from(&one.name)))
            .collect();
        let category = text(&self.design, "/category").to_owned();
        let category = self.choice(
            "at /category",
            &category,
            categories,
            |this, chosen, cx| this.put("/category", chosen, cx),
            cx,
        );
        let departments = self.departments(cx);
        let scope = text(&self.design, "/scopeDepartmentId").to_owned();
        let everywhere = cx.text("approvals.designer.orgWide");
        let place: gpui::AnyElement = if self.id.is_some() {
            let named = departments
                .iter()
                .find(|(id, _)| *id == scope)
                .map(|(_, name)| name.clone());
            div().child(named.unwrap_or(everywhere)).into_any_element()
        } else {
            let choices = std::iter::once((String::new(), everywhere))
                .chain(departments.clone())
                .collect();
            let act = |this: &mut Self, chosen: String, cx: &mut Context<Self>| {
                this.put("/scopeDepartmentId", chosen, cx)
            };
            self.choice("at /scopeDepartmentId", &scope, choices, act, cx)
                .into_any_element()
        };
        let about = self.advanced.then(|| {
            let line = self.line("/description", Kind::Text, "", window, cx);
            field(cx.text("approvals.designer.description"), line, cx)
        });
        let audience = self.draw_audience(&departments, window, cx);
        let body = column()
            .gap(px(14.))
            .child(field(cx.text("approvals.designer.name"), name, cx))
            .children(about)
            .child(
                row()
                    .items_start()
                    .gap(px(24.))
                    .child(field(cx.text("approvals.classification"), category, cx))
                    .child(field(
                        cx.text("approvals.designer.scopeDepartment"),
                        place,
                        cx,
                    )),
            )
            .child(audience);
        part(cx.text("approvals.designer.basics"), None, body, cx)
    }
    fn draw_audience(
        &mut self,
        departments: &[(String, SharedString)],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let paint = cx.paint();
        const KINDS: [(&str, &str); 5] = [
            ("everyone", "approvals.routing.everyone"),
            ("departments", "approvals.routing.departments"),
            ("groups", "approvals.routing.groups"),
            ("roles", "approvals.routing.roles"),
            ("users", "approvals.routing.users"),
        ];
        let kind = text(&self.design, "/submitterAudience/kind").to_owned();
        let choices = KINDS
            .iter()
            .map(|(kind, word)| (kind.to_string(), cx.text(word)))
            .collect();
        let act = |this: &mut Self, kind: String, cx: &mut Context<Self>| {
            this.put("/submitterAudience", json!({ "kind": kind, "ids": [] }), cx);
        };
        let who = self.choice("at /submitterAudience/kind", &kind, choices, act, cx);
        let named = |all: &[Entry]| {
            all.iter()
                .map(|one| (one.id.clone(), SharedString::from(&one.name)))
                .collect::<Vec<_>>()
        };
        let path = "/submitterAudience/ids";
        let members = match kind.as_str() {
            "users" => Some(self.people(path, cx.text("approvals.form.pickPerson"), window, cx)),
            "departments" => Some(self.several(
                path,
                departments,
                cx.text("approvals.form.selectDepartment"),
                cx,
            )),
            "groups" => Some(self.several(
                path,
                &named(&self.groups),
                cx.text("approvals.designer.pickGroup"),
                cx,
            )),
            "roles" => Some(self.several(
                path,
                &named(&self.roles),
                cx.text("approvals.author.noRole"),
                cx,
            )),
            _ => None,
        };
        let below = (kind == "departments").then(|| {
            let path = "/submitterAudience/includeDescendants";
            let on = self.design.pointer(path).and_then(Value::as_bool) != Some(false);
            self.tick(path, cx.text("approvals.routing.sub"), on, cx)
        });
        let nobody = members.is_some() && list(&self.design, path).is_empty();
        column()
            .gap(px(10.))
            .child(field(cx.text("approvals.routing.who"), who, cx))
            .children(members)
            .children(below)
            .children(nobody.then(|| {
                div()
                    .text_color(paint.error)
                    .child(cx.text("approvals.routing.missing"))
            }))
    }

    /// The fields of the quick setup: only their names, and whether they have to be filled in.
    pub(super) fn draw_simple_fields(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let lines = (0..self.fields().len()).map(|at| {
            let path = format!("/formSchema/fields/{at}");
            let kind = cx.text(&format!(
                "approvals.fieldType.{}",
                text(&self.design, &format!("{path}/type"))
            ));
            let label = self.line(&format!("{path}/label"), Kind::Text, "", window, cx);
            let required = self.tick(
                &format!("{path}/required"),
                cx.text("approvals.designer.required"),
                is_on(&self.design, &format!("{path}/required")),
                cx,
            );
            row()
                .items_end()
                .gap(px(16.))
                .child(div().flex_1().child(field(kind, label, cx)))
                .child(div().pb(px(6.)).child(required))
        });
        let lines: Vec<_> = lines.collect();
        part(
            cx.text("approvals.routing.fields"),
            None,
            column().gap(px(12.)).children(lines),
            cx,
        )
    }

    pub(super) fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let mode = if self.advanced {
            "approvals.setup.simple"
        } else {
            "approvals.setup.advanced"
        };
        let step = |name: &'static str,
                    icon: &'static str,
                    word: &str,
                    back: bool,
                    off: bool,
                    cx: &mut Context<Self>| {
            icon_button(name, icon, cx.text(word))
                .disabled(off)
                .on_click(cx.listener(move |this, _, _, cx| this.undo(back, cx)))
                .named(name)
        };
        let title = match text(&self.design, "/name") {
            "" => cx.text("approvals.templates.create"),
            name => starters::say(&self.slug, "name", name, cx).into(),
        };
        main_head(cx)
            .child(
                icon_button(
                    "leave-design",
                    "arrow_back",
                    cx.text("approvals.author.back"),
                )
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Said::Left)))
                .named("leave-design"),
            )
            .child(div().flex_1().min_w_0().child(heading(title)))
            .child(step(
                "undo",
                "undo",
                "approvals.author.undo",
                true,
                self.before.is_empty(),
                cx,
            ))
            .child(step(
                "redo",
                "redo",
                "approvals.author.redo",
                false,
                self.after.is_empty(),
                cx,
            ))
            .child(
                Button::new("assistant")
                    .outline()
                    .icon(symbol("wand_stars"))
                    .label(cx.text("approvals.author.assistant"))
                    .on_click(cx.listener(|this, _, window, cx| tools::assist(this, window, cx)))
                    .named("assistant"),
            )
            .child(
                Button::new("setup")
                    .outline()
                    .label(cx.text(mode))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.advanced = !this.advanced;
                        this.keep(cx);
                        cx.notify();
                    }))
                    .named("setup"),
            )
    }
    pub(super) fn draw_foot(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let whole = self.is_whole();
        let ready = !self.busy && whole && !text(&self.design, "/name").trim().is_empty();
        let word = if self.restored {
            "approvals.chooser.restored"
        } else {
            "approvals.chooser.kept"
        };
        let state = self.is_changed().then(|| quiet(cx.text(word), cx));
        let wrong = (!whole).then(|| {
            div()
                .text_color(paint.error)
                .child(cx.text("approvals.routing.validation"))
        });
        row()
            .flex_none()
            .gap(px(10.))
            .px(px(16.))
            .py(px(10.))
            .border_t_1()
            .border_color(paint.outline_variant)
            .child(
                Button::new("publish")
                    .primary()
                    .label(cx.text("approvals.action.savePublish"))
                    .disabled(!ready)
                    .on_click(cx.listener(|this, _, window, cx| {
                        let view = cx.entity();
                        tools::review(
                            this.input(),
                            this.names(cx),
                            window,
                            cx,
                            move |_, window, cx| {
                                view.update(cx, |this, cx| this.save(true, window, cx));
                            },
                        );
                    }))
                    .named("publish"),
            )
            .child(
                Button::new("save-draft")
                    .outline()
                    .label(cx.text("approvals.action.saveDraft"))
                    .disabled(!ready)
                    .on_click(cx.listener(|this, _, window, cx| this.save(false, window, cx)))
                    .named("save-draft"),
            )
            .child(
                Button::new("simulate")
                    .outline()
                    .icon(symbol("play_arrow"))
                    .label(cx.text("approvals.author.simulation"))
                    .on_click(cx.listener(|this, _, window, cx| tools::simulate(this, window, cx)))
                    .named("simulate"),
            )
            .children(self.is_changed().then(|| {
                Button::new("discard-design")
                    .ghost()
                    .label(cx.text("approvals.chooser.discard"))
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        // It can be taken back with undo.
                        let original = this.original.clone();
                        this.change(cx, |design| *design = original);
                    }))
                    .named("discard-design")
            }))
            .child(column().flex_1().min_w_0().children(state).children(wrong))
    }
}
