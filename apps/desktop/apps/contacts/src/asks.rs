//! What Contacts asks in a dialog: labels, several contacts at once, merging, the trash, and how the table looks.

use crate::{
    Contacts, Place, facts,
    table::{Column, Looks},
};
use gpui::{
    AppContext, Context, Entity, IntoElement, Render, SharedString, Window, div, prelude::*, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{Input, InputState, Textarea, TextareaState},
    switch::Switch,
};
use ows_api::contacts::{
    BatchCreate, BatchCreateInput, ContactCombine, ContactCombineInput, ContactTrash,
    ContactTrashInput, ContactUpdate, ContactUpdateInput, LabelAssign, LabelAssignInput,
    LabelCreate, LabelCreateInput, LabelDelete, LabelDeleteInput, LabelUpdate, LabelUpdateInput,
    TrashChange, TrashChangeInput, batch_create::Batch, contact_combine::GroupItem,
    label_list::Label as Label2,
};
use ows_ui::{
    Answer, Calls, Named, Words, Workspace,
    parts::{Ask, column, confirm, field, row, toast, toast_problem, toast_with},
    pick::choice_button,
};

impl Contacts {
    /// Says what was done to contacts that went to the trash, with a way back.
    pub(crate) fn say_undo(
        &mut self,
        said: &str,
        gone: Vec<GroupItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let this = cx.entity();
        let back = move |window: &mut Window, cx: &mut gpui::App| {
            this.update(cx, |this, cx| {
                this.change_trash(gone.clone(), "undo", window, cx);
            });
        };
        toast_with(cx.text(said), cx.text("contacts.undo"), back, window, cx);
        self.chosen.clear();
        self.read(cx);
    }

    /// Says that a contact is saved, with a way back to what it was.
    pub(crate) fn say_saved(
        &mut self,
        saved: &Batch,
        before: Option<&Batch>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (this, saved, before) = (cx.entity(), saved.clone(), before.cloned());
        self.took_contact(Ok(saved.clone()), None, window, cx);
        self.open_contact(&saved.id, cx);
        let back = move |window: &mut Window, cx: &mut gpui::App| {
            this.update(cx, |this, cx| {
                let Some(before) = &before else {
                    return this.trash(vec![facts::named(&saved)], window, cx);
                };
                let input = ContactUpdateInput {
                    id: before.id.clone(),
                    expected_version: saved.version,
                    contact: facts::changes_of(before),
                };
                cx.call_in::<ContactUpdate>(window, input, |this, answer, window, cx| {
                    this.took_contact(answer, Some("contacts.recovered"), window, cx);
                });
            });
        };
        toast_with(
            cx.text("contacts.saved"),
            cx.text("contacts.undo"),
            back,
            window,
            cx,
        );
    }

    pub(crate) fn trash(
        &mut self,
        contacts: Vec<GroupItem>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let input = ContactTrashInput {
            contacts: contacts.clone(),
        };
        cx.call_in::<ContactTrash>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(_) => {
                    this.shown = None;
                    this.say_undo("contacts.deleted", contacts, window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            },
        );
    }
    pub(crate) fn ask_trash(
        &mut self,
        people: Vec<Batch>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if people.is_empty() {
            return;
        }
        let count = [("count", people.len().into())];
        let contacts: Vec<_> = people.iter().map(facts::named).collect();
        let this = cx.entity();
        confirm(
            cx.text("contacts.delete"),
            cx.text_with("contacts.trashConfirm", &count),
            cx.text("contacts.deleteShort"),
            false,
            move |window, cx| {
                this.update(cx, |this, cx| this.trash(contacts.clone(), window, cx));
            },
            window,
            cx,
        );
    }

