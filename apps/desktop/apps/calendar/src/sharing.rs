//! One calendar's own dialog: its name and color, who sees it and at which level, and its events as a file.

use crate::{
    choice::choice,
    dialogs::{organization_choice, problem_text, show},
    marks::alike,
    model::{COLORS, color, ink_on},
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, FontWeight, Render, Role,
    SharedString, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    menu::{DropdownMenu, PopupMenuItem},
    scroll::ScrollableElement,
};
use ows_api::{
    calendar::{
        AccessList, AccessListInput, AccessListOutput, AccessRemove, AccessRemoveInput,
        AccessShare, AccessShareInput, CalendarDelete, CalendarDeleteInput, CalendarUpdate,
        CalendarUpdateInput, EventExport, EventExportInput, EventImport, EventImportInput,
        access_share::Subject, calendar_list::Calendar as Shared,
    },
    organization::{AudienceList, AudienceListInput, audience_list::Audience},
};
use ows_client::CallError;
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, Workspace, files,
    parts::{column, confirm, failed, field, icon_button, quiet, row, symbol, waiting_rows},
    people::person,
    pick::{Chosen, People},
};
use std::path::PathBuf;

const LEVELS: [&str; 4] = ["freeBusy", "read", "write", "manage"];
/// A group of recipients the organization keeps, as the server names it.
const AUDIENCE: &str = "organization.audience";
pub enum SharingSaid {
    Changed,
    /// The calendar is gone, and with it everything a form of it could hold.
    Deleted,
}

pub struct Sharing {
    calendar: Shared,
    name: Entity<InputState>,
    list: Loaded<AccessListOutput>,
    audiences: Vec<Audience>,
    people: Entity<People>,
    level: String,
    busy: bool,
    problem: Option<SharedString>,
    note: Option<SharedString>,
    _heard: Vec<Subscription>,
}
impl EventEmitter<SharingSaid> for Sharing {}

