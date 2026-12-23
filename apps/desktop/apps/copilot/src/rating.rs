//! What the person thinks of something the assistant wrote: good or bad, and what was wrong if they want to say.

use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Render, Styled, Window, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::copilot::{FeedbackDelete, FeedbackDeleteInput, FeedbackSubmit, FeedbackSubmitInput};
use ows_ui::{
    Answer, Calls, Named, Paints, Words,
    parts::{column, icon_button, quiet, row, toast, toast_problem},
};

const REASONS: [&str; 7] = [
    "inaccurate",
    "out_of_date",
    "missing_sources",
    "not_what_i_asked",
    "unsafe_or_inappropriate",
    "tone_or_style",
    "other",
];

pub struct Rating {
    output: String,
    /// What kind of thing it is, as the workspace calls it.
    kind: &'static str,
    verdict: &'static str,
    /// The kept record, which the next one replaces.
    record: Option<String>,
    reasons: Vec<&'static str>,
    /// Whether it still asks what was wrong.
    asks: bool,
}

impl Rating {
    pub fn new(output: String, kind: &'static str) -> Self {
        Self {
            output,
            kind,
            verdict: "",
            record: None,
            reasons: vec![],
            asks: false,
        }
    }

    fn rate(&mut self, verdict: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        if self.verdict == verdict {
            self.asks = verdict == "bad" && !self.asks;
            return cx.notify();
        }
        self.verdict = verdict;
        self.asks = verdict == "bad";
        self.reasons.clear();
        self.keep(window, cx);
    }

    /// Keeps what the person thinks. The new record takes the place of the one before.
    fn keep(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let reasons: Vec<_> = self.reasons.iter().map(|one| (*one).to_owned()).collect();
        let input = FeedbackSubmitInput {
            output_id: self.output.clone(),
            output_kind: Some(self.kind.into()),
            level: Some(2),
            channel: Some("page".into()),
            verdict: self.verdict.into(),
            reasons: (!reasons.is_empty()).then_some(reasons),
            ..Default::default()
        };
        let before = self.record.clone();
        cx.notify();
        cx.work_in(
            window,
            move |api| {
                let record = api.call::<FeedbackSubmit>(&input)?.id;
                if let Some(id) = before.filter(|before| *before != record) {
                    // The older one is only superfluous: it may stay.
                    drop(api.call::<FeedbackDelete>(&FeedbackDeleteInput { id }));
                }
                Ok(record)
            },
            |this, answer: Answer<String>, window, cx| match answer {
                Ok(record) => {
                    this.record = Some(record);
                    toast(cx.text("copilot.rating.thanks"), window, cx);
                }
                Err(error) => {
                    this.verdict = "";
                    this.asks = false;
                    toast_problem(&error, window, cx);
                }
            },
        );
    }

    /// The two buttons, for where other actions stand beside them.
    pub fn thumbs(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let marks = [
            ("good", "thumb_up", "copilot.rating.good"),
            ("bad", "thumb_down", "copilot.rating.bad"),
        ];
        let of = cx.entity_id();
        let marks = marks.map(|(verdict, icon, words)| {
            let button = icon_button((verdict, of), icon, cx.text(words)).small();
            let button = match self.verdict == verdict {
                true => button.secondary(),
                false => button,
            };
            let rate = cx.listener(move |this, _, window, cx| this.rate(verdict, window, cx));
            button.on_click(rate).named(verdict).into_any_element()
        });
        marks.into()
    }

    /// What was wrong, while it is asked.
    pub fn wrong(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !self.asks {
            return None;
        }
        let chips = REASONS.iter().map(|reason| {
            let chip = Button::new(*reason)
                .small()
                .label(cx.text(&format!("copilot.rating.reason.{reason}")));
            let chip = match self.reasons.contains(reason) {
                true => chip.primary(),
                false => chip.outline(),
            };
            chip.on_click(cx.listener(move |this, _, _, cx| {
                match this.reasons.contains(reason) {
                    true => this.reasons.retain(|one| one != reason),
                    false => this.reasons.push(reason),
                }
                cx.notify();
            }))
            .named(format!("reason {reason}"))
        });
        let chips: Vec<_> = chips.collect();
        let send = Button::new("rate")
            .primary()
            .small()
            .disabled(self.reasons.is_empty())
            .label(cx.text("copilot.rating.submitDetails"))
            .on_click(cx.listener(|this, _, window, cx| {
                this.asks = false;
                this.keep(window, cx);
            }));
        let skip = Button::new("rate-skip")
            .ghost()
            .small()
            .label(cx.text("copilot.rating.skip"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.asks = false;
                cx.notify();
            }));
        let ask = column()
            .id(("wrong", cx.entity_id()))
            .gap(px(8.))
            .p(px(12.))
            .rounded(px(8.))
            .bg(cx.paint().surface_container)
            .child(quiet(cx.text("copilot.rating.reasonsTitle"), cx))
            .child(row().flex_wrap().gap(px(6.)).children(chips))
            .child(
                row()
                    .gap(px(8.))
                    .child(send.named("rate"))
                    .child(skip.named("rate-skip")),
            );
        Some(ask.into_any_element())
    }
}

/// On its own, under something that has no other actions.
impl Render for Rating {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        column()
            .gap(px(8.))
            .child(row().gap(px(2.)).children(self.thumbs(cx)))
            .children(self.wrong(cx))
    }
}
