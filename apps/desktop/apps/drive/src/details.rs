//! What a file is, beside the list: its facts, where it was sent, its labels, the space it takes, and its approvals
//! and versions. The page shows the same in a dialog, `platform/client-core/src/FileDetails.tsx`; here it stays open and
//! follows the file that is chosen.

use crate::{Drive, bar::SOURCES, file::File, labels::Labels, review::Review};
use gpui::{
    App, AppContext, Context, Div, Entity, IntoElement, Render, Role, SharedString, Subscription,
    WeakEntity, Window, div, prelude::*, px,
};
use gpui_component::{Disableable, Sizable, button::Button};
use ows_api::drive::{
    FileSentList, FileSentListInput, FileSpaceFree, FileSpaceFreeInput, FileSpaceGet,
    FileSpaceGetInput, file_sent_list::Sent, file_space_get::Space,
};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words, Workspace,
    fields::problem,
    parts::{column, confirm, field, icon_button, quiet, row, symbol},
    when,
};

/// How wide it stands beside the list.
pub const WIDTH: f32 = 340.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Facts,
    Review,
}

/// What the list knows about a file, in words.
#[derive(Clone, Default, PartialEq)]
pub struct Told {
    pub location: SharedString,
    pub owner: SharedString,
}

pub struct Details {
    pub file: File,
    told: Told,
    pub part: Part,
    drive: WeakEntity<Drive>,
    sent: Vec<Sent>,
    labels: Entity<Labels>,
    review: Option<Entity<Review>>,
    space: Loaded<Space>,
    freeing: bool,
    /// What came of freeing its space.
    freed: Option<Result<SharedString, SharedString>>,
    _follow: Subscription,
}

impl Details {
    pub fn new(
        file: File,
        told: Told,
        part: Part,
        drive: WeakEntity<Drive>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let labels = {
            let file = file.clone();
            cx.new(|cx| Labels::new(file, window, cx))
        };
        let review = (!file.is_folder()).then(|| {
            let (file, drive) = (file.clone(), drive.clone());
            cx.new(|cx| Review::new(file, drive, window, cx))
        });
        let mut this = Self {
            part: if review.is_some() { part } else { Part::Facts },
            file,
            told,
            drive,
            sent: vec![],
            labels,
            review,
            space: Loaded::Waiting,
            freeing: false,
            freed: None,
            _follow: cx.follow(&["drive.", "files.", "authorization."], Self::read),
        };
        this.read(cx);
        this
    }

    /// The file as the list has it now.
    pub fn tell(&mut self, file: File, told: Told, cx: &mut Context<Self>) {
        if self.file == file && self.told == told {
            return;
        }
        self.labels
            .update(cx, |labels, cx| labels.tell(file.clone(), cx));
        if let Some(review) = &self.review {
            review.update(cx, |review, cx| review.tell(file.clone(), cx));
        }
        (self.file, self.told) = (file, told);
        cx.notify();
    }
    pub fn turn_to(&mut self, part: Part, cx: &mut Context<Self>) {
        if part == Part::Facts || self.review.is_some() {
            self.part = part;
            cx.notify();
        }
    }

    /// Whether what the file takes can be asked for, and freed: as the page offers it.
    fn has_space(&self) -> bool {
        !self.file.is_folder()
            && self.file.source.is_none()
            && self.file.trashed_at.is_none()
            && self.file.capabilities.can_delete
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        let id = self.file.id.clone();
        if !self.file.is_folder() {
            let input = FileSentListInput { id: id.clone() };
            // Where it was sent is told where it can be, and is no reason to say that something went wrong.
            cx.read::<FileSentList>(&id, input, |this, answer, _| {
                if let Ok(sent) = answer {
                    this.sent = sent;
                }
            });
        }
        if self.has_space() {
            let input = FileSpaceGetInput { id: id.clone() };
            cx.read::<FileSpaceGet>(&id, input, |this, answer, _| this.space.take(answer));
        }
    }

