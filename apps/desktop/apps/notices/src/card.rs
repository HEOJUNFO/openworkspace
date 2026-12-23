//! The one card that appears by itself, whichever app is open: what is urgent at once, and the rest when the person
//! is free. The server decides both. Left alone, a card goes back into the list, unless it is urgent. The page's is
//! `modules/notifications/client/AttentionCard.tsx`.

use crate::{
    act::{self, LATER},
    detail::{Closed, Detail, warning},
    notice,
    pacing::Resume,
    quiet::{self, Quiet},
    words::{comparison, facts, safe, sentence, source, text, title},
};
use gpui::{
    AnyElement, AnyView, App, Context, Div, Entity, FocusHandle, FontWeight, IntoElement, Render,
    Role, SharedString, Subscription, Task, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
};
use ows_api::{
    Capability,
    notifications::{
        AttentionAct, AttentionActInput, AttentionCollapse, AttentionCollapseInput,
        AttentionDismiss, AttentionDismissInput, AttentionMutekind, AttentionMutekindInput,
        AttentionNextcard, AttentionNextcardInput, AttentionNextcardOutput, AttentionPresent,
        AttentionPresentInput, AttentionSnooze, AttentionSnoozeInput, NotificationRead,
        NotificationReadInput,
        attention_list::{Action, Item},
    },
};
use ows_ui::{
    Calls, Language, Named, Paints, When, Words, Workspace, open_link,
    parts::{column, icon_button, quiet as small, row, symbol, toast, toast_problem},
};
use std::{collections::HashSet, time::Duration};

/// How often it is asked again: a meeting ends and a "later" is over without a word.
const AGAIN: Duration = Duration::from_secs(30);

struct Card {
    next: AttentionNextcardOutput,
    resume: Resume,
    /// What the server was told is shown.
    presented: HashSet<String>,
    /// Whether the times of "later" are open.
    later: bool,
    hovered: bool,
    busy: bool,
    detail: Option<(Entity<Detail>, Subscription)>,
    focus: FocusHandle,
    /// Runs while the card is left alone.
    alone: Option<Task<()>>,
    _heard: Vec<Subscription>,
}

/// The view of `ows_ui::workspace::over`.
pub fn view(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| Card::new(window, cx)).into()
}

