//! The files the person opened last, how many they made in the period, and new ones.

use crate::{
    activity::Kind,
    data::Row,
    file::{File, look, recent},
    overview::Overview,
    report::counted,
    rows::{card, head, tone},
};
use gpui::{
    Context, Div, FontWeight, ObjectFit, Role, SharedString, Stateful, Window, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    menu::DropdownMenu,
    popover::Popover,
};
use ows_api::office::{DocumentCreate, DocumentCreateInput};
use ows_client::transfer::{self, Destination};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words, files, open, open_link,
    parts::{column, icon_button, menu_item, quiet, row, symbol, toast_problem, waiting_rows},
    picture::picture,
};
use std::collections::HashMap;

/// How many covers stand side by side.
const COVERS: usize = 3;

impl Overview {
    pub(crate) fn draw_files(&self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let all = self.data.files.ready().map_or(&[][..], |files| files);
        let opened = recent(all, COVERS);
        let covers: Vec<_> = opened
            .iter()
            .map(|file| self.draw_cover(file, window, cx))
            .collect();
        let none = covers.is_empty();
        card("files", cx)
            .child(
                head(cx.text("workbench.title.drive"), None, cx)
                    .child(self.draw_created(cx))
                    .children(self.draw_new_file(cx))
                    .children((!none).then(|| {
                        icon_button(
                            "to-recent",
                            "chevron_right",
                            cx.text("workbench.open.drive"),
                        )
                        .on_click(|_, window, cx| open_link("#/recent", window, cx))
                        .named("to-recent")
                    })),
            )
            .map(|card| match &self.data.files {
                Loaded::Waiting => card.child(waiting_rows(2)),
                Loaded::Failed(_) => {
                    card.child(crate::rows::note(cx.text("workbench.unavailable"), cx))
                }
                Loaded::Ready(_) if none => card.child(self.draw_way(
                    "to-drive",
                    "description",
                    tone(Kind::Drive, cx),
                    [
                        cx.text("workbench.openDrive"),
                        cx.text("workbench.empty.drive"),
                    ],
                    "#/files",
                    cx,
                )),
                Loaded::Ready(_) => card.child(row().w_full().gap(px(12.)).children(covers)),
            })
    }

