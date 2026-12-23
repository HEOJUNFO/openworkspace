//! Draws an event as it is read.

use crate::{
    details::{Details, Left},
    fields::{lead_text, reminder},
    model::{color, own_time_text, repeat_text, title_of, when_text},
    times::line,
    words,
};
use gpui::{
    AnyElement, Context, Div, Focusable, FontWeight, Render, Role, SharedString, Window, div,
    prelude::*, px,
};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    input::Textarea,
    scroll::ScrollableElement,
};
use jiff::Timestamp;
use ows_api::calendar::event_get::Event;
use ows_ui::{
    Loaded, Named, Paints, Route, When, Words, Workspace, open, open_link,
    parts::{chip, column, failed, icon_button, quiet, row, symbol, waiting_rows},
    people::person,
};

/// Who changed an event and when, the last change first.
pub fn draw_history(event: &Event, cx: &gpui::App) -> Option<Div> {
    let changes = event
        .schedule_changes
        .as_ref()
        .filter(|all| !all.is_empty())?;
    let clock = cx.clock();
    let span = |text: &str| {
        let part = |text: &str| match text.parse::<Timestamp>() {
            Ok(at) => clock.long(at.as_millisecond()),
            Err(_) => text.replace('T', " "),
        };
        let parts: Vec<_> = text.split(" \u{2013} ").map(part).collect();
        parts.join(" \u{2013} ")
    };
    let rows: Vec<_> = changes
        .iter()
        .rev()
        .map(|change| {
            let has = |field: &str| change.fields.iter().any(|one| one == field);
            let id = if has("created") {
                "calendar.project.created"
            } else if change.from.is_some() || change.to.is_some() {
                "calendar.project.moved"
            } else {
                "calendar.project.changed"
            };
            let name = change.name.as_deref().unwrap_or(&change.by);
            let at = change.at.parse::<Timestamp>().ok();
            let moved = [&change.from, &change.to]
                .into_iter()
                .flatten()
                .map(|text| span(text));
            let moved = moved.collect::<Vec<_>>().join(" → ");
            column()
                .child(cx.text_with(id, &[("name", name.into())]))
                .children((!moved.is_empty()).then(|| quiet(moved, cx)))
                .children(at.map(|at| quiet(clock.long(at.as_millisecond()), cx)))
        })
        .collect();
    let head = div()
        .font_weight(FontWeight::MEDIUM)
        .child(cx.text("calendar.project.history"));
    Some(
        column()
            .gap(px(6.))
            .child(head)
            .children(rows)
            .relative()
            .named("history"),
    )
}

