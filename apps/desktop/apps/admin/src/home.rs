//! What the console begins with: what is left to set up, what needs attention, what is set, and every section. And the
//! services the organization has, that can be turned on and off.

use crate::{
    catalog::{Made, Section},
    console::places,
    known::Known,
};
use gpui::{AnyElement, App, Context, IntoElement, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    switch::Switch,
};
use ows_api::{
    admin::{
        IncidentList, IncidentListInput, SetupGet, SetupGetInput, SetupGetOutput, SetupStepDismiss,
        SetupStepDismissInput, incident_get::Incident, setup_get::Step,
    },
    workspace::{ModuleList, ModuleListInput, ModuleTurn, ModuleTurnInput},
};
use ows_ui::{
    Named, Paints, Route, Words, Workspace,
    board::{Board, Body, Reading, Sheet, reading},
    cards::{Tone, block, figure, figures, front, line, lines, state},
    open,
    parts::{Parts, column, heading, quiet, row, symbol},
    workspace::open_in_browser,
};

/// How many places of a section are shown before the rest is asked for.
const FEW: usize = 5;

pub struct Home {
    all: Vec<Section>,
}
pub struct Front {
    /// None where the person has no part in setting up.
    setup: Option<SetupGetOutput>,
    /// None where the person does not look after incidents.
    incidents: Option<Vec<Incident>>,
}
impl Made for Home {
    fn new(_: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let known = Known::entity(cx);
        cx.observe(&known, |_, _, cx| cx.notify()).detach();
        Self { all: vec![] }
    }
}
impl Home {
    pub fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Made::new(window, cx)
    }
}

impl Sheet for Home {
    type Read = Front;
    const FOLLOWS: &'static [&'static str] = &["admin."];

    fn read(&self, _: &Route, _: &App) -> Reading<Front> {
        reading(|api| {
            Ok(Front {
                setup: api.call::<SetupGet>(&SetupGetInput::default()).ok(),
                incidents: api.call::<IncidentList>(&IncidentListInput::default()).ok(),
            })
        })
    }
    fn title(&self, _: Option<&Front>, cx: &App) -> SharedString {
        cx.text("admin.welcome")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.lead"))
    }
    fn draw(
        board: &Board<Self>,
        read: &Front,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts: Parts = vec![];
        parts.extend(read.setup.as_ref().and_then(|setup| draw_setup(setup, cx)));
        parts.push(draw_summary(read, cx));
        let places = places(cx);
        let cards = Section::ALL.into_iter().filter_map(|section| {
            let mine: Vec<_> = places
                .iter()
                .filter(|place| place.section == section)
                .collect();
            if mine.is_empty() {
                return None;
            }
            let all = board.sheet.all.contains(&section);
            let most = if all { mine.len() } else { FEW };
            let rest = mine.len() > FEW;
            let rows = mine.iter().take(most).map(|place| {
                let route = place.route.clone();
                row()
                    .id(SharedString::from(format!("card {}", place.id)))
                    .relative()
                    .py(px(5.))
                    .cursor_pointer()
                    .text_color(cx.paint().primary)
                    .hover(|row| row.underline())
                    .child(div().truncate().child(place.name.clone()))
                    .on_click(move |_, window, cx| open(route.clone(), window, cx))
                    .named(format!("card {}", place.id))
            });
            let rows: Vec<_> = rows.collect();
            Some(
                column()
                    .w(px(280.))
                    .flex_grow_1()
                    .p(px(16.))
                    .gap(px(4.))
                    .bg(cx.paint().surface)
                    .border_1()
                    .border_color(cx.paint().outline_variant)
                    .rounded(px(8.))
                    .child(
                        row()
                            .gap(px(8.))
                            .pb(px(4.))
                            .child(symbol(section.icon()).size(px(20.)))
                            .child(heading(section.name(cx))),
                    )
                    .children(rows)
                    .when(rest, |card| {
                        let label = if all {
                            cx.text("admin.nav.less")
                        } else {
                            cx.text_with("admin.nav.all", &[("count", mine.len().into())])
                        };
                        let id = SharedString::from(format!("all {}", section.id()));
                        card.child(
                            row().child(
                                Button::new(id.clone())
                                    .ghost()
                                    .small()
                                    .label(label)
                                    .on_click(cx.listener(move |board, _, _, cx| {
                                        let all = &mut board.sheet.all;
                                        match all.iter().position(|one| *one == section) {
                                            Some(at) => drop(all.remove(at)),
                                            None => all.push(section),
                                        }
                                        cx.notify();
                                    }))
                                    .named(id),
                            ),
                        )
                    }),
            )
        });
        let cards: Vec<_> = cards.collect();
        parts.push(
            row()
                .items_start()
                .flex_wrap()
                .gap(px(12.))
                .children(cards)
                .into_any_element(),
        );
        Body::Parts(parts)
    }
}