    fn ask_to_free(&mut self, unused: i64, window: &mut Window, cx: &mut Context<Self>) {
        let words = [
            cx.text("drive.space.confirmCurrent"),
            cx.text("drive.space.confirmVersions"),
            cx.text("drive.space.confirmForGood"),
        ]
        .join("\n\n");
        let view = cx.entity();
        confirm(
            cx.text_with(
                "drive.space.confirmTitle",
                &[("size", when::size(unused).into())],
            ),
            words,
            cx.text("drive.space.free"),
            true,
            move |_, cx| view.update(cx, Self::free),
            window,
            cx,
        );
    }
    fn free(&mut self, cx: &mut Context<Self>) {
        (self.freeing, self.freed) = (true, None);
        let id = self.file.id.clone();
        cx.call::<FileSpaceFree>(FileSpaceFreeInput { id }, |this, answer, cx| {
            this.freeing = false;
            this.freed = Some(match answer {
                Ok(space) if space.bytes > 0 => Ok(cx.text_with(
                    "drive.space.freed",
                    &[("size", when::size(space.bytes).into())],
                )),
                Ok(_) => Ok(cx.text("drive.space.nothing")),
                Err(error) => Err(cx.problem(&error)),
            });
            this.read(cx);
        });
    }

    fn draw_facts(&self, cx: &mut Context<Self>) -> Div {
        let file = &self.file;
        let at = |time: Option<i64>, cx: &App| -> SharedString {
            time.map_or_else(|| "\u{2014}".into(), |time| cx.long(time))
        };
        let kind = if file.is_drive() {
            cx.text("drive.kind.project")
        } else {
            kind_of(file, cx)
        };
        let mut facts: Vec<(&str, SharedString)> = vec![("drive.details.type", kind)];
        if file.kind == "upload" {
            facts.push(("drive.details.size", when::size(file.bytes()).into()));
        }
        facts.extend([
            ("drive.details.location", self.told.location.clone()),
            ("drive.details.owner", self.told.owner.clone()),
            ("drive.details.modified", at(Some(file.modified()), cx)),
            ("drive.details.opened", at(file.opened(), cx)),
            (
                "drive.details.created",
                at(Some(file.created_at as i64), cx),
            ),
        ]);
        column()
            .gap(px(12.))
            .children(
                facts
                    .into_iter()
                    .map(|(label, value)| field(cx.text(label), div().child(value), cx)),
            )
            .children(notes(file, cx).into_iter().map(|(icon, text)| {
                row()
                    .items_start()
                    .gap(px(8.))
                    .child(symbol(icon).size(px(16.)).mt(px(2.)))
                    .child(div().flex_1().min_w_0().child(text))
            }))
    }

    fn draw_sent(&self, cx: &App) -> Option<Div> {
        if self.sent.is_empty() {
            return None;
        }
        let places = self.sent.iter().map(|sent| {
            let app = if SOURCES.contains(&sent.app.as_str()) {
                cx.text(&format!("drive.source.{}", sent.app))
            } else {
                sent.app.clone().into()
            };
            let place = sent.name.clone().unwrap_or_else(|| sent.place.clone());
            row()
                .gap(px(6.))
                .child(quiet(app, cx).flex_none())
                .child(div().min_w_0().truncate().child(place))
        });
        Some(section(cx.text("drive.sentIn"), cx).children(places))
    }

    fn draw_space(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !self.has_space() {
            return None;
        }
        let part = section(cx.text("drive.space.title"), cx);
        let space = match &self.space {
            Loaded::Waiting => return Some(part.child(quiet(cx.text("drive.space.loading"), cx))),
            Loaded::Failed(error) => return Some(part.child(problem(cx.problem(error), cx))),
            Loaded::Ready(space) => space,
        };
        let (bytes, unused) = (when::size(space.bytes), space.unused.bytes);
        let used = if unused > 0 {
            cx.text_with(
                "drive.space.usedWithUnused",
                &[
                    ("size", bytes.into()),
                    ("unused", when::size(unused).into()),
                ],
            )
        } else {
            cx.text_with("drive.space.used", &[("size", bytes.into())])
        };
        let waiting = space.waiting.bytes;
        Some(
            part.child(div().child(used))
                .when(!space.judged, |part| {
                    part.child(quiet(cx.text("drive.space.notJudged"), cx))
                })
                .when(waiting > 0, |part| {
                    let size = when::size(waiting);
                    part.child(quiet(
                        cx.text_with("drive.space.waiting", &[("size", size.into())]),
                        cx,
                    ))
                })
                .children(self.freed.as_ref().map(|freed| match freed {
                    Ok(text) => div().child(text.clone()).into_any_element(),
                    Err(text) => problem(text.clone(), cx).into_any_element(),
                }))
                .when(unused > 0, |part| {
                    let text = cx.text(if self.freeing {
                        "drive.space.freeing"
                    } else {
                        "drive.space.free"
                    });
                    let button = Button::new("free")
                        .outline()
                        .small()
                        .label(text)
                        .disabled(self.freeing)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.ask_to_free(unused, window, cx);
                        }))
                        .named("free");
                    part.child(row().child(button))
                }),
        )
    }

    fn draw_tab(&self, part: Part, text: &str, cx: &mut Context<Self>) -> impl IntoElement {
        let name = if part == Part::Facts {
            "tab-facts"
        } else {
            "tab-review"
        };
        let (paint, open) = (cx.paint(), self.part == part);
        div()
            .id(name)
            .role(Role::Tab)
            .aria_selected(open)
            .relative()
            .flex_none()
            .px(px(8.))
            .py(px(3.))
            .rounded(px(6.))
            .cursor_pointer()
            .text_size(px(13.))
            .map(|tab| {
                if open {
                    tab.bg(paint.primary_container)
                        .text_color(paint.on_primary_container)
                } else {
                    tab.hover(|tab| tab.bg(paint.surface_container))
                }
            })
            .child(cx.text(text))
            .on_click(cx.listener(move |this, _, _, cx| this.turn_to(part, cx)))
            .named(name)
    }
}