impl Details {
    fn draw_actions(&self, cx: &mut Context<Self>) -> Div {
        let event = self.event.ready();
        let it = &self.shown.it;
        let allowed = event.and_then(|event| event.guest_permissions.as_ref());
        let guest = event.filter(|event| !event.can_edit).and(allowed);
        let guest = guest.filter(|allowed| allowed.modify || allowed.invite);
        row()
            .justify_end()
            .gap(px(2.))
            .px(px(10.))
            .pt(px(8.))
            .children(guest.map(|allowed| {
                let (icon, id) = if allowed.modify {
                    ("edit", "calendar.editEvent")
                } else {
                    ("person_add", "calendar.guestInvite")
                };
                icon_button("guest-changes", icon, cx.text(id))
                    .on_click(cx.listener(|this, _, window, cx| this.ask_guest_changes(window, cx)))
                    .named("guest-changes")
            }))
            .children(event.filter(|_| it.can_edit).map(|event| {
                let event = event.clone();
                icon_button("edit", "edit", cx.text("calendar.editEvent"))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.emit(Left::Edit(Box::new(event.clone()), false));
                    }))
                    .named("edit")
            }))
            .children(event.filter(|_| it.hidden != Some(true)).map(|event| {
                let event = event.clone();
                icon_button("duplicate", "content_copy", cx.text("calendar.duplicate"))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.emit(Left::Copy(Box::new(event.clone())));
                    }))
                    .named("duplicate")
            }))
            .children(it.can_edit.then(|| {
                icon_button("delete", "delete", cx.text("calendar.deleteEvent"))
                    .on_click(cx.listener(|this, _, window, cx| this.remove(window, cx)))
                    .named("delete")
            }))
            .child(
                icon_button("close-details", "close", cx.text("calendar.close"))
                    .on_click(cx.listener(|_, _, _, cx| cx.emit(Left::Closed)))
                    .named("close-details"),
            )
    }

    fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let it = &self.shown.it;
        let own_time = own_time_text(&it.time, &self.shown.placed, cx);
        let repeats = it.recurring.then(|| {
            let rule = self
                .event
                .ready()
                .and_then(|event| event.recurrence.clone());
            let first = cx.clock().zone.to_datetime(self.shown.placed.start).date();
            rule.map_or_else(
                || cx.text("calendar.repeats"),
                |rule| repeat_text(&rule, first, cx),
            )
        });
        let applied = it.applied.as_ref().filter(|applied| *applied != "exact");
        row()
            .items_start()
            .gap(px(12.))
            .child(
                row()
                    .h(px(30.))
                    .w(px(20.))
                    .justify_center()
                    .flex_none()
                    .child(div().size(px(14.)).rounded(px(4.)).bg(color(&it.color))),
            )
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .relative()
                            .text_size(px(20.))
                            .line_height(px(28.))
                            .child(title_of(it, cx))
                            .named("details-title"),
                    )
                    .child(
                        div()
                            .relative()
                            .child(when_text(&self.shown.placed, cx.clock()))
                            .named("details-when"),
                    )
                    .children(own_time.map(|text| {
                        div()
                            .relative()
                            .child(quiet(text, cx))
                            .named("details-own-time")
                    }))
                    .children(repeats.map(|text| {
                        row()
                            .relative()
                            .gap(px(4.))
                            .child(symbol("repeat").size(px(14.)))
                            .child(quiet(text, cx))
                            .named("details-repeats")
                    }))
                    .children(
                        applied.map(|applied| {
                            quiet(cx.text(&format!("calendar.applied.{applied}")), cx)
                        }),
                    ),
            )
    }

    /// Two times for one occurrence, ours and Google's, and which one stays.
    fn draw_clash(&self, cx: &mut Context<Self>) -> Option<Div> {
        let clash = self.clash.as_ref()?;
        let paint = cx.paint();
        let body = if clash.pending == Some(true) {
            column().child(cx.text("calendar.coex.timePending"))
        } else {
            let say = |start: &Option<String>, end: &Option<String>| {
                let part = |text: &Option<String>| text.as_deref()?.parse::<Timestamp>().ok();
                match (part(start), part(end)) {
                    (Some(start), Some(end)) => cx
                        .clock()
                        .span(start.as_millisecond(), end.as_millisecond()),
                    _ => start.clone().unwrap_or_default(),
                }
            };
            let line = |name: &'static str, text: String, id: &str| {
                row()
                    .justify_between()
                    .gap(px(8.))
                    .child(div().flex_1().child(text))
                    .child(
                        Button::new(name)
                            .outline()
                            .small()
                            .label(cx.text(id))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let keep = if name == "keep-ours" { "ows" } else { "google" };
                                this.keep_time(keep, window, cx);
                            }))
                            .named(name),
                    )
            };
            column()
                .gap(px(6.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(cx.text("calendar.coex.chooseTime")),
                )
                .child(line(
                    "keep-ours",
                    say(&clash.ows_start, &clash.ows_end),
                    "calendar.coex.keepOws",
                ))
                .child(line(
                    "keep-google",
                    say(&clash.google_start, &clash.google_end),
                    "calendar.coex.keepGoogle",
                ))
                .children(self.clash_note.clone())
        };
        Some(
            body.relative()
                .p(px(12.))
                .rounded(px(8.))
                .bg(paint.warning_container)
                .text_color(paint.on_warning_container)
                .named("clash"),
        )
    }

    fn draw_meeting(&self, event: &Event, cx: &mut Context<Self>) -> Option<Div> {
        if self.meeting().is_none() {
            let may = self.shown.it.can_edit && Workspace::of(cx).has("meet");
            let event = event.clone();
            return may.then(|| {
                let add = words::offer("add-meeting", "videocam", cx.text("calendar.meet.add"))
                    .on_click(cx.listener(move |_, _, _, cx| {
                        cx.emit(Left::Edit(Box::new(event.clone()), true));
                    }))
                    .named("add-meeting");
                line("videocam", row().child(add), cx)
            });
        }
        let body = match &self.code {
            None => row().child(quiet(cx.text("calendar.meetingLoading"), cx)),
            Some(Err(())) => row().child(quiet(cx.text("calendar.meetingUnavailable"), cx)),
            Some(Ok(code)) => row()
                .gap(px(10.))
                .child(
                    Button::new("join")
                        .primary()
                        .small()
                        .label(cx.text("calendar.openMeeting"))
                        .on_click(cx.listener(|this, _, window, cx| this.join(window, cx)))
                        .named("join"),
                )
                .child(quiet(code.clone(), cx))
                .child(
                    icon_button(
                        "copy-meeting",
                        "content_copy",
                        cx.text("calendar.schedule.copy"),
                    )
                    .xsmall()
                    .on_click(cx.listener(|this, _, window, cx| this.copy_link(window, cx)))
                    .named("copy-meeting"),
                ),
        };
        Some(line("videocam", body, cx))
    }

    fn draw_brief(&self, cx: &mut Context<Self>) -> Option<Div> {
        if let Some(brief) = &self.brief {
            if let Some(file) = &brief.file {
                let route = Route::of(["file", file.as_str()]);
                let link = Button::new("brief")
                    .link()
                    .small()
                    .label(cx.text("calendar.privateMeetingBrief"))
                    .on_click(move |_, window, cx| open(route.clone(), window, cx))
                    .named("brief");
                return Some(line("draft", row().child(link), cx));
            }
            let points = brief.points.as_deref().unwrap_or_default();
            if !points.is_empty() {
                let points: Vec<_> = points
                    .iter()
                    .enumerate()
                    .map(|(at, point)| {
                        let link = format!("#{}", point.route);
                        div()
                            .id(("point", at))
                            .cursor_pointer()
                            .text_color(cx.paint().primary)
                            .child(point.text.clone())
                            .on_click(move |_, window, cx| open_link(&link, window, cx))
                    })
                    .collect();
                let head = div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(cx.text("calendar.privateMeetingBrief"));
                let body = column().gap(px(4.)).child(head).children(points);
                return Some(line("draft", body, cx));
            }
        }
        let prep = self
            .prep
            .as_ref()
            .filter(|prep| prep.allowed && self.may_prepare())?;
        let body = if prep.enabled {
            row().child(quiet(cx.text("calendar.prep.enabled"), cx))
        } else {
            row().child(
                Button::new("prepare")
                    .outline()
                    .small()
                    .label(cx.text("calendar.prep.enable"))
                    .on_click(cx.listener(|this, _, window, cx| this.prepare(window, cx)))
                    .named("prepare"),
            )
        };
        Some(line("draft", body, cx))
    }

    fn draw_guests(&self, event: &Event, cx: &mut Context<Self>) -> Option<Div> {
        let guests = self.guests();
        let outside = event.external_attendees.clone().unwrap_or_default();
        let count = guests.len() + outside.len();
        if count == 0 {
            return None;
        }
        let paint = cx.paint();
        let rows: Vec<_> = guests
            .iter()
            .map(|one| {
                let name = one.name.clone().unwrap_or_else(|| one.id.clone());
                let given = self.response_of(&one.id);
                let response = given.map(|one| one.response.as_str());
                let mark = match response {
                    Some("accepted") => Some(("check", paint.success)),
                    Some("declined") => Some(("close", paint.error)),
                    _ => None,
                };
                let said = match response {
                    None => cx.text("calendar.rsvpPending"),
                    Some("agent") => given
                        .and_then(|one| one.label.clone())
                        .map_or_else(|| cx.text("calendar.agent.attendingLabel"), Into::into),
                    Some(response) => cx.text(&format!("calendar.response.{response}")),
                };
                let note = given.and_then(|one| one.decline_message.clone());
                row()
                    .relative()
                    .gap(px(10.))
                    .py(px(3.))
                    .child(
                        div()
                            .relative()
                            .child(person(&one.id, name.clone(), one.picture.clone(), 28., cx))
                            .children(mark.map(|(icon, ink)| {
                                row()
                                    .absolute()
                                    .right(px(-4.))
                                    .bottom(px(-3.))
                                    .size(px(15.))
                                    .justify_center()
                                    .rounded_full()
                                    .bg(ink)
                                    .text_color(paint.surface)
                                    .child(symbol(icon).size(px(11.)))
                            })),
                    )
                    .child(
                        column()
                            .min_w_0()
                            .child(div().truncate().child(name.clone()))
                            .child(
                                row()
                                    .gap(px(6.))
                                    .children((response == Some("agent")).then(|| {
                                        chip(
                                            cx.text("calendar.agent.badge"),
                                            paint.tertiary_container,
                                            paint.on_surface,
                                        )
                                    }))
                                    .child(quiet(said, cx)),
                            )
                            .children(note.map(|note| quiet(note, cx))),
                    )
                    .named(format!("guest {name}"))
            })
            .collect();
        let addresses = outside.into_iter().map(|address| {
            row()
                .gap(px(10.))
                .py(px(3.))
                .child(symbol("mail").size(px(20.)))
                .child(address)
        });
        let count = cx.text_with("calendar.guestCount", &[("count", count.into())]);
        let body = column()
            .gap(px(2.))
            .child(div().child(count))
            .children(rows)
            .children(addresses);
        Some(line("group", body, cx))
    }

    fn draw_rooms(&self, event: &Event, cx: &Context<Self>) -> Option<Div> {
        let rooms = event.resources.as_ref().filter(|rooms| !rooms.is_empty())?;
        let paint = cx.paint();
        let rooms: Vec<_> = rooms
            .iter()
            .map(|room| {
                let mut name = vec![room.name.clone()];
                name.extend(room.building_name.clone());
                name.extend(room.floor.clone());
                let ink = if room.status == "accepted" {
                    paint.success
                } else {
                    paint.error
                };
                let status = cx.text(&format!("calendar.resource.status.{}", room.status));
                row()
                    .gap(px(8.))
                    .child(name.join(" · "))
                    .child(div().text_size(px(12.)).text_color(ink).child(status))
            })
            .collect();
        Some(line("apartment", column().gap(px(4.)).children(rooms), cx))
    }

    fn draw_body(&self, event: &Event, cx: &mut Context<Self>) -> Div {
        let it = &self.shown.it;
        let kind = event.event_kind.as_ref().filter(|kind| *kind != "default");
        let kind = kind.map(|kind| {
            let mut said = vec![cx.text(&format!("calendar.eventKind.{kind}")).to_string()];
            if event.auto_decline == Some(true) {
                said.push(cx.text("calendar.eventKind.autoDeclineShort").to_string());
            }
            line("event_busy", said.join(" · "), cx)
        });
        let mail = event.mail_source.as_ref().map(|source| {
            let given = [("subject", source.subject.as_str().into())];
            let body = column()
                .child(cx.text_with("calendar.mail.provenance", &given))
                .children(Workspace::of(cx).has("mail").then(|| {
                    row().child(
                        Button::new("to-mail")
                            .link()
                            .small()
                            .label(cx.text("calendar.mail.openInMail"))
                            .on_click(|_, window, cx| open(Route::of(["mail"]), window, cx))
                            .named("to-mail"),
                    )
                }));
            line("mail", body, cx)
        });
        let conference = it.conference_url.clone().map(|address| {
            let link = Button::new("conference")
                .outline()
                .small()
                .label(cx.text("calendar.coex.joinGoogle"))
                .on_click(move |_, window, cx| open_link(&address, window, cx))
                .named("conference");
            line("videocam", row().child(link), cx)
        });
        let words = event
            .description
            .as_ref()
            .filter(|text| !text.trim().is_empty());
        let words = words.map(|text| {
            let body = match &event.description_lines {
                Some(lines) => {
                    let lines: Vec<_> = lines.iter().map(crate::marks::alike).collect();
                    words::draw("words", &lines, cx)
                }
                None => words::draw("words", &crate::marks::read(text, &[]), cx),
            };
            line("notes", body.relative().named("details-words"), cx)
        });
        let files: Vec<_> = self
            .files()
            .into_iter()
            .enumerate()
            .map(|(at, id)| {
                let route = Route::of(["file", id.as_str()]);
                Button::new(("open-file", at))
                    .link()
                    .small()
                    .label(cx.text("calendar.openAttachment"))
                    .on_click(move |_, window, cx| open(route.clone(), window, cx))
                    .named(format!("open-file {at}"))
            })
            .collect();
        let files = (!files.is_empty()).then(|| {
            line(
                "attach_file",
                row().flex_wrap().gap(px(8.)).children(files),
                cx,
            )
        });
        let remind = (event.reminder_minutes.is_some() || it.can_edit) && it.hidden != Some(true);
        let remind = remind.then(|| {
            let this = cx.entity();
            let field = reminder(
                self.reminder,
                self.own_reminder,
                &self.minutes,
                move |lead, window, cx| {
                    this.update(cx, |this, cx| this.choose_reminder(lead, window, cx));
                },
                cx,
            );
            let save = self.own_reminder.then(|| {
                Button::new("save-reminder")
                    .link()
                    .small()
                    .label(cx.text("calendar.reminder.save"))
                    .on_click(cx.listener(|this, _, window, cx| this.save_own_reminder(window, cx)))
                    .named("save-reminder")
            });
            line("notifications", field.children(save), cx)
        });
        let meeting = self.draw_meeting(event, cx);
        let brief = self.draw_brief(cx);
        let guests = self.draw_guests(event, cx);
        let rooms = self.draw_rooms(event, cx);
        let history = draw_history(event, cx).map(|history| line("history", history, cx));
        column()
            .gap(px(12.))
            .children(meeting)
            .children(conference)
            .children(
                it.location
                    .clone()
                    .filter(|place| !place.is_empty())
                    .map(|place| {
                        line(
                            "location_on",
                            div().relative().child(place).named("details-place"),
                            cx,
                        )
                    }),
            )
            .children(rooms)
            .children(kind)
            .children(brief)
            .children(guests)
            .children(words)
            .children(files)
            .children(mail)
            .children(remind)
            .children(history)
    }

    fn draw_counts(&self, cx: &Context<Self>) -> Div {
        let it = &self.shown.it;
        let calendar = if it.invited == Some(true) {
            cx.text("calendar.invited")
        } else {
            self.calendar
                .clone()
                .unwrap_or_else(|| it.calendar.clone().into())
        };
        let busy = cx.text(if it.busy {
            "calendar.busy"
        } else {
            "calendar.free"
        });
        let seen = cx.text(&format!("calendar.visibility.{}", it.visibility));
        let mut said = vec![calendar.to_string(), busy.to_string(), seen.to_string()];
        if let Some(minutes) = self.reminder.filter(|_| !it.can_edit) {
            said.push(lead_text(minutes, cx).to_string());
        }
        line("event", said.join(" · "), cx)
    }

    /// The question whether they take part, for whom is invited.
    fn draw_answer(&self, cx: &mut Context<Self>) -> Option<Div> {
        if self.shown.it.invited != Some(true) {
            return None;
        }
        let paint = cx.paint();
        let workspace = Workspace::of(cx);
        let role = workspace.me.workspace.as_ref().map(|one| one.role.as_str());
        let denied = if role == Some("guest") {
            Some("calendar.agent.guestDisabled")
        } else {
            let event = self.event.ready();
            let off = event.is_some_and(|event| event.allow_attending_agents == Some(false));
            off.then_some("calendar.agent.hostDisabled")
        };
        let answers = ["accepted", "declined", "tentative", "agent"].map(|choice| {
            let on = self.answer.as_deref() == Some(choice);
            Button::new(choice)
                .map(|button| {
                    if on {
                        button.primary()
                    } else {
                        button.outline()
                    }
                })
                .small()
                .selected(on)
                .disabled(self.sending || (choice == "agent" && denied.is_some()))
                .label(cx.text(&format!("calendar.response.{choice}")))
                .on_click(cx.listener(move |this, _, window, cx| this.answer(choice, window, cx)))
                .named(format!("answer {choice}"))
        });
        let agent = self.answer.as_deref() == Some("agent") && denied.is_none();
        let update = agent.then(|| {
            column()
                .gap(px(8.))
                .child(cx.text("calendar.agent.updateLabel"))
                .child(
                    div()
                        .relative()
                        .child(Textarea::new(&self.update))
                        .named("agent-update"),
                )
                .child(quiet(cx.text("calendar.agent.updateHint"), cx))
                .child(
                    row()
                        .justify_end()
                        .gap(px(8.))
                        .children(self.update_kept.then(|| {
                            div()
                                .flex_1()
                                .child(quiet(cx.text("calendar.agent.saved"), cx))
                        }))
                        .child(
                            Button::new("save-update")
                                .primary()
                                .small()
                                .loading(self.sending)
                                .label(cx.text("calendar.agent.saveUpdate"))
                                .on_click(
                                    cx.listener(|this, _, window, cx| this.save_update(window, cx)),
                                )
                                .named("save-update"),
                        ),
                )
        });
        Some(
            column()
                .relative()
                .flex_none()
                .gap(px(10.))
                .px(px(20.))
                .py(px(12.))
                .border_t_1()
                .border_color(paint.outline_variant)
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(8.))
                        .child(div().pr(px(6.)).child(cx.text("calendar.going")))
                        .children(answers),
                )
                .children(denied.map(|id| quiet(cx.text(id), cx)))
                .children(update)
                .named("answer"),
        )
    }
}

