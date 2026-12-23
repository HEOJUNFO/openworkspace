//! The forms a person has: which ones the side shows, the way to start one, and the list.

use crate::{Forms, place, place_of, start::color};
use gpui::{
    AnyElement, App, Context, Div, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    Role, SharedString, StatefulInteractiveElement, Styled, Window, div, px, uniform_list,
};
use gpui_component::{
    input::Input,
    menu::{ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem},
};
use ows_api::forms::form_list::Form;
use ows_ui::{
    Loaded, Named, Paints, Route, When, Words,
    parts::{
        chip, column, count, empty, failed, heading, icon_button, main_head, menu_item, quiet, row,
        side, side_head, side_row, side_section, symbol, waiting_rows,
    },
    workspace::open_in_browser,
};

/// The views of the side, by what the person may do and by how far the form is.
const ROLES: [(&str, &str); 4] = [
    ("all", "list_alt"),
    ("editor", "edit"),
    ("reader", "inbox"),
    ("respondent", "edit_note"),
];
const STATES: [(&str, &str); 3] = [
    ("draft", "draft"),
    ("published", "public"),
    ("closed", "lock"),
];
/// The height of a line: a list draws only the lines that are seen.
const LINE: f32 = 56.;

fn belongs(form: &Form, view: &str) -> bool {
    match view {
        "all" => true,
        "draft" | "published" | "closed" => form.status == view,
        role => form.role == role,
    }
}
fn has_words(form: &Form, words: &str) -> bool {
    let about = form.description.as_deref().unwrap_or_default();
    form.title.to_lowercase().contains(words) || about.to_lowercase().contains(words)
}

impl Forms {
    fn listed(&self, cx: &App) -> Vec<Form> {
        let words = self.search.read(cx).value().trim().to_lowercase();
        let forms = self.forms.ready().into_iter().flatten();
        forms
            .filter(|form| belongs(form, self.view) && has_words(form, &words))
            .cloned()
            .collect()
    }

    pub(crate) fn draw_home(&self, cx: &mut Context<Self>) -> AnyElement {
        let title = cx.text(&format!("forms.view.{}", self.view));
        let head = main_head(cx)
            .child(div().flex_1().min_w_0().child(heading(title)))
            .child(
                place(
                    "search",
                    Input::new(&self.search)
                        .cleanable(true)
                        .prefix(symbol("search").size(px(18.))),
                )
                .w(px(240.)),
            );
        let searches = !self.search.read(cx).value().trim().is_empty();
        let start = (self.view == "all" && !searches).then(|| self.draw_start(cx));
        row()
            .size_full()
            .items_stretch()
            .child(self.draw_side(cx))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .bg(cx.paint().surface)
                    .child(head)
                    .children(start)
                    .child(div().flex_1().min_h_0().child(self.draw_list(searches, cx))),
            )
            .into_any_element()
    }

    fn draw_side(&self, cx: &mut Context<Self>) -> Div {
        side(cx)
            .child(side_head(cx.text("forms.name"), div()))
            .children(ROLES.map(|view| self.draw_view(view, cx)))
            .child(side_section(cx.text("forms.states")))
            .children(STATES.map(|view| self.draw_view(view, cx)))
    }

    fn draw_view(&self, (view, icon): (&'static str, &str), cx: &mut Context<Self>) -> AnyElement {
        let open = self.view == view;
        let forms = self.forms.ready().into_iter().flatten();
        // What waits to be filled in is worth a number; the rest is only where it is.
        let waits = match view {
            "respondent" => forms
                .filter(|form| belongs(form, view) && form.status == "published")
                .count(),
            _ => 0,
        };
        side_row(view, open, cx)
            .child(symbol(icon).size(px(18.)))
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .child(cx.text(&format!("forms.view.{view}"))),
            )
            .children(count(waits, cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.view = view;
                cx.notify();
            }))
            .named(format!("view {view}"))
            .into_any_element()
    }

    fn draw_list(&self, searches: bool, cx: &mut Context<Self>) -> AnyElement {
        match &self.forms {
            Loaded::Waiting => return waiting_rows(8).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.forms = Loaded::Waiting;
                    this.read(cx);
                    cx.notify();
                });
                return failed(error, retry, cx).into_any_element();
            }
            Loaded::Ready(_) => {}
        }
        let forms = self.listed(cx);
        if forms.is_empty() {
            let (title, lead) = if searches {
                ("forms.noneFound", "forms.noneFoundLead")
            } else {
                ("forms.none", "forms.noneLead")
            };
            return empty("list_alt", cx.text(title), Some(cx.text(lead)), cx)
                .named("empty")
                .into_any_element();
        }
        let lines = forms.len();
        uniform_list(
            "forms",
            lines,
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|at| this.draw_line(&forms[at], cx))
                    .collect::<Vec<_>>()
            }),
        )
        .size_full()
        .on_key_down(|event: &KeyDownEvent, window, cx| {
            match event.keystroke.key.as_str() {
                "down" => window.focus_next(cx),
                "up" => window.focus_prev(cx),
                _ => return,
            }
            cx.stop_propagation();
        })
        .into_any_element()
    }

    fn draw_line(&self, form: &Form, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let accent = color(form.theme_accent_color.clone()).unwrap_or(paint.primary);
        let (ground, ink) = match form.status.as_str() {
            "published" => (paint.primary_container, paint.on_primary_container),
            "closed" => (paint.surface_container_high, paint.on_surface_variant),
            _ => (paint.surface_container_high, paint.on_surface_variant),
        };
        let answers = form
            .response_count
            .map(|count| cx.text_with("forms.answers", &[("count", count.into())]));
        let about = form
            .description
            .clone()
            .filter(|about| !about.trim().is_empty())
            .unwrap_or_else(|| cx.text(&format!("forms.role.{}", form.role)).to_string());
        let (this, menu_of) = (cx.entity(), form.clone());
        let (that, context_of) = (this.clone(), form.clone());
        let more = div().named(format!("more {}", form.title)).child(
            icon_button("more", "more_vert", cx.text("forms.more"))
                .dropdown_menu(move |menu, _, cx| menu_of_form(menu, &this, &menu_of, cx)),
        );
        let opened = form.clone();
        row()
            .id(SharedString::from(form.id.clone()))
            .role(Role::Button)
            .aria_label(form.title.clone())
            .tab_index(0)
            .relative()
            .h(px(LINE))
            .w_full()
            .px(px(20.))
            .gap(px(12.))
            .border_b_1()
            .border_color(paint.outline_variant.opacity(0.6))
            .cursor_pointer()
            .hover(|line| line.bg(paint.surface_container))
            .focus_visible(|line| line.bg(paint.surface_container_high))
            .child(
                row()
                    .flex_none()
                    .justify_center()
                    .size(px(32.))
                    .rounded(px(8.))
                    .bg(accent.opacity(0.16))
                    .child(symbol("list_alt").size(px(20.)).text_color(accent)),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .gap(px(8.))
                            .child(div().truncate().child(form.title.clone()))
                            .children(form.quiz_enabled.then(|| {
                                chip(
                                    cx.text("forms.quiz"),
                                    paint.tertiary_container,
                                    paint.on_surface,
                                )
                            })),
                    )
                    .child(div().truncate().child(quiet(about, cx))),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(110.))
                    .children(answers.map(|answers| quiet(answers, cx))),
            )
            .child(row().flex_none().w(px(90.)).child(chip(
                cx.text(&format!("forms.status.{}", form.status)),
                ground,
                ink,
            )))
            .child(
                div()
                    .flex_none()
                    .w(px(100.))
                    .child(quiet(cx.clock().short(form.updated_at), cx)),
            )
            // The menu is its own: a click on it does not open the form behind it.
            .child(div().flex_none().occlude().child(more))
            .on_click(cx.listener(move |this, _, window, cx| this.open(&opened, window, cx)))
            .context_menu(move |menu, _, cx| menu_of_form(menu, &that, &context_of, cx))
            .named(format!("form {}", form.title))
            .into_any_element()
    }
}

