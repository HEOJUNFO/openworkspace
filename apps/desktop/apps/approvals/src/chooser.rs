//! Which template a new request is made from: what was begun, what the person marked or used last, and all the others.

use crate::{
    about::About,
    definition::{self, Owned, OwnedDefinitions},
    draft,
    model::Template,
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, FontWeight, IntoElement, Render,
    Role, SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use ows_ui::{
    CallError, Calls, Loaded, Named, Paints, Words,
    parts::{
        Pressed, column, empty, failed, heading, icon_button, main_head, quiet, row, symbol,
        waiting_rows,
    },
    pick::choice_button,
};

pub enum Said {
    Chosen(Box<Template>),
    /// The person wants to see the templates, to publish one.
    Templates,
}

pub struct Chooser {
    about: Entity<About>,
    search: Entity<InputState>,
    category: Option<String>,
    /// The business definitions this person owns, whose change is asked for here too.
    owned: Loaded<Owned>,
    _heard: [Subscription; 2],
}
impl EventEmitter<Said> for Chooser {}

/// The symbol of a category's icon.
pub fn category_symbol(icon: &str) -> &'static str {
    match icon {
        "people" => "group",
        "money" => "payments",
        "cart" => "shopping_cart",
        "office" => "apartment",
        "shield" => "gavel",
        "travel" => "flight",
        "project" => "account_tree",
        "key" => "key",
        "tag" => "label",
        _ => "folder",
    }
}

impl Chooser {
    pub fn new(about: Entity<About>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let hint = cx.text("approvals.chooser.search");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        search.update(cx, |search, cx| search.focus(window, cx));
        let heard = [
            cx.observe(&about, |_, _, cx| cx.notify()),
            cx.subscribe_in(&search, window, |this, _, event, _, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => {
                    if let [only] = this.found(cx).as_slice() {
                        cx.emit(Said::Chosen(Box::new(only.clone())));
                    }
                }
                _ => {}
            }),
        ];
        let mut chooser = Self {
            about,
            search,
            category: None,
            owned: Loaded::Waiting,
            _heard: heard,
        };
        chooser.read_owned(cx);
        chooser
    }
    fn read_owned(&mut self, cx: &mut Context<Self>) {
        self.owned = Loaded::Waiting;
        cx.call::<OwnedDefinitions>(serde_json::json!({}), |this, answer, cx| {
            // Where the organization does not use definitions there is nothing to offer, and nothing failed.
            let absent = matches!(&answer, Err(CallError::Refused(refused))
                if ["not_found", "not_enabled", "forbidden"].contains(&refused.code.as_str()));
            this.owned = if absent {
                Loaded::Ready(Owned::default())
            } else {
                match answer {
                    Ok(owned) => Loaded::Ready(owned),
                    Err(error) => Loaded::Failed(error),
                }
            };
            cx.notify();
        });
        cx.notify();
    }
    fn draw_owned(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        match &self.owned {
            Loaded::Waiting => None,
            Loaded::Failed(_) => {
                let again = Button::new("definitions-again")
                    .ghost()
                    .label(cx.text("approvals.definition.retry"))
                    .on_click(cx.listener(|this, _, _, cx| this.read_owned(cx)));
                let failed = row()
                    .gap(px(6.))
                    .child(quiet(cx.text("approvals.definition.failed"), cx))
                    .child(again.named("definitions-again"));
                Some(failed.into_any_element())
            }
            Loaded::Ready(owned) if owned.types.is_empty() => None,
            Loaded::Ready(owned) => {
                let owned = owned.clone();
                let change = Button::new("change-definition")
                    .outline()
                    .icon(symbol("label").size(px(16.)))
                    .label(cx.text("approvals.definition.title"))
                    .on_click(move |_, window, cx| definition::ask(owned.clone(), window, cx));
                Some(change.named("change-definition").into_any_element())
            }
        }
    }

    fn found(&self, cx: &Context<Self>) -> Vec<Template> {
        let words = self.search.read(cx).value().trim().to_lowercase();
        let fits = |template: &Template| {
            let category = template
                .published_category
                .as_ref()
                .unwrap_or(&template.category);
            let within = self
                .category
                .as_ref()
                .is_none_or(|chosen| chosen == category);
            let text = [
                template.title(cx),
                template.about(cx),
                self.about.read(cx).category(category),
            ]
            .join(" ")
            .to_lowercase();
            within && words.split_whitespace().all(|word| text.contains(word))
        };
        self.about
            .read(cx)
            .published()
            .into_iter()
            .filter(|template| fits(template))
            .collect()
    }

    fn draw_card(&self, template: &Template, starred: bool, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let name = template.title(cx);
        let about = self.about.read(cx);
        let category = template
            .published_category
            .as_ref()
            .unwrap_or(&template.category);
        let icon = about
            .categories()
            .iter()
            .find(|one| one.id == *category)
            .map_or("folder", |one| category_symbol(&one.icon));
        let named = about.category(category);
        let (id, chosen) = (template.id.clone(), template.clone());
        let word = if starred {
            "approvals.chooser.unstar"
        } else {
            "approvals.chooser.star"
        };
        let star = icon_button(
            "star",
            if starred { "star-fill" } else { "star" },
            cx.text_with(word, &[("name", name.as_str().into())]),
        )
        .on_click(cx.listener(move |_, _, _, cx| {
            cx.stop_propagation();
            draft::star(&id, cx);
            cx.notify();
        }))
        .named(format!("star {name}"));
        row()
            .id(SharedString::from(template.id.clone()))
            .role(Role::Button)
            .aria_label(name.clone())
            .relative()
            .items_start()
            .gap(px(12.))
            .w(px(330.))
            .p(px(14.))
            .rounded(px(10.))
            .border_1()
            .border_color(paint.outline_variant)
            .pressed(paint.focus_ring)
            .hover(|card| card.bg(paint.surface_container))
            .child(
                row()
                    .justify_center()
                    .flex_none()
                    .size(px(36.))
                    .rounded(px(8.))
                    .bg(paint.primary_container)
                    .text_color(paint.on_primary_container)
                    .child(symbol(icon).size(px(20.))),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .truncate()
                            .font_weight(FontWeight::MEDIUM)
                            .child(name.clone()),
                    )
                    .child(quiet(named, cx))
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_clamp(2)
                            .child(template.about(cx)),
                    ),
            )
            .child(star)
            .on_click(
                cx.listener(move |_, _, _, cx| cx.emit(Said::Chosen(Box::new(chosen.clone())))),
            )
            .named(format!("template {name}"))
            .into_any_element()
    }

    fn draw_groups(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut rest = self.found(cx);
        if rest.is_empty() {
            return empty("search", cx.text("approvals.chooser.noMatch"), None, cx)
                .into_any_element();
        }
        let (favorites, recent) = (draft::favorites(cx), draft::recent(cx));
        let mut groups: Vec<(&str, Vec<Template>)> = vec![];
        // A template stands once, in the first group it belongs to.
        let mut take = |title, fits: &dyn Fn(&Template) -> bool| {
            let (mine, others): (Vec<_>, Vec<_>) = std::mem::take(&mut rest)
                .into_iter()
                .partition(|template| fits(template));
            rest = others;
            if !mine.is_empty() {
                groups.push((title, mine));
            }
        };
        take("approvals.chooser.drafts", &|template| {
            draft::of(template, cx).is_some()
        });
        take("approvals.chooser.favorites", &|template| {
            favorites.contains(&template.id)
        });
        take("approvals.chooser.recent", &|template| {
            recent.contains(&template.id)
        });
        take("approvals.chooser.other", &|_| true);
        let groups = groups.into_iter().map(|(title, templates)| {
            let cards: Vec<_> = templates
                .iter()
                .map(|one| self.draw_card(one, favorites.contains(&one.id), cx))
                .collect();
            column()
                .gap(px(10.))
                .child(div().font_weight(FontWeight::BOLD).child(cx.text(title)))
                .child(
                    row()
                        .flex_wrap()
                        .items_stretch()
                        .gap(px(12.))
                        .children(cards),
                )
        });
        let groups: Vec<_> = groups.collect();
        column().gap(px(22.)).children(groups).into_any_element()
    }

    fn draw_search(&self, cx: &mut Context<Self>) -> Div {
        let about = self.about.read(cx);
        let published = about.published();
        let used = |id: &str| {
            published.iter().any(|template| {
                template
                    .published_category
                    .as_ref()
                    .unwrap_or(&template.category)
                    == id
            })
        };
        let mut categories = vec![(None, cx.text("approvals.filter.all"))];
        let known = about.categories().iter().filter(|one| used(&one.id));
        categories.extend(known.map(|one| (Some(one.id.clone()), SharedString::from(&one.name))));
        let this = cx.entity();
        let category = choice_button(
            "chooser-category",
            &self.category,
            categories,
            move |category, _, cx| {
                this.update(cx, |this, cx| {
                    this.category = category;
                    cx.notify();
                });
            },
        );
        row()
            .gap(px(10.))
            .child(
                div()
                    .relative()
                    .w(px(360.))
                    .child(Input::new(&self.search))
                    .named("find-template"),
            )
            .child(category)
    }
}