    pub(crate) fn change_trash(
        &mut self,
        contacts: Vec<GroupItem>,
        action: &'static str,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let input = TrashChangeInput {
            contacts,
            action: action.to_owned(),
        };
        cx.call_in::<TrashChange>(window, input, move |this, answer, window, cx| {
            match answer {
                Ok(_) if action == "purge" => toast(cx.text("contacts.purged"), window, cx),
                Ok(_) => toast(cx.text("contacts.recovered"), window, cx),
                Err(error) => toast_problem(&error, window, cx),
            }
            this.chosen.clear();
            this.read(cx);
        });
    }
    pub(crate) fn ask_purge(
        &mut self,
        contacts: Vec<GroupItem>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if contacts.is_empty() || !self.in_trash() {
            return;
        }
        let this = cx.entity();
        confirm(
            cx.text("contacts.purge"),
            cx.text_with("contacts.purgeConfirm", &[("count", contacts.len().into())]),
            cx.text("contacts.purge"),
            true,
            move |window, cx| {
                this.update(cx, |this, cx| {
                    this.change_trash(contacts.clone(), "purge", window, cx);
                });
            },
            window,
            cx,
        );
    }

    fn combine(&mut self, groups: Vec<Vec<GroupItem>>, window: &Window, cx: &mut Context<Self>) {
        let gone = groups
            .iter()
            .flat_map(|group| group[1..].iter().cloned())
            .collect();
        let input = ContactCombineInput { groups };
        cx.call_in::<ContactCombine>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(_) => {
                    this.shown = None;
                    this.say_undo("contacts.merged", gone, window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            },
        );
    }
    pub(crate) fn ask_combine(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let people = self.chosen_people();
        let Some((kept, others)) = people
            .split_first()
            .filter(|(_, others)| !others.is_empty())
        else {
            return;
        };
        let names: Vec<_> = others.iter().map(|one| one.name.full.clone()).collect();
        let words = [
            ("name", (&kept.name.full).into()),
            ("duplicate", names.join(", ").into()),
        ];
        let group: Vec<_> = people.iter().map(facts::named).collect();
        let this = cx.entity();
        confirm(
            cx.text("contacts.merge"),
            cx.text_with("contacts.mergeConfirm", &words),
            cx.text("contacts.mergeShort"),
            false,
            move |window, cx| {
                this.update(cx, |this, cx| this.combine(vec![group.clone()], window, cx));
            },
            window,
            cx,
        );
    }
    pub(crate) fn ask_merge_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let pairs = self.pairs.ready().cloned().unwrap_or_default();
        let groups = facts::merge_groups(&pairs);
        let this = cx.entity();
        confirm(
            cx.text("contacts.mergeAll"),
            cx.text_with(
                "contacts.mergeAllConfirm",
                &[("count", groups.len().into())],
            ),
            cx.text("contacts.mergeAll"),
            false,
            move |window, cx| {
                this.update(cx, |this, cx| this.combine(groups.clone(), window, cx));
            },
            window,
            cx,
        );
    }

    /// Asks for a label's name, to make one or to rename one.
    pub(crate) fn ask_label(
        &mut self,
        label: Option<Label2>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let placeholder = cx.text("contacts.labelName");
        let name = label
            .as_ref()
            .map(|label| label.name.clone())
            .unwrap_or_default();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .default_value(name)
        });
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.select_all(window, cx);
        });
        let title = if label.is_some() {
            "contacts.renameLabel"
        } else {
            "contacts.createLabel"
        };
        let (shown, this) = (input.clone(), cx.entity());
        Ask::new(cx.text(title), cx.text("contacts.save"))
            .width(420.)
            .open(
                move |_, _| Input::new(&shown).into_any_element(),
                move |window, cx| {
                    let name = input.read(cx).value().trim().to_owned();
                    if name.is_empty() {
                        return false;
                    }
                    this.update(cx, |_, cx| save_label(label.as_ref(), name, window, cx));
                    true
                },
                window,
                cx,
            );
    }
    pub(crate) fn ask_delete_label(
        &mut self,
        label: &Label2,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (this, id) = (cx.entity(), label.id.clone());
        confirm(
            cx.text("contacts.deleteLabel"),
            cx.text_with(
                "contacts.deleteLabelConfirm",
                &[("name", (&label.name).into())],
            ),
            cx.text("contacts.deleteShort"),
            true,
            move |window, cx| {
                let input = LabelDeleteInput { id: id.clone() };
                this.update(cx, |_, cx| {
                    cx.call_in::<LabelDelete>(window, input, |this, answer, window, cx| {
                        if let (Ok(gone), Place::Label(open)) = (&answer, &this.place)
                            && gone.id == *open
                        {
                            this.show_with(Place::Mine, String::new(), cx);
                        }
                        this.took(answer.map(|_| ()), "contacts.labelDeleted", window, cx);
                    });
                });
            },
            window,
            cx,
        );
    }
    fn took(
        &mut self,
        answer: Answer<()>,
        said: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match answer {
            Ok(()) => toast(cx.text(said), window, cx),
            Err(error) => toast_problem(&error, window, cx),
        }
        self.read(cx);
    }

    pub(crate) fn ask_assign(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<_> = self.chosen.iter().cloned().collect();
        let labels = self.labels.clone();
        let assign = cx.new(|cx| Assign::new(labels, window, cx));
        let (shown, this) = (assign.clone(), cx.entity());
        Ask::new(cx.text("contacts.assign"), cx.text("contacts.save"))
            .width(440.)
            .open(
                move |_, _| shown.clone().into_any_element(),
                move |window, cx| {
                    let (label, name, remove) = {
                        let assign = assign.read(cx);
                        (assign.label.clone(), assign.new_name(cx), assign.remove)
                    };
                    if label.is_none() && name.is_empty() {
                        return false;
                    }
                    let handle = window.window_handle();
                    let ids = ids.clone();
                    this.update(cx, |_, cx| {
                        cx.work(
                            move |api| {
                                let label = match label {
                                    Some(label) => label,
                                    None => {
                                        let input = LabelCreateInput { name, color: None };
                                        api.call::<LabelCreate>(&input)?.id
                                    }
                                };
                                let (add, take) = if remove {
                                    (None, Some(ids))
                                } else {
                                    (Some(ids), None)
                                };
                                api.call::<LabelAssign>(&LabelAssignInput {
                                    label_id: label,
                                    add,
                                    remove: take,
                                })
                            },
                            move |this, answer, cx| {
                                this.chosen.clear();
                                let _ = handle.update(cx, |_, window, cx| match &answer {
                                    Ok(_) => toast(cx.text("contacts.labelUpdated"), window, cx),
                                    Err(error) => toast_problem(error, window, cx),
                                });
                                this.read(cx);
                            },
                        );
                    });
                    true
                },
                window,
                cx,
            );
    }

    pub(crate) fn ask_many(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = cx.new(|cx| TextareaState::new(window, cx).auto_grow(6, 14));
        input.update(cx, |input, cx| input.focus(window, cx));
        let (shown, this) = (input.clone(), cx.entity());
        Ask::new(cx.text("contacts.createMany"), cx.text("contacts.save")).open(
            move |_, cx| {
                field(cx.text("contacts.enterNames"), Textarea::new(&shown), cx).into_any_element()
            },
            move |window, cx| {
                let contacts = facts::written_down(&input.read(cx).value());
                if contacts.is_empty() {
                    return false;
                }
                let input = BatchCreateInput { contacts };
                this.update(cx, |_, cx| {
                    cx.call_in::<BatchCreate>(window, input, |this, answer, window, cx| {
                        this.took(answer.map(|_| ()), "contacts.savedMany", window, cx);
                    });
                });
                true
            },
            window,
            cx,
        );
    }

    /// How the table looks. A change shows at once.
    pub(crate) fn ask_looks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        Ask::new(cx.text("contacts.listSettings"), cx.text("contacts.done"))
            .width(420.)
            .open(
                move |_, cx| {
                    let looks = this.read(cx).looks.clone();
                    let dense = this.clone();
                    let columns = (0..4).map(|at| {
                        let choices = Column::ALL.map(|column| (column, cx.text(column.text())));
                        let ordered = this.clone();
                        let name = ["column 1", "column 2", "column 3", "column 4"][at];
                        row()
                            .justify_between()
                            .child(cx.text_with("contacts.column", &[("count", (at + 1).into())]))
                            .child(choice_button(
                                name,
                                &looks.columns[at],
                                choices.into(),
                                move |column, _, cx| {
                                    ordered.update(cx, |this, cx| {
                                        let mut looks = this.looks.clone();
                                        looks.put(at, column);
                                        this.look_like(looks, cx);
                                    });
                                },
                            ))
                    });
                    let columns: Vec<_> = columns.collect();
                    column()
                        .gap(px(12.))
                        .child(
                            div().relative().named("compact").child(
                                Switch::new("compact")
                                    .label(cx.text("contacts.compact"))
                                    .checked(looks.compact)
                                    .on_change(move |on, _, cx| {
                                        let compact = *on;
                                        dense.update(cx, |this, cx| {
                                            let looks = Looks {
                                                compact,
                                                ..this.looks.clone()
                                            };
                                            this.look_like(looks, cx);
                                        });
                                    }),
                            ),
                        )
                        .children(columns)
                        .into_any_element()
                },
                |_, _| true,
                window,
                cx,
            );
    }
    fn look_like(&mut self, looks: Looks, cx: &mut Context<Self>) {
        Workspace::of(cx).store.choose("contacts/list", &looks);
        self.looks = looks;
        cx.notify();
    }
}

