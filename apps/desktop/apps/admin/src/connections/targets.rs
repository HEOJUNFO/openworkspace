//! The conversations on chat platforms that people may send messages to: a webhook posts to one, and an app the
//! organization installed there to those it is in.

use super::platforms::{FOLLOWS, Platforms, platform_name};
use crate::common::*;
pub use ows_api::identity::platform_target_get::Target;
use ows_api::identity::{
    PlatformTargetConversationSearch, PlatformTargetConversationSearchInput, PlatformTargetCreate,
    PlatformTargetCreateInput, PlatformTargetGet, PlatformTargetGetInput, PlatformTargetList,
    PlatformTargetListInput, PlatformTargetPairedWrite, PlatformTargetPairedWriteInput,
    PlatformTargetRemove, PlatformTargetRemoveInput, PlatformTargetSourceCheck,
    PlatformTargetSourceCheckInput, PlatformTargetTest, PlatformTargetTestInput,
    PlatformTargetUpdate, PlatformTargetUpdateInput, PlatformTargetWebhookList,
    PlatformTargetWebhookListInput,
    platform_installation_list::Installation,
    platform_target_create::Audience as NewAudience,
    platform_target_get::{Audience, Tested},
    platform_target_webhook_list::Webhook,
};
use std::collections::BTreeMap;

fn name_of(target: &Target) -> String {
    let display = &target.display;
    match &display.workspace {
        Some(workspace) => format!("{workspace} / {}", display.conversation),
        None => display.conversation.clone(),
    }
}
fn audience(audience: &Audience, cx: &App) -> SharedString {
    let who = audience.who.as_str();
    let groups = audience.groups.as_ref().filter(|groups| !groups.is_empty());
    let Some(groups) = groups.filter(|_| who != "everyone") else {
        return cx.text(&format!("admin.identity.platformTarget.audience.{who}"));
    };
    let names: Vec<_> = groups
        .iter()
        .map(|id| Known::group(id, cx).to_string())
        .collect();
    let text = if who == "groups" {
        "admin.identity.platformTarget.audience.groupsNamed"
    } else {
        "admin.identity.platformTarget.audience.rulesNamed"
    };
    with(text, "groups", names.join(", "), cx)
}
fn tested(tested: Option<&Tested>, cx: &App) -> SharedString {
    let Some(tested) = tested else {
        return cx.text("admin.identity.platformTarget.notTested");
    };
    let time = when(Some(tested.at as f64), cx).to_string();
    if tested.sent {
        return with("admin.identity.platformTarget.sentAt", "time", time, cx);
    }
    let why = why(tested.why.as_deref(), cx).to_string();
    let given = [("time", time.into()), ("reason", why.into())];
    cx.text_with("admin.identity.platformTarget.failedAt", &given)
}
fn why(why: Option<&str>, cx: &App) -> SharedString {
    cx.text(&format!(
        "admin.identity.platformTarget.why.{}",
        why.unwrap_or("unknown")
    ))
}
fn connection(target: &Target, cx: &App) -> SharedString {
    cx.text(if target.connection == "webhook" {
        "admin.identity.platformTarget.webhookSendsOnly"
    } else {
        "admin.identity.platformTarget.app"
    })
}

