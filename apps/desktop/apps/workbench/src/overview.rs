//! The overview: which days are looked at, what every part of it holds, and where each card stands.

use crate::{
    activity::{self, Bucket, Kind, Mine, Record, State},
    data::{Data, Part, Reader},
    file::File,
    history::Feed,
    metrics::Panel,
    period::{Period, Range, add, earliest},
    search::Found,
    tasks::NewTask,
};
use gpui::{
    App, AppContext, Context, Div, Entity, FocusHandle, IntoElement, KeyDownEvent, Pixels, Render,
    ScrollHandle, Subscription, Window, canvas, div, point, prelude::*, px,
};
use gpui_component::{
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
    scroll::ScrollableElement,
};
use jiff::civil::Date;
use ows_api::{
    drive::{PolicyCreationGet, PolicyCreationGetOutput},
    organization::GroupCreation,
    projects::IdentityMe,
};
use ows_client::Api;
use ows_ui::{
    Answer, Calls, Loaded, Named, News, Route, When, Words, Workspace, open,
    parts::{column, quiet, row, symbol},
};
use std::{
    cell::Cell,
    collections::{HashMap, HashSet},
    rc::Rc,
    time::Duration,
};

/// How long changes gather before what they touch is read again. A document being typed in changes every second.
const GATHER: Duration = Duration::from_secs(2);

/// What follows from the answers: worked out when one of them comes, and drawn as often as the window is.
#[derive(Default)]
pub struct Worked {
    /// What happened in the period, the latest first.
    pub records: Vec<Record>,
    pub days: Vec<Bucket>,
    /// The person's to-dos.
    pub mine: Vec<Mine>,
    /// The projects by what happened last with them, each with those records.
    pub projects: Vec<(usize, Vec<usize>)>,
}

pub struct Overview {
    pub(crate) focus: FocusHandle,
    scroll: ScrollHandle,
    /// How far down the history begins, to come to it from a project.
    history_top: Rc<Cell<Pixels>>,
    pub(crate) period: Period,
    pub(crate) range: Range,
    /// How many days the organization keeps what was done.
    pub(crate) kept_days: i64,
    pub(crate) data: Data,
    pub(crate) worked: Worked,
    /// The round of reading that counts: answers to one before it come too late.
    round: usize,
    reading: HashSet<Part>,
    stale: HashSet<Part>,
    pub(crate) policy: Option<PolicyCreationGetOutput>,
    pub(crate) may_group: bool,
    pub(crate) may_project: bool,

    /// The to-dos of the period that stand one way, instead of everything that waits.
    pub(crate) state: Option<State>,
    pub(crate) only: Option<Kind>,
    pub(crate) pending_limit: usize,
    pub(crate) task: Option<NewTask>,
    pub(crate) day: Option<Date>,
    pub(crate) agenda_limit: usize,
    pub(crate) project_limit: usize,
    pub(crate) channel: Option<Kind>,
    pub(crate) feed: Feed,
    pub(crate) panel: Option<Panel>,
    pub(crate) making: bool,

    pub(crate) query: Entity<InputState>,
    pub(crate) found: Found,
    pub(crate) secretary: Entity<InputState>,
    _heard: Vec<Subscription>,
}