impl Render for Chooser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let about = self.about.read(cx);
        let body = match &about.templates {
            Loaded::Waiting => waiting_rows(5).into_any_element(),
            Loaded::Failed(error) => {
                let again =
                    cx.listener(|this, _, _, cx| this.about.update(cx, |about, cx| about.read(cx)));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(_) if about.published().is_empty() => {
                let manages = about.manages(cx);
                let lead = if manages {
                    "approvals.new.noTemplates"
                } else {
                    "approvals.new.askAdmin"
                };
                let go = manages.then(|| {
                    row().justify_center().child(
                        Button::new("go-templates")
                            .outline()
                            .label(cx.text("approvals.new.openTemplates"))
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(Said::Templates)))
                            .named("go-templates"),
                    )
                });
                column()
                    .child(empty(
                        "approval",
                        cx.text("approvals.empty.templates"),
                        Some(cx.text(lead)),
                        cx,
                    ))
                    .children(go)
                    .into_any_element()
            }
            Loaded::Ready(_) => {
                let groups = self.draw_groups(cx);
                column()
                    .gap(px(20.))
                    .p(px(20.))
                    .child(self.draw_search(cx))
                    .child(groups)
                    .into_any_element()
            }
        };
        column()
            .size_full()
            .child(
                main_head(cx)
                    .child(
                        div()
                            .flex_1()
                            .child(heading(cx.text("approvals.new.title"))),
                    )
                    .children(self.draw_owned(cx)),
            )
            .child(
                div()
                    .id("templates")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(body),
            )
    }
}