pub fn list(window: &mut Window, cx: &mut Context<Board<Platforms>>) -> Entity<Records<Target>> {
    let opened = on(
        cx,
        |board: &mut Board<Platforms>, id: String, window, cx| {
            open_target(board, id, window, cx);
        },
    );
    cx.new(|cx| {
        Records::<Target>::new(
            |target| target.id.clone(),
            |api, _| {
                let input = PlatformTargetListInput::default();
                Ok(api.call::<PlatformTargetList>(&input)?.into())
            },
            window,
            cx,
        )
        .column("admin.identity.platformTarget.name", |one, _| {
            name_of(one).into()
        })
        .drawn(|one, cx| two(name_of(one), one.display.platform.clone(), cx))
        .column("admin.identity.platformTarget.connection", connection)
        .wide(150.)
        .column("admin.identity.platformTarget.whoMay", |one, cx| {
            audience(&one.audience, cx)
        })
        .wide(200.)
        .column("admin.identity.platformTarget.lastTest", |one, cx| {
            tested(one.tested.as_ref(), cx)
        })
        .wide(200.)
        .searched("ui.search", window, cx)
        .opens(move |one, window, cx| opened(one.id.clone(), window, cx))
        .says("chat", "admin.identity.platformTarget.empty", None)
        .follows(FOLLOWS, cx)
    })
}
pub fn open_target(
    board: &mut Board<Platforms>,
    id: String,
    window: &mut Window,
    cx: &mut Context<Board<Platforms>>,
) {
    board
        .sheet
        .targets
        .update(cx, |list, cx| list.mark(Some(id.clone()), cx));
    board.beside::<One>(id.clone(), window, cx, |_, _| One { id });
}

/// Who may send there, as fields of a form.
fn ask_audience(form: &mut Making<'_, '_>, now: &Audience) {
    let who = ["everyone", "groups", "rules"].map(|who| {
        let name = format!("admin.identity.platformTarget.audience.{who}");
        Choice::from((who, form.app().text(&name)))
    });
    let groups = Known::of(form.app()).groups.clone();
    form.open(
        "who",
        "admin.identity.platformTarget.whoMay",
        &now.who,
        who.into(),
    )
    .help("admin.identity.platformTarget.guestsNever")
    .ticks(
        "groups",
        "admin.programs.groups",
        now.groups.clone().unwrap_or_default(),
        groups,
    )
    .help("admin.platforms.ruleGroups")
    .when("who", &["groups", "rules"]);
}
fn audience_of(given: &Given) -> NewAudience {
    let who = given.text("who");
    let groups = given.many("groups");
    let several = who == "groups" || who == "rules" && !groups.is_empty();
    NewAudience {
        groups: several.then_some(groups),
        who,
    }
}
fn everyone() -> Audience {
    Audience {
        who: "everyone".into(),
        groups: None,
    }
}

/// What a webhook keeps secret beside its address, as fields. They are named by the platform, and shown for it alone.
const SECRETS: [&str; 3] = ["secret-a", "secret-b", "secret-c"];
fn secret_name(id: &str, cx: &App) -> SharedString {
    let known = format!("admin.identity.platformTarget.secret.{id}");
    let known = cx.language().text_if(&known);
    known.unwrap_or_else(|| id.to_owned().into())
}

