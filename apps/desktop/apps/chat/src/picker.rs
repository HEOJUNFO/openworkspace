//! The picker of emoji: the characters by their groups, the pictures of the workspace and of the organization, and a
//! field that finds one in all of them.

use crate::{
    emoji::{Emoji, GROUPS, TONES, catalog, find},
    form::Form,
    stickers::{self, stickers},
};
use base64::Engine;
use gpui::{
    AnyElement, AppContext, Context, DismissEvent, Entity, EventEmitter, IntoElement,
    ParentElement, Render, SharedString, Styled, Subscription, UniformListScrollHandle, Window,
    div, prelude::*, px, uniform_list,
};
use gpui_component::{
    Selectable, Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use ows_api::chat;
use ows_ui::{
    Calls, Loaded, Named, Paints, Words, Workspace, files,
    parts::{Parts, column, quiet, row, symbol, toast, waiting},
    pick::choice_button,
};
use std::ops::Range;

pub struct Picked(pub String);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Pack {
    Letters,
    Animated,
    Solid,
    /// What the organization added.
    Own,
}
const PACKS: [(Pack, &str); 4] = [
    (Pack::Letters, "chat.emoji.standard"),
    (Pack::Animated, "chat.emoji.animated"),
    (Pack::Solid, "chat.emoji.threeD"),
    (Pack::Own, "chat.emoji.org"),
];
/// The best of all groups come first.
const BEST: &str = "featured";
/// The groups of the pictures, each with the character that stands for it.
const TOPICS: [(&str, &str, &str); 5] = [
    (BEST, "\u{2b50}", "chat.emoji.featured"),
    ("faces", "\u{1f604}", "chat.emoji.smiles"),
    ("gestures", "\u{1f44b}", "chat.emoji.gestures"),
    ("moods", "\u{1fae0}", "chat.emoji.moods"),
    ("party", "\u{1f389}", "chat.emoji.party"),
];
/// What people use most, as the page has them.
const POPULAR: [&str; 48] = [
    "\u{1f44d}",
    "\u{2764}\u{fe0f}",
    "\u{1f602}",
    "\u{1f389}",
    "\u{1f525}",
    "\u{1f60d}",
    "\u{1f680}",
    "\u{1f440}",
    "\u{2b50}",
    "\u{1f600}",
    "\u{1f609}",
    "\u{1f60e}",
    "\u{1f62e}",
    "\u{1f622}",
    "\u{1f621}",
    "\u{1f4a1}",
    "\u{2705}",
    "\u{1f44b}",
    "\u{1f44f}",
    "\u{1f64c}",
    "\u{2728}",
    "\u{1f4af}",
    "\u{1f3af}",
    "\u{1f973}",
    "\u{1f64f}",
    "\u{1f60a}",
    "\u{1f914}",
    "\u{1f44c}",
    "\u{270c}\u{fe0f}",
    "\u{1f4aa}",
    "\u{1f91d}",
    "\u{1f44e}",
    "\u{1faf6}",
    "\u{1f929}",
    "\u{1fae1}",
    "\u{1f4cc}",
    "\u{1f4c8}",
    "\u{1f4c5}",
    "\u{2615}",
    "\u{1f370}",
    "\u{1f605}",
    "\u{1f979}",
    "\u{1fae0}",
    "\u{1f92b}",
    "\u{1f4ac}",
    "\u{1f49c}",
    "\u{1f308}",
    "\u{1f33b}",
];
const HEIGHT: f32 = 252.;

pub struct Picker {
    search: Entity<InputState>,
    pack: Pack,
    group: &'static str,
    own: Loaded<chat::EmojiListOutput>,
    scroll: UniformListScrollHandle,
    _typed: Subscription,
}
impl EventEmitter<Picked> for Picker {}
impl EventEmitter<DismissEvent> for Picker {}

/// An emoji as it is offered: what is written for it, and its name.
struct Offered {
    value: String,
    name: SharedString,
}

impl Picker {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("chat.emoji.search");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        search.update(cx, |search, cx| search.focus(window, cx));
        let typed = cx.subscribe(&search, |this, _, event, cx| match event {
            InputEvent::PressEnter { .. } => {
                if let Some(first) = this.shown(cx).into_iter().next() {
                    cx.emit(Picked(first.value));
                }
            }
            _ => cx.notify(),
        });
        let mut this = Self {
            search,
            pack: Pack::Letters,
            group: BEST,
            own: Loaded::Waiting,
            scroll: UniformListScrollHandle::new(),
            _typed: typed,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        cx.call::<chat::EmojiList>(chat::EmojiListInput {}, |this, own, cx| {
            this.own.take(own);
            cx.notify();
        });
    }

    fn tone(cx: &gpui::App) -> String {
        let store = &Workspace::of(cx).store;
        store.choice("chat.emoji.tone").unwrap_or_default()
    }
    fn searches(&self, cx: &gpui::App) -> bool {
        !self.search.read(cx).value().trim().is_empty()
    }

    fn shown(&self, cx: &gpui::App) -> Vec<Offered> {
        let (tone, language) = (Self::tone(cx), cx.language());
        let letter = |emoji: &Emoji| Offered {
            value: emoji.with_tone(&tone),
            name: emoji.name(language).to_owned().into(),
        };
        let query = self.search.read(cx).value().trim().to_lowercase();
        let own = self.own.ready().map(|own| own.items.as_slice());
        let own = own.unwrap_or_default().iter();
        let own = own
            .filter(|one| one.status == "approved")
            .map(|one| Offered {
                value: format!(":org_{}:", one.name),
                name: one.name.clone().into(),
            });
        let picture = |one: &stickers::Sticker| {
            let named = find(&one.glyph);
            let name = named
                .first()
                .map_or(one.token.as_str(), |emoji| emoji.name(language));
            Offered {
                value: one.token.clone(),
                name: name.to_owned().into(),
            }
        };
        if !query.is_empty() {
            let found = find(&query);
            let term = query.replace(' ', "_");
            let pictures = stickers().iter().filter(|one| {
                one.token.contains(&term) || found.iter().any(|emoji| emoji.glyph == one.glyph)
            });
            let letters = found.iter().map(|emoji| letter(emoji));
            return letters
                .chain(pictures.map(picture))
                .chain(own.filter(|one| one.value.contains(&term)))
                .collect();
        }
        match self.pack {
            Pack::Own => own.collect(),
            Pack::Letters if self.group == BEST => {
                let best = POPULAR
                    .iter()
                    .filter_map(|glyph| find(glyph).into_iter().next());
                best.map(letter).collect()
            }
            Pack::Letters => catalog()[self.group].iter().map(letter).collect(),
            pack => {
                let ours = stickers().iter().filter(|one| {
                    let here = one.group == self.group || self.group == BEST && one.featured;
                    here && one.animated == (pack == Pack::Animated)
                });
                ours.map(picture).collect()
            }
        }
    }

    /// How many stand in a row. Pictures alone are shown larger.
    fn across(&self, cx: &gpui::App) -> usize {
        let large = matches!(self.pack, Pack::Animated | Pack::Solid) && !self.searches(cx);
        if large { 5 } else { 9 }
    }

    fn rows(&mut self, rows: Range<usize>, window: &mut Window, cx: &mut Context<Self>) -> Parts {
        let (shown, paint, across) = (self.shown(cx), cx.paint(), self.across(cx));
        let (cell, size) = if across == 5 { (58., 36.) } else { (34., 20.) };
        let mut lines = vec![];
        for at in rows {
            let mut cells = vec![];
            for one in shown.iter().skip(at * across).take(across) {
                let (value, name) = (one.value.clone(), one.name.clone());
                let cell = div()
                    .id(SharedString::from(value.clone()))
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(cell))
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(|cell| cell.bg(paint.surface_hover))
                    .tooltip(move |window, cx| {
                        gpui_component::tooltip::Tooltip::new(name.clone()).build(window, cx)
                    })
                    .child(stickers::emoji(&value, size, window, cx))
                    .on_click(cx.listener({
                        let value = value.clone();
                        move |_, _, _, cx| cx.emit(Picked(value.clone()))
                    }))
                    .named(format!("emoji {value}"));
                cells.push(cell);
            }
            let line = row().h(px(cell_height(across))).children(cells);
            lines.push(line.into_any_element());
        }
        lines
    }

    fn turn(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search
            .update(cx, |search, cx| search.set_value("", window, cx));
        self.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
        cx.notify();
    }

    /// The groups of the pack that is open, each by an emoji of its own.
    fn groups(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let paint = cx.paint();
        let searching = self.searches(cx);
        let groups: Vec<(&'static str, &'static str, String)> = match self.pack {
            Pack::Own => return None,
            _ if searching => return None,
            Pack::Letters => {
                let best = (BEST, "\u{2b50}", "chat.emoji.popular".to_owned());
                let named =
                    GROUPS.map(|(group, glyph)| (group, glyph, format!("chat.emoji.{group}")));
                [best].into_iter().chain(named).collect()
            }
            _ => TOPICS
                .map(|(group, glyph, label)| (group, glyph, label.to_owned()))
                .into(),
        };
        let tabs = groups.into_iter().map(|(group, glyph, label)| {
            let label = cx.text(&label);
            div()
                .id(group)
                .relative()
                .p(px(4.))
                .rounded(px(6.))
                .text_size(px(16.))
                .cursor_pointer()
                .when(self.group == group, |tab| tab.bg(paint.primary_container))
                .hover(|tab| tab.bg(paint.surface_hover))
                .tooltip(move |window, cx| {
                    gpui_component::tooltip::Tooltip::new(label.clone()).build(window, cx)
                })
                .child(glyph)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.group = group;
                    this.turn(window, cx);
                }))
                .named(format!("emoji-group {group}"))
        });
        let tabs: Vec<_> = tabs.collect();
        Some(row().justify_between().children(tabs).into_any_element())
    }

    /// Asks for a picture and a name for it, and adds it to those of the organization.
    fn upload(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let reviewed = self.own.ready().is_some_and(|own| own.requires_review);
        files::choose(false, window, cx, move |_, paths, window, cx| {
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let Ok(bytes) = std::fs::read(&path) else {
                return toast(cx.text("chat.cover.unreadable"), window, cx);
            };
            let content = base64::engine::general_purpose::STANDARD.encode(bytes);
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase();
            let fits = |letter: char| {
                if letter.is_ascii_alphanumeric() {
                    letter
                } else {
                    '_'
                }
            };
            let name: String = name.chars().map(fits).take(32).collect();
            let hint = if reviewed {
                "chat.emoji.requiresReview"
            } else {
                "chat.emoji.hint"
            };
            let view = cx.weak_entity();
            let form = Form::new()
                .line("emoji-name", cx.text("chat.emoji.name"), &name, window, cx)
                .note(cx.text(hint));
            form.open(
                cx.text("chat.emoji.upload"),
                cx.text("chat.emoji.upload"),
                move |form, window, cx| {
                    let input = chat::EmojiUploadInput {
                        name: form.text("emoji-name", cx),
                        content: content.clone(),
                    };
                    let view = view.clone();
                    form.send::<chat::EmojiUpload>(input, window, cx, move |_, _, cx| {
                        view.update(cx, |this, cx| this.read(cx)).ok();
                    });
                },
                window,
                cx,
            );
        });
    }
}

