//! Polls: asking one, and its card in the conversation, where people vote and see how the others did.

use crate::{form::Form, timeline::Timeline, wire::Room};
use gpui::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window,
    div, px, relative,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    radio::Radio,
};
use ows_api::chat;
use ows_ui::{
    Answer, Calls, Named, Paints, When, Words, Workspace,
    parts::{chip, column, quiet, row, symbol, toast, toast_problem},
};

/// What a poll or a question may be answered with: at most ten, each a line of its own.
const OPTIONS: [&str; 10] = [
    "option-1",
    "option-2",
    "option-3",
    "option-4",
    "option-5",
    "option-6",
    "option-7",
    "option-8",
    "option-9",
    "option-10",
];

/// Asks the question, what may be answered and how, and posts the poll.
pub fn ask_poll(room: &Room, thread: Option<String>, window: &mut Window, cx: &mut App) {
    let mut form = Form::new().line(
        "question",
        cx.text("chat.poll.questionField"),
        "",
        window,
        cx,
    );
    for (at, name) in OPTIONS.into_iter().enumerate() {
        let number = i64::try_from(at + 1).unwrap_or(0);
        let label = cx.text_with("chat.poll.optionLabel", &[("number", number.into())]);
        form = form.line(name, label, "", window, cx);
        if at > 1 {
            // Another line comes into sight once the ones before it are filled.
            form = form.only_if(move |form, cx| {
                OPTIONS[..at]
                    .iter()
                    .all(|before| !form.text(before, cx).is_empty())
            });
        }
    }
    let anonymous = Some(cx.text("chat.poll.anonymousMeans"));
    let form = form
        .switch("multiple", cx.text("chat.poll.multiple"), false, None, None)
        .switch(
            "anonymous",
            cx.text("chat.poll.anonymous"),
            false,
            anonymous,
            None,
        )
        .line(
            "close-in",
            cx.text("chat.poll.closeInField"),
            "",
            window,
            cx,
        );
    let conversation = room.id.clone();
    form.open(
        cx.text("chat.poll.createTitle"),
        cx.text("chat.poll.createSubmit"),
        move |form, window, cx| {
            let question = form.text("question", cx);
            let options: Vec<_> = OPTIONS.iter().map(|name| form.text(name, cx)).collect();
            let options: Vec<_> = options
                .into_iter()
                .filter(|words| !words.is_empty())
                .collect();
            if question.is_empty() || options.len() < 2 {
                return form.refuse(cx.text("chat.poll.incomplete"), cx);
            }
            let input = chat::PollCreateInput {
                conversation: conversation.clone(),
                thread: thread.clone(),
                question,
                options,
                multiple: Some(form.is("multiple")),
                anonymous: Some(form.is("anonymous")),
                closes_at: None,
                close_in_minutes: form.number("close-in", cx),
            };
            form.send::<chat::PollCreate>(input, window, cx, |_, _, _| {});
        },
        window,
        cx,
    );
}

/// The frame of a card in a conversation: what it is, a state where it has one, and what stands below.
pub fn card(
    icon: &str,
    title: &str,
    about: String,
    state: Option<SharedString>,
    cx: &App,
) -> gpui::Div {
    let paint = cx.paint();
    column()
        .relative()
        .w(px(420.))
        .max_w_full()
        .gap(px(8.))
        .p(px(12.))
        .my(px(4.))
        .border_1()
        .border_color(paint.outline_variant)
        .rounded(px(10.))
        .bg(paint.surface)
        .child(
            row()
                .items_start()
                .gap(px(8.))
                .child(symbol(icon).size(px(20.)))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .child(title.to_owned()),
                        )
                        .children((!about.is_empty()).then(|| quiet(about, cx))),
                )
                .children(state.map(|state| {
                    chip(
                        state,
                        paint.surface_container_high,
                        paint.on_surface_variant,
                    )
                })),
        )
}