impl Overview {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = |hint: &str, window: &mut Window, cx: &mut Context<Self>| {
            let hint = cx.text(hint);
            cx.new(|cx| InputState::new(window, cx).placeholder(hint))
        };
        let query = field("workbench.search", window, cx);
        let secretary = field("workbench.ask", window, cx);
        let hub = Workspace::hub(cx);
        let heard = vec![
            cx.subscribe(&hub, |this, _, news, cx| match news {
                News::Event(event) => {
                    let parts = this.parts(cx);
                    let touched = parts.into_iter().filter(|part| part.hears(&event.kind));
                    this.gather(touched.collect(), cx);
                }
                News::Reread => this.gather(this.parts(cx), cx),
                News::Online(_) | News::SignedOut => {}
            }),
            cx.subscribe(&query, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.look(cx);
                }
            }),
            cx.subscribe_in(
                &secretary,
                window,
                |this, _, event: &InputEvent, window, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.ask_secretary(window, cx);
                    }
                },
            ),
        ];
        let range = Range::new(cx.clock(), Period::default());
        let mut this = Self {
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            history_top: Rc::default(),
            period: Period::default(),
            range,
            kept_days: 30,
            data: Data::default(),
            worked: Worked::default(),
            round: 0,
            reading: HashSet::new(),
            stale: HashSet::new(),
            policy: None,
            may_group: false,
            may_project: false,
            state: None,
            only: None,
            pending_limit: 12,
            task: None,
            day: None,
            agenda_limit: 12,
            project_limit: 12,
            channel: None,
            feed: Feed::default(),
            panel: None,
            making: false,
            query,
            found: Found::default(),
            secretary,
            _heard: heard,
        };
        this.read_all(cx);
        this.read_rights(cx);
        // The day ends while the page stands open, and so does the time of something that is due.
        cx.spawn(async move |this, cx| {
            loop {
                let pause = cx.background_executor().timer(Duration::from_secs(60));
                pause.await;
                if this.update(cx, |this, cx| this.turn_page(cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        this
    }

    pub fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
        cx.notify();
    }

    fn turn_page(&mut self, cx: &mut Context<Self>) {
        let now = cx.clock().now();
        let time = now.timestamp().as_millisecond();
        let is_due = |one: &Mine| {
            one.state == State::Pending
                && one
                    .due
                    .is_some_and(|due| due > self.range.now && due <= time)
        };
        if now.date() != self.range.today || self.worked.mine.iter().any(is_due) {
            self.read_all(cx);
        }
    }

    /// Whether the organization has the app on.
    pub(crate) fn has(&self, module: &str, cx: &App) -> bool {
        Workspace::of(cx).has(module)
    }
    pub(crate) fn kinds(&self, cx: &App) -> Vec<Kind> {
        let mut kinds = Kind::ALL.to_vec();
        kinds.retain(|kind| self.has(kind.module(), cx));
        kinds
    }
    fn parts(&self, cx: &App) -> Vec<Part> {
        let mut parts = Part::ALL.to_vec();
        parts.retain(|part| self.has(part.module(), cx));
        parts
    }

    /// Reads everything anew, for the days as they are now.
    pub(crate) fn read_all(&mut self, cx: &mut Context<Self>) {
        self.round += 1;
        self.reading.clear();
        self.stale.clear();
        self.range = Range::new(cx.clock(), self.period);
        for part in self.parts(cx) {
            self.read(part, cx);
        }
        cx.notify();
    }

    pub(crate) fn choose_period(&mut self, period: Period, cx: &mut Context<Self>) {
        self.period = period;
        self.state = None;
        self.pending_limit = 12;
        self.feed = Feed::default();
        // What the last period had says nothing about this one.
        self.data.evidence = Loaded::Waiting;
        self.data.calendar = Loaded::Waiting;
        self.data.insights = Loaded::Waiting;
        self.data.approved = Loaded::Waiting;
        self.data.mail = Loaded::Waiting;
        debug_assert_eq!(
            Part::ALL.iter().filter(|part| part.is_of_period()).count(),
            5
        );
        self.read_all(cx);
        self.work_out(cx);
    }

    /// Notes what changed, and reads it once the changes have stopped coming for a moment.
    fn gather(&mut self, parts: Vec<Part>, cx: &mut Context<Self>) {
        let begun = !self.stale.is_empty();
        self.stale.extend(parts);
        if begun || self.stale.is_empty() {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(GATHER).await;
            let _ = this.update(cx, |this, cx| {
                this.range = Range::new(cx.clock(), this.period);
                for part in std::mem::take(&mut this.stale) {
                    this.read(part, cx);
                }
            });
        })
        .detach();
    }

    pub(crate) fn is_reading(&self) -> bool {
        !self.reading.is_empty()
    }

    fn read(&mut self, part: Part, cx: &mut Context<Self>) {
        let workspace = Workspace::of(cx);
        let sources = Kind::ALL
            .into_iter()
            .filter(|kind| kind.is_recorded() && workspace.has(kind.module()));
        let zone = cx.clock().zone.iana_name().unwrap_or("UTC").to_owned();
        let reader = Reader {
            range: self.range.clone(),
            zone,
            me: workspace.me.user.id.clone(),
            sources: sources.map(|kind| kind.id().to_owned()).collect(),
        };
        self.reading.insert(part);
        match part {
            Part::Evidence => self.ask(
                part,
                reader,
                Reader::evidence,
                |data| &mut data.evidence,
                cx,
            ),
            Part::Tasks => self.ask(part, reader, Reader::tasks, |data| &mut data.tasks, cx),
            Part::Calendar => self.ask(
                part,
                reader,
                Reader::calendar,
                |data| &mut data.calendar,
                cx,
            ),
            Part::Agenda => self.ask(part, reader, Reader::agenda, |data| &mut data.agenda, cx),
            Part::Insights => self.ask(
                part,
                reader,
                Reader::insights,
                |data| &mut data.insights,
                cx,
            ),
            Part::Approvals => self.ask(
                part,
                reader,
                Reader::approvals,
                |data| &mut data.approvals,
                cx,
            ),
            Part::Sent => self.ask(part, reader, Reader::sent, |data| &mut data.sent, cx),
            Part::Approved => self.ask(
                part,
                reader,
                Reader::approved,
                |data| &mut data.approved,
                cx,
            ),
            Part::Projects => self.ask(
                part,
                reader,
                Reader::projects,
                |data| &mut data.projects,
                cx,
            ),
            Part::Flows => self.ask(part, reader, Reader::flows, |data| &mut data.flows, cx),
            Part::Groups => self.ask(part, reader, Reader::groups, |data| &mut data.groups, cx),
            Part::Requests => self.ask(
                part,
                reader,
                Reader::requests,
                |data| &mut data.requests,
                cx,
            ),
            Part::Chat => self.ask(part, reader, Reader::chat, |data| &mut data.chat, cx),
            Part::Mail => self.ask(part, reader, Reader::mail, |data| &mut data.mail, cx),
            Part::Files => self.ask(part, reader, Reader::files, |data| &mut data.files, cx),
        }
    }
    fn ask<T: Send + 'static>(
        &mut self,
        part: Part,
        reader: Reader,
        work: fn(&Reader, &Api) -> Answer<T>,
        place: fn(&mut Data) -> &mut Loaded<T>,
        cx: &mut Context<Self>,
    ) {
        let round = self.round;
        cx.work(
            move |api| work(&reader, &api),
            move |this, answer, cx| {
                if this.round != round {
                    return;
                }
                this.reading.remove(&part);
                place(&mut this.data).take(answer);
                if part == Part::Evidence
                    && let Some(evidence) = this.data.evidence.ready()
                {
                    this.kept_days = evidence.retention_days;
                    if this.range.first() < earliest(this.range.today, this.kept_days) {
                        return this.choose_period(Period::Week, cx);
                    }
                }
                this.work_out(cx);
            },
        );
    }
    /// What the person may make here.
    fn read_rights(&mut self, cx: &mut Context<Self>) {
        if self.has("drive", cx) {
            cx.call::<PolicyCreationGet>(Default::default(), |this, answer, _| {
                this.policy = answer.ok();
            });
        }
        if self.has("organization", cx) {
            cx.call::<GroupCreation>(Default::default(), |this, answer, _| {
                this.may_group = answer.is_ok_and(|answer| answer.allowed);
            });
        }
        if self.has("projects", cx) {
            cx.call::<IdentityMe>(Default::default(), |this, answer, _| {
                this.may_project = answer.is_ok_and(|answer| answer.can_initiate_goal);
            });
        }
    }

    /// Puts together what was done from what the workspace recorded and from what each app has.
    fn work_out(&mut self, cx: &mut Context<Self>) {
        let mut records = vec![];
        let none: &[Record] = &[];
        let rooms = self.data.chat.ready().map_or(none, |rooms| rooms);
        if let Some(evidence) = self.data.evidence.ready() {
            let files = self.data.files.ready().map_or(&[][..], |files| files);
            let files: HashMap<&str, &File> =
                files.iter().map(|file| (file.id.as_str(), file)).collect();
            let tasks = self.data.tasks.ready().map_or(&[][..], |tasks| tasks);
            let tasks: HashMap<&str, _> =
                tasks.iter().map(|item| (item.id.as_str(), item)).collect();
            let rooms: HashMap<&str, _> = rooms
                .iter()
                .map(|room| (room.resource.as_str(), room))
                .collect();
            for fact in &evidence.facts {
                let Some(action) = known_action(&fact.action) else {
                    continue;
                };
                let id = ows_ui::route::encode(&fact.id);
                let record = match fact.source.as_str() {
                    "drive" => files.get(fact.id.as_str()).map(|file| Record {
                        kind: Some(Kind::Drive),
                        title: file.name.clone(),
                        link: file.link(),
                        file: Some(file.sort().to_owned()),
                        resource: format!("drive.file/{}", fact.id),
                        ..Default::default()
                    }),
                    "approvals" => fact.title.clone().map(|title| Record {
                        kind: Some(Kind::Approvals),
                        title,
                        link: format!("#/approvals/{id}"),
                        resource: format!("approvals.request/{}", fact.id),
                        ..Default::default()
                    }),
                    "tasks" => tasks.get(fact.id.as_str()).map(|item| Record {
                        kind: Some(Kind::Tasks),
                        title: item.title.clone(),
                        link: format!("#/tasks/item/{id}"),
                        resource: format!("todos.item/{}", fact.id),
                        ..Default::default()
                    }),
                    "chat" => {
                        let room = rooms.get(format!("chat.conversation/{}", fact.id).as_str());
                        room.map(|room| Record {
                            kind: Some(Kind::Chat),
                            title: room.title.clone(),
                            link: room.link.clone(),
                            resource: room.resource.clone(),
                            ..Default::default()
                        })
                    }
                    _ => None,
                };
                records.extend(record.map(|record| Record {
                    action,
                    at: fact.at,
                    ..record
                }));
            }
        }
        let calendar = self.data.calendar.ready().into_iter().flatten();
        records.extend(calendar.cloned());
        let mail = self.data.mail.ready().into_iter();
        records.extend(mail.flat_map(|mail| mail.records.iter().cloned()));
        let (records, days) = activity::by_day(&self.range, records);
        let mine = self.data.tasks.ready().map(|items| {
            let me = &Workspace::of(cx).me.user.id;
            activity::my_tasks(items, me, &self.range, cx.clock())
        });
        let all = self.data.projects.ready().map_or(&[][..], |all| all);
        let linked = activity::linked(all.iter().map(|one| &one.resources[..]), &records);
        let mut projects: Vec<_> = linked.into_iter().enumerate().collect();
        projects.sort_by_key(|(_, of)| of.first().copied().unwrap_or(usize::MAX));
        self.worked = Worked {
            records,
            days,
            mine: mine.unwrap_or_default(),
            projects,
        };
        self.found_names(cx);
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key != "escape" {
            return;
        }
        if self.panel.take().is_some() || self.task.take().is_some() {
            self.focus.focus(window, cx);
        } else if !self.query.read(cx).value().is_empty() {
            self.query
                .update(cx, |query, cx| query.set_value("", window, cx));
            self.look(cx);
        } else {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn draw_board(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let kinds = self.kinds(cx);
        let has = |module: &str| Workspace::of(cx).has(module);
        let (tasks, approvals, calendar) = (has("todos"), has("approvals"), has("calendar"));
        let (drive, projects, flows) = (has("drive"), has("projects"), has("automation"));
        let (mail, chat, groups) = (has("mail"), has("chat"), has("organization"));
        let copilot = has("copilot");
        let main = column()
            .gap(px(16.))
            .min_w_0()
            .when(tasks || approvals, |main| main.child(self.draw_pending(cx)))
            .when(drive, |main| main.child(self.draw_files(window, cx)))
            .when(projects, |main| main.child(self.draw_projects(cx)))
            .when(approvals || flows, |main| {
                main.child(self.draw_processes(cx))
            })
            .when(!kinds.is_empty(), |main| main.child(self.draw_history(cx)))
            .when(copilot, |main| main.child(self.draw_secretary(cx)));
        let side = column()
            .gap(px(16.))
            .min_w_0()
            .when(tasks, |side| side.child(self.draw_states(cx)))
            .when(calendar, |side| side.child(self.draw_week(cx)))
            .when(mail || chat, |side| side.child(self.draw_inbox(cx)))
            .when(calendar, |side| side.children(self.draw_time(cx)))
            .when(groups, |side| side.child(self.draw_groups(cx)));
        if window.viewport_size().width < px(940.) {
            column().gap(px(16.)).child(main).child(side)
        } else {
            let third = gpui::relative(0.34);
            row()
                .items_start()
                .gap(px(16.))
                .child(main.flex_1())
                .child(side.flex_none().w(third))
        }
    }

    /// Goes to the person's secretary with something written, which they may change before it is sent.
    pub(crate) fn tell_secretary(text: String, window: &mut Window, cx: &mut App) {
        open(Route::of(["copilot"]).with("prompt", text), window, cx);
    }
    fn ask_secretary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let words = self.secretary.read(cx).value().trim().to_owned();
        let words = if words.is_empty() {
            cx.text("workbench.prompt").to_string()
        } else {
            words
        };
        self.secretary
            .update(cx, |field, cx| field.set_value("", window, cx));
        Self::tell_secretary(words, window, cx);
    }
    fn draw_secretary(&self, cx: &mut Context<Self>) -> Div {
        let blank = self.secretary.read(cx).value().trim().is_empty();
        row()
            .w_full()
            .gap(px(8.))
            .child(
                div()
                    .flex_1()
                    .relative()
                    .named("secretary")
                    .child(Input::new(&self.secretary).prefix(symbol("smart_toy").size(px(18.)))),
            )
            .children(blank.then(|| {
                Button::new("plan")
                    .outline()
                    .label(cx.text("workbench.plan"))
                    .on_click(cx.listener(|this, _, window, cx| this.ask_secretary(window, cx)))
                    .named("plan")
            }))
            .child(
                Button::new("ask-secretary")
                    .primary()
                    .icon(symbol("arrow_upward"))
                    .accessibility_label(cx.text("workbench.openDraft"))
                    .tooltip(cx.text("workbench.openDraft"))
                    .on_click(cx.listener(|this, _, window, cx| this.ask_secretary(window, cx)))
                    .named("ask-secretary"),
            )
    }

    /// Notes where the history stands whenever it is drawn.
    pub(crate) fn mark_history(&self) -> impl IntoElement {
        let (scroll, top) = (self.scroll.clone(), self.history_top.clone());
        canvas(
            move |bounds, _, _| top.set(bounds.top() - scroll.offset().y),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .size_0()
    }
    pub(crate) fn to_history(&self) {
        let top = self.scroll.bounds().top() + px(16.) - self.history_top.get();
        self.scroll.set_offset(point(px(0.), top));
    }
    /// The seven days from today.
    pub(crate) fn ahead(&self) -> [Date; 7] {
        std::array::from_fn(|at| add(self.range.today, at as i32))
    }
}

/// The names of what was done that the texts have words for.
fn known_action(action: &str) -> Option<&'static str> {
    [
        "completed",
        "sent",
        "created",
        "edited",
        "submitted",
        "decided",
        "returned",
    ]
    .into_iter()
    .find(|known| *known == action)
}

impl Render for Overview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let searching = !self.query.read(cx).value().trim().is_empty();
        let nothing = self.parts(cx).len() <= 1;
        let body = if searching {
            self.draw_found(cx)
        } else if nothing {
            quiet(cx.text("workbench.noApps"), cx)
        } else {
            let metrics = self.draw_metrics(cx);
            let board = self.draw_board(window, cx);
            column().w_full().gap(px(16.)).child(metrics).child(board)
        };
        div()
            .id("overview")
            .key_context("Workbench")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .relative()
            .size_full()
            .child(
                div()
                    .id("overview-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(
                        column()
                            .w_full()
                            .max_w(px(1500.))
                            .mx_auto()
                            .px(px(24.))
                            .pt(px(18.))
                            .pb(px(28.))
                            .gap(px(16.))
                            .child(self.draw_head(cx))
                            .child(body),
                    ),
            )
            .vertical_scrollbar(&self.scroll)
            .children(self.draw_panel(cx))
            .named("overview")
    }
}
