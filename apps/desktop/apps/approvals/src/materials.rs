//! What a request rests on: files of the Drive and other requests. Each is looked up as this person, who may not see
//! all of them. While a request is written, materials are added and taken away here.

use crate::{
    linked,
    model::{Attachment, Request, RequestGet},
};
use gpui::{AnyElement, Context, EventEmitter, IntoElement, Render, Window, div, prelude::*, px};
use gpui_component::{Disableable, Sizable, button::Button};
use ows_api::approvals as api;
use ows_client::transfer;
use ows_ui::{
    Calls, Named, Paints, Route, When, Words,
    drive::{ask_files, kind_symbol},
    files,
    money::money,
    open,
    parts::{Pressed, column, icon_button, quiet, row, symbol, toast, toast_problem},
    when::size,
};
use serde::Deserialize;
use std::collections::BTreeMap;

/// A file as this person sees it.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Seen {
    name: String,
    kind: String,
    size: Option<i64>,
    capabilities: May,
}
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct May {
    can_download: bool,
}

/// Said when materials were added or taken away.
pub struct Changed;

pub struct Materials {
    pub files: Vec<Attachment>,
    pub requests: Vec<String>,
    /// Whether materials are chosen here. Otherwise they are read.
    choosing: bool,
    pub disabled: bool,
    /// The request these belong to, which is no material of its own.
    of: Option<String>,
    /// What was looked up: nothing where this person may not see it.
    seen: BTreeMap<String, Option<Seen>>,
    linked: BTreeMap<String, Option<Request>>,
    saving: bool,
}
impl EventEmitter<Changed> for Materials {}

impl Materials {
    pub fn new(
        files: Vec<Attachment>,
        requests: Vec<String>,
        choosing: bool,
        of: Option<String>,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut this = Self {
            files,
            requests,
            choosing,
            disabled: false,
            of,
            seen: BTreeMap::new(),
            linked: BTreeMap::new(),
            saving: false,
        };
        this.look(cx);
        this
    }
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.requests.is_empty()
    }

    fn look(&mut self, cx: &mut Context<Self>) {
        for file in &self.files {
            let id = file.file_id.clone();
            if self.seen.contains_key(&id) {
                continue;
            }
            let path = format!("/workspace-api/files/{}", ows_ui::route::encode(&id));
            cx.work(
                move |api| api.get::<Seen>(&path),
                move |this, answer, cx| {
                    this.seen.insert(id, answer.ok());
                    cx.notify();
                },
            );
        }
        for id in self.requests.clone() {
            if self.linked.contains_key(&id) {
                continue;
            }
            let input = api::RequestGetInput { id: id.clone() };
            cx.call::<RequestGet>(input, move |this, answer, cx| {
                this.linked.insert(id, answer.ok());
                cx.notify();
            });
        }
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        self.look(cx);
        cx.emit(Changed);
        cx.notify();
    }
    fn attach(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let there = self.files.iter().map(|file| file.file_id.clone()).collect();
        let title = cx.text("approvals.materials.attach");
        ask_files(
            title,
            true,
            &[],
            there,
            window,
            cx,
            |this, chosen, _, cx| {
                this.files.extend(chosen.into_iter().map(|file| Attachment {
                    file_id: file.id,
                    name: Some(file.name),
                    version_number: None,
                }));
                this.changed(cx);
            },
        );
    }
    fn link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let there = self
            .requests
            .iter()
            .cloned()
            .chain(self.of.clone())
            .collect();
        linked::ask(there, window, cx, |this: &mut Self, chosen, cx| {
            this.requests.extend(chosen);
            this.changed(cx);
        });
    }

    /// The files this person may take along, by their ids and names.
    fn loads(&self) -> Vec<(String, String)> {
        let may = |file: &Attachment| {
            let seen = self.seen.get(&file.file_id)?.as_ref()?;
            let stored = !matches!(
                seen.kind.as_str(),
                "sheet" | "doc" | "slide" | "base" | "board" | "form"
            );
            // A version that was submitted opens beside the file: its bytes today may be other ones.
            (seen.capabilities.can_download && stored && file.version_number.is_none())
                .then(|| (file.file_id.clone(), seen.name.clone()))
        };
        self.files.iter().filter_map(may).collect()
    }
    fn save_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let loads = self.loads();
        files::folder(window, cx, move |this, folder, window, cx| {
            this.saving = true;
            cx.notify();
            let work = move |api: ows_client::Api| {
                loads.iter().try_for_each(|(id, name)| {
                    let to = files::free(&folder, name);
                    transfer::download(&api, &transfer::content_of(id), &to, |_, _| true)
                        .map(|_| ())
                })
            };
            cx.work_in(window, work, |this, answer, window, cx| {
                this.saving = false;
                match answer {
                    Ok(()) => toast(cx.text("approvals.materials.saved"), window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                }
                cx.notify();
            });
        });
    }

    fn draw_file(&self, at: usize, file: &Attachment, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let seen = self.seen.get(&file.file_id);
        let shown = seen.and_then(Option::as_ref);
        // While a request is written, a file just chosen has a name before it was looked up.
        let name = shown
            .map(|seen| seen.name.clone())
            .or_else(|| file.name.clone().filter(|_| self.choosing));
        let Some(name) = name else {
            let word = if seen.is_some() {
                "approvals.materials.hiddenFile"
            } else {
                "approvals.loading"
            };
            return self.draw_hidden(cx.text(word), at, true, cx);
        };
        let label = match file.version_number {
            Some(version) => {
                let badge = cx.text_with("approvals.versionBadge", &[("version", version.into())]);
                format!("{name} \u{b7} {badge}")
            }
            None => name.clone(),
        };
        let mut route = Route::of(["file", &file.file_id]);
        if let Some(version) = file.version_number {
            route = route
                .with("viewSnapshot", "1")
                .with("docVersion", version.to_string());
        }
        let icon = shown.map_or("draft", |seen| kind_symbol(&seen.kind));
        let bytes = shown
            .and_then(|seen| seen.size)
            .map(|bytes| quiet(size(bytes), cx));
        row()
            .id(("file", at))
            .relative()
            .gap(px(8.))
            .h(px(36.))
            .px(px(10.))
            .rounded(px(6.))
            .bg(paint.surface_container)
            .pressed(paint.focus_ring)
            .hover(|line| line.bg(paint.surface_container_high))
            .child(symbol(icon).size(px(18.)))
            .child(div().flex_1().min_w_0().truncate().child(label))
            .children(bytes)
            .children(self.draw_remove(&name, at, true, cx))
            .on_click(move |_, window, cx| open(route.clone(), window, cx))
            .named(format!("material {name}"))
            .into_any_element()
    }
    fn draw_request(&self, at: usize, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let known = self.linked.get(id);
        let Some(request) = known.and_then(Option::as_ref) else {
            let word = if known.is_some() {
                "approvals.materials.hiddenRequest"
            } else {
                "approvals.loading"
            };
            return self.draw_hidden(cx.text(word), at, false, cx);
        };
        let sum = request
            .form_schema
            .as_ref()
            .and_then(|schema| schema.amount(&request.form_values));
        let mut words = vec![
            cx.text(&format!("approvals.status.{}", request.status))
                .to_string(),
            request.requester_name.clone(),
            cx.clock().date(request.created_at),
        ];
        words.extend(sum.map(|(sum, currency)| money(sum, currency.as_deref(), cx).to_string()));
        let shown = request.clone();
        row()
            .id(("request", at))
            .relative()
            .gap(px(8.))
            .px(px(10.))
            .py(px(6.))
            .rounded(px(6.))
            .bg(paint.surface_container)
            .pressed(paint.focus_ring)
            .hover(|line| line.bg(paint.surface_container_high))
            .child(symbol("approval").size(px(18.)))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .child(div().truncate().child(request.title.clone()))
                    .child(quiet(words.join(" \u{b7} "), cx)),
            )
            .children(self.draw_remove(&request.title, at, false, cx))
            .on_click(move |_, window, cx| linked::show(shown.clone(), window, cx))
            .named(format!("linked {}", request.title))
            .into_any_element()
    }
    fn draw_hidden(
        &self,
        words: gpui::SharedString,
        at: usize,
        file: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        row()
            .gap(px(8.))
            .h(px(36.))
            .px(px(10.))
            .rounded(px(6.))
            .bg(cx.paint().surface_container)
            .child(symbol("lock").size(px(16.)))
            .child(div().flex_1().child(quiet(words.clone(), cx)))
            .children(self.draw_remove(&words, at, file, cx))
            .into_any_element()
    }
    fn draw_remove(
        &self,
        name: &str,
        at: usize,
        file: bool,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        self.choosing.then(|| {
            let label = cx.text_with("approvals.materials.remove", &[("name", name.into())]);
            icon_button("take-away", "close", label)
                .xsmall()
                .disabled(self.disabled)
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    if file {
                        this.files.remove(at);
                    } else {
                        this.requests.remove(at);
                    }
                    this.changed(cx);
                }))
                .named(format!("take-away {name}"))
        })
    }
}

