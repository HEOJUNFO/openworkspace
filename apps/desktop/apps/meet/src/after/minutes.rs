//! The minutes of a meeting: drafted from its transcript, each point with the passages it rests on, and turned into a
//! document and to-dos.

use super::{files::save_text, has_notes, later, points::Draft, transcript::Speech};
use crate::page::{
    names::Names,
    parts::{link, note, section, trouble},
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, IntoElement, ParentElement, Render, Styled,
    Subscription, Window, div, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
    scroll::ScrollableElement,
};
use ows_api::{
    copilot::{FeedbackDelete, FeedbackDeleteInput, FeedbackSubmit, FeedbackSubmitInput},
    minutes::{
        SummaryExport, SummaryExportInput, SummaryFind, SummaryFindInput, SummaryGenerate,
        SummaryGenerateInput, SummaryGet, SummaryGetInput, SummaryPropose, SummaryProposeInput,
        SummaryShare, SummaryShareInput,
        summary_get::{EvidenceItem, StructuredResultItem, Summary},
    },
    office::{MinutesCreate, MinutesCreateInput},
    recording::recording_get::Recording,
    transcription::transcript_get::{Segment, Transcript},
};
use ows_ui::{
    Calls, Loaded, Named, Route, Words, Workspace, open,
    parts::{
        Ask, column, failed, icon_button, menu_item, quiet, row, symbol, toast, toast_problem,
        waiting_rows,
    },
    pick::People,
};
use std::collections::HashSet;

const LOOKS: usize = 15;
const PAUSE: u64 = 2;

