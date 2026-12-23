//! The list on the left, and the head over the content.

use crate::{Contacts, Place};
use gpui::{AnyElement, App, Context, Div, IntoElement, SharedString, div, prelude::*, px};
use gpui_component::{menu::DropdownMenu, scroll::ScrollableElement};
use ows_api::contacts::label_list::Label as Label2;
use ows_ui::{
    Named, Paints, Words,
    parts::{
        column, count, heading, icon_button, main_head, menu_item, row, side, side_button,
        side_head, side_row, side_section, symbol,
    },
};

impl Contacts {
    pub(crate) fn draw_side(&self, cx: &mut Context<Self>) -> Div {
        let entry =
            |id: &'static str, icon: &str, text: &str, place: Place, cx: &mut Context<Self>| {
                let open = self.place == place;
                side_row(id, open, cx)
                    .child(symbol(icon).size(px(18.)))
                    .child(div().flex_1().truncate().child(cx.text(text)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.show(place.clone(), window, cx);
                    }))
                    .named(format!("place {id}"))
            };
        let small = |number: i64| {
            div()
                .text_size(px(12.))
                .opacity(0.8)
                .child(number.to_string())
        };
        let pairs = self.pairs.ready().map_or(0, Vec::len);
        let places = [
            entry("mine", "contacts", "contacts.title", Place::Mine, cx)
                .children(self.total.map(small)),
            entry("frequent", "star", "contacts.frequent", Place::Frequent, cx),
            entry("other", "person_add", "contacts.other", Place::Other, cx),
            entry(
                "directory",
                "group",
                "contacts.directory",
                Place::Directory,
                cx,
            ),
            entry("external", "public", "contacts.shared", Place::External, cx),
            entry("fix", "merge", "contacts.fix", Place::Fix, cx).children(count(pairs, cx)),
            entry("trash", "delete", "contacts.trash", Place::Trash, cx),
        ];
        let tool = |id: &'static str, icon: &str, text: &str, cx: &App| {
            side_row(id, false, cx)
                .child(symbol(icon).size(px(18.)))
                .child(div().flex_1().truncate().child(cx.text(text)))
                .named(id)
        };
        let tools = [
            tool("import", "upload_file", "contacts.import", cx)
                .on_click(cx.listener(|this, _, window, cx| this.ask_import(window, cx))),
            tool("export", "download", "contacts.export", cx)
                .on_click(cx.listener(|this, _, window, cx| this.ask_export(window, cx))),
            tool("sync", "sync", "contacts.sync", cx)
                .on_click(cx.listener(|this, _, window, cx| this.ask_sync(window, cx))),
        ];
        let labels: Vec<_> = self
            .labels
            .iter()
            .map(|label| self.draw_label(label, cx))
            .collect();
        let this = cx.entity();
        let create =
            div().relative().named("create").child(
                side_button("create", "add", cx.text("contacts.create"), cx).dropdown_menu(
                    move |menu, _, cx| {
                        let (one, many) = (this.clone(), this.clone());
                        menu.item(
                            menu_item("create-one", "person_add", cx.text("contacts.create"))
                                .on_click(move |_, window, cx| {
                                    one.update(cx, |this, cx| this.edit(None, window, cx));
                                }),
                        )
                        .item(
                            menu_item("create-many", "group", cx.text("contacts.createMany"))
                                .on_click(move |_, window, cx| {
                                    many.update(cx, |this, cx| this.ask_many(window, cx));
                                }),
                        )
                    },
                ),
            );
        let new_label = side_button("new-label", "add", cx.text("contacts.createLabel"), cx)
            .on_click(cx.listener(|this, _, window, cx| this.ask_label(None, window, cx)))
            .named("new-label");
        side(cx)
            .child(side_head(cx.text("contacts.name"), create))
            .child(
                div()
                    .relative()
                    .px(px(12.))
                    .pb(px(8.))
                    .text_color(cx.paint().on_surface)
                    .child(self.lookup.clone())
                    .named("lookup"),
            )
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .pb(px(12.))
                        .children(places)
                        .child(
                            row()
                                .justify_between()
                                .pr(px(8.))
                                .child(side_section(cx.text("contacts.labels")))
                                .child(new_label),
                        )
                        .children(labels)
                        .child(side_section(cx.text("contacts.tools")))
                        .children(tools),
                ),
            )
    }

    fn draw_label(&self, label: &Label2, cx: &mut Context<Self>) -> AnyElement {
        let place = Place::Label(label.id.clone());
        let open = self.place == place;
        let (this, own) = (cx.entity(), label.clone());
        let menu = div()
            .relative()
            .named(format!("label-menu {}", label.name))
            // The menu's button is no click on the label.
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                side_button("label-menu", "more_vert", cx.text("contacts.more"), cx).dropdown_menu(
                    move |menu, _, cx| {
                        let (rename, delete) = (own.clone(), own.clone());
                        let (first, second) = (this.clone(), this.clone());
                        menu.item(
                            menu_item("rename-label", "edit", cx.text("contacts.renameLabel"))
                                .on_click(move |_, window, cx| {
                                    first.update(cx, |this, cx| {
                                        this.ask_label(Some(rename.clone()), window, cx);
                                    });
                                }),
                        )
                        .item(
                            menu_item("delete-label", "delete", cx.text("contacts.deleteLabel"))
                                .on_click(move |_, window, cx| {
                                    second.update(cx, |this, cx| {
                                        this.ask_delete_label(&delete, window, cx);
                                    });
                                }),
                        )
                    },
                ),
            );
        side_row(SharedString::from(label.id.clone()), open, cx)
            .pr(px(0.))
            .child(symbol("label").size(px(18.)))
            .child(div().flex_1().truncate().child(label.name.clone()))
            .child(
                div()
                    .text_size(px(12.))
                    .opacity(0.8)
                    .child(label.contact_count.to_string()),
            )
            .child(menu)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.show(place.clone(), window, cx);
            }))
            .named(format!("label {}", label.name))
            .into_any_element()
    }

    fn title(&self, cx: &App) -> (SharedString, Option<i64>) {
        let searching = !self.query.is_empty();
        match &self.place {
            Place::Mine if searching => (cx.text("contacts.title"), self.fitting),
            Place::Mine => (cx.text("contacts.title"), self.total),
            Place::Label(id) => match self.label(id) {
                Some(label) if searching => (label.name.clone().into(), self.fitting),
                Some(label) => (label.name.clone().into(), Some(label.contact_count)),
                None => ("".into(), None),
            },
            Place::Frequent => {
                let many = self.frequent.ready().map(|rows| rows.len() as i64);
                (cx.text("contacts.frequent"), many)
            }
            Place::Other => {
                let many = self.others.ready().map(|rows| rows.contacts.len() as i64);
                (cx.text("contacts.other"), many)
            }
            Place::Directory => (cx.text("contacts.directory"), None),
            Place::External => (cx.text("contacts.shared"), None),
            Place::Fix => {
                let many = self.pairs.ready().map(|pairs| pairs.len() as i64);
                (cx.text("contacts.fix"), many)
            }
            Place::Trash => (cx.text("contacts.trash"), None),
        }
    }

    pub(crate) fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let (title, many) = self.title(cx);
        let paint = cx.paint();
        let settings = self.place.is_book().then(|| {
            icon_button("list-settings", "tune", cx.text("contacts.listSettings"))
                .on_click(cx.listener(|this, _, window, cx| this.ask_looks(window, cx)))
                .named("list-settings")
        });
        main_head(cx)
            .child(heading(title))
            .children(many.map(|many| {
                div()
                    .text_color(paint.on_surface_variant)
                    .child(many.to_string())
            }))
            .child(div().flex_1())
            .children((self.place != Place::Fix).then(|| {
                div().relative().w(px(240.)).named("search").child(
                    gpui_component::input::Input::new(&self.search)
                        .prefix(symbol("search").size(px(18.)))
                        .cleanable(true),
                )
            }))
            .children(settings)
    }
}
