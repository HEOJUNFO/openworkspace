//! What a search found: files by their names, the sources with their places, and the answer drawn from them.

use super::{NAMES, NamedFile, Results, Search};
use crate::model::Ready;
use gpui::{AnyElement, App, Context, IntoElement, Role, SharedString, div, prelude::*, px};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Loaded, Named, Paints, Route, When, Words, open,
    parts::{banner, column, empty, heading, quiet, row, symbol},
    passage::{marked, source_line, source_name},
    report::report_button,
};

impl Search {
    fn draw_files(&self, results: &Results, cx: &mut Context<Self>) -> Option<AnyElement> {
        // A file whose text was found stands among the sources, with its place in it.
        let inside = |file: &&NamedFile| {
            !results.page.passages.iter().any(|passage| {
                passage.is_file() && passage.resource.id == file.id && passage.text != file.name
            })
        };
        let files: Vec<_> = results.files.iter().filter(inside).collect();
        if files.is_empty() {
            return None;
        }
        let paint = cx.paint();
        let words = results.request["query"].as_str().unwrap_or_default();
        let lines: Vec<_> = files
            .iter()
            .take(self.names)
            .map(|file| {
                let route = Route::of(["file", &file.id]);
                row()
                    .id(SharedString::from(format!("file {}", file.id)))
                    .role(Role::Link)
                    .relative()
                    .gap(px(8.))
                    .p(px(8.))
                    .rounded(px(8.))
                    .cursor_pointer()
                    .hover(|line| line.bg(paint.surface_container))
                    .child(symbol("draft").size(px(18.)))
                    .child(div().flex_1().min_w_0().truncate().child(marked(
                        file.name.clone(),
                        words,
                        cx,
                    )))
                    .child(quiet(cx.short(file.changed), cx))
                    .on_click(move |_, window, cx| open(route.clone(), window, cx))
                    .named(format!("file {}", file.name))
            })
            .collect();
        let more = files.len() > self.names;
        Some(
            column()
                .child(self.draw_title("knowledge.search.names", files.len(), false, cx))
                .children(lines)
                .children(more.then(|| {
                    Button::new("more-names")
                        .ghost()
                        .small()
                        .label(cx.text("knowledge.search.moreNames"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.names += NAMES.1;
                            cx.notify();
                        }))
                        .named("more-names")
                }))
                .into_any_element(),
        )
    }

    fn draw_title(&self, text: &str, count: usize, more: bool, cx: &App) -> gpui::Div {
        let count = format!("{count}{}", if more { "+" } else { "" });
        row()
            .gap(px(8.))
            .py(px(6.))
            .child(heading(cx.text(text)).text_size(px(15.)))
            .child(quiet(count, cx))
    }

    fn draw_report(&self, about: &str, words: &str, cx: &App) -> Option<AnyElement> {
        let words: String = words.chars().take(120).collect();
        let output = format!("{about}:{words}");
        self.reports
            .then(|| report_button(output, "search_result", cx).into_any_element())
    }

    fn draw_answer(&self, results: &Results, cx: &mut Context<Self>) -> Option<AnyElement> {
        let paint = cx.paint();
        let words = results.request["query"].as_str().unwrap_or_default();
        let content = match self.answer.as_ref()? {
            Loaded::Waiting => quiet(cx.text("knowledge.search.answering"), cx).into_any_element(),
            Loaded::Failed(error) => {
                ows_ui::fields::problem(cx.problem(error), cx).into_any_element()
            }
            Loaded::Ready(answer) => {
                if answer.found {
                    column()
                        .gap(px(8.))
                        // The page shows the words as they came. Here their marks are drawn and their numbers
                        // lead to the sources, as in a notebook: one answer reads like the other.
                        .child(
                            row()
                                .items_start()
                                .gap(px(8.))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .child(answer.draw("search-answer", cx)),
                                )
                                .children(self.draw_report("search-answer", words, cx)),
                        )
                        .child(quiet(cx.text("knowledge.search.sources"), cx))
                        .children(answer.sources.iter().enumerate().map(|(at, passage)| {
                            source_line(passage, None, Some(at + 1), words, cx)
                        }))
                        .into_any_element()
                } else {
                    quiet(cx.text("knowledge.search.noAnswer"), cx).into_any_element()
                }
            }
        };
        Some(
            div()
                .relative()
                .p(px(12.))
                .rounded(px(10.))
                .bg(paint.surface_container)
                .child(content)
                .named("answer")
                .into_any_element(),
        )
    }

    pub(super) fn draw_results(&self, results: &Results, cx: &mut Context<Self>) -> AnyElement {
        let page = &results.page;
        let words = results.request["query"].as_str().unwrap_or_default();
        let files = self.draw_files(results, cx);
        if files.is_none() && page.passages.is_empty() && page.next_cursor.is_none() {
            return empty(
                "search",
                cx.text("knowledge.search.empty"),
                Some(cx.text("knowledge.search.tryAgain")),
                cx,
            )
            .named("empty")
            .into_any_element();
        }
        let missing: Vec<_> = page
            .unavailable_modules
            .iter()
            .map(|module| source_name(module, cx).to_string())
            .collect();
        let missing = (!missing.is_empty()).then(|| {
            let missing = missing.join(", ");
            let text = cx.text_with("knowledge.search.partial", &[("sources", missing.into())]);
            banner("info", text, cx)
        });
        let asking = matches!(self.answer, Some(Loaded::Waiting));
        let ask = (self.can_answer == Ready::Yes && !page.passages.is_empty()).then(|| {
            Button::new("ask")
                .outline()
                .small()
                .icon(symbol("wand_stars"))
                .label(cx.text("knowledge.answer"))
                .disabled(asking)
                .on_click(cx.listener(|this, _, _, cx| this.ask(cx)))
                .named("ask")
        });
        let has_more = page.next_cursor.is_some();
        let sources = (!page.passages.is_empty() || has_more).then(|| {
            let count = page.passages.len();
            column()
                .child(
                    self.draw_title("knowledge.search.sources", count, has_more, cx)
                        .children(
                            (count > 0)
                                .then(|| self.draw_report("search", words, cx))
                                .flatten(),
                        )
                        .child(div().flex_1())
                        .children(ask),
                )
                .children(self.draw_answer(results, cx))
                .children(page.passages.iter().enumerate().map(|(at, passage)| {
                    let name = results
                        .files
                        .iter()
                        .find(|file| passage.is_file() && file.id == passage.resource.id)
                        .map(|file| file.name.clone().into());
                    div()
                        .relative()
                        .child(source_line(passage, name, None, words, cx))
                        .named(format!("result {}", at + 1))
                }))
                .children(has_more.then(|| {
                    Button::new("more-sources")
                        .ghost()
                        .small()
                        .label(cx.text("knowledge.search.more"))
                        .disabled(self.reading_more)
                        .on_click(cx.listener(|this, _, _, cx| this.read_more(cx)))
                        .named("more-sources")
                }))
        });
        column()
            .gap(px(12.))
            .children(missing)
            .children(files)
            .children(sources)
            .into_any_element()
    }
}
