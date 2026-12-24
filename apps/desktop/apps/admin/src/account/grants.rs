//! What one member may administer, beside the list of those who administer: each grant, how it came, and what it holds.

use super::roles::{
    Holding, assign, delegate, holding_role, holdings, places, privilege_text, revoke,
};
use crate::common::*;
use ows_api::organization::{MemberList, MemberListInput};

pub struct Grants {
    id: String,
}
impl Grants {
    pub fn new(id: String) -> Self {
        Self { id }
    }
}
pub struct Held {
    grants: Vec<Holding>,
}

impl Sheet for Grants {
    type Read = Held;
    const FOLLOWS: &'static [&'static str] = &[admin!("role."), "organization.adminscope"];

    fn read(&self, _: &Route, _: &App) -> Reading<Held> {
        let id = self.id.clone();
        reading(move |api| {
            // Which grants of groups reach the person, the directory says.
            let person = api.call::<MemberList>(&MemberListInput {
                responsibilities_for: Some(id.clone()),
                ..Default::default()
            });
            let person = person
                .ok()
                .and_then(|people| people.into_iter().find(|person| person.user_id == id));
            let inherited = person
                .and_then(|person| person.responsibilities?.admin_assignments)
                .unwrap_or_default();
            let mut grants = holdings(api)?;
            grants.retain(|one| {
                if one.kind == "user" {
                    one.holder == id
                } else {
                    inherited.contains(&one.id)
                }
            });
            Ok(Held { grants })
        })
    }
    fn title(&self, _: Option<&Held>, cx: &App) -> SharedString {
        Known::person(&self.id, cx)
    }
    fn draw(
        board: &Board<Self>,
        held: &Held,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let id = board.sheet.id.clone();
        let known = Known::of(cx).people.get(&id).cloned();
        let guest = known.as_ref().is_some_and(|person| person.role == "guest");
        let active = known
            .as_ref()
            .is_some_and(|person| person.state == "active");
        let mut parts: Parts = vec![];
        if let Some(person) = &known {
            let role = cx.text(&format!("admin.organization.role.{}", person.role));
            parts.push(
                row()
                    .child(div().flex_1().child(who(
                        &id,
                        &person.name,
                        person.picture.as_ref(),
                        person.email.as_ref(),
                        cx,
                    )))
                    .child(state(role, Tone::Plain, cx))
                    .into_any_element(),
            );
            if !active {
                let words = cx.text("admin.organization.grants.inactive");
                parts.push(note("info", words, Tone::Look, cx).into_any_element());
            }
        }
        if active && !guest {
            let (first, second) = (id.clone(), id.clone());
            parts.push(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(
                        press(
                            "assign-one",
                            "admin.organization.adminroles.assignments.assign",
                            cx,
                        )
                        .on_click(cx.listener(
                            move |board, _, window, cx| {
                                assign(board, Some(first.clone()), window, cx);
                            },
                        )),
                    )
                    .child(
                        press("delegate-one", "admin.organization.adminscopes.assign", cx)
                            .on_click(cx.listener(move |board, _, window, cx| {
                                delegate(board, Some(second.clone()), None, window, cx);
                            })),
                    )
                    .child(
                        press("reach", "admin.organization.grants.resources", cx).on_click(
                            move |_, window, cx| {
                                let page = "organization.accessReview";
                                open(Route::of(["admin", "p", page, "person", &id]), window, cx);
                            },
                        ),
                    )
                    .into_any_element(),
            );
        }
        if held.grants.is_empty() {
            let none = cx.text("admin.organization.grants.empty");
            parts.push(quiet(none, cx).into_any_element());
        }
        for grant in &held.grants {
            parts.push(draw_grant(grant, cx));
        }
        Body::Parts(parts)
    }
}

fn draw_grant(grant: &Holding, cx: &mut Context<Board<Grants>>) -> AnyElement {
    let direct = grant.kind == "user";
    let how = if direct {
        cx.text("admin.organization.grants.direct")
    } else {
        with(
            "admin.organization.grants.inherited",
            "group",
            &grant.name,
            cx,
        )
    };
    let by = cx.text_with(
        "admin.organization.grants.by",
        &[
            ("name", Known::person(&grant.by, cx).to_string().into()),
            ("date", day(Some(grant.at), cx).to_string().into()),
        ],
    );
    let mut actions: Parts = vec![];
    if direct {
        let grant = grant.clone();
        actions.push(
            press("revoke-one", "admin.organization.adminscopes.revoke", cx)
                .small()
                .on_click(cx.listener(move |board, _, window, cx| {
                    revoke(board, grant.clone(), window, cx);
                }))
                .into_any_element(),
        );
    }
    let privileges = grant.privileges.iter().map(|id| {
        row()
            .gap(px(8.))
            .child(symbol("check").size(px(16.)))
            .child(privilege_text(id, None, cx))
    });
    block(
        holding_role(grant, cx),
        Some(places(grant, cx)),
        actions,
        cx,
    )
    .child(quiet(format!("{how} \u{b7} {by}"), cx))
    .child(column().gap(px(6.)).children(privileges))
    .into_any_element()
}
