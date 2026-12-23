//! Help with what is being written: a draft from a few words, corrections to take or leave one by one, and the same in
//! another tone. Nothing is put into the mail before it is taken.

use super::Composer;
use crate::known::Change;
use gpui::{
    Context, Div, Entity, HighlightStyle, InteractiveText, SharedString, StrikethroughStyle,
    StyledText, UnderlineStyle, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Selectable, Sizable,
    button::{Button, ButtonVariants},
    input::{InputEvent, Textarea, TextareaState},
    scroll::ScrollableElement,
};
use ows_api::mail::{
    AiDraft, AiDraftInput, DraftProofread, DraftProofreadInput, DraftSuggest, DraftSuggestInput,
};
use ows_ui::{
    Answer, Calls, Named, Paints, Words,
    parts::{column, icon_button, quiet, row, waiting},
};
use std::{collections::BTreeSet, ops::Range};

/// As many letters as the server reads at once.
const PROOFREAD: usize = 4_000;
const TONES: [&str; 4] = ["formalize", "elaborate", "shorten", "polish"];

#[derive(Clone, Copy, PartialEq)]
enum Way {
    Write,
    Correct,
    /// Into another tone: its place among them.
    Refine(usize),
}
/// What was proposed.
struct Proposal {
    way: Way,
    text: String,
    notices: Vec<String>,
    /// The text it is about, and what changes where in it, in bytes.
    of: String,
    changes: Vec<(Range<usize>, String)>,
}
#[derive(Default)]
pub struct Writing {
    open: bool,
    prompt: Option<Entity<TextareaState>>,
    going: Option<Way>,
    proposal: Option<Proposal>,
    /// The changes that are not taken.
    skipped: BTreeSet<usize>,
    problem: Option<SharedString>,
    /// Counts what is asked: an answer to something else is dropped.
    turn: usize,
    _typed: Option<gpui::Subscription>,
}

/// The server counts letters as JavaScript does.
fn in_bytes(text: &str, changes: &[Change]) -> Vec<(Range<usize>, String)> {
    let place = |units: i64| {
        let mut left = units.max(0) as usize;
        for (at, letter) in text.char_indices() {
            if left == 0 {
                return at;
            }
            left = left.saturating_sub(letter.len_utf16());
        }
        text.len()
    };
    let changes = changes.iter();
    changes
        .map(|one| (place(one.start)..place(one.end), one.replacement.clone()))
        .collect()
}
/// The text with the changes that are taken.
fn corrected(text: &str, changes: &[(Range<usize>, String)], skipped: &BTreeSet<usize>) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for (at, (place, new)) in changes.iter().enumerate() {
        if skipped.contains(&at) || place.start < from {
            continue;
        }
        out.push_str(&text[from..place.start]);
        out.push_str(new);
        from = place.end;
    }
    out + &text[from..]
}

