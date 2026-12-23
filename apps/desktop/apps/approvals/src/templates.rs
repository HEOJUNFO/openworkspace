//! The templates requests are made from: those of the organization, and those the workspace brings to begin with.

use crate::{
    about::About,
    chooser::category_symbol,
    designer::{self, Begin, Designer},
    model::{Review, Starter, Template, TemplateArchive, TemplateCreate, TemplatePublish},
    tools,
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, FontWeight, IntoElement, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};
use ows_api::approvals as api;
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Words,
    parts::{
        chip, column, confirm, empty, failed, heading, main_head, quiet, row, symbol, toast,
        toast_problem, waiting_rows,
    },
};
use serde_json::json;

pub enum Said {
    /// A request is to be made from a template.
    Begin(String),
}

pub struct Templates {
    about: Entity<About>,
    designer: Option<(Entity<Designer>, Subscription)>,
    /// The template or starter a link asks to open, until the templates are read.
    wanted: Option<String>,
    busy: bool,
    _heard: Subscription,
}
impl EventEmitter<Said> for Templates {}

impl Templates {
    pub fn new(
        wanted: Option<String>,
        about: Entity<About>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let heard = cx.observe_in(&about, window, |this, _, _, cx| {
            this.open_wanted(cx);
            cx.notify();
        });
        let mut this = Self {
            about,
            designer: None,
            wanted,
            busy: false,
            _heard: heard,
        };
        this.open_wanted(cx);
        this
    }

    fn open_wanted(&mut self, cx: &mut Context<Self>) {
        let Some(wanted) = self.wanted.clone() else {
            return;
        };
        let about = self.about.read(cx);
        let known = about
            .templates
            .ready()
            .and_then(|all| {
                all.templates
                    .iter()
                    .find(|one| one.id == wanted && one.can_edit)
            })
            .cloned();
        let starter = about
            .starters
            .ready()
            .filter(|_| about.manages(cx))
            .and_then(|all| all.iter().find(|one| one.slug == wanted))
            .cloned();
        if let Some(template) = known {
            self.design(Begin::template(&template, false, cx), cx);
        } else if let Some(starter) = starter {
            self.customize(&starter, cx);
        }
    }
    /// The category a new template goes to: the one its starter names, or what became of it.
    fn category(&self, wanted: &str, cx: &Context<Self>) -> String {
        let all = self.about.read(cx).categories();
        let known = all.iter().find(|one| one.id == wanted);
        let merged = known
            .and_then(|one| one.merged_into.as_ref())
            .and_then(|id| all.iter().find(|one| one.id == *id));
        let open = merged.or(known).filter(|one| one.enabled);
        open.or(all.iter().find(|one| one.enabled))
            .map_or_else(|| wanted.to_owned(), |one| one.id.clone())
    }
    fn is_taken(&self, slug: &str, cx: &Context<Self>) -> bool {
        self.about
            .read(cx)
            .templates
            .ready()
            .is_some_and(|all| all.templates.iter().any(|one| one.slug == slug))
    }

    fn design(&mut self, begin: Begin, cx: &mut Context<Self>) {
        self.wanted = None;
        let about = self.about.clone();
        let designer = cx.new(|cx| Designer::new(begin, about, cx));
        let heard = cx.subscribe(&designer, |this, _, said, cx| match said {
            designer::Said::Saved => this.about.update(cx, |about, cx| about.read(cx)),
            designer::Said::Left => {
                this.designer = None;
                cx.notify();
            }
        });
        self.designer = Some((designer, heard));
        cx.notify();
    }
    fn customize(&mut self, starter: &Starter, cx: &mut Context<Self>) {
        let (category, taken) = (
            self.category(&starter.category, cx),
            self.is_taken(&starter.slug, cx),
        );
        self.design(Begin::starter(starter, category, taken, cx), cx);
    }
    fn took(
        &mut self,
        answer: Answer<Template>,
        word: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy = false;
        match answer {
            Ok(_) => {
                toast(cx.text(word), window, cx);
                self.about.update(cx, |about, cx| about.read(cx));
            }
            Err(error) => toast_problem(&error, window, cx),
        }
        cx.notify();
    }

