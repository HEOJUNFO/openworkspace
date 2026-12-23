//! Security, Retention: how long each app keeps what is in it, the holds that keep things for a matter of law whatever
//! a rule says, and a check of what may be deleted.

use crate::common::*;
use ows_api::admin::{
    RetentionCheck, RetentionCheckInput, RetentionCheckOutput, RetentionHoldCreate,
    RetentionHoldCreateInput, RetentionHoldList, RetentionHoldListInput, RetentionHoldRelease,
    RetentionHoldReleaseInput, RetentionRuleDelete, RetentionRuleDeleteInput, RetentionRuleList,
    RetentionRuleListInput, RetentionRuleSave, RetentionRuleSaveInput, retention_hold_list::Hold,
    retention_rule_list::Rule,
};

const APPS: [&str; 9] = [
    "chat",
    "mail",
    "drive",
    "calendar",
    "meet",
    "approvals",
    "forms",
    "projects",
    "all",
];
const DAY: f64 = 86_400_000.;

pub struct Retention {
    rules: Entity<Records<Rule>>,
    holds: Entity<Records<Hold>>,
    check: Entity<Form>,
    found: Option<RetentionCheckOutput>,
}

fn app_name(app: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.retention.app.{app}"))
}
fn action_name(rule: &Rule, cx: &App) -> SharedString {
    cx.text(&format!("admin.retention.action.{}", rule.action))
}
fn span(rule: &Rule, cx: &App) -> SharedString {
    if rule.action == "keep" && rule.retention_days == 0 {
        cx.text("admin.retention.indefinite")
    } else {
        cx.text_with(
            "admin.retention.daysValue",
            &[("days", rule.retention_days.into())],
        )
    }
}
fn covers(hold: &Hold, cx: &App) -> SharedString {
    let count = |id: &str, of: &Option<Vec<String>>| {
        let of = of.as_ref().filter(|of| !of.is_empty())?;
        Some(counted(id, of.len(), cx).to_string())
    };
    let users = count("admin.retention.usersCount", &hold.target_users);
    let things = count("admin.retention.resourcesCount", &hold.target_resources);
    let parts: Vec<_> = users.into_iter().chain(things).collect();
    if parts.is_empty() {
        cx.text("admin.retention.targetsAll")
    } else {
        parts.join(", ").into()
    }
}

impl Made for Retention {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let rules = rules(window, cx);
        let holds = holds(window, cx);
        let apps = choices("admin.retention.app.", APPS, cx);
        let apps: Vec<_> = apps.into_iter().filter(|app| app.value != "all").collect();
        let people = Known::colleagues("", cx);
        let check = Form::new(window, cx, |form| {
            form.one("app", "admin.retention.col.app", "drive", apps)
                .line("resource", "admin.retention.checkResourceId", "")
                .needed()
                .line("container", "admin.retention.checkContainer", "")
                .pick("member", "admin.retention.checkMember", "", people)
                .number("age", "admin.retention.checkAgeDays", Some(0));
        });
        Self {
            rules,
            holds,
            check,
            found: None,
        }
    }
}

