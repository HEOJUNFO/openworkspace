//! The sites a person has: which ones the side shows, the way to start one, the list, and the chosen one beside it.

use crate::{Sites, copy_link, place};
use gpui::{
    AnyElement, App, Context, Div, Entity, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, Window, div,
    prelude::FluentBuilder, px, uniform_list,
};
use gpui_component::{
    input::Input,
    menu::{ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem},
};
use ows_api::sites::project_list::Project as Site;
use ows_ui::{
    Loaded, Named, Paints, Route, When, Words,
    parts::{
        chip, column, empty, failed, heading, icon_button, main_head, menu_item, quiet, row, side,
        side_head, side_row, side_section, symbol, waiting_rows,
    },
    workspace::open_in_browser,
};

const VIEWS: [(&str, &str); 3] = [("all", "web"), ("mine", "edit"), ("visible", "visibility")];
const STATES: [(&str, &str); 2] = [("published", "public"), ("draft", "draft")];
/// The height of a line: a list draws only the lines that are seen.
const LINE: f32 = 56.;

fn belongs(site: &Site, view: &str) -> bool {
    match view {
        "mine" => site.access.can_edit,
        "visible" => !site.access.can_edit,
        "published" => site.published.is_some(),
        "draft" => site.published.is_none(),
        _ => true,
    }
}
fn has_words(site: &Site, words: &str) -> bool {
    let address = site.address.as_deref().unwrap_or_default();
    site.name.to_lowercase().contains(words) || address.contains(words)
}

impl Sites {
    pub(crate) fn draw_home(&self, cx: &mut Context<Self>) -> AnyElement {
        let title = cx.text(&format!("sites.view.{}", self.view));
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
        let words = self.search.read(cx).value().trim().to_lowercase();
        let start = (self.view == "all" && words.is_empty()).then(|| self.draw_start(cx));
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
                    .child(div().flex_1().min_h_0().child(self.draw_list(&words, cx))),
            )
            .children(self.detail.clone())
            .into_any_element()
    }

    fn draw_side(&self, cx: &mut Context<Self>) -> Div {
        side(cx)
            .child(side_head(cx.text("sites.name"), div()))
            .children(VIEWS.map(|view| self.draw_view(view, cx)))
            .child(side_section(cx.text("sites.states")))
            .children(STATES.map(|view| self.draw_view(view, cx)))
    }

    fn draw_view(&self, (view, icon): (&'static str, &str), cx: &mut Context<Self>) -> AnyElement {
        side_row(view, self.view == view, cx)
            .child(symbol(icon).size(px(18.)))
            .child(
                div()
                    .flex_1()
                    .truncate()
                    .child(cx.text(&format!("sites.view.{view}"))),
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.view = view;
                cx.notify();
            }))
            .named(format!("view {view}"))
            .into_any_element()
    }

    fn draw_list(&self, words: &str, cx: &mut Context<Self>) -> AnyElement {
        let sites = match &self.sites {
            Loaded::Waiting => return waiting_rows(8).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.sites = Loaded::Waiting;
                    this.read(cx);
                    cx.notify();
                });
                return failed(error, retry, cx).into_any_element();
            }
            Loaded::Ready(sites) => sites,
        };
        let shown = |site: &&Site| belongs(site, self.view) && has_words(site, words);
        let sites: Vec<_> = sites.iter().filter(shown).cloned().collect();
        if sites.is_empty() {
            let (title, lead) = if words.is_empty() {
                ("sites.none", "sites.noneLead")
            } else {
                ("sites.noneFound", "sites.noneFoundLead")
            };
            return empty("web", cx.text(title), Some(cx.text(lead)), cx)
                .named("empty")
                .into_any_element();
        }
        uniform_list(
            "sites",
            sites.len(),
            cx.processor(move |this, range: std::ops::Range<usize>, _, cx| {
                range
                    .map(|at| this.draw_line(&sites[at], cx))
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

    fn draw_line(&self, site: &Site, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let chosen = self
            .detail
            .as_ref()
            .is_some_and(|detail| detail.read(cx).site() == site.id);
        let (state, ground, ink) = if site.published.is_some() {
            (
                "sites.published",
                paint.primary_container,
                paint.on_primary_container,
            )
        } else {
            (
                "sites.draft",
                paint.surface_container_high,
                paint.on_surface_variant,
            )
        };
        let about = match &site.address {
            Some(address) => format!("/s/{address}").into(),
            None => cx.text("sites.noAddress"),
        };
        let changed = site
            .updated_at
            .map(|at| cx.clock().short(at as i64))
            .unwrap_or_default();
        let (this, menu_of) = (cx.entity(), site.clone());
        let (that, context_of) = (this.clone(), site.clone());
        let more = div().named(format!("more {}", site.name)).child(
            icon_button("more", "more_vert", cx.text("sites.more"))
                .dropdown_menu(move |menu, _, cx| menu_of_site(menu, &this, &menu_of, cx)),
        );
        let opened = site.clone();
        row()
            .id(SharedString::from(site.id.clone()))
            .role(Role::Button)
            .aria_label(site.name.clone())
            .tab_index(0)
            .relative()
            .h(px(LINE))
            .w_full()
            .px(px(20.))
            .gap(px(12.))
            .border_b_1()
            .border_color(paint.outline_variant.opacity(0.6))
            .cursor_pointer()
            .when(chosen, |line| line.bg(paint.surface_container_high))
            .hover(|line| line.bg(paint.surface_container))
            .focus_visible(|line| line.bg(paint.surface_container_high))
            .child(symbol("web").size(px(22.)).text_color(paint.primary))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(site.name.clone()))
                    .child(div().truncate().child(quiet(about, cx))),
            )
            .child(
                row()
                    .flex_none()
                    .w(px(90.))
                    .child(chip(cx.text(state), ground, ink)),
            )
            .child(div().flex_none().w(px(90.)).child(quiet(changed, cx)))
            // The menu is its own: a click on it does not choose the site behind it.
            .child(div().flex_none().occlude().child(more))
            // One click shows what there is to know of it, and a second opens it.
            .on_click(
                cx.listener(move |this, event: &gpui::ClickEvent, window, cx| {
                    if event.click_count() > 1 {
                        ows_ui::open(place_of(&opened), window, cx);
                    } else {
                        this.select(&opened.id, window, cx);
                    }
                }),
            )
            .context_menu(move |menu, _, cx| menu_of_site(menu, &that, &context_of, cx))
            .named(format!("site {}", site.name))
            .into_any_element()
    }
}