impl Composer {
    /// Whether a model can help: asked of the server, which says why not.
    fn helps(&self) -> Option<Result<(), SharedString>> {
        let writing = self.status.as_ref()?.writing.as_ref()?;
        Some(match writing.state.as_str() {
            "ready" => Ok(()),
            _ => Err(writing.reason.clone().unwrap_or_default().into()),
        })
    }
    pub(super) fn draw_help_button(&self, cx: &mut Context<Self>) -> Option<Button> {
        // As the page does, what cannot help is not shown.
        self.helps()?.ok()?;
        let button = icon_button(
            "writing-help",
            "diamond_shine",
            cx.text("mail.writing.title"),
        )
        .selected(self.writing.open)
        .on_click(cx.listener(|this, _, window, cx| this.turn_writing(window, cx)));
        Some(button.named("writing-help"))
    }
    fn turn_writing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let turn = self.writing.turn + 1;
        let open = !self.writing.open;
        self.writing = Writing {
            open,
            turn,
            ..Writing::default()
        };
        if open {
            let hint = cx.text("mail.writing.prompt");
            let prompt = cx.new(|cx| TextareaState::new(window, cx).placeholder(hint));
            prompt.update(cx, |prompt, cx| prompt.focus(window, cx));
            self.writing._typed = Some(cx.subscribe(&prompt, |_, _, event, cx| {
                if let InputEvent::Change = event {
                    cx.notify();
                }
            }));
            self.writing.prompt = Some(prompt);
        }
        cx.notify();
    }

    fn ask_writing(&mut self, way: Way, cx: &mut Context<Self>) {
        let text = self.editor.read(cx).rich().text.clone();
        let prompt = self.writing.prompt.as_ref();
        let prompt = prompt.map(|prompt| prompt.read(cx).value().trim().to_owned());
        let prompt = prompt.unwrap_or_default();
        if self.writing.going.is_some() || way == Way::Write && prompt.is_empty() {
            return;
        }
        self.writing.turn += 1;
        self.writing.going = Some(way);
        self.writing.proposal = None;
        self.writing.problem = None;
        self.writing.skipped.clear();
        let turn = self.writing.turn;
        let mailbox = self.mailbox.clone();
        let subject = self.subject.read(cx).value().trim().to_owned();
        let recipients = self.everyone(cx);
        let ask = move |api: ows_client::Api| -> Answer<Proposal> {
            let (text_of, of) = (text.clone(), text);
            Ok(match way {
                Way::Write => {
                    let got = api.call::<DraftSuggest>(&DraftSuggestInput { mailbox, prompt })?;
                    Proposal {
                        way,
                        text: got.text,
                        notices: got.notices,
                        of,
                        changes: vec![],
                    }
                }
                Way::Correct => {
                    let input = DraftProofreadInput {
                        body: text_of,
                        mailbox,
                    };
                    let got = api.call::<DraftProofread>(&input)?;
                    Proposal {
                        way,
                        changes: in_bytes(&of, &got.changes),
                        text: got.text,
                        notices: got.notices,
                        of,
                    }
                }
                Way::Refine(tone) => {
                    let got = api.call::<AiDraft>(&AiDraftInput {
                        action: Some(TONES[tone].to_owned()),
                        body: Some(text_of),
                        mailbox,
                        recipients: Some(recipients).filter(|all| !all.is_empty()),
                        subject: Some(subject).filter(|subject| !subject.is_empty()),
                        ..Default::default()
                    })?;
                    Proposal {
                        way,
                        text: got.text,
                        notices: got.notices,
                        of,
                        changes: vec![],
                    }
                }
            })
        };
        cx.work(ask, move |this, answer, cx| {
            if this.writing.turn != turn {
                return;
            }
            this.writing.going = None;
            match answer {
                Ok(proposal) => this.writing.proposal = Some(proposal),
                Err(error) => this.writing.problem = Some(cx.problem(&error)),
            }
            cx.notify();
        });
        cx.notify();
    }

    /// Puts the proposal into the mail: over the text, or in place of it.
    fn take_writing(&mut self, over: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(proposal) = self.writing.proposal.take() else {
            return;
        };
        let text = match proposal.way {
            Way::Correct => corrected(&proposal.of, &proposal.changes, &self.writing.skipped),
            _ => proposal.text,
        };
        self.editor.update(cx, |editor, cx| {
            if over {
                let gap = match editor.rich().text.as_str() {
                    "" => "",
                    text if text.starts_with('\n') => "",
                    _ => "\n\n",
                };
                editor.put_first(&format!("{text}{gap}"), window, cx);
            } else {
                editor.write_anew(&text, window, cx);
            }
        });
        self.turn_writing(window, cx);
    }

    pub(super) fn draw_writing(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let writing = &self.writing;
        let prompt = writing.prompt.as_ref().filter(|_| writing.open)?;
        let text = &self.editor.read(cx).rich().text;
        let (written, long) = (!text.trim().is_empty(), text.chars().count() > PROOFREAD);
        let busy = writing.going.is_some();
        let asked = !prompt.read(cx).value().trim().is_empty();
        let write = Button::new("write")
            .small()
            .primary()
            .disabled(busy || !asked)
            .label(cx.text("mail.writing.generate"))
            .on_click(cx.listener(|this, _, _, cx| this.ask_writing(Way::Write, cx)))
            .named("write");
        let correct = written.then(|| {
            Button::new("proofread")
                .small()
                .outline()
                .disabled(busy || long)
                .label(cx.text("mail.writing.proofread"))
                .on_click(cx.listener(|this, _, _, cx| this.ask_writing(Way::Correct, cx)))
                .named("proofread")
        });
        let tones = TONES
            .iter()
            .enumerate()
            .filter(|_| written)
            .map(|(at, tone)| {
                Button::new(*tone)
                    .small()
                    .ghost()
                    .disabled(busy)
                    .label(cx.text(&format!("mail.ai.refine.{tone}")))
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.ask_writing(Way::Refine(at), cx)),
                    )
                    .named(format!("refine {tone}"))
            });
        let tones: Vec<_> = tones.collect();
        let close = icon_button("close-writing", "close", cx.text("mail.read.close"))
            .on_click(cx.listener(|this, _, window, cx| this.turn_writing(window, cx)))
            .named("close-writing");
        let too_long = long.then(|| {
            quiet(
                cx.text_with(
                    "mail.writing.tooLong",
                    &[("count", (PROOFREAD as i64).into())],
                ),
                cx,
            )
        });
        let problem = writing.problem.clone();
        // It stands under the text and scrolls by itself, so that a long proposal is seen without searching for it.
        let inside = column()
            .gap(px(8.))
            .p(px(10.))
            .child(
                row()
                    .items_start()
                    .gap(px(6.))
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .child(Textarea::new(prompt).h(px(56.)))
                            .named("writing-prompt"),
                    )
                    .child(close),
            )
            .child(
                row()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(write)
                    .children(correct)
                    .children(tones),
            )
            .children(too_long)
            .children(busy.then(|| waiting(cx)))
            .children(problem.map(|problem| div().text_color(cx.paint().error).child(problem)))
            .children(
                writing
                    .proposal
                    .as_ref()
                    .map(|proposal| self.draw_proposal(proposal, window, cx)),
            );
        Some(
            div()
                .relative()
                .flex_none()
                .mx(px(16.))
                .mb(px(8.))
                .rounded(px(8.))
                .border_1()
                .border_color(cx.paint().outline_variant)
                .child(div().max_h(px(280.)).overflow_y_scrollbar().child(inside))
                .named("writing"),
        )
    }

    fn draw_proposal(&self, proposal: &Proposal, _: &mut Window, cx: &mut Context<Self>) -> Div {
        let corrects = proposal.way == Way::Correct;
        let skipped = &self.writing.skipped;
        let title = match proposal.way {
            Way::Correct if proposal.changes.is_empty() => cx.text("mail.writing.unchanged"),
            Way::Correct => cx.text("mail.writing.chooseCorrections"),
            Way::Refine(tone) => cx.text(&format!("mail.ai.refine.{}", TONES[tone])),
            Way::Write => cx.text("mail.writing.title"),
        };
        let words = if corrects {
            div().child(self.draw_changes(proposal, cx))
        } else {
            div().child(proposal.text.clone())
        };
        let take = |name: &'static str, text: &str, over: bool, main: bool| {
            let button = Button::new(name).small().label(cx.text(text));
            let button = if main {
                button.primary()
            } else {
                button.outline()
            };
            button
                .on_click(
                    cx.listener(move |this, _, window, cx| this.take_writing(over, window, cx)),
                )
                .named(name)
        };
        let actions = match proposal.way {
            Way::Write => vec![take("take-writing", "mail.writing.insert", true, true)],
            Way::Refine(_) => vec![
                take("replace-writing", "mail.ai.refine.replace", false, true),
                take("take-writing", "mail.writing.insert", true, false),
            ],
            Way::Correct if skipped.len() < proposal.changes.len() => {
                vec![take("replace-writing", "mail.writing.apply", false, true)]
            }
            Way::Correct => vec![],
        };
        let notices = proposal
            .notices
            .iter()
            .map(|notice| quiet(notice.clone(), cx));
        let notices: Vec<_> = notices.collect();
        column()
            .relative()
            .gap(px(6.))
            .p(px(8.))
            .rounded(px(6.))
            .bg(cx.paint().surface_container)
            .child(quiet(title, cx))
            .child(words)
            .children(notices)
            .child(row().gap(px(6.)).children(actions))
            .named("proposal")
    }
    /// The text with what changes in it: struck out and followed by the new words. A click takes a change or leaves it.
    fn draw_changes(&self, proposal: &Proposal, cx: &mut Context<Self>) -> InteractiveText {
        let paint = cx.paint();
        let (mut text, mut looks, mut places) = (String::new(), vec![], vec![]);
        let mut from = 0;
        for (at, (place, new)) in proposal.changes.iter().enumerate() {
            text.push_str(&proposal.of[from..place.start]);
            let taken = !self.writing.skipped.contains(&at);
            let start = text.len();
            text.push_str(&proposal.of[place.clone()]);
            let middle = text.len();
            if !new.is_empty() {
                text.push_str(new);
            }
            let old = HighlightStyle {
                color: Some(paint.on_surface_variant),
                strikethrough: taken.then(|| StrikethroughStyle {
                    thickness: px(1.),
                    color: Some(paint.error),
                }),
                ..Default::default()
            };
            let line = UnderlineStyle {
                thickness: px(1.),
                color: Some(paint.primary),
                wavy: false,
            };
            let fresh = HighlightStyle {
                color: Some(if taken {
                    paint.primary
                } else {
                    paint.on_surface_variant
                }),
                underline: taken.then_some(line),
                strikethrough: (!taken).then(|| StrikethroughStyle {
                    thickness: px(1.),
                    color: Some(paint.on_surface_variant),
                }),
                ..Default::default()
            };
            looks.push((start..middle, old));
            looks.push((middle..text.len(), fresh));
            places.push(start..text.len());
            from = place.end;
        }
        text.push_str(&proposal.of[from..]);
        looks.retain(|(place, _)| !place.is_empty());
        let view = cx.entity();
        InteractiveText::new("changes", StyledText::new(text).with_highlights(looks)).on_click(
            places,
            move |at, _, cx| {
                view.update(cx, |this, cx| {
                    if !this.writing.skipped.remove(&at) {
                        this.writing.skipped.insert(at);
                    }
                    cx.notify();
                });
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corrections_are_taken_one_by_one() {
        let change = |start, end, new: &str| Change {
            start,
            end,
            replacement: new.into(),
        };
        // The smile counts as two, as JavaScript counts it.
        let text = "\u{1f600} teh plan are ready";
        let changes = in_bytes(text, &[change(3, 6, "the"), change(12, 15, "is")]);
        assert_eq!(
            corrected(text, &changes, &BTreeSet::new()),
            "\u{1f600} the plan is ready"
        );
        assert_eq!(
            corrected(text, &changes, &BTreeSet::from([0])),
            "\u{1f600} teh plan is ready"
        );
    }
}
