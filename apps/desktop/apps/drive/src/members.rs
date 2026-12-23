//! A shared drive: who is in it with which role, its storage and limits, and its settings. The page's `TeamDrive.tsx`.
//! Its rules for asking and publishing are in `governance.rs`.

use crate::{
    Drive,
    details::section,
    file::File,
    governance::{Governance, Saved},
};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, IntoElement, Render, SharedString, Window,
    div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
};
use ows_api::{
    drive::{
        DriveGet, DriveGetInput, DriveMemberAdd, DriveMemberAddInput, DriveMemberRemove,
        DriveMemberRemoveInput, DriveMemberUpdate, DriveMemberUpdateInput, DriveServiceaccountList,
        DriveServiceaccountListInput, DriveStorageGet, DriveStorageGetInput,
        DriveStorageGetOutput as Storage, DriveUpdate, DriveUpdateInput,
        access_request::DecidedBy as Service,
        drive_get::{Drive as Known, Member},
        drive_update::Settings,
    },
    organization::{MemberList, MemberListInput, member_list::Member as Colleague},
};
use ows_client::CallError;
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Words, Workspace,
    fields::{Offer, hint, panel, problem, select, tick},
    parts::{chip, column, quiet, row, symbol, waiting},
    people::person,
    when,
};

pub const ROLES: [&str; 5] = [
    "viewer",
    "commenter",
    "contributor",
    "contentManager",
    "manager",
];
const SETTINGS: [&str; 4] = [
    "allowGuests",
    "allowNonMembers",
    "allowViewerCopies",
    "creatorsManage",
];

#[derive(Clone, Copy, PartialEq)]
enum Part {
    Members,
    Settings,
}

struct Managing {
    drive: Entity<Drive>,
    id: String,
    known: Loaded<Known>,
    colleagues: Vec<Colleague>,
    services: Vec<Service>,
    storage: Option<Storage>,
    governance: Option<Entity<Governance>>,
    part: Part,
    /// Who is to be added, and with which role.
    who: String,
    role: String,
    busy: bool,
    said: Option<SharedString>,
    /// What went wrong, and whether someone else changed the drive meanwhile.
    problem: Option<(SharedString, bool)>,
}

impl Drive {
    /// The members of a shared drive, or its settings, in a dialog.
    pub fn manage(&self, drive: &File, window: &mut Window, cx: &mut Context<Self>) {
        let (view, id, name) = (cx.entity(), drive.id.clone(), drive.name.clone());
        let view = cx.new(|cx| Managing::new(view, id, cx));
        panel(
            move |cx| {
                let name = name.as_str();
                cx.text_with("drive.teamDrives.manageNamed", &[("name", name.into())])
            },
            560.,
            view,
            window,
            cx,
        );
    }
}

impl Managing {
    fn new(drive: Entity<Drive>, id: String, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            drive,
            id,
            known: Loaded::Waiting,
            colleagues: vec![],
            services: vec![],
            storage: None,
            governance: None,
            part: Part::Members,
            who: String::new(),
            role: "viewer".to_owned(),
            busy: false,
            said: None,
            problem: None,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let id = self.id.clone();
        let input = DriveGetInput { id: id.clone() };
        cx.read::<DriveGet>(&id, input, |this, answer, cx| {
            this.known.take(answer);
            if this.may_manage() && this.colleagues.is_empty() {
                this.read_candidates(cx);
            }
        });
        self.count(cx);
    }
    /// What the drive holds against what it may hold; its members count too.
    fn count(&mut self, cx: &mut Context<Self>) {
        let id = self.id.clone();
        let input = DriveStorageGetInput { id: id.clone() };
        cx.read::<DriveStorageGet>(&id, input, |this, answer, _| this.storage = answer.ok());
    }
    /// Who can be added: only a manager is told.
    fn read_candidates(&mut self, cx: &mut Context<Self>) {
        cx.read::<MemberList>(
            "",
            MemberListInput::default(),
            |this, answer, cx| match answer {
                Ok(all) => this.colleagues = all,
                Err(error) => this.problem = Some((cx.problem(&error), false)),
            },
        );
        let id = self.id.clone();
        let input = DriveServiceaccountListInput { id: id.clone() };
        cx.read::<DriveServiceaccountList>(&id, input, |this, answer, _| {
            this.services = answer.map(|all| all.accounts).unwrap_or_default();
        });
    }
    fn may_manage(&self) -> bool {
        self.known
            .ready()
            .is_some_and(|drive| drive.role.as_deref() == Some("manager"))
    }
    fn members(&self) -> &[Member] {
        self.known
            .ready()
            .and_then(|drive| drive.members.as_deref())
            .unwrap_or_default()
    }

