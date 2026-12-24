//! The person's own settings of the chat. Each one holds as soon as it is changed.

use crate::{Chat, book::Book};
use gpui::{
    AnyElement, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window, div, px,
};
use gpui_component::{Disableable, WindowExt, switch::Switch};
use ows_api::{chat, translation};
use ows_ui::{
    Calls, Named, Paints, Words, Workspace,
    parts::{column, quiet, row, toast_problem},
};

/// Whether conversations open beside the list of Home.
pub const SPLIT: &str = "chat.split";

impl Chat {
    pub fn settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (view, book) = (cx.entity(), self.book.clone());
        let split = self.split;
        let settings = cx.new(|cx| Settings::new(view, book, split, cx));
        let title = cx.text("chat.settings.title");
        window.open_dialog(cx, move |dialog, _, _| {
            dialog
                .w(px(560.))
                .title(title.clone())
                .child(settings.clone())
        });
    }
}

struct Settings {
    chat: Entity<Chat>,
    book: Entity<Book>,
    split: bool,
    _follows: Subscription,
}
impl Settings {
    fn new(chat: Entity<Chat>, book: Entity<Book>, split: bool, cx: &mut Context<Self>) -> Self {
        let follows = cx.observe(&book, |_, _, cx| cx.notify());
        Self {
            chat,
            book,
            split,
            _follows: follows,
        }
    }

    #[allow(clippy::too_many_arguments)] // A switch of the settings, with all that is said and done with it.
    fn line(
        &self,
        name: &'static str,
        label: SharedString,
        lead: SharedString,
        on: bool,
        fixed: bool,
        turn: impl Fn(&mut Self, bool, &mut Window, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let switch = Switch::new(name)
            .checked(on)
            .disabled(fixed)
            .accessibility_label(label.clone())
            .on_click(cx.listener(move |this, on: &bool, window, cx| turn(this, *on, window, cx)));
        row()
            .items_start()
            .gap(px(16.))
            .py(px(10.))
            .border_b_1()
            .border_color(cx.paint().outline_variant)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(label)
                    .child(quiet(lead, cx)),
            )
            .child(div().relative().flex_none().child(switch).named(name))
            .into_any_element()
    }
    fn prefer(&self, change: chat::PreferenceUpdateInput, window: &Window, cx: &mut Context<Self>) {
        self.book
            .update(cx, |book, cx| book.prefer(change, window, cx));
    }
}
impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let own = self.book.read(cx).settings.clone();
        let split = self.line(
            "setting-split",
            cx.text("chat.splitPane"),
            cx.text("chat.splitPane.hint"),
            self.split,
            false,
            |this, on, _, cx| {
                this.split = on;
                Workspace::of(cx).store.choose(SPLIT, &on);
                this.chat.update(cx, |chat, cx| chat.set_split(on, cx));
                cx.notify();
            },
            cx,
        );
        let policy = own.receipt_policy.as_deref().unwrap_or("personal");
        let receipts = self.line(
            "setting-receipts",
            cx.text("chat.receipts.title"),
            cx.text(match policy {
                "on" => "chat.receipts.forcedOn",
                "off" => "chat.receipts.forcedOff",
                _ => "chat.receipts.hint",
            }),
            own.read_receipts == Some(true),
            policy != "personal",
            |this, on, window, cx| {
                let change = chat::PreferenceUpdateInput {
                    read_receipts: Some(on),
                    ..Default::default()
                };
                this.prefer(change, window, cx);
            },
            cx,
        );
        let translation = self.book.read(cx).translation.clone();
        let automatic = translation.map(|status| status.automatic).map(|automatic| {
            let note = match &automatic.locked {
                Some(locked) => cx.text_with(
                    "chat.settings.locked",
                    &[
                        ("level", (&locked.level).into()),
                        ("reason", (&locked.reason).into()),
                    ],
                ),
                None => cx.text(match automatic.level.as_str() {
                    "deployment" => "chat.settings.fromDeployment",
                    "organization" => "chat.settings.fromOrganization",
                    "person" => "chat.settings.fromYou",
                    _ => "chat.settings.fromDefault",
                }),
            };
            let lead = format!(
                "{} {note}",
                cx.text("chat.settings.automaticTranslationHint")
            );
            let version = automatic.version;
            self.line(
                "setting-translation",
                cx.text("chat.settings.automaticTranslation"),
                lead.into(),
                automatic.value,
                automatic.locked.is_some(),
                move |_, value, window, cx| {
                    let input = translation::AutomaticSetInput {
                        value: Some(value),
                        expected_version: version,
                    };
                    cx.call_in::<translation::AutomaticSet>(
                        window,
                        input,
                        |this, answer, window, cx| match answer {
                            Ok(_) => this.book.update(cx, |book, cx| book.read_translation(cx)),
                            Err(error) => toast_problem(&error, window, cx),
                        },
                    );
                },
                cx,
            )
        });
        let outside = self.line(
            "setting-previews",
            cx.text("chat.settings.outsideLinkPreviews"),
            cx.text("chat.settings.outsideLinkPreviewsHint"),
            own.outside_link_previews != Some(false),
            false,
            |this, on, window, cx| {
                let change = chat::PreferenceUpdateInput {
                    outside_link_previews: Some(on),
                    ..Default::default()
                };
                this.prefer(change, window, cx);
            },
            cx,
        );
        column()
            .child(split)
            .child(receipts)
            .children(automatic)
            .child(outside)
    }
}