/// An answer with how many gave it, drawn as a bar behind its words.
pub fn share(words: AnyElement, count: i64, percent: i64, own: bool, cx: &App) -> gpui::Div {
    let paint = cx.paint();
    let told = cx.text_with(
        "chat.poll.voteCount",
        &[("count", count.into()), ("pct", percent.into())],
    );
    let part = percent.clamp(0, 100) as f32 / 100.;
    let fill = if own {
        paint.primary_container
    } else {
        paint.surface_container_high
    };
    div()
        .relative()
        .w_full()
        .rounded(px(6.))
        .overflow_hidden()
        .bg(paint.surface_container)
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .h_full()
                .w(relative(part))
                .bg(fill),
        )
        .child(
            row()
                .relative()
                .min_h(px(32.))
                .px(px(8.))
                .gap(px(8.))
                .child(div().flex_1().min_w_0().child(words))
                .child(quiet(told, cx).flex_none()),
        )
}
pub fn percent(part: i64, of: i64) -> i64 {
    if of <= 0 {
        0
    } else {
        (part as f64 * 100. / of as f64).round() as i64
    }
}

impl Timeline {
    /// What came of voting, closing or answering: the message as it is now.
    pub fn acted(
        &mut self,
        message: &str,
        answer: Answer<()>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.busy.remove(message);
        match answer {
            Ok(()) => self.read_one(message, cx),
            Err(error) => toast_problem(&error, window, cx),
        }
        cx.notify();
    }
    fn vote(
        &mut self,
        poll: &chat::poll_get::Poll,
        options: Vec<i64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let input = chat::PollVoteInput {
            conversation: poll.conversation.clone(),
            poll: poll.id.clone(),
            options,
        };
        let message = poll.message_id.clone();
        self.picked.remove(&poll.id);
        self.busy.insert(message.clone());
        cx.call_in::<chat::PollVote>(window, input, move |this, answer, window, cx| {
            this.acted(&message, answer.map(|_| ()), window, cx);
        });
        cx.notify();
    }

