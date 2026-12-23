//! The emoji, from the page's own catalog, and the picker that finds one by its group or by a word.

use gpui::{
    AppContext, ClickEvent, Context, DismissEvent, Entity, EventEmitter, IntoElement,
    ParentElement, Render, SharedString, Styled, Subscription, UniformListScrollHandle, Window,
    div, prelude::*, px, uniform_list,
};
use gpui_component::input::{Input, InputEvent, InputState};
use ows_ui::{
    Language, Named, Paints, Words,
    parts::{column, quiet, row},
};
use std::{collections::HashMap, ops::Range, sync::OnceLock};

const ACROSS: usize = 9;
/// The groups in the page's order, each with the emoji that stands for it.
const GROUPS: [(&str, &str); 9] = [
    ("faces", "\u{1f600}"),
    ("people", "\u{1f44b}"),
    ("nature", "\u{1f435}"),
    ("food", "\u{1f347}"),
    ("travel", "\u{1f30d}"),
    ("activities", "\u{1f383}"),
    ("objects", "\u{1f453}"),
    ("symbols", "\u{1f3e7}"),
    ("flags", "\u{1f3c1}"),
];

pub struct Emoji {
    pub glyph: String,
    english: String,
    chinese: String,
    /// Everything it is found by, in small letters.
    words: String,
}
impl Emoji {
    pub fn name(&self, language: Language) -> &str {
        match language {
            Language::Chinese => &self.chinese,
            Language::English => &self.english,
        }
    }
}

fn catalog() -> &'static HashMap<String, Vec<Emoji>> {
    static CATALOG: OnceLock<HashMap<String, Vec<Emoji>>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let file = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../modules/chat/client/emoji-data.json"
        ));
        let groups: HashMap<String, Vec<Vec<String>>> =
            serde_json::from_str(file).expect("the page's emoji can be read");
        let read = |given: Vec<String>| {
            let part = |at: usize| given.get(at).cloned().unwrap_or_default();
            Emoji {
                glyph: part(0),
                english: part(1),
                chinese: part(2),
                words: given[1..].join(" ").to_lowercase(),
            }
        };
        let groups = groups.into_iter();
        groups
            .map(|(name, all)| (name, all.into_iter().map(read).collect()))
            .collect()
    })
}

/// The emoji every word of `query` stands for.
pub fn find(query: &str) -> Vec<&'static Emoji> {
    let query = query.trim().to_lowercase();
    let all = GROUPS.iter().filter_map(|(name, _)| catalog().get(*name));
    let fits = |emoji: &&Emoji| {
        let mut words = query.split_whitespace();
        emoji.glyph == query || words.all(|word| emoji.words.contains(word))
    };
    let mut found: Vec<_> = all.flatten().filter(fits).collect();
    // The rocket itself comes before the astronaut, who is found by it too.
    found.sort_by_key(|emoji| {
        let is_named = emoji.english.eq_ignore_ascii_case(&query) || emoji.chinese == query;
        (!is_named, !emoji.words.starts_with(&query))
    });
    found
}

pub struct Picked(pub String);

pub struct Picker {
    search: Entity<InputState>,
    group: &'static str,
    scroll: UniformListScrollHandle,
    _typed: Subscription,
}
impl EventEmitter<Picked> for Picker {}
impl EventEmitter<DismissEvent> for Picker {}

impl Picker {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let placeholder = cx.text("chat.emoji.search");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        search.update(cx, |search, cx| search.focus(window, cx));
        let typed = cx.subscribe(&search, |this, _, event, cx| match event {
            InputEvent::PressEnter { .. } => {
                if let Some(first) = this.shown(cx).first() {
                    cx.emit(Picked(first.glyph.clone()));
                }
            }
            _ => cx.notify(),
        });
        Self {
            search,
            group: GROUPS[0].0,
            scroll: UniformListScrollHandle::new(),
            _typed: typed,
        }
    }

    fn shown(&self, cx: &Context<Self>) -> Vec<&'static Emoji> {
        let query = self.search.read(cx).value();
        if query.trim().is_empty() {
            return catalog()[self.group].iter().collect();
        }
        find(&query)
    }

    fn rows(
        &mut self,
        rows: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let (shown, paint, language) = (self.shown(cx), cx.paint(), cx.language());
        let line = |at: usize| {
            let emoji = shown.iter().skip(at * ACROSS).take(ACROSS);
            row().h(px(36.)).children(emoji.map(|emoji| {
                let glyph = emoji.glyph.clone();
                div()
                    .id(SharedString::from(glyph.clone()))
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(34.))
                    .rounded(px(6.))
                    .text_size(px(20.))
                    .cursor_pointer()
                    .hover(|cell| cell.bg(paint.surface_hover))
                    .tooltip({
                        let name = SharedString::from(emoji.name(language).to_owned());
                        move |window, cx| {
                            gpui_component::tooltip::Tooltip::new(name.clone()).build(window, cx)
                        }
                    })
                    .child(glyph.clone())
                    .on_click(cx.listener({
                        let glyph = glyph.clone();
                        move |_, _: &ClickEvent, _, cx| cx.emit(Picked(glyph.clone()))
                    }))
                    .named(format!("emoji {glyph}"))
            }))
        };
        rows.map(|at| line(at).into_any_element()).collect()
    }
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let count = self.shown(cx).len();
        let searching = !self.search.read(cx).value().trim().is_empty();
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
            .child(Input::new(&self.search))
            .child(
                row()
                    .justify_between()
                    .children(GROUPS.map(|(group, glyph)| {
                        let label = cx.text(&format!("chat.emoji.{group}"));
                        let open = !searching && self.group == group;
                        div()
                            .id(group)
                            .relative()
                            .p(px(5.))
                            .rounded(px(6.))
                            .text_size(px(17.))
                            .cursor_pointer()
                            .when(open, |tab| tab.bg(paint.primary_container))
                            .hover(|tab| tab.bg(paint.surface_hover))
                            .tooltip(move |window, cx| {
                                gpui_component::tooltip::Tooltip::new(label.clone())
                                    .build(window, cx)
                            })
                            .child(glyph)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.group = group;
                                this.search
                                    .update(cx, |search, cx| search.set_value("", window, cx));
                                this.scroll.scroll_to_item(0, gpui::ScrollStrategy::Top);
                                cx.notify();
                            }))
                            .named(format!("emoji-group {group}"))
                    })),
            )
            .child(if count == 0 {
                let words = quiet(cx.text("chat.emoji.empty"), cx).p(px(16.));
                words.h(px(252.)).into_any_element()
            } else {
                uniform_list("emoji", count.div_ceil(ACROSS), cx.processor(Self::rows))
                    .track_scroll(&self.scroll)
                    .h(px(252.))
                    .into_any_element()
            })
            .named("emoji-picker")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emoji_are_found_by_words_in_both_languages() {
        assert!(
            GROUPS
                .iter()
                .all(|(group, _)| !catalog()[*group].is_empty())
        );
        assert_eq!(find("waving hand")[0].glyph, "\u{1f44b}");
        assert_eq!(find("\u{6325}\u{624b}")[0].glyph, "\u{1f44b}");
        assert_eq!(find("rocket")[0].glyph, "\u{1f680}");
        assert!(find("no such emoji at all").is_empty());
    }
}
