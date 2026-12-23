//! How the mail that is being written stands on the screen: at the bottom right, small in the corner, or over the whole
//! window.

use super::{Composer, Kept, Mode, Size, cards::warning};
use crate::{
    reading::letter::{Letter, Source},
    told,
};
use gpui::{
    AnyElement, Context, Div, Entity, ExternalPaths, Focusable, FontWeight, IntoElement, Render,
    Window, div, prelude::*, px,
};
use gpui_component::{
    ActiveTheme, Disableable, Selectable, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    input::Input,
    scroll::ScrollableElement,
};
use ows_ui::{
    Named, Paints, Words, main_key,
    parts::{column, icon_button, quiet, row, waiting},
    pick::{People, choice_button},
};

gpui::actions!(mail_compose, [Send, Leave]);
const CONTEXT: &str = "MailComposer";

pub fn keys(cx: &mut gpui::App) {
    cx.bind_keys([
        gpui::KeyBinding::new(main_key!("enter"), Send, Some(CONTEXT)),
        gpui::KeyBinding::new("escape", Leave, Some(CONTEXT)),
    ]);
    super::editor::keys(cx);
}

impl Composer {
    fn title(&self, cx: &Context<Self>) -> gpui::SharedString {
        let subject = self.subject.read(cx).value();
        if !subject.trim().is_empty() {
            return subject;
        }
        cx.text(match &self.mode {
            Mode::New => "mail.compose.title.new",
            Mode::Reply { all: false, .. } => "mail.compose.title.reply",
            Mode::Reply { .. } => "mail.compose.title.replyAll",
            Mode::Forward(_) => "mail.compose.title.forward",
            Mode::Draft { .. } => "mail.compose.title.draft",
        })
    }
    fn resize(&mut self, size: Size, cx: &mut Context<Self>) {
        self.size = size;
        cx.notify();
    }