    /// Publishing lets others send requests, so it is asked first.
    fn use_starter(&mut self, starter: &Starter, window: &mut Window, cx: &mut Context<Self>) {
        let localized = starter.localized(cx);
        let mut input = json!({
            "name": localized.name, "description": localized.description, "category": self.category(&starter.category, cx),
            "formSchema": localized.form_schema, "chainSpec": localized.chain_spec, "specialCases": localized.special_cases,
            "publish": true,
        });
        if !self.is_taken(&starter.slug, cx) {
            input["slug"] = starter.slug.clone().into();
        }
        let view = cx.entity();
        confirm(
            cx.text("approvals.templates.usePublish"),
            cx.text_with(
                "approvals.templates.useLead",
                &[("name", localized.name.as_str().into())],
            ),
            cx.text("approvals.templates.usePublish"),
            false,
            move |window, cx| {
                let input = input.clone();
                view.update(cx, |this, cx| {
                    this.busy = true;
                    cx.notify();
                    cx.call_in::<TemplateCreate>(window, input, |this, answer, window, cx| {
                        this.took(answer, "approvals.templates.publishedNotice", window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }
    /// Publishes a draft as it is stored, after a look at what that changes.
    fn publish(&mut self, template: &Template, window: &mut Window, cx: &mut Context<Self>) {
        // The designer knows the names a route leads to; it is made for them alone and not shown.
        let about = self.about.clone();
        let helper = cx.new(|cx| Designer::new(Begin::template(template, false, cx), about, cx));
        let names = helper.update(cx, |helper, cx| helper.names(cx));
        let (id, view) = (template.id.clone(), cx.entity());
        let then = move |review: &Review, window: &mut Window, cx: &mut gpui::App| {
            let input = api::TemplatePublishInput {
                id: id.clone(),
                expected_revision: review.revision,
                review_key: review.review_key.clone(),
            };
            view.update(cx, |this, cx| {
                this.busy = true;
                cx.notify();
                cx.call_in::<TemplatePublish>(window, input, |this, answer, window, cx| {
                    this.took(answer, "approvals.templates.publishedNotice", window, cx);
                });
            });
        };
        tools::review(
            tools::stored(&template.id, template.updated_at),
            names,
            window,
            cx,
            then,
        );
    }
    fn archive(&mut self, template: &Template, window: &mut Window, cx: &mut Context<Self>) {
        let (id, view) = (template.id.clone(), cx.entity());
        confirm(
            cx.text("approvals.action.archive"),
            cx.text_with(
                "approvals.templates.archiveLead",
                &[("name", template.title(cx).into())],
            ),
            cx.text("approvals.action.archive"),
            true,
            move |window, cx| {
                let input = api::TemplateArchiveInput { id: id.clone() };
                view.update(cx, |_, cx| {
                    cx.call_in::<TemplateArchive>(window, input, |this, answer, window, cx| {
                        this.took(answer, "approvals.templates.archivedNotice", window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }

    fn draw_template(&self, template: &Template, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let about = self.about.read(cx);
        let name = template.title(cx);
        let icon = about
            .categories()
            .iter()
            .find(|one| one.id == template.category)
            .map_or("folder", |one| category_symbol(&one.icon));
        let status = cx.text(&format!("approvals.status.{}", template.status));
        let state = if template.status == "published" {
            chip(status, paint.primary_container, paint.on_primary_container)
        } else {
            chip(
                status,
                paint.surface_container_high,
                paint.on_surface_variant,
            )
        };
        let version = (template.active_version > 0).then(|| {
            cx.text_with(
                "approvals.versionBadge",
                &[("version", template.active_version.into())],
            )
        });
        let words: Vec<_> = [about.category(&template.category), template.about(cx)]
            .into_iter()
            .filter(|text| !text.is_empty())
            .collect();
        let button = |act: &'static str, word: &str| {
            Button::new(SharedString::from(format!("{act} {}", template.id)))
                .small()
                .label(cx.text(word))
                .disabled(self.busy)
        };
        let id = template.id.clone();
        let start = (template.status == "published").then(|| {
            button("start", "approvals.action.startRequest")
                .outline()
                .on_click(cx.listener(move |_, _, _, cx| cx.emit(Said::Begin(id.clone()))))
                .named(format!("start {name}"))
        });
        let (one, two, three, four) = (
            template.clone(),
            template.clone(),
            template.clone(),
            template.clone(),
        );
        let edit = template.can_edit.then(|| {
            button("edit", "approvals.action.edit")
                .ghost()
                .on_click(cx.listener(move |this, _, _, cx| {
                    let begin = Begin::template(&one, false, cx);
                    this.design(begin, cx);
                }))
                .named(format!("edit {name}"))
        });
        let copy = template.can_edit.then(|| {
            button("copy", "approvals.routing.copy")
                .ghost()
                .on_click(cx.listener(move |this, _, _, cx| {
                    let begin = Begin::template(&two, true, cx);
                    this.design(begin, cx);
                }))
                .named(format!("copy {name}"))
        });
        let publish = (template.can_edit && template.status == "draft").then(|| {
            button("publish", "approvals.action.publish")
                .outline()
                .on_click(cx.listener(move |this, _, window, cx| this.publish(&three, window, cx)))
                .named(format!("publish {name}"))
        });
        let archive = (template.can_edit && template.status != "archived").then(|| {
            button("archive", "approvals.action.archive")
                .ghost()
                .on_click(cx.listener(move |this, _, window, cx| this.archive(&four, window, cx)))
                .named(format!("archive {name}"))
        });
        row()
            .gap(px(14.))
            .py(px(12.))
            .border_b_1()
            .border_color(paint.outline_variant)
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
                    .gap(px(3.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(name.clone()),
                            )
                            .child(state)
                            .children(version.map(|words| quiet(words, cx))),
                    )
                    .child(quiet(words.join(" \u{b7} "), cx).truncate()),
            )
            .children(start)
            .children(publish)
            .children(edit)
            .children(copy)
            .children(archive)
            .relative()
            .named(format!("line {name}"))
    }

    fn draw_starter(&self, starter: &Starter, manages: bool, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let name = starter.title(cx).to_owned();
        let category = self.category(&starter.category, cx);
        let (one, two) = (starter.clone(), starter.clone());
        let acts = manages.then(|| {
            row()
                .gap(px(8.))
                .child(
                    Button::new(SharedString::from(format!("use {}", starter.slug)))
                        .outline()
                        .small()
                        .label(cx.text("approvals.templates.usePublish"))
                        .disabled(self.busy)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.use_starter(&one, window, cx)
                        }))
                        .named(format!("use {name}")),
                )
                .child(
                    Button::new(SharedString::from(format!("customize {}", starter.slug)))
                        .ghost()
                        .small()
                        .label(cx.text("approvals.templates.customize"))
                        .on_click(cx.listener(move |this, _, _, cx| this.customize(&two, cx)))
                        .named(format!("customize {name}")),
                )
        });
        column()
            .w(px(330.))
            .gap(px(8.))
            .p(px(14.))
            .rounded(px(10.))
            .border_1()
            .border_color(paint.outline_variant)
            .child(div().font_weight(FontWeight::MEDIUM).child(name.clone()))
            .child(quiet(self.about.read(cx).category(&category), cx))
            .child(
                div()
                    .flex_1()
                    .text_size(px(12.))
                    .child(starter.about(cx).to_owned()),
            )
            .children(acts)
    }

    fn draw_all(&self, cx: &mut Context<Self>) -> AnyElement {
        let about = self.about.read(cx);
        let manages = about.manages(cx);
        let templates = match &about.templates {
            Loaded::Waiting => return waiting_rows(6).into_any_element(),
            Loaded::Failed(error) => {
                let again =
                    cx.listener(|this, _, _, cx| this.about.update(cx, |about, cx| about.read(cx)));
                return failed(error, again, cx).into_any_element();
            }
            Loaded::Ready(all) => all.templates.clone(),
        };
        let starters = about.starters.ready().cloned().unwrap_or_default();
        let title = |id: &str| {
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::BOLD)
                .child(cx.text(id))
        };
        let none = templates.is_empty().then(|| {
            empty(
                "approval",
                cx.text("approvals.empty.templates"),
                Some(cx.text("approvals.templates.empty")),
                cx,
            )
        });
        let mine = column()
            .child(title("approvals.templates.yourTemplates"))
            .children(none);
        let lines: Vec<_> = templates
            .iter()
            .map(|one| self.draw_template(one, cx))
            .collect();
        let groups = [
            (true, "approvals.setup.quick"),
            (false, "approvals.templates.startersHeading"),
        ]
        .map(|(simple, id)| {
            let cards: Vec<_> = starters
                .iter()
                .filter(|one| one.simple == simple)
                .map(|one| self.draw_starter(one, manages, cx))
                .collect();
            (!cards.is_empty()).then(|| {
                column()
                    .gap(px(12.))
                    .child(
                        div()
                            .text_size(px(15.))
                            .font_weight(FontWeight::BOLD)
                            .child(cx.text(id)),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .items_stretch()
                            .gap(px(12.))
                            .children(cards),
                    )
            })
        });
        column()
            .gap(px(26.))
            .p(px(20.))
            .pb(px(88.))
            .child(quiet(cx.text("approvals.templates.subtitle"), cx))
            .child(mine.children(lines))
            .children(groups.into_iter().flatten())
            .into_any_element()
    }
}

impl Render for Templates {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some((designer, _)) = &self.designer {
            return div().size_full().child(designer.clone());
        }
        let new = self.about.read(cx).manages(cx).then(|| {
            Button::new("new-template")
                .primary()
                .icon(symbol("add"))
                .label(cx.text("approvals.templates.create"))
                .on_click(cx.listener(|this, _, _, cx| {
                    let begin = Begin::blank(this.category("general", cx), cx);
                    this.design(begin, cx);
                }))
                .named("new-template")
        });
        let body = self.draw_all(cx);
        column()
            .size_full()
            .child(
                main_head(cx)
                    .child(
                        div()
                            .flex_1()
                            .child(heading(cx.text("approvals.templates.heading"))),
                    )
                    .children(new),
            )
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .child(div().size_full().overflow_y_scrollbar().child(body))
                    .named("templates-page"),
            )
    }
}
