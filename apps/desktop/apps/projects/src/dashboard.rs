//! One project: what it is called and how it stands, what may be done with all of it, and its sections.

use std::collections::HashMap;

use gpui::{
    AnyView, App, AppContext, Context, Div, Entity, EventEmitter, IntoElement, KeyDownEvent,
    Render, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Selectable, Sizable,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
};
use ows_api::projects::project_get::Project;
use ows_ui::{
    Loaded, Named, Paints, Route, When, Words, open,
    parts::{
        chip, column, empty, failed, heading, icon_button, menu_item, pane, quiet, row, symbol,
        waiting_rows,
    },
    people::person,
};

use crate::{
    actions,
    approvals::Requests,
    bits::place,
    communication::Communication,
    form,
    goal::{self, Goal, Record, me, name_of, role_text, state_text},
    graph::Graph,
    links::{Links, Which},
    materials::keep_shown,
    overview::Overview,
    progress::Progressing,
    report,
    review::Review,
    share,
    team::Team,
};

pub const SECTIONS: [&str; 6] = [
    "overview",
    "communication",
    "people",
    "progress",
    "approvals",
    "graph",
];
pub const MORE: [&str; 4] = ["related", "reference", "review", "automation"];
/// How many faces stand beside the title.
const FACES: usize = 3;

/// Opens the dialog that changes what the project says of itself.
pub fn change(goal: &Entity<Goal>, window: &mut Window, cx: &mut App) {
    let of = goal.read(cx).ready();
    let goal = goal.clone();
    let again = move |_: &mut Window, cx: &mut App| goal.update(cx, |goal, cx| goal.read(cx));
    form::edit(of, again, window, cx);
}

pub struct Dashboard {
    goal: Entity<Goal>,
    section: &'static str,
    /// What was opened stays as it was: notes that are being written, a place on the timeline.
    sections: HashMap<&'static str, AnyView>,
    progress: Option<Entity<Progressing>>,
    graph: Option<Entity<Graph>>,
    /// A linked version of a file a route asks for, until the project is there.
    material: Option<String>,
    gone: bool,
    _heard: [Subscription; 2],
}
/// The project is called something else, or it is not there any more.
pub struct Changed;
impl EventEmitter<Changed> for Dashboard {}

