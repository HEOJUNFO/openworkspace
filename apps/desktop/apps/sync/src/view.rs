//! The synced folder as the settings, its own page and the first run show it.

use crate::{
    begin::{Begin, short},
    choose::{Choose, whole},
    folder::{Folder, Stands},
    trouble::{asked, stands, unfit, what, why},
};
use gpui::{
    AnyElement, App, Context, Div, Entity, EventEmitter, FontWeight, PathPromptOptions, Render,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
    progress::Progress,
    scroll::ScrollableElement,
};
use ows_sync::{
    remote::Id,
    report::{Answer, Moving, Question, State, Trouble, Weight},
    run::{Shown, Sync},
};
use ows_ui::{
    Named, Page, Paints, Route, When, Words, open,
    parts::{
        Ask, card, column, confirm, icon_button, menu_item, quiet, row, symbol, toast, waiting_rows,
    },
    when::size,
    work::aside,
};
use std::path::PathBuf;

/// How many entries of a list are shown until the person wants all.
const FEW: usize = 6;

/// Syncing has begun: the first run goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Begun;
impl EventEmitter<Begun> for SyncFolder {}

pub struct SyncFolder {
    pub(crate) folder: Entity<Folder>,
    pub(crate) begin: Option<Begin>,
    /// The lists the person wants to see all of.
    whole: Vec<&'static str>,
    _changed: Subscription,
}

impl Page for SyncFolder {
    fn go(&mut self, _: &Route, _: &mut Window, _: &mut Context<Self>) {}
    fn waiting(&self, cx: &App) -> usize {
        match &self.folder.read(cx).stands {
            Stands::On(_, shown) => usize::from(matches!(shown.status.state, State::Asking(_))),
            _ => 0,
        }
    }
}

/// Asks the system for a folder.
pub(crate) fn pick(
    folder: &Entity<Folder>,
    window: &mut Window,
    cx: &mut Context<SyncFolder>,
    then: impl FnOnce(&mut SyncFolder, PathBuf, &mut Window, &mut Context<SyncFolder>) + 'static,
) {
    let picked = folder.read(cx).means.picked.clone();
    let asked = picked.is_none().then(|| {
        cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        })
    });
    cx.spawn_in(window, async move |this, cx| {
        let answer = match asked {
            Some(asked) => asked.await.ok().and_then(Result::ok).flatten(),
            None => picked.map(|picked| vec![picked]),
        };
        if let Some(place) = answer.and_then(|mut paths| paths.pop()) {
            let _ = this.update_in(cx, |this, window, cx| {
                then(this, place, window, cx);
                cx.notify();
            });
        }
    })
    .detach();
}

/// Something to know, on a ground of its own.
pub(crate) fn plain(icon: &str, text: SharedString, cx: &App) -> Div {
    let paint = cx.paint();
    row()
        .relative()
        .items_start()
        .gap(px(10.))
        .p(px(12.))
        .rounded(px(8.))
        .bg(paint.warning_container)
        .text_color(paint.on_warning_container)
        .child(symbol(icon).size(px(20.)).flex_none())
        .child(div().flex_1().min_w_0().child(text))
}

fn section(title: SharedString, content: impl IntoElement) -> Div {
    column()
        .gap(px(8.))
        .child(div().font_weight(FontWeight::MEDIUM).child(title))
        .child(content)
}