    fn draw_head(&self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let small = self.size == Size::Small;
        let full = self.size == Size::Full;
        let (less, words) = if small {
            (Size::Docked, "mail.compose.restore")
        } else {
            (Size::Small, "mail.compose.minimize")
        };
        let less = icon_button(
            "minimize",
            if small {
                "keyboard_arrow_up"
            } else {
                "minimize"
            },
            cx.text(words),
        )
        .on_click(cx.listener(move |this, _, _, cx| this.resize(less, cx)))
        .named("minimize");
        let (more, icon, words) = if full {
            (Size::Docked, "close_fullscreen", "mail.compose.collapse")
        } else {
            (Size::Full, "open_in_full", "mail.compose.expand")
        };
        let more = icon_button("expand", icon, cx.text(words))
            .on_click(cx.listener(move |this, _, _, cx| this.resize(more, cx)))
            .named("expand");
        let close = icon_button("save-close", "close", cx.text("mail.compose.saveClose"))
            .on_click(cx.listener(|this, _, window, cx| this.ask_close(window, cx)))
            .named("save-close");
        row()
            .flex_none()
            .h(px(44.))
            .pl(px(16.))
            .pr(px(6.))
            .gap(px(2.))
            .bg(paint.surface_container)
            .child(
                div()
                    .id("compose-title")
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title(cx))
                    .when(small, |title| {
                        title
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| this.resize(Size::Docked, cx)))
                    })
                    .named("compose-title"),
            )
            .child(less)
            .child(more)
            .child(close)
    }

    fn line(&self, label: &str, cx: &Context<Self>, inside: impl IntoElement) -> Div {
        row()
            .items_start()
            .gap(px(8.))
            .py(px(6.))
            .border_b_1()
            .border_color(cx.paint().outline_variant)
            .child(
                div()
                    .flex_none()
                    .w(px(56.))
                    .pt(px(5.))
                    .child(quiet(cx.text(label), cx)),
            )
            .child(div().flex_1().min_w_0().child(inside))
    }
    fn draw_people(
        &self,
        name: &'static str,
        label: &str,
        people: &Entity<People>,
        cx: &mut Context<Self>,
    ) -> Div {
        self.line(
            label,
            cx,
            div().relative().child(people.clone()).named(name),
        )
    }

    /// From which address, or in the name of which group, and whether each gets a mail of their own.
    fn draw_from(&self, cx: &mut Context<Self>) -> Div {
        let own = self.of_mailbox(cx, |mailbox| match mailbox.name.trim() {
            "" => mailbox.address.clone(),
            name => format!("{name} <{}>", mailbox.address),
        });
        let own = own.unwrap_or_else(|| self.mailbox.clone());
        let from = if self.identities.is_empty() || self.merge.is_some() {
            div().pt(px(5.)).truncate().child(own).into_any_element()
        } else {
            let inside = cx.text("mail.routing.internalBadge");
            let groups = self.identities.iter().map(|group| {
                let label = format!("{} <{}>", group.name, group.address);
                let label = if group.outbound {
                    label
                } else {
                    format!("{label} \u{b7} {inside}")
                };
                (Some(group.id.clone()), label.into())
            });
            let choices = std::iter::once((None, own.into())).chain(groups).collect();
            let view = cx.entity();
            choice_button("from", &self.group, choices, move |group, _, cx| {
                view.update(cx, |this, cx| {
                    this.group = group;
                    this.touch(cx);
                });
            })
            .into_any_element()
        };
        let may = matches!(&self.mode, Mode::New | Mode::Draft { answers: false });
        let merges = self.merge.is_some();
        let many = (may && self.group.is_none()).then(|| {
            let words = if merges {
                "mail.merge.standardMode"
            } else {
                "mail.merge.toggle"
            };
            Button::new("merge-mode")
                .small()
                .ghost()
                .selected(merges)
                .label(cx.text(words))
                .on_click(cx.listener(|this, _, window, cx| this.turn_merge(window, cx)))
                .named("merge-mode")
        });
        let inside = row()
            .gap(px(8.))
            .child(div().flex_1().min_w_0().child(from))
            .children(many);
        self.line("mail.compose.from", cx, inside)
    }
    fn draw_recipients(&self, cx: &mut Context<Self>) -> Vec<Div> {
        if self.merge.is_some() {
            return self.draw_merge(cx).into_iter().collect();
        }
        let copy = |name: &'static str, text: &str, turn: fn(&mut Self) -> Entity<People>| {
            Button::new(name)
                .small()
                .ghost()
                .label(cx.text(text))
                .on_click(cx.listener(move |this, _, window, cx| {
                    turn(this).focus_handle(cx).focus(window, cx);
                    cx.notify();
                }))
                .named(name)
        };
        let cc = (!self.shows_cc).then(|| {
            copy("add-cc", "mail.compose.cc", |this| {
                this.shows_cc = true;
                this.cc.clone()
            })
        });
        let bcc = (!self.shows_bcc).then(|| {
            copy("add-bcc", "mail.compose.bcc", |this| {
                this.shows_bcc = true;
                this.bcc.clone()
            })
        });
        let to = self.draw_people("to", "mail.compose.to", &self.to, cx);
        let mut lines = vec![to.children(cc).children(bcc)];
        if self.shows_cc {
            lines.push(self.draw_people("cc", "mail.compose.cc", &self.cc, cx));
        }
        if self.shows_bcc {
            lines.push(self.draw_people("bcc", "mail.compose.bcc", &self.bcc, cx));
        }
        lines
    }

    /// What is worth knowing before it goes.
    fn draw_notes(&self, cx: &mut Context<Self>) -> Vec<Div> {
        let mut notes = vec![];
        // A mail server on this computer delivers only to its own names.
        let own = self.of_mailbox(cx, |mailbox| mailbox.provider == "native") == Some(true);
        let test = self
            .status
            .as_ref()
            .is_some_and(|status| status.mode == "test");
        let gateway = self
            .status
            .as_ref()
            .is_some_and(|status| status.gateway_enabled == Some(true));
        if own && test && !gateway && is_test(&self.mailbox) {
            let all = self.everyone(cx).into_iter();
            let outside = all.filter(|one| told::is_address(one) && !is_test(one));
            let outside: Vec<_> = outside.collect();
            if !outside.is_empty() {
                let given = [("addresses", (&outside.join(", ")).into())];
                notes.push(warning(
                    cx.text_with("mail.compose.localTestWarning", &given),
                    cx,
                ));
            }
        }
        if self.lost {
            notes.push(warning(cx.text("mail.compose.layoutLost"), cx));
        }
        let quoted = match &self.mode {
            Mode::Reply { .. } => Some("mail.compose.quoteNote"),
            Mode::Forward(_) => Some("mail.compose.forwardNote"),
            _ => None,
        };
        notes.extend(quoted.map(|text| quiet(cx.text(text), cx)));
        let footer = self
            .status
            .as_ref()
            .and_then(|status| status.legal_signature.clone());
        notes.extend(
            footer
                .filter(|footer| !footer.trim().is_empty())
                .map(|footer| {
                    column()
                        .relative()
                        .gap(px(2.))
                        .p(px(8.))
                        .rounded(px(6.))
                        .bg(cx.paint().surface_container)
                        .child(quiet(cx.text("mail.legal.noticeTitle"), cx))
                        .child(footer)
                        .named("legal")
                }),
        );
        notes
    }

    /// Shows the mail as those who get it see it.
    fn show_preview(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (text, html) = self.body(cx);
        let source = Source::default();
        let letter = cx.new(|_| Letter::new(source, html, text, 0));
        let subject = self.subject.read(cx).value();
        window.open_dialog(cx, move |dialog, _, cx| {
            let title = if subject.is_empty() {
                cx.text("mail.web.noSubject")
            } else {
                subject.clone()
            };
            dialog.w(px(640.)).title(title).child(
                div()
                    .relative()
                    .max_h(px(480.))
                    .overflow_y_scrollbar()
                    .child(letter.clone())
                    .named("preview"),
            )
        });
    }

    fn draw_foot(&mut self, cx: &mut Context<Self>) -> Div {
        let paint = cx.paint();
        let merges = self.merge.is_some();
        let words = match (self.sending, self.again, merges) {
            (true, ..) => "mail.compose.sending",
            (_, true, _) => "mail.compose.tryAgain",
            (_, _, true) => "mail.merge.sendAll",
            _ => "mail.compose.send",
        };
        let send = Button::new("send")
            .primary()
            .loading(self.sending)
            .disabled(self.sending || self.opening)
            .label(cx.text(words))
            .on_click(cx.listener(|this, _, window, cx| this.send(window, cx)))
            .named("send");
        type Do = fn(&mut Composer, &mut Window, &mut Context<Composer>);
        let tools: [(&'static str, &str, &str, bool, Do); 4] = [
            (
                "attach",
                "attach_file",
                "mail.compose.attach",
                true,
                Self::ask_files,
            ),
            (
                "insert-drive",
                "add_to_drive",
                "mail.compose.insertFiles",
                true,
                Self::ask_drive,
            ),
            (
                "insert-picture",
                "image",
                "mail.compose.insertPhoto",
                true,
                Self::ask_pictures,
            ),
            (
                "preview",
                "visibility",
                "mail.compose.preview",
                !merges,
                Self::show_preview,
            ),
        ];
        let tools = tools.map(|(name, icon, text, shown, act)| {
            shown.then(|| {
                icon_button(name, icon, cx.text(text))
                    .on_click(cx.listener(move |this, _, window, cx| act(this, window, cx)))
                    .named(name)
            })
        });
        let format = self
            .editor
            .update(cx, |editor, cx| editor.draw_tools(!merges, cx));
        let kept = match &self.kept {
            Kept::Not => None,
            Kept::Going => Some(cx.text("mail.compose.saving")),
            Kept::Done if self.changed => None,
            Kept::Done => Some(cx.text("mail.compose.saved")),
            Kept::Failed(error) => {
                let reason = [("reason", cx.problem(error).to_string().into())];
                Some(cx.text_with("mail.compose.notSaved", &reason))
            }
        };
        let kept = kept.map(|words| quiet(words, cx).min_w_0().truncate().named("kept"));
        let discard = icon_button("discard", "delete", cx.text("mail.compose.discard"))
            .on_click(cx.listener(|this, _, window, cx| this.ask_discard(window, cx)))
            .named("discard");
        row()
            .flex_none()
            .gap(px(2.))
            .px(px(12.))
            .py(px(8.))
            .border_t_1()
            .border_color(paint.outline_variant)
            .child(send)
            .child(div().w(px(6.)))
            .child(format)
            .children(tools.into_iter().flatten())
            .children(self.draw_help_button(cx))
            .child(div().flex_1())
            .children(kept)
            .child(discard)
    }

    fn draw_inside(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        if self.opening {
            return div().flex_1().child(waiting(cx)).into_any_element();
        }
        let from = self.draw_from(cx);
        let recipients = self.draw_recipients(cx);
        let subject = Input::new(&self.subject).appearance(false).bordered(false);
        let subject = div()
            .relative()
            .border_b_1()
            .border_color(cx.paint().outline_variant)
            .child(subject)
            .named("subject");
        let notes = self.draw_notes(cx);
        let writing = self.draw_writing(window, cx);
        let (files, cards) = (self.draw_files(cx), self.draw_cards(cx));
        let problem = self.problem.clone().map(|problem| {
            div()
                .px(px(16.))
                .py(px(6.))
                .text_color(cx.paint().error)
                .child(problem)
                .named("problem")
        });
        let plain = self.merge.is_none();
        let bar = self
            .editor
            .update(cx, |editor, cx| editor.draw_bar(cx))
            .filter(|_| plain);
        let fields = column()
            .id("compose-fields")
            .flex_1()
            .min_h_0()
            .overflow_y_scrollbar()
            .child(
                column()
                    .flex_none()
                    .px(px(16.))
                    .child(from)
                    .children(recipients)
                    .child(subject),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(150.))
                    .px(px(4.))
                    .pt(px(6.))
                    .child(self.editor.clone()),
            )
            .child(
                column()
                    .flex_none()
                    .gap(px(8.))
                    .px(px(16.))
                    .pb(px(10.))
                    .children(notes)
                    .children(files)
                    .children(cards),
            );
        column()
            .flex_1()
            .min_h_0()
            .child(fields)
            .children(writing)
            .children(problem)
            .children(bar)
            .child(self.draw_foot(cx))
            .into_any_element()
    }
}

