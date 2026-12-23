//! Who is in a group: those who were put in it, or everyone it reaches through other groups; who asks to join; and
//! what a manager does with them.

use crate::shared::*;
use ows_api::organization::{
    GroupJoinrequestDecide, GroupJoinrequestDecideInput, GroupJoinrequestList,
    GroupJoinrequestListInput, GroupMemberAdd, GroupMemberAddInput, GroupMemberRemove,
    GroupMemberRemoveInput, GroupMemberRoleSet, GroupMemberRoleSetInput, GroupMembers,
    GroupMembersExpanded, GroupMembersExpandedInput, GroupMembersInput, group_add::Group as Member,
    group_join::Request, group_members_expanded::Member as Reached,
};

const ROLES: [&str; 3] = ["member", "manager", "owner"];

pub struct Members {
    id: String,
    board: WeakEntity<Board<Detail>>,
    direct: Entity<Records<Member>>,
    reached: Entity<Records<Reached>>,
    requests: Vec<Request>,
    all: bool,
}

/// Removes someone, once the person agrees to what follows from it.
fn remove(
    member: Member,
    id: String,
    board: WeakEntity<Board<Detail>>,
    window: &mut Window,
    cx: &mut App,
) {
    let group = group_of(&board, cx)
        .map(|group| group.name)
        .unwrap_or_default();
    let words = (
        with("groups.removeName", "name", &member.name, cx),
        with("groups.removeImpact", "group", group, cx),
        cx.text("groups.remove"),
    );
    let _ = board.update(cx, |board, cx| {
        board.sure(words, true, "groups.removed", window, cx, move |api| {
            api.call::<GroupMemberRemove>(&GroupMemberRemoveInput {
                id: id.clone(),
                kind: member.kind.clone(),
                member: member.id.clone(),
            })
        });
    });
}

impl Members {
    pub fn new(
        id: String,
        board: WeakEntity<Board<Detail>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut members = Self {
            direct: direct(id.clone(), board.clone(), window, cx),
            reached: reached(id.clone(), window, cx),
            requests: vec![],
            all: false,
            id,
            board,
        };
        members.read_requests(cx);
        members
    }
    fn read_requests(&mut self, cx: &mut Context<Self>) {
        let input = GroupJoinrequestListInput {
            id: self.id.clone(),
            state: Some("pending".into()),
        };
        // Someone who does not manage the group is refused, and sees none.
        cx.call::<GroupJoinrequestList>(input, |this, answer, _| {
            this.requests = answer.unwrap_or_default();
        });
    }
    pub fn again(&mut self, cx: &mut Context<Self>) {
        self.direct.update(cx, |list, cx| list.again(cx));
        self.reached.update(cx, |list, cx| list.again(cx));
        self.read_requests(cx);
    }

