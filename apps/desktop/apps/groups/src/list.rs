//! The groups of a view, and the conversations the person starred in them.

use crate::shared::*;
use ows_api::organization::{
    GroupBrowse, GroupBrowseInput, GroupJoin, GroupJoinInput, GroupLeave, GroupLeaveInput,
    GroupTopicList, GroupTopicListInput,
};

pub struct List {
    view: String,
    list: Entity<Records<Group>>,
}

fn groups(api: &Api, view: &str) -> Answer<Vec<Group>> {
    let filter = if view == "my_groups" { view } else { "all" };
    let input = GroupBrowseInput {
        query: None,
        filter: Some(filter.to_owned()),
    };
    let mut groups = api.call::<GroupBrowse>(&input)?;
    match view {
        "recent" => groups.retain(|group| preference(group).last_visit.is_some()),
        "favorite" => groups.retain(|group| preference(group).favorite == Some(true)),
        _ => {}
    }
    groups.sort_by_cached_key(|group| group.name.to_lowercase());
    Ok(groups)
}
fn date(group: &Group, recent: bool) -> Option<f64> {
    if recent {
        preference(group).last_visit
    } else {
        group.joined_at
    }
}
/// How the group's mail reaches the person, or why there is nothing to subscribe to.
fn mail(group: &Group, cx: &App) -> SharedString {
    if is_mailed(group) {
        return cx.text(&format!("groups.subscription.{}", subscription(group)));
    }
    if group.is_member {
        return cx.text("groups.webOnly");
    }
    if group.has_pending_join_request == Some(true) {
        return cx.text("groups.app.pendingRequest");
    }
    let policy = group.settings.join_policy.as_deref();
    let policy = policy.unwrap_or("invited_only");
    cx.text(&format!("groups.joinPolicy.{policy}"))
}

pub fn may_join(group: &Group, cx: &App) -> bool {
    let policy = group.settings.join_policy.as_deref();
    !group.is_member
        && group.has_pending_join_request != Some(true)
        && matches!(policy, Some("open" | "ask"))
        && !Rights::of(group, cx).fixed
}
pub fn may_leave(group: &Group, cx: &App) -> bool {
    group.my_role.is_some() && !Rights::of(group, cx).fixed
}
/// Joins a group, or asks to.
pub fn join<S: Sheet>(
    board: &mut Board<S>,
    group: Group,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let id = group.id;
    let work = move |api: &Api| api.call::<GroupJoin>(&GroupJoinInput { id, message: None });
    board.act_then(window, cx, work, move |_, answer, window, cx| {
        let said = if answer.joined {
            "groups.app.joinedNotice"
        } else {
            "groups.app.requestedNotice"
        };
        toast(with(said, "name", &group.name, cx), window, cx);
    });
}
pub fn leave<S: Sheet>(
    board: &mut Board<S>,
    group: Group,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let words = (
        cx.text("groups.app.leave"),
        with("groups.confirmLeave", "name", &group.name, cx),
        cx.text("groups.app.leave"),
    );
    board.sure(words, true, "groups.left", window, cx, move |api| {
        api.call::<GroupLeave>(&GroupLeaveInput {
            id: group.id.clone(),
        })
    });
}
pub fn favor<S: Sheet>(
    board: &mut Board<S>,
    group: Group,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    let favorite = preference(&group).favorite != Some(true);
    board.act("", window, cx, move |api| {
        prefer(api, &group.id, |input| input.favorite = Some(favorite))
    });
}

