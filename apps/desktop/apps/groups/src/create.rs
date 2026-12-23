//! A new group: what it is, who may do what in it, who is in it from the beginning, and whether a space of Chat goes
//! with it.

use crate::{
    settings::{given_policies, policies},
    shared::*,
};
use ows_api::organization::{
    GroupCreate, GroupCreateInput, group_create::InitialMember, group_get::Settings as Now,
};

const SPACES: [&str; 3] = ["none", "new", "existing"];

pub fn ask(window: &mut Window, cx: &mut App) {
    let spaces =
        SPACES.map(|space| Choice::from((space, cx.text(&format!("groups.spaces.{space}")))));
    let subscriptions = choices("groups.subscription.", SUBSCRIPTIONS, cx);
    let me = Workspace::of(cx).me.user.id.clone();
    let now = Now {
        join_policy: Some("invited_only".into()),
        post_policy: Some("members".into()),
        archive_visibility: Some("members".into()),
        moderation_policy: Some("none".into()),
        discoverable: Some(true),
        collaborative_inbox: Some(false),
        distribution_enabled: Some(true),
    };
    let form = Form::new(window, cx, |form| {
        let mail = form.app().text("groups.app.emailPlaceholder");
        let other = me.clone();
        form.heading("groups.groupDetails")
            .line("name", "groups.name", "")
            .needed()
            .line("email", "groups.address", "")
            .hint(mail)
            .help("groups.noMail")
            .lines("description", "groups.description", "")
            .file("avatar", "groups.avatar")
            .help("groups.avatarHint")
            .heading("groups.joinSettings");
        policies(form, &now, false);
        form.heading("groups.members")
            .people("managers", "groups.managers", |people| {
                people.finds(&["person"], &["directory"]).without([me])
            })
            .people("members", "groups.addWho", |people| {
                people.finds(&["person"], &["directory"]).without([other])
            })
            .help("groups.ownerHelp")
            .one(
                "subscription",
                "groups.initialSubscription",
                "each",
                subscriptions,
            )
            .one("space", "groups.spaces.title", "none", spaces.into())
            .help("groups.spaces.afterCreate");
    });
    let ask = Ask::new(cx.text("groups.create"), cx.text("groups.createAction")).width(600.);
    let wrong = cx.text("groups.avatarError");
    let work = move |api: &Api, given: &Given| {
        let avatar_png = given
            .file("avatar")
            .map(|path| crate::settings::avatar(&path, &wrong))
            .transpose()?;
        let role = |field: &str, role: &'static str| {
            let ids = given.many(field).into_iter();
            ids.map(move |id| InitialMember {
                id,
                role: role.to_owned(),
            })
        };
        let managers = given.many("managers");
        let members = role("members", "member").filter(|one| !managers.contains(&one.id));
        let group = api.call::<GroupCreate>(&GroupCreateInput {
            name: given.text("name"),
            email: given.some("email"),
            avatar_png,
            initial_members: Some(role("managers", "manager").chain(members).collect()),
            subscription: given.some("subscription"),
            slug: None,
            description: given.some("description"),
            settings: Some(given_policies(given)),
        })?;
        Ok((group, given.text("space")))
    };
    let then = |(group, space): (Group, String), window: &mut Window, cx: &mut App| {
        toast(with("groups.created", "name", &group.name, cx), window, cx);
        let place = if space == "none" {
            place(&group.id)
        } else {
            inside(&group.id, "settings").with("space", &space)
        };
        open(place, window, cx);
    };
    ows_ui::form::ask(ask, form, work, then, window, cx);
}