impl Sharing {
    pub fn show(calendar: Shared, window: &mut Window, cx: &mut gpui::App) -> Entity<Self> {
        let title = cx.text_with(
            "calendar.settingsFor",
            &[("name", calendar.name.as_str().into())],
        );
        let view = cx.new(|cx| Self::new(calendar, window, cx));
        show(title, 560., view.clone(), window, cx);
        view
    }
    fn new(calendar: Shared, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| InputState::new(window, cx).default_value(calendar.name.clone()));
        let hint = cx.text("calendar.addPeopleOrGroups");
        let people = cx.new(|cx| {
            People::new(hint, window, cx)
                .finds(&["person", "group"], &["directory", "group"])
                .patient()
        });
        let heard = vec![cx.subscribe(&people, |_, _, _: &Chosen, cx| cx.notify())];
        let mut this = Self {
            calendar,
            name,
            list: Loaded::Waiting,
            audiences: vec![],
            people,
            level: "freeBusy".into(),
            busy: false,
            problem: None,
            note: None,
            _heard: heard,
        };
        this.read(cx);
        if Workspace::of(cx).has("organization") {
            cx.call::<AudienceList>(AudienceListInput {}, |this, answer, _| {
                this.audiences = answer.unwrap_or_default();
            });
        }
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = AccessListInput {
            calendar: self.calendar.id.clone(),
        };
        cx.call::<AccessList>(input, |this, answer, cx| {
            this.list.take(answer);
            this.leave_out(cx);
        });
    }
    /// Who has access already is not offered again.
    fn leave_out(&mut self, cx: &mut Context<Self>) {
        let Some(list) = self.list.ready() else {
            return;
        };
        let given = list.entries.iter().map(|one| subject_of(&one.subject).id);
        let ids: Vec<_> = given.chain([list.owner.id.clone()]).collect();
        self.people.update(cx, |people, _| people.leave_out(ids));
    }
    fn heed<T>(&mut self, answer: Result<T, CallError>, cx: &mut Context<Self>) -> Option<T> {
        self.busy = false;
        match answer {
            Ok(answer) => {
                self.problem = None;
                cx.emit(SharingSaid::Changed);
                Some(answer)
            }
            Err(error) => {
                self.problem = Some(cx.problem(&error));
                None
            }
        }
    }

    fn update(&mut self, input: CalendarUpdateInput, window: &Window, cx: &mut Context<Self>) {
        self.busy = true;
        let input = CalendarUpdateInput {
            calendar: self.calendar.id.clone(),
            expected_version: self.calendar.version,
            ..input
        };
        cx.call_in::<CalendarUpdate>(window, input, |this, answer, _, cx| {
            if let Some(calendar) = this.heed(answer, cx) {
                this.calendar = calendar;
            }
        });
    }
    fn rename(&mut self, window: &Window, cx: &mut Context<Self>) {
        let name = self.name.read(cx).value().trim().to_owned();
        if name.is_empty() || name == self.calendar.name {
            return;
        }
        let input = CalendarUpdateInput {
            name: Some(name),
            ..Default::default()
        };
        self.update(input, window, cx);
    }

    /// Shares with everyone who was chosen, one after the other: the server takes one at a time.
    fn share(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let subjects: Vec<_> = self
            .people
            .read(cx)
            .chosen()
            .iter()
            .map(|one| Subject {
                id: one.id.clone(),
                kind: if one.kind == "group" { "group" } else { "user" }.into(),
            })
            .collect();
        if subjects.is_empty() || self.busy {
            return;
        }
        self.busy = true;
        let (calendar, level) = (self.calendar.id.clone(), self.level.clone());
        crate::calls::work_in(
            cx,
            window,
            move |api| {
                let mut last = None;
                for subject in subjects {
                    last = Some(api.call::<AccessShare>(&AccessShareInput {
                        calendar: calendar.clone(),
                        level: level.clone(),
                        subject,
                    })?);
                }
                Ok(last)
            },
            |this, answer, window, cx| {
                if this.heed(answer, cx).is_some() {
                    this.level = "freeBusy".into();
                    this.people
                        .update(cx, |people, cx| people.clear(window, cx));
                }
                this.read(cx);
            },
        );
    }
    fn give(&mut self, subject: Subject, level: String, window: &Window, cx: &mut Context<Self>) {
        self.busy = true;
        let input = AccessShareInput {
            calendar: self.calendar.id.clone(),
            level,
            subject,
        };
        cx.call_in::<AccessShare>(window, input, |this, answer, _, cx| {
            this.heed(answer, cx);
            this.read(cx);
        });
    }
    fn stop(&mut self, subject: Subject, window: &Window, cx: &mut Context<Self>) {
        self.busy = true;
        let input = AccessRemoveInput {
            calendar: self.calendar.id.clone(),
            subject,
        };
        cx.call_in::<AccessRemove>(window, input, |this, answer, _, cx| {
            this.heed(answer, cx);
            this.read(cx);
        });
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let this = cx.entity();
        confirm(
            cx.text_with(
                "calendar.deleteNamed",
                &[("name", self.calendar.name.as_str().into())],
            ),
            cx.text("calendar.deleteLead"),
            cx.text("calendar.delete"),
            true,
            move |window, cx| {
                this.update(cx, |this, cx| {
                    let input = CalendarDeleteInput {
                        calendar: this.calendar.id.clone(),
                    };
                    cx.call_in::<CalendarDelete>(window, input, |this, answer, window, cx| {
                        if this.heed(answer, cx).is_some() {
                            cx.emit(SharingSaid::Deleted);
                            window.close_dialog(cx);
                        }
                    });
                });
            },
            window,
            cx,
        );
    }

    fn import(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        files::choose(false, window, cx, |this, paths, window, cx| {
            this.take_file(paths, window, cx);
        });
    }
    /// Reads the events of a file into the calendar.
    fn take_file(&mut self, paths: Vec<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        let calendar = self.calendar.id.clone();
        self.note = None;
        import_files(calendar, paths, window, cx, |this, answer, cx| {
            match answer {
                Ok(text) => this.note = Some(text),
                Err(text) => this.problem = Some(text),
            }
            cx.emit(SharingSaid::Changed);
        });
    }
    fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = EventExportInput {
            calendar: self.calendar.id.clone(),
        };
        self.note = None;
        cx.call_in::<EventExport>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => {
                let name = format!("{}.ics", this.calendar.name);
                files::place(&name, window, cx, move |this, path, _, cx| {
                    match std::fs::write(&path, &answer.ics) {
                        Ok(()) => {
                            let given = [("count", answer.events.into())];
                            this.note = Some(cx.text_with("calendar.ics.exported", &given));
                        }
                        Err(_) => this.problem = Some(cx.text("calendar.ics.notWritten")),
                    }
                    cx.notify();
                });
            }
            Err(error) => this.problem = Some(cx.problem(&error)),
        });
    }

    fn draw_look(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let changed = self.name.read(cx).value().trim() != self.calendar.name;
        let colors: Vec<_> = COLORS
            .iter()
            .map(|hex| {
                let ground = color(hex);
                let on = self.calendar.color.eq_ignore_ascii_case(hex);
                div()
                    .id(SharedString::from(*hex))
                    .role(Role::RadioButton)
                    .aria_label(*hex)
                    .relative()
                    .size(px(24.))
                    .rounded_full()
                    .cursor_pointer()
                    .bg(ground)
                    .hover(|dot| dot.border_2().border_color(paint.outline))
                    .when(on, |dot| {
                        dot.flex()
                            .items_center()
                            .justify_center()
                            .child(symbol("check").size(px(15.)).text_color(ink_on(ground)))
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let input = CalendarUpdateInput {
                            color: Some((*hex).into()),
                            ..Default::default()
                        };
                        this.update(input, window, cx);
                    }))
                    .named(format!("color {hex}"))
            })
            .collect();
        column()
            .gap(px(12.))
            .child(field(
                cx.text("calendar.calendarName"),
                row()
                    .gap(px(8.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .child(Input::new(&self.name))
                            .named("calendar-name"),
                    )
                    .children(changed.then(|| {
                        Button::new("rename")
                            .primary()
                            .loading(self.busy)
                            .label(cx.text("calendar.save"))
                            .on_click(cx.listener(|this, _, window, cx| this.rename(window, cx)))
                            .named("rename")
                    })),
                cx,
            ))
            .child(row().flex_wrap().gap(px(8.)).children(colors))
    }

    fn level_choice(
        &self,
        id: SharedString,
        label: SharedString,
        chosen: &String,
        choose: impl Fn(&mut Self, String, &mut Window, &mut Context<Self>) + Clone + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        let options = LEVELS.map(|level| {
            let text = cx.text(&format!("calendar.level.{level}"));
            (level.to_owned(), text)
        });
        choice(
            id,
            label,
            options.into(),
            chosen,
            !self.busy,
            move |value, window, cx| {
                let choose = choose.clone();
                this.update(cx, |this, cx| choose(this, value, window, cx));
            },
        )
        .into_any_element()
    }

    fn draw_people(&self, cx: &mut Context<Self>) -> Div {
        let chosen = !self.people.read(cx).chosen().is_empty();
        let adding = chosen.then(|| {
            let level = self.level_choice(
                "level".into(),
                cx.text("calendar.permission"),
                &self.level,
                |this, level, _, cx| {
                    this.level = level;
                    cx.notify();
                },
                cx,
            );
            row().justify_between().gap(px(8.)).child(level).child(
                Button::new("share")
                    .primary()
                    .small()
                    .loading(self.busy)
                    .label(cx.text("calendar.share"))
                    .on_click(cx.listener(|this, _, window, cx| this.share(window, cx)))
                    .named("share"),
            )
        });
        let list = match &self.list {
            Loaded::Waiting => waiting_rows(2).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(list) => {
                let list = list.clone();
                let owner = list.owner.name.clone().unwrap_or(list.owner.id.clone());
                let rows: Vec<_> = list
                    .entries
                    .iter()
                    .enumerate()
                    .map(|(at, entry)| {
                        self.draw_entry(
                            at,
                            &subject_of(&entry.subject),
                            entry.name.as_ref(),
                            &entry.level,
                            cx,
                        )
                    })
                    .collect();
                column()
                    .max_h(px(220.))
                    .gap(px(4.))
                    .child(
                        row()
                            .gap(px(10.))
                            .py(px(4.))
                            .child(person(
                                &list.owner.id,
                                owner.clone(),
                                list.owner.picture.clone(),
                                28.,
                                cx,
                            ))
                            .child(div().flex_1().truncate().child(owner))
                            .child(quiet(cx.text("calendar.owner"), cx)),
                    )
                    .children(rows)
                    .overflow_y_scrollbar()
                    .into_any_element()
            }
        };
        column()
            .gap(px(10.))
            .child(
                row()
                    .justify_between()
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(cx.text("calendar.sharedWith")),
                    )
                    .children(self.draw_audiences(cx)),
            )
            .child(
                div()
                    .relative()
                    .child(self.people.clone())
                    .named("share-with"),
            )
            .children(adding)
            .child(list)
    }

    /// The groups of recipients the organization keeps: chosen, they see free and busy, and more once that is given.
    fn draw_audiences(&self, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let given: Vec<_> = self
            .list
            .ready()?
            .entries
            .iter()
            .map(|one| subject_of(&one.subject))
            .filter(|subject| subject.kind == AUDIENCE)
            .map(|subject| subject.id)
            .collect();
        let free = self.audiences.iter().filter(|one| !given.contains(&one.id));
        let free: Vec<_> = free.cloned().collect();
        if free.is_empty() {
            return None;
        }
        let this = cx.entity();
        Some(
            div().relative().named("audiences").child(
                Button::new("audiences")
                    .ghost()
                    .small()
                    .icon(symbol("group"))
                    .label(cx.text("calendar.addAudience"))
                    .disabled(self.busy)
                    .dropdown_menu(move |menu, _, _| {
                        free.iter().fold(menu, |menu, one| {
                            let (this, id) = (this.clone(), one.id.clone());
                            menu.item(PopupMenuItem::new(one.name.clone()).on_click(
                                move |_, window, cx| {
                                    let subject = Subject {
                                        id: id.clone(),
                                        kind: AUDIENCE.into(),
                                    };
                                    this.update(cx, |this, cx| {
                                        this.give(subject, "freeBusy".into(), window, cx);
                                    });
                                },
                            ))
                        })
                    }),
            ),
        )
    }

    fn draw_entry(
        &self,
        at: usize,
        subject: &Subject,
        name: Option<&String>,
        level: &String,
        cx: &mut Context<Self>,
    ) -> Div {
        let name = name.cloned().unwrap_or_else(|| subject.id.clone());
        let face = if subject.kind == "user" {
            person(&subject.id, name.clone(), None, 28., cx).into_any_element()
        } else {
            row()
                .size(px(28.))
                .justify_center()
                .child(symbol("group").size(px(20.)))
                .into_any_element()
        };
        let given = subject.clone();
        let levels = self.level_choice(
            format!("level {name}").into(),
            cx.text_with("calendar.levelFor", &[("name", name.as_str().into())]),
            level,
            move |this, level, window, cx| this.give(given.clone(), level, window, cx),
            cx,
        );
        let stop = cx.text_with("calendar.stopSharing", &[("name", name.as_str().into())]);
        let gone = subject.clone();
        row()
            .relative()
            .gap(px(10.))
            .py(px(4.))
            .child(face)
            .child(div().flex_1().min_w_0().truncate().child(name.clone()))
            .child(levels)
            .child(
                icon_button(SharedString::from(format!("stop {at}")), "close", stop)
                    .small()
                    .disabled(self.busy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.stop(gone.clone(), window, cx);
                    }))
                    .named(format!("stop {name}")),
            )
            .named(format!("shared {name}"))
    }
}

