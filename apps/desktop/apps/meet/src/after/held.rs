//! One time a meeting was held, or a call without a meeting: its recordings, where its minutes went, who was there,
//! what was decided and what was looked up.

use super::{
    Recording,
    attendance::Attendance,
    being_made, clock_of, later, leave,
    reader::{state_colours, state_text},
    source::Source,
    sources::Sources,
};
use crate::{
    call::{At, Ending},
    join::join,
    meeting::AgendaPane,
    page::{
        Go, Session,
        files::FileCards,
        meetings::{Meetings, title_of},
        names::Names,
        parts::{is_narrow, note, section, trouble},
    },
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, IntoElement,
    ParentElement, Render, Role, SharedString, Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    scroll::ScrollableElement,
};
use ows_api::{
    meet::{
        AgendaGetInput, FileList, FileListInput, MeetingGet, MeetingGetInput, MinutesPost,
        MinutesPostInput, MinutesStatus, MinutesStatusInput,
        meeting_get::Meeting,
        minutes_status::{Post, Preview},
    },
    recording::{RecordingList, RecordingListInput},
};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, Workspace, open,
    parts::{
        card, chip, column, heading, icon_button, main_head, quiet, row, symbol, toast_problem,
        waiting_rows,
    },
    when::length,
};

const PAUSE: u64 = 4;