    fn draw_cover(
        &self,
        file: &File,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let paint = cx.paint();
        let (icon, color) = look(file.sort());
        let cover = file.cover().and_then(|path| picture(&path, window, cx));
        let to = file.link();
        let opened = file.opened_at.map(|at| cx.short(at as i64));
        column()
            .id(SharedString::from(file.id.clone()))
            .role(Role::Link)
            .aria_label(file.name.clone())
            .relative()
            .tab_index(0)
            .flex_1()
            .min_w_0()
            .gap(px(8.))
            .p(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(paint.outline_variant)
            .cursor_pointer()
            .hover(|one| one.bg(paint.surface_container))
            .focus_visible(|one| one.border_color(paint.focus_ring))
            .on_click(move |_, window, cx| open_link(&to, window, cx))
            .child(
                row()
                    .gap(px(7.))
                    .child(symbol(icon).size(px(17.)).flex_none().text_color(color))
                    .child(div().min_w_0().truncate().child(file.name.clone())),
            )
            .child(
                row()
                    .h(px(104.))
                    .w_full()
                    .justify_center()
                    .rounded(px(6.))
                    .overflow_hidden()
                    .bg(paint.surface_container)
                    .map(|place| match cover {
                        Some(cover) => place.child(cover.size_full().object_fit(ObjectFit::Cover)),
                        None => place.child(symbol(icon).size(px(38.)).text_color(color)),
                    }),
            )
            .children(opened.map(|opened| quiet(opened, cx).text_size(px(12.))))
            .named(format!("recent {}", file.name))
    }

    /// The files the person made in the period and may still open, once each.
    fn draw_created(&self, cx: &mut Context<Self>) -> Div {
        let evidence = self.data.evidence.ready();
        let files = self.data.files.ready();
        let files: HashMap<&str, &File> = files
            .into_iter()
            .flatten()
            .map(|file| (file.id.as_str(), file))
            .collect();
        let mut made: HashMap<&str, Row> = HashMap::new();
        for fact in evidence.into_iter().flat_map(|evidence| &evidence.facts) {
            let ours = fact.source == "drive" && fact.action == "created";
            if let Some(file) = files.get(fact.id.as_str()).filter(|_| ours) {
                made.insert(
                    &file.id,
                    Row {
                        title: file.name.clone(),
                        link: file.link(),
                        at: Some(fact.at),
                        ..Default::default()
                    },
                );
            }
        }
        let mut made: Vec<_> = made.into_values().collect();
        made.sort_by_key(|row| std::cmp::Reverse(row.at));
        let partial = evidence
            .is_some_and(|evidence| evidence.partial.iter().any(|source| source == "drive"));
        let problem = match (&self.data.evidence, &self.data.files) {
            (Loaded::Failed(_), _) | (_, Loaded::Failed(_)) => Some("workbench.unavailable"),
            (Loaded::Waiting, _) | (_, Loaded::Waiting) => Some("workbench.loading"),
            _ => partial.then_some("workbench.incomplete"),
        };
        self.draw_counter(
            "created",
            ["workbench.createdFiles", "workbench.filesCreatedHint"],
            made,
            partial,
            problem,
            ("workbench.openDrive", "#/files"),
            cx,
        )
    }

    /// A number in the head of a card that opens what it counts.
    #[expect(
        clippy::too_many_arguments,
        reason = "each says one thing of the number"
    )]
    pub(crate) fn draw_counter(
        &self,
        name: &'static str,
        [label, hint]: [&str; 2],
        rows: Vec<Row>,
        partial: bool,
        problem: Option<&str>,
        (all, to): (&str, &'static str),
        cx: &mut Context<Self>,
    ) -> Div {
        let label = cx.text(label);
        let known = problem.is_none() || partial && !rows.is_empty();
        let count = if known {
            counted(rows.len(), partial)
        } else {
            "\u{2014}".to_owned()
        };
        let said = cx.text(problem.unwrap_or(hint));
        let range = &self.range;
        let dates = cx.clock().dates(range.first(), range.last());
        let all = cx.text(all);
        let rows: Vec<_> = rows
            .into_iter()
            .map(|row| {
                let at = row.at.map(|at| cx.short(at)).unwrap_or_default();
                (self.title_of(&row, cx), row.link, at)
            })
            .collect();
        div().relative().named(name).child(
            Popover::new(name)
                .anchor(gpui::Anchor::TopRight)
                .trigger(
                    Button::new(name)
                        .ghost()
                        .small()
                        .label(format!("{label} {count}")),
                )
                .content(move |_, _, cx| {
                    let paint = cx.paint();
                    let lines = rows.iter().enumerate().map(|(at, (title, to, when))| {
                        let name = format!("{name} {title}");
                        crate::rows::line(("made", at), to, cx)
                            .min_h(px(34.))
                            .child(div().flex_1().min_w_0().truncate().child(title.clone()))
                            .child(crate::rows::aside(when.clone(), false, cx))
                            .named(name)
                    });
                    column()
                        .w(px(340.))
                        .p(px(12.))
                        .gap(px(6.))
                        .text_color(paint.on_surface)
                        .child(div().font_weight(FontWeight::SEMIBOLD).child(label.clone()))
                        .child(quiet(said.clone(), cx))
                        .child(quiet(dates.clone(), cx).text_size(px(12.)))
                        .child(
                            column()
                                .id("made")
                                .max_h(px(280.))
                                .overflow_y_scroll()
                                .children(lines.collect::<Vec<_>>()),
                        )
                        .child(row().child(crate::rows::link("counter-all", all.clone(), to)))
                        .relative()
                        .named(format!("{name}-list"))
                }),
        )
    }

    fn draw_new_file(&self, cx: &mut Context<Self>) -> Option<Div> {
        let policy = self
            .policy
            .as_ref()
            .filter(|policy| policy.allow_file_creation)?;
        let may = |kind: &str| {
            policy.allowed_kinds.iter().any(|allowed| allowed == kind)
                && !policy.disabled_kinds.contains_key(kind)
        };
        let office = self.has("office", cx);
        let kinds: Vec<_> = [
            ("doc", "new-doc", "description", "workbench.newDoc", office),
            ("sheet", "new-sheet", "table", "workbench.newSheet", office),
            ("upload", "upload", "upload", "workbench.upload", true),
        ]
        .into_iter()
        .filter(|(kind, .., on)| *on && may(kind))
        .map(|(kind, name, icon, label, _)| (kind, name, icon, cx.text(label)))
        .collect();
        if kinds.is_empty() {
            return None;
        }
        let this = cx.entity();
        Some(
            div().relative().named("new-file").child(
                Button::new("new-file")
                    .ghost()
                    .small()
                    .icon(symbol("add"))
                    .loading(self.making)
                    .accessibility_label(cx.text("workbench.newFile"))
                    .tooltip(cx.text("workbench.newFile"))
                    .dropdown_menu(move |menu, _, _| {
                        kinds.iter().fold(menu, |menu, (kind, name, icon, label)| {
                            let (this, kind) = (this.clone(), *kind);
                            menu.item(menu_item(*name, *icon, label.clone()).on_click(
                                move |_, window, cx| {
                                    this.update(cx, |this, cx| this.make_file(kind, window, cx))
                                },
                            ))
                        })
                    }),
            ),
        )
    }

    fn make_file(&mut self, kind: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        if self.making {
            return;
        }
        if kind == "upload" {
            return files::choose(false, window, cx, |this, mut paths, window, cx| {
                let Some(path) = paths.pop() else {
                    return;
                };
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let to = Destination {
                    name: Some(name.into_owned()),
                    ..Default::default()
                };
                this.making = true;
                cx.notify();
                cx.work_in(
                    window,
                    move |api| transfer::upload(&api, &path, &to, |_, _| true),
                    |this, answer, window, cx| {
                        this.making = false;
                        match answer {
                            Ok(Some(id)) => open(Route::of(["file", &id]), window, cx),
                            Ok(None) => {}
                            Err(error) => toast_problem(&error, window, cx),
                        }
                    },
                );
            });
        }
        self.making = true;
        let input = DocumentCreateInput {
            kind: kind.into(),
            name: if kind == "doc" {
                cx.text("workbench.untitledDoc").to_string()
            } else {
                cx.text("workbench.untitledSheet").to_string()
            },
            ..Default::default()
        };
        cx.call_in::<DocumentCreate>(window, input, |this, answer, window, cx| {
            this.making = false;
            match answer {
                Ok(made) => open(Route::of(["file", &made.id]), window, cx),
                Err(error) => toast_problem(&error, window, cx),
            }
        });
        cx.notify();
    }
}
