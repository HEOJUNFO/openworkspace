//! The files of the project as cards: what was linked, at which version, and what became of it.

use std::sync::Arc;

use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, FontWeight, Image, ImageFormat, IntoElement,
    Render, SharedString, Subscription, Window, div, img, prelude::*, px,
};
use gpui_component::{
    Sizable, WindowExt,
    button::{Button, ButtonVariants},
};
use ows_api::{Value, projects::project_get::Binding};
use ows_ui::{
    Calls, Loaded, Named, Paints, Route, When, Words,
    drive::{ask_files, kind_symbol},
    open,
    parts::{Ask, card, column, confirm, empty, field, quiet, row, symbol, waiting},
    pick::choice_button,
    workspace::open_in_browser,
};

use crate::{
    bits::{head, small},
    files::{self, Source, Standing, pin, pinned, standing},
    goal::{Bind, Goal, Record, bound},
    sources::{FILE, ms},
};

pub struct Materials {
    goal: Entity<Goal>,
    _heard: Subscription,
}

impl Materials {
    pub fn new(goal: Entity<Goal>, cx: &mut Context<Self>) -> Self {
        let heard = cx.observe(&goal, |_, _, cx| cx.notify());
        Self {
            goal,
            _heard: heard,
        }
    }
    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = cx.text("projects.choose");
        ask_files(
            title,
            false,
            &[],
            vec![],
            window,
            cx,
            |this, files, window, cx| {
                let Some(file) = files.into_iter().next() else {
                    return;
                };
                // The first dialog closes once this has returned, and would take the second with it.
                let goal = this.goal.clone();
                window.defer(cx, move |window, cx| {
                    version(&goal, file.id, file.name, window, cx);
                });
            },
        );
    }
    fn unlink(
        &mut self,
        binding: Binding,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let goal = self.goal.clone();
        confirm(
            cx.text("projects.unlink"),
            name,
            cx.text("projects.unlink"),
            true,
            move |window, cx| goal.update(cx, |goal, cx| goal.unlink(&binding, window, cx)),
            window,
            cx,
        );
    }

    fn draw_card(&self, binding: &Binding, held: bool, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let goal = self.goal.read(cx);
        let id = binding.resource.id.clone();
        let source = goal.files.ready().and_then(|files| files.get(&id)).cloned();
        let reading = goal.files.ready().is_none();
        let editable = goal.ready().is_some_and(|goal| goal.editable());
        let name = source
            .as_ref()
            .map(|source| source.name.clone())
            .or(binding.title.clone())
            .unwrap_or_else(|| cx.text("projects.file").to_string());
        let kind = source.as_ref().map(|source| source.kind.clone());
        let date = ms(&binding.added_at).map(|at| cx.clock().date(at));
        let date: SharedString = date.unwrap_or_default().into();
        let detail = match pin(binding) {
            Some(number) => cx.text_with(
                "projects.linked",
                &[("revision", number.into()), ("date", date.into())],
            ),
            None => cx.text_with("projects.added", &[("date", date.into())]),
        };
        let how = source.as_ref().map(|source| standing(binding, source));
        let now = Route::of(["file", id.as_str()]);
        let act = |label: &str, what: String, cx: &App| {
            Button::new(SharedString::from(format!("{what} {}", binding.id)))
                .ghost()
                .xsmall()
                .label(cx.text(label))
        };
        let mut acts: Vec<AnyElement> = vec![];
        let to_now = |label: &str, cx: &App| {
            let to = now.clone();
            act(label, "open".into(), cx)
                .on_click(move |_, window, cx| open(to.clone(), window, cx))
                .named(format!("open {name}"))
                .into_any_element()
        };
        match how {
            Some(Standing::Same) => acts.push(to_now("projects.view", cx)),
            Some(how) => {
                acts.push(self.draw_linked(binding, &name, how, cx));
                acts.push(to_now("projects.latest", cx));
                let project = binding.project_id.clone();
                let at = Route::of(["projects", "p", &project]).with("material", &binding.id);
                acts.push(
                    act("projects.compare", "compare".into(), cx)
                        .icon(symbol("open_in_new").size(px(12.)))
                        .on_click(move |_, _, cx| open_in_browser(&at, cx))
                        .named(format!("compare {name}"))
                        .into_any_element(),
                );
            }
            None if reading => {}
            None if binding.retained.unwrap_or(false) => {
                acts.push(self.draw_linked(binding, &name, Standing::Kept, cx));
            }
            None => acts.push(small(cx.text("projects.unavailable"), false, cx).into_any_element()),
        }
        if editable && !(held && binding.retained.unwrap_or(false)) {
            let (binding, called) = (binding.clone(), name.clone());
            acts.push(
                act("projects.unlink", "unlink".into(), cx)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.unlink(binding.clone(), called.clone(), window, cx);
                    }))
                    .named(format!("unlink {name}"))
                    .into_any_element(),
            );
        }
        card(cx)
            .relative()
            .w(px(250.))
            .p(px(12.))
            .gap(px(8.))
            .child(
                row()
                    .gap(px(10.))
                    .child(
                        row()
                            .flex_none()
                            .size(px(36.))
                            .justify_center()
                            .rounded(px(8.))
                            .bg(paint.primary_container)
                            .text_color(paint.on_primary_container)
                            .child(
                                symbol(kind_symbol(kind.as_deref().unwrap_or("upload")))
                                    .size(px(20.)),
                            ),
                    )
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .truncate()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(name.clone()),
                            )
                            .child(small(detail, false, cx)),
                    ),
            )
            .child(row().flex_wrap().children(acts))
            .named(format!("material {name}"))
            .into_any_element()
    }
    /// Opens the version that was linked: in its editor, or from what the project kept.
    fn draw_linked(&self, binding: &Binding, name: &str, how: Standing, cx: &App) -> AnyElement {
        let button = Button::new(SharedString::from(format!("linked {}", binding.id)))
            .ghost()
            .xsmall()
            .label(cx.text("projects.pinned"));
        let button = match how {
            Standing::Behind(number) => {
                let to = Route::of(["file", binding.resource.id.as_str()])
                    .with("viewSnapshot", "1")
                    .with("nativeRevision", number.to_string());
                button.on_click(move |_, window, cx| open(to.clone(), window, cx))
            }
            _ => {
                let binding = binding.clone();
                button.on_click(move |_, window, cx| keep_shown(&binding, window, cx))
            }
        };
        button.named(format!("linked {name}")).into_any_element()
    }
}
impl Render for Materials {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(goal) = self.goal.read(cx).ready() else {
            return column();
        };
        let files = goal.files().into_iter().cloned().collect::<Vec<_>>();
        let held = goal.keeps() == Some(true);
        let add = goal.editable().then(|| {
            Button::new("add-file")
                .outline()
                .small()
                .icon(symbol("add").size(px(16.)))
                .label(cx.text("projects.add"))
                .on_click(cx.listener(|this, _, window, cx| this.add(window, cx)))
                .named("add-file")
        });
        let count = if files.is_empty() {
            String::new()
        } else {
            format!(" \u{b7} {}", files.len())
        };
        let title = format!("{}{count}", cx.text("projects.files"));
        let some = held && files.iter().any(|file| file.retained.unwrap_or(false));
        let body = if files.is_empty() {
            quiet(cx.text("projects.noFiles"), cx)
        } else {
            row().items_start().flex_wrap().gap(px(12.)).children(
                files
                    .iter()
                    .map(|file| self.draw_card(file, held, cx))
                    .collect::<Vec<_>>(),
            )
        };
        column()
            .gap(px(10.))
            .child(head(title, row().children(add)))
            .children(some.then(|| quiet(cx.text("projects.head.protected"), cx)))
            .child(body)
    }
}