pub fn add_webhook(
    board: &mut Board<Platforms>,
    window: &mut Window,
    cx: &mut Context<Board<Platforms>>,
) {
    let work = |api: &Api| {
        api.call::<PlatformTargetWebhookList>(&PlatformTargetWebhookListInput::default())
    };
    board.act_then(window, cx, work, |board, webhooks, window, cx| {
        let platforms = webhooks.iter().map(|webhook| {
            Choice::from((
                webhook.platform.clone(),
                platform_name(&webhook.platform, cx),
            ))
        });
        let platforms: Vec<_> = platforms.collect();
        let form = Form::new(window, cx, |form| {
            form.one(
                "platform",
                "admin.identity.platformSetup.platform",
                "",
                platforms,
            );
        });
        let title = "admin.identity.platformTarget.addWebhook";
        let work = |_: &Api, given: &Given| Ok(given.text("platform"));
        let ask = asking(title, "admin.next", cx);
        board.ask_then(
            ask,
            form,
            window,
            cx,
            work,
            move |board, platform, window, cx| {
                if let Some(webhook) = webhooks.iter().find(|one| one.platform == platform) {
                    ask_webhook(board, webhook, window, cx);
                }
            },
        );
    });
}
fn ask_webhook(
    board: &mut Board<Platforms>,
    webhook: &Webhook,
    window: &mut Window,
    cx: &mut Context<Board<Platforms>>,
) {
    let form = Form::new(window, cx, |form| {
        form.note("admin.identity.platformTarget.webhookLead")
            .secret("address", "admin.identity.platformTarget.address")
            .needed()
            .help("admin.identity.platformTarget.addressNote");
        for (name, field) in SECRETS.into_iter().zip(&webhook.secrets) {
            let label = secret_name(&field.id, form.app());
            form.secret(name, "");
            if field.required {
                form.called(label).needed();
            } else {
                let optional = "admin.identity.platformTarget.secretOptional";
                let label = with(optional, "name", label, form.app());
                form.called(label);
            }
        }
        form.line(
            "conversation",
            "admin.identity.platformTarget.conversationName",
            "",
        )
        .needed()
        .line(
            "workspace",
            "admin.identity.platformTarget.workspaceName",
            "",
        );
        ask_audience(form, &everyone());
    });
    let title = "admin.identity.platformTarget.addWebhook";
    let ask = asking(title, "admin.identity.platformTarget.add", cx);
    let webhook = webhook.clone();
    let work = move |api: &Api, given: &Given| {
        let secrets = SECRETS.into_iter().zip(&webhook.secrets);
        let secrets =
            secrets.filter_map(|(name, field)| Some((field.id.clone(), given.some(name)?)));
        let secrets: BTreeMap<_, _> = secrets.collect();
        api.call::<PlatformTargetCreate>(&PlatformTargetCreateInput {
            platform: webhook.platform.clone(),
            connection: "webhook".into(),
            address: given.some("address"),
            secrets: Some(secrets).filter(|secrets| !secrets.is_empty()),
            conversation: given.some("conversation"),
            workspace: given.some("workspace"),
            audience: Some(audience_of(given)),
            ..Default::default()
        })
    };
    board.ask_then(ask, form, window, cx, work, |board, made, window, cx| {
        board.touched(cx);
        open_target(board, made.id, window, cx);
    });
}

/// A conversation the organization's app is in: by its link, or found by its name.
pub fn add_conversation(
    board: &mut Board<Platforms>,
    installations: &[Installation],
    window: &mut Window,
    cx: &mut Context<Board<Platforms>>,
) {
    let known: Vec<_> = installations
        .iter()
        .map(|one| (one.id.clone(), one.platform.clone()))
        .collect();
    let choices = installations.iter().map(|one| {
        let name = one.installation.as_ref().unwrap_or(&one.app_name);
        Choice::from((
            one.id.clone(),
            format!("{name} \u{b7} {}", platform_name(&one.platform, cx)),
        ))
    });
    let choices: Vec<_> = choices.collect();
    let begin = known.first().map(|(id, _)| id.clone()).unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        let ways = [
            ("link", "admin.identity.platformTarget.byLink"),
            ("name", "admin.identity.platformTarget.byName"),
        ];
        let ways = ways.map(|(way, name)| Choice::from((way, form.app().text(name))));
        form.one(
            "app",
            "admin.identity.platformTarget.installation",
            &begin,
            choices,
        )
        .open("way", "admin.platforms.way", "link", ways.into())
        .line("link", "admin.identity.platformTarget.link", "")
        .needed()
        .help("admin.identity.platformTarget.linkNote")
        .when("way", &["link"])
        .line("query", "admin.identity.platformTarget.query", "")
        .when("way", &["name"])
        .line(
            "workspace",
            "admin.identity.platformTarget.workspaceName",
            "",
        );
        ask_audience(form, &everyone());
    });
    let title = "admin.identity.platformTarget.addConversation";
    let ask = asking(title, "admin.next", cx);
    let work = move |api: &Api, given: &Given| {
        let installation = given.text("app");
        let platform = known.iter().find(|(id, _)| *id == installation);
        let input = PlatformTargetCreateInput {
            platform: platform
                .map(|(_, platform)| platform.clone())
                .unwrap_or_default(),
            connection: "app".into(),
            link: given.some("link").filter(|_| given.text("way") == "link"),
            workspace: given.some("workspace"),
            audience: Some(audience_of(given)),
            installation: Some(installation.clone()),
            ..Default::default()
        };
        if input.link.is_some() {
            return api.call::<PlatformTargetCreate>(&input).map(Ok);
        }
        let query = given.some("query");
        let found = PlatformTargetConversationSearchInput {
            installation,
            query,
        };
        let found = api.call::<PlatformTargetConversationSearch>(&found)?;
        Ok(Err((input, found.conversations)))
    };
    board.ask_then(
        ask,
        form,
        window,
        cx,
        work,
        |board, made, window, cx| match made {
            Ok(made) => {
                board.touched(cx);
                open_target(board, made.id, window, cx);
            }
            Err((input, found)) => {
                let form = Form::new(window, cx, |form| {
                    if found.is_empty() {
                        form.note("admin.identity.platformTarget.noneFound");
                    }
                    let found = found
                        .into_iter()
                        .map(|one| Choice::from((one.id, one.name)));
                    form.open("conversation", "admin.platforms.found", "", found.collect())
                        .needed();
                });
                let title = "admin.identity.platformTarget.addConversation";
                let ask = asking(title, "admin.identity.platformTarget.add", cx);
                let work = move |api: &Api, given: &Given| {
                    let mut input = input.clone();
                    input.conversation_id = given.some("conversation");
                    api.call::<PlatformTargetCreate>(&input)
                };
                board.ask_then(ask, form, window, cx, work, |board, made, window, cx| {
                    board.touched(cx);
                    open_target(board, made.id, window, cx);
                });
            }
        },
    );
}