/// Where the site is opened: its editor for those who may edit it, and the published site for everyone else.
pub fn place_of(site: &Site) -> Route {
    if site.access.can_edit {
        Route::of(["file", &site.id])
    } else {
        Route::of(["sites", "view", &site.id])
    }
}

/// What can be done with a site, by what the person may do.
fn menu_of_site(menu: PopupMenu, sites: &Entity<Sites>, site: &Site, cx: &mut App) -> PopupMenu {
    let act = |item: PopupMenuItem,
               act: fn(&mut Sites, &Site, &mut Window, &mut Context<Sites>)| {
        let (sites, site) = (sites.clone(), site.clone());
        item.on_click(move |_, window, cx| {
            sites.update(cx, |sites, cx| act(sites, &site, window, cx));
        })
    };
    let to = |item: PopupMenuItem, route: Route| {
        item.on_click(move |_, window, cx| ows_ui::open(route.clone(), window, cx))
    };
    let mut menu = menu;
    if site.access.can_edit {
        menu = menu.item(to(
            menu_item("edit-site", "edit", cx.text("sites.edit")),
            Route::of(["file", &site.id]),
        ));
        if site.version > 0 {
            menu = menu.item(to(
                menu_item("preview-site", "visibility", cx.text("sites.preview")),
                preview_of(&site.id, site.version),
            ));
        }
    }
    if site.published.is_some() {
        menu = menu.item(to(
            menu_item("view-site", "web", cx.text("sites.viewPublished")),
            Route::of(["sites", "view", &site.id]),
        ));
        if let Some(address) = site.address.clone() {
            menu = menu.item(
                menu_item("copy-link", "link", cx.text("sites.copyLink"))
                    .on_click(move |_, window, cx| copy_link(&address, window, cx)),
            );
        }
    }
    let route = place_of(site);
    menu = menu.item(
        menu_item("open-browser", "open_in_new", cx.text("sites.browser"))
            .on_click(move |_, _, cx| open_in_browser(&route, cx)),
    );
    if site.access.can_edit {
        menu = menu.separator().item(act(
            menu_item("rename-site", "edit_note", cx.text("sites.rename")),
            Sites::rename,
        ));
    }
    if site.access.can_manage {
        menu = menu.item(act(
            menu_item("trash-site", "delete", cx.text("sites.trash")),
            Sites::trash,
        ));
    }
    menu
}

pub fn preview_of(site: &str, version: i64) -> Route {
    Route::of(["sites", "preview", site, &version.to_string()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_shows_what_belongs_there() {
        let mut site = Site {
            id: "s1".into(),
            name: "Team home".into(),
            address: Some("team".into()),
            ..Default::default()
        };
        assert!(belongs(&site, "visible") && belongs(&site, "draft") && !belongs(&site, "mine"));
        assert_eq!(place_of(&site).to_string(), "#/sites/view/s1");
        site.access.can_edit = true;
        assert!(belongs(&site, "mine") && !belongs(&site, "published"));
        assert_eq!(place_of(&site).to_string(), "#/file/s1");
        assert!(has_words(&site, "team h") && !has_words(&site, "shop"));
        assert_eq!(preview_of("s1", 4).to_string(), "#/sites/preview/s1/4");
    }
}