/// Asks at which of its versions a file is linked.
struct Versions {
    name: String,
    source: Loaded<Option<Source>>,
    chosen: i64,
}
fn version(goal: &Entity<Goal>, id: String, name: String, window: &mut Window, cx: &mut App) {
    let versions = cx.new(|cx| {
        let wanted = id.clone();
        cx.work(
            move |api| files::read(&api, &wanted),
            |this: &mut Versions, source, _| {
                this.chosen = source.as_ref().map(|one| one.current).unwrap_or_default();
                this.source = Loaded::Ready(source);
            },
        );
        Versions {
            name,
            source: Loaded::Waiting,
            chosen: 0,
        }
    });
    let (goal, shown) = (goal.clone(), versions.clone());
    Ask::new(cx.text("projects.add"), cx.text("projects.link"))
        .width(460.)
        .open(
            move |_, _| shown.clone().into_any_element(),
            move |window, cx| {
                let versions = versions.read(cx);
                let Some(Some(source)) = versions.source.ready() else {
                    return false;
                };
                let pin = pinned(source, versions.chosen);
                goal.update(cx, |goal, cx| {
                    let mut input = bound(&goal.id, &goal.workspace(), (FILE, "supporting"), &id);
                    if let (Value::Object(input), Value::Object(pin)) = (&mut input, pin) {
                        input.extend(pin);
                    }
                    goal.change::<Bind>(input, window, cx, |_, _, window, cx| {
                        window.close_dialog(cx);
                    });
                });
                false
            },
            window,
            cx,
        );
}
impl Render for Versions {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let this = cx.entity().downgrade();
        let choice = match &self.source {
            Loaded::Ready(Some(source)) if source.native => {
                let mut all = vec![(
                    source.current,
                    cx.text_with("projects.current", &[("revision", source.current.into())]),
                )];
                all.extend(source.older.iter().map(|number| {
                    let words = cx.text_with("projects.older", &[("revision", (*number).into())]);
                    (*number, words)
                }));
                let choose =
                    choice_button("file-version", &self.chosen, all, move |number, _, cx| {
                        let _ = this.update(cx, |this, cx| {
                            this.chosen = number;
                            cx.notify();
                        });
                    });
                field(cx.text("projects.version"), row().child(choose), cx).into_any_element()
            }
            Loaded::Ready(Some(source)) => {
                let date = cx.long(source.saved);
                div()
                    .child(cx.text_with("projects.saved", &[("date", date.into())]))
                    .into_any_element()
            }
            Loaded::Ready(None) => div()
                .text_color(cx.paint().error)
                .child(cx.text("projects.unavailable"))
                .into_any_element(),
            _ => waiting(cx).h(px(40.)).into_any_element(),
        };
        column()
            .gap(px(12.))
            .child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .child(self.name.clone()),
            )
            .child(choice)
            .child(quiet(cx.text("projects.accessNote"), cx))
    }
}