impl Dashboard {
    pub fn new(id: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let goal = cx.new(|cx| Goal::new(id, cx));
        let heard = [
            cx.observe_in(&goal, window, |this, _, window, cx| {
                this.show_material(window, cx);
                cx.notify();
            }),
            cx.subscribe(&goal, |this, _, said, cx| match said {
                goal::Said::Gone => {
                    this.gone = true;
                    this.sections.clear();
                    (this.progress, this.graph) = (None, None);
                    cx.emit(Changed);
                    cx.notify();
                }
            }),
        ];
        Self {
            goal,
            section: SECTIONS[0],
            sections: HashMap::new(),
            progress: None,
            graph: None,
            material: None,
            gone: false,
            _heard: heard,
        }
    }
    pub fn id(&self, cx: &App) -> String {
        self.goal.read(cx).id.clone()
    }
    /// Whether the schedule or the graph asks for the whole window.
    pub fn wide(&self, cx: &App) -> bool {
        self.goal.read(cx).wide && ["progress", "graph"].contains(&self.section)
    }
    pub fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        let wanted = route.get("section").unwrap_or_default();
        let known = SECTIONS.iter().chain(&MORE).find(|one| **one == wanted);
        let day = route.get("on").and_then(|day| day.parse().ok());
        self.section = known.copied().unwrap_or(if day.is_some() {
            "progress"
        } else {
            SECTIONS[0]
        });
        self.prepare(window, cx);
        if let (Some(day), Some(progress)) = (day, &self.progress) {
            progress.update(cx, |progress, cx| progress.show_day(day, cx));
        }
        if let (Some(key), Some(graph)) = (route.get("focus"), &self.graph) {
            graph.update(cx, |graph, cx| graph.focus(key, cx));
        }
        self.material = route.get("material").map(str::to_owned);
        self.show_material(window, cx);
        cx.notify();
    }
    /// Makes the section that is shown, once.
    fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let section = self.section;
        if self.sections.contains_key(section) {
            return;
        }
        let goal = self.goal.clone();
        let view: AnyView = match section {
            "communication" => cx.new(|cx| Communication::new(goal, cx)).into(),
            "people" => cx.new(|cx| Team::new(goal, cx)).into(),
            "progress" => {
                let progress = cx.new(|cx| Progressing::new(goal, window, cx));
                self.progress = Some(progress.clone());
                progress.into()
            }
            "approvals" => cx.new(|cx| Requests::new(goal, cx)).into(),
            "graph" => {
                let graph = cx.new(|cx| Graph::new(goal, window, cx));
                self.graph = Some(graph.clone());
                graph.into()
            }
            "related" => cx.new(|cx| Links::new(goal, Which::Related, cx)).into(),
            "reference" => cx.new(|cx| Links::new(goal, Which::Reference, cx)).into(),
            "automation" => cx.new(|cx| Links::new(goal, Which::Automation, cx)).into(),
            "review" => cx.new(|cx| Review::new(goal, window, cx)).into(),
            _ => cx.new(|cx| Overview::new(goal, window, cx)).into(),
        };
        self.sections.insert(section, view);
    }
    fn show_material(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(goal) = self.goal.read(cx).ready() else {
            return;
        };
        let Some(id) = self.material.take() else {
            return;
        };
        if let Some(binding) = goal.bindings.iter().find(|one| one.id == id).cloned() {
            window.defer(cx, move |window, cx| keep_shown(&binding, window, cx));
        }
    }

    fn draw_head(&self, goal: &Project, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let (owns, manages, active) = (goal.owner_id == me(cx), goal.manages(), goal.active());
        let held = goal.keeps() == Some(true);
        let state = match goal.state.as_str() {
            "active" => (paint.success_container, paint.on_success_container),
            "archived" => (paint.surface_container_high, paint.on_surface_variant),
            _ => (paint.error_container, paint.on_error_container),
        };
        let role = goal.person(&me(cx)).map(|person| {
            chip(
                role_text(&person.role, cx),
                paint.primary_container,
                paint.on_primary_container,
            )
        });
        let due = goal.deadline().map(|at| {
            let now = cx.clock().now().timestamp().as_millisecond();
            let words = cx.text_with(
                "projects.workspace.deadlineDue",
                &[("when", cx.long(at).into())],
            );
            quiet(words, cx).when(at < now && active, |due| due.text_color(paint.error))
        });
        let more = goal.participants.len().saturating_sub(FACES);
        let faces = goal
            .participants
            .iter()
            .take(FACES)
            .map(|one| person(&one.user_id, name_of(one), None, 26., cx));
        let shared = self.goal.clone();
        let label = if manages {
            "projects.workspace.shareButton"
        } else {
            "projects.workspace.accessButton"
        };
        let access = row()
            .gap(px(4.))
            .children(faces.collect::<Vec<_>>())
            .children((more > 0).then(|| quiet(format!("+{more}"), cx)))
            .child(
                Button::new("share-project")
                    .outline()
                    .small()
                    .icon(symbol("person_add").size(px(16.)))
                    .label(cx.text(label))
                    .on_click(move |_, window, cx| share::open(&shared, window, cx))
                    .named("share-project"),
            );
        let changed = self.goal.clone();
        let edit = (manages && active).then(|| {
            icon_button("edit-project", "edit", cx.text("projects.edit"))
                .on_click(move |_, window, cx| change(&changed, window, cx))
                .named("edit-project")
        });
        let told = self.goal.clone();
        let tell = goal.editable().then(|| {
            Button::new("make-report")
                .primary()
                .small()
                .icon(symbol("description").size(px(16.)))
                .label(cx.text("projects.workspace.generateReportCta"))
                .on_click(move |_, window, cx| report::open(&told, window, cx))
                .named("make-report")
        });
        let (entity, id) = (self.goal.clone(), goal.id.clone());
        let removes = owns && goal.state == "archived" && !held;
        let menu = icon_button(
            "project-more",
            "more_vert",
            cx.text("projects.workspace.actions"),
        )
        .dropdown_menu(move |menu, _, cx| {
            let act = |then: fn(&Entity<Goal>, &mut Window, &mut App)| {
                let goal = entity.clone();
                move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                    then(&goal, window, cx)
                }
            };
            let id = id.clone();
            let menu = menu.item(
                menu_item(
                    "copy-project-link",
                    "link",
                    cx.text("projects.workspace.shareCopyLink"),
                )
                .on_click(move |_, window, cx| share::copy_link(&id, window, cx)),
            );
            let menu = menu.when(manages && active, |menu| {
                menu.item(
                    menu_item("archive-project", "archive", cx.text("projects.archive"))
                        .on_click(act(actions::archive)),
                )
            });
            let menu = menu.when(manages && !active, |menu| {
                menu.item(
                    menu_item("reopen-project", "refresh", cx.text("projects.reopen"))
                        .on_click(act(actions::reopen)),
                )
            });
            menu.when(removes, |menu| {
                menu.item(
                    menu_item("delete-project", "delete", cx.text("projects.delete"))
                        .on_click(act(actions::remove)),
                )
            })
        });
        let menu = div().relative().child(menu).named("project-more");
        let about = goal
            .summary
            .clone()
            .filter(|words| !words.trim().is_empty());
        let about = about.map(|words| {
            quiet(words.replace('\n', " "), cx)
                .max_w(px(700.))
                .truncate()
        });
        column()
            .flex_none()
            .gap(px(6.))
            .px(px(20.))
            .pt(px(12.))
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        icon_button("back-to-projects", "arrow_back", cx.text("projects.back"))
                            .on_click(|_, window, cx| open(Route::of(["projects"]), window, cx))
                            .named("back-to-projects"),
                    )
                    .child(heading(goal.title.clone()).text_size(px(18.)))
                    .child(chip(state_text(&goal.state, cx), state.0, state.1))
                    .children(role)
                    .children(due)
                    .child(div().flex_1())
                    .child(access)
                    .children(edit)
                    .children(tell)
                    .child(menu),
            )
            .children(about.map(|about| div().pl(px(38.)).child(about)))
    }
    fn draw_sections(&self, goal: &Project, cx: &App) -> Div {
        let paint = cx.paint();
        let id = goal.id.clone();
        let tab = |section: &'static str| {
            let on = self.section == section;
            let to = place(&id, section);
            div()
                .border_b_2()
                .border_color(if on {
                    paint.primary
                } else {
                    gpui::transparent_black()
                })
                .pb(px(4.))
                .child(
                    Button::new(section)
                        .ghost()
                        .small()
                        .selected(on)
                        .label(cx.text(&format!("projects.nav.{section}")))
                        .on_click(move |_, window, cx| open(to.clone(), window, cx))
                        .named(format!("section {section}")),
                )
        };
        let extra = MORE.contains(&self.section);
        let label = if extra {
            cx.text(&format!("projects.nav.{}", self.section))
        } else {
            cx.text("projects.nav.more")
        };
        let project = id.clone();
        let more = Button::new("more-sections")
            .ghost()
            .small()
            .selected(extra)
            .label(label)
            .icon(symbol("keyboard_arrow_down").size(px(14.)))
            .dropdown_menu(move |menu, _, cx| {
                MORE.iter().fold(menu, |menu, section| {
                    let to = place(&project, section);
                    let icon = match *section {
                        "related" => "link",
                        "reference" => "history",
                        "review" => "fact_check",
                        _ => "account_tree",
                    };
                    menu.item(
                        menu_item(
                            format!("section {section}"),
                            icon,
                            cx.text(&format!("projects.nav.{section}")),
                        )
                        .on_click(move |_, window, cx| open(to.clone(), window, cx)),
                    )
                })
            });
        let more = div().relative().child(more).named("more-sections");
        row()
            .flex_none()
            .gap(px(2.))
            .px(px(16.))
            .pt(px(8.))
            .border_b_1()
            .border_color(paint.outline_variant)
            .children(SECTIONS.map(tab))
            .child(
                div()
                    .border_b_2()
                    .border_color(if extra {
                        paint.primary
                    } else {
                        gpui::transparent_black()
                    })
                    .pb(px(4.))
                    .child(more),
            )
    }
}
impl Render for Dashboard {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = column().relative().size_full();
        if self.gone {
            let back = Button::new("back-to-projects")
                .outline()
                .label(cx.text("projects.back"))
                .on_click(|_, window, cx| open(Route::of(["projects"]), window, cx))
                .named("back-to-projects");
            return page.child(
                empty(
                    "folder_open",
                    cx.text("projects.workspace.notFound"),
                    None,
                    cx,
                )
                .child(row().justify_center().pt(px(12.)).child(back)),
            );
        }
        let goal = match &self.goal.read(cx).record {
            Loaded::Waiting => return page.child(waiting_rows(8)),
            Loaded::Failed(error) => {
                let error = error.clone();
                let again =
                    cx.listener(|this, _, _, cx| this.goal.update(cx, |goal, cx| goal.read(cx)));
                return page.child(failed(&error, again, cx));
            }
            Loaded::Ready(goal) => goal.clone(),
        };
        let section = self.sections.get(self.section).cloned();
        if self.wide(cx) {
            let narrow = cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    this.goal.update(cx, |goal, cx| goal.widen(false, cx));
                }
            });
            return page.on_key_down(narrow).child(pane(
                format!("project {}", self.section),
                f32::MAX,
                column().children(section),
            ));
        }
        page.child(self.draw_head(&goal, cx))
            .child(self.draw_sections(&goal, cx))
            .child(pane(
                format!("project {}", self.section),
                1180.,
                column().children(section),
            ))
    }
}