/// A target, beside the list.
struct One {
    id: String,
}
impl Sheet for One {
    type Read = Target;
    const FOLLOWS: &'static [&'static str] = FOLLOWS;

    fn read(&self, _: &Route, _: &App) -> Reading<Target> {
        let id = self.id.clone();
        reading(move |api| api.call::<PlatformTargetGet>(&PlatformTargetGetInput { id }))
    }
    fn title(&self, read: Option<&Target>, _: &App) -> SharedString {
        read.map(|read| name_of(read).into()).unwrap_or_default()
    }
    fn draw(
        _: &Board<Self>,
        target: &Target,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let mut parts: Parts = vec![];
        parts.extend(draw_writing(target, cx));
        parts.extend(draw_source(target, cx));
        if target.can.post && target.write_status.is_none() {
            let id = target.id.clone();
            let test = first(
                "test",
                "admin.identity.platformTarget.sendTest",
                cx,
                move |board, window, cx| {
                    send_test(board, id.clone(), window, cx);
                },
            );
            let words = cx.text("admin.identity.platformTarget.testNote");
            let said = tested(target.tested.as_ref(), cx);
            let title = cx.text("admin.identity.platformTarget.test");
            let test = block(title, Some(words), vec![test], cx).child(quiet(said, cx));
            parts.push(test.into_any_element());
        }
        parts.push(draw_names(target, cx));
        parts.push(draw_abilities(target, cx));
        let (id, name) = (target.id.clone(), name_of(target));
        let remove = "admin.identity.platformSetup.remove";
        parts.push(
            row()
                .child(also("remove", remove, cx, move |board, window, cx| {
                    let words = (
                        with("admin.identity.sso.removeTitle", "name", &name, cx),
                        cx.text("admin.identity.platformTarget.removeNote"),
                        cx.text(remove),
                    );
                    let id = id.clone();
                    board.sure(words, true, "admin.deleted", window, cx, move |api| {
                        let id = id.clone();
                        api.call::<PlatformTargetRemove>(&PlatformTargetRemoveInput { id })
                    });
                }))
                .into_any_element(),
        );
        Body::Parts(parts)
    }
}
fn send_test(
    board: &mut Board<One>,
    id: String,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let work = move |api: &Api| api.call::<PlatformTargetTest>(&PlatformTargetTestInput { id });
    board.act_then(window, cx, work, |board, answer, window, cx| {
        board.touched(cx);
        let said = if answer.sent {
            cx.text("admin.identity.platformTarget.sent")
        } else {
            let reason = why(answer.why.as_deref(), cx).to_string();
            with(
                "admin.identity.platformTarget.notSent",
                "reason",
                reason,
                cx,
            )
        };
        toast(said, window, cx);
    });
}