impl List {
    pub fn new(view: String, window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let recent = view == "recent";
        let of = view.clone();
        let joins = on_one(cx, join);
        let leaves = on_one(cx, leave);
        let favors = on_one(cx, favor);
        let star = std::rc::Rc::new(on_one(cx, favor));
        let settings = on_one(cx, |_: &mut Board<Self>, group: Group, window, cx| {
            open(inside(&group.id, "settings"), window, cx);
        });
        let members = on_one(cx, |_: &mut Board<Self>, group: Group, window, cx| {
            open(inside(&group.id, "members").with("add", "1"), window, cx);
        });
        let subscribe = |to: &'static str, cx: &Context<Board<Self>>| {
            on(
                cx,
                move |board: &mut Board<Self>, groups: Vec<Group>, window, cx| {
                    let count = groups.len();
                    let work = move |api: &Api| {
                        for group in &groups {
                            prefer(api, &group.id, |input| {
                                input.subscription = Some(to.to_owned())
                            })?;
                        }
                        Ok(())
                    };
                    board.act_then(window, cx, work, move |board, (), window, cx| {
                        board.sheet.list.update(cx, |list, cx| list.choose_none(cx));
                        toast(counted("groups.subscribed", count, cx), window, cx);
                    });
                },
            )
        };
        let [each, digest, abridged, none] = SUBSCRIPTIONS.map(|to| subscribe(to, cx));
        let mailed = |group: &Group, _: &App| is_mailed(group);
        let list = cx.new(|cx| {
            let mut list = Records::<Group>::new(
                |group| group.id.clone(),
                move |api, _| Ok(groups(api, &of)?.into()),
                window,
                cx,
            )
            .column("groups.name", |group, _| group.name.clone().into())
            .drawn(move |group, cx| {
                let under = group.email.clone().or(group.description.clone());
                let count = [("count", (group.member_count as i64).into())];
                let under = under.map_or_else(
                    || cx.text_with("groups.app.memberCount", &count),
                    SharedString::from,
                );
                let favorite = preference(group).favorite == Some(true);
                let (star, starred) = (star.clone(), group.clone());
                let icon = if favorite { "star-fill" } else { "star" };
                let id = SharedString::from(format!("star-{}", group.id));
                row()
                    .min_w_0()
                    .gap(px(10.))
                    .child(
                        icon_button(id, icon, cx.text("groups.favorite"))
                            .small()
                            .on_click(move |_, window, cx| {
                                cx.stop_propagation();
                                star(vec![starred.clone()], window, cx);
                            })
                            .named(format!("star {}", group.name)),
                    )
                    .child(portrait(group, 28.))
                    .child(two(group.name.clone(), under, cx))
                    .children(
                        group
                            .membership_locked
                            .then(|| symbol("lock").size(px(14.))),
                    )
                    .into_any_element()
            })
            .column(
                if recent {
                    "groups.visited"
                } else {
                    "groups.joinDate"
                },
                move |group, cx| {
                    date(group, recent)
                        .map(|ms| day(ms, cx))
                        .unwrap_or_default()
                },
            )
            .by(move |group| date(group, recent).unwrap_or(0.))
            .wide(130.)
            .column("groups.members", |group, _| {
                group.member_count.to_string().into()
            })
            .by(|group| group.member_count)
            .wide(90.)
            .column("groups.subscription", mail)
            .wide(190.)
            .found_by(|group, _| {
                let words = [&group.email, &group.description];
                let words: Vec<_> = words.into_iter().flatten().cloned().collect();
                words.join(" ").into()
            })
            .searched("groups.app.searchPlaceholder", window, cx)
            .act("join", "group_add", "groups.app.join", joins)
            .may(may_join)
            .act("each", "mail", "groups.mail.each", each)
            .may(mailed)
            .many()
            .act("digest", "mail", "groups.mail.digest", digest)
            .may(mailed)
            .many()
            .act("abridged", "mail", "groups.mail.abridged", abridged)
            .may(mailed)
            .many()
            .act("no-mail", "mail", "groups.mail.none", none)
            .may(mailed)
            .many()
            .act("favorite", "star", "groups.favorite", favors)
            .act("add-members", "person_add", "groups.addMembers", members)
            .may(|group, cx| {
                let rights = Rights::of(group, cx);
                rights.manages && !rights.fixed
            })
            .act("settings", "settings", "groups.app.tabSettings", settings)
            .may(|group, cx| Rights::of(group, cx).manages)
            .act("leave", "logout", "groups.app.leave", leaves)
            .may(may_leave)
            .opens(|group, window, cx| open(place(&group.id), window, cx))
            .follows(&["organization."], cx);
            if recent {
                list = list.ordered(1, true);
            }
            let (icon, words) = match view.as_str() {
                "recent" => ("schedule", "groups.emptyView.recent"),
                "all" => ("group", "groups.emptyView.all"),
                "favorite" => ("star", "groups.emptyView.favorite"),
                _ => ("group", "groups.emptyView.my_groups"),
            };
            list = list.says(icon, words, None);
            if view != "my_groups" {
                return list;
            }
            let all = vec![
                (String::new(), cx.text("groups.app.filter.my_groups")),
                ("managed".to_owned(), cx.text("groups.app.filter.managed")),
            ];
            list.filtered("managed", all).fits(|group, query, _| {
                query.get("managed").is_none()
                    || matches!(group.my_role.as_deref(), Some("owner" | "manager"))
            })
        });
        Self { view, list }
    }
}