pub struct Minutes {
    pub(super) speech: Entity<Speech>,
    pub(super) names: Entity<Names>,
    /// The transcript they are drafted from, and which revision of it.
    transcript: String,
    revision: i64,
    /// Whether they come by themselves, so that waiting for them makes sense.
    come: bool,
    id: Option<String>,
    may_generate: bool,
    looked: bool,
    looks: usize,
    pub(super) summary: Loaded<Summary>,
    pub(super) draft: Option<Draft>,
    /// The point that was asked for by a link.
    pub(super) chosen: Option<usize>,
    /// What the person thought of them: the id it was kept under, and whether they are good.
    verdict: Option<(String, bool)>,
    busy: bool,
    /// The next look, while they are being drafted.
    again: Option<gpui::Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Minutes {
    pub fn new(
        recording: Option<&Recording>,
        transcript: &Transcript,
        speech: Entity<Speech>,
        names: Entity<Names>,
        cx: &mut Context<Self>,
    ) -> Self {
        let owns = |it: &Recording| it.you.role.as_deref() == Some("owner") && has_notes(it);
        let subscriptions = vec![
            cx.observe(&speech, |_, _, cx| cx.notify()),
            cx.observe(&names, |_, _, cx| cx.notify()),
            cx.follow(&["minutes.", "todos."], |this, cx| {
                if this.id.is_some() {
                    this.read(cx);
                } else {
                    this.look(cx);
                }
            }),
        ];
        let mut this = Self {
            speech,
            names,
            transcript: transcript.id.clone(),
            revision: transcript.revision,
            come: transcript.edited.is_none() && recording.is_some_and(owns),
            id: None,
            may_generate: false,
            looked: false,
            looks: 0,
            summary: Loaded::Waiting,
            draft: None,
            chosen: None,
            verdict: None,
            busy: false,
            again: None,
            _subscriptions: subscriptions,
        };
        this.look(cx);
        this
    }

    /// Whether these are the minutes of a transcript as it is read now.
    pub fn of(&self, transcript: &Transcript) -> bool {
        self.transcript == transcript.id && self.revision == transcript.revision
    }

    /// Marks the point a link names.
    pub fn choose(&mut self, item: Option<usize>, cx: &mut Context<Self>) {
        self.chosen = item;
        cx.notify();
    }

    fn look(&mut self, cx: &mut Context<Self>) {
        let input = SummaryFindInput {
            transcript: self.transcript.clone(),
            revision: Some(self.revision),
        };
        cx.call::<SummaryFind>(input, |this, answer, cx| {
            let found = match answer {
                Ok(found) => found,
                Err(error) => {
                    this.summary.take(Err(error));
                    return cx.notify();
                }
            };
            // An answer that comes after minutes were asked for here says nothing new.
            if this.id.is_some() {
                return;
            }
            this.may_generate = found.can_generate == Some(true);
            match found.summary {
                Some(id) => {
                    (this.id, this.looked) = (Some(id), true);
                    this.read(cx);
                }
                None if this.come && this.looks < LOOKS => {
                    this.looks += 1;
                    this.again = Some(later(PAUSE, cx, Self::look));
                }
                None => this.looked = true,
            }
            cx.notify();
        });
    }

    pub(super) fn read(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.id.clone() else {
            return;
        };
        let input = SummaryGetInput {
            summary: id.clone(),
        };
        cx.read::<SummaryGet>(&id, input, |this, answer, cx| {
            if let Ok(summary) = &answer {
                let items = summary.structured_result.iter();
                let people = items.flat_map(|item| {
                    let suggested = item.suggested_owner.as_ref();
                    let suggested = suggested.and_then(|owner| owner.user.clone());
                    item.assignee_id.clone().into_iter().chain(suggested)
                });
                let people: Vec<_> = people.collect();
                this.names.update(cx, |names, cx| names.want(people, cx));
                if matches!(summary.state.as_str(), "queued" | "running") {
                    this.again = Some(later(PAUSE, cx, Self::read));
                }
            }
            this.summary.take(answer);
        });
    }

    fn generate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.busy = true;
        let input = SummaryGenerateInput {
            transcript: self.transcript.clone(),
            expected_revision: Some(self.revision),
        };
        cx.call_in::<SummaryGenerate>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    this.id = Some(answer.summary);
                    this.read(cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }

    fn export(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(summary) = self.id.clone() else {
            return;
        };
        let input = SummaryExportInput { summary };
        cx.call_in::<SummaryExport>(window, input, |_, answer, window, cx| match answer {
            Ok(answer) => save_text("meeting-minutes.md", answer.markdown, window, cx),
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    fn create_document(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(summary) = self.summary.ready() else {
            return;
        };
        let input = MinutesCreateInput {
            summary: summary.id.clone(),
            expected_revision: summary.revision,
        };
        self.busy = true;
        cx.call_in::<MinutesCreate>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(_) => toast(cx.text("meet.detail.documentMade"), window, cx),
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
        });
        cx.notify();
    }

    fn propose(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(summary) = self.summary.ready() else {
            return;
        };
        let input = SummaryProposeInput {
            summary: summary.id.clone(),
            expected_revision: summary.revision,
        };
        self.busy = true;
        cx.call_in::<SummaryPropose>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    let count = [("count", answer.actions.into())];
                    toast(
                        cx.text_with("meet.minutes.tasksProposed", &count),
                        window,
                        cx,
                    );
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
        });
        cx.notify();
    }

    /// Asks whom to let read what the minutes rest on, or whom no longer.
    fn ask_share(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let hint = cx.text("meet.minutes.evidenceEmployee");
        let me = Workspace::of(cx).me.user.id.clone();
        let person = cx.new(|cx| People::new(hint, window, cx).one().without([me]));
        let this = cx.entity();
        let shown = person.clone();
        let (gave, took) = (this.clone(), this);
        let asked = person.clone();
        Ask::new(
            cx.text("meet.minutes.evidenceAccess"),
            cx.text("meet.detail.share"),
        )
        .open(
            move |_, cx| {
                let one = shown.read(cx).chosen().first().cloned();
                let took = took.clone();
                let removes = one.map(|one| {
                    let name = [("name", (&one.name).into())];
                    let label = cx.text_with("meet.minutes.unshareEvidence", &name);
                    let this = took.clone();
                    let (id, name) = (one.id.clone(), one.name.clone());
                    link(
                        "unshare",
                        label,
                        move |_, window, cx| {
                            this.update(cx, |this, cx| {
                                this.share(id.clone(), name.clone(), false, window, cx);
                            });
                            gpui_component::WindowExt::close_dialog(window, cx);
                        },
                        cx,
                    )
                    .named("unshare")
                });
                column()
                    .gap(px(12.))
                    .child(quiet(cx.text("meet.minutes.evidenceScope"), cx))
                    .child(
                        div()
                            .relative()
                            .child(shown.clone())
                            .named("evidence-person"),
                    )
                    .children(removes)
                    .into_any_element()
            },
            move |window, cx| {
                let Some(one) = asked.read(cx).chosen().first().cloned() else {
                    return false;
                };
                gave.update(cx, |this, cx| {
                    this.share(one.id, one.name, true, window, cx);
                });
                true
            },
            window,
            cx,
        );
    }

