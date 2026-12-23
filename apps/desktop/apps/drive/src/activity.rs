//! What happened with the person's files in the last thirty days, as the workspace told them: what was shared, asked and
//! written. A comment is answered here. The page's `modules/notifications/client/Stream.tsx` with its `DriveActions.tsx`.

use crate::{Drive, listing::day_of};
use gpui::{
    AnyElement, AppContext, Context, Entity, FontWeight, IntoElement, Render, Role, SharedString,
    Subscription, WeakEntity, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    input::{Textarea, TextareaState},
    scroll::ScrollableElement,
};
use jiff::ToSpan;
use ows_api::{
    notifications::{
        NotificationList, NotificationListInput, NotificationRead, NotificationReadInput,
        notification_list::{Notification, Source},
    },
    office::{
        CommentList, CommentListInput, CommentReply, CommentReplyInput, CommentResolve,
        CommentResolveInput,
    },
};
use ows_client::CallError;
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, Workspace,
    fields::problem,
    open_link,
    parts::{avatar, column, empty, failed, icon_button, quiet, row, symbol, waiting_rows},
    passage::FILE,
    people::person,
};
use std::collections::{HashMap, HashSet};

const PAGE: i64 = 30;
/// How far back it goes, as on the page.
const DAYS: i32 = 30;

/// The comment a notice tells of, and whether the person can answer it.
struct Thread {
    file: String,
    id: String,
    comment: String,
    text: String,
    resolved: bool,
    can_comment: bool,
}

pub struct Activity {
    drive: WeakEntity<Drive>,
    notices: Loaded<Vec<Notification>>,
    next: Option<String>,
    only_unread: bool,
    /// The comments of the notices, by the notices' ids.
    threads: HashMap<String, Thread>,
    /// The notice whose comment is being answered.
    answering: Option<(String, Entity<TextareaState>)>,
    answered: HashSet<String>,
    busy: bool,
    problem: Option<(String, SharedString)>,
    _follow: Subscription,
}

