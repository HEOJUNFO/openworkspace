//! One message of the conversation: who wrote it to whom and when, what it says, and what came with it.

use super::{Reading, delivery, files};
use crate::known::Message;
use crate::{
    act::Act,
    compose::Start,
    list,
    told::{address, names, sender_time, who},
};
use gpui::{
    AnyElement, App, Context, Div, FontWeight, IntoElement, Role, SharedString, Window, div,
    prelude::*, px,
};
use gpui_component::{
    ActiveTheme, WindowExt,
    menu::{DropdownMenu, PopupMenu},
    scroll::ScrollableElement,
};
use ows_api::mail::{MessageOriginalGet, MessageOriginalGetInput, SenderBlock, SenderBlockInput};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{
        avatar, column, confirm, failed, field, icon_button, menu_item, quiet, row, symbol, toast,
        toast_problem, waiting,
    },
    prose::Prose,
};

/// How much of an original is shown. The rest is in the file.
const SHOWN: usize = 512 * 1024;

impl Reading {
    pub(super) fn draw_message(
        &self,
        at: usize,
        message: &Message,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let whole = column()
            .id(SharedString::from(message.id.clone()))
            .flex_none()
            .w_full()
            .border_t_1()
            .border_color(paint.outline_variant)
            .when(at == 0, |message| message.border_t_0());
        if !self.is_unfolded(at, message) {
            return whole
                .child(self.draw_folded(message, cx))
                .into_any_element();
        }
        let letter = self
            .letters
            .get(&message.id)
            .map(|(letter, _)| letter.clone());
        let key = (self.mailbox.clone(), message.id.clone());
        let shown = letter.as_ref().map(|letter| letter.read(cx));
        let attached = message.attachments.iter();
        let attached = attached.filter(|file| !shown.is_some_and(|letter| letter.draws(file)));
        let attached: Vec<_> = attached.collect();
        whole
            .px(px(20.))
            .py(px(14.))
            .child(self.draw_head(at, message, cx))
            .child(
                column()
                    .pl(px(52.))
                    .pt(px(8.))
                    .children(
                        self.details
                            .contains(&message.id)
                            .then(|| details(message, cx)),
                    )
                    .children(self.draw_invite(message, cx))
                    .children(letter.map(|letter| div().w_full().child(letter)))
                    .children(files::draw_cards(
                        message.cards.as_deref().unwrap_or_default(),
                        cx,
                    ))
                    .children(files::draw(&attached, &key, cx))
                    .children(
                        self.delivery
                            .get(&message.id)
                            .map(|told| delivery::draw(told, cx)),
                    ),
            )
            .into_any_element()
    }