/// A step's name in the person's language: the texts know the steps there are, and the server says those of others.
fn step_text(step: &Step, part: &str, server: &str, cx: &App) -> SharedString {
    let id = step.id.split('.').nth(1).unwrap_or_default();
    let id = format!("admin.{}.setup.{id}.{part}", step.module);
    let language = Workspace::of(cx).clock.language;
    language
        .text_if(&id)
        .unwrap_or_else(|| server.to_owned().into())
}

fn draw_setup(setup: &SetupGetOutput, cx: &mut Context<Board<Home>>) -> Option<AnyElement> {
    let left: Vec<&Step> = setup
        .steps
        .iter()
        .filter(|step| step.state != "done" && step.state != "dismissed")
        .collect();
    if left.is_empty() {
        return None;
    }
    let rows: Parts = left
        .iter()
        .map(|step| {
            let waits: Vec<_> = step
                .waiting_for
                .iter()
                .map(|id| {
                    let other = setup.steps.iter().find(|step| step.id == *id);
                    other.map_or_else(
                        || id.clone(),
                        |step| step_text(step, "title", &step.title, cx).into(),
                    )
                })
                .collect();
            let stands = if !waits.is_empty() {
                cx.text_with(
                    "admin.setup.waitingFor",
                    &[("steps", waits.join(", ").into())],
                )
            } else if step.state == "later" {
                cx.text("admin.setup.later")
            } else {
                cx.text("admin.setup.todo")
            };
            let mut back: Parts = vec![];
            if step.required != Some(true) {
                let id = step.id.clone();
                back.push(
                    Button::new(SharedString::from(format!("dismiss {id}")))
                        .ghost()
                        .small()
                        .label(cx.text("admin.setup.dismiss"))
                        .on_click(cx.listener(move |board, _, window, cx| {
                            let step = id.clone();
                            board.act("", window, cx, move |api| {
                                api.call::<SetupStepDismiss>(&SetupStepDismissInput { step })
                            });
                        }))
                        .named(format!("dismiss {}", step.id))
                        .into_any_element(),
                );
            }
            // The set-up is a walk through pages the browser has; the console leads into it.
            let route = Route::of(["setup"]).with("step", &step.id);
            back.push(
                Button::new(SharedString::from(format!("continue {}", step.id)))
                    .outline()
                    .small()
                    .icon(symbol("open_in_new"))
                    .label(cx.text("admin.setup.continue"))
                    .tooltip(cx.text("admin.opensInBrowser"))
                    .on_click(move |_, _, cx| open_in_browser(&route, cx))
                    .named(format!("continue {}", step.id))
                    .into_any_element(),
            );
            let lead = step_text(step, "description", &step.description, cx);
            line(
                Some(front("checklist", cx)),
                step_text(step, "title", &step.title, cx),
                [lead, stands],
                back,
                cx,
            )
            .into_any_element()
        })
        .collect();
    let lead = cx.text_with("admin.setup.lead", &[("count", left.len().into())]);
    Some(
        block(cx.text("admin.setup.title"), Some(lead), vec![], cx)
            .child(lines(rows, cx))
            .relative()
            .named("setup")
            .into_any_element(),
    )
}

