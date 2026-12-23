//! What stands around an answer: how the times in the question were read, and what the answer comes from.

use crate::{sources, talk::Talk};
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px,
};
use gpui_component::{Sizable, button::Button};
use jiff::civil::{Date, DateTime, Time, Weekday};
use ows_api::copilot::{
    run_read::{Passage, SourceCitation, Value2},
    session_read::Turn as Run,
};
use ows_ui::{
    Named, Paints, When, Words, open_link,
    parts::{column, quiet, row, symbol},
    route::encode,
};

/// A reading of a time, as the person writes dates.
fn shown(value: &Value2, cx: &App) -> String {
    let clock = cx.clock();
    let day = |text: &Option<String>| {
        let text = text.as_deref().unwrap_or_default();
        text.parse::<Date>()
            .map_or(text.to_owned(), |date| clock.date_of(date))
    };
    match value.kind.as_str() {
        "date" => day(&value.date),
        "range" => format!("{} \u{2013} {}", day(&value.start), day(&value.end)),
        "time" => {
            let text = value.time.as_deref().unwrap_or_default();
            text.parse::<Time>()
                .map_or(text.to_owned(), |time| clock.time_as(time))
        }
        _ => {
            let text = value.local.as_deref().unwrap_or_default();
            let at = text.parse::<DateTime>().map_or(text.to_owned(), |at| {
                format!("{} {}", clock.date_of(at.date()), clock.time_as(at.time()))
            });
            let zone = value.time_zone.as_deref().unwrap_or_default();
            format!("{at} ({zone})")
        }
    }
}
/// The day a choice says, written out so that it can be read in one way only.
fn plain(value: &Value2) -> String {
    let text = match value.kind.as_str() {
        "date" => value.date.clone(),
        "range" => value.start.clone(),
        "time" => value.time.clone(),
        _ => value
            .local
            .as_ref()
            .map(|local| local.chars().take(10).collect()),
    };
    text.unwrap_or_default()
}

/// How the times in the question were read. One that can be read in two ways offers both.
pub fn times(run: &Run, cx: &mut Context<Talk>) -> Option<AnyElement> {
    let time = run.time.as_ref().filter(|time| !time.mentions.is_empty())?;
    let paint = cx.paint();
    let first = Weekday::from_monday_one_offset(time.frame.week.first_day as i8);
    let day = first.map_or(String::new(), |day| cx.clock().weekday(day, false));
    let frame = [
        ("zone", (&time.frame.time_zone).into()),
        ("day", day.into()),
    ];
    let lines = time.mentions.iter().filter_map(|mention| {
        let words = ("words", (&mention.text).into());
        match (mention.state.as_str(), &mention.value) {
            ("ambiguous", _) => {
                let choices = mention.candidates.iter().flatten().map(|choice| {
                    let (label, said) = (shown(&choice.value, cx), plain(&choice.value));
                    let name = format!("date {said}");
                    Button::new(SharedString::from(name.clone()))
                        .outline()
                        .small()
                        .label(label)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.say(said.clone(), window, cx);
                        }))
                        .named(name)
                });
                let choices: Vec<_> = choices.collect();
                Some(
                    column()
                        .gap(px(6.))
                        .child(cx.text_with("copilot.time.which", &[words]))
                        .child(row().flex_wrap().gap(px(6.)).children(choices)),
                )
            }
            ("unresolved", _) => {
                Some(div().child(cx.text_with("copilot.time.needsMore", &[words])))
            }
            (_, Some(value)) => {
                let value = ("value", shown(value, cx).into());
                Some(div().child(cx.text_with("copilot.time.read", &[words, value])))
            }
            _ => None,
        }
    });
    let lines: Vec<_> = lines.collect();
    (!lines.is_empty()).then(|| {
        column()
            .relative()
            .gap(px(4.))
            .px(px(12.))
            .py(px(8.))
            .rounded(px(8.))
            .bg(paint.surface_container)
            .text_size(px(13.))
            .children(lines)
            .child(
                row()
                    .gap(px(6.))
                    .child(symbol("schedule").size(px(14.)))
                    .child(quiet(cx.text_with("copilot.time.frame", &frame), cx)),
            )
            .named("times")
            .into_any_element()
    })
}