fn subject_of(value: &serde_json::Value) -> Subject {
    alike(value)
}

/// Reads files of events into a calendar, and answers with a sentence that says what came of it, or what went wrong.
pub fn import_files<V: 'static>(
    calendar: String,
    paths: Vec<PathBuf>,
    window: &Window,
    cx: &mut Context<V>,
    then: impl FnOnce(&mut V, Result<SharedString, SharedString>, &mut Context<V>) + 'static,
) {
    crate::calls::work_in(
        cx,
        window,
        move |api| {
            let (mut created, mut updated, mut different) = (0i64, 0i64, 0i64);
            for path in paths {
                let ics = std::fs::read_to_string(&path).map_err(|_| None)?;
                let input = EventImportInput {
                    calendar: Some(calendar.clone()),
                    ics,
                };
                let answer = api.call::<EventImport>(&input).map_err(Some)?;
                created += answer.created.len() as i64;
                updated += answer.updated.len() as i64;
                different += answer.differences.len() as i64;
            }
            Ok((created, updated, different))
        },
        |this, answer: Result<_, Option<CallError>>, _, cx| {
            let said = match answer {
                Ok((created, updated, different)) => Ok(cx.text_with(
                    "calendar.ics.imported",
                    &[
                        ("created", created.into()),
                        ("updated", updated.into()),
                        ("different", different.into()),
                    ],
                )),
                Err(Some(error)) => Err(cx.problem(&error)),
                Err(None) => Err(cx.text("calendar.ics.notRead")),
            };
            then(this, said, cx);
        },
    );
}

