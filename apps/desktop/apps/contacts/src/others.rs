//! The lists beside the person's own contacts: who they are often in touch with, whom else they were in touch with,
//! the organization, its shared contacts, what may be the same person twice, and the trash.

use crate::{Contacts, Place, facts, table::lead};
use gpui::{
    AnyElement, App, Context, Div, IntoElement, Role, SharedString, Stateful, Window, div,
    prelude::*, px, uniform_list,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    scroll::ScrollableElement,
};
use ows_api::contacts::{
    ContactMerge, ContactMergeInput, DuplicatesDismiss, DuplicatesDismissInput, OtherDismiss,
    OtherDismissInput, OtherPromote, OtherPromoteInput, batch_create::Batch,
    contact_duplicates_all::Pair,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words, Workspace, open_link,
    parts::{
        Avatar, avatar, banner, card, column, empty, failed, quiet, row, toast, toast_problem,
        waiting_rows,
    },
    people::person,
    pick::choice_button,
};
use std::ops::Range;

/// A list as far as it is read: what waits or failed is drawn here, and the rest by `ready`.
fn read_or<T>(
    loaded: &Loaded<T>,
    cx: &mut Context<Contacts>,
    ready: impl FnOnce(&T, &mut Context<Contacts>) -> AnyElement,
) -> AnyElement {
    match loaded {
        Loaded::Waiting => waiting_rows(8).into_any_element(),
        Loaded::Failed(error) => {
            failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
        }
        Loaded::Ready(value) => ready(value, cx),
    }
}

/// A person's line in one of these lists.
fn line(
    id: &str,
    name: &str,
    face: Avatar,
    cells: Vec<String>,
    open: bool,
    cx: &App,
) -> Stateful<Div> {
    let paint = cx.paint();
    row()
        .id(SharedString::from(id.to_owned()))
        .role(Role::Button)
        .aria_label(SharedString::from(name.to_owned()))
        .relative()
        .w_full()
        .h(px(48.))
        .px(px(16.))
        .gap(px(12.))
        .cursor_pointer()
        .map(|row| {
            if open {
                row.bg(paint.primary_container)
            } else {
                row.hover(|row| row.bg(paint.surface_container))
            }
        })
        .child(face)
        .child(div().flex_1().min_w_0().truncate().child(name.to_owned()))
        .children(cells.into_iter().map(|cell| {
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(paint.on_surface_variant)
                .child(cell)
        }))
}

fn together(parts: [Option<String>; 2], between: &str) -> String {
    let parts: Vec<_> = parts
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect();
    parts.join(between)
}
/// How a contact is told apart from another: its addresses, or its number.
pub fn reach(contact: &Batch) -> String {
    if contact.emails.is_empty() {
        contact
            .phones
            .first()
            .map(|phone| phone.value.clone())
            .unwrap_or_default()
    } else {
        contact.emails.join(" \u{b7} ")
    }
}
pub fn reasons(reasons: &[String], cx: &App) -> SharedString {
    let fields: Vec<_> = reasons
        .iter()
        .map(|id| cx.text(&format!("contacts.{id}")))
        .collect();
    cx.text_with("contacts.match", &[("fields", fields.join(", ").into())])
}

impl Contacts {
    fn shows(&self, id: &str) -> bool {
        self.shown.as_ref().is_some_and(|shown| shown.id() == id)
    }
    fn promote(&mut self, id: String, window: &Window, cx: &mut Context<Self>) {
        let input = OtherPromoteInput { id };
        cx.call_in::<OtherPromote>(window, input, |this, answer, window, cx| match answer {
            Ok(_) => {
                toast(cx.text("contacts.promoted"), window, cx);
                this.read(cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    pub(crate) fn draw_frequent(&self, cx: &mut Context<Self>) -> AnyElement {
        read_or(&self.frequent, cx, |people, cx| {
            if people.is_empty() {
                return empty("star", cx.text("contacts.noFrequent"), None, cx)
                    .named("empty")
                    .into_any_element();
            }
            let rows: Vec<_> = people
                .iter()
                .map(|one| {
                    let mut cells = vec![
                        one.email.clone(),
                        one.phone.clone().unwrap_or_default(),
                        together([one.title.clone(), one.company.clone()], ", "),
                    ];
                    if one.saved {
                        cells.push(self.label_names(one.label_ids.as_ref()));
                    }
                    if self.shown.is_some() {
                        cells.truncate(1);
                    }
                    let face = avatar(one.name.clone(), one.photo.clone(), 32.);
                    let (id, saved, other) = (one.id.clone(), one.saved, one.id.clone());
                    let shown = if saved {
                        id.clone()
                    } else {
                        format!("other:{id}")
                    };
                    line(&one.id, &one.name, face, cells, self.shows(&shown), cx)
                        .children(
                            (!saved)
                                .then(|| div().flex_1().child(self.draw_add(other, &one.name, cx))),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if saved {
                                this.open_contact(&id, cx);
                            } else {
                                this.open_card(&shown, cx);
                            }
                        }))
                        .named(format!("frequent {}", one.name))
                })
                .collect();
            scrolled(rows)
        })
    }

    fn draw_add(&self, id: String, name: &str, cx: &mut Context<Self>) -> Button {
        Button::new("add")
            .outline()
            .small()
            .label(cx.text("contacts.add"))
            .on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                this.promote(id.clone(), window, cx);
            }))
            .named(format!("add {name}"))
    }

