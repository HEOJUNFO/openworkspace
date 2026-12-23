//! Account, Account settings: the organization's name, who joins it and who sees a group's members, its business heads,
//! and the seats it has.

use crate::common::*;
use ows_api::organization::{
    OrganizationGet, OrganizationGetInput, OrganizationUpdate, OrganizationUpdateInput, SeatsGet,
    SeatsGetInput, SeatsGetOutput as Seats, SeatsUpdate, SeatsUpdateInput,
    organization_get::Organization,
};

const JOINING: [&str; 3] = ["invitation", "domain", "anyone"];
const GROUP_MEMBERS: [&str; 2] = ["organization", "members"];
const ENFORCEMENTS: [&str; 2] = ["hard", "soft"];

pub struct Account;
impl Made for Account {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self
    }
}

/// The values of a choice with what each means, as the page explains them.
fn explained(prefix: &str, values: &[&'static str], cx: &App) -> Vec<Choice> {
    let choice = |value: &&'static str| {
        let lead = cx.text(&format!("{prefix}{value}.lead"));
        Choice::from((*value, cx.text(&format!("{prefix}{value}")))).with(lead)
    };
    values.iter().map(choice).collect()
}

fn change(
    board: &mut Board<Account>,
    now: &Organization,
    window: &mut Window,
    cx: &mut Context<Board<Account>>,
) {
    // Letting anyone in with an account opens the organization to all of the deployment: only who runs it may.
    let open = Known::is_deployment(cx) || now.join_policy == "anyone";
    let joining: Vec<_> = JOINING
        .into_iter()
        .filter(|each| open || *each != "anyone")
        .collect();
    let joining = explained("admin.organization.join.", &joining, cx);
    let members = explained("admin.organization.groupMembers.", &GROUP_MEMBERS, cx);
    let shown = now.group_members.as_deref().unwrap_or("organization");
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.organization.account.name", &now.name)
            .needed()
            .help("admin.organization.account.nameLead")
            .open(
                "join",
                "admin.organization.account.joining",
                &now.join_policy,
                joining,
            )
            .open(
                "members",
                "admin.organization.account.groupMembers",
                shown,
                members,
            );
    });
    let ask = asking(
        "admin.organization.account.title",
        "admin.organization.save",
        cx,
    );
    let now = now.clone();
    board.ask(
        ask,
        form,
        "admin.organization.saved",
        window,
        cx,
        move |api, given| {
            let changed = |name: &str, now: &str| given.some(name).filter(|value| value != now);
            api.call::<OrganizationUpdate>(&OrganizationUpdateInput {
                name: changed("name", &now.name),
                join_policy: changed("join", &now.join_policy),
                group_members: changed(
                    "members",
                    now.group_members.as_deref().unwrap_or("organization"),
                ),
                ..Default::default()
            })
        },
    );
}
fn change_heads(
    board: &mut Board<Account>,
    now: &Organization,
    window: &mut Window,
    cx: &mut Context<Board<Account>>,
) {
    let people = Known::of(cx).people.clone();
    let everyone = people.values().map(|member| {
        Choice::from((member.user_id.clone(), member.name.clone()))
            .with(member.email.clone().unwrap_or_default())
    });
    let (heads, everyone) = (now.head_ids.clone().unwrap_or_default(), everyone.collect());
    let form = Form::new(window, cx, |form| {
        form.note("admin.organization.account.headsLead").ticks(
            "heads",
            "admin.organization.account.heads",
            heads.clone(),
            everyone,
        );
    });
    let ask = asking(
        "admin.organization.account.heads",
        "admin.organization.save",
        cx,
    );
    board.ask(
        ask,
        form,
        "admin.organization.saved",
        window,
        cx,
        move |api, given| {
            api.call::<OrganizationUpdate>(&OrganizationUpdateInput {
                head_ids: Some(given.many("heads")),
                expected_head_ids: Some(heads.clone()),
                ..Default::default()
            })
        },
    );
}
fn change_seats(
    board: &mut Board<Account>,
    now: &Seats,
    window: &mut Window,
    cx: &mut Context<Board<Account>>,
) {
    let modes = explained("admin.organization.seats.enforcement.", &ENFORCEMENTS, cx);
    let form = Form::new(window, cx, |form| {
        form.number(
            "limit",
            "admin.organization.seats.limitLabel",
            Some(now.limit),
        )
        .needed()
        .help("admin.organization.seats.limitLead")
        .open(
            "enforcement",
            "admin.organization.seats.enforcementLabel",
            &now.enforcement,
            modes,
        )
        .number(
            "warning",
            "admin.organization.seats.warningLabel",
            Some(now.warning_percent),
        )
        .needed()
        .help("admin.organization.seats.warningLead");
    });
    let ask = asking(
        "admin.organization.seats.title",
        "admin.organization.seats.save",
        cx,
    );
    board.ask(
        ask,
        form,
        "admin.organization.saved",
        window,
        cx,
        |api, given| {
            api.call::<SeatsUpdate>(&SeatsUpdateInput {
                limit: given.whole("limit"),
                enforcement: given.some("enforcement"),
                warning_percent: given.whole("warning"),
            })
        },
    );
}

