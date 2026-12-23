//! What the project leans on: other projects that come first, an earlier one to learn from, and the flows that work
//! for it.

use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, Render, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    input::InputState,
};
use ows_api::projects::project_get::Project;
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, Workspace, open,
    parts::{
        Ask, Pressed, card, column, confirm, empty, field, quiet, row, symbol, toast,
        toast_problem, waiting_rows,
    },
    people::person,
};
use serde_json::json;

use crate::{
    bits::{head, plain_chip, small},
    form::written,
    goal::{Goal, Record, bound, name_of, zone},
    link,
    reference::{Counts, PARTS},
    sources::{self, Item, Kind, PROJECT, Row, ms},
    task,
};

/// Which of the three sections it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Which {
    Related,
    Reference,
    Automation,
}
impl Which {
    fn kind(self) -> Kind {
        match self {
            Self::Related => Kind::Dependency,
            Self::Reference => Kind::Reference,
            Self::Automation => Kind::Flow,
        }
    }
    fn id(self) -> &'static str {
        match self {
            Self::Related => "related",
            Self::Reference => "reference",
            Self::Automation => "automation",
        }
    }
}

pub struct Links {
    goal: Entity<Goal>,
    which: Which,
    /// The link that is unfolded.
    shown: Option<String>,
    /// The flows of the earlier project that is unfolded.
    flows: Option<(String, Loaded<Vec<Item>>)>,
    busy: bool,
    _heard: Subscription,
}
impl Links {
    pub fn new(goal: Entity<Goal>, which: Which, cx: &mut Context<Self>) -> Self {
        let heard = cx.observe(&goal, |_, _, cx| cx.notify());
        Self {
            goal,
            which,
            shown: None,
            flows: None,
            busy: false,
            _heard: heard,
        }
    }
    fn unfold(&mut self, one: &Row, cx: &mut Context<Self>) {
        let id = one.binding.id.clone();
        self.shown = Some(id.clone()).filter(|id| self.shown.as_ref() != Some(id));
        let project = one.item.as_ref().and_then(|item| item.project.clone());
        if let (Some(project), Which::Reference, Some(_)) = (project, self.which, &self.shown) {
            self.flows = Some((id.clone(), Loaded::Waiting));
            let zone = zone(cx);
            cx.work(
                move |api| sources::rows(&api, &project, &[Kind::Flow], &zone, (0, 0)),
                move |this, rows, _| {
                    if this.flows.as_ref().is_some_and(|flows| flows.0 == id) {
                        let flows = rows.into_iter().filter_map(|row| row.item).collect();
                        this.flows = Some((id, Loaded::Ready(flows)));
                    }
                },
            );
        }
        cx.notify();
    }
    fn ask_unlink(&mut self, one: Row, name: String, window: &mut Window, cx: &mut Context<Self>) {
        let goal = self.goal.clone();
        let lead = if one.kind == Kind::Flow {
            "projects.links.unlinkFlow"
        } else {
            "projects.links.unlinkProject"
        };
        confirm(
            cx.text_with("projects.links.unlink", &[("name", name.into())]),
            cx.text(lead),
            cx.text("projects.links.remove"),
            true,
            move |window, cx| goal.update(cx, |goal, cx| goal.unlink(&one.binding, window, cx)),
            window,
            cx,
        );
    }
    /// Copies a flow of the earlier project: the copy is off until someone has looked at it.
    fn ask_copy(&mut self, flow: Item, window: &mut Window, cx: &mut Context<Self>) {
        let Some(goal) = self.goal.read(cx).ready() else {
            return;
        };
        let name = cx.text_with(
            "projects.panel.flowName",
            &[
                ("project", goal.title.clone().into()),
                ("flow", flow.title.clone().into()),
            ],
        );
        let line = cx.new(|cx| InputState::new(window, cx).default_value(name));
        let from = cx.text_with(
            "projects.links.copyFrom",
            &[("name", flow.title.clone().into())],
        );
        let (view, shown) = (cx.entity(), line.clone());
        Ask::new(
            cx.text("projects.links.copyTitle"),
            cx.text("projects.panel.copyFlow"),
        )
        .width(520.)
        .open(
            move |_, cx| {
                column()
                    .gap(px(12.))
                    .child(div().child(from.clone()))
                    .child(field(
                        cx.text("projects.links.copyName"),
                        written(&shown, "copy-name", false),
                        cx,
                    ))
                    .child(quiet(cx.text("projects.links.flowDraft"), cx))
                    .into_any_element()
            },
            move |window, cx| {
                let name = line.read(cx).value().trim().to_owned();
                if !name.is_empty() {
                    view.update(cx, |this, cx| this.copy(flow.id.clone(), name, window, cx));
                }
                false
            },
            window,
            cx,
        );
    }
    fn copy(&mut self, id: String, name: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        let goal = self.goal.read(cx);
        let (project, workspace) = (goal.id.clone(), goal.workspace());
        let copy = move |api: ows_client::Api| {
            let flow = api.call_value("automation.flow.get", &json!({ "id": id }))?;
            let input = json!({ "definition": flow["definition"], "name": name });
            let made = api.call_value("automation.flow.create", &input)?;
            let made = made["id"].as_str().unwrap_or_default().to_owned();
            let input = bound(&project, &workspace, Kind::Flow.resource(), &made);
            api.call_value(&format!("{PROJECT}.bind"), &input)
        };
        cx.work_in(window, copy, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(_) => {
                    window.close_dialog(cx);
                    toast(cx.text("projects.links.copySuccess"), window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            this.goal.update(cx, |goal, cx| goal.read(cx));
            cx.notify();
        });
    }

    fn draw_line(&self, one: &Row, edits: bool, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let Some(item) = &one.item else {
            let words = cx.text("projects.panel.unavailable");
            return row()
                .justify_between()
                .py(px(8.))
                .child(quiet(words.clone(), cx))
                .children(edits.then(|| self.draw_unlink(one, words.to_string(), cx)))
                .into_any_element();
        };
        let open = self.shown.as_ref() == Some(&one.binding.id);
        let when = match self.which {
            Which::Automation => match &item.run {
                None => cx.text("projects.links.never").to_string(),
                Some(run) => format!(
                    "{} \u{b7} {}",
                    cx.text(&format!("projects.panel.run.{}", run.state)),
                    cx.short(run.at)
                ),
            },
            which => {
                let project = item.project.as_ref();
                let date = project.and_then(|project| {
                    if which == Which::Reference {
                        project.archived_at.as_deref().and_then(ms)
                    } else {
                        project.deadline()
                    }
                });
                date.map_or("\u{2014}".into(), |at| cx.clock().date(at))
            }
        };
        let owner = item.owner.as_ref().map(|owner| {
            row()
                .gap(px(6.))
                .child(person(
                    &owner.id,
                    owner.name.clone(),
                    owner.picture.clone(),
                    22.,
                    cx,
                ))
                .child(div().truncate().child(owner.name.clone()))
        });
        let state = (!item.status.is_empty()).then(|| {
            plain_chip(
                cx.text(&format!("projects.panel.status.{}", item.status)),
                cx,
            )
        });
        let shown = one.clone();
        let line = row()
            .id(SharedString::from(format!("linked {}", one.binding.id)))
            .relative()
            .gap(px(10.))
            .px(px(8.))
            .py(px(8.))
            .rounded(px(8.))
            .pressed(paint.focus_ring)
            .hover(|line| line.bg(paint.surface_hover))
            .on_click(cx.listener(move |this, _, _, cx| this.unfold(&shown, cx)))
            .child(
                symbol(if open {
                    "keyboard_arrow_down"
                } else {
                    "chevron_right"
                })
                .size(px(18.)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(item.title.clone()),
            )
            .child(row().w(px(170.)).children(owner))
            .child(div().w(px(170.)).child(small(when, false, cx)))
            .child(row().w(px(90.)).children(state))
            .named(format!("linked {}", item.title));
        let more = open.then(|| self.draw_more(one, item, edits, cx));
        column()
            .border_t_1()
            .border_color(paint.outline_variant)
            .child(line)
            .children(more)
            .into_any_element()
    }
    fn draw_unlink(&self, one: &Row, name: String, cx: &mut Context<Self>) -> AnyElement {
        let gone = one.clone();
        let named = format!("unlink {name}");
        Button::new(SharedString::from(format!("unlink {}", one.binding.id)))
            .ghost()
            .small()
            .label(cx.text("projects.panel.unlink"))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.ask_unlink(gone.clone(), name.clone(), window, cx);
            }))
            .named(named)
            .into_any_element()
    }
    fn draw_more(&self, one: &Row, item: &Item, edits: bool, cx: &mut Context<Self>) -> AnyElement {
        let flow = self.which == Which::Automation;
        let label = if flow {
            "projects.links.openFlow"
        } else {
            "projects.links.openProject"
        };
        let see = item.route.clone().map(|to| {
            Button::new("open-linked")
                .outline()
                .small()
                .label(cx.text(label))
                .on_click(move |_, window, cx| open(to.clone(), window, cx))
                .named("open-linked")
        });
        let details = if flow {
            let words = if item.status == "disabled" {
                Some("projects.links.off")
            } else {
                item.current.map(|current| {
                    if current {
                        "projects.links.current"
                    } else {
                        "projects.links.changed"
                    }
                })
            };
            let run = item
                .run
                .as_ref()
                .filter(|run| !run.id.is_empty())
                .map(|run| {
                    let to = Route::of(["flows", "r", run.id.as_str()]);
                    Button::new("open-run")
                        .ghost()
                        .small()
                        .label(cx.text("projects.links.openRun"))
                        .on_click(move |_, window, cx| open(to.clone(), window, cx))
                });
            row()
                .gap(px(8.))
                .children(words.map(|words| quiet(cx.text(words), cx)))
                .children(run)
                .into_any_element()
        } else {
            match (&item.project, self.which) {
                (Some(project), Which::Reference) if project.state == "archived" => {
                    self.draw_preparation(one, project, edits, cx)
                }
                (Some(project), Which::Related) => draw_project(project, cx),
                _ => quiet(cx.text("projects.panel.unavailable"), cx).into_any_element(),
            }
        };
        let unlink = edits.then(|| self.draw_unlink(one, item.title.clone(), cx));
        column()
            .pl(px(36.))
            .pr(px(8.))
            .pb(px(12.))
            .gap(px(10.))
            .child(details)
            .child(row().gap(px(8.)).children(see).children(unlink))
            .into_any_element()
    }
    /// What the earlier project had, each to be made a task of, and its flows to be copied.
    fn draw_preparation(
        &self,
        one: &Row,
        past: &Arc<Project>,
        edits: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let counts = Counts::of(past).0;
        let faces = past
            .participants
            .iter()
            .take(12)
            .map(|person_| person(&person_.user_id, name_of(person_), None, 22., cx));
        let lines =
            PARTS
                .iter()
                .zip(counts)
                .filter(|part| part.1 > 0)
                .map(|((id, icon), count)| {
                    let title = cx.text(&format!("projects.panel.check.{id}"));
                    let words =
                        cx.text_with("projects.panel.precedent", &[("count", count.into())]);
                    let make = edits.then(|| {
                        let (goal, title) = (self.goal.clone(), title.to_string());
                        Button::new(SharedString::from(format!("prepare {id}")))
                            .ghost()
                            .small()
                            .label(cx.text("projects.panel.createTask"))
                            .on_click(move |_, window, cx| {
                                let draft = task::Draft {
                                    title: title.clone(),
                                    ..task::Draft::default()
                                };
                                task::create(&goal, draft, window, cx);
                            })
                            .named(format!("prepare {id}"))
                    });
                    row()
                        .gap(px(10.))
                        .py(px(2.))
                        .child(symbol(icon).size(px(18.)))
                        .child(div().flex_1().child(title))
                        .child(small(words, false, cx))
                        .children(make)
                });
        let flows = self
            .flows
            .as_ref()
            .filter(|flows| flows.0 == one.binding.id);
        let flows = flows
            .and_then(|flows| flows.1.ready())
            .filter(|flows| !flows.is_empty());
        let flows = flows.map(|flows| {
            let lines = flows.iter().map(|flow| {
                let taken = flow.clone();
                let copy = edits.then(|| {
                    Button::new(SharedString::from(format!("copy {}", flow.id)))
                        .ghost()
                        .small()
                        .label(cx.text("projects.panel.copyFlow"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.ask_copy(taken.clone(), window, cx);
                        }))
                        .named(format!("copy {}", flow.title))
                });
                row()
                    .gap(px(10.))
                    .child(symbol("account_tree").size(px(18.)))
                    .child(div().flex_1().child(flow.title.clone()))
                    .children(copy)
            });
            column()
                .gap(px(6.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(cx.text("projects.links.workflows")),
                )
                .child(quiet(cx.text("projects.panel.flowCopyNotice"), cx))
                .children(lines.collect::<Vec<_>>())
        });
        let plan = cx.text_with(
            "projects.panel.plan",
            &[("title", past.title.clone().into())],
        );
        column()
            .gap(px(8.))
            .child(div().font_weight(FontWeight::MEDIUM).child(plan))
            .child(
                row()
                    .flex_wrap()
                    .gap(px(4.))
                    .child(quiet(cx.text("projects.links.historyPeople"), cx))
                    .children(faces.collect::<Vec<_>>()),
            )
            .children(lines.collect::<Vec<_>>())
            .child(quiet(cx.text("projects.panel.noCopy"), cx))
            .children(flows)
            .into_any_element()
    }
}
fn draw_project(project: &Project, cx: &App) -> AnyElement {
    let note = project
        .archive_snapshot
        .as_ref()
        .and_then(|kept| kept["note"].as_str());
    let note = note.filter(|note| !note.is_empty()).map(|note| {
        quiet(
            cx.text_with(
                "projects.panel.archiveNote",
                &[("note", note.to_owned().into())],
            ),
            cx,
        )
    });
    let faces = project
        .participants
        .iter()
        .take(12)
        .map(|one| person(&one.user_id, name_of(one), None, 22., cx));
    column()
        .gap(px(8.))
        .children(project.summary.clone().map(|summary| div().child(summary)))
        .children(note)
        .child(
            row()
                .flex_wrap()
                .gap(px(4.))
                .child(quiet(cx.text("projects.links.team"), cx))
                .children(faces.collect::<Vec<_>>()),
        )
        .into_any_element()
}

