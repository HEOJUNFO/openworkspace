//! Mail: mailboxes several people open with their own accounts, and the further addresses of a mailbox.

use super::{Page, Read};
use crate::common::*;
use ows_api::mail::{
    AliasAdd, AliasAddInput, AliasList, AliasListInput, AliasRemove, AliasRemoveInput,
    SharedCreate, SharedCreateInput, SharedList, SharedListInput, SharedMemberSet,
    SharedMemberSetInput, SharedRemove, SharedRemoveInput,
    alias_list::Aliase,
    shared_list::{Member, SharedItem},
};

const PAGE: usize = 50;

pub fn list(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<SharedItem>> {
    let opened = on(cx, |board: &mut Page, address: String, window, cx| {
        let list = &board.sheet.shared;
        list.update(cx, |list, cx| list.mark(Some(address.clone()), cx));
        board.beside::<One>(address.clone(), window, cx, |window, cx| {
            One::new(address, window, cx)
        });
    });
    cx.new(|cx| {
        Records::<SharedItem>::new(
            |one| one.address.clone(),
            |api, query| {
                let from = query.after.as_ref().and_then(|at| at.parse::<usize>().ok());
                let from = from.unwrap_or_default();
                let answer = api.call::<SharedList>(&SharedListInput {
                    summary: Some(true),
                    offset: Some(from as i64),
                    limit: Some(PAGE as i64 + 1),
                    ..Default::default()
                })?;
                let mut rows = answer.shared;
                let more = rows.len() > PAGE;
                rows.truncate(PAGE);
                Ok(Batch {
                    rows,
                    next: more.then(|| (from + PAGE).to_string()),
                })
            },
            window,
            cx,
        )
        .column("admin.mail.admin.sharedName", |one, _| {
            one.name.clone().into()
        })
        .column("admin.mail.admin.sharedAddress", |one, _| {
            one.address.clone().into()
        })
        .searched("ui.search", window, cx)
        .opens(move |one, window, cx| opened(one.address.clone(), window, cx))
        .says("group", "admin.mail.admin.none", None)
    })
}
pub fn aliases(window: &mut Window, cx: &mut Context<Page>) -> Entity<Records<Aliase>> {
    let remove = on_one(cx, |board: &mut Page, one: Aliase, window, cx| {
        let words = (
            format!(
                "{} {}",
                cx.text("admin.mail.admin.aliases.remove"),
                one.alias
            )
            .into(),
            cx.text("admin.mailbox.aliasLead"),
            cx.text("admin.mail.admin.aliases.remove"),
        );
        let said = "admin.mail.admin.aliases.removed";
        board.sure(words, true, said, window, cx, move |api| {
            let alias = one.alias.clone();
            api.call::<AliasRemove>(&AliasRemoveInput { alias })
        });
    });
    cx.new(|cx| {
        Records::<Aliase>::new(
            |one| one.alias.clone(),
            |api, _| {
                let answer = api.call::<AliasList>(&AliasListInput::default())?;
                Ok(answer.aliases.into())
            },
            window,
            cx,
        )
        .column("admin.mail.admin.aliases.alias", |one, _| {
            one.alias.clone().into()
        })
        .column("admin.mail.admin.aliases.target", |one, _| {
            one.mailbox.clone().into()
        })
        .searched("ui.search", window, cx)
        .act(
            "remove",
            "delete",
            "admin.mail.admin.aliases.remove",
            remove,
        )
        .says("alternate_email", "admin.mail.admin.none", None)
    })
}

pub fn draw(board: &Page, _: &Read, cx: &mut Context<Page>) -> Parts {
    let (title, hint) = (
        cx.text("admin.mail.admin.shared"),
        cx.text("admin.mail.admin.sharedHint"),
    );
    let new = also("new-shared", "admin.mail.admin.createShared", cx, create);
    let shared = block(title, Some(hint), vec![new], cx);
    let shared = shared.child(super::within(&board.sheet.shared, 260.));
    let title = cx.text("admin.mail.admin.aliases.title");
    let hint = cx.text("admin.mail.admin.aliases.hint");
    let new = also("new-alias", "admin.mail.admin.aliases.add", cx, add_alias);
    let aliases = block(title, Some(hint), vec![new], cx);
    let aliases = aliases.child(super::within(&board.sheet.aliases, 240.));
    vec![shared.into_any_element(), aliases.into_any_element()]
}
fn at_domain(board: &Page, name: &str) -> String {
    let domain = board
        .read
        .ready()
        .and_then(|read| read.overview.domains.first());
    domain
        .map(|domain| format!("{name}@{domain}"))
        .unwrap_or_default()
}
fn create(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let hint = at_domain(board, "support");
    let form = Form::new(window, cx, |form| {
        form.line("address", "admin.mail.admin.sharedAddress", "")
            .hint(hint)
            .needed()
            .line("name", "admin.mail.admin.sharedName", "");
    });
    let label = "admin.mail.admin.createShared";
    let said = "admin.mailbox.sharedMade";
    let ask = asking(label, label, cx);
    board.ask(ask, form, said, window, cx, |api, given| {
        api.call::<SharedCreate>(&SharedCreateInput {
            address: given.text("address").trim().into(),
            name: given.some("name"),
        })
    });
}
fn add_alias(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let hint = at_domain(board, "sales");
    let rows = board.sheet.mailboxes.read(cx).rows().iter();
    let boxes = rows
        .map(|one| Choice::from((one.address.clone(), one.address.clone())).with(one.name.clone()));
    let boxes: Vec<_> = boxes.collect();
    let form = Form::new(window, cx, |form| {
        form.line("alias", "admin.mail.admin.aliases.alias", "")
            .hint(hint)
            .needed();
        if boxes.is_empty() {
            form.line("mailbox", "admin.mail.admin.aliases.target", "");
        } else {
            form.pick("mailbox", "admin.mail.admin.aliases.target", "", boxes);
        }
        form.needed();
    });
    let label = "admin.mail.admin.aliases.add";
    let said = "admin.mail.admin.aliases.added";
    let ask = asking(label, label, cx);
    board.ask(ask, form, said, window, cx, |api, given| {
        api.call::<AliasAdd>(&AliasAddInput {
            alias: given.text("alias").trim().into(),
            mailbox: given.text("mailbox").trim().into(),
        })
    });
}

/// A shared mailbox beside the list, with who may do what in it.
struct One {
    address: String,
    members: Entity<Records<Member>>,
}
impl One {
    fn new(address: String, window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let change = on_one(cx, change);
        let mailbox = address.clone();
        let members = cx.new(|cx| {
            Records::<Member>::new(
                |member| member.user.clone(),
                move |api, query| {
                    let from = query.after.as_ref().and_then(|at| at.parse::<usize>().ok());
                    let from = from.unwrap_or_default();
                    let answer = api.call::<SharedList>(&SharedListInput {
                        address: Some(mailbox.clone()),
                        member_offset: Some(from as i64),
                        member_limit: Some(PAGE as i64),
                        ..Default::default()
                    })?;
                    let one = answer.shared.into_iter().next();
                    let more = one
                        .as_ref()
                        .is_some_and(|one| one.more_members == Some(true));
                    Ok(Batch {
                        rows: one.map(|one| one.members).unwrap_or_default(),
                        next: more.then(|| (from + PAGE).to_string()),
                    })
                },
                window,
                cx,
            )
            .column("admin.mail.admin.person", |member, _| {
                member.name.clone().into()
            })
            .drawn(|member, cx| two(member.name.clone(), rights(member, cx), cx))
            .act("change", "edit", "admin.mailbox.rights", change)
            .says("person", "admin.mail.admin.noMembers", None)
        });
        Self { address, members }
    }
}
fn rights(member: &Member, cx: &App) -> SharedString {
    let rights = [
        (member.read, "admin.mail.admin.read"),
        (member.send_as, "admin.mail.admin.sendAs"),
        (member.manage, "admin.mail.admin.manage"),
    ];
    let rights = rights.iter().filter(|(has, _)| *has);
    let rights = rights.map(|(_, name)| cx.text(name).to_string());
    rights.collect::<Vec<_>>().join(", ").into()
}
/// Changes what a member may do in the mailbox. Whoever may do nothing in it is no member any more.
fn change(
    board: &mut Board<One>,
    member: Member,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let now = [
        (member.read, "read"),
        (member.send_as, "send"),
        (member.manage, "manage"),
    ];
    let now = now.iter().filter(|(has, _)| *has);
    let now: Vec<_> = now.map(|(_, name)| (*name).to_owned()).collect();
    let all = [
        Choice::from(("read", cx.text("admin.mail.admin.read"))),
        Choice::from(("send", cx.text("admin.mail.admin.sendAs"))),
        Choice::from(("manage", cx.text("admin.mail.admin.manage"))),
    ];
    let form = Form::new(window, cx, |form| {
        form.ticks("rights", "admin.mailbox.rights", now, all.to_vec())
            .help("admin.mailbox.noRights");
    });
    let mailbox = board.sheet.address.clone();
    let ask = Ask::new(member.name.clone(), cx.text("ui.save"));
    let said = "admin.mail.admin.saved";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let rights = given.many("rights");
        let has = |name: &str| rights.iter().any(|one| one == name);
        api.call::<SharedMemberSet>(&SharedMemberSetInput {
            mailbox: mailbox.clone(),
            user: member.user.clone(),
            read: has("read"),
            send_as: has("send"),
            manage: has("manage"),
            create_only: None,
        })
    });
}
impl Sheet for One {
    type Read = ();
    const FOLLOWS: &'static [&'static str] = &["mail.shared"];

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, _: &App) -> SharedString {
        self.address.clone().into()
    }
    fn actions(_: &Board<Self>, (): &(), cx: &mut Context<Board<Self>>) -> Parts {
        vec![
            also("add", "admin.mail.admin.add", cx, |board, window, cx| {
                let people = Known::colleagues("", cx);
                let form = Form::new(window, cx, |form| {
                    form.pick("person", "admin.mail.admin.addMember", "", people)
                        .needed();
                });
                let mailbox = board.sheet.address.clone();
                let ask = asking("admin.mail.admin.addMember", "admin.mail.admin.add", cx);
                let said = "admin.mail.admin.saved";
                board.ask(ask, form, said, window, cx, move |api, given| {
                    api.call::<SharedMemberSet>(&SharedMemberSetInput {
                        mailbox: mailbox.clone(),
                        user: given.text("person"),
                        read: true,
                        send_as: false,
                        manage: false,
                        // Whoever is a member already keeps what they may do.
                        create_only: Some(true),
                    })
                });
            }),
            also(
                "remove",
                "admin.mail.admin.removeShared",
                cx,
                |board, window, cx| {
                    let words = (
                        cx.text("admin.mail.admin.removeShared"),
                        cx.text("admin.mailbox.removeSharedLead"),
                        cx.text("admin.mail.admin.removeShared"),
                    );
                    let mailbox = board.sheet.address.clone();
                    let said = "admin.mailbox.sharedGone";
                    board.sure(words, true, said, window, cx, move |api| {
                        let mailbox = mailbox.clone();
                        api.call::<SharedRemove>(&SharedRemoveInput { mailbox })
                    });
                },
            ),
        ]
    }
    fn draw(board: &Board<Self>, (): &(), _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        filling(vec![], board.sheet.members.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.members.update(cx, |list, cx| list.again(cx));
    }
}
