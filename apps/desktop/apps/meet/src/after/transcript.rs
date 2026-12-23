//! What was said: the transcript of a recording, read passage by passage, searched, corrected and saved.

mod screen;

use super::{being_made, files::save_text, has_notes, later, source::How};
use crate::page::names::Names;
use gpui::{AppContext, Context, Entity, ListAlignment, ListState, Subscription, Window, px};
use gpui_component::input::{InputEvent, InputState};
use ows_api::{
    recording::recording_get::Recording,
    transcription::{
        TranscriptCreate, TranscriptCreateInput, TranscriptExport, TranscriptExportInput,
        TranscriptFile, TranscriptFileInput, TranscriptFind, TranscriptFindInput, TranscriptGet,
        TranscriptGetInput, TranscriptSearch, TranscriptSearchInput,
        transcript_get::{Segment, Transcript},
    },
    workspace::{TaskGet, TaskGetInput, task_get::Task},
};
use ows_ui::{
    Calls, Loaded, Words, Workspace,
    parts::{toast, toast_problem},
};
use std::collections::HashSet;

/// How often notes that are on their way are looked for, and how long between.
const LOOKS: usize = 15;
const PAUSE: u64 = 2;
/// How many matches a search brings at once.
const MATCHES: i64 = 50;

/// Which passages are listed.
#[derive(Clone, Debug, PartialEq)]
enum Shown {
    All,
    Matching {
        words: String,
        next: Option<String>,
    },
    /// The ones no point of the minutes names.
    Uncited(HashSet<String>),
}