    /// Asks who is to be added, and as what.
    pub fn ask_add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let owns = group_of(&self.board, cx).is_none_or(|group| Rights::of(&group, cx).owns);
        let roles = choices("groups.role.", ROLES, cx);
        let roles: Vec<_> = roles
            .into_iter()
            .filter(|role| owns || role.value == "member")
            .collect();
        let mut without: Vec<_> = self
            .direct
            .read(cx)
            .rows()
            .iter()
            .map(|one| one.id.clone())
            .collect();
        without.push(self.id.clone());
        let form = Form::new(window, cx, |form| {
            form.people("who", "groups.addWho", |people| {
                people
                    .finds(&["person", "group"], &["directory", "group"])
                    .without(without)
            })
            .needed()
            .one("role", "groups.role", "member", roles)
            .help("groups.roleHelp");
        });
        let id = self.id.clone();
        let ask = asking("groups.addMembers", "groups.add", cx);
        let _ = self.board.update(cx, |board, cx| {
            board.ask(ask, form, "groups.added", window, cx, move |api, given| {
                for one in given.people("who") {
                    let group = one.kind == "group";
                    api.call::<GroupMemberAdd>(&GroupMemberAddInput {
                        id: id.clone(),
                        kind: if group { "group" } else { "user" }.to_owned(),
                        member: one.id,
                        role: (!group).then(|| given.text("role")),
                    })?;
                }
                Ok(())
            });
        });
    }

    fn decide(
        &self,
        request: &Request,
        approves: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = GroupJoinrequestDecideInput {
            group_id: self.id.clone(),
            request_id: request.id.clone(),
            decision: if approves { "approve" } else { "reject" }.to_owned(),
        };
        let group = group_of(&self.board, cx)
            .map(|group| group.name)
            .unwrap_or_default();
        let words = (
            with("groups.rejectRequest", "name", &request.user_name, cx),
            with("groups.requestImpact", "group", group, cx),
            cx.text("groups.app.reject"),
        );
        let _ = self.board.update(cx, |board, cx| {
            let work = move |api: &Api| api.call::<GroupJoinrequestDecide>(&input);
            if approves {
                board.act("groups.approved", window, cx, work);
            } else {
                board.sure(words, true, "groups.rejected", window, cx, work);
            }
        });
    }
    fn draw_requests(&self, fixed: bool, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.requests.is_empty() {
            return None;
        }
        let rows = self.requests.iter().map(|request| {
            let words = [&request.user_email, &request.message];
            let words: Vec<_> = words.into_iter().flatten().cloned().collect();
            let (yes, no) = (request.clone(), request.clone());
            let button = |id: String, label: &str| {
                Button::new(SharedString::from(id))
                    .small()
                    .label(cx.text(label))
            };
            row()
                .justify_between()
                .gap(px(10.))
                .child(who(
                    &request.user_id,
                    &request.user_name,
                    None,
                    Some(&words.join(" \u{b7} ")),
                    cx,
                ))
                .child(
                    row()
                        .gap(px(8.))
                        .child(
                            button(format!("reject-{}", request.id), "groups.app.reject")
                                .outline()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.decide(&no, false, window, cx)
                                }))
                                .named(format!("reject {}", request.user_name)),
                        )
                        .child(
                            button(format!("approve-{}", request.id), "groups.app.approve")
                                .primary()
                                .disabled(fixed)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.decide(&yes, true, window, cx)
                                }))
                                .named(format!("approve {}", request.user_name)),
                        ),
                )
        });
        let rows: Vec<_> = rows.collect();
        Some(
            block(cx.text("groups.app.joinRequests"), None, vec![], cx)
                .children(rows)
                .into_any_element(),
        )
    }
}

