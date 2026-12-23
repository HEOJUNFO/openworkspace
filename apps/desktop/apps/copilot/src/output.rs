//! A file the assistant made or changed, as it is now: its name, its cover, whether the work is a draft still, and the
//! ways to take it along. What the person may no longer read is not shown.

use crate::attach::icon_of;
use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ParentElement, Render, Styled, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
};
use ows_client::transfer;
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Route, Words, files, open,
    parts::{card, column, quiet, row, symbol, toast, toast_problem},
    picture::picture,
};
use serde::Deserialize;
use serde_json::json;

#[derive(Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct File {
    name: String,
    kind: String,
    trashed_at: Option<f64>,
    protected: bool,
    capabilities: May,
}
#[derive(Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct May {
    can_download: bool,
}
/// A draft beside the file: the file itself is unchanged until it is taken over.
#[derive(Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Draft {
    id: String,
    state: String,
    can_read: bool,
    sibling_conflict: serde_json::Value,
}

pub struct Output {
    id: String,
    worktree: Option<String>,
    read: Loaded<Option<(File, Option<Draft>)>>,
    _changed: Subscription,
}

impl Output {
    pub fn new(id: String, worktree: Option<String>, cx: &mut Context<Self>) -> Self {
        let kinds = &["files.file.", "authorization.", "office.worktree."];
        let mut this = Self {
            id,
            worktree,
            read: Loaded::Waiting,
            _changed: cx.follow(kinds, Self::read),
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let (id, worktree) = (self.id.clone(), self.worktree.clone());
        cx.work(
            move |api| -> Answer<_> {
                let file: File = api.get(&format!("/workspace-api/files/{id}"))?;
                let draft = match worktree {
                    Some(worktree) => {
                        let input = json!({ "id": id, "worktree": worktree });
                        let draft = api.call_value("office.worktree.get", &input)?;
                        Some(serde_json::from_value::<Draft>(draft).unwrap_or_default())
                    }
                    None => None,
                };
                let readable = draft.as_ref().is_none_or(|draft| draft.can_read);
                Ok((file.trashed_at.is_none() && readable).then_some((file, draft)))
            },
            // A file that is gone, or no longer the person's to read, is said to be unavailable either way.
            |this, answer, _| this.read = Loaded::Ready(answer.unwrap_or(None)),
        );
    }

    fn save(&mut self, name: String, window: &mut Window, cx: &mut Context<Self>) {
        files::place(&name, window, cx, |this, path, window, cx| {
            let route = format!("/workspace-api/files/{}/bytes", this.id);
            cx.work_in(
                window,
                move |api| transfer::download(&api, &route, &path, |_, _| true),
                |_, answer, window, cx| match answer {
                    Ok(_) => toast(cx.text("copilot.downloaded"), window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                },
            );
        });
    }
}

impl Render for Output {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let word = |id: &str, cx: &mut Context<Self>| quiet(cx.text(id), cx).into_any_element();
        let (file, draft) = match &self.read {
            Loaded::Ready(Some((file, draft))) => (file.clone(), draft.clone()),
            Loaded::Ready(None) => return word("copilot.output.unavailable", cx),
            _ => return word("copilot.loading", cx),
        };
        let draft = draft.filter(|draft| draft.state != "merged");
        if draft
            .as_ref()
            .is_some_and(|draft| draft.state == "discarded")
        {
            return word("copilot.output.discarded", cx);
        }
        let submitted = draft
            .as_ref()
            .is_some_and(|draft| draft.state == "submitted");
        let lead = match &draft {
            Some(draft) if !draft.sibling_conflict.is_null() && draft.sibling_conflict != false => {
                "copilot.output.conflict"
            }
            Some(_) if submitted => "copilot.output.submitted",
            Some(_) => "copilot.output.draft",
            None => "copilot.output.saved",
        };
        let route = match &draft {
            Some(_) if submitted => Route::of(["copilot", "approvals"]),
            Some(draft) => Route::of(["file", &self.id, "worktree", &draft.id]),
            None => Route::of(["file", &self.id]),
        };
        let shown = (!file.protected && file.capabilities.can_download).then(|| {
            let branch = draft
                .as_ref()
                .map(|draft| format!("?worktree={}", draft.id));
            let path = format!(
                "/workspace-api/files/{}/cover{}",
                self.id,
                branch.unwrap_or_default()
            );
            picture(&path, window, cx)
        });
        let paint = cx.paint();
        let name = file.name.clone();
        let actions: Vec<AnyElement> = [(draft.is_none()
            && file.kind == "upload"
            && file.capabilities.can_download)
            .then(|| {
                let name = file.name.clone();
                Button::new("save")
                    .ghost()
                    .small()
                    .icon(symbol("download"))
                    .label(cx.text("copilot.output.download"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.save(name.clone(), window, cx);
                    }))
                    .named("save-output")
                    .into_any_element()
            })]
        .into_iter()
        .flatten()
        .collect();
        card(cx)
            .max_w(px(420.))
            .overflow_hidden()
            .child(
                row()
                    .id("open")
                    .relative()
                    .gap(px(10.))
                    .p(px(12.))
                    .cursor_pointer()
                    .hover(|head| head.bg(paint.surface_hover))
                    .child(symbol(icon_of(&file.name, &file.kind)).size(px(24.)))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(file.name.clone()),
                            )
                            .child(quiet(cx.text(lead), cx)),
                    )
                    .child(symbol("open_in_new").size(px(16.)))
                    .on_click(move |_, window, cx| open(route.clone(), window, cx))
                    .named(format!("output {name}")),
            )
            .children(shown.flatten().map(|shown| {
                div()
                    .border_t_1()
                    .border_color(paint.outline_variant)
                    .child(shown.w_full().max_h(px(200.)))
            }))
            .when(!actions.is_empty(), |card| {
                card.child(row().px(px(8.)).pb(px(8.)).children(actions))
            })
            .into_any_element()
    }
}
