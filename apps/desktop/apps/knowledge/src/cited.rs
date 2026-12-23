//! An answer that names its sources by numbers, and the sources under it. A number in the text shows its source: the
//! page's `ReadOnlyAnswer` and `CitationList`.

use crate::model::Citation;
use gpui::{AnyElement, App, IntoElement, Role, SharedString, Window, div, prelude::*, px};
use ows_ui::{
    Named, Paints, Words, Workspace,
    cited::cited,
    open_link,
    parts::{column, quiet, row},
};
use std::rc::Rc;

/// The answer and its sources. `shown` is the source a number was clicked for, and `show` is told of a click.
pub fn draw(
    id: &str,
    text: &str,
    citations: &[Citation],
    shown: Option<usize>,
    show: impl Fn(usize, &mut Window, &mut App) + Send + Sync + 'static,
    cx: &App,
) -> AnyElement {
    let answer = cited(SharedString::from(format!("answer {id}")), text, show, cx);
    let sources: Vec<_> = citations
        .iter()
        .map(|citation| draw_source(id, citation, shown == Some(citation.number), cx))
        .collect();
    column()
        .gap(px(8.))
        .child(div().relative().child(answer).named(format!("answer {id}")))
        .when(!sources.is_empty(), |answer| {
            answer.child(quiet(cx.text("knowledge.notebooks.citations"), cx))
        })
        .children(sources)
        .into_any_element()
}

fn draw_source(id: &str, citation: &Citation, shown: bool, cx: &App) -> AnyElement {
    let paint = cx.paint();
    let number = citation.number;
    let href = citation.href.clone().map(Rc::new);
    let leads = href.is_some();
    div()
        .id(SharedString::from(format!("citation {id} {number}")))
        .role(if leads { Role::Link } else { Role::ListItem })
        .relative()
        .p(px(8.))
        .rounded(px(8.))
        .border_1()
        .border_color(if shown {
            paint.primary
        } else {
            paint.outline_variant
        })
        .when(shown, |line| {
            line.bg(paint.primary_container)
                .text_color(paint.on_primary_container)
        })
        .when(leads, |line| {
            line.cursor_pointer().when(!shown, |line| {
                line.hover(|line| line.bg(paint.surface_container))
            })
        })
        .child(
            row().gap(px(8.)).child(format!("[{number}]")).child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(citation.source_title.clone()),
            ),
        )
        .child(
            div()
                .text_size(px(13.))
                .line_clamp(3)
                .child(one_line(&citation.excerpt)),
        )
        .when_some(href, |line, href| {
            line.on_click(move |_, window, cx| {
                // The page's own address of a place in the workspace.
                if Workspace::try_of(cx).is_some() {
                    open_link(&href, window, cx);
                }
            })
        })
        .named(format!("citation {number}"))
        .into_any_element()
}

pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
