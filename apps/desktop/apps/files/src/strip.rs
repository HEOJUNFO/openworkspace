//! The tabs over the page, and what can be done with a file besides what its page offers.

use crate::{Files, name_of, tab::Tab};
use gpui::{
    AnyElement, App, Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Role, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_component::{
    Sizable,
    menu::{ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem},
};
use ows_ui::{
    Named, Paints, Words,
    parts::{icon_button, menu_item, row, symbol},
    workspace::open_in_browser,
};
use ows_web::{WebPage, Zoom};

impl Files {
    pub(crate) fn strip(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .enumerate()
            .map(|(at, tab)| self.tab(at, tab, cx))
            .collect();
        row()
            .flex_none()
            .h(px(40.))
            .pr(px(8.))
            .gap(px(4.))
            .bg(paint.surface_container)
            .child(
                row()
                    .id("tabs")
                    .role(Role::TabList)
                    .aria_label(cx.text("files.tabs"))
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .items_end()
                    .px(px(8.))
                    .gap(px(2.))
                    .overflow_x_scroll()
                    .track_scroll(&self.strip)
                    .children(tabs),
            )
            .child(
                icon_button("browser", "open_in_new", cx.text("files.browser"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if let Some(tab) = this.open() {
                            open_in_browser(&tab.route, cx);
                        }
                    }))
                    .named("browser"),
            )
            .child(self.more(cx))
            .into_any_element()
    }

    fn tab(&self, at: usize, tab: &Tab, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let open = self.at.as_deref() == Some(tab.id.as_str());
        let name = name_of(tab, cx);
        let (files, id) = (cx.entity(), tab.id.clone());
        let (look, middle, close) = (id.clone(), id.clone(), id.clone());
        row()
            .id(("tab", at))
            .role(Role::Tab)
            .aria_selected(open)
            .aria_label(name.clone())
            .group("tab")
            .relative()
            .flex_none()
            .h(px(34.))
            .max_w(px(220.))
            .pl(px(10.))
            .pr(px(4.))
            .gap(px(8.))
            .rounded_t(px(8.))
            .cursor_pointer()
            .text_size(px(13.))
            .map(|tab| {
                if open {
                    tab.bg(paint.surface).text_color(paint.on_surface)
                } else {
                    tab.text_color(paint.on_surface_variant)
                        .hover(|tab| tab.bg(paint.on_surface.opacity(0.08)))
                }
            })
            .child(symbol(tab.icon()).flex_none().size(px(18.)))
            .child(div().min_w_0().truncate().child(name.clone()))
            .child(
                icon_button(
                    ("close", at),
                    "close",
                    cx.text_with("files.closeNamed", &[("name", name.as_ref().into())]),
                )
                .xsmall()
                .on_click(cx.listener(move |this, _, window, cx| {
                    cx.stop_propagation();
                    this.close(&close, window, cx);
                }))
                .named(format!("close {name}")),
            )
            .on_click(cx.listener(move |this, _, window, cx| this.show(&look, window, cx)))
            .on_mouse_down(
                MouseButton::Middle,
                cx.listener(move |this, _, window, cx| this.close(&middle, window, cx)),
            )
            .named(format!("tab {name}"))
            .context_menu(move |menu, _, cx| of_file(menu, &files, &id, cx))
            .into_any_element()
    }

    fn more(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let files = cx.entity();
        let id = self.at.clone().unwrap_or_default();
        let page = self.open().and_then(|tab| tab.page.clone());
        icon_button("more", "more_vert", cx.text("files.more"))
            .named("more")
            .dropdown_menu(move |menu, _, cx| {
                let menu = match &page {
                    Some(page) => of_page(menu, page, cx).separator(),
                    None => menu,
                };
                of_file(menu, &files, &id, cx)
            })
    }
}

/// What can be done with a tab, by its file's id.
fn of_file(menu: PopupMenu, files: &Entity<Files>, id: &str, cx: &App) -> PopupMenu {
    type Act = fn(&mut Files, &str, &mut Window, &mut Context<Files>);
    let item = |name: &'static str, icon, text, act: Act| -> PopupMenuItem {
        let (files, id) = (files.clone(), id.to_owned());
        menu_item(name, icon, cx.text(text)).on_click(move |_, window, cx| {
            files.update(cx, |files, cx| act(files, &id, window, cx));
        })
    };
    let menu = menu
        .item(item(
            "copy-link",
            "content_copy",
            "files.copyLink",
            |files, id, window, cx| files.copy_link(id, window, cx),
        ))
        .separator()
        .item(item(
            "close-tab",
            "close",
            "files.close",
            |files, id, window, cx| files.close(id, window, cx),
        ));
    if files.read(cx).tabs.len() < 2 {
        return menu;
    }
    menu.item(item(
        "close-others",
        "tab_close_right",
        "files.closeOthers",
        |files, id, window, cx| files.close_others(id, window, cx),
    ))
}

/// What a browser would have around the page.
fn of_page(menu: PopupMenu, page: &Entity<WebPage>, cx: &App) -> PopupMenu {
    type Act = fn(&mut WebPage, &mut Window, &mut Context<WebPage>);
    let item = |name: &'static str, icon, text, act: Act| -> PopupMenuItem {
        let page = page.clone();
        menu_item(name, icon, cx.text(text)).on_click(move |_, window, cx| {
            page.update(cx, |page, cx| act(page, window, cx));
        })
    };
    menu.item(item("find", "search", "files.find", WebPage::find))
        .item(item("print", "print", "files.print", |page, window, _| {
            page.print(window)
        }))
        .item(item("reload", "refresh", "files.reload", WebPage::reload))
        .separator()
        .item(item("zoom-in", "zoom_in", "files.zoomIn", |page, _, cx| {
            page.zoom(Zoom::In, cx)
        }))
        .item(item(
            "zoom-out",
            "zoom_out",
            "files.zoomOut",
            |page, _, cx| page.zoom(Zoom::Out, cx),
        ))
        .item(item(
            "zoom-normal",
            "zoom_out_map",
            "files.zoomNormal",
            |page, _, cx| page.zoom(Zoom::Normal, cx),
        ))
}