/// The name of what a file is: `typeLabel` of the page.
pub fn kind_of(file: &File, cx: &App) -> SharedString {
    if file.kind == "folder" {
        return cx.text("drive.details.folder");
    }
    if file.kind != "upload" {
        return cx.text(&format!("drive.kind.{}", file.kind));
    }
    let extension = file.extension().to_uppercase();
    if extension.is_empty() {
        return cx.text("drive.file");
    }
    let id = match file.type_of() {
        "image" => "drive.upload.image",
        "video" => "drive.upload.video",
        "audio" => "drive.upload.audio",
        _ => "drive.upload.file",
    };
    cx.text_with(id, &[("type", extension.into())])
}

/// What else there is to say about a file: that it is locked, protected, a sample, or made with the help of AI.
fn notes(file: &File, cx: &App) -> Vec<(&'static str, SharedString)> {
    let mut out = vec![];
    if file.is_locked() {
        out.push(("lock", cx.text("drive.approvals.lockedBadge")));
    }
    if file.is_protected() {
        out.push(("lock", cx.text("drive.protected")));
    }
    if file.first_day_sample == Some(true) {
        out.push(("info", cx.text("drive.firstDaySample")));
    }
    if file
        .ai_disclosure
        .as_ref()
        .is_some_and(|made| made.contains_ai_generated)
    {
        out.push(("smart_toy", cx.text("drive.aiMade")));
    }
    out
}

/// A part of the details, under its name.
pub fn section(title: SharedString, cx: &App) -> Div {
    column()
        .gap(px(8.))
        .pt(px(16.))
        .border_t_1()
        .border_color(cx.paint().outline_variant)
        .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(title))
}

impl Render for Details {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (icon, color) = self.file.icon();
        let paint = cx.paint();
        let has_labels = Workspace::of(cx).me.workspace.is_some();
        let head = row()
            .flex_none()
            .gap(px(8.))
            .p(px(12.))
            .child(symbol(icon).size(px(20.)).text_color(color))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(self.file.name.clone()),
            )
            .child(
                icon_button("close-details", "close", cx.text("drive.close"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        let _ = this.drive.update(cx, |drive, cx| {
                            drive.details = None;
                            cx.notify();
                        });
                    }))
                    .named("close-details"),
            );
        let tabs = self.review.is_some().then(|| {
            row()
                .flex_none()
                .gap(px(4.))
                .px(px(12.))
                .pb(px(8.))
                .child(self.draw_tab(Part::Facts, "drive.fileInformation", cx))
                .child(self.draw_tab(Part::Review, "drive.approvals.heading", cx))
        });
        let body = match (&self.review, self.part) {
            (Some(review), Part::Review) => column().child(review.clone()),
            _ => column()
                .gap(px(16.))
                .child(self.draw_facts(cx))
                .children(self.draw_sent(cx))
                .when(has_labels, |body| body.child(self.labels.clone()))
                .children(self.draw_space(cx)),
        };
        column()
            .relative()
            .flex_none()
            .h_full()
            .w(px(WIDTH))
            .border_l_1()
            .border_color(paint.outline_variant)
            .bg(paint.surface)
            .child(head)
            .children(tabs)
            .child(
                div()
                    .id("details")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px(px(16.))
                    .pb(px(16.))
                    .child(body),
            )
            .named("details")
    }
}