    fn begin(&mut self, cx: &mut Context<Self>) {
        (self.busy, self.said, self.problem) = (true, None, None);
        cx.notify();
    }
    /// Takes the drive as it is after a change, or why there was none.
    fn done(&mut self, answer: Answer<Known>, said: &str, cx: &mut Context<Self>) {
        self.busy = false;
        match answer {
            Ok(drive) => {
                // The rules are saved against the same version as the settings.
                let version = drive.settings_version;
                if let Some(rules) = &self.governance {
                    rules.update(cx, |rules, _| rules.version = version);
                }
                self.known = Loaded::Ready(drive);
                self.said = Some(cx.text(said));
                self.who.clear();
                self.count(cx);
                self.drive.update(cx, |drive, cx| drive.read(cx));
            }
            Err(error) => self.fail(&error, cx),
        }
        cx.notify();
    }
    fn fail(&mut self, error: &CallError, cx: &mut Context<Self>) {
        self.busy = false;
        self.problem = Some((cx.problem(error), error.code() == "conflict"));
    }

    fn add(&mut self, cx: &mut Context<Self>) {
        self.begin(cx);
        let input = DriveMemberAddInput {
            id: self.id.clone(),
            user_id: self.who.clone(),
            role: self.role.clone(),
        };
        cx.call::<DriveMemberAdd>(input, |this, answer, cx| {
            this.done(answer, "drive.teamDrives.memberAdded", cx);
        });
    }
    /// Gives a member another role, or `remove`s them. Whoever takes the management from themselves has no more to do
    /// here.
    fn set_role(
        &mut self,
        user_id: String,
        role: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.begin(cx);
        let (id, mine) = (
            self.id.clone(),
            Workspace::of(cx).me.user.id == user_id && role != "manager",
        );
        if role == "remove" {
            let input = DriveMemberRemoveInput { id, user_id };
            return cx.call_in::<DriveMemberRemove>(
                window,
                input,
                move |this, answer, window, cx| match answer {
                    Ok(_) if mine => {
                        window.close_dialog(cx);
                        this.drive.update(cx, |drive, cx| drive.read(cx));
                    }
                    Ok(_) => {
                        let id = this.id.clone();
                        cx.call::<DriveGet>(DriveGetInput { id }, |this, answer, cx| {
                            this.done(answer, "drive.teamDrives.memberRemoved", cx);
                        });
                    }
                    Err(error) => this.fail(&error, cx),
                },
            );
        }
        let input = DriveMemberUpdateInput { id, user_id, role };
        cx.call_in::<DriveMemberUpdate>(window, input, move |this, answer, window, cx| {
            if answer.is_ok() && mine {
                window.close_dialog(cx);
            }
            this.done(answer, "drive.teamDrives.roleSaved", cx);
        });
    }

    fn set(&mut self, key: &str, on: bool, cx: &mut Context<Self>) {
        let Some(version) = self.known.ready().map(|drive| drive.settings_version) else {
            return;
        };
        self.begin(cx);
        let mut settings = Settings::default();
        *match key {
            "allowGuests" => &mut settings.allow_guests,
            "allowNonMembers" => &mut settings.allow_non_members,
            "allowViewerCopies" => &mut settings.allow_viewer_copies,
            _ => &mut settings.creators_manage,
        } = Some(on);
        let input = DriveUpdateInput {
            id: self.id.clone(),
            settings: Some(settings),
            expected_version: Some(version),
            ..Default::default()
        };
        cx.call::<DriveUpdate>(input, |this, answer, cx| {
            this.done(answer, "drive.teamDrives.settingsSaved", cx);
        });
    }

    fn turn_to(&mut self, part: Part, cx: &mut Context<Self>) {
        (self.part, self.said, self.problem) = (part, None, None);
        if part == Part::Settings && self.governance.is_none() && self.may_manage() {
            let (id, drive) = (self.id.clone(), self.drive.clone());
            let rules = cx.new(|cx| Governance::new(id, drive, cx));
            cx.subscribe(&rules, |this, _, _: &Saved, cx| this.read(cx))
                .detach();
            self.governance = Some(rules);
        }
        cx.notify();
    }