impl Card {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            next: AttentionNextcardOutput::default(),
            resume: Resume::None,
            presented: HashSet::new(),
            later: false,
            hovered: false,
            busy: false,
            detail: None,
            focus: cx.focus_handle(),
            alone: None,
            _heard: vec![],
        };
        if !Workspace::of(cx).has("notifications") {
            return this;
        }
        let kinds = &[
            "notifications.",
            "chat.preference.changed",
            "calendar.event.",
        ];
        let quiet = Quiet::of(cx);
        this._heard = vec![
            cx.follow(kinds, Self::read),
            cx.observe_in(&quiet, window, |this, quiet, _, cx| this.pause(&quiet, cx)),
            cx.observe_keystrokes(|this, event, window, cx| {
                let plain =
                    event.keystroke.key == "escape" && !event.keystroke.modifiers.modified();
                // A key that something else answered is not meant for the card.
                if plain && event.action.is_none() && !window.has_active_dialog(cx) {
                    this.escape(window, cx);
                }
            }),
        ];
        this.read(cx);
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor().timer(AGAIN).await;
                let asked = this.update(cx, |this: &mut Self, cx| this.read(cx));
                if asked.is_err() {
                    return;
                }
            }
        })
        .detach();
        this
    }

    /// Do not disturb began or ended.
    fn pause(&mut self, quiet: &Entity<Quiet>, cx: &mut Context<Self>) {
        if quiet.read(cx).until(cx.clock()).is_some() {
            self.resume = Resume::Quiet;
            self.next.item = None;
            self.later = false;
        }
        self.read(cx);
        cx.notify();
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let input = AttentionNextcardInput {
            resume: self.resume.window(),
        };
        cx.read::<AttentionNextcard>("", input, |this, answer, cx| {
            let Ok(next) = answer else {
                this.next.item = None;
                return cx.notify();
            };
            this.resume = std::mem::take(&mut this.resume).after(&next);
            let quiet = Quiet::of(cx);
            quiet.update(cx, |quiet, cx| {
                quiet.heard(next.paused_until, next.focus_until, cx);
            });
            let id = |of: &AttentionNextcardOutput| of.item.as_ref().map(|item| item.id.clone());
            if id(&this.next) != id(&next) {
                (this.later, this.hovered, this.alone) = (false, false, None);
            }
            if let Some(item) = &next.item
                && matches!(item.state.as_str(), "new" | "snoozed")
                && this.presented.insert(item.id.clone())
            {
                let id = item.id.clone();
                let input = AttentionPresentInput { id: id.clone() };
                cx.call::<AttentionPresent>(input, move |this, answer, _| {
                    if answer.is_err() {
                        this.presented.remove(&id);
                    }
                });
            }
            this.next = next;
            cx.notify();
        });
    }

    /// Lets the card go back into the list after a while, if nobody touches it. What is urgent stays.
    fn pace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let item = self.next.item.as_ref();
        let stays = item.is_none_or(|item| item.level == "P0")
            || self.later
            || self.hovered
            || self.busy
            || self.detail.is_some()
            || self.focus.contains_focused(window, cx)
            || window.has_active_dialog(cx);
        if stays {
            self.alone = None;
        } else if self.alone.is_none() {
            let seconds = self.next.card_collapse_seconds.max(5) as u64;
            self.alone = Some(cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_secs(seconds))
                    .await;
                let _ = this.update(cx, |this, cx| this.collapse(cx));
            }));
        }
    }
    fn collapse(&mut self, cx: &mut Context<Self>) {
        let Some(item) = self.next.item.take() else {
            return;
        };
        let input = AttentionCollapseInput {
            id: item.id,
            unshown: None,
        };
        cx.call::<AttentionCollapse>(input, |this, _, cx| this.read(cx));
        cx.notify();
    }
    fn escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.detail.take().is_some() || std::mem::take(&mut self.later) {
            return cx.notify();
        }
        let urgent = |item: &Item| item.level == "P0";
        if self.next.item.as_ref().is_some_and(|item| !urgent(item)) {
            if self.focus.contains_focused(window, cx) {
                window.blur(cx);
            }
            self.collapse(cx);
        }
    }

    /// Does something with the item. The next card comes with the answer.
    fn send<C: Capability>(
        &mut self,
        input: C::Input,
        done: impl FnOnce(&C::Output, &mut Window, &mut App) + 'static,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.call_in::<C>(window, input, |this, answer, window, cx| {
            this.busy = false;
            match answer {
                Ok(answer) => {
                    this.next.item = None;
                    done(&answer, window, cx);
                }
                Err(error) => toast_problem(&error, window, cx),
            }
            this.read(cx);
            cx.notify();
        });
        cx.notify();
    }
    fn act(&mut self, item: Item, action: Action, window: &Window, cx: &mut Context<Self>) {
        let input = AttentionActInput {
            id: item.id.clone(),
            action_id: action.id.clone(),
            via: "card".into(),
            ..Default::default()
        };
        self.send::<AttentionAct>(
            input,
            move |answer, window, cx| {
                let after = Item {
                    can_undo: answer.item.can_undo,
                    ..item
                };
                act::done(&after, &action, window, cx);
            },
            window,
            cx,
        );
    }
    fn dismiss(&mut self, id: String, window: &Window, cx: &mut Context<Self>) {
        let input = AttentionDismissInput { id: id.clone() };
        self.send::<AttentionDismiss>(
            input,
            |_, window, cx| act::dismissed(id, window, cx),
            window,
            cx,
        );
    }
    fn snooze(&mut self, id: String, after: i64, window: &Window, cx: &mut Context<Self>) {
        self.presented.remove(&id);
        let input = AttentionSnoozeInput {
            id,
            until: cx.clock().now().timestamp().as_millisecond() + after,
        };
        let said = cx.text("notices.attention.snoozed");
        self.send::<AttentionSnooze>(input, |_, window, cx| toast(said, window, cx), window, cx);
    }
    fn mute(&mut self, item: &Item, window: &Window, cx: &mut Context<Self>) {
        let input = AttentionMutekindInput {
            kind: item.kind.clone(),
            item_id: Some(item.id.clone()),
        };
        let said = cx.text("notices.attention.mutedKind");
        self.send::<AttentionMutekind>(input, |_, window, cx| toast(said, window, cx), window, cx);
    }
    fn show(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let detail = cx.new(|cx| Detail::new(id, window, cx));
        let closed = cx.subscribe(&detail, |this, _, _: &Closed, cx| {
            this.detail = None;
            this.read(cx);
            cx.notify();
        });
        self.detail = Some((detail, closed));
        cx.notify();
    }

    fn head(&self, item: &Item, cx: &mut Context<Self>) -> Div {
        let language = cx.language();
        let paint = cx.paint();
        let from = item.provenance.as_ref();
        let content = from.filter(|from| from.outside_org || from.trigger_kind == "content");
        let content = content.map(|from| {
            let id = if from.outside_org {
                "notices.attention.externalContent"
            } else {
                "notices.attention.contentTriggered"
            };
            let said = match &from.source_label {
                Some(label) => format!("{} \u{b7} {label}", cx.text(id)).into(),
                None => cx.text(id),
            };
            notice::note(said, cx).when(from.outside_org, |note| {
                note.bg(paint.warning_container)
                    .text_color(paint.on_warning_container)
            })
        });
        let face = match &item.personal_agent {
            Some(agent) => notice::agent_face(agent, 32.).into_any_element(),
            None => notice::mark("notifications", 32., cx).into_any_element(),
        };
        let id = item.id.clone();
        row()
            .items_start()
            .gap(px(10.))
            .child(face)
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(32.))
                    .flex_wrap()
                    .gap(px(6.))
                    .children(item.personal_agent.as_ref().map(|agent| {
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(agent.name.clone())
                    }))
                    .child(small(source(language, item), cx))
                    .children(notice::level(item, cx))
                    .children(notice::behalf(item, cx))
                    .children(content),
            )
            .child(
                icon_button("card-close", "close", cx.text("notices.attention.dismiss"))
                    .small()
                    .disabled(self.busy)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.dismiss(id.clone(), window, cx);
                    }))
                    .named("card-close"),
            )
    }

    /// The title, what it is about, and what was counted, each once.
    fn words(&self, item: &Item, cx: &App) -> Div {
        let language = cx.language();
        let paint = cx.paint();
        let title = title(language, item);
        let mut lines: Vec<SharedString> = vec![];
        // A to-do's title says already when it is due and how much it presses.
        let reason = item.level_reason.as_ref();
        let reason = reason.filter(|_| item.kind != "todos.task.due" || item.level == "P0");
        let counted = comparison(item).and(item.facts.as_ref());
        let counted = counted.map(|of| facts(language, of));
        if let Some(counted) = counted.filter(|counted| !counted.is_empty()) {
            let mut line = counted[..counted.len().min(2)]
                .iter()
                .map(SharedString::as_ref)
                .collect::<Vec<_>>()
                .join(" \u{b7} ");
            if counted.len() > 2 {
                let given = [("count", (counted.len() - 2).into())];
                line += &format!(" {}", cx.text_with("notices.attention.moreFacts", &given));
            }
            lines.push(line.into());
        } else {
            if let Some(body) = item
                .body
                .as_ref()
                .filter(|body| !body.is_empty())
                .or(reason)
            {
                lines.push(text(language, item, body));
            }
            lines.push(counted_line(language, item, cx).into());
        }
        let mut said = HashSet::from([title.clone(), SharedString::default()]);
        lines.retain(|line| said.insert(line.clone()));
        column()
            .gap(px(4.))
            .child(
                div()
                    .text_size(px(15.))
                    .font_weight(FontWeight::MEDIUM)
                    .line_clamp(3)
                    .child(title),
            )
            .children(lines.into_iter().map(|line| {
                div()
                    .line_clamp(4)
                    .text_size(px(13.))
                    .text_color(paint.on_surface_variant)
                    .child(line)
            }))
    }

    fn buttons(&self, item: &Item, cx: &mut Context<Self>) -> Div {
        let language = cx.language();
        let compare = comparison(item);
        let primary = main_action(item).cloned();
        let unread = item.requires_detail_review && item.opened_at.is_none();
        let direct = primary.filter(|_| !unread && compare.is_none());
        let id = item.id.clone();
        let muted = item.clone();
        let plain = |name: &'static str, label: SharedString, main: bool| {
            let button = Button::new(name).small().label(label).disabled(self.busy);
            if main {
                button.primary()
            } else {
                button.outline()
            }
        };
        // What an agent only tells leads to the conversation with it.
        let talk = safe(item.link.as_deref()).filter(|link| {
            item.personal_agent.is_some() && link.ends_with("#/chat/agent") && tells(item)
        });
        let read = match talk.map(str::to_owned) {
            Some(link) => {
                let done = item
                    .personal_agent
                    .as_ref()
                    .is_some_and(|it| it.state == "done");
                let label = if done {
                    "notices.attention.viewResult"
                } else {
                    "notices.attention.openConversation"
                };
                plain("card-details", cx.text(label), true).on_click(cx.listener(
                    move |this, _, window, cx| {
                        let input = NotificationReadInput {
                            ids: Some(vec![id.clone()]),
                            read: Some(true),
                            all: None,
                        };
                        let link = link.clone();
                        this.send::<NotificationRead>(
                            input,
                            move |_, window, cx| open_link(&link, window, cx),
                            window,
                            cx,
                        );
                    },
                ))
            }
            None => {
                let main = direct.is_none() && compare.is_none();
                plain(
                    "card-details",
                    cx.text("notices.attention.viewDetails"),
                    main,
                )
                .on_click(cx.listener(move |this, _, window, cx| this.show(id.clone(), window, cx)))
            }
        };
        let changes = compare.map(|link| {
            let label = sentence(language, "Compare changes");
            plain("card-compare", label, true)
                .on_click(move |_, window, cx| open_link(&link, window, cx))
                .named("card-compare")
        });
        let direct = direct.map(|action| {
            let label = sentence(language, &action.label);
            let item = item.clone();
            plain("card-act", label, true)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.act(item.clone(), action.clone(), window, cx);
                }))
                .named("card-act")
        });
        row()
            .gap(px(8.))
            .flex_wrap()
            .child(
                icon_button(
                    "card-mute",
                    "notifications_off",
                    cx.text("notices.attention.stopSuggesting"),
                )
                .small()
                .disabled(self.busy)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.mute(&muted, window, cx);
                }))
                .named("card-mute"),
            )
            .child(
                Button::new("card-later")
                    .ghost()
                    .small()
                    .icon(symbol("schedule"))
                    .label(cx.text("notices.attention.later"))
                    .disabled(self.busy)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.later = !this.later;
                        cx.notify();
                    }))
                    .named("card-later"),
            )
            .child(div().flex_1())
            .child(read.named("card-details"))
            .children(changes)
            .children(direct)
    }

    fn times(&self, item: &Item, cx: &mut Context<Self>) -> Div {
        let times = LATER.map(|(name, label, after)| {
            let id = item.id.clone();
            Button::new(name)
                .outline()
                .small()
                .label(cx.text(label))
                .disabled(self.busy)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.snooze(id.clone(), after, window, cx);
                }))
                .named(format!("card {name}"))
        });
        row().gap(px(8.)).flex_wrap().children(times).child(
            Button::new("card-quiet")
                .ghost()
                .small()
                .icon(symbol("bedtime"))
                .label(cx.text("notices.doNotDisturb"))
                .on_click(|_, window, cx| quiet::ask(window, cx))
                .named("card-quiet"),
        )
    }

    fn draw(&self, item: &Item, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let urgent = item.level == "P0";
        let unread = item.requires_detail_review && item.opened_at.is_none();
        let warnings: Vec<_> = [
            (unread, "notices.attention.reviewRequired"),
            (
                item.decision && !item.can_undo,
                "notices.attention.cannotUndo",
            ),
        ]
        .into_iter()
        .filter(|(holds, _)| *holds && main_action(item).is_some())
        .map(|(_, id)| cx.text(id).to_string())
        .collect();
        column()
            .id("attention-card")
            .role(if urgent { Role::Alert } else { Role::Region })
            .aria_label(title(cx.language(), item))
            .track_focus(&self.focus)
            .occlude()
            .absolute()
            .bottom(px(16.))
            .right(px(16.))
            .w(px(420.))
            .gap(px(12.))
            .p(px(14.))
            .rounded(px(12.))
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .border_1()
            .border_color(if urgent {
                paint.error
            } else {
                paint.outline_variant
            })
            .shadow_lg()
            .on_hover(cx.listener(|this, over: &bool, _, cx| {
                this.hovered = *over;
                cx.notify();
            }))
            .child(self.head(item, cx))
            .child(self.words(item, cx))
            .children((!warnings.is_empty()).then(|| warning(warnings.join(" "), cx)))
            .child(self.buttons(item, cx))
            .children(self.later.then(|| self.times(item, cx)))
            .named(format!("card {}", item.level))
            .into_any_element()
    }
}

