//! The spaces of Chat whose members follow the group: linking one, how closely it follows, and unlinking. What a change
//! does to the people in a space is shown before it is made.

use crate::shared::*;
use gpui::Subscription;
use ows_api::chat::{
    SpacegroupApply, SpacegroupApplyInput, SpacegroupList, SpacegroupListInput, SpacegroupPreview,
    SpacegroupPreviewInput as Plan, SpacegroupPreviewOutput as Preview,
    spacegroup_list::Spacegroup as Space,
};

pub struct Spaces {
    group: String,
    board: WeakEntity<Board<Detail>>,
    /// The spaces the person manages: the linked ones, and those that can be. None where Chat is not here.
    spaces: Loaded<Vec<Space>>,
    /// What was chosen when the group was made: to link a new space, or one that is there.
    begins: Option<String>,
    _heard: Subscription,
}

impl Spaces {
    pub fn new(group: String, board: WeakEntity<Board<Detail>>, cx: &mut Context<Self>) -> Self {
        let mut spaces = Self {
            group,
            board,
            spaces: Loaded::Waiting,
            begins: None,
            _heard: cx.follow(&["chat.conversation"], Self::again),
        };
        spaces.again(cx);
        spaces
    }
    fn again(&mut self, cx: &mut Context<Self>) {
        let input = SpacegroupListInput {
            group_id: Some(self.group.clone()),
        };
        cx.call::<SpacegroupList>(input, |this, answer, _| this.spaces.take(answer));
    }
    /// Asks for the space right away, once the spaces are known.
    pub fn begin_with(&mut self, space: String) {
        self.begins = Some(space);
    }

    /// Asks which space, and how closely it follows the group.
    fn ask(&self, space: Option<&Space>, new: bool, window: &mut Window, cx: &mut Context<Self>) {
        let name = group_of(&self.board, cx)
            .map(|group| group.name)
            .unwrap_or_default();
        let free = self.spaces.ready().into_iter().flatten();
        let free = free.filter(|space| space.link.is_none());
        let free: Vec<_> = free
            .map(|space| Choice::from((space.id.clone(), space.name.clone())))
            .collect();
        let mut places = vec![Choice::from(("new", cx.text("groups.spaces.new")))];
        let begins = if new || free.is_empty() {
            "new".to_owned()
        } else {
            free[0].value.clone()
        };
        places.extend(free);
        let modes = vec![
            Choice::from(("incremental", cx.text("groups.spaces.incremental")))
                .with(cx.text("groups.spaces.incrementalHint")),
            Choice::from(("strict", cx.text("groups.spaces.strict")))
                .with(cx.text("groups.spaces.strictHint")),
        ];
        // A space that other groups use as well cannot follow this one alone.
        let shared = space.is_some_and(|space| !space.exclusive);
        let link = space.and_then(|space| space.link.clone());
        let form = Form::new(window, cx, |form| {
            if space.is_none() {
                form.one("space", "groups.spaces.destination", &begins, places)
                    .line("name", "groups.spaces.name", &name)
                    .when("space", &["new"]);
            }
            if shared {
                form.note("groups.spaces.sharedHint");
            } else {
                let mode = link
                    .as_ref()
                    .map_or("incremental", |link| link.mode.as_str());
                form.open("mode", "groups.spaces.mode", mode, modes);
            }
            let (add, remove) = link
                .as_ref()
                .map_or((true, true), |link| (link.add, link.remove));
            form.yes("add", "groups.spaces.add", add);
            if !shared {
                form.when("mode", &["incremental"]);
            }
            form.yes("remove", "groups.spaces.remove", remove);
            if !shared {
                form.when("mode", &["incremental"]);
            }
        });
        let title = match space {
            Some(space) => with("groups.spaces.reviewTitle", "name", &space.name, cx),
            None => cx.text("groups.spaces.link"),
        };
        let ask = Ask::new(title, cx.text("groups.spaces.preview")).width(560.);
        let (group, linked) = (self.group.clone(), space.map(|space| space.id.clone()));
        let named = space.map(|space| space.name.clone());
        let work = move |api: &Api, given: &Given| {
            let strict = given.text("mode") == "strict";
            let chosen = given.some("space").filter(|space| space != "new");
            let conversation = linked.clone().or(chosen);
            let plan = Plan {
                mode: if strict { "strict" } else { "incremental" }.to_owned(),
                add: strict || given.yes("add"),
                remove: strict || given.yes("remove"),
                group_id: group.clone(),
                name: conversation.is_none().then(|| given.text("name")),
                conversation,
            };
            let preview = api.call::<SpacegroupPreview>(&plan)?;
            Ok((plan, preview))
        };
        let view = cx.weak_entity();
        let then = move |(plan, preview): (Plan, Preview), window: &mut Window, cx: &mut App| {
            let name = plan.name.clone().or(named.clone()).unwrap_or_default();
            review(plan, preview, name, view.clone(), window, cx);
        };
        ows_ui::form::ask(ask, form, work, then, window, cx);
    }

