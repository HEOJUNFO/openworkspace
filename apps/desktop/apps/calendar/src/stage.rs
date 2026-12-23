//! What stands over the days or instead of them, and how it is opened and closed: a card beside its place, and a form,
//! a search or the booking pages in place of the days.

use crate::{
    Calendar,
    details::{Details, Left},
    dialogs::{CalendarsChanged, Discover, NewCalendar},
    drag::Ghost,
    form::{Form, Kind, MEETING, Meet, Said, Start},
    insights::Insights,
    layout,
    mail::FromMail,
    model::{Shown, may_write},
    place::{PlaceChanged, WorkPlace},
    sharing::{Sharing, SharingSaid},
    slot::{Slot, next_start},
};
use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Entity, MouseButton, Pixels, Point,
    SharedString, Subscription, Window, anchored, deferred, div, point, prelude::*, px,
};
use gpui_component::WindowExt;
use jiff::civil::Date;
use ows_api::calendar::event_get::Event;
use ows_ui::{
    Paints, When, Words, Workspace,
    parts::{confirm, toast},
    pick::Someone,
};
use std::rc::Rc;

/// A card over the days, beside what it is about.
pub(crate) struct Float {
    body: Card,
    /// The left and right edge of what it is about, and where it begins.
    beside: (f32, f32),
    top: f32,
    _heard: Subscription,
}
enum Card {
    Form(Entity<Form>),
    Details(Entity<Details>),
}

type Back = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// What takes the place of the days.
pub(crate) struct Full {
    pub(crate) view: AnyView,
    form: Option<Entity<Form>>,
    /// A step back inside of the view, before it closes as a whole.
    back: Option<Back>,
    /// Whether it stays when a card that was opened from it closes.
    stays: bool,
    _heard: Subscription,
}
impl Full {
    pub(crate) fn of<V: Render>(view: Entity<V>, heard: Subscription) -> Self {
        Self {
            view: view.into(),
            form: None,
            back: None,
            stays: false,
            _heard: heard,
        }
    }
    pub(crate) fn staying(mut self) -> Self {
        self.stays = true;
        self
    }
    pub(crate) fn back(mut self, back: impl Fn(&mut Window, &mut App) -> bool + 'static) -> Self {
        self.back = Some(Rc::new(back));
        self
    }
}

const DETAILS: f32 = 440.;
const FORM: f32 = 520.;
const FINDING: f32 = 940.;

impl Calendar {
    /// The edges of the day a place of the window is on.
    fn column_of(&self, at: Point<Pixels>) -> (f32, f32) {
        let here = f32::from(at.x);
        let (bounds, across) = match self.view {
            layout::View::Month => (self.places.month.get(), self.month_columns()),
            _ if self.view.has_hours() => (self.places.hours.get(), self.drawn.days.len()),
            _ => return (here, here),
        };
        let width = f32::from(bounds.size.width) / across.max(1) as f32;
        let left = f32::from(bounds.left());
        if width <= 0. {
            return (here, here);
        }
        let column = ((here - left) / width).floor();
        // The only day of a view takes all of it: the card stands beside the pointer.
        if across == 1 {
            return (here, here);
        }
        (left + column * width, left + (column + 1.) * width)
    }

