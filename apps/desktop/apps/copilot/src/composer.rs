//! Where the person writes: the question, the files and sources it goes with, and the skills, sources and projects
//! that `@` offers. Enter sends, Shift and Enter begin a new line.

use crate::{
    attach::{Attached, File},
    on_screen::OnScreen,
    sources::{self, Kept, Source},
};
use gpui::{
    AnyElement, AppContext, ClipboardEntry, ClipboardItem, Context, Entity, EventEmitter,
    ExternalPaths, FocusHandle, Focusable, IntoElement, MouseButton, ParentElement, Render,
    SharedString, Styled, Subscription, Window, deferred, div, prelude::*, px, relative,
};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    input::{Enter, Escape, IndentInline, InputEvent, MoveDown, MoveUp, Textarea, TextareaState},
    menu::DropdownMenu,
};
use ows_api::copilot::{
    SkillList, SkillListInput, UploadPrepareOutput, skill_get::Skill as Skill2,
};
use ows_ui::{
    Calls, Named, Paints, Route, Words, Workspace,
    parts::{column, icon_button, menu_item, quiet, row, symbol, toast, toast_note},
    workspace::open_in_browser,
};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

/// What the composer asks of the conversation around it.
pub enum Wish {
    Send(Box<Message>),
    Stop,
}
/// A question on its way.
#[derive(Clone, Debug, Default)]
pub struct Message {
    pub prompt: String,
    pub files: Vec<File>,
    pub sources: Vec<Source>,
    /// What it is about, of what the person had open.
    pub about: Option<OnScreen>,
    /// The conversation it goes to, once there is one.
    pub session: Option<String>,
}

enum Offer {
    Skill(Box<Skill2>),
    Source(Source),
}
impl Offer {
    fn name(&self) -> &str {
        match self {
            Self::Skill(skill) => &skill.name,
            Self::Source(source) => &source.name,
        }
    }
}
struct Offers {
    /// Where the `@` stands.
    start: usize,
    list: Vec<Offer>,
    chosen: usize,
}