fn rules(window: &mut Window, cx: &mut Context<Board<Retention>>) -> Entity<Records<Rule>> {
    let opened = on(
        cx,
        |board: &mut Board<Retention>, rule: Rule, window, cx| {
            ask_rule(board, Some(rule), window, cx);
        },
    );
    let edit = on_one(
        cx,
        |board: &mut Board<Retention>, rule: Rule, window, cx| {
            ask_rule(board, Some(rule), window, cx);
        },
    );
    let turn = on_one(
        cx,
        |board: &mut Board<Retention>, rule: Rule, window, cx| {
            let input = RetentionRuleSaveInput {
                id: Some(rule.id),
                app: rule.app,
                name: rule.name.clone(),
                retention_days: rule.retention_days,
                action: rule.action.clone(),
                enabled: Some(!rule.enabled),
                scope: rule.scope,
                expected_workspace: None,
            };
            let said = "admin.retention.ruleSavedNotice";
            let save = move |api: &Api| api.call::<RetentionRuleSave>(&input);
            // A rule that is turned on deletes, and one that kept things no longer does when it is turned off.
            if (rule.action == "expire") == rule.enabled {
                return board.act(said, window, cx, save);
            }
            let label = if rule.enabled {
                "admin.retention.disable"
            } else {
                "admin.retention.enable"
            };
            let words = (
                rule.name.into(),
                cx.text("admin.retention.deletesLead"),
                cx.text(label),
            );
            board.sure(words, true, said, window, cx, save);
        },
    );
    let delete = on_one(
        cx,
        |board: &mut Board<Retention>, rule: Rule, window, cx| {
            let words = (
                cx.text("admin.retention.deleteRuleTitle"),
                with("admin.retention.deleteRuleLead", "name", &rule.name, cx),
                cx.text("admin.retention.delete"),
            );
            let said = "admin.retention.ruleDeletedNotice";
            board.sure(words, true, said, window, cx, move |api| {
                api.call::<RetentionRuleDelete>(&RetentionRuleDeleteInput {
                    id: rule.id.clone(),
                    expected_workspace: None,
                })
            });
        },
    );
    cx.new(|cx| {
        Records::<Rule>::new(
            |rule| rule.id.clone(),
            |api, _| {
                let input = RetentionRuleListInput::default();
                Ok(api.call::<RetentionRuleList>(&input)?.into())
            },
            window,
            cx,
        )
        .column("admin.retention.col.name", |rule, _| {
            rule.name.clone().into()
        })
        .drawn(|rule, cx| {
            let scope = rule.scope.clone().map(SharedString::from);
            let scope = scope.unwrap_or_else(|| cx.text("admin.retention.scopeAll"));
            two(rule.name.clone(), scope, cx)
        })
        .column("admin.retention.col.app", |rule, cx| {
            app_name(&rule.app, cx)
        })
        .wide(130.)
        .column("admin.retention.col.action", action_name)
        .wide(170.)
        .column("admin.retention.col.days", span)
        .by(|rule| rule.retention_days as f64)
        .wide(120.)
        .column("admin.retention.col.status", |rule, cx| {
            cx.text(if rule.enabled {
                "admin.retention.enabled"
            } else {
                "admin.retention.disabled"
            })
        })
        .drawn(|rule, cx| {
            if rule.enabled {
                chip_in(cx.text("admin.retention.enabled"), Tone::Good, cx)
            } else {
                chip_in(cx.text("admin.retention.disabled"), Tone::Plain, cx)
            }
        })
        .wide(110.)
        .act("edit", "edit", "admin.retention.edit", edit)
        .act("turn", "toggle_on", "admin.retention.turn", turn)
        .act("delete", "delete", "admin.retention.delete", delete)
        .opens(move |rule, window, cx| opened(rule.clone(), window, cx))
        .says("schedule", "admin.retention.noRules", None)
    })
}
fn holds(window: &mut Window, cx: &mut Context<Board<Retention>>) -> Entity<Records<Hold>> {
    let release = on_one(
        cx,
        |board: &mut Board<Retention>, hold: Hold, window, cx| {
            let lead = with("admin.retention.releaseHoldLead", "name", &hold.name, cx);
            let form = Form::new(window, cx, |form| {
                form.note_of(lead)
                    .lines("reason", "admin.retention.releaseReason", "");
            });
            let title = cx.text("admin.retention.releaseHoldTitle");
            let ask = asking_twice(title, "admin.retention.releaseHoldConfirm", cx);
            let said = "admin.retention.holdReleasedNotice";
            board.ask(ask, form, said, window, cx, move |api, given| {
                api.call::<RetentionHoldRelease>(&RetentionHoldReleaseInput {
                    id: hold.id.clone(),
                    reason: given.some("reason"),
                    expected_workspace: None,
                })
            });
        },
    );
    let state_text =
        |hold: &Hold, cx: &App| cx.text(&format!("admin.retention.holdState.{}", hold.state));
    cx.new(|cx| {
        Records::<Hold>::new(
            |hold| hold.id.clone(),
            |api, _| {
                let input = RetentionHoldListInput::default();
                Ok(api.call::<RetentionHoldList>(&input)?.into())
            },
            window,
            cx,
        )
        .column("admin.retention.col.name", |hold, _| {
            hold.name.clone().into()
        })
        .drawn(|hold, cx| two(hold.name.clone(), hold.reason.clone(), cx))
        .column("admin.retention.col.app", |hold, cx| {
            app_name(&hold.app, cx)
        })
        .wide(130.)
        .column("admin.retention.col.targets", covers)
        .wide(170.)
        .column("admin.retention.col.state", state_text)
        .drawn(move |hold, cx| {
            let tone = if hold.state == "active" {
                Tone::Look
            } else {
                Tone::Plain
            };
            chip_in(state_text(hold, cx), tone, cx)
        })
        .wide(110.)
        .column("admin.retention.placed", |hold, cx| {
            day(Some(hold.created_at), cx)
        })
        .by(|hold| hold.created_at)
        .wide(130.)
        .act("release", "lock", "admin.retention.release", release)
        .may(|hold, _| hold.state == "active")
        .opens(show_hold)
        .says("lock", "admin.retention.noHolds", None)
    })
}
fn show_hold(hold: &Hold, window: &mut Window, cx: &mut App) {
    let hold = hold.clone();
    tell(
        hold.name.clone(),
        560.,
        move |_, cx| {
            let people = hold.target_users.iter().flatten();
            let people = people.map(|id| Known::person(id, cx).to_string());
            let people = people.collect::<Vec<_>>().join(", ");
            let things = hold.target_resources.clone().unwrap_or_default().join(", ");
            let mut rows = vec![
                (cx.text("admin.retention.col.app"), app_name(&hold.app, cx)),
                (cx.text("admin.retention.col.targets"), covers(&hold, cx)),
                (
                    cx.text("admin.retention.col.reason"),
                    hold.reason.clone().into(),
                ),
                (
                    cx.text("admin.retention.placed"),
                    when(Some(hold.created_at), cx),
                ),
                (
                    cx.text("admin.audit.who"),
                    Known::person(&hold.created_by, cx),
                ),
            ];
            for (label, value) in [
                ("admin.retention.pickUsers", people),
                ("admin.retention.targetResources", things),
                (
                    "admin.retention.releaseReason",
                    hold.release_reason.clone().unwrap_or_default(),
                ),
                (
                    "admin.retention.released",
                    when(hold.released_at, cx).to_string(),
                ),
            ] {
                if !value.is_empty() {
                    rows.push((cx.text(label), value.into()));
                }
            }
            facts(rows, cx).into_any_element()
        },
        window,
        cx,
    );
}