/// Where in the workspace a passage stands.
fn place_of(passage: &Passage) -> Option<String> {
    let anchor = &passage.anchor;
    let id = encode(&passage.resource.id);
    let part = |part: &Option<String>| part.as_deref().map(encode);
    Some(match anchor.kind.as_str() {
        "minutes" | "source" => anchor.href.clone().filter(|href| href.starts_with('#'))?,
        "message" => {
            let mut path = format!("#/chat/c/{}", part(&anchor.conversation)?);
            if let Some(thread) = part(&anchor.thread) {
                path = format!("{path}/t/{thread}");
            }
            format!("{path}/m/{id}")
        }
        "mailPart" => format!("#/mail/message/{}", part(&anchor.message_id)?),
        "calendarEvent" => format!(
            "#/calendar?event={}&calendar={}",
            part(&anchor.event_id)?,
            part(&anchor.calendar_id)?
        ),
        "task" => format!("#/calendar/tasks/item/{}", part(&anchor.task_id)?),
        "decision" => format!("#/projects/{}", part(&anchor.decision_id)?),
        "transcriptSegment" => format!(
            "#/meet/transcript/{id}/{}",
            part(&anchor.transcript_revision)?
        ),
        _ if passage.resource.r#type == "drive.file" => {
            format!("#/file/{id}?passage={}", encode(&passage.id))
        }
        _ => return None,
    })
}

/// A place to look something up: its name, and where it leads.
pub fn place_row(
    name: &str,
    icon: &str,
    lead: impl Into<SharedString>,
    link: Option<String>,
    cx: &App,
) -> AnyElement {
    let paint = cx.paint();
    let named = format!("cited {name}");
    let line = row()
        .id(SharedString::from(named.clone()))
        .relative()
        .gap(px(10.))
        .px(px(10.))
        .py(px(6.))
        .rounded(px(6.))
        .bg(paint.surface_container)
        .child(symbol(icon).size(px(18.)))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(name.to_owned()))
                .child(quiet(lead, cx).truncate()),
        );
    match link {
        Some(link) => line
            .cursor_pointer()
            .hover(|line| line.bg(paint.surface_hover))
            .on_click(move |_, window, cx| open_link(&link, window, cx))
            .named(named)
            .into_any_element(),
        None => line.named(named).into_any_element(),
    }
}

/// A passage: what it says, what it is from, and the way there.
pub fn passage_row(passage: &Passage, cx: &App) -> AnyElement {
    named_passage(passage, None, cx)
}
/// The same, by the name of what holds it.
pub fn named_passage(passage: &Passage, name: Option<&str>, cx: &App) -> AnyElement {
    let (kind, icon) = sources::name_of(&passage.resource.r#type, cx.language());
    let first = passage.text.lines().find(|line| !line.trim().is_empty());
    let title = name.or(first).unwrap_or(&kind).trim();
    let title: String = title.chars().take(120).collect();
    let when = (passage.updated_at > 0).then(|| cx.clock().short(passage.updated_at));
    let lead: Vec<_> = std::iter::once(kind.clone()).chain(when).collect();
    place_row(&title, icon, lead.join(" \u{b7} "), place_of(passage), cx)
}

/// What the answer comes from.
pub fn sources_of(citations: &[SourceCitation], answer: &str, cx: &App) -> Option<AnyElement> {
    if citations.is_empty() {
        return None;
    }
    let mut rows: Vec<AnyElement> = vec![];
    for citation in citations {
        match (citation.kind.as_str(), &citation.passage) {
            ("workspace", Some(passage)) => rows.push(passage_row(passage, cx)),
            ("project", _) => {
                let project = citation.project_id.as_deref().map(encode);
                let title = citation.title.clone().unwrap_or_default();
                let link = project.map(|id| format!("#/projects/p/{id}"));
                let word = cx.text("copilot.context.project");
                rows.push(place_row(&title, "assignment", word, link, cx));
                let mut items: Vec<_> = citation.items.iter().flatten().collect();
                // The answer names some of them by their tag: those come first.
                let named = |tag: &Option<String>| {
                    tag.as_ref()
                        .is_some_and(|tag| answer.contains(&format!("[{tag}]")))
                };
                items.sort_by_key(|item| !named(&item.tag));
                for item in items.into_iter().take(6) {
                    let quote = item.quotes.iter().flatten().next();
                    let lead = quote.map(|quote| quote.text.replace('\n', " "));
                    let link = Some(item.href.clone());
                    rows.push(place_row(
                        &item.label,
                        "notes",
                        lead.unwrap_or_default(),
                        link,
                        cx,
                    ));
                }
            }
            _ => {
                let label = citation.label.clone().unwrap_or_default();
                let lead = citation.operation.clone().unwrap_or_default();
                let link = citation.href.clone();
                let link = link.filter(|link| link.starts_with("https://"));
                rows.push(place_row(&label, "link", lead, link, cx));
            }
        }
    }
    Some(
        column()
            .gap(px(6.))
            .child(quiet(cx.text("copilot.source.cited"), cx))
            .children(rows)
            .into_any_element(),
    )
}