/// The action a card offers: the one that is marked, or the first.
fn main_action(item: &Item) -> Option<&Action> {
    let marked = item
        .actions
        .iter()
        .find(|action| action.primary == Some(true));
    marked.or(item.actions.first())
}
/// Whether an item only says something.
fn tells(item: &Item) -> bool {
    !item.decision && !item.requires_detail_review && item.actions.is_empty()
}
/// What was counted, in one line.
fn counted_line(language: Language, item: &Item, cx: &App) -> String {
    let Some(of) = &item.facts else {
        return String::new();
    };
    let mut said = facts(language, of);
    if of.kind != "document" || said.is_empty() {
        for (id, count) in [
            ("notices.attention.factsCellsDeleted", of.cells_removed),
            (
                "notices.attention.factsParagraphsDeleted",
                of.paragraphs_removed,
            ),
        ] {
            if let Some(count) = count.filter(|count| *count > 0) {
                said.push(cx.text_with(id, &[("count", count.into())]));
            }
        }
        if of.reaches_external == Some(true) {
            said.push(cx.text("notices.attention.factsExternal"));
        }
    }
    let said: Vec<_> = said.iter().map(SharedString::as_ref).collect();
    said.join(" \u{b7} ")
}

impl Render for Card {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.pace(window, cx);
        let item = self.next.item.clone();
        let detail = self.detail.as_ref().map(|(detail, _)| detail.clone());
        let card = item.filter(|_| detail.is_none());
        // Its places are counted from the edges of the window.
        div()
            .absolute()
            .inset_0()
            .children(card.map(|item| self.draw(&item, cx)))
            .children(detail.map(|detail| {
                div()
                    .id("over-details")
                    .occlude()
                    .absolute()
                    .top(px(44.))
                    .bottom_0()
                    .right_0()
                    .w(px(460.))
                    .border_l_1()
                    .border_color(cx.paint().outline_variant)
                    .shadow_lg()
                    .child(detail)
            }))
    }
}