impl SyncFolder {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let folder = Folder::of(cx);
        let _changed = cx.observe(&folder, |this, _, cx| this.changed(cx));
        let mut this = Self {
            folder,
            begin: None,
            whole: vec![],
            _changed,
        };
        this.changed(cx);
        this
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let off = matches!(self.folder.read(cx).stands, Stands::Off);
        if off && self.begin.is_none() {
            self.begin = Some(Begin::new(&self.folder, cx));
        }
        cx.notify();
    }

    fn sync<'a>(&self, cx: &'a App) -> Option<(&'a Sync, &'a Shown)> {
        match &self.folder.read(cx).stands {
            Stands::On(sync, shown) => Some((sync, shown)),
            _ => None,
        }
    }

    /// The person says where the folder is now.
    fn moved(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        pick(&self.folder, window, cx, |this, place, window, cx| {
            let Some((sync, _)) = this.sync(cx) else {
                return;
            };
            let mut same = vec![sync.moved_to(&place)];
            if Folder::at(&place) != place {
                // They may have named the folder it is in.
                same.push(sync.moved_to(&Folder::at(&place)));
            }
            let same = aside(move || same.into_iter().any(|same| same.recv() == Ok(true)));
            cx.spawn_in(window, async move |_, cx| {
                if same.await == Ok(false) {
                    let _ = cx.update(|window, cx| {
                        toast(cx.text("sync.moved.other"), window, cx);
                    });
                }
            })
            .detach();
        });
    }

    fn choose(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((_, shown)) = self.sync(cx) else {
            return;
        };
        let before: Vec<Id> = shown.places.iter().map(|place| place.id.clone()).collect();
        let means = self.folder.read(cx).means.clone();
        let room = means.files.room(&shown.folder);
        let choose = cx.new(|cx| Choose::new(means.remote, &before, cx));
        let (drawn, this) = (choose.clone(), cx.entity());
        let body = move |_: &mut Window, cx: &mut App| {
            let leaves = before.iter().any(|id| !drawn.read(cx).chosen.contains(id));
            let whole = whole(drawn.read(cx), room, cx);
            column()
                .gap(px(10.))
                .child(drawn.clone())
                .children(whole.map(|(text, _)| quiet(text, cx)))
                .when(leaves, |body| {
                    body.child(plain("info", cx.text("sync.choose.leave"), cx).named("leaves"))
                })
                .into_any_element()
        };
        Ask::new(cx.text("sync.choose.title"), cx.text("sync.choose.save"))
            .width(560.)
            .open(
                body,
                move |_, cx| {
                    let chosen = choose.read(cx).chosen.clone();
                    if chosen.is_empty() {
                        return false;
                    }
                    if let Some((sync, shown)) = this.read(cx).sync(cx) {
                        let before = || shown.places.iter().map(|place| &place.id);
                        for id in before().filter(|id| !chosen.contains(*id)) {
                            sync.leave(id);
                        }
                        for id in chosen.iter().filter(|id| !before().any(|kept| kept == *id)) {
                            sync.keep(id);
                        }
                    }
                    true
                },
                window,
                cx,
            );
    }

    fn stop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let unsent = self.sync(cx).map_or(0, |(_, shown)| shown.unsent);
        let mut lead = cx.text("sync.stop.lead").to_string();
        if unsent > 0 {
            let more = cx.text_with("sync.stop.unsent", &[("count", unsent.into())]);
            lead = format!("{lead} {more}");
        }
        let folder = self.folder.clone();
        confirm(
            cx.text("sync.stop.title"),
            lead,
            cx.text("sync.stop.action"),
            unsent > 0,
            move |_, cx| folder.update(cx, |folder, cx| folder.stop(cx)),
            window,
            cx,
        );
    }

    fn head(&self, shown: &Shown, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let (icon, title, lead) = stands(&shown.status, cx);
        let paused = shown.status.state == State::Paused;
        let stuck = matches!(shown.status.state, State::Stuck(_) | State::Broken);
        let good = icon == "cloud_done" || icon == "sync";
        let files = cx.text_with("sync.state.files", &[("count", shown.status.files.into())]);
        let where_it_is = format!("{files} · {}", short(&shown.folder));
        let (folder, this) = (shown.folder.clone(), cx.entity());
        card(cx)
            .p(px(16.))
            .gap(px(14.))
            .child(
                row()
                    .gap(px(14.))
                    .child(
                        row()
                            .justify_center()
                            .flex_none()
                            .size(px(44.))
                            .rounded_full()
                            .map(|round| {
                                if good {
                                    round
                                        .bg(paint.primary_container)
                                        .text_color(paint.on_primary_container)
                                } else {
                                    round
                                        .bg(paint.warning_container)
                                        .text_color(paint.on_warning_container)
                                }
                            })
                            .child(symbol(icon).size(px(24.))),
                    )
                    .child(
                        column()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(px(16.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(title),
                            )
                            .children(lead.map(|lead| div().child(lead)))
                            .child(quiet(where_it_is, cx).truncate())
                            .named(format!("state {}", name(&shown.status.state))),
                    ),
            )
            .child(
                row()
                    .gap(px(8.))
                    .child(
                        Button::new("open-folder")
                            .outline()
                            .icon(symbol("folder"))
                            .label(cx.text("sync.openFolder"))
                            .named("open-folder")
                            .on_click(move |_, _, cx| cx.open_with_system(&folder)),
                    )
                    .child(if stuck {
                        Button::new("again")
                            .primary()
                            .label(cx.text("sync.tryAgain"))
                            .named("again")
                            .on_click(cx.listener(|this, _, _, cx| this.try_again(cx)))
                    } else {
                        Button::new("pause")
                            .outline()
                            .icon(symbol(if paused { "play_arrow" } else { "pause" }))
                            .label(cx.text(if paused { "sync.resume" } else { "sync.pause" }))
                            .named("pause")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some((sync, _)) = this.sync(cx) {
                                    sync.pause(!paused);
                                }
                            }))
                    })
                    .child(
                        div()
                            .relative()
                            .child(
                                icon_button("menu", "more_vert", cx.text("sync.menu"))
                                    .dropdown_menu(move |menu, _, cx| {
                                        let (again, moved, stop) =
                                            (this.clone(), this.clone(), this.clone());
                                        menu.item(
                                            menu_item(
                                                "look-again",
                                                "refresh",
                                                cx.text("sync.lookAgain"),
                                            )
                                            .on_click(move |_, _, cx| again.read(cx).try_again(cx)),
                                        )
                                        .item(
                                            menu_item(
                                                "moved",
                                                "drive_file_move",
                                                cx.text("sync.moved"),
                                            )
                                            .on_click(
                                                move |_, window, cx| {
                                                    moved.update(cx, |this, cx| {
                                                        this.moved(window, cx)
                                                    })
                                                },
                                            ),
                                        )
                                        .item(
                                            menu_item("stop", "close", cx.text("sync.stop"))
                                                .on_click(move |_, window, cx| {
                                                    stop.update(cx, |this, cx| {
                                                        this.stop(window, cx)
                                                    })
                                                }),
                                        )
                                    }),
                            )
                            .named("menu"),
                    ),
            )
    }

    fn try_again(&self, cx: &App) {
        if let Some((sync, _)) = self.sync(cx) {
            sync.try_again();
        }
    }

    fn question(&self, question: &Question, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let asked = asked(question, cx);
        let gone = *question == Question::FolderGone;
        let answers = asked
            .answers
            .into_iter()
            .enumerate()
            .map(|(at, (answer, label))| {
                let id = if answer == Answer::Go { "go" } else { "back" };
                let button = Button::new(id).label(label);
                // The one that removes nothing stands out.
                let button = if at == 0 && !gone {
                    button.primary()
                } else {
                    button.outline()
                };
                button
                    .named(id)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.folder.read(cx).answer(answer);
                    }))
            });
        let answers: Vec<_> = answers.collect();
        column()
            .relative()
            .gap(px(10.))
            .p(px(16.))
            .rounded(px(8.))
            .bg(paint.warning_container)
            .text_color(paint.on_warning_container)
            .child(
                div()
                    .text_size(px(16.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(asked.title),
            )
            .child(asked.lead)
            .children(asked.some.iter().take(FEW).map(|path| {
                row()
                    .gap(px(8.))
                    .text_size(px(12.))
                    .child(symbol("description").size(px(16.)).flex_none())
                    .child(div().min_w_0().truncate().child(path.clone()))
            }))
            .when(
                asked.more + asked.some.len().saturating_sub(FEW) > 0,
                |card| {
                    let more = asked.more + asked.some.len().saturating_sub(FEW);
                    let more = cx.text_with("sync.question.more", &[("count", more.into())]);
                    card.child(div().text_size(px(12.)).child(more))
                },
            )
            .child(
                row()
                    .gap(px(8.))
                    .when(gone, |row| {
                        row.child(
                            Button::new("where")
                                .primary()
                                .label(cx.text("sync.answer.moved"))
                                .named("where")
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.moved(window, cx)),
                                ),
                        )
                    })
                    .children(answers)
                    .when(gone, |row| {
                        row.child(
                            Button::new("again")
                                .outline()
                                .label(cx.text("sync.tryAgain"))
                                .named("again")
                                .on_click(cx.listener(|this, _, _, cx| this.try_again(cx))),
                        )
                    }),
            )
            .named("question")
    }

    fn moving(&self, moving: &[Moving], cx: &App) -> Div {
        column()
            .gap(px(10.))
            .children(moving.iter().enumerate().map(|(at, one)| {
                let name = [("name", one.name.as_str().into())];
                let label = cx.text_with(
                    if one.up {
                        "sync.moving.up"
                    } else {
                        "sync.moving.down"
                    },
                    &name,
                );
                let of = [
                    ("done", size(one.done as i64).into()),
                    ("size", size(one.size as i64).into()),
                ];
                column()
                    .relative()
                    .gap(px(4.))
                    .child(
                        row()
                            .gap(px(8.))
                            .child(symbol(if one.up { "upload" } else { "download" }).size(px(18.)))
                            .child(div().flex_1().min_w_0().truncate().child(label.clone()))
                            .child(quiet(cx.text_with("sync.moving.of", &of), cx)),
                    )
                    .child(
                        Progress::new(("moving", at))
                            .color(cx.paint().primary)
                            .value(100. * one.done as f32 / one.size.max(1) as f32)
                            .accessibility_label(label),
                    )
                    .named(format!("moving {}", one.name))
            }))
    }

    /// A list that shows a few entries until the person wants all.
    fn few(
        &self,
        list: &'static str,
        title: SharedString,
        rows: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if rows.is_empty() {
            return None;
        }
        let more = rows.len().saturating_sub(FEW);
        let all = more == 0 || self.whole.contains(&list);
        let shown = if all { rows.len() } else { FEW };
        let rows: Vec<_> = rows.into_iter().take(shown).collect();
        let list = card(cx).children(rows).when(!all, |card| {
            let more = cx.text_with("sync.question.more", &[("count", more.into())]);
            card.child(
                row().p(px(8.)).child(
                    Button::new(SharedString::from(format!("all {list}")))
                        .ghost()
                        .label(more)
                        .named(format!("all {list}"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.whole.push(list);
                            cx.notify();
                        })),
                ),
            )
        });
        Some(section(title, list))
    }

    fn troubles(&self, weight: Weight, shown: &Shown, cx: &mut Context<Self>) -> Option<Div> {
        let (list, title, icon) = match weight {
            Weight::Attention => ("attention", "sync.troubles", "error"),
            Weight::Waiting => ("waiting", "sync.troubles.waiting", "schedule"),
            Weight::Told => ("told", "sync.troubles.told", "info"),
        };
        let troubles = shown.status.troubles.iter();
        let troubles = troubles.filter(|trouble| trouble.why.weight() == weight);
        let rows = troubles.enumerate().map(|(at, trouble)| {
            let show = self.show(trouble, shown, &format!("{list} {at}"), cx);
            line(icon, &trouble.path, why(&trouble.why, cx), show, cx)
        });
        let rows: Vec<_> = rows.collect();
        self.few(list, cx.text(title), rows, cx)
    }

    /// Leads to a file that did not go: here where it is here, and in Drive otherwise.
    fn show(&self, trouble: &Trouble, shown: &Shown, id: &str, cx: &App) -> Option<AnyElement> {
        let here = trouble
            .why
            .is_here()
            .then(|| shown.folder.join(&trouble.path));
        let there = trouble.id.clone();
        let button = Button::new(SharedString::from(id.to_owned()))
            .ghost()
            .compact()
            .label(cx.text("sync.show"));
        let button = match (here, there) {
            (Some(path), _) => button.on_click(move |_, _, cx| cx.reveal_path(&path)),
            (None, Some(id)) => button
                .on_click(move |_, window, cx| open(Route::of(["file", id.as_str()]), window, cx)),
            (None, None) => return None,
        };
        Some(
            button
                .named(format!("show {}", trouble.path))
                .into_any_element(),
        )
    }

    fn happened(&self, shown: &Shown, cx: &mut Context<Self>) -> Option<Div> {
        let rows = shown.happened.iter().enumerate().map(|(at, one)| {
            let lead = format!("{} · {}", cx.clock().short(one.at_ms), what(one.what, cx));
            let here = shown.folder.join(&one.name);
            let show = one.what.leaves_a_file().then(|| {
                Button::new(("happened", at))
                    .ghost()
                    .compact()
                    .label(cx.text("sync.show"))
                    .on_click(move |_, _, cx| cx.reveal_path(&here))
                    .into_any_element()
            });
            line("history", &one.name, lead.into(), show, cx)
        });
        let rows: Vec<_> = rows.collect();
        self.few("happened", cx.text("sync.happened"), rows, cx)
    }

    fn kept(&self, shown: &Shown, cx: &mut Context<Self>) -> Div {
        let names = shown.places.iter().map(|place| {
            row()
                .relative()
                .gap(px(8.))
                .px(px(12.))
                .py(px(8.))
                .child(symbol("folder").size(px(20.)).flex_none())
                .child(div().min_w_0().truncate().child(place.name.clone()))
                .named(format!("kept {}", place.name))
        });
        let list = card(cx).py(px(4.)).children(names).child(
            row().px(px(8.)).py(px(4.)).child(
                Button::new("choose")
                    .ghost()
                    .icon(symbol("checklist"))
                    .label(cx.text("sync.choose"))
                    .named("choose")
                    .on_click(cx.listener(|this, _, window, cx| this.choose(window, cx))),
            ),
        );
        section(cx.text("sync.kept"), list)
    }

    fn on(&self, shown: &Shown, cx: &mut Context<Self>) -> Div {
        let question = match &shown.status.state {
            State::Asking(question) => Some(self.question(question, cx)),
            _ => None,
        };
        let moving = &shown.status.moving;
        column()
            .gap(px(20.))
            .children(question)
            .child(self.head(shown, cx))
            .when(!moving.is_empty(), |part| {
                part.child(self.moving(moving, cx))
            })
            .children(self.troubles(Weight::Attention, shown, cx))
            .children(self.troubles(Weight::Waiting, shown, cx))
            .child(self.kept(shown, cx))
            .children(self.happened(shown, cx))
            .children(self.troubles(Weight::Told, shown, cx))
    }
}