pub struct Composer {
    pub field: Entity<TextareaState>,
    pub files: Vec<Attached>,
    pub sources: Vec<Source>,
    /// The conversation that is open. A new one has none before its first question.
    pub session: Option<String>,
    /// Where the files of the conversation go, once it was asked for.
    pub place: Arc<Mutex<Option<UploadPrepareOutput>>>,
    /// Whether an answer is being written: then a word goes to it, and there is something to stop.
    pub busy: bool,
    /// Why nothing can be asked, where that is so.
    pub closed: Option<SharedString>,
    /// Whether it is the person's own thread with their agent, which is in Chat in the browser.
    private: bool,
    /// What the questions are about, of what the person had open. It stays for the conversation.
    pub about: Option<OnScreen>,
    /// The projects the last question was about, and the question after which the person left them.
    pub kept: Option<Kept>,
    pub left: Option<String>,
    /// What the person had open before they came here, and its address.
    pub before: Option<(Route, Option<OnScreen>)>,
    skills: Vec<Skill2>,
    known: Vec<Source>,
    projects: Vec<Source>,
    offers: Option<Offers>,
    /// Raised by each letter after `@`: an answer to an older one is out of date.
    turn: usize,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<Wish> for Composer {}
impl Focusable for Composer {
    fn focus_handle(&self, cx: &gpui::App) -> FocusHandle {
        self.field.focus_handle(cx)
    }
}

/// The word after the last `@`, where one is being written: where the sign stands, and the letters after it.
fn asked(before: &str) -> Option<(usize, &str)> {
    let start = before.rfind('@')?;
    let query = &before[start + 1..];
    let begins = before[..start]
        .chars()
        .next_back()
        .is_none_or(|letter| !letter.is_ascii_alphanumeric());
    let fits = query.chars().count() <= 40 && !query.contains(char::is_whitespace);
    (begins && fits).then_some((start, query))
}

impl Composer {
    pub fn new(private: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, 10)
                .submit_on_enter(true)
        });
        let typed = cx.subscribe(&field, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.offer(cx);
            }
        });
        let mut this = Self {
            field,
            files: vec![],
            sources: vec![],
            session: None,
            place: Arc::default(),
            busy: false,
            closed: None,
            private,
            about: None,
            kept: None,
            left: None,
            before: None,
            skills: vec![],
            known: vec![],
            projects: vec![],
            offers: None,
            turn: 0,
            _subscriptions: vec![typed],
        };
        let kinds = &["copilot.skill.", "knowledge.", "automation.connect"];
        let changed = cx.follow(kinds, Self::read);
        this._subscriptions.push(changed);
        if !private {
            this._subscriptions
                .push(cx.observe_global::<Workspace>(Self::look_back));
            this.look_back(cx);
        }
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        cx.read::<SkillList>("", SkillListInput {}, |this, answer, _| {
            if let Ok(skills) = answer {
                this.skills = skills.into_iter().filter(|skill| skill.active).collect();
            }
        });
        let language = cx.language();
        cx.work(
            move |api| sources::read(&api, language),
            |this, answer, _| {
                if let Ok(known) = answer {
                    this.known = known;
                }
            },
        );
    }

    pub fn skills(&self) -> &[Skill2] {
        &self.skills
    }
    pub fn text(&self, cx: &gpui::App) -> String {
        self.field.read(cx).value().to_string()
    }
    pub fn hint(&mut self, hint: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        self.field
            .update(cx, |field, cx| field.set_placeholder(hint, window, cx));
    }
    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.field.update(cx, |field, cx| field.focus(window, cx));
    }
    /// Puts words into the field, in place of what is there.
    pub fn write(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let text = text.to_owned();
        self.field.update(cx, |field, cx| {
            let end = text.len();
            field.set_value(text, window, cx);
            field.set_selected_range(end..end, cx);
            field.focus(window, cx);
        });
        self.offers = None;
        cx.notify();
    }
    /// Adds words after what the person has written already.
    pub fn add(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.text(cx);
        let gap = if before.trim().is_empty() { "" } else { "\n" };
        self.write(&format!("{}{gap}{text}", before.trim_end()), window, cx);
    }
    /// Begins with another conversation, or a new one.
    pub fn turn_to(
        &mut self,
        session: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.session = session;
        self.place = Arc::default();
        self.files.clear();
        self.sources.clear();
        self.about = None;
        self.kept = None;
        self.left = None;
        self.write("", window, cx);
    }

    /// Writes a question about projects, for the person to look over before they ask it. What they have written stays.
    pub fn ask_about(
        &mut self,
        projects: Vec<Source>,
        question: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Projects take the place of those before them. Files and other sources do not go with them.
        let other = !self.sources.iter().all(Source::is_project);
        if other || !self.files.is_empty() || self.busy {
            let why = if self.busy {
                "copilot.steerPlaceholder"
            } else {
                "copilot.project.conflict"
            };
            return toast_note(cx.text(why), window, cx);
        }
        let names: Vec<_> = projects.iter().map(Source::mention).collect();
        self.sources = projects;
        self.add(&format!("{} {question}", names.join(" ")), window, cx);
    }

    /// Takes the sources back of a question that could not be asked. What the conversation stays with is known.
    pub fn give_back(&mut self, sources: Vec<Source>, prompt: &str) {
        let named = |one: &Source| !one.is_project() || prompt.contains(&one.mention());
        self.sources = sources.into_iter().filter(named).collect();
    }

    /// The projects the next question is about without naming one.
    pub fn stays_with(&self) -> &[Source] {
        match &self.kept {
            Some(kept) if self.left.as_ref() != Some(&kept.run) => &kept.projects,
            _ => &[],
        }
    }
    pub fn about_projects(&self) -> bool {
        !self.stays_with().is_empty() || self.sources.iter().any(Source::is_project)
    }

    /// Why no file can be added now.
    pub fn closed_to_files(&self, cx: &gpui::App) -> Option<SharedString> {
        let id = if self.about_projects() {
            "copilot.project.conflict"
        } else if !self.sources.is_empty() {
            "copilot.source.removeSources"
        } else if self.busy {
            "copilot.steerPlaceholder"
        } else {
            return None;
        };
        Some(cx.text(id))
    }

    pub fn message(&self, cx: &gpui::App) -> Option<Message> {
        let text = self.text(cx);
        let files: Option<Vec<_>> = self.files.iter().map(Attached::ready).collect();
        // A file still on its way holds the question back.
        let files = files?;
        let prompt = match text.trim() {
            "" if files.is_empty() => return None,
            "" => cx.text("copilot.attachments.defaultPrompt").to_string(),
            text => text.to_owned(),
        };
        // A project whose name was taken out of the question is no longer meant.
        let meant = |source: &&Source| !source.is_project() || prompt.contains(&source.mention());
        let mut sources: Vec<_> = self.sources.iter().filter(meant).cloned().collect();
        if !sources.iter().any(Source::is_project) {
            sources.extend_from_slice(self.stays_with());
        }
        // An answer from chosen sources alone is not about what was open.
        let about = self.about.clone().filter(|_| sources.is_empty());
        let place = self.place.lock().unwrap();
        let begun = place.as_ref().map(|place| place.conversation.clone());
        Some(Message {
            sources,
            about,
            session: self.session.clone().or(begun),
            prompt,
            files,
        })
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.closed.is_some() {
            return;
        }
        if let Some(message) = self.message(cx) {
            self.files.clear();
            self.sources.clear();
            self.write("", window, cx);
            cx.emit(Wish::Send(Box::new(message)));
        }
    }

    fn paste(&mut self, item: &ClipboardItem, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let files = item.entries.iter().find_map(|entry| match entry {
            ClipboardEntry::ExternalPaths(paths) => Some(paths.paths().to_vec()),
            _ => None,
        });
        if let Some(files) = files {
            self.attach(files, window, cx);
            return true;
        }
        // Words that were copied with a picture of them are pasted as words.
        if item.text().is_some_and(|text| !text.trim().is_empty()) {
            return false;
        }
        let pictures = item.entries.iter().filter_map(|entry| match entry {
            ClipboardEntry::Image(image) => Some(image.clone()),
            _ => None,
        });
        let pictures: Vec<_> = pictures.collect();
        self.attach_pictures(&pictures, window, cx) > 0
    }

    /// Looks at what stands before the cursor, and offers what it may become.
    fn offer(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        self.offers = None;
        cx.notify();
        let field = self.field.read(cx);
        let (text, chosen) = (field.value(), field.selected_range());
        let Some((start, query)) = asked(&text[..chosen.end]) else {
            return;
        };
        let query = query.to_lowercase();
        self.show_offers(start, &query);
        if self.busy || !Workspace::of(cx).has("projects") {
            return;
        }
        let turn = self.turn;
        cx.spawn(async move |this, cx| {
            let wait = Duration::from_millis(140);
            cx.background_executor().timer(wait).await;
            _ = this.update(cx, |this, cx| {
                if this.turn != turn {
                    return;
                }
                let words = query.clone();
                cx.work(
                    move |api| sources::projects(&api, &words),
                    move |this, answer, _| {
                        if let Ok(projects) = answer
                            && this.turn == turn
                        {
                            this.projects = projects;
                            this.show_offers(start, &query);
                        }
                    },
                );
            });
        })
        .detach();
    }

    fn show_offers(&mut self, start: usize, query: &str) {
        let fits = |name: &str| name.to_lowercase().contains(query);
        let skills = self.skills.iter().filter(|skill| fits(&skill.name)).take(8);
        let mut list: Vec<_> = skills.cloned().map(Box::new).map(Offer::Skill).collect();
        if !self.busy && self.files.is_empty() {
            let known = self.known.iter().filter(|one| fits(&one.title()));
            let projects = self.projects.iter().filter(|one| fits(&one.title()));
            let sources = known.chain(projects);
            let sources = sources.filter(|source| !self.sources.contains(source));
            list.extend(sources.cloned().map(Offer::Source));
        }
        let chosen = self.offers.as_ref().map_or(0, |offers| offers.chosen);
        self.offers = (!list.is_empty()).then(|| Offers {
            start,
            chosen: chosen.min(list.len() - 1),
            list,
        });
    }

    fn walk(&mut self, by: isize, cx: &mut Context<Self>) {
        if let Some(offers) = &mut self.offers {
            let count = offers.list.len() as isize;
            offers.chosen = (offers.chosen as isize + by).rem_euclid(count) as usize;
            cx.stop_propagation();
            cx.notify();
        }
    }

    /// Takes the offer that is chosen. Answers whether there was one.
    fn take(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(mut offers) = self.offers.take() else {
            return false;
        };
        let word = match offers.list.swap_remove(offers.chosen) {
            Offer::Skill(skill) => format!("@{} ", skill.name),
            Offer::Source(source) => {
                let word = if source.is_project() {
                    format!("{} ", source.mention())
                } else {
                    String::new()
                };
                self.choose_source(source, window, cx);
                word
            }
        };
        self.field.update(cx, |field, cx| {
            let end = field.selected_range().end;
            field.set_selected_range(offers.start..end, cx);
            field.replace(word, window, cx);
        });
        self.offers = None;
        cx.notify();
        true
    }

    fn offered(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let offers = self.offers.as_ref()?;
        let paint = cx.paint();
        let mut group = "";
        let mut rows: Vec<AnyElement> = vec![];
        for (at, offer) in offers.list.iter().enumerate() {
            let (of, icon, lead) = match offer {
                Offer::Skill(skill) => ("copilot.composer.skills", "bolt", &skill.description),
                Offer::Source(source) if source.is_project() => {
                    ("copilot.project.group", source.icon, &source.detail)
                }
                Offer::Source(source) if source.icon == "link" => {
                    ("copilot.source.connections", source.icon, &source.detail)
                }
                Offer::Source(source) => ("copilot.source.workspace", source.icon, &source.detail),
            };
            if of != group {
                group = of;
                rows.push(
                    quiet(cx.text(of), cx)
                        .px(px(12.))
                        .pt(px(6.))
                        .into_any_element(),
                );
            }
            let line = row()
                .id(at)
                .relative()
                .gap(px(10.))
                .px(px(12.))
                .py(px(6.))
                .cursor_pointer()
                .when(at == offers.chosen, |line| line.bg(paint.surface_hover))
                .hover(|line| line.bg(paint.surface_hover))
                .child(symbol(icon).size(px(18.)))
                .child(div().flex_none().child(offer.name().to_owned()))
                .child(quiet(lead.clone(), cx).min_w_0().truncate())
                // The field keeps the focus: losing it would close the list before the click arrives.
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        window.prevent_default();
                        if let Some(offers) = &mut this.offers {
                            offers.chosen = at;
                        }
                        this.take(window, cx);
                    }),
                );
            let line = line.named(format!("offer {}", offer.name()));
            rows.push(line.into_any_element());
        }
        let list = column()
            .id("offers")
            .occlude()
            .absolute()
            .bottom(relative(1.))
            .left(px(0.))
            .mb(px(6.))
            .w(px(520.))
            .max_h(px(340.))
            .overflow_y_scroll()
            .py(px(4.))
            .bg(paint.surface)
            .border_1()
            .border_color(paint.outline_variant)
            .rounded(px(8.))
            .shadow_lg()
            .children(rows);
        Some(deferred(list).with_priority(1).into_any_element())
    }

    fn plus(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = cx.entity();
        let closed = self.closed_to_files(cx).is_some();
        let button = icon_button("add", "add", cx.text("copilot.composer.add"));
        div()
            .relative()
            .named("add")
            .child(Button::dropdown_menu(button, move |menu, _, cx| {
                let (upload, drive, mention) = (view.clone(), view.clone(), view.clone());
                let words = cx.text("copilot.composer.uploadFromComputer");
                menu.item(
                    menu_item("add-file", "attach_file", words)
                        .disabled(closed)
                        .on_click(move |_, window, cx| {
                            upload.update(cx, |this, cx| this.ask_files(window, cx));
                        }),
                )
                .item(
                    menu_item(
                        "add-drive",
                        "folder",
                        cx.text("copilot.composer.addFromDrive"),
                    )
                    .disabled(closed)
                    .on_click(move |_, window, cx| {
                        drive.update(cx, |this, cx| this.ask_drive(window, cx));
                    }),
                )
                .item(
                    menu_item(
                        "add-mention",
                        "alternate_email",
                        cx.text("copilot.source.mentions"),
                    )
                    .on_click(move |_, window, cx| {
                        mention.update(cx, |this, cx| {
                            this.field.update(cx, |field, cx| {
                                field.focus(window, cx);
                                field.insert("@", window, cx);
                            });
                        });
                    }),
                )
            }))
    }

    fn buttons(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let ready = self.message(cx).is_some() && self.closed.is_none();
        let voice = icon_button("voice", "mic", cx.text("copilot.voiceInBrowser"));
        let voice = voice.on_click(cx.listener(|this, _, window, cx| {
            toast(cx.text("copilot.voiceOpened"), window, cx);
            let route = match this.private {
                true => Route::of(["chat", "agent"]),
                false => Route::of(["copilot"]),
            };
            open_in_browser(&route, cx);
        }));
        let send = if self.busy && !ready {
            Button::new("stop")
                .primary()
                .icon(symbol("stop"))
                .tooltip(cx.text("copilot.stop"))
                .on_click(cx.listener(|_, _, _, cx| cx.emit(Wish::Stop)))
                .named("stop")
        } else {
            Button::new("send")
                .primary()
                .icon(symbol("send"))
                .tooltip(cx.text("copilot.send"))
                .disabled(!ready)
                .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx)))
                .named("send")
        };
        row()
            .justify_between()
            .child(
                row()
                    .gap(px(2.))
                    .child(self.plus(cx))
                    .child(voice.named("voice")),
            )
            .child(div().relative().child(send))
    }
}