    pub fn poll_card(&self, poll: &chat::poll_get::Poll, cx: &mut Context<Self>) -> AnyElement {
        let me = &Workspace::of(cx).me.user.id;
        let open = poll.state == "open";
        let manages = poll.created_by == *me || self.room.role.as_deref() == Some("manager");
        let sealed = poll.anonymous && poll.has_voted;
        // Several answers, and those nobody can take back, are given with a button; one is given with a click.
        let gathers = poll.multiple || poll.anonymous;
        let mine = poll.my_votes.clone().unwrap_or_default();
        let picked = self.picked.get(&poll.id).cloned();
        let picked = picked.unwrap_or_else(|| mine.clone());
        let busy = self.busy.contains(&poll.message_id);
        let votes: i64 = poll.options.iter().map(|option| option.count).sum();
        let of = if poll.multiple {
            poll.total_voters
        } else {
            votes
        };

        let mut about = vec![cx.text(if poll.multiple {
            "chat.poll.multiBadge"
        } else {
            "chat.poll.singleBadge"
        })];
        about.extend(poll.anonymous.then(|| cx.text("chat.poll.anonymousBadge")));
        if let Some(at) = poll.closes_at.filter(|_| open) {
            let time = cx.clock().short(at);
            about.push(cx.text_with("chat.poll.closesAt", &[("time", (&time).into())]));
        }
        let state = cx.text(&format!("chat.poll.state.{}", poll.state));

        let options = poll.options.iter().map(|option| {
            let at = option.index;
            let own = if gathers && open && !sealed {
                picked.contains(&at)
            } else {
                mine.contains(&at)
            };
            let (poll_now, picked) = (poll.clone(), picked.clone());
            let id = SharedString::from(format!("{} {at}", poll.id));
            let words = SharedString::from(option.text.clone());
            let pick = cx.listener(move |this, _: &bool, window, cx| {
                if !gathers {
                    let options = if own { vec![] } else { vec![at] };
                    return this.vote(&poll_now, options, window, cx);
                }
                let mut picked = picked.clone();
                if !poll_now.multiple {
                    picked = vec![at];
                } else if own {
                    picked.retain(|kept| *kept != at);
                } else {
                    picked.push(at);
                    picked.sort_unstable();
                }
                this.picked.insert(poll_now.id.clone(), picked);
                cx.notify();
            });
            let words = if !open || sealed {
                row()
                    .gap(px(6.))
                    .children(own.then(|| symbol("check").size(px(16.))))
                    .child(words)
                    .into_any_element()
            } else if poll.multiple {
                Checkbox::new(id)
                    .label(words)
                    .checked(own)
                    .disabled(busy)
                    .on_click(pick)
                    .into_any_element()
            } else {
                Radio::new(id)
                    .label(words)
                    .checked(own)
                    .disabled(busy)
                    .on_click(pick)
                    .into_any_element()
            };
            let voters = option
                .voters
                .iter()
                .flatten()
                .map(|id| self.room.name_of(id, cx));
            let voters: Vec<SharedString> = voters.collect();
            let voters = (!poll.anonymous && !voters.is_empty())
                .then(|| quiet(voters.join(", "), cx).px(px(8.)));
            column()
                .child(share(
                    words,
                    option.count,
                    percent(option.count, of),
                    own,
                    cx,
                ))
                .children(voters)
                .named(format!("vote {}", option.text))
                .into_any_element()
        });
        let options: Vec<_> = options.collect();

        let cast = (open && gathers && !sealed).then(|| {
            let (poll, options) = (poll.clone(), picked.clone());
            Button::new(SharedString::from(format!("cast {}", poll.id)))
                .primary()
                .small()
                .label(cx.text("chat.poll.castVote"))
                .disabled(busy || options.is_empty())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.vote(&poll, options.clone(), window, cx)
                }))
                .named("cast-vote")
        });
        let manage = (open && manages).then(|| {
            let (remind, close) = (poll.clone(), poll.clone());
            let remind = Button::new(SharedString::from(format!("remind {}", poll.id)))
                .link()
                .small()
                .label(cx.text("chat.poll.remind"))
                .on_click(cx.listener(move |_, _, window, cx| {
                    let input = chat::PollRemindInput {
                        conversation: remind.conversation.clone(),
                        poll: remind.id.clone(),
                    };
                    cx.call_in::<chat::PollRemind>(window, input, |_, answer, window, cx| {
                        match answer {
                            Ok(told) if told.pending_count > 0 => {
                                let count = [("count", told.pending_count.into())];
                                toast(cx.text_with("chat.poll.reminded", &count), window, cx);
                            }
                            Ok(_) => toast(cx.text("chat.poll.everyoneVoted"), window, cx),
                            Err(error) => toast_problem(&error, window, cx),
                        }
                    });
                }))
                .named("remind-poll");
            let close = Button::new(SharedString::from(format!("close {}", poll.id)))
                .link()
                .small()
                .label(cx.text("chat.poll.close"))
                .on_click(cx.listener(move |_, _, window, cx| {
                    let input = chat::PollCloseInput {
                        conversation: close.conversation.clone(),
                        poll: close.id.clone(),
                    };
                    let message = close.message_id.clone();
                    cx.call_in::<chat::PollClose>(
                        window,
                        input,
                        move |this, answer, window, cx| {
                            this.acted(&message, answer.map(|_| ()), window, cx);
                        },
                    );
                }))
                .named("close-poll");
            row().gap(px(4.)).child(remind).child(close)
        });
        let said = (sealed && open).then(|| quiet(cx.text("chat.poll.anonVoted"), cx));
        let total = cx.text_with(
            "chat.poll.votersTotal",
            &[("count", poll.total_voters.into())],
        );
        card(
            "ballot",
            &poll.question,
            about.join(" \u{b7} "),
            Some(state),
            cx,
        )
        .children(options)
        .children(said)
        .child(
            row()
                .flex_wrap()
                .justify_between()
                .gap(px(8.))
                .child(quiet(total, cx))
                .child(row().gap(px(4.)).children(manage).children(cast)),
        )
        .named(format!("poll {}", poll.question))
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn a_share_of_nothing_is_nothing() {
        assert_eq!((percent(1, 3), percent(2, 3), percent(0, 0)), (33, 67, 0));
    }
}
