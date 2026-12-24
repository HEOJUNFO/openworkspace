//! Given text with a layout of its own, such as a mail's. It runs no script, fetches nothing but its pictures and those
//! only when it may, and shares no cookie with anything. What it links to is for the app that shows it to open.

use crate::{
    lock::Lock,
    native::Native,
    told::{Plan, Told},
};
use futures_channel::mpsc;
use futures_util::StreamExt;
use gpui::{
    App, Context, FocusHandle, Focusable, IntoElement, ParentElement, Pixels, Render, Styled, Task,
    Window, div, px, white,
};
use ows_ui::{Named, Words, parts::empty};
use std::{rc::Rc, time::Duration};

/// Whether the text may fetch its pictures. Fetching one tells its sender that the text was opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pictures {
    #[default]
    Blocked,
    Shown,
}

/// What a link leads to, for the app that shows the text: `ows_ui::open_link` where it has no use of its own for it.
type Follow = Rc<dyn Fn(&str, &mut Window, &mut App)>;

pub struct WebText {
    html: String,
    pictures: Pictures,
    follow: Follow,
    native: Option<Native>,
    shown: bool,
    broken: bool,
    height: Option<Pixels>,
    focus: FocusHandle,
    listens: Task<()>,
}

impl WebText {
    pub fn new(
        html: impl Into<String>,
        pictures: Pictures,
        follow: impl Fn(&str, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        crate::get_ready(cx);
        let mut this = Self {
            html: html.into(),
            pictures,
            follow: Rc::new(follow),
            native: None,
            shown: false,
            broken: false,
            height: None,
            focus: cx.focus_handle(),
            listens: Task::ready(()),
        };
        this.load(window, cx);
        this
    }

    /// Shows the same text with its pictures, or without.
    pub fn set_pictures(
        &mut self,
        pictures: Pictures,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.pictures != pictures {
            self.pictures = pictures;
            self.load(window, cx);
        }
    }

    /// How high the text is at the width it has, once it is known: for a view that is as high as its text.
    pub fn height(&self) -> Option<Pixels> {
        self.height
    }

    #[cfg(feature = "testing")]
    pub(crate) fn run(
        &self,
        script: &str,
    ) -> Option<futures_channel::oneshot::Receiver<Option<String>>> {
        self.native.as_ref().map(|native| native.run(script))
    }

    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (tell, mut told) = mpsc::unbounded();
        let plan = Plan {
            lock: Lock::shut(),
            script: None,
            // A letter is written for white paper.
            dark: false,
        };
        self.shown = false;
        self.native = Native::new(plan, tell, window, cx).ok();
        self.broken = self.native.is_none();
        let Some(native) = &self.native else {
            return cx.notify();
        };
        native.set_background(white(), cx);
        native.show(
            &document(&self.html, self.pictures),
            self.pictures == Pictures::Shown,
        );
        self.listens = cx.spawn_in(window, async move |this, cx| {
            while let Some(told) = told.next().await {
                let heard = this.update_in(cx, |this, window, cx| this.hear(told, window, cx));
                if heard.is_err() {
                    break;
                }
            }
        });
        cx.notify();
    }

    fn hear(&mut self, told: Told, window: &mut Window, cx: &mut Context<Self>) {
        match told {
            Told::Shown => self.shown = true,
            Told::Done => self.measure(cx),
            Told::Failed(_) => self.broken = true,
            Told::Browser(address) => {
                let follow = self.follow.clone();
                follow(&address, window, cx);
            }
            // A text neither saves files nor has places or windows, and it has no script to say anything.
            Told::Save { reply, .. } => reply(None),
            _ => {}
        }
        cx.notify();
    }

    /// Asks how high the text is, and again while its pictures arrive.
    fn measure(&self, cx: &mut Context<Self>) {
        const HEIGHT: &str =
            "String(Math.ceil(document.documentElement.getBoundingClientRect().height))";
        cx.spawn(async move |this, cx| {
            for wait in [0, 200, 800, 2000, 5000] {
                cx.background_executor()
                    .timer(Duration::from_millis(wait))
                    .await;
                let asked = this.update(cx, |this, _| {
                    this.native.as_ref().map(|native| native.run(HEIGHT))
                });
                let Ok(Some(asked)) = asked else {
                    return;
                };
                let height = asked.await.ok().flatten();
                let Some(height) = height.and_then(|height| height.parse::<f32>().ok()) else {
                    return;
                };
                let _ = this.update(cx, |this, cx| {
                    if this.height != Some(px(height)) {
                        this.height = Some(px(height));
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }
}

/// The text without the one thing in it that leads elsewhere on its own: a refresh.
fn at_rest(html: &str) -> String {
    let name = "http-equiv";
    let (mut rest, mut said) = (html, String::with_capacity(html.len()));
    let lower = html.to_ascii_lowercase();
    while let Some(at) = lower[html.len() - rest.len()..].find(name) {
        said.push_str(&rest[..at]);
        said.push_str("data-equiv");
        rest = &rest[at + name.len()..];
    }
    said + rest
}

/// The text as a document that forbids what the view does not allow either: one wall behind the other.
fn document(html: &str, pictures: Pictures) -> String {
    let html = at_rest(html);
    let from = match pictures {
        Pictures::Blocked => "data:",
        Pictures::Shown => "data: https: http:",
    };
    format!(
        "<!doctype html><html><head><meta charset=\"utf-8\">\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src {from}; \
         style-src 'unsafe-inline'; font-src data:; form-action 'none'; base-uri 'none'\">\
         <meta name=\"referrer\" content=\"no-referrer\">\
         <style>html{{background:#fff}}body{{margin:16px;font:14px/1.5 system-ui,sans-serif;color:#1f1f1f;\
         overflow-wrap:anywhere}}img{{max-width:100%;height:auto}}</style></head><body>{html}</body></html>"
    )
}

impl Focusable for WebText {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        match &self.native {
            Some(native) => native.focus_handle(cx),
            None => self.focus.clone(),
        }
    }
}

impl Render for WebText {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.native.as_ref().filter(|_| self.shown && !self.broken);
        div()
            .relative()
            .size_full()
            .bg(white())
            .children(
                view.map(|native| div().size_full().child(native.element()).named("web-text")),
            )
            .children(
                self.broken.then(|| {
                    empty("error", cx.text("web.text.broken"), None, cx).named("web-problem")
                }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_says_itself_what_it_may_fetch() {
        let blocked = document("<p>Hello</p>", Pictures::Blocked);
        assert!(blocked.contains("default-src 'none'; img-src data:; "));
        assert!(document("", Pictures::Shown).contains("img-src data: https: http:;"));
        let leads = document(
            "<META HTTP-Equiv=refresh content='0;url=https://x.example'>",
            Pictures::Blocked,
        );
        assert!(leads.contains("<META data-equiv=refresh"));
        // The rule stands before anything of the text's own.
        assert!(blocked.find("Content-Security-Policy") < blocked.find("<p>Hello"));
    }
}
