//! Starting a form: from nothing, from a template, from the fields of a table, or from a description.

use crate::{Forms, named_button};
use gpui::{
    AnyElement, Context, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window, div, hsla, prelude::FluentBuilder, px, rgb,
};
use gpui_component::scroll::ScrollableElement;
use ows_api::forms::{
    FormCreate, FormCreateInput, TemplatesList, TemplatesListInput, TemplatesListOutput,
};
use ows_ui::{
    Calls, Named, Paints, Route, Words,
    parts::{column, quiet, row, symbol, toast_problem},
};
use serde_json::Value;

/// How many templates stand in the row before the whole gallery is opened.
const FIRST: usize = 5;

/// What the gallery shows of a template.
pub struct Template {
    pub id: String,
    pub name: String,
    pub category: String,
    /// What it asks first, for its picture.
    pub asks: Vec<String>,
    pub count: usize,
    pub accent: Hsla,
    pub ground: Hsla,
}

impl Template {
    pub fn read(cx: &mut Context<Forms>) {
        cx.read::<TemplatesList>("", TemplatesListInput {}, |this, answer, cx| {
            if let Ok(TemplatesListOutput { templates }) = answer {
                this.templates = templates.iter().filter_map(Self::of).collect();
                cx.notify();
            }
        });
    }

    fn of(template: &Value) -> Option<Self> {
        let text = |at: &str| template.pointer(at)?.as_str().map(str::to_owned);
        let questions = template["questions"].as_array()?;
        Some(Self {
            id: text("/id")?,
            name: text("/name")?,
            category: text("/category")?,
            asks: questions
                .iter()
                .filter_map(|question| Some(question["title"].as_str()?.to_owned()))
                .take(3)
                .collect(),
            count: questions.len(),
            accent: color(text("/theme/accentColor")).unwrap_or(hsla(0.75, 0.42, 0.46, 1.)),
            ground: color(text("/theme/backgroundColor")).unwrap_or(hsla(0.75, 0.3, 0.96, 1.)),
        })
    }
}

/// `#7440ad` as a color.
pub fn color(text: Option<String>) -> Option<Hsla> {
    let digits = text?.strip_prefix('#')?.to_owned();
    let whole = (digits.len() == 6).then(|| u32::from_str_radix(&digits, 16).ok())??;
    Some(rgb(whole).into())
}

impl Forms {
    /// Makes a form and opens it in the builder.
    pub(crate) fn make(
        &mut self,
        input: FormCreateInput,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.making {
            return;
        }
        self.making = true;
        cx.call_in::<FormCreate>(window, input, |this, answer, window, cx| {
            this.making = false;
            match answer {
                Ok(form) => ows_ui::open(Route::of(["forms", &form.id]), window, cx),
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
        });
    }

    pub(crate) fn draw_start(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let offered: Vec<_> = self
            .templates
            .iter()
            .filter(|template| !self.hidden.contains(&template.id))
            .collect();
        let shown = if self.whole_gallery {
            offered.len()
        } else {
            FIRST
        };
        let cards: Vec<_> = offered
            .iter()
            .take(shown)
            .map(|template| self.draw_template(template, cx))
            .collect();
        let head =
            row()
                .gap(px(8.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .font_weight(FontWeight::MEDIUM)
                        .child(cx.text("forms.startNew")),
                )
                .children(self.drafts.then(|| {
                    named_button("draft", "wand_stars", cx.text("forms.draftWithAi"))
                        .on_click(cx.listener(|this, _, window, cx| this.draft(window, cx)))
                        .named("draft")
                }))
                .child(
                    named_button("from-table", "dataset", cx.text("forms.fromTable"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.ask_for_table(None, None, window, cx)
                        }))
                        .named("from-table"),
                )
                .children((offered.len() > FIRST).then(|| {
                    let (icon, text) = if self.whole_gallery {
                        ("keyboard_arrow_up", "forms.fewerTemplates")
                    } else {
                        ("keyboard_arrow_down", "forms.templateGallery")
                    };
                    named_button("gallery", icon, cx.text(text))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.whole_gallery = !this.whole_gallery;
                            cx.notify();
                        }))
                        .named("gallery")
                }));
        let row_of_cards = row()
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
            .bg(paint.surface_container)
            .child(head)
            .child(if self.whole_gallery {
                div()
                    .h(px(380.))
                    .child(div().size_full().overflow_y_scrollbar().child(row_of_cards))
            } else {
                div().overflow_hidden().child(row_of_cards)
            })
            .into_any_element()
    }

    fn draw_blank(&self, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let title = cx.text("forms.blank");
        card("blank", title.to_string(), cx)
            .child(
                column()
                    .h(px(96.))
                    .items_center()
                    .justify_center()
                    .bg(paint.surface)
                    .child(symbol("add").size(px(36.)).text_color(paint.primary)),
            )
            .child(caption(
                title.to_string(),
                cx.text("forms.blankLead").to_string(),
                cx,
            ))
            .on_click(cx.listener(|this, _, window, cx| {
                let input = FormCreateInput {
                    title: cx.text("forms.untitled").to_string(),
                    ..Default::default()
                };
                this.make(input, window, cx);
            }))
            .named("template blank")
            .into_any_element()
    }

    fn draw_template(&self, template: &Template, cx: &mut Context<Self>) -> AnyElement {
        let input = FormCreateInput {
            title: template.name.clone(),
            template_id: Some(template.id.clone()),
            ..Default::default()
        };
        let about = cx.text_with(
            "forms.templateAbout",
            &[
                (
                    "category",
                    cx.text(&format!("forms.category.{}", template.category))
                        .as_ref()
                        .into(),
                ),
                ("count", template.count.into()),
            ],
        );
        // The form as it will look: its colors, its name and what it asks first.
        let ink = hsla(0., 0., 0.13, 1.);
        let picture = column()
            .h(px(96.))
            .px(px(14.))
            .pt(px(12.))
            .bg(template.ground)
            .child(
                column()
                    .flex_1()
                    .overflow_hidden()
                    .rounded_t(px(6.))
                    .border_t_4()
                    .border_color(template.accent)
                    .bg(gpui::white())
                    .px(px(8.))
                    .py(px(4.))
                    .gap(px(3.))
                    .text_color(ink)
                    .text_size(px(8.))
                    .line_height(px(11.))
                    .children(template.asks.iter().map(|asks| {
                        column()
                            .child(div().truncate().child(asks.clone()))
                            .child(div().h(px(1.)).bg(ink.opacity(0.2)))
                    })),
            );
        card(&template.id, template.name.clone(), cx)
            .child(picture)
            .child(caption(template.name.clone(), about.to_string(), cx))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.make(input.clone(), window, cx);
            }))
            .named(format!("template {}", template.id))
            .into_any_element()
    }
}

fn card(id: &str, name: String, cx: &gpui::App) -> gpui::Stateful<gpui::Div> {
    let paint = cx.paint();
    column()
        .id(gpui::SharedString::from(id.to_owned()))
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

fn caption(name: String, about: String, cx: &gpui::App) -> gpui::Div {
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
    fn a_theme_gives_its_colors() {
        assert_eq!(color(Some("#ffffff".into())), Some(gpui::white()));
        assert_eq!(color(Some("teal".into())), None);
        assert_eq!(color(None), None);
    }
}