    fn draw_member(&self, member: &Member, cx: &mut Context<Self>) -> Div {
        let colleague = self
            .colleagues
            .iter()
            .find(|one| one.user_id == member.user_id);
        let name = member
            .name
            .clone()
            .or_else(|| colleague.map(|one| one.name.clone()))
            .unwrap_or_else(|| member.user_id.clone());
        let service = member.kind.as_deref() == Some("service");
        let email = colleague.and_then(|one| one.email.clone());
        let me = Workspace::of(cx).me.user.id == member.user_id;
        let paint = cx.paint();
        let role: AnyElement = if self.may_manage() {
            let mut offers = roles(cx);
            offers.push(Offer::new(
                "remove",
                cx.text("drive.teamDrives.removeAccess"),
            ));
            let (view, id) = (cx.entity(), member.user_id.clone());
            select(
                format!("role {name}"),
                &member.role,
                offers,
                self.busy,
                move |role, window, cx| {
                    view.update(cx, |this, cx| this.set_role(id.clone(), role, window, cx));
                },
            )
            .into_any_element()
        } else {
            quiet(cx.text(&format!("drive.role.{}", member.role)), cx)
                .flex_none()
                .into_any_element()
        };
        row()
            .gap(px(10.))
            .py(px(6.))
            .child(if service {
                symbol("smart_toy").size(px(24.)).into_any_element()
            } else {
                person(&member.user_id, name.clone(), None, 28., cx).into_any_element()
            })
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .gap(px(6.))
                            .child(div().min_w_0().truncate().child(name))
                            .when(me, |row| row.child(quiet(cx.text("drive.share.you"), cx))),
                    )
                    .children(email.map(|email| hint(email, cx))),
            )
            .when(service, |row| {
                row.child(chip(
                    cx.text("drive.teamDrives.serviceAccount"),
                    paint.surface_container_high,
                    paint.on_surface,
                ))
            })
            .child(role)
    }

    fn draw_members(&self, cx: &mut Context<Self>) -> Div {
        let members = self.members().to_vec();
        let part = column()
            .gap(px(4.))
            .when(members.is_empty(), |part| {
                part.child(quiet(cx.text("drive.teamDrives.noMembers"), cx))
            })
            .children(
                members
                    .iter()
                    .map(|member| self.draw_member(member, cx))
                    .collect::<Vec<_>>(),
            );
        let Some(drive) = self.known.ready().filter(|_| self.may_manage()) else {
            return part;
        };
        let is_in = |id: &str| members.iter().any(|member| member.user_id == id);
        let mut offers: Vec<Offer> = self
            .colleagues
            .iter()
            .filter(|one| {
                one.state == "active"
                    && (drive.settings.allow_guests || one.role != "guest")
                    && !is_in(&one.user_id)
            })
            .map(|one| Offer::new(&*one.user_id, one.name.clone()))
            .collect();
        offers.extend(
            self.services
                .iter()
                .filter(|one| !is_in(&one.id))
                .map(|one| {
                    let name = one.name.as_str();
                    let text = cx.text_with(
                        "drive.teamDrives.serviceAccountOption",
                        &[("name", name.into())],
                    );
                    Offer::new(&*one.id, text)
                }),
        );
        if offers.is_empty() {
            return part;
        }
        offers.insert(
            0,
            Offer::new("", cx.text("drive.teamDrives.choosePerson")).allowed(false),
        );
        let (chosen, given) = (cx.entity(), cx.entity());
        part.child(
            row()
                .gap(px(8.))
                .pt(px(12.))
                .child(select(
                    "new-member",
                    &self.who,
                    offers,
                    self.busy,
                    move |who, _, cx| {
                        chosen.update(cx, |this, cx| {
                            this.who = who;
                            cx.notify();
                        });
                    },
                ))
                .child(select(
                    "new-member-role",
                    &self.role,
                    roles(cx),
                    self.busy,
                    move |role, _, cx| {
                        given.update(cx, |this, cx| {
                            this.role = role;
                            cx.notify();
                        });
                    },
                ))
                .child(div().flex_1())
                .child(
                    Button::new("add-member")
                        .primary()
                        .small()
                        .label(cx.text("drive.teamDrives.addMember"))
                        .disabled(self.busy || self.who.is_empty())
                        .on_click(cx.listener(|this, _, _, cx| this.add(cx)))
                        .named("add-member"),
                ),
        )
    }

    fn draw_storage(&self, cx: &App) -> Option<Div> {
        let storage = self.storage.as_ref()?;
        let used = when::size(storage.used_bytes);
        let used = match storage.limit_bytes {
            Some(limit) => cx.text_with(
                "drive.teamDrives.storageOfLimit",
                &[("used", used.into()), ("limit", when::size(limit).into())],
            ),
            None => cx.text_with(
                "drive.teamDrives.storageUnlimited",
                &[("used", used.into())],
            ),
        };
        let of = |have: i64, most: i64| -> SharedString { format!("{have} / {most}").into() };
        let lines = [
            ("drive.teamDrives.storageUsed", used),
            (
                "drive.teamDrives.itemsLimit",
                of(storage.item_count, storage.max_items),
            ),
            (
                "drive.teamDrives.depthLimit",
                of(storage.current_max_depth, storage.max_depth),
            ),
            (
                "drive.teamDrives.membersLimit",
                of(storage.member_count, storage.max_members),
            ),
        ];
        let alert = match storage.status.as_str() {
            "warning" => Some("drive.teamDrives.quotaAlert.warning"),
            "critical" => Some("drive.teamDrives.quotaAlert.critical"),
            "exceeded" => Some("drive.teamDrives.quotaAlert.exceeded"),
            _ => None,
        };
        Some(
            section(cx.text("drive.teamDrives.storageAndLimits"), cx)
                .children(alert.map(|alert| problem(cx.text(alert), cx)))
                .children(lines.into_iter().map(|(label, value)| {
                    row()
                        .child(quiet(cx.text(label), cx).flex_1())
                        .child(div().child(value))
                })),
        )
    }

    fn draw_settings(&self, drive: &Known, cx: &mut Context<Self>) -> Div {
        let (locks, settings) = (&drive.locks, &drive.settings);
        column()
            .gap(px(16.))
            .children(self.draw_storage(cx))
            .child(
                section(cx.text("drive.teamDrives.driveSettings"), cx).children(
                    SETTINGS.into_iter().map(|key| {
                        let (on, lock) = match key {
                            "allowGuests" => (settings.allow_guests, &locks.allow_guests),
                            "allowNonMembers" => {
                                (settings.allow_non_members, &locks.allow_non_members)
                            }
                            "allowViewerCopies" => {
                                (settings.allow_viewer_copies, &locks.allow_viewer_copies)
                            }
                            _ => (settings.creators_manage, &locks.creators_manage),
                        };
                        let view = cx.entity();
                        let locked = lock.is_some() || !self.may_manage();
                        column()
                            .child(tick(
                                key,
                                cx.text(&format!("drive.teamDrives.{key}")),
                                on,
                                locked || self.busy,
                                move |on, _, cx| view.update(cx, |this, cx| this.set(key, on, cx)),
                            ))
                            .children(
                                lock.as_ref()
                                    .map(|lock| hint(lock.reason.clone(), cx).pl(px(24.))),
                            )
                    }),
                ),
            )
            .children(self.governance.clone())
    }

    fn draw_tab(&self, part: Part, cx: &mut Context<Self>) -> impl IntoElement {
        let (name, text) = match part {
            Part::Members => ("members", "drive.teamDrives.members"),
            Part::Settings => ("drive-settings", "drive.teamDrives.driveSettings"),
        };
        Button::new(name)
            .small()
            .map(|button| {
                if self.part == part {
                    button.primary()
                } else {
                    button.outline()
                }
            })
            .label(cx.text(text))
            .on_click(cx.listener(move |this, _, _, cx| this.turn_to(part, cx)))
            .named(name)
    }
}

