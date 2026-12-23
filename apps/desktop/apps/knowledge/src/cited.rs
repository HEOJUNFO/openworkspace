//! An answer that names its sources by numbers, and the sources under it. A number in the text shows its source: the
//! page's `ReadOnlyAnswer` and `CitationList`.

use crate::model::Citation;
use gpui::{AnyElement, App, IntoElement, Role, SharedString, Window, div, prelude::*, px};
use ows_ui::{
    Named, Paints, Words, Workspace,
    markdown::markdown,
    open_link,
    parts::{column, quiet, row},
};
use std::rc::Rc;

/// The address a number in the text gets. It leads nowhere outside this app.
const CITED: &str = "cited:";

/// Makes the numbers of sources in a text, `[2]`, into links. What stands in code, and what is a link already, stays.
fn with_links(text: &str) -> String {
    let (mut out, mut rest, mut in_code) = (String::new(), text, false);
    while let Some(at) = rest.find(['[', '`']) {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if rest.starts_with('`') {
            in_code = !in_code;
            out.push('`');
            rest = &rest[1..];
            continue;
        }
        let number = rest[1..].split(']').next().unwrap_or_default();
        let after = rest.get(number.len() + 2..).unwrap_or_default();
        let is_number =
            (1..=3).contains(&number.len()) && number.bytes().all(|byte| byte.is_ascii_digit());
        if is_number
            && !in_code
            && rest[1 + number.len()..].starts_with(']')
            && !after.starts_with(['(', ':'])
        {
            out.push_str(&format!("[\\[{number}\\]]({CITED}{number})"));
            rest = after;
        } else {
            out.push('[');
            rest = &rest[1..];
        }
    }
    out + rest
}

/// The answer and its sources. `shown` is the source a number was clicked for, and `show` is told of a click.
pub fn draw(
    id: &str,
    text: &str,
    citations: &[Citation],
    shown: Option<i64>,
    show: impl Fn(i64, &mut Window, &mut App) + Send + Sync + 'static,
    cx: &App,
) -> AnyElement {
    let answer = markdown(
        SharedString::from(format!("answer {id}")),
        with_links(text),
        cx,
    )
    .on_link_click(move |link, _, window, cx| {
        match link
            .strip_prefix(CITED)
            .and_then(|number| number.parse().ok())
        {
            Some(number) => show(number, window, cx),
            None => open_link(link, window, cx),
        }
    });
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_of_sources_become_links() {
        assert_eq!(
            with_links("At nine **[1]**[23]."),
            "At nine **[\\[1\\]](cited:1)**[\\[23\\]](cited:23)."
        );
    }

    #[test]
    fn other_brackets_stay() {
        for text in [
            "[a](https://example.org) [x] [ ] [2024] [1](b) [1]: c",
            "`row[1]` stays",
            "open [",
            "[12",
        ] {
            assert_eq!(with_links(text), text);
        }
    }
}