impl Render for Materials {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let group = |label: &str, count: usize, lines: Vec<AnyElement>, cx: &Context<Self>| {
            (count > 0).then(|| {
                let title = cx.text_with(label, &[("count", count.into())]);
                column().gap(px(6.)).child(quiet(title, cx)).children(lines)
            })
        };
        let files: Vec<_> = self
            .files
            .iter()
            .enumerate()
            .map(|(at, file)| self.draw_file(at, file, cx))
            .collect();
        let requests: Vec<_> = self
            .requests
            .iter()
            .enumerate()
            .map(|(at, id)| self.draw_request(at, id, cx))
            .collect();
        let loads = self.loads().len();
        let save = (!self.choosing && loads > 1).then(|| {
            let label = cx.text_with("approvals.materials.saveAll", &[("count", loads.into())]);
            row().gap(px(8.)).child(
                Button::new("save-all")
                    .outline()
                    .small()
                    .icon(symbol("download"))
                    .label(label)
                    .loading(self.saving)
                    .on_click(cx.listener(|this, _, window, cx| this.save_all(window, cx)))
                    .named("save-all"),
            )
        });
        let adding = self.choosing.then(|| {
            row()
                .gap(px(8.))
                .child(
                    Button::new("attach-files")
                        .outline()
                        .small()
                        .icon(symbol("attach_file"))
                        .label(cx.text("approvals.materials.attach"))
                        .disabled(self.disabled)
                        .on_click(cx.listener(|this, _, window, cx| this.attach(window, cx)))
                        .named("attach-files"),
                )
                .child(
                    Button::new("link-requests")
                        .outline()
                        .small()
                        .icon(symbol("approval"))
                        .label(cx.text("approvals.materials.link"))
                        .disabled(self.disabled)
                        .on_click(cx.listener(|this, _, window, cx| this.link(window, cx)))
                        .named("link-requests"),
                )
        });
        let access = (self.choosing && !self.is_empty())
            .then(|| quiet(cx.text("approvals.materials.access"), cx));
        column()
            .gap(px(10.))
            .children(group(
                "approvals.materials.files",
                self.files.len(),
                files,
                cx,
            ))
            .children(group(
                "approvals.materials.requests",
                self.requests.len(),
                requests,
                cx,
            ))
            .children(save)
            .children(adding)
            .children(access)
    }
}