impl Activity {
    pub fn new(drive: WeakEntity<Drive>, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            drive,
            notices: Loaded::Waiting,
            next: None,
            only_unread: false,
            threads: HashMap::new(),
            answering: None,
            answered: HashSet::new(),
            busy: false,
            problem: None,
            _follow: cx.follow(&["notifications."], Self::read),
        };
        this.read(cx);
        this
    }

    /// What is asked for. Read again, as many come as there were, so that nobody loses their place in the list.
    fn input(&self, before: Option<String>, cx: &Context<Self>) -> NotificationListInput {
        let source = |app: &str, category: Option<&str>| Source {
            app: app.to_owned(),
            category: category.map(str::to_owned),
        };
        let first = cx.clock().now().date().saturating_sub(DAYS.days());
        let since = cx.clock().zone.to_timestamp(first.at(0, 0, 0, 0));
        let shown = self.notices.ready().map_or(0, Vec::len) as i64;
        NotificationListInput {
            limit: Some(match before {
                Some(_) => PAGE,
                None => shown.clamp(PAGE, 100),
            }),
            before,
            sources: Some(vec![
                source("drive", None),
                source("office", None),
                source("requests", Some("file_access")),
            ]),
            since: since.ok().map(|since| since.as_millisecond()),
            unread: self.only_unread.then_some(true),
            ..Default::default()
        }
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let only_unread = self.only_unread;
        let input = self.input(None, cx);
        let name = if only_unread { "unread" } else { "" };
        cx.read::<NotificationList>(name, input, move |this, answer, cx| {
            if this.only_unread != only_unread {
                return;
            }
            if let Ok(answer) = &answer {
                this.next = answer.next.clone();
            }
            this.notices.take(answer.map(|answer| answer.notifications));
            this.read_threads(cx);
        });
    }
    fn read_more(&mut self, cx: &mut Context<Self>) {
        let Some(before) = self.next.take() else {
            return;
        };
        let only_unread = self.only_unread;
        cx.call::<NotificationList>(self.input(Some(before), cx), move |this, answer, cx| {
            if let (Ok(answer), Some(notices)) = (answer, this.notices.ready_mut())
                && this.only_unread == only_unread
            {
                this.next = answer.next;
                notices.extend(answer.notifications);
                this.read_threads(cx);
            }
        });
        cx.notify();
    }

    /// Reads the comments the notices lead to, those that were not read yet.
    fn read_threads(&mut self, cx: &mut Context<Self>) {
        let address = Workspace::of(cx).api.address().to_string();
        let wanted: Vec<_> = self
            .notices
            .ready()
            .into_iter()
            .flatten()
            .filter(|notice| !self.threads.contains_key(&notice.id))
            .filter_map(|notice| {
                let file = file_of(notice)?;
                let route = Route::parse(notice.link.as_deref()?, &address)?;
                let comment = route.get("commentId")?.to_owned();
                Some((notice.id.clone(), file.to_owned(), comment))
            })
            .collect();
        for (notice, file, comment) in wanted {
            let input = CommentListInput {
                id: file.clone(),
                comment_id: Some(comment.clone()),
                ..Default::default()
            };
            cx.call::<CommentList>(input, move |this, answer, _| {
                // One that is gone, or that the person may not read, is not shown.
                let Some((can_comment, thread)) = answer.ok().and_then(|page| {
                    let can_comment = page.can_comment.unwrap_or(false);
                    Some((can_comment, page.threads.into_iter().next()?))
                }) else {
                    return;
                };
                let text = thread
                    .comments
                    .iter()
                    .find(|one| one.comment_id == comment)
                    .map(|one| one.text.clone())
                    .unwrap_or_default();
                this.threads.insert(
                    notice,
                    Thread {
                        file,
                        id: thread.thread_id,
                        comment,
                        text,
                        resolved: thread.resolved,
                        can_comment,
                    },
                );
            });
        }
    }

    fn mark(&mut self, id: String, read: bool, cx: &mut Context<Self>) {
        let now = read.then(|| cx.clock().now().timestamp().as_millisecond());
        for notice in self.notices.ready_mut().into_iter().flatten() {
            if notice.id == id {
                notice.read_at = now;
            }
        }
        let input = NotificationReadInput {
            ids: Some(vec![id]),
            read: Some(read),
            ..Default::default()
        };
        cx.call::<NotificationRead>(input, |this, _, cx| this.read(cx));
        cx.notify();
    }

    fn ended(&mut self, notice: &str, failed: Option<&CallError>, cx: &mut Context<Self>) {
        self.busy = false;
        self.problem = failed.map(|error| (notice.to_owned(), cx.problem(error)));
        if failed.is_none() {
            self.mark(notice.to_owned(), true, cx);
        }
        cx.notify();
    }
    fn answer(&mut self, cx: &mut Context<Self>) {
        let Some((notice, text)) = &self.answering else {
            return;
        };
        let text = text.read(cx).value().trim().to_owned();
        let (Some(thread), false) = (self.threads.get(notice), text.is_empty() || self.busy) else {
            return;
        };
        let input = CommentReplyInput {
            id: thread.file.clone(),
            thread_id: thread.id.clone(),
            reply_to_comment_id: Some(thread.comment.clone()),
            text: Some(text),
            ..Default::default()
        };
        let notice = notice.clone();
        self.busy = true;
        cx.call::<CommentReply>(input, move |this, answer, cx| {
            if answer.is_ok() {
                this.answering = None;
                this.answered.insert(notice.clone());
            }
            this.ended(&notice, answer.err().as_ref(), cx);
        });
        cx.notify();
    }
    fn resolve(&mut self, notice: String, cx: &mut Context<Self>) {
        let Some(thread) = self.threads.get(&notice) else {
            return;
        };
        let input = CommentResolveInput {
            id: thread.file.clone(),
            thread_id: thread.id.clone(),
        };
        self.busy = true;
        cx.call::<CommentResolve>(input, move |this, answer, cx| {
            if let (Ok(answer), Some(thread)) = (&answer, this.threads.get_mut(&notice)) {
                thread.resolved = answer.resolved;
            }
            this.ended(&notice, answer.err().as_ref(), cx);
        });
        cx.notify();
    }

    fn draw_notice(&self, notice: &Notification, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let new = notice.read_at.is_none();
        let (id, marked) = (notice.id.clone(), notice.id.clone());
        let link = notice.link.clone();
        let who = match notice.actor.clone() {
            Some(actor) => person(&actor.id, actor.name, actor.picture, 32., cx),
            None => avatar(notice.app.clone(), None::<String>, 32.),
        };
        let words = div()
            .id(SharedString::from(format!("told {id}")))
            .role(Role::Link)
            .flex_1()
            .min_w_0()
            .cursor_pointer()
            .child(
                div()
                    .when(new, |title| title.font_weight(FontWeight::SEMIBOLD))
                    .child(notice.title.clone()),
            )
            .children(notice.body.clone().map(|body| {
                div()
                    .line_clamp(3)
                    .text_size(px(13.))
                    .text_color(paint.on_surface_variant)
                    .child(body)
            }))
            .on_click(cx.listener(move |this, _, window, cx| {
                if new {
                    this.mark(id.clone(), true, cx);
                }
                if let Some(link) = &link {
                    open_link(link, window, cx);
                }
            }));
        let mark = icon_button(
            SharedString::from(format!("mark {}", notice.id)),
            if new { "check" } else { "mail" },
            cx.text(if new {
                "drive.activity.markRead"
            } else {
                "drive.activity.markUnread"
            }),
        )
        .small()
        .on_click(cx.listener(move |this, _, _, cx| this.mark(marked.clone(), new, cx)))
        .named(format!("mark {}", notice.title));
        row()
            .relative()
            .items_start()
            .gap(px(12.))
            .p(px(14.))
            .mb(px(8.))
            .rounded(px(12.))
            .border_1()
            .border_color(paint.outline_variant)
            .when(new, |card| card.bg(paint.surface_container))
            .child(who)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .gap(px(8.))
                    .child(
                        row()
                            .items_start()
                            .gap(px(8.))
                            .child(words)
                            .child(quiet(cx.short(notice.at), cx).flex_none())
                            .child(mark),
                    )
                    .children(self.draw_file(notice, cx))
                    .children(self.draw_thread(notice, cx)),
            )
            .named(format!("notice {}", notice.title))
            .into_any_element()
    }

    /// The file it is about, for those the person still has.
    fn draw_file(&self, notice: &Notification, cx: &Context<Self>) -> Option<AnyElement> {
        // What waits for a decision is decided where the notice leads.
        if notice.decision == Some(true) {
            return None;
        }
        let drive = self.drive.upgrade()?;
        let file = drive.read(cx).get(file_of(notice)?)?.clone();
        let (icon, color) = file.icon();
        let name = file.name.clone();
        let button = Button::new(SharedString::from(format!("file of {}", notice.id)))
            .outline()
            .small()
            .icon(symbol(icon).text_color(color))
            .label(name.clone())
            .on_click(move |_, window, cx| {
                drive.update(cx, |drive, cx| drive.open_file(&file, window, cx));
            })
            .named(format!("open {name}"));
        Some(row().child(button).into_any_element())
    }

    fn draw_thread(&self, notice: &Notification, cx: &mut Context<Self>) -> Option<AnyElement> {
        let thread = self.threads.get(&notice.id)?;
        let paint = cx.paint();
        let (asked, resolved) = (notice.id.clone(), notice.id.clone());
        let answering = self.answering.as_ref().filter(|(id, _)| *id == notice.id);
        let small = |name: &'static str, text: &str, cx: &Context<Self>| {
            Button::new(name)
                .small()
                .label(cx.text(text))
                .disabled(self.busy)
        };
        let acts = if thread.resolved {
            Some(
                quiet(cx.text("drive.feed.resolved"), cx)
                    .named("resolved")
                    .into_any_element(),
            )
        } else if !thread.can_comment {
            None
        } else if let Some((_, text)) = answering {
            let empty = text.read(cx).value().trim().is_empty();
            Some(
                column()
                    .gap(px(8.))
                    .child(
                        div()
                            .relative()
                            .h(px(90.))
                            .child(Textarea::new(text).h_full())
                            .named("answer"),
                    )
                    .child(
                        row()
                            .gap(px(8.))
                            .child(
                                small("send-answer", "drive.feed.reply", cx)
                                    .primary()
                                    .disabled(empty || self.busy)
                                    .on_click(cx.listener(|this, _, _, cx| this.answer(cx)))
                                    .named("send-answer"),
                            )
                            .child(
                                small("leave-answer", "drive.feed.cancel", cx)
                                    .ghost()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.answering = None;
                                        cx.notify();
                                    }))
                                    .named("leave-answer"),
                            ),
                    )
                    .into_any_element(),
            )
        } else {
            Some(
                row()
                    .gap(px(8.))
                    .child(
                        small("reply", "drive.feed.reply", cx)
                            .outline()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let text = cx.new(|cx| TextareaState::new(window, cx));
                                cx.observe(&text, |_, _, cx| cx.notify()).detach();
                                text.update(cx, |text, cx| text.focus(window, cx));
                                this.answered.remove(&asked);
                                this.answering = Some((asked.clone(), text));
                                cx.notify();
                            }))
                            .named("reply"),
                    )
                    .child(
                        small("resolve", "drive.feed.resolve", cx)
                            .outline()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.resolve(resolved.clone(), cx);
                            }))
                            .named("resolve"),
                    )
                    .into_any_element(),
            )
        };
        let failed = self.problem.as_ref().filter(|(id, _)| *id == notice.id);
        Some(
            column()
                .gap(px(8.))
                .child(
                    div()
                        .pl(px(10.))
                        .border_l_2()
                        .border_color(paint.outline_variant)
                        .child(thread.text.clone()),
                )
                .children(acts)
                .children(
                    self.answered
                        .contains(&notice.id)
                        .then(|| quiet(cx.text("drive.feed.sent"), cx).named("answered")),
                )
                .children(failed.map(|(_, text)| problem(text.clone(), cx)))
                .into_any_element(),
        )
    }

    fn draw_filter(&self, unread: bool, cx: &mut Context<Self>) -> AnyElement {
        let (name, text) = if unread {
            ("activity-unread", "drive.activity.unread")
        } else {
            ("activity-all", "drive.activity.all")
        };
        let button = Button::new(name).small().label(cx.text(text));
        let on = self.only_unread == unread;
        (if on {
            button.primary()
        } else {
            button.outline()
        })
        .on_click(cx.listener(move |this, _, _, cx| {
            (this.only_unread, this.notices) = (unread, Loaded::Waiting);
            this.read(cx);
            cx.notify();
        }))
        .named(name)
        .into_any_element()
    }
}

