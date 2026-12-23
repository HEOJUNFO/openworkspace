//! Starting a site: from nothing or from a template, with the pictures the page shows of them.

use crate::Sites;
use gpui::{
    AnyElement, App, Context, Div, FontWeight, Image, ImageFormat, InteractiveElement, IntoElement,
    ObjectFit, ParentElement, Role, SharedString, Stateful, StatefulInteractiveElement, Styled,
    StyledImage, div, img, prelude::FluentBuilder, px,
};
use gpui_component::{button::Button, scroll::ScrollableElement};
use ows_api::sites::{ProjectCreate, ProjectCreateInput};
use ows_ui::{
    Calls, Named, Paints, Route, Words,
    parts::{column, quiet, row, symbol, toast_problem},
};
use std::sync::{Arc, LazyLock};

/// How many templates stand in the row before the whole gallery is opened.
const FIRST: usize = 5;

/// A template's id, its category and its picture. The names are the client's texts.
macro_rules! templates {
    ($($id:literal $category:literal),* $(,)?) => {
        [$(($id, $category, include_bytes!(concat!(
            "../../../../../modules/sites/client/covers/", $id, ".webp"
        )).as_slice())),*]
    };
}
type Template = (&'static str, &'static str, Arc<Image>);
static TEMPLATES: LazyLock<Vec<Template>> = LazyLock::new(|| {
    let all = templates![
        "growth" "reports",
        "revenue" "reports",
        "studio" "business",
        "folio" "portfolio",
        "hub" "team",
        "services" "team",
        "negative" "portfolio",
        "lightbox" "portfolio",
        "type" "personal",
        "cinema" "portfolio",
        "projects" "portfolio",
        "advisor" "business",
        "tower" "business",
        "mood" "portfolio",
        "crimson" "portfolio",
        "puppet" "portfolio",
        "valley" "products",
        "blueprint" "products",
        "citrus" "team",
        "launch" "products",
    ];
    all.into_iter()
        .map(|(id, category, picture)| {
            let picture = Image::from_bytes(ImageFormat::Webp, picture.to_vec());
            (id, category, Arc::new(picture))
        })
        .collect()
});

impl Sites {
    /// Makes a site and opens its editor.
    fn make(
        &mut self,
        template: &'static str,
        name: SharedString,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) {
        if self.making {
            return;
        }
        self.making = true;
        let input = ProjectCreateInput {
            name: name.to_string(),
            template: Some(template.into()),
            ..Default::default()
        };
        cx.call_in::<ProjectCreate>(window, input, |this, answer, window, cx| {
            this.making = false;
            match answer {
                Ok(site) => ows_ui::open(Route::of(["file", &site.id]), window, cx),
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
        });
    }

    pub(crate) fn draw_start(&self, cx: &mut Context<Self>) -> AnyElement {
        let (icon, text) = if self.whole_gallery {
            ("keyboard_arrow_up", "sites.fewerTemplates")
        } else {
            ("keyboard_arrow_down", "sites.templateGallery")
        };
        let gallery = Button::new("gallery")
            .outline()
            .icon(symbol(icon).size(px(18.)))
            .label(cx.text(text))
            .on_click(cx.listener(|this, _, _, cx| {
                this.whole_gallery = !this.whole_gallery;
                cx.notify();
            }))
            .named("gallery");
        let head = row()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .font_weight(FontWeight::MEDIUM)
                    .child(cx.text("sites.startNew")),
            )
            .child(gallery);
        let many = if self.whole_gallery {
            TEMPLATES.len()
        } else {
            FIRST
        };
        let cards: Vec<_> = TEMPLATES
            .iter()
            .take(many)
            .map(|template| self.draw_template(template, cx))
            .collect();
        let cards = row()
            .items_start()
            .gap(px(12.))
            .when(self.whole_gallery, |row| row.flex_wrap())
            .child(self.draw_blank(cx))
            .children(cards);
        column()
            .flex_none()
            .gap(px(12.))
            .px(px(20.))
            .py(px(14.))
            .bg(cx.paint().surface_container)
            .child(head)
            .child(if self.whole_gallery {
                div()
                    .h(px(400.))
                    .child(div().size_full().overflow_y_scrollbar().child(cards))
            } else {
                div().overflow_hidden().child(cards)
            })
            .into_any_element()
    }

    fn draw_blank(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let name = cx.text("sites.blank");
        card("blank", name.clone(), cx)
            .child(
                column()
                    .h(px(104.))
                    .items_center()
                    .justify_center()
                    .bg(paint.surface)
                    .child(symbol("add").size(px(36.)).text_color(paint.primary)),
            )
            .child(caption(name, cx.text("sites.blankLead"), cx))
            .on_click(cx.listener(|this, _, window, cx| {
                this.make("blank", cx.text("sites.untitled"), window, cx);
            }))
            .named("template blank")
            .into_any_element()
    }

    fn draw_template(
        &self,
        (id, category, picture): &Template,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let id = *id;
        let name = cx.text(&format!("sites.template.{id}"));
        let category = cx.text(&format!("sites.category.{category}"));
        card(id, name.clone(), cx)
            .child(
                img(picture.clone())
                    .w_full()
                    .h(px(104.))
                    .object_fit(ObjectFit::Cover),
            )
            .child(caption(name.clone(), category, cx))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.make(id, name.clone(), window, cx);
            }))
            .named(format!("template {id}"))
            .into_any_element()
    }
}

fn card(id: &'static str, name: SharedString, cx: &App) -> Stateful<Div> {
    let paint = cx.paint();
    column()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .tab_index(0)
        .relative()
        .flex_none()
        .w(px(168.))
        .overflow_hidden()
        .rounded(px(10.))
        .border_1()
        .border_color(paint.outline_variant)
        .bg(paint.surface)
        .cursor_pointer()
        .hover(|card| card.border_color(paint.primary))
        .focus_visible(|card| card.border_color(paint.primary))
}

fn caption(name: SharedString, about: SharedString, cx: &App) -> Div {
    column()
        .px(px(10.))
        .py(px(7.))
        .child(div().truncate().text_size(px(13.)).child(name))
        .child(div().truncate().child(quiet(about, cx)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_are_the_pages() {
        let page = include_str!("../../../../../modules/sites/client/starter-titles.ts");
        let ids: Vec<_> = page
            .lines()
            .filter_map(|line| line.trim().strip_prefix("{ id: \"")?.split('"').next())
            .collect();
        let ours: Vec<_> = TEMPLATES.iter().map(|template| template.0).collect();
        assert_eq!(ours, ids);
        for (id, category, _) in TEMPLATES.iter() {
            for text in [
                format!("sites.template.{id}"),
                format!("sites.category.{category}"),
            ] {
                assert!(include_str!("../texts/en.json").contains(&format!("\"{text}\"")));
            }
        }
    }
}