    fn share(
        &mut self,
        user: String,
        name: String,
        shared: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(summary) = self.summary.ready() else {
            return;
        };
        let input = SummaryShareInput {
            summary: summary.id.clone(),
            expected_revision: summary.revision,
            user,
            shared,
        };
        cx.call_in::<SummaryShare>(window, input, move |_, answer, window, cx| match answer {
            Ok(_) => {
                let id = if shared {
                    "meet.minutes.evidenceGranted"
                } else {
                    "meet.minutes.evidenceRemoved"
                };
                toast(cx.text_with(id, &[("name", name.into())]), window, cx);
            }
            Err(error) => toast_problem(&error, window, cx),
        });
    }

    /// Says what the person thinks of the minutes. Saying the same again takes it back.
    fn judge(&mut self, good: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(output) = self.id.clone() else {
            return;
        };
        let before = self.verdict.take();
        if let Some((id, _)) = &before {
            let input = FeedbackDeleteInput { id: id.clone() };
            cx.call::<FeedbackDelete>(input, |_, _, _| {});
        }
        if before.is_some_and(|(_, was)| was == good) {
            return cx.notify();
        }
        let input = FeedbackSubmitInput {
            output_id: output,
            verdict: if good { "good" } else { "bad" }.into(),
            level: Some(2),
            channel: Some("page".into()),
            output_kind: Some("meeting_minutes".into()),
            ..Default::default()
        };
        cx.call_in::<FeedbackSubmit>(
            window,
            input,
            move |this, answer, window, cx| match answer {
                Ok(kept) => {
                    this.verdict = Some((kept.id, good));
                    toast(cx.text("meet.detail.thanks"), window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            },
        );
    }

    /// The passages a point rests on, where they still say what they said then.
    pub(super) fn cited(&self, item: &StructuredResultItem, cx: &gpui::App) -> Vec<Segment> {
        let speech = self.speech.read(cx);
        let cited = item.evidence.iter().filter_map(|cite| {
            let segment = speech.segment(&cite.segment_id)?;
            (cite.transcript_revision == self.revision && same_time(cite, segment))
                .then(|| segment.clone())
        });
        cited.collect()
    }

    fn uncited(&self, summary: &Summary, cx: &gpui::App) -> HashSet<String> {
        let items = summary.structured_result.iter();
        let cited: HashSet<_> = items
            .flat_map(|item| self.cited(item, cx))
            .map(|segment| segment.segment_id)
            .collect();
        let speech = self.speech.read(cx);
        let segments = speech.transcript.ready().into_iter();
        let segments = segments.flat_map(|transcript| &transcript.segments);
        let left = segments.filter(|segment| !segment.text.trim().is_empty());
        left.map(|segment| segment.segment_id.clone())
            .filter(|id| !cited.contains(id))
            .collect()
    }

    fn draw_menu(&self, summary: &Summary, cx: &mut Context<Self>) -> Option<AnyElement> {
        let you = summary.you.clone().unwrap_or_default();
        let (exports, shares) = (you.export, you.share_evidence == Some(true));
        if !exports && !shares {
            return None;
        }
        let this = cx.entity();
        let button = icon_button("minutes-more", "more_vert", cx.text("meet.home.options"));
        let menu = button.dropdown_menu(move |mut menu, _, cx| {
            if exports {
                let this = this.clone();
                menu = menu.item(
                    menu_item("markdown", "download", cx.text("meet.minutes.download")).on_click(
                        move |_, window, cx| this.update(cx, |this, cx| this.export(window, cx)),
                    ),
                );
            }
            if shares {
                let this = this.clone();
                menu = menu.item(
                    menu_item(
                        "evidence",
                        "person_add",
                        cx.text("meet.minutes.evidenceAccess"),
                    )
                    .on_click(move |_, window, cx| {
                        this.update(cx, |this, cx| this.ask_share(window, cx));
                    }),
                );
            }
            menu
        });
        let named = div().relative().child(menu).named("minutes-more");
        Some(named.into_any_element())
    }

    fn draw_actions(&self, summary: &Summary, cx: &mut Context<Self>) -> Div {
        let you = summary.you.clone().unwrap_or_default();
        let writes = Workspace::of(cx).has("exchange");
        let document = summary
            .document_ref
            .as_ref()
            .filter(|_| writes)
            .map(|file| {
                let route = Route::of(["file", &file.id]);
                Button::new("open-doc")
                    .small()
                    .outline()
                    .icon(symbol("description").size(px(16.)))
                    .label(cx.text("meet.minutes.openDoc"))
                    .on_click(move |_, window, cx| open(route.clone(), window, cx))
                    .named("open-doc")
            });
        let creates = (writes && you.create_document == Some(true)).then(|| {
            Button::new("create-doc")
                .small()
                .outline()
                .icon(symbol("note_add").size(px(16.)))
                .label(cx.text("meet.minutes.createDoc"))
                .loading(self.busy)
                .on_click(cx.listener(|this, _, window, cx| this.create_document(window, cx)))
                .named("create-doc")
        });
        let proposes = (you.propose_todos == Some(true)).then(|| {
            Button::new("propose")
                .small()
                .outline()
                .icon(symbol("task_alt").size(px(16.)))
                .label(cx.text("meet.minutes.proposeTasks"))
                .loading(self.busy)
                .on_click(cx.listener(|this, _, window, cx| this.propose(window, cx)))
                .named("propose")
        });
        row()
            .flex_wrap()
            .gap(px(8.))
            .children(document)
            .children(creates)
            .children(proposes)
    }

    fn draw_judging(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !Workspace::of(cx).has("copilot") {
            return None;
        }
        let said = self.verdict.as_ref().map(|(_, good)| *good);
        let button = |good: bool, id: &'static str, icon, label, cx: &mut Context<Self>| {
            icon_button(id, icon, cx.text(label))
                .toggled(said == Some(good))
                .on_click(cx.listener(move |this, _, window, cx| this.judge(good, window, cx)))
                .named(id)
        };
        Some(
            row()
                .gap(px(4.))
                .child(
                    div()
                        .flex_1()
                        .child(quiet(cx.text("meet.detail.judge"), cx)),
                )
                .child(button(true, "good", "thumb_up", "meet.detail.good", cx))
                .child(button(false, "bad", "thumb_down", "meet.detail.bad", cx)),
        )
    }

    fn draw_ready(&mut self, summary: &Summary, cx: &mut Context<Self>) -> Div {
        let items: Vec<_> = summary
            .structured_result
            .iter()
            .enumerate()
            .map(|(at, item)| self.draw_point(at, item, summary, cx))
            .collect();
        let none = items
            .is_empty()
            .then(|| quiet(cx.text("meet.minutes.empty"), cx));
        let uncited = self.uncited(summary, cx);
        let shows = self.speech.read(cx).shows_uncited();
        let left = (!uncited.is_empty()).then(|| {
            let count = [("count", uncited.len().into())];
            let label = if shows {
                cx.text("meet.detail.allPassages")
            } else {
                cx.text_with("meet.minutes.uncited", &count)
            };
            link(
                "uncited",
                label,
                cx.listener(move |this, _, _, cx| {
                    let uncited = uncited.clone();
                    this.speech
                        .update(cx, |speech, cx| speech.show_uncited(uncited, cx));
                }),
                cx,
            )
            .named("uncited")
        });
        let line = |icon: &str, text: String| {
            row()
                .items_start()
                .gap(px(8.))
                .child(symbol(icon).size(px(18.)).flex_none())
                .child(div().min_w_0().child(text))
        };
        let parked = summary.parked_items.iter().flatten();
        let parked: Vec<_> = parked
            .map(|item| line("bookmark", item.text.clone()))
            .collect();
        let asked = summary.open_questions.iter().flatten();
        let asked: Vec<_> = asked
            .map(|item| line("help", item.question.clone()))
            .collect();
        let count = [("count", parked.len().into())];
        let parked = (!parked.is_empty()).then(|| {
            column()
                .gap(px(6.))
                .child(section(cx.text_with("meet.agenda.parkedHeading", &count)))
                .children(parked)
        });
        let asked = (!asked.is_empty()).then(|| {
            column()
                .gap(px(6.))
                .child(section(cx.text("meet.sources.openQuestionsHeading")))
                .children(asked)
        });
        column()
            .gap(px(12.))
            .children(none)
            .children(items)
            .children(left)
            .children(parked)
            .children(asked)
            .child(self.draw_actions(summary, cx))
            .children(self.draw_judging(cx))
    }

    fn draw_state(&self, summary: &Summary, cx: &mut Context<Self>) -> Option<AnyElement> {
        if summary.model_access_denied == Some(true) {
            return Some(trouble(cx.text("meet.minutes.modelDenied"), cx));
        }
        let text = cx.text(&format!("meet.minutes.state.{}", summary.state));
        match summary.state.as_str() {
            "ready" => None,
            "failed" | "partial" => Some(trouble(text, cx)),
            _ => Some(note("hourglass", text, cx).into_any_element()),
        }
    }
}

fn same_time(cite: &EvidenceItem, segment: &Segment) -> bool {
    cite.start_ms == segment.start_ms && cite.end_ms == segment.end_ms
}

impl Render for Minutes {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ready = self.summary.ready().cloned();
        let menu = ready.as_ref().and_then(|it| self.draw_menu(it, cx));
        let body = match (&self.summary, ready) {
            (Loaded::Failed(error), _) => {
                let again = cx.listener(|this, _, _, cx| {
                    this.summary = Loaded::Waiting;
                    match this.id {
                        Some(_) => this.read(cx),
                        None => this.look(cx),
                    }
                    cx.notify();
                });
                failed(error, again, cx).into_any_element()
            }
            _ if self.id.is_none() && !self.looked => waiting_rows(3).into_any_element(),
            _ if self.id.is_none() && self.may_generate => column()
                .gap(px(10.))
                .child(quiet(cx.text("meet.minutes.destination"), cx))
                .child(
                    div().flex().child(
                        Button::new("generate-minutes")
                            .primary()
                            .label(cx.text("meet.minutes.generate"))
                            .loading(self.busy)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.generate(window, cx);
                            }))
                            .named("generate-minutes"),
                    ),
                )
                .into_any_element(),
            _ if self.id.is_none() => {
                quiet(cx.text("meet.detail.noMinutes"), cx).into_any_element()
            }
            (_, Some(summary)) => {
                let points = (summary.state == "ready").then(|| self.draw_ready(&summary, cx));
                column()
                    .gap(px(12.))
                    .children(self.draw_state(&summary, cx))
                    .children(points)
                    .into_any_element()
            }
            _ => waiting_rows(3).into_any_element(),
        };
        column()
            .relative()
            .size_full()
            .child(
                row()
                    .flex_none()
                    .h(px(44.))
                    .px(px(16.))
                    .pt(px(8.))
                    .child(div().flex_1().child(section(cx.text("meet.minutes.title"))))
                    .children(menu),
            )
            .child(
                div().flex_1().min_h_0().child(
                    column()
                        .size_full()
                        .overflow_y_scrollbar()
                        .px(px(16.))
                        .pb(px(16.))
                        .child(body),
                ),
            )
            .named("minutes")
    }
}