fn file_of(notice: &Notification) -> Option<&str> {
    let resource = notice.resource.as_ref()?;
    (resource.r#type == FILE).then_some(resource.id.as_str())
}

impl Render for Activity {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body = match &self.notices {
            Loaded::Waiting => waiting_rows(5).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(notices) if notices.is_empty() => {
                let text = if self.only_unread {
                    "drive.activity.noneUnread"
                } else {
                    "drive.activity.none"
                };
                empty("notifications", cx.text(text), None, cx)
                    .named("empty")
                    .into_any_element()
            }
            Loaded::Ready(notices) => {
                let mut lines: Vec<AnyElement> = vec![];
                let mut last = "";
                for notice in notices {
                    let day = day_of(notice.at, cx.clock());
                    if day != last {
                        last = day;
                        lines.push(
                            div()
                                .pt(px(8.))
                                .pb(px(8.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(cx.text(&format!("drive.day.{day}")))
                                .into_any_element(),
                        );
                    }
                    lines.push(self.draw_notice(notice, cx));
                }
                let more = self.next.is_some().then(|| {
                    Button::new("more-activity")
                        .ghost()
                        .small()
                        .label(cx.text("drive.activity.more"))
                        .on_click(cx.listener(|this, _, _, cx| this.read_more(cx)))
                        .named("more-activity")
                });
                column()
                    .size_full()
                    .overflow_y_scrollbar()
                    .px(px(16.))
                    .pb(px(24.))
                    .child(column().max_w(px(860.)).children(lines).children(more))
                    .into_any_element()
            }
        };
        column()
            .size_full()
            .child(
                row()
                    .flex_none()
                    .gap(px(6.))
                    .px(px(16.))
                    .py(px(8.))
                    .child(self.draw_filter(false, cx))
                    .child(self.draw_filter(true, cx)),
            )
            .child(div().flex_1().min_h_0().child(body))
    }
}