pub struct Speech {
    pub(super) recording: Option<Recording>,
    pub(super) names: Entity<Names>,
    id: Option<String>,
    /// Whether it is known if there is a transcript.
    looked: bool,
    looks: usize,
    /// The revision that is read, where it is not the latest.
    revision: Option<i64>,
    pub(super) transcript: Loaded<Transcript>,
    task: Option<Task>,
    shown: Shown,
    pub(super) rows: Vec<Segment>,
    pub(super) list: ListState,
    search: Entity<InputState>,
    /// Why the last search found nothing out.
    unsearched: Option<gpui::SharedString>,
    pub(super) focused: Option<String>,
    how: Option<How>,
    pub(super) correcting: Option<super::passages::Correcting>,
    busy: bool,
    /// The next look, while it is being made.
    again: Option<gpui::Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Speech {
    pub fn new(
        recording: Option<Recording>,
        names: Entity<Names>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let hint = cx.text("meet.transcript.find");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let subscriptions = vec![
            cx.observe(&names, |_, _, cx| cx.notify()),
            cx.subscribe(&search, |this, _, event, cx| match event {
                InputEvent::PressEnter { .. } => this.find(cx),
                InputEvent::Change if this.search.read(cx).value().is_empty() => {
                    this.show_all(cx);
                }
                _ => {}
            }),
            cx.follow(&["transcription."], |this, cx| {
                if this.id.is_some() {
                    this.read(cx);
                } else {
                    this.look(cx);
                }
            }),
        ];
        Self {
            recording,
            names,
            id: None,
            looked: false,
            looks: 0,
            revision: None,
            transcript: Loaded::Waiting,
            task: None,
            shown: Shown::All,
            rows: vec![],
            list: ListState::new(0, ListAlignment::Top, px(600.)),
            search,
            unsearched: None,
            focused: None,
            how: None,
            correcting: None,
            busy: false,
            again: None,
            _subscriptions: subscriptions,
        }
    }

    /// Whether the transcript comes by itself, so that waiting for it makes sense.
    fn comes(&self) -> bool {
        self.recording.as_ref().is_some_and(|recording| {
            let said = recording.transcription.as_deref();
            let heard = recording.tracks.iter().any(|it| it.source == "microphone");
            recording.you.role.as_deref() == Some("owner")
                && heard
                && (said == Some("follows") || has_notes(recording))
                && said != Some("queue_full")
        })
    }

    /// Looks whether the recording has a transcript.
    pub fn look(&mut self, cx: &mut Context<Self>) {
        let Some(recording) = &self.recording else {
            self.looked = true;
            return;
        };
        if !Workspace::of(cx).has("transcription") || being_made(recording) {
            self.looked = true;
            return cx.notify();
        }
        let input = TranscriptFindInput {
            recording: Some(recording.id.clone()),
            source_revision: Some(recording.revision),
            call: None,
        };
        cx.call::<TranscriptFind>(input, |this, answer, cx| {
            let found = match answer {
                Ok(found) => found.transcript,
                Err(error) => {
                    this.transcript.take(Err(error));
                    return cx.notify();
                }
            };
            // An answer that comes after a transcript was made here says nothing new.
            if this.id.is_some() {
                return;
            }
            match found {
                Some(id) => {
                    (this.id, this.looked) = (Some(id), true);
                    this.read(cx);
                }
                None if this.comes() && this.looks < LOOKS => {
                    this.looks += 1;
                    this.again = Some(later(PAUSE, cx, Self::look));
                }
                None => this.looked = true,
            }
            cx.notify();
        });
    }

    /// Shows a transcript that was read already, at the passage that was cited.
    pub fn show(
        &mut self,
        transcript: Transcript,
        segment: Option<String>,
        how: Option<How>,
        cx: &mut Context<Self>,
    ) {
        self.id = Some(transcript.id.clone());
        self.looked = true;
        self.how = how;
        let latest = transcript.latest_revision.unwrap_or(transcript.revision);
        self.revision = (transcript.revision != latest).then_some(transcript.revision);
        self.take(transcript, cx);
        if let Some(segment) = segment {
            self.focus(&segment, cx);
        }
    }

    pub(super) fn read(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.id.clone() else {
            return;
        };
        let input = TranscriptGetInput {
            transcript: id.clone(),
            revision: self.revision,
        };
        let name = format!("{id} {}", self.revision.unwrap_or_default());
        cx.read::<TranscriptGet>(&name, input, |this, answer, cx| match answer {
            Ok(transcript) => this.take(transcript, cx),
            Err(error) => this.transcript.take(Err(error)),
        });
    }

    fn take(&mut self, transcript: Transcript, cx: &mut Context<Self>) {
        let speakers = transcript.segments.iter();
        let speakers = speakers.filter_map(|one| one.speaker.confirmed_user_id.clone());
        let people: Vec<_> = speakers
            .chain(transcript.edited.as_ref().map(|edited| edited.by.clone()))
            .collect();
        self.names.update(cx, |names, cx| names.want(people, cx));
        let runs = matches!(transcript.state.as_str(), "queued" | "running");
        if transcript.state != "ready" {
            self.read_task(&transcript.id, cx);
        }
        self.transcript = Loaded::Ready(transcript);
        self.arrange(cx);
        if runs {
            self.again = Some(later(PAUSE, cx, Self::read));
        }
        cx.notify();
    }

    /// The transcript's work is a task of the same id. It says where in the queue it is, and when it is tried again.
    fn read_task(&mut self, id: &str, cx: &mut Context<Self>) {
        let input = TaskGetInput { id: id.into() };
        cx.call::<TaskGet>(input, |this, answer, cx| {
            this.task = answer.ok();
            cx.notify();
        });
    }

    /// Lists the passages that are to be shown.
    fn arrange(&mut self, cx: &mut Context<Self>) {
        let Some(transcript) = self.transcript.ready() else {
            return;
        };
        let rows = match &self.shown {
            Shown::All => transcript.segments.clone(),
            Shown::Uncited(ids) => {
                let segments = transcript.segments.iter();
                let uncited = segments.filter(|one| ids.contains(&one.segment_id));
                uncited.cloned().collect()
            }
            Shown::Matching { .. } => return,
        };
        self.set_rows(rows, cx);
    }

    fn set_rows(&mut self, rows: Vec<Segment>, cx: &mut Context<Self>) {
        let same = rows.len() == self.rows.len();
        self.rows = rows;
        if same {
            self.list.remeasure();
        } else {
            self.list.reset(self.rows.len());
        }
        cx.notify();
    }

    pub fn show_all(&mut self, cx: &mut Context<Self>) {
        self.shown = Shown::All;
        self.unsearched = None;
        self.arrange(cx);
    }

    /// Lists only the passages the minutes do not name, or all of them again.
    pub fn show_uncited(&mut self, ids: HashSet<String>, cx: &mut Context<Self>) {
        self.shown = match self.shown {
            Shown::Uncited(_) => Shown::All,
            _ => Shown::Uncited(ids),
        };
        self.arrange(cx);
    }
    pub fn shows_uncited(&self) -> bool {
        matches!(self.shown, Shown::Uncited(_))
    }

    /// Goes to a passage: it is marked, and stands in view.
    pub fn focus(&mut self, segment: &str, cx: &mut Context<Self>) {
        let at = |rows: &[Segment]| rows.iter().position(|one| one.segment_id == segment);
        if at(&self.rows).is_none() {
            self.show_all(cx);
        }
        if let Some(at) = at(&self.rows) {
            self.focused = Some(segment.to_owned());
            self.list.remeasure();
            self.list.scroll_to(gpui::ListOffset {
                item_ix: at.saturating_sub(1),
                offset_in_item: px(0.),
            });
        }
        cx.notify();
    }

    pub fn segment(&self, id: &str) -> Option<&Segment> {
        let segments = &self.transcript.ready()?.segments;
        segments.iter().find(|segment| segment.segment_id == id)
    }

    fn find(&mut self, cx: &mut Context<Self>) {
        let words = self.search.read(cx).value().trim().to_owned();
        if words.is_empty() {
            return self.show_all(cx);
        }
        self.unsearched = None;
        self.shown = Shown::Matching { words, next: None };
        self.find_more(cx);
    }

    fn find_more(&mut self, cx: &mut Context<Self>) {
        let (Shown::Matching { words, next }, Some(transcript)) =
            (&self.shown, self.transcript.ready())
        else {
            return;
        };
        let input = TranscriptSearchInput {
            transcript: transcript.id.clone(),
            revision: transcript.revision,
            query: words.clone(),
            cursor: next.clone(),
            limit: Some(MATCHES),
        };
        let (asked, first) = (words.clone(), next.is_none());
        cx.call::<TranscriptSearch>(input, move |this, answer, cx| {
            let Shown::Matching { words, next } = &mut this.shown else {
                return;
            };
            if *words != asked {
                return;
            }
            match answer {
                Ok(answer) => {
                    *next = answer.next_cursor;
                    let mut rows = if first {
                        vec![]
                    } else {
                        std::mem::take(&mut this.rows)
                    };
                    rows.extend(answer.segments);
                    this.set_rows(rows, cx);
                }
                Err(error) => {
                    *next = None;
                    this.unsearched = Some(cx.problem(&error));
                }
            }
            cx.notify();
        });
    }

    fn turn_to(&mut self, revision: i64, cx: &mut Context<Self>) {
        let latest = self.transcript.ready().and_then(|it| it.latest_revision);
        self.revision = (Some(revision) != latest).then_some(revision);
        (self.correcting, self.how) = (None, None);
        self.shown = Shown::All;
        self.read(cx);
    }

    /// Reads the latest again, after a correction made it.
    pub(super) fn read_latest(&mut self, cx: &mut Context<Self>) {
        (self.revision, self.how) = (None, None);
        self.read(cx);
    }

    fn create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(recording) = &self.recording else {
            return;
        };
        self.busy = true;
        let input = TranscriptCreateInput {
            recording: recording.id.clone(),
        };
        cx.call_in::<TranscriptCreate>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    this.id = Some(answer.transcript);
                    this.read(cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }

    fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(transcript) = self.transcript.ready() else {
            return;
        };
        let input = TranscriptExportInput {
            transcript: transcript.id.clone(),
            expected_revision: transcript.revision,
        };
        cx.call_in::<TranscriptExport>(window, input, |_, answer, window, cx| match answer {
            Ok(answer) => save_text("meeting-transcript.vtt", answer.webvtt, window, cx),
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    fn file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(transcript) = self.transcript.ready() else {
            return;
        };
        let input = TranscriptFileInput {
            transcript: transcript.id.clone(),
            expected_revision: Some(transcript.revision),
            share_with_invitees: Some(false),
        };
        cx.call_in::<TranscriptFile>(window, input, |this, answer, window, cx| match answer {
            Ok(answer) => {
                let name = [("name", answer.name.into())];
                toast(cx.text_with("meet.detail.saved", &name), window, cx);
                this.read(cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }
}