    /// A message that was read stands as one line until it is asked for.
    fn draw_folded(&self, message: &Message, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let (name, _) = who(&message.from);
        let text = message.preview.as_ref().unwrap_or(&message.text);
        let text = text
            .split_whitespace()
            .take(40)
            .collect::<Vec<_>>()
            .join(" ");
        let id = message.id.clone();
        row()
            .id("folded")
            .relative()
            .w_full()
            .h(px(48.))
            .px(px(20.))
            .gap(px(12.))
            .cursor_pointer()
            .role(Role::Button)
            .aria_label(cx.text_with("mail.web.messageFrom", &[("from", (&name).into())]))
            .hover(|line| line.bg(paint.surface_hover))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.unfolded.insert(id.clone(), true);
                cx.notify();
            }))
            .child(avatar(name.clone(), None::<String>, 32.))
            .child(div().w(px(150.)).flex_none().truncate().child(name))
            .children((message.draft == Some(true)).then(|| draft_mark(cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_color(paint.on_surface_variant)
                    .child(text),
            )
            .children((!message.attachments.is_empty()).then(|| {
                symbol("attach_file")
                    .size(px(16.))
                    .text_color(paint.on_surface_variant)
            }))
            .child(quiet(cx.short(message.received_at), cx).flex_none())
            .named(format!("folded {}", message.received_at))
            .into_any_element()
    }

    fn draw_head(&self, at: usize, message: &Message, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let (name, address) = who(&message.from);
        let to: Vec<_> = message.to.iter().chain(&message.cc).cloned().collect();
        let to = if to.is_empty() {
            cx.text("mail.web.noRecipients").to_string()
        } else {
            names(&to)
        };
        let to = cx.text_with("mail.web.toWhom", &[("to", to.into())]);
        let foldable = self.messages().len() > 1;
        let fold = message.id.clone();
        let turned = message.id.clone();
        let open = self.details.contains(&message.id);
        let sends = self.of_mailbox(cx, |mailbox| mailbox.rights.send_as == Some(true));
        let starred = message.starred == Some(true);
        let draft = message.draft == Some(true);
        let key = (self.mailbox.clone(), message.id.clone());
        let star = list::star(
            starred,
            cx.text(if starred {
                "mail.web.unstar"
            } else {
                "mail.web.star"
            }),
            false,
            cx,
            cx.listener(move |this, _, window, cx| {
                let _ = this.mail.update(cx, |mail, cx| {
                    mail.star(key.clone(), !starred, window, cx);
                });
                let messages = this.thread.ready_mut().map(|thread| &mut thread.messages);
                let mut messages = messages.into_iter().flatten();
                if let Some(message) = messages.find(|message| message.id == key.1) {
                    message.starred = Some(!starred);
                }
                cx.notify();
            }),
        );
        row()
            .items_start()
            .gap(px(12.))
            .child(avatar(name.clone(), None::<String>, 40.))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .id("sender")
                            .gap(px(6.))
                            .when(foldable, |line| {
                                line.cursor_pointer().on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.unfolded.insert(fold.clone(), false);
                                        cx.notify();
                                    },
                                ))
                            })
                            .child(
                                div()
                                    .flex_none()
                                    .max_w(gpui::relative(0.6))
                                    .truncate()
                                    .font_weight(FontWeight::BOLD)
                                    .child(name.clone()),
                            )
                            .children((address != name).then(|| {
                                div().min_w_0().truncate().child(quiet(address.clone(), cx))
                            }))
                            .children(draft.then(|| draft_mark(cx))),
                    )
                    .child(
                        row()
                            .id("to-whom")
                            .relative()
                            .gap(px(2.))
                            .cursor_pointer()
                            .role(Role::Button)
                            .aria_label(cx.text("mail.read.details"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !this.details.remove(&turned) {
                                    this.details.insert(turned.clone());
                                }
                                cx.notify();
                            }))
                            .child(div().min_w_0().truncate().child(quiet(to, cx)))
                            .child(
                                symbol(if open {
                                    "keyboard_arrow_up"
                                } else {
                                    "keyboard_arrow_down"
                                })
                                .size(px(16.))
                                .text_color(paint.on_surface_variant),
                            )
                            .named(format!("details {at}")),
                    ),
            )
            .child(
                quiet(cx.long(message.received_at), cx)
                    .flex_none()
                    .pt(px(4.)),
            )
            .child(
                row()
                    .flex_none()
                    .child(star.named(format!("open star {at}")))
                    .children((sends == Some(true)).then(|| {
                        // A draft is written on, not answered.
                        let (name, icon, text, start) = if draft {
                            let start = Start::Draft(message.id.clone());
                            ("write-on", "edit", "mail.ai.reply.openDraft", start)
                        } else {
                            let start = Start::Reply {
                                message: Box::new(message.clone()),
                                all: false,
                                to: None,
                                text: None,
                            };
                            ("reply", "reply", "mail.web.reply", start)
                        };
                        icon_button("reply-here", icon, cx.text(text))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.answer(start.clone(), window, cx);
                            }))
                            .named(format!("{name} {at}"))
                    }))
                    .child(self.draw_more(at, message, sends == Some(true), cx)),
            )
    }

    fn draw_more(
        &self,
        at: usize,
        message: &Message,
        sends: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let (this, message) = (cx.entity(), message.clone());
        let own = address(&message.from).eq_ignore_ascii_case(&self.mailbox);
        let button = icon_button("message-menu", "more_vert", cx.text("mail.files.actions"));
        let menu = move |menu: PopupMenu, _: &mut Window, cx: &mut Context<PopupMenu>| {
            let entry = |name, icon, text: SharedString, act: Done| {
                let (this, message) = (this.clone(), message.clone());
                menu_item(name, icon, text).on_click(move |_, window, cx| {
                    this.update(cx, |this, cx| act(this, &message, window, cx));
                })
            };
            let block = [("sender", address(&message.from).into())];
            let block = cx.text_with("mail.blocked.blockSender", &block);
            menu.when(sends, |menu| {
                menu.item(entry(
                    "reply-to-all",
                    "reply_all",
                    cx.text("mail.web.replyAll"),
                    |this, message, window, cx| {
                        let start = Start::Reply {
                            message: Box::new(message.clone()),
                            all: true,
                            to: None,
                            text: None,
                        };
                        this.answer(start, window, cx);
                    },
                ))
                .item(entry(
                    "forward-this",
                    "forward",
                    cx.text("mail.web.forward"),
                    |this, message, window, cx| {
                        this.answer(Start::Forward(Box::new(message.clone())), window, cx);
                    },
                ))
                .item(entry(
                    "forward-attached",
                    "attach_file",
                    cx.text("mail.read.forwardAttached"),
                    |this, message, window, cx| {
                        this.answer(Start::Attached(Box::new(message.clone())), window, cx);
                    },
                ))
                .separator()
            })
            .item(entry(
                "mark-unread",
                "mark_email_unread",
                cx.text("mail.web.markUnread"),
                |this, message, window, cx| this.leave_unread(&message.id, window, cx),
            ))
            .when(!own, |menu| {
                menu.item(entry(
                    "block",
                    "block",
                    block,
                    |this, message, window, cx| {
                        this.ask_block(&message.from, window, cx);
                    },
                ))
            })
            .separator()
            .item(entry(
                "download-message",
                "download",
                cx.text("mail.read.downloadMessage"),
                |this, message, window, cx| this.download(message, window, cx),
            ))
            .item(entry(
                "show-original",
                "code",
                cx.text("mail.read.showOriginal"),
                |this, message, window, cx| this.show_original(message, window, cx),
            ))
        };
        div()
            .relative()
            .named(format!("message-menu {at}"))
            .child(button.dropdown_menu(menu))
    }

    /// Marks a message, and with it the conversation, as one to come back to.
    fn leave_unread(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.marked.insert(id.to_owned());
        let (mail, key) = (self.mail.clone(), (self.mailbox.clone(), id.to_owned()));
        window.defer(cx, move |window, cx| {
            let _ = mail.update(cx, |mail, cx| {
                mail.act(vec![key], Act::Unread, window, cx);
                mail.close_reading(window, cx);
            });
        });
    }

    fn ask_block(&mut self, from: &str, window: &mut Window, cx: &mut Context<Self>) {
        let sender = address(from);
        let given = [("sender", (&sender).into())];
        let this = cx.entity().downgrade();
        let input = SenderBlockInput {
            sender: sender.clone(),
            action: Some("spam".into()),
            mailbox: Some(self.mailbox.clone()),
        };
        let blocked = cx.text_with("mail.blocked.added", &given);
        confirm(
            cx.text_with("mail.blocked.blockSender", &given),
            cx.text("mail.blocked.askBlock"),
            cx.text("mail.blocked.blockButton"),
            true,
            move |window, cx| {
                let blocked = blocked.clone();
                let _ = this.update(cx, |_, cx| {
                    cx.call_in::<SenderBlock>(
                        window,
                        input.clone(),
                        move |this, answer, window, cx| {
                            match answer {
                                Ok(_) => toast(blocked, window, cx),
                                Err(error) => toast_problem(&error, window, cx),
                            }
                            this.refresh_all(cx);
                        },
                    );
                });
            },
            window,
            cx,
        );
    }

    fn original_of(&self, message: &Message) -> MessageOriginalGetInput {
        MessageOriginalGetInput {
            mailbox: self.mailbox.clone(),
            message: message.id.clone(),
        }
    }
    fn download(&mut self, message: &Message, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.original_of(message);
        let subject = message.subject.trim();
        let name = if subject.is_empty() {
            "message"
        } else {
            subject
        };
        files::save(
            &format!("{name}.eml"),
            move |api| files::bytes(&api.call::<MessageOriginalGet>(&input)?.content),
            window,
            cx,
        );
    }

    fn show_original(&mut self, message: &Message, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.original_of(message);
        let original = cx.new(|cx| {
            let mut original = Original {
                input,
                text: Loaded::Waiting,
            };
            original.read(cx);
            original
        });
        let title = cx.text("mail.read.original");
        window.open_dialog(cx, move |dialog, window, _| {
            let height = f32::from(window.viewport_size().height) - 160.;
            dialog.w(px(860.)).title(title.clone()).child(
                div()
                    .h(px(height.clamp(240., 760.)))
                    .child(original.clone()),
            )
        });
    }
}

