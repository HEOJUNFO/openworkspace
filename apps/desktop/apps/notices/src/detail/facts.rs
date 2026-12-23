//! What is known of an attention item, part by part.

use super::{Closed, Detail, warning};
use crate::{
    notice,
    words::{attribution, comparison, facts_line, kind, safe, sentence, source, text, title},
};
use gpui::{AnyElement, Context, Div, FontWeight, IntoElement, SharedString, div, prelude::*, px};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_api::notifications::{attention_get::HistoryItem, attention_list::Item};
use ows_ui::{
    Named, Paints, When, Words, open_link,
    parts::{chip, column, quiet, row, symbol},
};

impl Detail {
    pub(super) fn summary(&self, item: &Item, cx: &mut Context<Self>) -> Div {
        let language = cx.language();
        let state = cx.text(&format!("notices.detail.state.{}", item.state));
        let mut from = format!("{} \u{b7} {state}", source(language, item));
        if let Some(via) = &item.decided_via {
            let via = cx.text(&format!("notices.detail.via.{via}"));
            from += &format!(" \u{b7} {via}");
        }
        let reason = item.level_reason.as_ref().map(|reason| {
            let reason = text(language, item, reason);
            let given = [("reason", reason.as_ref().into())];
            quiet(cx.text_with("notices.detail.levelReason", &given), cx)
        });
        column()
            .gap(px(6.))
            .child(
                row()
                    .gap(px(10.))
                    .items_start()
                    .child(notice::face(item, 36., cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(17.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(title(language, item)),
                    ),
            )
            .children(
                item.body
                    .as_ref()
                    .map(|body| div().child(text(language, item, body))),
            )
            .children(reason)
            .child(quiet(from, cx))
            .relative()
            .named(format!("notice-state {}", item.state))
    }

    pub(super) fn account(&self, item: &Item, cx: &mut Context<Self>) -> Option<Div> {
        let language = cx.language();
        let account = item
            .account
            .as_ref()
            .filter(|account| **account != item.title && Some(*account) != item.body.as_ref());
        if item.account.is_none() && item.facts.is_none() {
            return None;
        }
        let mut lines = vec![];
        if let Some(facts) = &item.facts {
            let mut line = |label: &str, value: SharedString| {
                lines.push(fact(cx.text(&format!("notices.detail.{label}")), value, cx));
            };
            let known = format!("notices.detail.factType.{}", facts.kind);
            let known = language.text_if(&known);
            line(
                "factKind",
                known.unwrap_or_else(|| facts.kind.clone().into()),
            );
            if !facts.summary_lines.is_empty() {
                line("factSummary", facts_line(language, facts));
            }
            for (label, count) in [
                ("factCellsDeleted", facts.cells_removed),
                ("factParagraphsDeleted", facts.paragraphs_removed),
            ] {
                if let Some(count) = count.filter(|count| *count > 0) {
                    line(label, count.to_string().into());
                }
            }
            if facts.reaches_external == Some(true) {
                line("factExternal", cx.text("notices.detail.yes"));
            }
            if let Some(outside) = facts
                .outside_recipients
                .as_ref()
                .filter(|to| !to.is_empty())
            {
                line("factOutsideRecipients", outside.join(", ").into());
            }
        }
        Some(
            section("sectionAccount", cx)
                .children(account.map(|account| div().child(text(language, item, account))))
                .children(lines),
        )
    }

    pub(super) fn evidence(&self, item: &Item, cx: &mut Context<Self>) -> Option<Div> {
        let paint = cx.paint();
        let lines: Vec<_> = item
            .evidence
            .iter()
            .enumerate()
            .map(|(at, one)| {
                let link = safe(one.link.as_deref()).map(str::to_owned);
                let label = match link {
                    Some(link) => Button::new(("evidence", at))
                        .link()
                        .label(one.label.clone())
                        .named(format!("evidence {at}"))
                        .on_click(move |_, window, cx| open_link(&link, window, cx))
                        .into_any_element(),
                    None => div().child(one.label.clone()).into_any_element(),
                };
                let result = one.check_result.clone();
                row()
                    .flex_wrap()
                    .gap(px(6.))
                    .child(label)
                    .children(one.status.clone().map(|status| notice::note(status, cx)))
                    .children(
                        result
                            .map(|result| div().text_color(paint.on_surface_variant).child(result)),
                    )
            })
            .collect();
        (!lines.is_empty()).then(|| section("sectionEvidence", cx).children(lines))
    }

    pub(super) fn effect(&self, item: &Item, cx: &mut Context<Self>) -> Option<Div> {
        let language = cx.language();
        let effect = item.effect.clone().unwrap_or_default();
        let counted = item.facts.as_ref().map(|facts| &facts.summary_lines);
        let summary = effect.summary.filter(|summary| {
            !counted.is_some_and(|lines| lines.contains(summary) || lines.join("; ") == *summary)
        });
        let mut lines: Vec<AnyElement> = vec![];
        if let Some(summary) = summary {
            lines.push(div().child(sentence(language, &summary)).into_any_element());
        }
        if let Some(affected) = effect.affected.filter(|affected| !affected.is_empty()) {
            let label = cx.text("notices.detail.effectAffected");
            lines.push(fact(label, affected.join(", "), cx).into_any_element());
        }
        if effect.outside_org == Some(true) {
            lines.push(warning(cx.text("notices.detail.effectOutsideOrg"), cx).into_any_element());
        }
        if let Some(conflicts) = effect.conflicts.filter(|conflicts| !conflicts.is_empty()) {
            let label = cx.text("notices.detail.effectConflicts");
            let said = format!("{label}: {}", conflicts.join(" \u{b7} "));
            lines.push(warning(said, cx).into_any_element());
        }
        if let Some(deadline) = item.deadline_at.or(effect.deadline_at) {
            let when = cx.long(deadline as i64);
            let given = [("when", when.as_ref().into())];
            lines.push(
                row()
                    .gap(px(6.))
                    .text_color(cx.paint().on_surface_variant)
                    .child(symbol("schedule").size(px(16.)))
                    .child(cx.text_with("notices.detail.deadline", &given))
                    .into_any_element(),
            );
        }
        let acts = !item.actions.is_empty();
        if let Some(note) = &effect.undo_note {
            lines.push(quiet(sentence(language, note), cx).into_any_element());
        } else if acts && item.can_undo {
            lines.push(quiet(cx.text("notices.detail.canUndoHint"), cx).into_any_element());
        } else if acts && item.decision {
            lines.push(warning(cx.text("notices.detail.cannotUndo"), cx).into_any_element());
        }
        (!lines.is_empty()).then(|| section("sectionEffect", cx).children(lines))
    }

    pub(super) fn origin(&self, item: &Item, cx: &mut Context<Self>) -> Option<Div> {
        let from = item.provenance.as_ref()?;
        let language = cx.language();
        let label = from.source_label.as_ref().or(from.source_kind.as_ref());
        let label = label.map(|label| {
            let document = item.facts.as_ref().is_some_and(|it| it.kind == "document");
            if document && from.source_label.is_some() && !from.outside_org {
                attribution(language, label)
            } else {
                kind(language, label, Some(label))
            }
        });
        let known = language.text_if(&format!("notices.detail.trigger.{}", from.trigger_kind));
        let known = known.unwrap_or_else(|| from.trigger_kind.clone().into());
        let given = [("initiation", known.as_ref().into())];
        let mut said = cx
            .text_with("notices.detail.provenanceInitiation", &given)
            .to_string();
        if let Some(label) = label {
            said += &format!(" \u{b7} {label}");
        }
        let paint = cx.paint();
        Some(
            section("sectionProvenance", cx)
                .when(from.trigger_kind == "content", |body| {
                    body.child(row().child(chip(
                        cx.text("notices.detail.contentTriggeredBadge"),
                        paint.warning_container,
                        paint.on_warning_container,
                    )))
                })
                .child(quiet(said, cx))
                .when(from.outside_org, |body| {
                    body.child(warning(cx.text("notices.detail.outsideOrgWarning"), cx))
                }),
        )
    }

    pub(super) fn links(&self, item: &Item, cx: &mut Context<Self>) -> Option<Div> {
        let language = cx.language();
        let document = item.facts.as_ref().is_some_and(|it| it.kind == "document");
        let buttons: Vec<_> = item
            .second_level_links
            .iter()
            .enumerate()
            .filter_map(|(at, link)| {
                let href = if link.kind == "diff" && document && item.decision {
                    comparison(item)
                } else {
                    safe(Some(&link.href)).map(str::to_owned)
                }?;
                Some(
                    Button::new(("link", at))
                        .outline()
                        .small()
                        .icon(symbol("open_in_new"))
                        .label(sentence(language, &link.label))
                        .on_click(cx.listener(move |_, _, window, cx| {
                            cx.emit(Closed);
                            open_link(&href, window, cx);
                        }))
                        .named(format!("link {}", link.kind)),
                )
            })
            .collect();
        (!buttons.is_empty()).then(|| {
            section("sectionLinks", cx).child(row().flex_wrap().gap(px(8.)).children(buttons))
        })
    }

    pub(super) fn history(&self, history: &[HistoryItem], cx: &mut Context<Self>) -> Div {
        let language = cx.language();
        let paint = cx.paint();
        let lines = history.iter().map(|one| {
            let event = language
                .text_if(&format!("notices.detail.historyEvent.{}", one.event))
                .unwrap_or_else(|| one.event.clone().into());
            let mut by = String::new();
            if let Some(name) = &one.actor_name {
                by += &format!(" \u{b7} {name}");
            }
            if let Some(via) = &one.via {
                by += &format!(" ({})", cx.text(&format!("notices.detail.via.{via}")));
            }
            row()
                .justify_between()
                .gap(px(12.))
                .text_size(px(13.))
                .child(
                    row()
                        .min_w_0()
                        .child(div().font_weight(FontWeight::MEDIUM).child(event))
                        .child(div().text_color(paint.on_surface_variant).child(by)),
                )
                .child(quiet(cx.long(one.at as i64), cx).flex_none())
        });
        section("sectionHistory", cx).children(lines)
    }
}

/// A part of the details, with its heading.
pub(super) fn section(label: &str, cx: &gpui::App) -> Div {
    column()
        .gap(px(6.))
        .pt(px(14.))
        .border_t_1()
        .border_color(cx.paint().outline_variant)
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(cx.paint().on_surface_variant)
                .child(cx.text(&format!("notices.detail.{label}"))),
        )
}
/// What something is, and what it holds, on one line.
fn fact(label: impl Into<SharedString>, value: impl Into<SharedString>, cx: &gpui::App) -> Div {
    row()
        .items_start()
        .gap(px(10.))
        .child(
            div()
                .flex_none()
                .w(px(130.))
                .text_color(cx.paint().on_surface_variant)
                .child(label.into()),
        )
        .child(div().flex_1().min_w_0().child(value.into()))
}
