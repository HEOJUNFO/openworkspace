//! Security, Access review: what one person reaches, what a group, a role or a department gives, and who reaches one
//! resource, each with the reason; and the settings that hold for a person.

mod ask;
mod draw;

use crate::{common::*, known::path_words, settings::member_policies};
use ask::*;
use draw::*;
use ows_api::{
    admin::{RoleList, RoleListInput},
    authorization::{
        ReviewByPerson, ReviewByPersonInput, ReviewByPersonOutput, ReviewBySubject,
        ReviewBySubjectInput, ReviewBySubjectOutput, ReviewExport, ReviewExportInput,
        ReviewResource, ReviewResourceInput,
        review_by_person::{AdminRole, Entry, Resource, Source},
        review_by_subject::Grant,
        review_resource::{PeopleItem, Publication, Review},
    },
    organization::{RoleList as OrganizationRoleList, RoleListInput as OrganizationRoleListInput},
};

/// The kinds of resources there are a name for. Any other is written as the workspace names it.
const RESOURCES: [&str; 17] = [
    "drive.file",
    "sites.site",
    "todos.list",
    "todos.item",
    "chat.conversation",
    "calendar.calendar",
    "calendar.event",
    "calendar.freebusy",
    "office.part",
    "approvals.template",
    "approvals.request",
    "projects.project",
    "forms.form",
    "forms.response",
    "recording.recording",
    "transcription.transcript",
    "minutes.summary",
];
const PAGE: &str = "organization.accessReview";

pub struct Access {
    /// How many resources of a person are read; more are asked for.
    limit: i64,
    policies: Option<(String, gpui::AnyView)>,
}
pub enum Found {
    Nothing,
    Person(Box<ReviewByPersonOutput>),
    Subject(Box<ReviewBySubjectOutput>),
    Resource(Vec<Review>),
}

impl Made for Access {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self {
            limit: 100,
            policies: None,
        }
    }
}

fn to<const N: usize>(path: [&str; N], window: &mut Window, cx: &mut App) {
    let mut route = Route::of(["admin", "p", PAGE]);
    route.path.extend(path.into_iter().map(str::to_owned));
    open(route, window, cx);
}
fn role_name(role: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.workspace.share.role.{role}"))
}

impl Sheet for Access {
    type Read = Found;
    const FOLLOWS: &'static [&'static str] = &["authorization.", "organization."];

    fn read(&self, at: &Route, _: &App) -> Reading<Found> {
        let limit = Some(self.limit);
        let kind = at.part(0).unwrap_or_default().to_owned();
        let subject_kind = subject_kind(at).to_owned();
        let Some(id) = at.part(1).map(str::to_owned) else {
            return reading(|_| Ok(Found::Nothing));
        };
        let resource = at.part(2).map(str::to_owned);
        reading(move |api| {
            Ok(match kind.as_str() {
                "policies" => Found::Nothing,
                "person" => Found::Person(Box::new(api.call::<ReviewByPerson>(
                    &ReviewByPersonInput {
                        user_id: id,
                        limit,
                        ..Default::default()
                    },
                )?)),
                "resource" => {
                    let input = ReviewResourceInput {
                        r#type: id,
                        id: resource.unwrap_or_default(),
                    };
                    Found::Resource(api.call::<ReviewResource>(&input)?)
                }
                _ => Found::Subject(Box::new(api.call::<ReviewBySubject>(
                    &ReviewBySubjectInput {
                        subject_kind,
                        subject_id: id,
                        ..Default::default()
                    },
                )?)),
            })
        })
    }
    fn title(&self, _: Option<&Found>, cx: &App) -> SharedString {
        cx.text("admin.page.organization.accessReview")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.organization.accessReview.lead"))
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn tabs(&self, _: &Found) -> Vec<(&'static str, &'static str)> {
        vec![
            ("person", "admin.organization.accessReview.tabPerson"),
            ("subject", "admin.organization.accessReview.tabSubject"),
            ("resource", "admin.organization.accessReview.byResource"),
            ("policies", "admin.organization.groups.policies"),
        ]
    }
    /// The address names the kind of subject, and all kinds share a tab.
    fn tab_of<'a>(&self, at: &'a Route) -> &'a str {
        match at.part(0) {
            Some(tab @ ("resource" | "policies")) => tab,
            None | Some("person") => "person",
            _ => "subject",
        }
    }
    fn actions(_: &Board<Self>, read: &Found, cx: &mut Context<Board<Self>>) -> Parts {
        if !matches!(read, Found::Person(_) | Found::Subject(_)) {
            return vec![];
        }
        [
            (
                "save-csv",
                "csv",
                "admin.organization.accessReview.exportCsv",
            ),
            (
                "save-json",
                "json",
                "admin.organization.accessReview.exportJson",
            ),
        ]
        .map(|(id, format, name)| {
            press(id, name, cx)
                .on_click(
                    cx.listener(move |board, _, window, cx| export(board, format, window, cx)),
                )
                .into_any_element()
        })
        .into()
    }
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        board.sheet.limit = 100;
        let id = board
            .at
            .part(1)
            .filter(|_| board.at.part(0) == Some("policies"));
        board.sheet.policies = id.map(str::to_owned).map(|id| {
            let list = member_policies(&id, window, cx);
            (id, list.into())
        });
    }
    fn draw(
        board: &Board<Self>,
        read: &Found,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let tab = board.tab();
        let choose = match tab {
            "resource" => press_first("choose", "admin.access.chooseResource", cx)
                .on_click(cx.listener(|board, _, window, cx| ask_resource(board, window, cx))),
            "subject" => press_first("choose", "admin.access.chooseSubject", cx)
                .on_click(cx.listener(|board, _, window, cx| ask_subject(board, window, cx))),
            _ => press_first("choose", "admin.access.choosePerson", cx)
                .on_click(cx.listener(|board, _, window, cx| ask_person(board, window, cx))),
        };
        if let ("policies", Some((id, list))) = (tab, &board.sheet.policies) {
            let head = row()
                .flex_none()
                .px(px(16.))
                .pt(px(12.))
                .gap(px(12.))
                .child(div().flex_1().child(Known::person(id, cx)))
                .child(choose);
            return Body::Whole(
                column()
                    .size_full()
                    .child(head)
                    .child(div().flex_1().min_h_0().child(list.clone()))
                    .into_any_element(),
            );
        }
        let mut parts: Parts = vec![row().child(choose).into_any_element()];
        match read {
            Found::Nothing => parts.push(
                quiet(cx.text("admin.organization.accessReview.explicit"), cx).into_any_element(),
            ),
            Found::Person(found) => draw_person(found, &mut parts, cx),
            Found::Subject(found) => draw_subject(found, &mut parts, cx),
            Found::Resource(found) => draw_resource(&board.at, found, &mut parts, cx),
        }
        Body::Parts(parts)
    }
}