pub struct Held {
    session: Session,
    meeting: Option<Meeting>,
    recordings: Loaded<Vec<Recording>>,
    posts: Vec<Post>,
    files: Entity<FileCards>,
    sources: Entity<Sources>,
    attendance: Option<Entity<Attendance>>,
    agenda: Option<Entity<AgendaPane>>,
    posting: bool,
    focus: FocusHandle,
    /// The next look, while a recording is being made.
    again: Option<gpui::Task<()>>,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<Go> for Held {}

impl Held {
    pub fn new(
        session: Session,
        meetings: &Entity<Meetings>,
        names: Entity<Names>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = vec![
            cx.follow(&["recording.", "rtc.call."], Self::read_recordings),
            cx.follow(&["meet.minutes.", "minutes."], Self::read_posts),
        ];
        let mut known = meetings.read(cx).list().iter();
        let known = known.find(|meeting| Some(&meeting.id) == session.meeting.as_ref());
        let known = known.cloned();
        let (call, live) = (session.call.clone(), session.ended.is_none());
        let agenda = session.meeting.is_some().then(|| {
            let of = AgendaGetInput {
                meeting: None,
                call: Some(call.clone()),
            };
            cx.new(|cx| AgendaPane::new(of, false, live, names, window, cx))
        });
        let mut this = Self {
            meeting: None,
            recordings: Loaded::Waiting,
            posts: vec![],
            files: cx.new(|_| FileCards::new("meet.callFiles")),
            sources: cx.new(|cx| Sources::new(call.clone(), cx)),
            attendance: None,
            agenda,
            posting: false,
            focus: cx.focus_handle(),
            again: None,
            session,
            _subscriptions: subscriptions,
        };
        match known {
            Some(meeting) => this.know(meeting, cx),
            None => this.read_meeting(cx),
        }
        this.read_recordings(cx);
        this.read_posts(cx);
        cx.read::<FileList>(&call.clone(), FileListInput { call }, |this, answer, cx| {
            if let Ok(answer) = answer {
                this.files
                    .update(cx, |files, cx| files.show(answer.files, cx));
            }
        });
        this
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    fn read_recordings(&mut self, cx: &mut Context<Self>) {
        if !Workspace::of(cx).has("recording") {
            self.recordings = Loaded::Ready(vec![]);
            return;
        }
        let input = RecordingListInput {
            call: Some(self.session.call.clone()),
            ..Default::default()
        };
        cx.read::<RecordingList>(&self.session.call.clone(), input, |this, answer, cx| {
            this.recordings.take(answer.map(|answer| answer.recordings));
            let recordings = this.recordings.ready();
            if recordings.is_some_and(|all| all.iter().any(being_made)) {
                this.again = Some(later(PAUSE, cx, Self::read_recordings));
            }
        });
    }

    fn read_posts(&mut self, cx: &mut Context<Self>) {
        let Some(meeting) = self.session.meeting.clone() else {
            return;
        };
        let input = MinutesStatusInput {
            meeting: Some(meeting),
            call: Some(self.session.call.clone()),
            summary: None,
        };
        cx.read::<MinutesStatus>(&self.session.call.clone(), input, |this, answer, _| {
            if let Ok(answer) = answer {
                this.posts = answer.posts;
            }
        });
    }

    /// Reads the meeting where the list does not have it: the list holds the newest alone, and nothing at first.
    fn read_meeting(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.session.meeting.clone() else {
            return;
        };
        let input = MeetingGetInput {
            meeting: Some(id.clone()),
            ..Default::default()
        };
        cx.read::<MeetingGet>(&id, input, |this, answer, cx| {
            if let Ok(answer) = answer {
                this.know(answer.meeting, cx);
            }
        });
    }

    fn know(&mut self, meeting: Meeting, cx: &mut Context<Self>) {
        if meeting.you == "host" {
            let (id, call) = (meeting.id.clone(), self.session.call.clone());
            let live = self.session.ended.is_none();
            self.attendance = Some(cx.new(|cx| Attendance::new(id, call, live, cx)));
        }
        self.meeting = Some(meeting);
        cx.notify();
    }

    /// Lets minutes that waited for the host go to their conversation.
    fn approve(&mut self, post: &Post, window: &mut Window, cx: &mut Context<Self>) {
        self.posting = true;
        let input = MinutesPostInput {
            meeting: Some(post.meeting.clone()),
            call: Some(post.call.clone()),
            summary: Some(post.summary.clone()),
            share: Some(post.share.clone()),
            ..Default::default()
        };
        cx.call_in::<MinutesPost>(window, input, |this, answer, window, cx| {
            this.posting = false;
            if let Err(error) = answer {
                toast_problem(&error, window, cx);
            }
            this.read_posts(cx);
        });
        cx.notify();
    }

    fn draw_recording(&self, recording: &Recording, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let (ground, ink) = state_colours(&recording.state, paint);
        let id = recording.id.clone();
        let title = match &recording.title {
            Some(title) => title.clone(),
            None => cx.long(recording.timeline.started_at).to_string(),
        };
        let lasted = recording.timeline.duration_ms.map(clock_of);
        let reason = recording
            .reason
            .clone()
            .filter(|_| recording.state == "failed");
        let by = [("name", (&recording.started_by.name).into())];
        let video = recording.tracks.iter().any(|track| track.kind == "video");
        row()
            .id(SharedString::from(id.clone()))
            .role(Role::Button)
            .aria_label(title.clone())
            .relative()
            .gap(px(12.))
            .p(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(paint.outline_variant)
            .cursor_pointer()
            .hover(|row| row.bg(paint.surface_container))
            .child(symbol(if video { "movie" } else { "graphic_eq" }).size(px(22.)))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(div().truncate().child(title.clone()))
                    .child(
                        row()
                            .gap(px(10.))
                            .child(quiet(cx.text_with("meet.detail.startedBy", &by), cx))
                            .children(lasted.map(|lasted| quiet(lasted, cx))),
                    )
                    .children(reason.map(|reason| trouble(reason, cx))),
            )
            .child(chip(state_text(recording, cx), ground, ink))
            .child(symbol("chevron_right").size(px(18.)))
            .on_click(cx.listener(move |_, _, _, cx| {
                cx.emit(Go::Source(Source::recording(id.clone())));
            }))
            .named(format!("recording {title}"))
            .into_any_element()
    }

    fn draw_recordings(&self, cx: &mut Context<Self>) -> Div {
        let body: Vec<AnyElement> = match &self.recordings {
            Loaded::Waiting => vec![waiting_rows(2).into_any_element()],
            Loaded::Failed(error) => vec![trouble(cx.problem(error), cx)],
            Loaded::Ready(all) if all.is_empty() => {
                vec![quiet(cx.text("meet.recording.none"), cx).into_any_element()]
            }
            Loaded::Ready(all) => all.iter().map(|it| self.draw_recording(it, cx)).collect(),
        };
        column()
            .gap(px(8.))
            .child(section(cx.text("meet.recording.list")))
            .children(body)
    }

    /// Where minutes went, or that they wait for the host's yes.
    fn draw_post(&self, post: &Post, cx: &mut Context<Self>) -> Div {
        let me = Workspace::of(cx).me.user.id == post.host;
        let waits = post.state == "pending_review";
        let writes = Workspace::of(cx).has("exchange");
        let state = match post.state.as_str() {
            "pending_review" => note("pending", cx.text("meet.afterMeeting.pendingReview"), cx),
            "posted" => note("check_circle", cx.text("meet.afterMeeting.posted"), cx),
            "failed" => {
                let error = post.error.clone();
                let error = error.map_or(cx.text("meet.detail.postFailed"), Into::into);
                note("error", error, cx)
            }
            _ => note("info", cx.text("meet.detail.postSkipped"), cx),
        };
        let preview = post.preview.as_ref().filter(|_| waits);
        let preview = preview.map(|preview| draw_preview(preview, cx));
        let document = post.file.clone().filter(|_| writes).map(|file| {
            let route = Route::of(["file", &file]);
            Button::new("post-doc")
                .small()
                .label(cx.text("meet.minutes.openDoc"))
                .on_click(move |_, window, cx| open(route.clone(), window, cx))
                .named("post-doc")
        });
        let chat = Workspace::of(cx).has("chat") && post.state == "posted";
        let conversation = chat.then(|| {
            let mut route = Route::of(["chat", &post.conversation]);
            if let Some(message) = &post.message {
                route = route.with("message", message.clone());
            }
            Button::new("post-chat")
                .small()
                .label(cx.text("meet.afterMeeting.openConversation"))
                .on_click(move |_, window, cx| open(route.clone(), window, cx))
                .named("post-chat")
        });
        let known = post.clone();
        let approves = (waits && me).then(|| {
            Button::new("approve")
                .small()
                .primary()
                .label(cx.text("meet.afterMeeting.approveAndPost"))
                .loading(self.posting)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.approve(&known, window, cx);
                }))
                .named("approve")
        });
        card(cx)
            .relative()
            .p(px(12.))
            .gap(px(10.))
            .child(state)
            .children(preview)
            .child(
                row()
                    .flex_wrap()
                    .gap(px(8.))
                    .children(approves)
                    .children(document)
                    .children(conversation),
            )
            .named("minutes-post")
    }
}