/// An entry of a list: what it is about, what is to be said, and a button.
fn line(
    icon: &str,
    title: &str,
    lead: SharedString,
    more: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let paint = cx.paint();
    row()
        .relative()
        .items_start()
        .gap(px(10.))
        .px(px(12.))
        .py(px(8.))
        .child(
            symbol(icon)
                .size(px(20.))
                .flex_none()
                .text_color(paint.on_surface_variant),
        )
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(title.to_owned()))
                .child(quiet(lead, cx)),
        )
        .children(more)
        .named(format!("line {title}"))
        .into_any_element()
}

fn name(state: &State) -> &'static str {
    match state {
        State::Looking => "looking",
        State::Working => "working",
        State::Even => "even",
        State::Paused => "paused",
        State::Offline => "offline",
        State::SignedOut => "signed-out",
        State::Asking(_) => "asking",
        State::Stuck(_) => "stuck",
        State::Broken => "broken",
    }
}

impl Render for SyncFolder {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let folder = self.folder.clone();
        let shown = self.sync(cx).map(|(_, shown)| shown.clone());
        let failed = match &folder.read(cx).stands {
            Stands::Failed(why) => Some(unfit(why, cx)),
            _ => None,
        };
        let (title, body) = match (&self.begin, shown, failed) {
            (_, Some(shown), _) => ("sync.name", self.on(&shown, cx)),
            (_, _, Some(why)) => {
                let again = Button::new("retry")
                    .outline()
                    .label(cx.text("sync.tryAgain"));
                let again = again.named("retry").on_click(cx.listener(|this, _, _, cx| {
                    this.folder.update(cx, |folder, cx| folder.open(cx));
                }));
                let body = column().gap(px(12.));
                let body = body
                    .child(cx.text("sync.state.failed"))
                    .child(plain("error", why, cx));
                ("sync.name", body.child(row().child(again)))
            }
            (Some(begin), ..) => ("sync.begin.title", self.begin_part(begin, cx)),
            _ => ("sync.name", waiting_rows(3)),
        };
        column().size_full().min_w_0().child(
            column()
                .id("sync")
                .size_full()
                .overflow_y_scrollbar()
                .child(
                    column()
                        .max_w(px(760.))
                        .p(px(28.))
                        .gap(px(20.))
                        .child(
                            div()
                                .text_size(px(22.))
                                .font_weight(FontWeight::BOLD)
                                .child(cx.text(title)),
                        )
                        .child(body),
                ),
        )
    }
}