    pub(crate) fn draw_others(&self, cx: &mut Context<Self>) -> AnyElement {
        read_or(&self.others, cx, |others, cx| {
            let off = (!others.auto_capture_enabled)
                .then(|| banner("info", cx.text("contacts.captureOff"), cx).named("capture-off"));
            let rows: Vec<_> = others
                .contacts
                .iter()
                .map(|one| {
                    let name = if one.name.is_empty() {
                        &one.email
                    } else {
                        &one.name
                    };
                    let shown = format!("other:{}", one.id);
                    let reach = if one.email.is_empty() {
                        one.phone.clone().unwrap_or_default()
                    } else {
                        one.email.clone()
                    };
                    let face = avatar(name.clone(), None::<String>, 32.);
                    let (added, dismissed) = (one.id.clone(), one.id.clone());
                    line(&one.id, name, face, vec![reach], self.shows(&shown), cx)
                        .child(self.draw_add(added, name, cx))
                        .child(
                            Button::new("dismiss")
                                .ghost()
                                .small()
                                .label(cx.text("contacts.dismiss"))
                                .on_click(cx.listener(move |_, _, window, cx| {
                                    cx.stop_propagation();
                                    let input = OtherDismissInput {
                                        id: dismissed.clone(),
                                    };
                                    cx.call_in::<OtherDismiss>(
                                        window,
                                        input,
                                        |this, answer, window, cx| match answer {
                                            Ok(_) => {
                                                toast(
                                                    cx.text("contacts.otherDismissed"),
                                                    window,
                                                    cx,
                                                );
                                                this.read(cx);
                                            }
                                            Err(error) => toast_problem(&error, window, cx),
                                        },
                                    );
                                }))
                                .named(format!("dismiss {name}")),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| this.open_card(&shown, cx)))
                        .named(format!("other {name}"))
                })
                .collect();
            let none = rows.is_empty();
            column()
                .size_full()
                .children(off)
                .child(lead(cx.text("contacts.otherLead"), cx))
                .child(if none {
                    empty("person_add", cx.text("contacts.noOthers"), None, cx)
                        .named("empty")
                        .into_any_element()
                } else {
                    scrolled(rows)
                })
                .into_any_element()
        })
    }

    pub(crate) fn draw_directory(&self, cx: &mut Context<Self>) -> AnyElement {
        read_or(&self.directory, cx, |read, cx| {
            let this = cx.entity();
            let everywhere = (None, cx.text("contacts.allDepartments"));
            let departments = std::iter::once(everywhere)
                .chain(read.departments.iter().map(|one| {
                    (
                        Some(one.id.clone()),
                        SharedString::from(one.display_path.clone()),
                    )
                }))
                .collect();
            let every_group = (None, cx.text("contacts.allGroups"));
            let groups = std::iter::once(every_group)
                .chain(read.groups.iter().map(|one| {
                    let name = format!("{} ({})", one.name, one.member_count);
                    (Some(one.id.clone()), SharedString::from(name))
                }))
                .collect();
            let (by_department, by_group) = (this.clone(), this);
            let filters = row()
                .flex_none()
                .gap(px(10.))
                .px(px(16.))
                .py(px(8.))
                .children((!read.departments.is_empty()).then(|| {
                    choice_button(
                        "department",
                        &self.department,
                        departments,
                        move |choice, _, cx| {
                            by_department.update(cx, |this, cx| {
                                this.department = choice;
                                this.read_place(cx);
                                cx.notify();
                            });
                        },
                    )
                }))
                .children(self.department.is_some().then(|| {
                    div().relative().named("below").child(
                        Checkbox::new("below")
                            .label(cx.text("contacts.below"))
                            .checked(self.below)
                            .on_change(cx.listener(|this, on: &bool, _, cx| {
                                this.below = *on;
                                this.read_place(cx);
                                cx.notify();
                            })),
                    )
                }))
                .child(choice_button(
                    "group",
                    &self.group,
                    groups,
                    move |choice, _, cx| {
                        by_group.update(cx, |this, cx| {
                            this.group = choice;
                            this.read_place(cx);
                            cx.notify();
                        });
                    },
                ));
            let restricted = read
                .restricted
                .then(|| banner("lock", cx.text("contacts.restricted"), cx).named("restricted"));
            let list = if read.entries.is_empty() {
                empty("group", cx.text("contacts.noMembers"), None, cx)
                    .named("empty")
                    .into_any_element()
            } else {
                uniform_list(
                    "directory",
                    read.entries.len(),
                    cx.processor(|this: &mut Self, range: Range<usize>, _, cx| {
                        let many = this.directory.ready().map_or(0, |read| read.entries.len());
                        if range.end + 20 > many {
                            this.read_more(cx);
                        }
                        range
                            .filter_map(|at| this.draw_member(at, cx))
                            .collect::<Vec<_>>()
                    }),
                )
                .track_scroll(&self.scroll)
                .size_full()
                .into_any_element()
            };
            column()
                .size_full()
                .children(restricted)
                .child(filters)
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_h_0()
                        .child(list)
                        .vertical_scrollbar(&self.scroll),
                )
                .into_any_element()
        })
    }
    fn draw_member(&self, at: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let one = self.directory.ready()?.entries.get(at)?;
        let email = one.email.clone().unwrap_or_default();
        let work = together([one.department_path.clone(), one.title.clone()], " \u{b7} ");
        let mut cells = vec![email, work];
        if self.shown.is_some() {
            cells.truncate(1);
        }
        let face = person(&one.id, one.name.clone(), one.picture.clone(), 32., cx);
        let id = one.id.clone();
        let line = line(&one.id, &one.name, face, cells, self.shows(&id), cx)
            .on_click(cx.listener(move |this, _, _, cx| this.open_card(&id, cx)))
            .named(format!("member {}", one.name));
        Some(line.into_any_element())
    }

    pub(crate) fn draw_external(&self, cx: &mut Context<Self>) -> AnyElement {
        read_or(&self.external, cx, |(people, _), cx| {
            let manage = Workspace::of(cx).me.administers().then(|| {
                Button::new("manage")
                    .outline()
                    .small()
                    .label(cx.text("contacts.manage"))
                    .on_click(|_, window, cx| {
                        open_link("#/admin/p/contacts.external", window, cx);
                    })
                    .named("manage")
            });
            let head = row()
                .flex_none()
                .justify_between()
                .pr(px(16.))
                .child(lead(cx.text("contacts.externalLead"), cx))
                .children(manage);
            let rows: Vec<_> = people
                .iter()
                .map(|one| {
                    let shown = format!("external:{}", one.id);
                    let mut cells = vec![
                        one.emails.first().cloned().unwrap_or_default(),
                        together([one.company.clone(), one.title.clone()], " \u{b7} "),
                    ];
                    if self.shown.is_some() {
                        cells.truncate(1);
                    }
                    let face = avatar(one.name.full.clone(), None::<String>, 32.);
                    line(&one.id, &one.name.full, face, cells, self.shows(&shown), cx)
                        .on_click(cx.listener(move |this, _, _, cx| this.open_card(&shown, cx)))
                        .named(format!("external {}", one.name.full))
                })
                .collect();
            let more = self
                .external
                .ready()
                .is_some_and(|(_, next)| next.is_some());
            let list = if rows.is_empty() {
                empty("public", cx.text("contacts.noExternal"), None, cx)
                    .named("empty")
                    .into_any_element()
            } else {
                scrolled(rows)
            };
            column()
                .size_full()
                .child(head)
                .child(list)
                .children(more.then(|| self.draw_more(cx)))
                .into_any_element()
        })
    }
    fn draw_more(&self, cx: &mut Context<Self>) -> Div {
        row().flex_none().justify_center().p(px(8.)).child(
            Button::new("more")
                .outline()
                .small()
                .label(cx.text("contacts.loadMore"))
                .on_click(cx.listener(|this, _, _, cx| this.read_more(cx)))
                .named("more"),
        )
    }

    pub(crate) fn draw_fix(&self, cx: &mut Context<Self>) -> AnyElement {
        read_or(&self.pairs, cx, |pairs, cx| {
            if pairs.is_empty() {
                return empty("merge", cx.text("contacts.noDuplicates"), None, cx)
                    .named("empty")
                    .into_any_element();
            }
            let all = row()
                .flex_none()
                .justify_between()
                .px(px(16.))
                .py(px(10.))
                .child(cx.text("contacts.duplicates"))
                .child(
                    Button::new("merge-all")
                        .primary()
                        .small()
                        .label(cx.text("contacts.mergeAll"))
                        .on_click(cx.listener(|this, _, window, cx| this.ask_merge_all(window, cx)))
                        .named("merge-all"),
                );
            let pairs = pairs.iter().map(|pair| self.draw_pair(pair, cx));
            let pairs: Vec<_> = pairs.collect();
            column()
                .size_full()
                .child(all)
                .child(
                    div().flex_1().min_h_0().child(
                        column()
                            .size_full()
                            .overflow_y_scrollbar()
                            .gap(px(10.))
                            .px(px(16.))
                            .pb(px(16.))
                            .children(pairs),
                    ),
                )
                .into_any_element()
        })
    }
    fn draw_pair(&self, pair: &Pair, cx: &mut Context<Self>) -> AnyElement {
        let side = |one: &Batch, cx: &mut Context<Self>| {
            let id = one.id.clone();
            row()
                .id(SharedString::from(id.clone()))
                .flex_1()
                .min_w_0()
                .gap(px(10.))
                .cursor_pointer()
                .child(avatar(one.name.full.clone(), one.photo.clone(), 36.))
                .child(
                    column()
                        .min_w_0()
                        .child(div().truncate().child(one.name.full.clone()))
                        .child(quiet(reach(one), cx).truncate()),
                )
                .on_click(cx.listener(move |this, _, _, cx| this.open_contact(&id, cx)))
        };
        let (dismissed, merged) = (pair.clone(), pair.clone());
        let name = &pair.duplicate.name.full;
        card(cx)
            .relative()
            .flex_none()
            .p(px(12.))
            .gap(px(10.))
            .child(
                row()
                    .gap(px(16.))
                    .child(side(&pair.primary, cx))
                    .child(side(&pair.duplicate, cx)),
            )
            .child(
                row()
                    .gap(px(8.))
                    .child(div().flex_1().child(quiet(reasons(&pair.reasons, cx), cx)))
                    .child(
                        Button::new(SharedString::from(format!("dismiss {}", pair.duplicate.id)))
                            .outline()
                            .small()
                            .label(cx.text("contacts.dismiss"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.dismiss_pair(&dismissed, window, cx);
                            }))
                            .named(format!("dismiss-pair {name}")),
                    )
                    .child(
                        Button::new(SharedString::from(format!("merge {}", pair.duplicate.id)))
                            .primary()
                            .small()
                            .label(cx.text("contacts.mergeShort"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.merge_pair(&merged.primary, &merged.duplicate, window, cx);
                            }))
                            .named(format!("merge-pair {name}")),
                    ),
            )
            .named(format!("pair {name}"))
            .into_any_element()
    }
    fn dismiss_pair(&mut self, pair: &Pair, window: &Window, cx: &mut Context<Self>) {
        let input = DuplicatesDismissInput {
            contacts: vec![facts::named(&pair.primary), facts::named(&pair.duplicate)],
        };
        cx.call_in::<DuplicatesDismiss>(window, input, |this, answer, window, cx| match answer {
            Ok(_) => {
                toast(cx.text("contacts.dismissed"), window, cx);
                this.read(cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }
    pub(crate) fn merge_pair(
        &mut self,
        kept: &Batch,
        duplicate: &Batch,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let input = ContactMergeInput {
            keep: kept.id.clone(),
            keep_version: kept.version,
            duplicate: duplicate.id.clone(),
            duplicate_version: duplicate.version,
        };
        let gone = vec![facts::named(duplicate)];
        cx.call_in::<ContactMerge>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(_) => this.say_undo("contacts.merged", gone, window, cx),
                Err(error) => toast_problem(&error, window, cx),
            },
        );
    }

    pub(crate) fn draw_trash(&self, cx: &mut Context<Self>) -> AnyElement {
        read_or(&self.trash, cx, |rows, cx| {
            let query = self.query.to_lowercase();
            let shown: Vec<_> = rows
                .iter()
                .filter(|row| row.contact.name.full.to_lowercase().contains(&query))
                .collect();
            if shown.is_empty() {
                return empty(
                    "delete",
                    cx.text("contacts.trashEmpty"),
                    Some(cx.text("contacts.retention")),
                    cx,
                )
                .named("empty")
                .into_any_element();
            }
            let ids: Vec<_> = shown.iter().map(|row| row.contact.id.clone()).collect();
            let every = self.chosen.len() == ids.len();
            let head = row()
                .flex_none()
                .h(px(44.))
                .px(px(16.))
                .gap(px(8.))
                .child(
                    div().relative().named("choose-all").child(
                        Checkbox::new("choose-all")
                            .accessibility_label(cx.text("contacts.selectAll"))
                            .checked(every)
                            .on_change(cx.listener(move |this, on: &bool, _, cx| {
                                this.chosen = if *on {
                                    ids.iter().cloned().collect()
                                } else {
                                    Default::default()
                                };
                                cx.notify();
                            })),
                    ),
                )
                .map(|head| {
                    if self.chosen.is_empty() {
                        head.child(
                            div()
                                .flex_1()
                                .child(quiet(cx.text("contacts.retention"), cx)),
                        )
                        .child(
                            Button::new("empty-trash")
                                .outline()
                                .small()
                                .label(cx.text("contacts.emptyTrash"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    let rows = this.trash.ready().into_iter().flatten();
                                    let all = rows.map(|row| facts::named(&row.contact));
                                    this.ask_purge(all.collect(), window, cx);
                                }))
                                .named("empty-trash"),
                        )
                    } else {
                        head.child(
                            Button::new("recover")
                                .outline()
                                .small()
                                .label(cx.text("contacts.recover"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    let people = this.chosen_people();
                                    let people = people.iter().map(facts::named).collect();
                                    this.change_trash(people, "recover", window, cx);
                                }))
                                .named("recover"),
                        )
                        .child(
                            Button::new("purge")
                                .danger()
                                .small()
                                .label(cx.text("contacts.purge"))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    let people = this.chosen_people();
                                    let people = people.iter().map(facts::named).collect();
                                    this.ask_purge(people, window, cx);
                                }))
                                .named("purge"),
                        )
                    }
                });
            let rows: Vec<_> = shown
                .into_iter()
                .map(|row| {
                    let contact = &row.contact;
                    let name = contact.name.full.clone();
                    let reason = if row.reason == "merged" {
                        "contacts.wasMerged"
                    } else {
                        "contacts.wasDeleted"
                    };
                    let cells = vec![cx.text(reason).to_string(), cx.short(row.deleted_at).into()];
                    let (id, one) = (contact.id.clone(), facts::named(contact));
                    let chosen = self.chosen.contains(&id);
                    let face = avatar(name.clone(), contact.photo.clone(), 32.);
                    line(&contact.id, &name, face, cells, chosen, cx)
                        .child(
                            Button::new("recover-one")
                                .outline()
                                .small()
                                .label(cx.text("contacts.recover"))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.change_trash(vec![one.clone()], "recover", window, cx);
                                }))
                                .named(format!("recover {name}")),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.chosen.remove(&id) {
                                this.chosen.insert(id.clone());
                            }
                            cx.notify();
                        }))
                        .named(format!("trashed {name}"))
                })
                .collect();
            column()
                .size_full()
                .child(head)
                .child(scrolled(rows))
                .into_any_element()
        })
    }

    /// Whether the open list is the trash, where a click chooses.
    pub(crate) fn in_trash(&self) -> bool {
        self.place == Place::Trash
    }
}

fn scrolled(rows: Vec<impl IntoElement>) -> AnyElement {
    div()
        .flex_1()
        .min_h_0()
        .child(column().size_full().overflow_y_scrollbar().children(rows))
        .into_any_element()
}