/// That the person has just come out of it, and the two ways on.
fn draw_ending(ending: Ending, at: At, cx: &mut Context<Held>) -> Div {
    let again = Button::new("rejoin")
        .label(cx.text("meet.ended.rejoin"))
        .on_click(move |_, window, cx| join(&at, window, cx))
        .named("rejoin");
    let home = Button::new("home")
        .primary()
        .label(cx.text("meet.ended.home"))
        .on_click(cx.listener(|_, _, _, cx| cx.emit(Go::Back)))
        .named("home");
    row()
        .relative()
        .flex_wrap()
        .gap(px(8.))
        .p(px(12.))
        .rounded(px(8.))
        .bg(cx.paint().surface_container)
        .child(symbol("call_end-fill").size(px(20.)).flex_none())
        .child(heading(cx.text(ending.text())).flex_1())
        .child(again)
        .child(home)
        .named(format!("over {}", ending.text()))
}

/// What will be posted, before it is.
fn draw_preview(preview: &Preview, cx: &gpui::App) -> Div {
    let line = |icon: &str, text: String| {
        row()
            .items_start()
            .gap(px(8.))
            .child(symbol(icon).size(px(16.)).flex_none())
            .child(div().min_w_0().child(text))
    };
    let decided = preview.decisions.iter();
    let decided = decided.map(|text| line("check_circle", text.clone()));
    let acted = preview.action_items.iter().map(|item| {
        let owner = item.owner_name.as_ref();
        let text = match owner {
            Some(owner) => format!("{} · {owner}", item.text),
            None => item.text.clone(),
        };
        line("task_alt", text)
    });
    let parked = preview.parked_items.iter().flatten();
    let parked = parked.map(|item| line("bookmark", item.text.clone()));
    let asked = preview.open_questions.iter().flatten();
    let asked = asked.map(|item| line("help", item.question.clone()));
    let lines: Vec<_> = decided.chain(acted).chain(parked).chain(asked).collect();
    column()
        .gap(px(6.))
        .text_size(px(13.))
        .child(section(preview.title.clone()))
        .children(lines)
        .text_color(cx.paint().on_surface)
}