const fn cell_height(across: usize) -> f32 {
    if across == 5 { 62. } else { 36. }
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let searching = self.searches(cx);
        let (count, across) = (self.shown(cx).len(), self.across(cx));
        let packs = PACKS.map(|(pack, label)| {
            Button::new(label)
                .ghost()
                .small()
                .label(cx.text(label))
                .selected(!searching && self.pack == pack)
                .on_click(cx.listener(move |this, _, window, cx| {
                    (this.pack, this.group) = (pack, BEST);
                    this.turn(window, cx);
                }))
                .named(label.replace("chat.emoji.", "emoji-pack "))
        });
        let tones = TONES.map(|tone| (tone.to_owned(), format!("\u{1f44b}{tone}").into()));
        let tone = (self.pack == Pack::Letters || searching).then(|| {
            let view = cx.weak_entity();
            let tone = Self::tone(cx);
            let tone = choice_button("tone", &tone, tones.into(), move |tone, _, cx| {
                Workspace::of(cx).store.choose("chat.emoji.tone", &tone);
                view.update(cx, |_, cx| cx.notify()).ok();
            });
            tone.into_any_element()
        });
        let upload = self.own.ready().is_some_and(|own| own.can_upload);
        let upload = (upload && self.pack == Pack::Own && !searching).then(|| {
            let button = Button::new("upload-emoji")
                .outline()
                .small()
                .icon(symbol("upload"))
                .label(cx.text("chat.emoji.upload"))
                .on_click(cx.listener(|this, _, window, cx| this.upload(window, cx)));
            row().child(button.named("upload-emoji"))
        });
        let list = if count > 0 {
            uniform_list("emoji", count.div_ceil(across), cx.processor(Self::rows))
                .track_scroll(&self.scroll)
                .h(px(HEIGHT))
                .into_any_element()
        } else {
            let own = self.pack == Pack::Own && !searching;
            let words = match &self.own {
                Loaded::Waiting if own => waiting(cx).into_any_element(),
                Loaded::Failed(_) if own => {
                    quiet(cx.text("chat.emoji.unavailablePack"), cx).into_any_element()
                }
                _ => quiet(cx.text("chat.emoji.empty"), cx).into_any_element(),
            };
            div()
                .h(px(HEIGHT))
                .p(px(16.))
                .child(words)
                .into_any_element()
        };
        column()
            .occlude()
            .w(px(332.))
            .p(px(10.))
            .gap(px(8.))
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .border_1()
            .border_color(paint.outline_variant)
            .rounded(px(10.))
            .shadow_lg()
            .on_mouse_down_out(cx.listener(|_, _, _, cx| cx.emit(DismissEvent)))
            .on_key_down(cx.listener(|_, event: &gpui::KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    cx.emit(DismissEvent);
                }
            }))
            .child(
                row()
                    .gap(px(6.))
                    .child(
                        div()
                            .flex_1()
                            .relative()
                            .child(Input::new(&self.search))
                            .named("emoji-search"),
                    )
                    .children(tone),
            )
            .child(row().gap(px(2.)).children(packs))
            .children(self.groups(cx))
            .children(upload)
            .child(list)
            .named("emoji-picker")
    }
}