fn direct(
    id: String,
    board: WeakEntity<Board<Detail>>,
    window: &mut Window,
    cx: &mut Context<Members>,
) -> Entity<Records<Member>> {
    let may = |board: &WeakEntity<Board<Detail>>, owner: bool, cx: &App| {
        group_of(board, cx).is_some_and(|group| {
            let rights = Rights::of(&group, cx);
            let automatic = group.automatic == Some(true);
            if owner {
                rights.owns && !automatic
            } else {
                rights.manages && !rights.fixed
            }
        })
    };
    let promote = |to: &'static str, id: &str, board: &WeakEntity<Board<Detail>>| {
        let (id, board) = (id.to_owned(), board.clone());
        move |members: Vec<Member>, window: &mut Window, cx: &mut App| {
            let id = id.clone();
            let _ = board.update(cx, |board, cx| {
                board.act("groups.saved", window, cx, move |api| {
                    for member in members {
                        api.call::<GroupMemberRoleSet>(&GroupMemberRoleSetInput {
                            id: id.clone(),
                            user_id: member.id,
                            role: to.to_owned(),
                        })?;
                    }
                    Ok(())
                });
            });
        }
    };
    let [to_member, to_manager, to_owner] = ROLES.map(|to| promote(to, &id, &board));
    let becomes = |to: &'static str| {
        let board = board.clone();
        move |member: &Member, cx: &App| {
            let role = member.role.as_deref().unwrap_or("member");
            member.kind == "user" && role != to && may(&board, true, cx)
        }
    };
    let (is_member, is_manager, is_owner) =
        (becomes("member"), becomes("manager"), becomes("owner"));
    let (leaving, group, of) = (board.clone(), id.clone(), board.clone());
    cx.new(|cx| {
        Records::<Member>::new(
            |member| member.id.clone(),
            move |api, _| {
                Ok(api
                    .call::<GroupMembers>(&GroupMembersInput { id: id.clone() })?
                    .into())
            },
            window,
            cx,
        )
        .column("groups.name", |member, _| member.name.clone().into())
        .drawn(|member, cx| {
            if member.kind == "user" {
                return who(&member.id, &member.name, None, None, cx);
            }
            let face = ows_ui::parts::avatar(member.name.clone(), None::<String>, 28.).square();
            row()
                .min_w_0()
                .gap(px(10.))
                .child(face)
                .child(div().truncate().child(member.name.clone()))
                .into_any_element()
        })
        .column("groups.email", |member, _| {
            member.email.clone().unwrap_or_default().into()
        })
        .wide(230.)
        .column("groups.kind", |member, cx| {
            cx.text(&format!("groups.kind.{}", member.kind))
        })
        .wide(110.)
        .column("groups.role", |member, cx| {
            match (&member.role, member.kind.as_str()) {
                (Some(role), _) => cx.text(&format!("groups.role.{role}")),
                (None, "user") => cx.text("groups.role.member"),
                _ => SharedString::default(),
            }
        })
        .wide(110.)
        .searched("groups.searchMembers", window, cx)
        .act("to-member", "person", "groups.makeMember", to_member)
        .may(is_member)
        .many()
        .act("to-manager", "person", "groups.makeManager", to_manager)
        .may(is_manager)
        .many()
        .act("to-owner", "person", "groups.makeOwner", to_owner)
        .may(is_owner)
        .act(
            "remove",
            "person_remove",
            "groups.remove",
            move |members, window, cx| {
                for member in members {
                    remove(member, group.clone(), leaving.clone(), window, cx);
                }
            },
        )
        .may(move |_, cx| may(&of, false, cx))
        .opens(|member, window, cx| {
            if member.kind == "group" {
                open(place(&member.id), window, cx);
            }
        })
        .says("group", "groups.noMembers", None)
    })
}
fn reached(id: String, window: &mut Window, cx: &mut Context<Members>) -> Entity<Records<Reached>> {
    cx.new(|cx| {
        Records::<Reached>::new(
            |member| member.user_id.clone(),
            move |api, _| {
                let input = GroupMembersExpandedInput { id: id.clone() };
                Ok(api.call::<GroupMembersExpanded>(&input)?.members.into())
            },
            window,
            cx,
        )
        .column("groups.name", |member, _| member.name.clone().into())
        .drawn(|member, cx| {
            who(
                &member.user_id,
                &member.name,
                None,
                member.email.as_ref(),
                cx,
            )
        })
        .column("groups.app.membershipSource", |member, cx| {
            let direct = member
                .direct
                .then(|| cx.text("groups.app.direct").to_string());
            let through = member
                .via_groups
                .iter()
                .map(|group| with("groups.app.viaGroup", "name", &group.name, cx).to_string());
            let words: Vec<_> = direct.into_iter().chain(through).collect();
            words.join(", ").into()
        })
        .wide(320.)
        .found_by(|member, _| member.email.clone().unwrap_or_default().into())
        .searched("groups.searchMembers", window, cx)
        .says("group", "groups.noMembers", None)
    })
}

impl Render for Members {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let group = group_of(&self.board, cx);
        let rights = group
            .map(|group| Rights::of(&group, cx))
            .unwrap_or_default();
        let views = vec![
            (false, cx.text("groups.app.directMembers")),
            (true, cx.text("groups.app.expandedMembers")),
        ];
        let view = cx.weak_entity();
        let choose = choice_button("membership", &self.all, views, move |all, _, cx| {
            let _ = view.update(cx, |this, cx| {
                this.all = all;
                cx.notify();
            });
        });
        let add = (rights.manages && !rights.fixed).then(|| {
            press_first("add-members", "groups.addMembers", cx)
                .on_click(cx.listener(|this, _, window, cx| this.ask_add(window, cx)))
        });
        let list = if self.all {
            self.reached.clone().into_any_element()
        } else {
            self.direct.clone().into_any_element()
        };
        let requests = rights
            .manages
            .then(|| self.draw_requests(rights.fixed, cx))
            .flatten();
        column()
            .size_full()
            .gap(px(12.))
            .child(
                row()
                    .flex_none()
                    .px(px(16.))
                    .justify_between()
                    .child(choose)
                    .children(add),
            )
            .children(requests.map(|requests| div().flex_none().px(px(16.)).child(requests)))
            .child(div().flex_1().min_h_0().child(list))
    }
}