fn draw_names(target: &Target, cx: &mut Context<Board<One>>) -> AnyElement {
    let one = target.clone();
    let edit = also(
        "edit",
        "admin.identity.sa.edit",
        cx,
        move |board, window, cx| {
            ask_change(board, &one, window, cx);
        },
    );
    let mut rows = vec![
        (
            cx.text("admin.identity.platformTarget.conversationName"),
            target.display.conversation.clone().into(),
        ),
        (
            cx.text("admin.identity.platformTarget.workspaceName"),
            target.display.workspace.clone().unwrap_or_default().into(),
        ),
        (
            cx.text("admin.identity.platformTarget.connection"),
            connection(target, cx),
        ),
        (
            cx.text("admin.identity.platformTarget.whoMay"),
            audience(&target.audience, cx),
        ),
    ];
    for field in target.secrets.iter().flatten() {
        let name = if field.id == "address" {
            cx.text("admin.identity.platformTarget.address")
        } else {
            secret_name(&field.id, cx)
        };
        let set = cx.text(if field.set {
            "admin.identity.platformTarget.setHidden"
        } else {
            "admin.identity.platformSetup.notSet"
        });
        rows.push((name, set));
    }
    block(
        cx.text("admin.identity.platformTarget.names"),
        None,
        vec![edit],
        cx,
    )
    .child(facts(rows, cx))
    .into_any_element()
}
fn ask_change(
    board: &mut Board<One>,
    target: &Target,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let secrets = target.secrets.clone().unwrap_or_default();
    let secrets: Vec<_> = secrets
        .into_iter()
        .filter(|field| field.id != "address")
        .collect();
    let webhook = target.connection == "webhook";
    let form = Form::new(window, cx, |form| {
        let display = &target.display;
        let workspace = display.workspace.as_deref().unwrap_or_default();
        form.line(
            "conversation",
            "admin.identity.platformTarget.conversationName",
            &display.conversation,
        )
        .needed()
        .line(
            "workspace",
            "admin.identity.platformTarget.workspaceName",
            workspace,
        );
        ask_audience(form, &target.audience);
        if webhook {
            form.heading("admin.identity.platformTarget.addressTitle")
                .note("admin.platforms.keep")
                .secret("address", "admin.identity.platformTarget.address");
            for (name, field) in SECRETS.into_iter().zip(&secrets) {
                let label = secret_name(&field.id, form.app());
                form.secret(name, "").called(label);
            }
        }
    });
    let id = target.id.clone();
    let ask = asking("admin.identity.platformTarget.names", "admin.save", cx);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let entered = SECRETS.into_iter().zip(&secrets);
        let entered =
            entered.filter_map(|(name, field)| Some((field.id.clone(), given.some(name)?)));
        let entered: BTreeMap<_, _> = entered.collect();
        api.call::<PlatformTargetUpdate>(&PlatformTargetUpdateInput {
            id: id.clone(),
            address: given.some("address"),
            secrets: Some(entered).filter(|entered| !entered.is_empty()),
            conversation: given.some("conversation"),
            workspace: Some(given.text("workspace")),
            audience: Some(audience_of(given)),
        })
    });
}
fn draw_abilities(target: &Target, cx: &App) -> AnyElement {
    let can = &target.can;
    let rows = [
        ("post", can.post),
        ("threadReply", can.thread_reply),
        ("edit", can.edit),
        ("mentions", can.mentions),
        ("ordinaryMessages", can.ordinary_messages),
        ("directMessages", can.direct_messages),
        ("files", can.files),
    ];
    let rows = rows.map(|(id, can)| {
        let can = cx.text(if can {
            "admin.identity.platformSetup.supported"
        } else {
            "admin.identity.platformSetup.unsupported"
        });
        (
            cx.text(&format!("admin.identity.platformTarget.can.{id}")),
            can,
        )
    });
    let words = cx.text(if target.connection == "webhook" {
        "admin.identity.platformTarget.webhookCan"
    } else {
        "admin.identity.platformTarget.appCan"
    });
    block(
        cx.text("admin.identity.platformTarget.canTitle"),
        Some(words),
        vec![],
        cx,
    )
    .child(facts(rows.into(), cx))
    .into_any_element()
}