fn save_label(label: Option<&Label2>, name: String, window: &Window, cx: &mut Context<Contacts>) {
    match label {
        Some(label) => {
            let input = LabelUpdateInput {
                id: label.id.clone(),
                name,
                color: label.color.clone(),
            };
            cx.call_in::<LabelUpdate>(window, input, |this, answer, window, cx| {
                this.took(answer.map(|_| ()), "contacts.labelUpdated", window, cx);
            });
        }
        None => {
            let input = LabelCreateInput { name, color: None };
            cx.call_in::<LabelCreate>(window, input, |this, answer, window, cx| {
                this.took(answer.map(|_| ()), "contacts.labelCreated", window, cx);
            });
        }
    }
}

/// Which label the chosen contacts get, or lose.
struct Assign {
    labels: Vec<Label2>,
    label: Option<String>,
    name: Entity<InputState>,
    remove: bool,
}
impl Assign {
    fn new(labels: Vec<Label2>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("contacts.labelName");
        Self {
            label: labels.first().map(|label| label.id.clone()),
            labels,
            name: cx.new(|cx| InputState::new(window, cx).placeholder(placeholder)),
            remove: false,
        }
    }
    fn new_name(&self, cx: &gpui::App) -> String {
        self.name.read(cx).value().trim().to_owned()
    }
}
impl Render for Assign {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity();
        let new = (None, cx.text("contacts.createLabel"));
        let labels = self.labels.iter().map(|label| {
            (
                Some(label.id.clone()),
                SharedString::from(label.name.clone()),
            )
        });
        let labels: Vec<_> = labels.chain([new]).collect();
        let ways = [
            (false, "contacts.addLabel"),
            (true, "contacts.removeFromLabel"),
        ];
        let ways = ways.map(|(remove, text)| {
            let on = self.remove == remove;
            let name = if remove { "take" } else { "give" };
            let button = Button::new(name).label(cx.text(text));
            if on {
                button.primary()
            } else {
                button.outline()
            }
            .on_click(cx.listener(move |this, _, _, cx| {
                this.remove = remove;
                cx.notify();
            }))
            .named(name)
        });
        column()
            .gap(px(12.))
            .children((!self.labels.is_empty()).then(|| row().gap(px(8.)).children(ways)))
            .child(row().child(choice_button(
                "label",
                &self.label,
                labels,
                move |label, _, cx| {
                    this.update(cx, |this, cx| {
                        this.label = label;
                        cx.notify();
                    });
                },
            )))
            .children(self.label.is_none().then(|| {
                div()
                    .relative()
                    .named("label-name")
                    .child(Input::new(&self.name))
            }))
    }
}