impl Sheet for Account {
    type Read = (Organization, Seats);
    const FOLLOWS: &'static [&'static str] = &["organization."];

    fn read(&self, _: &Route, _: &App) -> Reading<Self::Read> {
        reading(|api| {
            Ok((
                api.call::<OrganizationGet>(&OrganizationGetInput {})?,
                api.call::<SeatsGet>(&SeatsGetInput {})?,
            ))
        })
    }
    fn title(&self, _: Option<&Self::Read>, cx: &App) -> SharedString {
        cx.text("admin.organization.account.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.organization.account.lead"))
    }
    fn draw(
        _: &Board<Self>,
        (organization, seats): &Self::Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        // A department's administrator reads this page; the organization's own changes it.
        let whole = Known::is_whole(cx);
        let mut actions = vec![];
        if whole {
            let now = organization.clone();
            actions.push(also(
                "change",
                "admin.change",
                cx,
                move |board, window, cx| {
                    change(board, &now, window, cx);
                },
            ));
        }
        let join = format!("admin.organization.join.{}", organization.join_policy);
        let shown = organization
            .group_members
            .as_deref()
            .unwrap_or("organization");
        let shown = format!("admin.organization.groupMembers.{shown}");
        let rows = vec![
            (
                cx.text("admin.organization.account.name"),
                organization.name.clone().into(),
            ),
            (
                cx.text("admin.organization.account.joining"),
                cx.text(&join),
            ),
            (
                cx.text("admin.organization.account.groupMembers"),
                cx.text(&shown),
            ),
        ];
        let created = day(Some(organization.created_at), cx);
        let created = with("admin.organization.account.created", "date", created, cx);
        let about = block(organization.name.clone(), Some(created), actions, cx)
            .child(facts(rows, cx))
            .into_any_element();
        Body::Parts(vec![
            about,
            draw_heads(organization, whole, cx),
            draw_seats(seats, whole, cx),
        ])
    }
}
fn draw_heads(
    organization: &Organization,
    whole: bool,
    cx: &mut Context<Board<Account>>,
) -> AnyElement {
    let mut actions = vec![];
    if whole {
        let now = organization.clone();
        let label = "admin.organization.departments.manageHeads";
        actions.push(also("heads", label, cx, move |board, window, cx| {
            change_heads(board, &now, window, cx);
        }));
    }
    let known = Known::of(cx).people.clone();
    let heads = organization.head_ids.iter().flatten().map(|id| {
        let person = known.get(id);
        let name = person.map_or(id.as_str(), |person| &person.name);
        let picture = person.and_then(|person| person.picture.as_ref());
        let email = person.and_then(|person| person.email.as_ref());
        div()
            .py(px(8.))
            .child(who(id, name, picture, email, cx))
            .into_any_element()
    });
    let heads: Parts = heads.collect();
    let none = heads
        .is_empty()
        .then(|| quiet(cx.text("admin.organization.account.noHeads"), cx));
    block(
        cx.text("admin.organization.account.heads"),
        Some(cx.text("admin.organization.account.headsLead")),
        actions,
        cx,
    )
    .children(none)
    .child(lines(heads, cx))
    .into_any_element()
}
fn draw_seats(seats: &Seats, whole: bool, cx: &mut Context<Board<Account>>) -> AnyElement {
    let mut actions = vec![];
    if whole {
        let now = seats.clone();
        actions.push(also(
            "seats",
            "admin.change",
            cx,
            move |board, window, cx| {
                change_seats(board, &now, window, cx);
            },
        ));
    }
    let tone = match seats.status.as_str() {
        "ok" => Tone::Good,
        "warning" | "at_limit" => Tone::Look,
        _ => Tone::Bad,
    };
    let usage = [
        ("active", seats.active_seats.into()),
        ("limit", seats.limit.into()),
        ("percent", seats.utilization_percent.into()),
    ];
    let counts = [
        ("admin.organization.seats.available", seats.available_seats),
        (
            "admin.organization.seats.suspended",
            seats.suspended_members,
        ),
        ("admin.organization.seats.guests", seats.guests),
        (
            "admin.organization.seats.pending",
            seats.pending_seat_invitations,
        ),
    ];
    let counts = counts.map(|(id, count)| cx.text_with(id, &[("count", count.into())]).to_string());
    let mode = format!("admin.organization.seats.enforcement.{}", seats.enforcement);
    let status = format!("admin.organization.seats.status.{}", seats.status);
    let warning = format!("{}%", seats.warning_percent);
    block(
        cx.text("admin.organization.seats.title"),
        Some(cx.text("admin.organization.seats.lead")),
        actions,
        cx,
    )
    .child(
        row()
            .justify_between()
            .child(cx.text_with("admin.organization.seats.usage", &usage))
            .child(state(cx.text(&status), tone, cx)),
    )
    .child(meter(seats.utilization_percent as f64 / 100., tone, cx))
    .child(quiet(counts.join(" \u{b7} "), cx))
    .child(facts(
        vec![
            (
                cx.text("admin.organization.seats.enforcementLabel"),
                cx.text(&mode),
            ),
            (
                cx.text("admin.organization.seats.warningLabel"),
                warning.into(),
            ),
        ],
        cx,
    ))
    .into_any_element()
}