type Done = fn(&mut Reading, &Message, &mut Window, &mut Context<Reading>);

/// Who wrote and who received a message, in full, and when.
fn details(message: &Message, cx: &App) -> Div {
    let paint = cx.paint();
    let list = |all: &[String]| all.join(", ");
    let sent = message.sent.as_ref().map(|sent| {
        let there = sender_time(sent.at, sent.offset.as_deref(), cx.clock());
        (cx.long(sent.at), there)
    });
    let line =
        |label: &str, value: String| (!value.is_empty()).then(|| field(cx.text(label), value, cx));
    let known = message
        .protection
        .as_deref()
        .filter(|protection| *protection == "ordinary");
    let protection = known.map(|_| cx.text("mail.read.protection.ordinary"));
    column()
        .mb(px(12.))
        .p(px(12.))
        .gap(px(4.))
        .rounded(px(8.))
        .bg(paint.surface_container)
        .children(line("mail.web.from", message.from.clone()))
        .children(line(
            "mail.compose.replyTo",
            list(message.reply_to.as_deref().unwrap_or(&[])),
        ))
        .children(line("mail.web.to", list(&message.to)))
        .children(line("mail.compose.cc", list(&message.cc)))
        .children(line(
            "mail.compose.bcc",
            list(message.bcc.as_deref().unwrap_or(&[])),
        ))
        .children(line(
            "mail.read.received",
            cx.long(message.received_at).to_string(),
        ))
        .children(sent.map(|(time, there)| {
            let time = (&time.to_string()).into();
            quiet(
                match there {
                    Some(there) => cx.text_with(
                        "mail.web.sentAtSender",
                        &[("time", time), ("sender", there.into())],
                    ),
                    None => cx.text_with("mail.web.sentAt", &[("time", time)]),
                },
                cx,
            )
        }))
        .children(protection.map(|protection| {
            row()
                .items_start()
                .gap(px(6.))
                .child(
                    symbol("lock")
                        .size(px(16.))
                        .text_color(paint.on_surface_variant),
                )
                .child(div().min_w_0().child(quiet(protection, cx)))
        }))
        .named("details")
}