impl Render for Sharing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let organization = organization_choice(
            &self.calendar.organization,
            !self.busy,
            |this: &mut Self, value, window, cx| {
                let input = CalendarUpdateInput {
                    organization: Some(value),
                    ..Default::default()
                };
                this.update(input, window, cx);
            },
            cx,
        );
        let mine = self.calendar.owner.id == Workspace::of(cx).me.user.id;
        let act =
            |name: &'static str, icon: &str, id: &str| crate::words::offer(name, icon, cx.text(id));
        let files = row()
            .flex_wrap()
            .gap(px(8.))
            .child(
                act("import", "upload", "calendar.ics.import")
                    .on_click(cx.listener(|this, _, window, cx| this.import(window, cx)))
                    .named("import"),
            )
            .child(
                act("export", "download", "calendar.ics.export")
                    .on_click(cx.listener(|this, _, window, cx| this.export(window, cx)))
                    .named("export"),
            )
            .children((mine && !self.calendar.primary).then(|| {
                act("delete-calendar", "delete", "calendar.deleteCalendar")
                    .on_click(cx.listener(|this, _, window, cx| this.delete(window, cx)))
                    .named("delete-calendar")
            }));
        let note = self.note.clone().map(|text| {
            div()
                .relative()
                .child(quiet(text, cx))
                .named("calendar-note")
        });
        column()
            .id("sharing")
            .relative()
            .gap(px(18.))
            .child(self.draw_look(cx))
            .children(problem_text(self.problem.as_ref(), cx))
            .child(self.draw_people(cx))
            .child(field(
                cx.text("calendar.organizationAccess"),
                organization,
                cx,
            ))
            .child(files)
            .children(note)
            .named("sharing")
    }
}
