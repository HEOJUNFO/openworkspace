//! Account, Organizations: every organization of the deployment, for whoever runs it.

use crate::common::*;
use ows_api::organization::{
    OrganizationCreate, OrganizationCreateInput, OrganizationList, OrganizationListInput,
    organization_get::Organization,
};

pub struct Organizations {
    list: Entity<Records<Organization>>,
}

/// How the person stands to an organization of the deployment, which is not theirs to look into unless they belong to it.
fn standing(organization: &Organization, cx: &App) -> SharedString {
    let here = Workspace::of(cx).me.workspace.as_ref();
    if here.is_some_and(|here| here.id == organization.id) {
        return cx.text("admin.organization.organizations.current");
    }
    let session = Known::of(cx).session.ready();
    let member = session.is_some_and(|session| {
        let mut own = session.workspaces.iter();
        own.any(|own| own.id == organization.id)
    });
    cx.text(if member {
        "admin.organizations.member"
    } else {
        "admin.organization.organizations.noMembership"
    })
}

impl Made for Organizations {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let list = cx.new(|cx| {
            Records::<Organization>::new(
                |organization| organization.id.clone(),
                |api, _| {
                    let list = api.call::<OrganizationList>(&OrganizationListInput {})?;
                    Ok(list.into())
                },
                window,
                cx,
            )
            .column("admin.organization.name", |organization, _| {
                organization.name.clone().into()
            })
            .column(
                "admin.organization.organizations.members",
                |organization, _| {
                    let members = organization.members.map(|members| members as i64);
                    members
                        .map(|members| members.to_string())
                        .unwrap_or_default()
                        .into()
                },
            )
            .by(|organization| organization.members.unwrap_or_default())
            .wide(120.)
            .column("admin.organization.account.joining", |organization, cx| {
                cx.text(&format!(
                    "admin.organization.join.{}",
                    organization.join_policy
                ))
            })
            .column(
                "admin.organization.organizations.created",
                |organization, cx| day(Some(organization.created_at), cx),
            )
            .by(|organization| organization.created_at)
            .wide(130.)
            .column("admin.organizations.you", standing)
            .searched("admin.organization.organizations.search", window, cx)
            .says("domain", "admin.organizations.none", None)
            .follows(&["organization.organization"], cx)
        });
        Self { list }
    }
}

fn create(
    board: &mut Board<Organizations>,
    window: &mut Window,
    cx: &mut Context<Board<Organizations>>,
) {
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.organization.name", "")
            .needed()
            .line("owner", "admin.organization.organizations.owner", "");
    });
    let ask = asking(
        "admin.organization.organizations.create",
        "admin.organization.create",
        cx,
    );
    board.ask(
        ask,
        form,
        "admin.organization.saved",
        window,
        cx,
        |api, given| {
            api.call::<OrganizationCreate>(&OrganizationCreateInput {
                name: given.text("name"),
                owner: given.some("owner"),
            })
        },
    );
}

impl Sheet for Organizations {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.organization.organizations.title")
    }
    fn actions(_: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        vec![first(
            "create-organization",
            "admin.organization.organizations.create",
            cx,
            create,
        )]
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, cx: &mut Context<Board<Self>>) -> Body {
        let above = vec![lead("admin.organization.organizations.lead", cx)];
        filling(above, board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