/// Sending to a private conversation begins with an activity there that proves the app belongs in it.
fn draw_writing(target: &Target, cx: &mut Context<Board<One>>) -> Option<AnyElement> {
    let status = target.write_status.as_ref()?;
    let press =
        |id: &'static str, label: &str, does: Option<&'static str>, cx: &Context<Board<One>>| {
            let target = target.id.clone();
            also(id, label, cx, move |board: &mut Board<One>, window, cx| {
                let id = target.clone();
                let Some(action) = does else {
                    return board.again(cx);
                };
                board.act("ui.saved", window, cx, move |api| {
                    let action = action.into();
                    api.call::<PlatformTargetPairedWrite>(&PlatformTargetPairedWriteInput {
                        id,
                        action,
                    })
                });
            })
        };
    let mut actions: Parts = vec![];
    if matches!(status.state.as_str(), "off" | "expired") {
        let label = "admin.identity.platformTarget.writeBegin";
        actions.push(press("write-begin", label, Some("begin"), cx));
    } else {
        let (label, does) = match status.state.as_str() {
            "waiting" => ("admin.identity.platformTarget.writeUpdate", None),
            "checking" => ("admin.identity.platformTarget.writeRefresh", Some("check")),
            _ => ("admin.identity.platformTarget.writeCheck", Some("check")),
        };
        if status.state != "ready" {
            actions.push(press("write-check", label, does, cx));
        }
        let label = "admin.identity.platformTarget.writeDisable";
        actions.push(press("write-disable", label, Some("disable"), cx));
    }
    let words = format!("admin.identity.platformTarget.write.{}", status.state);
    let words = with(&words, "platform", &target.display.platform, cx);
    let title = cx.text("admin.identity.platformTarget.writeTitle");
    let challenge = status.challenge.clone();
    let part = block(title, Some(words), actions, cx)
        .children(challenge.map(|challenge| copied("copy-challenge", challenge, cx)));
    Some(part.into_any_element())
}
/// Whether the app may read a private space and its events.
fn draw_source(target: &Target, cx: &mut Context<Board<One>>) -> Option<AnyElement> {
    let scopes = target.source_scopes.as_ref()?;
    let id = target.id.clone();
    let check = also(
        "check-source",
        "admin.identity.platformTarget.sourceCheck",
        cx,
        move |board, window, cx| {
            let id = id.clone();
            let work = move |api: &Api| {
                api.call::<PlatformTargetSourceCheck>(&PlatformTargetSourceCheckInput { id })
            };
            board.act_then(window, cx, work, |_, answer, window, cx| {
                let said = match answer.why.as_deref() {
                    _ if answer.ready => cx.text("admin.identity.platformTarget.sourceReady"),
                    Some(why @ ("not_allowed" | "unknown")) => {
                        cx.text(&format!("admin.identity.platformTarget.sourceWhy.{why}"))
                    }
                    other => why(other, cx),
                };
                toast(said, window, cx);
            });
        },
    );
    let words = cx.text("admin.identity.platformTarget.sourceScopes");
    let part = block(
        cx.text("admin.identity.platformTarget.sourceTitle"),
        Some(words),
        vec![check],
        cx,
    )
    .children(scopes.iter().map(|scope| quiet(scope.clone(), cx)));
    Some(part.into_any_element())
}