/// A message as it was sent, with everything mail servers wrote on it.
struct Original {
    input: MessageOriginalGetInput,
    text: Loaded<SharedString>,
}
impl Original {
    fn read(&mut self, cx: &mut Context<Self>) {
        self.text = Loaded::Waiting;
        let input = self.input.clone();
        cx.work(
            move |api| {
                let bytes = files::bytes(&api.call::<MessageOriginalGet>(&input)?.content)?;
                let text = String::from_utf8_lossy(&bytes[..bytes.len().min(SHOWN)]);
                Ok(SharedString::from(text.into_owned()))
            },
            |this, answer, cx| {
                this.text.take(answer);
                cx.notify();
            },
        );
    }
}
impl gpui::Render for Original {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let inside = match &self.text {
            Loaded::Waiting => waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                failed(error, cx.listener(|this, _, _, cx| this.read(cx)), cx).into_any_element()
            }
            Loaded::Ready(text) => div()
                .id("original")
                .size_full()
                .overflow_y_scrollbar()
                .child(
                    div()
                        .p(px(12.))
                        .font_family(cx.theme().mono_font_family.clone())
                        .text_size(px(12.))
                        .child(Prose::new("original-text", text.clone())),
                )
                .into_any_element(),
        };
        let input = self.input.clone();
        column()
            .size_full()
            .gap(px(12.))
            .child(div().flex_1().min_h_0().w_full().child(inside))
            .child(
                row().child(
                    gpui_component::button::Button::new("download-original")
                        .icon(symbol("download").size(px(16.)))
                        .label(cx.text("mail.read.downloadOriginal"))
                        .on_click(move |_, window, cx| {
                            let input = input.clone();
                            files::save(
                                "message.eml",
                                move |api| {
                                    files::bytes(&api.call::<MessageOriginalGet>(&input)?.content)
                                },
                                window,
                                cx,
                            );
                        })
                        .named("download-original"),
                ),
            )
            .named("original")
    }
}

/// Says that a message is not sent yet.
fn draft_mark(cx: &App) -> Div {
    div()
        .flex_none()
        .text_color(cx.paint().error)
        .child(cx.text("mail.web.draftMark"))
}