impl Sheet for List {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text(&format!("groups.app.filter.{}", self.view))
    }
    fn actions(board: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        if board.sheet.view == "all" {
            return vec![];
        }
        vec![also("browse", "groups.browse", cx, |_, window, cx| {
            open(Route::of(["groups"]).with("view", "all"), window, cx);
        })]
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        filling(vec![], board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}

/// A starred conversation, and the group it is in.
#[derive(Clone)]
struct Star {
    group: String,
    topic: Topic,
}
pub struct Stars {
    list: Entity<Records<Star>>,
}
fn stars(api: &Api) -> Answer<Vec<Star>> {
    let mut stars = vec![];
    for group in groups(api, "all")? {
        let starred = preference(&group).starred.unwrap_or_default();
        if starred.is_empty() {
            continue;
        }
        let input = GroupTopicListInput {
            group_id: group.id.clone(),
            ..Default::default()
        };
        // A group whose conversations the person may no longer read does not hide the others.
        let Ok(topics) = api.call::<GroupTopicList>(&input) else {
            continue;
        };
        let topics = topics
            .into_iter()
            .filter(|topic| starred.contains(&topic.id));
        stars.extend(topics.map(|topic| Star {
            group: group.name.clone(),
            topic,
        }));
    }
    Ok(stars)
}
impl Stars {
    pub fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let unstar = on_one(cx, |board: &mut Board<Self>, star: Star, window, cx| {
            board.act("", window, cx, move |api| {
                prefer(api, &star.topic.group_id, |input| {
                    input.topic_id = Some(star.topic.id.clone());
                    input.starred = Some(false);
                })
            });
        });
        let list = cx.new(|cx| {
            Records::<Star>::new(
                |star| star.topic.id.clone(),
                |api, _| Ok(stars(api)?.into()),
                window,
                cx,
            )
            .column("groups.app.subject", |star, _| {
                star.topic.subject.clone().into()
            })
            .drawn(|star, cx| two(star.topic.subject.clone(), star.group.clone(), cx))
            .column("groups.author", |star, _| {
                star.topic.author_name.clone().into()
            })
            .drawn(|star, cx| {
                let topic = &star.topic;
                who(&topic.author_id, &topic.author_name, None, None, cx)
            })
            .wide(180.)
            .column("groups.posts", |star, _| {
                star.topic.post_count.to_string().into()
            })
            .by(|star| star.topic.post_count)
            .wide(80.)
            .column("groups.last", |star, cx| when(star.topic.last_post_at, cx))
            .by(|star| star.topic.last_post_at)
            .wide(170.)
            .found_by(|star, _| star.group.clone().into())
            .searched("groups.searchTopics", window, cx)
            .act("unstar", "star", "groups.unstarTopic", unstar)
            .opens(|star, window, cx| {
                let topic = &star.topic;
                let place = Route::of(["groups", &topic.group_id, "conversations", &topic.id]);
                open(place, window, cx);
            })
            .ordered(3, true)
            .says("star", "groups.emptyView.stars", None)
            .follows(&["organization."], cx)
        });
        Self { list }
    }
}
impl Sheet for Stars {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("groups.app.filter.stars")
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        filling(vec![], board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