impl Sheet for Retention {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.retention.title")
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn tabs(&self, _: &()) -> Vec<(&'static str, &'static str)> {
        vec![
            ("rules", "admin.retention.rulesHeading"),
            ("holds", "admin.retention.holdsHeading"),
            ("check", "admin.retention.checkHeading"),
        ]
    }
    fn actions(board: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        match board.tab() {
            "rules" => vec![first(
                "add",
                "admin.retention.addRule",
                cx,
                |board, window, cx| {
                    ask_rule(board, None, window, cx);
                },
            )],
            "holds" => vec![first("add", "admin.retention.createHold", cx, ask_hold)],
            _ => vec![],
        }
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        match board.tab() {
            "holds" => {
                let above = vec![lead("admin.retention.holdsHint", cx)];
                filling(above, board.sheet.holds.clone())
            }
            "check" => Body::Parts(draw_check(&board.sheet, cx)),
            _ => {
                let above = vec![
                    lead("admin.retention.lead", cx),
                    lead("admin.retention.decisionsDiscoveryNotice", cx),
                ];
                filling(above, board.sheet.rules.clone())
            }
        }
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.rules.update(cx, |list, cx| list.again(cx));
        self.holds.update(cx, |list, cx| list.again(cx));
    }
}

fn ask_rule(
    board: &mut Board<Retention>,
    rule: Option<Rule>,
    window: &mut Window,
    cx: &mut Context<Board<Retention>>,
) {
    let title = if rule.is_some() {
        "admin.retention.editRuleTitle"
    } else {
        "admin.retention.addRuleTitle"
    };
    let id = rule.as_ref().map(|rule| rule.id.clone());
    let rule = rule.unwrap_or_else(|| Rule {
        app: "chat".into(),
        action: "expire".into(),
        retention_days: 365,
        enabled: true,
        ..Default::default()
    });
    let apps = choices("admin.retention.app.", APPS, cx);
    let actions = choices("admin.retention.action.", ["expire", "keep"], cx);
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.retention.col.name", &rule.name)
            .needed()
            .one("app", "admin.retention.col.app", &rule.app, apps)
            .open(
                "action",
                "admin.retention.col.action",
                &rule.action,
                actions,
            )
            .number(
                "days",
                "admin.retention.col.days",
                Some(rule.retention_days),
            )
            .needed()
            .help("admin.retention.daysHelp")
            .line(
                "scope",
                "admin.retention.col.scope",
                rule.scope.as_deref().unwrap_or_default(),
            )
            .help("admin.retention.scopePlaceholder")
            .yes("enabled", "admin.retention.enabled", rule.enabled);
    });
    let ask = asking(title, "admin.retention.saveRule", cx);
    let said = "admin.retention.ruleSavedNotice";
    board.ask(ask, form, said, window, cx, move |api, given| {
        api.call::<RetentionRuleSave>(&RetentionRuleSaveInput {
            id: id.clone(),
            app: given.text("app"),
            name: given.text("name"),
            retention_days: given.whole("days").unwrap_or(0),
            action: given.text("action"),
            enabled: Some(given.yes("enabled")),
            scope: given.some("scope"),
            expected_workspace: None,
        })
    });
}
fn ask_hold(board: &mut Board<Retention>, window: &mut Window, cx: &mut Context<Board<Retention>>) {
    let apps = choices("admin.retention.app.", APPS, cx);
    let example = cx.text("admin.retention.reasonPlaceholder");
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.retention.col.name", "")
            .needed()
            .one("app", "admin.retention.col.app", "all", apps)
            .lines("reason", "admin.retention.col.reason", "")
            .needed()
            .hint(example)
            .people("users", "admin.retention.pickUsers", |people| people)
            .help("admin.retention.everyoneHelp")
            .lines("resources", "admin.retention.targetResources", "")
            .help("admin.retention.resourcesHelp");
    });
    let ask = asking(
        "admin.retention.createHoldTitle",
        "admin.retention.createHoldConfirm",
        cx,
    );
    let said = "admin.retention.holdCreatedNotice";
    board.ask(ask, form, said, window, cx, |api, given| {
        let users = given.people("users").into_iter().map(|one| one.id);
        let users: Vec<_> = users.collect();
        let resources = given.apart("resources");
        api.call::<RetentionHoldCreate>(&RetentionHoldCreateInput {
            name: given.text("name"),
            app: given.text("app"),
            target_users: Some(users).filter(|users| !users.is_empty()),
            target_resources: Some(resources).filter(|resources| !resources.is_empty()),
            reason: given.text("reason"),
            expected_workspace: None,
        })
    });
}