/// What can be done with a form, by what the person may do.
fn menu_of_form(
    menu: PopupMenu,
    forms: &gpui::Entity<Forms>,
    form: &Form,
    cx: &mut App,
) -> PopupMenu {
    let edits = form.role == "editor";
    let act = |item: PopupMenuItem,
               act: fn(&mut Forms, &Form, &mut Window, &mut Context<Forms>)| {
        let (forms, form) = (forms.clone(), form.clone());
        item.on_click(move |_, window, cx| {
            forms.update(cx, |forms, cx| act(forms, &form, window, cx));
        })
    };
    let to = |item: PopupMenuItem, route: Route| {
        item.on_click(move |_, window, cx| ows_ui::open(route.clone(), window, cx))
    };
    let mut fill = Route::of(["forms", &form.id]);
    fill.path.push("respond".into());
    let mut menu = menu.item(
        menu_item(
            "open-form",
            if edits { "edit" } else { "open_in_new" },
            cx.text("forms.open"),
        )
        .on_click({
            let route = place_of(form);
            move |_, window, cx| ows_ui::open(route.clone(), window, cx)
        }),
    );
    if form.role != "respondent" {
        menu = menu.item(to(
            menu_item("fill-form", "edit_note", cx.text("forms.fill")),
            fill,
        ));
    }
    if form.status == "published" {
        menu = menu.item(act(
            menu_item("copy-link", "link", cx.text("forms.copyLink")),
            |forms, form, window, cx| forms.copy_link(form, window, cx),
        ));
    }
    if edits {
        menu = menu
            .separator()
            .item(act(
                menu_item("publish-form", "send", cx.text("forms.publishAndShare")),
                Forms::publish,
            ))
            .item(act(
                menu_item("rename-form", "edit", cx.text("forms.rename")),
                Forms::rename,
            ));
    }
    if let Some(base) = form
        .base_file_id
        .as_ref()
        .filter(|_| form.role != "respondent")
    {
        menu = menu.item(to(
            menu_item("open-table", "dataset", cx.text("forms.table")),
            Route::of(["file", base]),
        ));
    }
    let route = place_of(form);
    menu = menu.item(
        menu_item("open-browser", "public", cx.text("forms.browser"))
            .on_click(move |_, _, cx| open_in_browser(&route, cx)),
    );
    if edits {
        menu = menu.separator().item(act(
            menu_item("delete-form", "delete", cx.text("forms.delete")),
            Forms::delete,
        ));
    }
    menu
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_shows_what_belongs_there() {
        let form = Form {
            title: "Lunch orders".into(),
            description: Some("For Friday".into()),
            role: "editor".into(),
            status: "draft".into(),
            ..Default::default()
        };
        let shown = |view| belongs(&form, view);
        assert!(shown("all") && shown("editor") && shown("draft"));
        assert!(!shown("respondent") && !shown("published"));
        assert!(has_words(&form, "friday") && has_words(&form, "lunch") && has_words(&form, ""));
        assert!(!has_words(&form, "dinner"));
    }
}