fn draw_summary(read: &Front, cx: &mut Context<Board<Home>>) -> AnyElement {
    let mut parts: Parts = vec![];
    if let Some(incidents) = &read.incidents {
        let open_ones = incidents
            .iter()
            .filter(|incident| incident.resolved_at.is_none())
            .count();
        parts.push(
            figure(
                cx.text("admin.home.incidents"),
                open_ones.to_string(),
                None,
                cx,
            )
            .id("incidents")
            .cursor_pointer()
            .on_click(|_, window, cx| {
                open(Route::of(["admin", "p", "console.alerts"]), window, cx);
            })
            .named("incidents")
            .into_any_element(),
        );
    }
    if let Some(settings) = Known::of(cx).settings.ready() {
        let set = settings
            .iter()
            .filter(|setting| setting.effective.source == "organization")
            .count();
        let locked = settings
            .iter()
            .filter(|setting| setting.effective.locked.is_some())
            .count();
        let count = |count: usize| cx.text_with("admin.settingCount", &[("count", count.into())]);
        parts.push(
            figure(cx.text("admin.summary.organization"), count(set), None, cx).into_any_element(),
        );
        parts.push(
            figure(cx.text("admin.summary.locked"), count(locked), None, cx).into_any_element(),
        );
    }
    if let Some(size) = Known::setting("files.maxUploadMegabytes", cx)
        .and_then(|setting| setting.effective.value.as_ref())
        .and_then(serde_json::Value::as_i64)
    {
        let size = cx.text_with("admin.summary.megabytes", &[("size", size.into())]);
        parts.push(
            figure(cx.text("admin.summary.upload"), size, None, cx)
                .id("upload-limit")
                .cursor_pointer()
                .on_click(|_, window, cx| open(Route::of(["admin", "files"]), window, cx))
                .into_any_element(),
        );
    }
    figures(parts).into_any_element()
}

/// Apps, Overview: every service of the server, and whether the organization's people have it.
pub struct Services;
impl Made for Services {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}
impl Sheet for Services {
    type Read = Vec<ows_api::workspace::module_list::Module>;
    const FOLLOWS: &'static [&'static str] = &["workspace.module"];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        reading(|api| api.call::<ModuleList>(&ModuleListInput::default()))
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.page.console.apps")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.overview.lead"))
    }
    fn draw(
        board: &Board<Self>,
        read: &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let language = Workspace::of(cx).clock.language.tag();
        // The service for files stands for Drive here, with the shared drives in it.
        let mut services: Vec<_> = read.iter().filter(|one| one.id != "drive").collect();
        services.sort_by_key(|one| match one.state.as_str() {
            "running" => 0,
            "not_loaded" => 1,
            _ => 2,
        });
        let rows: Parts = services
            .into_iter()
            .map(|service| {
                let translated = service.translations.as_ref();
                let name = translated
                    .and_then(|names| names.get(language))
                    .or(service.name.as_ref())
                    .unwrap_or(&service.id)
                    .clone();
                let running = service.state == "running";
                let on = service.on != Some(false);
                let essential = service.essential == Some(true);
                let mut back: Parts = vec![];
                if !running {
                    let text = cx.text(&format!("admin.status.{}", service.state));
                    back.push(state(text, Tone::Plain, cx).into_any_element());
                } else {
                    let label = cx.text(if on {
                        "admin.overview.onForEveryone"
                    } else {
                        "admin.overview.offForEveryone"
                    });
                    let (id, title) = (service.id.clone(), name.clone());
                    back.push(quiet(label, cx).into_any_element());
                    back.push(
                        div()
                            .relative()
                            .child(
                                Switch::new(SharedString::from(format!("turn {}", service.id)))
                                    .checked(on)
                                    .disabled(essential || board.busy)
                                    .accessibility_label(cx.text_with(
                                        "admin.overview.turn",
                                        &[("service", name.clone().into())],
                                    ))
                                    .on_click(cx.listener(move |board, on: &bool, window, cx| {
                                        turn(board, &id, &title, *on, window, cx);
                                    })),
                            )
                            .named(format!("turn {}", service.id))
                            .into_any_element(),
                    );
                }
                let version = format!("{} \u{b7} {}", service.id, service.version);
                let under = [
                    version.into(),
                    if essential {
                        cx.text("admin.overview.essential")
                    } else {
                        SharedString::default()
                    },
                ];
                line(None, name, under, back, cx).into_any_element()
            })
            .collect();
        Body::Parts(vec![lines(rows, cx).into_any_element()])
    }
}

/// Turning a service off takes an app from everyone: that is asked first. Turning it on is not.
fn turn(
    board: &mut Board<Services>,
    module: &str,
    name: &str,
    on: bool,
    window: &mut Window,
    cx: &mut Context<Board<Services>>,
) {
    let input = ModuleTurnInput {
        module: module.to_owned(),
        on,
    };
    if on {
        return board.act("ui.saved", window, cx, move |api| {
            api.call::<ModuleTurn>(&input)
        });
    }
    let given = [
        ("service", name.into()),
        ("name", Known::organization_name(cx).to_string().into()),
    ];
    let words = (
        cx.text_with("admin.services.off.title", &given),
        cx.text_with("admin.services.off.lead", &given),
        cx.text("admin.services.off"),
    );
    board.sure(words, true, "ui.saved", window, cx, move |api| {
        api.call::<ModuleTurn>(&input)
    });
}