    pub(crate) fn draw_float(&self, window: &Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let float = self.float.as_ref()?;
        let paint = cx.paint();
        let (view, width): (AnyView, f32) = match &float.body {
            Card::Form(form) => {
                let wide = form.read(cx).finding && form.read(cx).kind != Kind::Task;
                (form.clone().into(), if wide { FINDING } else { FORM })
            }
            Card::Details(details) => (details.clone().into(), DETAILS),
        };
        let size = window.viewport_size();
        let width = width.min(f32::from(size.width) - 32.);
        let left = layout::beside(float.beside, width, (0., f32::from(size.width)));
        let card = div()
            .w(px(width))
            .occlude()
            .rounded(px(12.))
            .border_1()
            .border_color(paint.outline_variant)
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .shadow_xl()
            .overflow_hidden()
            .child(view);
        // What is outside of the card closes it, and hears nothing else.
        let ground = div().occlude().w(size.width).h(size.height).on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| {
                cx.stop_propagation();
                this.leave(window, cx);
            }),
        );
        Some(
            div()
                .child(deferred(
                    anchored().position(point(px(0.), px(0.))).child(ground),
                ))
                .child(
                    deferred(
                        anchored()
                            .position(point(px(left), px(float.top)))
                            .snap_to_window_with_margin(px(12.))
                            .child(card),
                    )
                    .with_priority(1),
                )
                .into_any_element(),
        )
    }

    /// Closes what is open, without a question.
    pub(crate) fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let card = self.float.take().is_some();
        if card || self.full.is_some() {
            window.focus(&self.focus, cx);
        }
        if !(card && self.full.as_ref().is_some_and(|full| full.stays)) {
            self.full = None;
        }
        self.ghost = None;
        self.ghost_title = None;
        self.marked = None;
        cx.notify();
    }
    /// Closes what is open, after asking where something was written.
    pub(crate) fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let form = match (&self.float, &self.full) {
            (
                Some(Float {
                    body: Card::Form(form),
                    ..
                }),
                _,
            ) => Some(form),
            (_, Some(full)) => full.form.as_ref(),
            _ => None,
        };
        if !form.is_some_and(|form| form.read(cx).is_dirty(cx)) {
            return self.close(window, cx);
        }
        let this = cx.entity();
        confirm(
            cx.text("calendar.schedule.discardQuestion"),
            cx.text("calendar.discardLead"),
            cx.text("calendar.schedule.discard"),
            true,
            move |window, cx| this.update(cx, |this, cx| this.close(window, cx)),
            window,
            cx,
        );
    }
    /// Escape closes one thing after the other.
    pub(crate) fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.float.is_none() {
            let Some(full) = &self.full else {
                return false;
            };
            if let Some(back) = full.back.clone()
                && back(window, cx)
            {
                return true;
            }
        }
        self.leave(window, cx);
        true
    }

    fn may_create(&self) -> bool {
        self.calendars.ready().into_iter().flatten().any(may_write)
    }
    fn new_form(
        &mut self,
        start: Start,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<Form> {
        let calendars = self.calendars.ready().cloned().unwrap_or_default();
        cx.new(|cx| Form::new(start, &calendars, window, cx))
    }
    fn hear_form(
        &self,
        form: &Entity<Form>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.subscribe_in(form, window, |this, form, said: &Said, window, cx| {
            let slot = form.read(cx).times.read(cx).slot();
            match said {
                Said::Saved(text) => {
                    this.close(window, cx);
                    toast(text.clone(), window, cx);
                    this.read_days(cx);
                }
                Said::Closed => this.leave(window, cx),
                Said::InFull => {
                    this.float = None;
                    this.show_form(form.clone(), window, cx);
                }
                Said::Changed => this.follow_form(form, cx),
                Said::WorkLocation => {
                    this.close(window, cx);
                    this.ask_place(slot.first, window, cx);
                }
                Said::Schedule => {
                    this.close(window, cx);
                    this.open_schedules(true, window, cx);
                }
            }
        })
    }
    pub(crate) fn show_form(
        &mut self,
        form: Entity<Form>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let heard = self.hear_form(&form, window, cx);
        self.float = None;
        self.ghost = None;
        self.full = Some(Full {
            form: Some(form.clone()),
            ..Full::of(form, heard)
        });
        cx.notify();
    }
    /// The place of what is written shows its time and its title.
    fn follow_form(&mut self, form: &Entity<Form>, cx: &mut Context<Self>) {
        if self.ghost.is_none() {
            return;
        }
        let form = form.read(cx);
        let times = form.times.read(cx);
        let slot = times.slot();
        let here = Self::zone(cx);
        self.ghost = match slot.instants(&times.time_zone(cx)) {
            Some((start, end)) if !slot.all_day => {
                let (start, end) = (here.to_datetime(start), here.to_datetime(end));
                Some(Ghost::Hours {
                    day: start.date(),
                    start: layout::minutes_from(start.date(), start),
                    end: layout::minutes_from(start.date(), end),
                })
            }
            Some(_) => Some(Ghost::Days {
                first: slot.first,
                last: slot.last,
            }),
            None => self.ghost.clone(),
        };
        let title = form.title.read(cx).value().trim().to_owned();
        self.ghost_title = Some(SharedString::from(title)).filter(|title| !title.is_empty());
        cx.notify();
    }

    /// Something new at a place among the days: the small form opens beside it.
    pub(crate) fn begin(
        &mut self,
        ghost: Ghost,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.may_create() {
            return;
        }
        let slot = match &ghost {
            Ghost::Hours { day, start, end } => Slot::of(*day, (*start, *end)),
            Ghost::Days { first, last } => Slot::days(*first, *last),
        };
        self.close(window, cx);
        let start = Start {
            guests: self.met.read(cx).chosen().to_vec(),
            calendar: self.only.clone(),
            ..Start::at(slot, Self::zone_name(cx))
        };
        let form = self.new_form(start, window, cx);
        let heard = self.hear_form(&form, window, cx);
        self.ghost = Some(ghost);
        self.float = Some(Float {
            body: Card::Form(form),
            beside: self.column_of(position),
            top: (f32::from(position.y) - 160.).max(12.),
            _heard: heard,
        });
        cx.notify();
    }

    /// Something new out of the menu: the full form opens, at the next half hour or in the morning of the shown day.
    pub(crate) fn create(&mut self, kind: Kind, window: &mut Window, cx: &mut Context<Self>) {
        self.create_with(kind, vec![], Meet::Unsaid, window, cx);
    }
    pub(crate) fn create_with(
        &mut self,
        kind: Kind,
        guests: Vec<Someone>,
        meet: Meet,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.may_create() {
            return;
        }
        let now = cx.clock().now().datetime();
        let (day, start) = next_start(self.date, now);
        let slot = match kind {
            Kind::OutOfOffice => Slot::of(self.date.max(now.date()), (9 * 60, 17 * 60)),
            _ if meet == Meet::Wanted => Slot::of(day, (start, start + crate::form::USUAL_MEETING)),
            _ => Slot::of(day, (start, start + 60)),
        };
        self.close(window, cx);
        let start = Start {
            kind,
            guests: if guests.is_empty() {
                self.met.read(cx).chosen().to_vec()
            } else {
                guests
            },
            calendar: self.only.clone(),
            meet,
            full: true,
            ..Start::at(slot, Self::zone_name(cx))
        };
        let form = self.new_form(start, window, cx);
        self.show_form(form, window, cx);
    }
    /// Another event like one that is there, at the same time.
    fn copy(&mut self, event: &Event, slot: Slot, window: &mut Window, cx: &mut Context<Self>) {
        let me = Workspace::of(cx).me.user.id.clone();
        let guests = event.attendees.iter().filter(|one| one.id != me);
        let guests = guests
            .map(|one| crate::form::someone(&one.id, one.name.as_deref(), one.picture.clone()))
            .collect();
        let lines = event.description_lines.iter().flatten();
        let has_meeting = event.attachments.iter().any(|one| one.r#type == MEETING);
        let start = Start {
            title: event.title.clone(),
            meet: if has_meeting {
                Meet::Wanted
            } else {
                Meet::None
            },
            location: event.location.clone().unwrap_or_default(),
            description: (
                lines.map(crate::marks::alike).collect(),
                event.description.clone().unwrap_or_default(),
            ),
            guests,
            calendar: Some(event.calendar.clone()),
            full: true,
            ..Start::at(slot, Self::zone_name(cx))
        };
        let form = self.new_form(start, window, cx);
        form.update(cx, |form, cx| form.take_after(event, window, cx));
        self.show_form(form, window, cx);
    }

    /// Opens an event beside where it was pressed, by the id of its occurrence.
    pub(crate) fn look_at(
        &mut self,
        id: &str,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(shown) = self.all().iter().find(|one| one.it.id == id).cloned() {
            self.full = None;
            self.show_event(shown, position, window, cx);
        }
    }
    pub(crate) fn show_event(
        &mut self,
        shown: Shown,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let marked = self.marked.as_ref() == Some(&shown.it.id);
        self.float = None;
        let calendar = self.calendar(&shown.it.calendar).cloned();
        let details = cx.new(|cx| Details::new(shown, calendar.as_ref(), marked, window, cx));
        let heard = cx.subscribe_in(
            &details,
            window,
            |this, details, left: &Left, window, cx| match left {
                Left::Closed => this.close(window, cx),
                Left::Done(text) => {
                    this.close(window, cx);
                    toast(text.clone(), window, cx);
                    this.read_days(cx);
                }
                Left::Edit(event, with_meeting) => {
                    let details = details.read(cx);
                    let occurrence = details.shown.it.recurring.then(|| details.shown.it.clone());
                    this.close(window, cx);
                    this.edit((**event).clone(), occurrence, *with_meeting, window, cx);
                }
                Left::Copy(event) => {
                    let slot = details.read(cx).slot(cx);
                    this.close(window, cx);
                    this.copy(event, slot, window, cx);
                }
            },
        );
        self.float = Some(Float {
            body: Card::Details(details),
            beside: self.column_of(position),
            top: (f32::from(position.y) - 120.).max(12.),
            _heard: heard,
        });
        cx.notify();
    }
    fn edit(
        &mut self,
        event: Event,
        occurrence: Option<ows_api::calendar::event_list::Occurrence>,
        with_meeting: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let calendars = self.calendars.ready().cloned().unwrap_or_default();
        let form = cx.new(|cx| Form::of(event, occurrence, &calendars, with_meeting, window, cx));
        self.show_form(form, window, cx);
    }

    /// Where a day stands in the window, for a card that no press opened.
    pub(crate) fn place_of(&self, day: Date, window: &Window) -> Point<Pixels> {
        let size = window.viewport_size();
        let middle = point(size.width / 2., size.height / 4.);
        let Some(at) = self.drawn.days.iter().position(|one| *one == day) else {
            return middle;
        };
        let (bounds, across) = match self.view {
            layout::View::Month => (self.places.month.get(), self.month_columns()),
            _ if self.view.has_hours() => (self.places.hours.get(), self.drawn.days.len()),
            _ => return middle,
        };
        let width = bounds.size.width / across.max(1) as f32;
        let left = bounds.left() + width * ((at % across.max(1)) as f32 + 0.5);
        point(left, middle.y)
    }

    pub(crate) fn may_schedule(&self, cx: &gpui::App) -> bool {
        let workspace = Workspace::of(cx);
        let role = workspace.me.workspace.as_ref().map(|one| one.role.as_str());
        let me = &workspace.me.user.id;
        role != Some("guest")
            && self
                .calendars
                .ready()
                .into_iter()
                .flatten()
                .any(|one| one.owner.id == *me && one.access == "manage")
    }

    pub(crate) fn ask_insights(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        Insights::show(self.range(cx), Self::zone_name(cx), window, cx);
    }
    pub(crate) fn ask_discover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = Discover::show(window, cx);
        cx.subscribe(&view, |this, _, _: &CalendarsChanged, cx| this.read(cx))
            .detach();
    }
    pub(crate) fn ask_calendar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = NewCalendar::ask(window, cx);
        cx.subscribe(&view, |this, _, _: &CalendarsChanged, cx| this.read(cx))
            .detach();
    }
    pub(crate) fn ask_settings(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(calendar) = self.calendar(id).cloned() else {
            return;
        };
        let view = Sharing::show(calendar, window, cx);
        cx.subscribe_in(&view, window, |this, _, said, window, cx| {
            if matches!(said, SharingSaid::Deleted) {
                window.close_dialog(cx);
            }
            this.read(cx);
            this.read_days(cx);
        })
        .detach();
    }
    pub(crate) fn ask_mail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let view = FromMail::show(window, cx);
        cx.subscribe(&view, |this, _, _: &CalendarsChanged, cx| {
            this.read_days(cx)
        })
        .detach();
    }
    pub(crate) fn ask_place(&mut self, date: Date, window: &mut Window, cx: &mut Context<Self>) {
        let view = WorkPlace::ask(date, self.locations.get(&date), window, cx);
        cx.subscribe(&view, |this, _, _: &PlaceChanged, cx| this.read_places(cx))
            .detach();
    }
}
