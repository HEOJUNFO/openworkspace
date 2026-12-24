//! The templates of the home, by what they are for, and the ones the approval center makes.

use super::Discover;
use crate::draw::{marks, pill, searched};
use gpui::{App, Context, Div, FontWeight, SharedString, div, prelude::*, px};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Language, Loaded, Named, Paints, Route, Words, open,
    parts::{card, column, quiet, row, symbol},
};
use serde_json::Value;

/// The topic of the approvals, which flows carry out and the approval center makes.
const APPROVALS: &str = "approvals";

/// The topics of the templates the workspace brings. The first owns the card; the others find it too.
const TOPICS: [(&str, &[&str]); 18] = [
    ("summarize", &["files", "ai"]),
    ("brief", &["reports", "files", "ai"]),
    ("research", &["reports", "ai"]),
    ("new-file", &["team", "files"]),
    ("reviewed-announcement", &["team"]),
    ("addressed-announcement", &["team"]),
    ("meeting-minutes", &["meetings", "ai"]),
    ("meeting-notes-doc", &["meetings", "files"]),
    ("meeting-action-tasks", &["tasks", "meetings"]),
    ("meeting-preparation", &["meetings", "ai"]),
    ("meeting-followup-calendar", &["meetings", "tasks"]),
    ("meeting-followup-mail", &["mail", "meetings"]),
    ("meeting-report-delivery", &["reports", "meetings"]),
    ("personal-weekly-report", &["reports", "files"]),
    ("personal-mail-followups", &["mail", "tasks"]),
    ("watch-sources-weekly", &["reports", "ai"]),
    ("org-database-sync", &["sync"]),
    ("org-api-sync", &["sync"]),
];

#[derive(Clone)]
pub(super) struct Template {
    pub id: String,
    category: String,
    pub name: SharedString,
    pub lead: SharedString,
    pub steps: Vec<SharedString>,
    pub definition: Option<Value>,
    missing: Option<String>,
}
impl Template {
    pub fn read(answer: &Value, cx: &App) -> Self {
        let text = |key: &str| answer[key].as_str().unwrap_or_default().to_owned();
        let id = text("id");
        let own = |part: &str, given: String| {
            cx.language()
                .text_if(&format!("flows.template.{id}.{part}"))
                .unwrap_or_else(|| given.into())
        };
        let steps = answer["steps"].as_array().into_iter().flatten().enumerate();
        Self {
            category: text("category"),
            name: own("name", text("name")),
            lead: own("description", text("description")),
            steps: steps
                .map(|(at, step)| {
                    own(
                        &format!("step{}", at + 1),
                        step.as_str().unwrap_or_default().to_owned(),
                    )
                })
                .collect(),
            definition: answer.get("definition").cloned(),
            missing: answer["missing"][0].as_str().map(str::to_owned),
            id,
        }
    }
    pub fn topics(&self) -> Vec<&'static str> {
        if let Some((_, topics)) = TOPICS.iter().find(|(id, _)| *id == self.id) {
            return topics.to_vec();
        }
        vec![match self.category.as_str() {
            "ai" => "ai",
            "files" => "files",
            _ => "other",
        }]
    }
    fn has(&self, query: &str, cx: &App) -> bool {
        let topics = self.topics().into_iter().map(|topic| topic_name(topic, cx));
        let all: Vec<_> = [self.name.clone(), self.lead.clone()]
            .into_iter()
            .chain(self.steps.iter().cloned())
            .chain(topics)
            .collect();
        all.join(" ").to_lowercase().contains(query)
    }
}
pub(super) fn topic_name(topic: &str, cx: &App) -> SharedString {
    cx.text(&format!("flows.templates.{topic}"))
}

/// An approval the approval center is ready to make.
pub(super) struct Approval {
    slug: String,
    name: SharedString,
    lead: SharedString,
}
impl Approval {
    pub fn read(answer: &Value, cx: &App) -> Self {
        let chinese = cx.language() == Language::Chinese;
        let text = |key: &str| answer[key].as_str().unwrap_or_default().to_owned();
        let said = |key: &str| {
            text(&if chinese {
                format!("{key}Zh")
            } else {
                key.to_owned()
            })
        };
        Self {
            slug: text("slug"),
            name: said("name").into(),
            lead: said("description").into(),
        }
    }
    fn has(&self, query: &str, cx: &App) -> bool {
        let all = [&self.name, &self.lead, &topic_name(APPROVALS, cx)];
        all.iter().any(|one| one.to_lowercase().contains(query))
    }
}

/// What a card of the home begins with: what is offered, and what it is for.
fn offer(name: SharedString, lead: SharedString, cx: &App) -> Div {
    let name = div().font_weight(FontWeight::BOLD).child(name);
    column().gap(px(8.)).child(name).child(quiet(lead, cx))
}
fn tile(offer: Div, cx: &App) -> Div {
    card(cx).w(px(330.)).p(px(16.)).child(offer)
}

impl Discover {
    pub(super) fn lacks(&self, template: &Template, cx: &App) -> Div {
        let why = template.missing.clone().map_or_else(
            || cx.text("flows.templates.unavailable"),
            SharedString::from,
        );
        div().text_size(px(12.)).child(why)
    }