fn draw_check(sheet: &Retention, cx: &mut Context<Board<Retention>>) -> Parts {
    let run = first(
        "check",
        "admin.retention.checkButton",
        cx,
        |board, window, cx| {
            let form = board.sheet.check.clone();
            let now = cx.clock().now().timestamp().as_millisecond() as f64;
            let work = move |api: &Api, given: &Given| {
                let container = given.some("container");
                api.call::<RetentionCheck>(&RetentionCheckInput {
                    app: given.text("app"),
                    resource_id: given.text("resource"),
                    scope: container.clone(),
                    container_id: container,
                    user_ids: given.some("member").map(|member| vec![member]),
                    created_at: Some(now - given.whole("age").unwrap_or(0) as f64 * DAY),
                    as_of: Some(now),
                })
            };
            board.send(&form, window, cx, work, |board, found, _, _| {
                board.sheet.found = Some(found);
            });
        },
    );
    let asked = block(
        cx.text("admin.retention.checkHeading"),
        Some(cx.text("admin.retention.checkLead")),
        vec![],
        cx,
    )
    .child(sheet.check.clone())
    .child(row().child(run))
    .into_any_element();
    let found = sheet.found.as_ref().map(|found| {
        let (words, tone, icon) = match (found.allowed, found.blocked_by.as_str()) {
            (true, _) => ("admin.retention.verdictAllowed", Tone::Good, "check"),
            (_, "hold") => ("admin.retention.verdictBlockedByHold", Tone::Look, "lock"),
            _ => ("admin.retention.verdictBlockedByRule", Tone::Look, "lock"),
        };
        let ids = [
            ("admin.retention.holdIdLabel", &found.hold_id),
            ("admin.retention.ruleIdLabel", &found.rule_id),
        ];
        let ids = ids
            .into_iter()
            .filter_map(|(label, id)| Some((cx.text(label), id.clone()?.into())));
        column()
            .gap(px(10.))
            .child(note(icon, cx.text(words), tone, cx))
            .children(found.reason.clone().map(|reason| quiet(reason, cx)))
            .child(facts(ids.collect(), cx))
            .into_any_element()
    });
    std::iter::once(asked).chain(found).collect()
}