    fn unlink(&self, space: &Space, window: &mut Window, cx: &mut Context<Self>) {
        let plan = Plan {
            mode: "unlink".into(),
            add: true,
            remove: true,
            group_id: self.group.clone(),
            conversation: Some(space.id.clone()),
            name: None,
        };
        let name = space.name.clone();
        let work = move |api: Api| {
            let preview = api.call::<SpacegroupPreview>(&plan)?;
            Ok((plan, preview))
        };
        let view = cx.weak_entity();
        cx.work_in(
            window,
            work,
            move |_, answer: Answer<_>, window, cx| match answer {
                Ok((plan, preview)) => review(plan, preview, name, view, window, cx),
                Err(error) => toast_problem(&error, window, cx),
            },
        );
    }
}

/// Shows what a change does to the people in the space, and makes it once the person agrees.
fn review(
    plan: Plan,
    preview: Preview,
    name: String,
    view: WeakEntity<Spaces>,
    window: &mut Window,
    cx: &mut App,
) {
    let unlinks = plan.mode == "unlink";
    let removes = !preview.removing.is_empty();
    let count = |label: &str, count: i64, cx: &App| format!("{}: {count}", cx.text(label));
    let adding = if preview.invite {
        "groups.spaces.inviting"
    } else {
        "groups.spaces.adding"
    };
    let mut counts = vec![];
    if !unlinks {
        counts.push(count("groups.spaces.matched", preview.existing, cx));
        counts.push(count(adding, preview.adding, cx));
    }
    counts.push(count("groups.spaces.keeping", preview.keeping, cx));
    counts.push(count(
        "groups.spaces.removing",
        preview.removing.len() as i64,
        cx,
    ));
    let gone = preview.removing.iter().map(|one| one.name.clone());
    let gone = gone.collect::<Vec<_>>().join(", ");
    let form = Form::new(window, cx, |form| {
        form.note_of(counts.join("\n"));
        form.note(if unlinks {
            "groups.spaces.unlinkHint"
        } else {
            "groups.spaces.history"
        });
        if removes {
            form.heading("groups.spaces.reviewRemoval")
                .note_of(gone)
                .yes("confirmed", "groups.spaces.confirmRemoval", false);
        }
    });
    let (title, action) = if unlinks {
        ("groups.spaces.unlinkTitle", "groups.spaces.unlink")
    } else {
        ("groups.spaces.reviewTitle", "groups.spaces.confirm")
    };
    let mut ask = Ask::new(with(title, "name", name, cx), cx.text(action)).width(520.);
    ask.danger = removes || unlinks;
    let token = preview.token;
    let work = move |api: &Api, given: &Given| {
        api.call::<SpacegroupApply>(&SpacegroupApplyInput {
            mode: plan.mode.clone(),
            add: plan.add,
            remove: plan.remove,
            group_id: plan.group_id.clone(),
            conversation: plan.conversation.clone(),
            name: plan.name.clone(),
            token: token.clone(),
            confirm_removal: Some(given.yes("confirmed")),
        })
    };
    let said = if unlinks {
        "groups.spaces.unlinked"
    } else {
        "groups.spaces.saved"
    };
    let then = move |_, window: &mut Window, cx: &mut App| {
        toast(cx.text(said), window, cx);
        let _ = view.update(cx, |spaces, cx| spaces.again(cx));
    };
    ows_ui::form::ask(ask, form, work, then, window, cx);
}

impl Render for Spaces {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.spaces.ready().is_some()
            && let Some(begins) = self.begins.take()
        {
            cx.defer_in(window, move |this, window, cx| {
                this.ask(None, begins == "new", window, cx);
            });
        }
        let spaces = match &self.spaces {
            Loaded::Ready(spaces) => spaces,
            Loaded::Waiting => return waiting_rows(1).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.spaces = Loaded::Waiting;
                    this.again(cx);
                    cx.notify();
                });
                return failed(error, retry, cx).into_any_element();
            }
        };
        let rows = spaces
            .iter()
            .filter(|space| space.link.is_some())
            .map(|space| {
                let strict = space
                    .link
                    .as_ref()
                    .is_some_and(|link| link.mode == "strict");
                let how = cx.text(if strict {
                    "groups.spaces.strict"
                } else {
                    "groups.spaces.incremental"
                });
                let (one, other, place) = (
                    space.clone(),
                    space.clone(),
                    Route::of(["chat", "c", &space.id]),
                );
                let button = |name: &str, label: &str| {
                    Button::new(SharedString::from(format!("{name}-{}", space.id)))
                        .small()
                        .label(cx.text(label))
                };
                let back = vec![
                    button("open", "groups.spaces.open")
                        .ghost()
                        .on_click(move |_, window, cx| open(place.clone(), window, cx))
                        .named(format!("open {}", space.name))
                        .into_any_element(),
                    button("configure", "groups.spaces.configure")
                        .outline()
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.ask(Some(&one), false, window, cx)
                        }))
                        .named(format!("configure {}", space.name))
                        .into_any_element(),
                    button("unlink", "groups.spaces.unlink")
                        .outline()
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.unlink(&other, window, cx)),
                        )
                        .named(format!("unlink {}", space.name))
                        .into_any_element(),
                ];
                line(None, space.name.clone(), [how], back, cx).into_any_element()
            });
        let rows: Parts = rows.collect();
        let link = press("link-space", "groups.spaces.link", cx)
            .on_click(cx.listener(|this, _, window, cx| this.ask(None, false, window, cx)))
            .into_any_element();
        let lead = Some(cx.text("groups.spaces.description"));
        block(cx.text("groups.spaces.title"), lead, vec![link], cx)
            .child(lines(rows, cx))
            .into_any_element()
    }
}