    fn card(&self, template: &Template, cx: &mut Context<Self>) -> Div {
        let id = template.id.clone();
        let open = self.unfolded.as_ref() == Some(&id);
        let fold = {
            let id = id.clone();
            row()
                .id(SharedString::from(format!("steps {id}")))
                .relative()
                .gap(px(4.))
                .cursor_pointer()
                .text_size(px(13.))
                .text_color(cx.paint().primary)
                .child(
                    symbol(if open {
                        "keyboard_arrow_up"
                    } else {
                        "keyboard_arrow_down"
                    })
                    .size(px(18.)),
                )
                .child(cx.text("flows.chart.steps"))
                .on_click(cx.listener({
                    let id = id.clone();
                    move |this, _, _, cx| {
                        this.unfolded = (this.unfolded.as_ref() != Some(&id)).then(|| id.clone());
                        cx.notify();
                    }
                }))
                .named(format!("steps {id}"))
        };
        let steps = template.steps.iter().enumerate().map(|(at, step)| {
            row()
                .items_start()
                .gap(px(8.))
                .text_size(px(13.))
                .child(quiet(SharedString::from((at + 1).to_string()), cx))
                .child(div().min_w_0().child(step.clone()))
        });
        let named = cx.text_with(
            "flows.templates.useNamed",
            &[("name", template.name.clone().into())],
        );
        tile(
            offer(template.name.clone(), template.lead.clone(), cx)
                .children(
                    template
                        .definition
                        .as_ref()
                        .map(|definition| marks(definition, 5, cx)),
                )
                .child(fold)
                .when(open, |card| {
                    card.child(column().gap(px(4.)).children(steps))
                })
                .children(template.definition.is_none().then(|| {
                    self.lacks(template, cx)
                        .text_color(cx.paint().on_surface_variant)
                }))
                .child(
                    row().child(
                        Button::new(SharedString::from(format!("use {id}")))
                            .outline()
                            .disabled(template.definition.is_none())
                            .loading(self.making.as_ref() == Some(&id))
                            .label(cx.text("flows.templates.use"))
                            .accessibility_label(named)
                            .on_click(cx.listener({
                                let id = id.clone();
                                move |this, _, window, cx| this.start(&id, window, cx)
                            }))
                            .named(format!("use {id}")),
                    ),
                ),
            cx,
        )
    }

    /// The approval center makes these: it asks who decides what.
    fn approval(approval: &Approval, cx: &App) -> Div {
        let words = [("name", approval.name.clone().into())];
        let named = cx.text_with("flows.templates.useApprovalStarterNamed", &words);
        let id = format!("approval {}", approval.slug);
        let route = Route::of([APPROVALS, "templates"]).with("starter", &approval.slug);
        let button = Button::new(SharedString::from(id.clone()))
            .outline()
            .label(cx.text("flows.templates.useApprovalStarter"))
            .accessibility_label(named)
            .on_click(move |_, window, cx| open(route.clone(), window, cx))
            .named(id);
        let offer = offer(approval.name.clone(), approval.lead.clone(), cx);
        tile(offer.child(row().child(button)), cx)
    }

    pub(super) fn templates(&self, cx: &mut Context<Self>) -> Div {
        let query = self.search.read(cx).value().trim().to_lowercase();
        let mut topics: Vec<&'static str> = vec![];
        for topic in self.templates.iter().flat_map(Template::topics) {
            if !topics.contains(&topic) {
                topics.push(topic);
            }
        }
        // They have an answer of their own. Shown before the flows' templates, they would move under the pointer.
        let approvals: &[Approval] = match self.answer {
            Loaded::Waiting => &[],
            _ => &self.approvals,
        };
        topics.extend((!approvals.is_empty()).then_some(APPROVALS));
        let pills: Vec<_> = std::iter::once(None)
            .chain(topics.into_iter().map(Some))
            .map(|topic| {
                let label = topic.map_or_else(
                    || cx.text("flows.studio.all"),
                    |topic| topic_name(topic, cx),
                );
                let id = format!("topic {}", topic.unwrap_or("all"));
                pill(id, label, self.topic == topic, cx).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.topic = topic;
                        cx.notify();
                    },
                ))
            })
            .collect();
        let filtered = self.topic.is_some() || !query.is_empty();
        let clear = filtered.then(|| {
            Button::new("clear-filters")
                .ghost()
                .label(cx.text("flows.activity.clearFilters"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.topic = None;
                    this.search
                        .update(cx, |search, cx| search.set_value("", window, cx));
                    cx.notify();
                }))
                .named("clear-filters")
        });
        let mut groups: Vec<(&'static str, Vec<Div>)> = vec![];
        for template in &self.templates {
            let topics = template.topics();
            if self.topic.is_some_and(|topic| !topics.contains(&topic))
                || !query.is_empty() && !template.has(&query, cx)
            {
                continue;
            }
            let topic = self.topic.unwrap_or(topics[0]);
            let card = self.card(template, cx);
            match groups.iter_mut().find(|(known, _)| *known == topic) {
                Some((_, cards)) => cards.push(card),
                None => groups.push((topic, vec![card])),
            }
        }
        if self.topic.is_none_or(|topic| topic == APPROVALS) {
            let approvals = approvals.iter();
            let approvals = approvals.filter(|one| query.is_empty() || one.has(&query, cx));
            let cards: Vec<_> = approvals.map(|one| Self::approval(one, cx)).collect();
            groups.extend((!cards.is_empty()).then_some((APPROVALS, cards)));
        }
        let none = groups.is_empty() && !self.templates.is_empty();
        let groups = groups.into_iter().map(|(topic, cards)| {
            let head = div()
                .mt(px(16.))
                .mb(px(8.))
                .text_size(px(16.))
                .font_weight(FontWeight::BOLD)
                .child(topic_name(topic, cx));
            let cards = row().flex_wrap().items_start().gap(px(12.)).children(cards);
            column().child(head).child(cards)
        });
        let groups: Vec<_> = groups.collect();
        column()
            .gap(px(12.))
            .child(
                div()
                    .max_w(px(480.))
                    .child(searched("search-templates", &self.search)),
            )
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .children(pills)
                    .children(clear),
            )
            .children(none.then(|| quiet(cx.text("flows.catalog.empty"), cx)))
            .children(groups)
    }
}
