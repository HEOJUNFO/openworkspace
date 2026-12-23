//! Account, Feature suites: the parts of the workspace that are turned on and off as a whole.

use crate::common::*;
use gpui_component::switch::Switch;
use ows_api::admin::{
    FeatureSuitesList, FeatureSuitesListInput, FeatureSuitesListOutput as State, FeatureSuitesSet,
    FeatureSuitesSetInput, FeatureSuitesSetOutput as Turned, feature_suites_list::Suite,
};

const GROUPS: [&str; 4] = ["workspace", "projects", "policies", "ai"];

pub struct Suites;
impl Made for Suites {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

/// The name of a suite in the reader's language, or the server's.
fn named(id: &str, server: &str, part: &str, cx: &App) -> SharedString {
    let key = format!("admin.featureSuites.suite.{id}.{part}");
    let words = cx.text(&key);
    if words == key {
        server.to_owned().into()
    } else {
        words
    }
}
fn name(id: &str, all: &[Suite], cx: &App) -> SharedString {
    let suite = all.iter().find(|suite| suite.id == id);
    named(id, suite.map_or(id, |suite| &suite.name), "name", cx)
}

/// What is said when a suite was turned on, with the others that came on because it needs them.
fn turned_on(title: &SharedString, after: &Turned, cx: &App) -> SharedString {
    let also = after.changed_suites.iter().flatten();
    let also = also.map(|id| name(id, &after.suites, cx));
    let also: Vec<_> = also.filter(|name| name != title).collect();
    if also.is_empty() {
        return with(
            "admin.featureSuites.noticeEnabled",
            "suite",
            title.clone(),
            cx,
        );
    }
    let given = [
        ("suite", title.to_string().into()),
        ("others", also.join(", ").into()),
    ];
    cx.text_with("admin.featureSuites.noticeEnabledCascade", &given)
}

/// Turning a suite off takes its apps from everyone, and those of the suites that need it: that is asked first.
fn turn(
    board: &mut Board<Suites>,
    suite: &Suite,
    all: &[Suite],
    on: bool,
    window: &mut Window,
    cx: &mut Context<Board<Suites>>,
) {
    let input = FeatureSuitesSetInput {
        suite_id: suite.id.clone(),
        enabled: on,
    };
    let work = move |api: &Api| api.call::<FeatureSuitesSet>(&input);
    let title = name(&suite.id, all, cx);
    if on {
        return board.act_then(window, cx, work, move |board, after, window, cx| {
            let words = turned_on(&title, &after, cx);
            toast(words, window, cx);
            board.again(cx);
            Known::refresh(cx);
        });
    }
    let along = suite.dependents.iter().filter(|id| {
        let mut on = all.iter().filter(|suite| suite.enabled);
        on.any(|suite| suite.id == **id)
    });
    let along: Vec<_> = along.map(|id| name(id, all, cx).to_string()).collect();
    let lead = if along.is_empty() {
        cx.text("admin.suites.offLead")
    } else {
        with("admin.suites.offAlong", "others", along.join(", "), cx)
    };
    let words = (
        with("admin.suites.offTitle", "suite", title, cx),
        lead,
        cx.text("admin.services.off"),
    );
    board.sure(words, true, "ui.saved", window, cx, work);
}

impl Sheet for Suites {
    type Read = State;
    const FOLLOWS: &'static [&'static str] = &["admin.featureSuites", "models.connection"];

    fn read(&self, _: &Route, _: &App) -> Reading<State> {
        reading(|api| api.call::<FeatureSuitesList>(&FeatureSuitesListInput {}))
    }
    fn title(&self, _: Option<&State>, cx: &App) -> SharedString {
        cx.text("admin.featureSuites.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.featureSuites.lead"))
    }
    fn draw(
        board: &Board<Self>,
        read: &State,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts = vec![];
        if !read.models_configured {
            let words = cx.text("admin.featureSuites.noModelBanner");
            parts.push(
                column()
                    .gap(px(8.))
                    .child(note("info", words, Tone::Look, cx))
                    .child(row().child(also(
                        "open-models",
                        "admin.noModelPage.action",
                        cx,
                        |_, window, cx| go("models.ai", window, cx),
                    )))
                    .into_any_element(),
            );
        }
        for group in GROUPS {
            let suites: Vec<_> = read
                .suites
                .iter()
                .filter(|suite| suite.group == group)
                .collect();
            if suites.is_empty() {
                continue;
            }
            let rows = suites
                .into_iter()
                .map(|suite| draw_suite(board, suite, read, cx))
                .collect();
            let title = cx.text(&format!("admin.featureSuites.group.{group}"));
            parts.push(
                block(title, None, vec![], cx)
                    .child(lines(rows, cx))
                    .into_any_element(),
            );
        }
        Body::Parts(parts)
    }
}
fn draw_suite(
    board: &Board<Suites>,
    suite: &Suite,
    read: &State,
    cx: &mut Context<Board<Suites>>,
) -> AnyElement {
    let title = named(&suite.id, &suite.name, "name", cx);
    let mut chips = vec![];
    if suite.locked {
        let words = cx.text("admin.featureSuites.badgeLocked");
        chips.push(state(words, Tone::Plain, cx).into_any_element());
    } else if suite.effective_visible {
        let words = cx.text("admin.featureSuites.badgeActive");
        chips.push(state(words, Tone::Good, cx).into_any_element());
    }
    for needed in &suite.requires {
        let needed = name(needed, &read.suites, cx);
        let words = with("admin.featureSuites.badgeRequires", "suite", needed, cx);
        chips.push(state(words, Tone::Plain, cx).into_any_element());
    }
    if suite.requires_model && !read.models_configured {
        let words = cx.text("admin.featureSuites.badgeRequiresModel");
        chips.push(state(words, Tone::Look, cx).into_any_element());
    }
    let holds = suite.includes.iter().enumerate();
    let holds = holds.map(|(at, server)| {
        let words = named(&suite.id, server, &format!("include.{at}"), cx);
        quiet(format!("\u{2022} {words}"), cx)
    });
    let holds: Vec<_> = holds.collect();
    let (one, all) = (suite.clone(), read.suites.clone());
    let switch = Switch::new(SharedString::from(format!("suite {}", suite.id)))
        .checked(suite.enabled)
        .disabled(suite.locked || board.busy)
        .accessibility_label(title.clone())
        .on_click(cx.listener(move |board, on: &bool, window, cx| {
            turn(board, &one, &all, *on, window, cx);
        }));
    row()
        .items_start()
        .gap(px(16.))
        .py(px(12.))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .gap(px(5.))
                .child(div().font_weight(FontWeight::MEDIUM).child(title))
                .child(quiet(named(&suite.id, &suite.summary, "summary", cx), cx))
                .child(row().flex_wrap().gap(px(6.)).children(chips))
                .children(holds),
        )
        .child(
            div()
                .relative()
                .flex_none()
                .child(switch)
                .named(format!("suite {}", suite.id)),
        )
        .into_any_element()
}