/// How much of a long text is shown.
const MOST: usize = 200_000;
/// Shows what the project kept of a file: words and pictures here, and everything else in the browser.
pub fn keep_shown(binding: &Binding, window: &mut Window, cx: &mut App) {
    let kept = cx.new(|cx| Kept::new(binding.clone(), cx));
    let shown = kept.clone();
    Ask::new(
        cx.text("projects.pinned"),
        cx.text("projects.workspace.done"),
    )
    .width(760.)
    .closes()
    .open(
        move |_, _| shown.clone().into_any_element(),
        |_, _| true,
        window,
        cx,
    );
}
enum Inside {
    Words(SharedString, bool),
    Picture(Arc<Image>),
    Nothing,
}
struct Kept {
    of: Binding,
    name: SharedString,
    inside: Loaded<Inside>,
}
impl Kept {
    fn new(of: Binding, cx: &mut Context<Self>) -> Self {
        let input = serde_json::json!({ "projectId": of.project_id, "bindingId": of.id });
        cx.work(
            move |api| {
                api.call_value(
                    &format!("{}.read", concat!("projects", ".material")),
                    &input,
                )
            },
            |this: &mut Self, answer, _| match answer {
                Ok(kept) => {
                    this.name = kept["name"].as_str().unwrap_or_default().to_owned().into();
                    this.inside = Loaded::Ready(inside(&kept));
                }
                Err(error) => this.inside = Loaded::Failed(error),
            },
        );
        Self {
            of,
            name: SharedString::default(),
            inside: Loaded::Waiting,
        }
    }
}
fn inside(kept: &Value) -> Inside {
    use base64::Engine;
    let kind = kept["mediaType"].as_str().unwrap_or_default();
    let bytes = kept["dataBase64"]
        .as_str()
        .and_then(|data| base64::engine::general_purpose::STANDARD.decode(data).ok());
    let Some(bytes) = bytes else {
        return Inside::Nothing;
    };
    if let Some(format) = ImageFormat::from_mime_type(kind) {
        return Inside::Picture(Arc::new(Image::from_bytes(format, bytes)));
    }
    if kind.starts_with("text/") {
        let short = &bytes[..bytes.len().min(MOST)];
        let words = String::from_utf8_lossy(short).into_owned();
        return Inside::Words(words.into(), bytes.len() > MOST);
    }
    Inside::Nothing
}
impl Render for Kept {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let body: Div = match &self.inside {
            Loaded::Waiting => waiting(cx).h(px(120.)),
            Loaded::Failed(error) => div().text_color(cx.paint().error).child(cx.problem(error)),
            Loaded::Ready(Inside::Words(words, cut)) => column()
                .gap(px(8.))
                .child(
                    div()
                        .id("kept words")
                        .max_h(px(440.))
                        .overflow_y_scroll()
                        .child(words.clone()),
                )
                .children(cut.then(|| quiet(cx.text("projects.previewLimited"), cx))),
            Loaded::Ready(Inside::Picture(picture)) => row()
                .justify_center()
                .child(img(picture.clone()).max_h(px(440.)).max_w_full()),
            Loaded::Ready(Inside::Nothing) => {
                let at =
                    Route::of(["projects", "p", &self.of.project_id]).with("material", &self.of.id);
                column()
                    .gap(px(12.))
                    .child(
                        empty("description", cx.text("projects.noPreview"), None, cx).h(px(140.)),
                    )
                    .child(
                        row().justify_center().child(
                            Button::new("kept-in-browser")
                                .outline()
                                .icon(symbol("open_in_new").size(px(16.)))
                                .label(cx.text("projects.openInBrowser"))
                                .on_click(move |_, _, cx| open_in_browser(&at, cx))
                                .named("kept-in-browser"),
                        ),
                    )
            }
        };
        column()
            .gap(px(10.))
            .child(div().font_weight(FontWeight::BOLD).child(self.name.clone()))
            .child(body)
    }
}
