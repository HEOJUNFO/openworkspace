//! Files that are open: the page's own editors and views, side by side in tabs. A file is content of the web, so the
//! workspace's page draws it (decision 0138, item 3), with its name, its sharing and its history; the client adds the
//! tabs, and what a browser would have around the page.

mod strip;
mod tab;

use gpui::{
    App, ClipboardItem, Context, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyBinding, ParentElement, Render, ScrollHandle, SharedString, Styled, Window, actions, div,
    prelude::FluentBuilder,
};
use gpui_component::button::Button;
use ows_api::drive::{FileVersions, FileVersionsInput};
use ows_ui::{
    Calls, Entry, Named, Page, Paints, Route, Words, Workspace, page,
    parts::{column, empty, toast, waiting},
};
use ows_web::origins_of_site;
use tab::Tab;

actions!(files, [Close, Next, Previous]);
const CONTEXT: &str = "Files";

/// How many files stay open behind the tabs. Each page is a program of its own with some hundred megabytes: the one
/// that was looked at longest ago is put away, and opens again when its tab is chosen.
const AWAKE: usize = 4;

pub fn entry() -> Entry {
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
    Entry {
        id: "files",
        name: "files.name",
        icon: "draft",
        module: "drive",
        routes: &["file"],
        pinned: false,
        admins: false,
        page: page!(Files),
    }
}

pub struct Files {
    tabs: Vec<Tab>,
    /// The file that is shown.
    at: Option<String>,
    /// Counts what was looked at, to know what was looked at longest ago.
    looks: usize,
    strip: ScrollHandle,
    focus: FocusHandle,
}

impl Files {
    fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.bind_keys([
            KeyBinding::new(ows_ui::main_key!("w"), Close, Some(CONTEXT)),
            KeyBinding::new("ctrl-tab", Next, Some(CONTEXT)),
            KeyBinding::new("ctrl-shift-tab", Previous, Some(CONTEXT)),
        ]);
        Self {
            tabs: vec![],
            at: None,
            looks: 0,
            strip: ScrollHandle::new(),
            focus: cx.focus_handle(),
        }
    }

    fn index(&self, id: &str) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.id == id)
    }
    fn tab_mut(&mut self, id: &str) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }
    fn open(&self) -> Option<&Tab> {
        let at = self.at.as_deref()?;
        self.tabs.iter().find(|tab| tab.id == at)
    }

    /// Scrolls to the tab of the shown file, which is wider once its name is there.
    fn reveal(&self) {
        if let Some(at) = self.at.as_deref().and_then(|id| self.index(id)) {
            self.strip.scroll_to_item(at);
        }
    }

    /// Shows a file that has a tab, and wakes its page where it was put away.
    fn show(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.looks += 1;
        let looks = self.looks;
        let Some(at) = self.index(id) else { return };
        self.at = Some(id.to_owned());
        self.reveal();
        let tab = &mut self.tabs[at];
        tab.looked = looks;
        match tab.page.clone() {
            Some(page) => page.update(cx, |page, cx| page.take_keyboard(window, cx)),
            None => self.ask(id, window, cx),
        }
        self.put_away(window, cx);
        cx.notify();
    }

    /// What the file is, before its page is opened: its name for the tab, and whose frames the page may show.
    fn ask(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let of = id.to_owned();
        let input = FileVersionsInput { id: of.clone() };
        cx.call_in::<FileVersions>(window, input, move |this, answer, window, cx| {
            // What the server does not say, the page says itself, such as why the file cannot be opened.
            let (name, kind) = answer
                .map(|file| (file.file_name, file.file_kind))
                .unwrap_or_default();
            let Some(tab) = this.tab_mut(&of) else {
                return;
            };
            tab.name = name.into();
            tab.kind = kind.into();
            let is_site = tab.kind == "site";
            this.reveal();
            if !is_site {
                return this.wake(&of, vec![], window, cx);
            }
            let frames = origins_of_site(&of, cx);
            cx.spawn_in(window, async move |this, cx| {
                let frames = frames.await;
                let _ = this.update_in(cx, |this, window, cx| this.wake(&of, frames, window, cx));
            })
            .detach();
        });
    }

    fn wake(&mut self, id: &str, frames: Vec<String>, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.at.as_deref() == Some(id);
        let Some(tab) = self.tab_mut(id).filter(|tab| tab.page.is_none()) else {
            return;
        };
        tab.wake(frames, window, cx);
        if let Some(page) = tab.page.clone().filter(|_| shown) {
            page.update(cx, |page, cx| page.take_keyboard(window, cx));
        }
        cx.notify();
    }

    /// The name again, once the page has another title.
    fn name_again(&mut self, id: &str, cx: &mut Context<Self>) {
        let of = id.to_owned();
        let input = FileVersionsInput { id: of.clone() };
        cx.call::<FileVersions>(input, move |this, answer, cx| {
            if let (Some(tab), Ok(file)) = (this.tab_mut(&of), answer) {
                tab.name = file.file_name.into();
                this.reveal();
                cx.notify();
            }
        });
    }

    fn put_away(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let awake = |tab: &&Tab| tab.page.is_some();
        if self.tabs.iter().filter(awake).count() <= AWAKE {
            return;
        }
        let shown = self.at.as_deref();
        let Some(tab) = self
            .tabs
            .iter()
            .filter(|tab| tab.page.is_some() && Some(tab.id.as_str()) != shown)
            .min_by_key(|tab| tab.looked)
        else {
            return;
        };
        let (id, looked) = (tab.id.clone(), tab.looked);
        self.leave(&id.clone(), window, cx, move |this, _, _| {
            // It may have been looked at while it saved.
            if let Some(tab) = this.tab_mut(&id).filter(|tab| tab.looked == looked) {
                tab.sleep();
            }
        });
    }

    /// Does what follows once the file has saved what was changed in it, or the person gives that up.
    fn leave(
        &mut self,
        id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let page = self
            .index(id)
            .and_then(|at| self.tabs.get(at)?.page.clone());
        let Some(page) = page else {
            return then(self, window, cx);
        };
        let leaves = page.update(cx, |page, cx| page.leave(window, cx));
        cx.spawn_in(window, async move |this, cx| {
            if leaves.await {
                let _ = this.update_in(cx, then);
            }
        })
        .detach();
    }

    fn close(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let of = id.to_owned();
        self.leave(id, window, cx, move |this, window, cx| {
            let Some(at) = this.index(&of) else { return };
            this.tabs.remove(at);
            if this.at.as_deref() == Some(&of) {
                this.at = None;
                // The one that takes its place, or the last one.
                let next = this.tabs.get(at).or(this.tabs.last());
                if let Some(next) = next.map(|tab| tab.id.clone()) {
                    this.show(&next, window, cx);
                } else {
                    window.focus(&this.focus, cx);
                }
            }
            cx.notify();
        });
    }
    fn close_others(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.show(id, window, cx);
        let others: Vec<_> = self
            .tabs
            .iter()
            .map(|tab| tab.id.clone())
            .filter(|other| other != id)
            .collect();
        for other in others {
            self.close(&other, window, cx);
        }
    }

    fn step(&mut self, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(at) = self.at.as_deref().and_then(|id| self.index(id)) else {
            return;
        };
        let next = (at as isize + by).rem_euclid(self.tabs.len() as isize);
        let id = self.tabs[next as usize].id.clone();
        self.show(&id, window, cx);
    }

    fn copy_link(&self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        let route = Route::of(["file", id]);
        let link = format!("{}/{route}", Workspace::of(cx).api.address());
        cx.write_to_clipboard(ClipboardItem::new_string(link));
        toast(cx.text("files.linkCopied"), window, cx);
    }
}