impl Render for Links {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(goal) = self.goal.read(cx).ready() else {
            return column();
        };
        let (edits, kind) = (goal.editable(), self.which.kind());
        let loaded = self.goal.read(cx).rows.ready().is_some();
        let rows = self.goal.read(cx).all();
        let rows = rows
            .iter()
            .filter(|row| row.kind == kind)
            .cloned()
            .collect::<Vec<_>>();
        // One earlier project is what the section is about, so it is open at once.
        if self.which == Which::Reference && rows.len() == 1 && self.flows.is_none() {
            self.shown = None;
            self.unfold(&rows[0], cx);
        }
        let add = edits.then(|| {
            let goal = self.goal.clone();
            Button::new("link-more")
                .outline()
                .small()
                .icon(symbol("link").size(px(16.)))
                .label(cx.text(&format!("projects.panel.add.{}", kind.id())))
                .disabled(self.busy)
                .on_click(move |_, window, cx| link::open(&goal, kind, window, cx))
                .named("link-more")
        });
        let flows = (self.which == Which::Automation).then(|| {
            let ask = Workspace::of(cx).has("copilot").then(|| {
                Button::new("ask-secretary")
                    .ghost()
                    .small()
                    .icon(symbol("wand_stars").size(px(16.)))
                    .label(cx.text("projects.secretary.workflow"))
                    .on_click(|_, window, cx| {
                        let words = cx.text("projects.secretary.flowPrompt").to_string();
                        open(Route::of(["copilot"]).with("prompt", words), window, cx);
                    })
                    .named("ask-secretary")
            });
            row().gap(px(6.)).children(ask.filter(|_| edits)).child(
                Button::new("open-studio")
                    .ghost()
                    .small()
                    .label(cx.text("projects.panel.studio"))
                    .on_click(|_, window, cx| open(Route::of(["flows", "mine"]), window, cx))
                    .named("open-studio"),
            )
        });
        let hint = match self.which {
            Which::Related => "projects.links.relatedHint",
            Which::Reference => "projects.links.referenceHint",
            Which::Automation => "projects.links.flowHint",
        };
        let last = match self.which {
            Which::Related => "projects.links.deadline",
            Which::Reference => "projects.links.archiveDate",
            Which::Automation => "projects.links.lastRun",
        };
        let first = if self.which == Which::Automation {
            "projects.links.flow"
        } else {
            "projects.links.project"
        };
        let body = if rows.is_empty() && !loaded {
            waiting_rows(3)
        } else if rows.is_empty() {
            let words = cx.text(&format!("projects.panel.empty.{}", self.which.id()));
            empty(kind.icon(), words, None, cx).h(px(200.))
        } else {
            let title = |label: &str, cx: &App| small(cx.text(label), false, cx);
            column()
                .child(
                    row()
                        .gap(px(10.))
                        .px(px(8.))
                        .pb(px(6.))
                        .child(div().w(px(18.)))
                        .child(title(first, cx).flex_1())
                        .child(title("projects.links.owner", cx).w(px(170.)))
                        .child(title(last, cx).w(px(170.)))
                        .child(title("projects.links.state", cx).w(px(90.))),
                )
                .children(
                    rows.iter()
                        .map(|one| self.draw_line(one, edits, cx))
                        .collect::<Vec<_>>(),
                )
        };
        let title = cx.text(&format!("projects.panel.title.{}", self.which.id()));
        column().child(
            card(cx)
                .p(px(16.))
                .gap(px(10.))
                .child(head(title, row().gap(px(6.)).children(flows).children(add)))
                .child(quiet(cx.text(hint), cx))
                .child(body),
        )
    }
}