/// Whether an address belongs to the domain of a mail server on trial.
fn is_test(address: &str) -> bool {
    let host = address.trim().rsplit_once('@').map(|(_, host)| host);
    host.is_some_and(|host| host.eq_ignore_ascii_case("openworkspace.test"))
}

impl Render for Composer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let small = self.size == Size::Small;
        let full = self.size == Size::Full;
        let head = self.draw_head(cx);
        let inside = (!small).then(|| self.draw_inside(window, cx));
        let sheet = column()
            .relative()
            .key_context(CONTEXT)
            .occlude()
            .overflow_hidden()
            .bg(paint.surface)
            .border_1()
            .border_color(paint.outline_variant)
            .shadow_lg()
            .on_action(cx.listener(|this, _: &Send, window, cx| this.send(window, cx)))
            .on_action(cx.listener(|this, _: &Leave, window, cx| this.ask_close(window, cx)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, window, cx| {
                this.attach(paths.paths().to_vec(), window, cx);
            }))
            .child(head)
            .children(inside)
            .named("composer");
        let place = div().absolute().size_full().top_0().left_0().flex();
        if full {
            // What is behind it does not answer while it takes the window.
            let sheet = sheet.size_full().rounded(px(12.));
            return place
                .occlude()
                .p(px(24.))
                .bg(cx.theme().overlay)
                .child(sheet);
        }
        let sheet = sheet.rounded_t(px(12.)).mr(px(16.)).max_w_full();
        let sheet = if small {
            sheet.w(px(300.))
        } else {
            sheet.w(px(600.)).h(px(640.)).max_h_full()
        };
        place.items_end().justify_end().child(sheet)
    }
}