impl Page for Files {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        // Without a file it is the app itself that is opened: with what is open in it.
        let Some(id) = route.part(1).map(str::to_owned) else {
            return;
        };
        match self.tab_mut(&id) {
            Some(tab) => tab.go(route.clone(), window, cx),
            None => {
                let at = self.at.as_deref().and_then(|id| self.index(id));
                let tab = Tab::new(id.clone(), route.clone());
                self.tabs.insert(at.map_or(0, |at| at + 1), tab);
            }
        }
        self.show(&id, window, cx);
    }
}

impl Focusable for Files {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Files {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let whole = column()
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .bg(paint.surface)
            .on_action(cx.listener(|this, _: &Close, window, cx| {
                if let Some(id) = this.at.clone() {
                    this.close(&id, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Next, window, cx| this.step(1, window, cx)))
            .on_action(cx.listener(|this, _: &Previous, window, cx| this.step(-1, window, cx)));
        let Some(tab) = self.open() else {
            return whole.child(
                empty(
                    "draft",
                    cx.text("files.none"),
                    Some(cx.text("files.lead")),
                    cx,
                )
                .child(
                    Button::new("drive")
                        .outline()
                        .label(cx.text("files.drive"))
                        .on_click(|_, window, cx| ows_ui::open(Route::of(["drive"]), window, cx))
                        .named("drive"),
                )
                .named("empty"),
            );
        };
        let page = tab.page.clone();
        whole.child(self.strip(cx)).child(
            div()
                .flex_1()
                .min_h_0()
                .relative()
                .map(|place| match page {
                    Some(page) => place.child(page),
                    None => place.child(waiting(cx)),
                })
                .named("page"),
        )
    }
}

fn name_of(tab: &Tab, cx: &App) -> SharedString {
    if tab.name.is_empty() {
        cx.text("files.untitled")
    } else {
        tab.name.clone()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn texts_are_complete() {
        ows_ui::texts::check(
            include_str!("../texts/en.json"),
            include_str!("../texts/zh-CN.json"),
            &[
                include_str!("lib.rs"),
                include_str!("strip.rs"),
                include_str!("tab.rs"),
            ],
            &["files."],
        );
    }
}