pub fn roles(cx: &App) -> Vec<Offer> {
    ROLES
        .into_iter()
        .map(|role| Offer::new(role, cx.text(&format!("drive.role.{role}"))))
        .collect()
}

impl Render for Managing {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = row()
            .gap(px(8.))
            .child(self.draw_tab(Part::Members, cx))
            .child(self.draw_tab(Part::Settings, cx));
        let body: AnyElement = match &self.known {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => problem(cx.problem(error), cx).into_any_element(),
            Loaded::Ready(drive) => match self.part {
                Part::Members => self.draw_members(cx).into_any_element(),
                Part::Settings => self.draw_settings(&drive.clone(), cx).into_any_element(),
            },
        };
        column()
            .gap(px(12.))
            .child(tabs)
            .children(self.said.clone().map(|said| hint(said, cx)))
            .children(self.problem.clone().map(|(text, changed)| {
                column()
                    .gap(px(6.))
                    .child(problem(text, cx))
                    .when(changed, |part| {
                        part.child(
                            row().child(
                                Button::new("reload")
                                    .outline()
                                    .small()
                                    .label(cx.text("drive.teamDrives.reload"))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.problem = None;
                                        this.read(cx);
                                    }))
                                    .named("reload"),
                            ),
                        )
                    })
            }))
            .child(body)
            .child(
                row().justify_end().pt(px(8.)).child(
                    Button::new("done")
                        .primary()
                        .label(cx.text("drive.teamDrives.done"))
                        .on_click(|_, window, cx| window.close_dialog(cx))
                        .named("done"),
                ),
            )
    }
}
