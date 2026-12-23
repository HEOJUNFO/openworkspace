//! The apps that people of the organization let act for them, and what each was let do.

use super::Page;
use crate::common::*;
use ows_api::identity::{
    ClientList, ClientListInput, GrantList, GrantListInput, GrantRevoke, GrantRevokeInput,
    client_list::Client, grant_list::Grant,
};

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Client>> {
    let opened = on(cx, |board: &mut Page, app: Client, window, cx| {
        let id = app.id.clone();
        let list = &board.sheet.apps;
        list.update(cx, |list, cx| list.mark(Some(id.clone()), cx));
        board.beside::<Letting>(id, window, cx, |window, cx| {
            Letting::new(app.id, app.name, window, cx)
        });
    });
    cx.new(|cx| {
        Records::<Client>::new(
            |app| app.id.clone(),
            |api, _| Ok(api.call::<ClientList>(&ClientListInput {})?.into()),
            window,
            cx,
        )
        .column("admin.developer.app", |app, _| app.name.clone().into())
        .drawn(|app, cx| {
            let count = format!("{:.0}", app.people);
            two(
                app.name.clone(),
                with("admin.developer.activeGrants", "count", count, cx),
                cx,
            )
        })
        .column("admin.developer.access", |app, cx| match &app.policy {
            Some(policy) => cx.text(&format!("admin.developer.policy.{policy}")),
            None => SharedString::default(),
        })
        .wide(140.)
        .searched("ui.search", window, cx)
        .opens(move |app, window, cx| opened(app.clone(), window, cx))
        .says("apps", "admin.developer.noApps", None)
    })
}

/// Who let an app in, each of which can be taken back.
pub struct Letting {
    name: String,
    list: Entity<Records<Grant>>,
}
impl Letting {
    pub fn new(
        app: String,
        name: String,
        window: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Self {
        let revoke = on_one(cx, |board: &mut Board<Self>, grant: Grant, window, cx| {
            let given = [
                ("app", board.sheet.name.clone().into()),
                ("user", grant.user.name.clone().into()),
            ];
            let words = (
                cx.text("admin.developer.revoke"),
                cx.text_with("admin.developer.revokeNotice", &given),
                cx.text("admin.developer.revoke"),
            );
            let input = GrantRevokeInput {
                grant: grant.id,
                expected_workspace: here(cx).unwrap_or_default(),
                expected_granted_at: Some(grant.granted_at),
            };
            board.sure(
                words,
                true,
                "admin.developer.revoked",
                window,
                cx,
                move |api| api.call::<GrantRevoke>(&input),
            );
        });
        let list = cx.new(|cx| {
            Records::<Grant>::new(
                |grant| grant.id.clone(),
                move |api, query| {
                    let found = api.call::<GrantList>(&GrantListInput {
                        app: app.clone(),
                        after: query.after.clone(),
                        ..Default::default()
                    })?;
                    Ok(Batch {
                        rows: found.grants,
                        next: found.next_cursor,
                    })
                },
                window,
                cx,
            )
            .column("admin.developer.grantee", |grant, _| {
                grant.user.name.clone().into()
            })
            .drawn(|grant, cx| {
                let used = grant.used_at.map(|at| when(Some(at), cx).to_string());
                let used = used.unwrap_or_else(|| "\u{2014}".into());
                let label = cx.text("admin.developer.lastUsed");
                column()
                    .child(two(grant.user.name.clone(), grant.scopes.join(", "), cx))
                    .child(quiet(format!("{label}: {used}"), cx))
                    .into_any_element()
            })
            .column("admin.developer.grantedAt", |grant, cx| {
                when(Some(grant.granted_at), cx)
            })
            .wide(130.)
            .act("revoke", "block", "admin.developer.revoke", revoke)
            .says("apps", "admin.developer.noGrants", None)
        });
        Self { name, list }
    }
}
impl Sheet for Letting {
    type Read = ();
    const FOLLOWS: &'static [&'static str] = &["identity.grant"];

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        with("admin.developer.grantsFor", "app", self.name.clone(), cx)
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        filling(vec![], board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