impl Render for Held {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let meeting = self.meeting.clone();
        let title = match (&meeting, &self.session.meeting) {
            (Some(meeting), _) => title_of(meeting, cx),
            (None, Some(_)) => cx.text("meet.home.untitled"),
            (None, None) => cx.text("meet.calls.call"),
        };
        let (started, ended) = (self.session.started, self.session.ended);
        let mut when = cx.long(started).to_string();
        if let Some(ended) = ended {
            when = format!("{when} · {}", length((ended - started) / 1000));
        }
        let at = match &meeting {
            Some(meeting) => At::Meeting(meeting.code.clone()),
            None => At::Call(self.session.call.clone()),
        };
        let left = self.session.left;
        let left = left.map(|ending| draw_ending(ending, at.clone(), cx));
        let joins = (ended.is_none() && left.is_none()).then(|| {
            Button::new("join-held")
                .primary()
                .label(cx.text("meet.home.join"))
                .on_click(move |_, window, cx| join(&at, window, cx))
                .named("join-held")
        });
        let posts: Vec<_> = self
            .posts
            .iter()
            .map(|post| self.draw_post(post, cx))
            .collect();
        let posts = (!posts.is_empty()).then(|| {
            column()
                .gap(px(8.))
                .child(section(cx.text("meet.minutes.title")))
                .children(posts)
        });
        // Who sees nothing of all that has the whole width for the rest.
        let any = self.attendance.is_some()
            || !self.files.read(cx).is_empty()
            || !self.sources.read(cx).is_empty();
        let beside = any.then(|| {
            column()
                .gap(px(20.))
                .children(self.attendance.clone())
                .child(self.files.clone())
                .child(self.sources.clone())
        });
        let (below, beside) = if is_narrow(window) {
            (beside, None)
        } else {
            (None, beside)
        };
        let beside = beside.map(|beside| {
            div()
                .w(px(340.))
                .flex_none()
                .h_full()
                .border_l_1()
                .border_color(cx.paint().outline_variant)
                .child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .p(px(16.))
                        .child(beside),
                )
        });
        column()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(leave))
            .size_full()
            .child(
                main_head(cx)
                    .child(
                        icon_button("back", "arrow_back", cx.text("meet.recordingFile.back"))
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(Go::Back)))
                            .named("back"),
                    )
                    .child(div().flex_1().min_w_0().child(heading(title).truncate()))
                    .child(quiet(when, cx))
                    .children(joins),
            )
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(
                        div().flex_1().min_w_0().h_full().child(
                            column()
                                .size_full()
                                .overflow_y_scrollbar()
                                .gap(px(20.))
                                .p(px(16.))
                                .children(left)
                                .child(self.draw_recordings(cx))
                                .children(posts)
                                .children(self.agenda.clone())
                                .children(below),
                        ),
                    )
                    .children(beside),
            )
    }
}