impl Render for Composer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        if let Some(why) = &self.closed {
            return div()
                .relative()
                .p(px(12.))
                .rounded(px(12.))
                .bg(paint.surface_container)
                .text_color(paint.on_surface_variant)
                .child(why.clone())
                .named("closed")
                .into_any_element();
        }
        let view = cx.entity();
        let field = Textarea::new(&self.field)
            .appearance(false)
            .bordered(false)
            .aria_label(cx.text("copilot.askPlaceholder"))
            .on_paste(move |item, window, cx| {
                view.update(cx, |this, cx| this.paste(item, window, cx))
            });
        let ground = paint.primary_container;
        let boxed = column()
            .relative()
            .p(px(8.))
            .gap(px(4.))
            .bg(paint.surface)
            .border_1()
            .border_color(paint.outline)
            .rounded(px(12.))
            .drag_over::<ExternalPaths>(move |frame, _, _, _| frame.bg(ground))
            .on_drop(cx.listener(|this, dropped: &ExternalPaths, window, cx| {
                this.attach(dropped.paths().to_vec(), window, cx);
            }))
            .children(self.attached(cx))
            .children(self.limits(cx))
            .children(self.scope(cx))
            .children(self.screen(cx))
            .child(div().relative().w_full().child(field).named("field"))
            .child(self.buttons(cx))
            .children(self.offered(cx))
            .named("composer");
        div()
            .capture_action(cx.listener(|this, _: &MoveUp, _, cx| this.walk(-1, cx)))
            .capture_action(cx.listener(|this, _: &MoveDown, _, cx| this.walk(1, cx)))
            .capture_action(cx.listener(|this, enter: &Enter, window, cx| {
                // Enter goes no further: the field would hand it on, and the system write a line break of its own.
                if !enter.shift {
                    if !this.take(window, cx) {
                        this.submit(window, cx);
                    }
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &IndentInline, window, cx| {
                // Tab goes on to the buttons, as everywhere else.
                if !this.take(window, cx) {
                    window.focus_next(cx);
                }
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &Escape, _, cx| {
                if this.offers.take().is_some() {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .child(boxed)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::asked;

    #[test]
    fn a_name_is_asked_for_at_the_beginning_of_a_word() {
        assert_eq!(asked("hello @gra"), Some((6, "gra")));
        assert_eq!(asked("@"), Some((0, "")));
        assert_eq!(asked("me@example"), None);
        assert_eq!(asked("@grace went"), None);
        assert_eq!(asked("\u{95ee}@\u{5468}"), Some((3, "\u{5468}")));
    }
}