impl Render for Details {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let body: AnyElement = match &self.event {
            Loaded::Waiting => waiting_rows(3).into_any_element(),
            Loaded::Failed(error) => {
                let again = cx.listener(|this, _, window, cx| this.retry(window, cx));
                failed(error, again, cx).into_any_element()
            }
            Loaded::Ready(event) => {
                let event = event.clone();
                self.draw_body(&event, cx).into_any_element()
            }
        };
        let most = window.viewport_size().height - px(240.);
        let label: SharedString = title_of(&self.shown.it, cx);
        column()
            .id("details")
            .role(Role::Dialog)
            .aria_label(label)
            .key_context("Details")
            .track_focus(&self.focus_handle(cx))
            .relative()
            .text_size(px(13.))
            .bg(paint.surface)
            .when(self.marked, |card| {
                card.border_2().border_color(paint.primary)
            })
            .child(self.draw_actions(cx))
            .child(
                div()
                    .relative()
                    .child(
                        column()
                            .id("details-body")
                            .max_h(most)
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .px(px(20.))
                            .pb(px(16.))
                            .gap(px(14.))
                            .child(self.draw_head(cx))
                            .children(self.draw_clash(cx))
                            .child(body)
                            .child(self.draw_counts(cx)),
                    )
                    .vertical_scrollbar(&self.scroll),
            )
            .children(self.draw_answer(cx))
            .named("details")
    }
}
