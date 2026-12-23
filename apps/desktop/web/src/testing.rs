//! A window of the client with real pages in it, walked through as a person does. The tour of `ows-ui` draws without a
//! screen, where no web view exists; this one opens a window far off the screen's edge, never takes the focus, and
//! puts its picture together from what GPUI draws and what the page shows.
//!
//! A test of this kind has no harness, because windows live on the main thread: `[[test]] harness = false`, and
//! `fn main() { ows_web::testing::play(async |stages| …) }`.

use crate::native::testing::{
    Page, Screen, assert_own_clipboard, compose, keep_to_itself, picture as picture_of, process,
    run, use_own_clipboard,
};
use futures_util::FutureExt;
use gpui::{
    ActivationPolicy, AnyWindowHandle, App, AppContext, AsyncApp, Bounds, Entity, Pixels, Render,
    Task, Window, WindowBounds, WindowOptions, point, px, size,
};
use gpui_component::Root;
use image::RgbaImage;
use ows_ui::{
    Entry, Language, Look,
    assets::Assets,
    speak,
    tour::{Stands, Tour},
};
use std::{
    cell::RefCell,
    path::PathBuf,
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_secs(40);

thread_local! {
    static CHOOSES: RefCell<Option<Vec<PathBuf>>> = const { RefCell::new(None) };
    static SAVES: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static PRINTS: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static BROWSED: RefCell<Vec<String>> = const { RefCell::new(vec![]) };
}
/// The answers to the system's dialogs, which a test does not open.
pub(crate) fn files_to_choose() -> Option<Vec<PathBuf>> {
    CHOOSES.take()
}
pub(crate) fn save_to(name: &str) -> Option<PathBuf> {
    SAVES.with_borrow(|folder| folder.as_ref().map(|folder| folder.join(name)))
}
pub(crate) fn print_to() -> Option<PathBuf> {
    PRINTS.with_borrow(Clone::clone)
}
pub(crate) fn note_browsed(address: String) {
    BROWSED.with_borrow_mut(|browsed| browsed.push(address));
}
/// What would have opened in the person's browser since this was last asked.
pub fn browsed() -> Vec<String> {
    BROWSED.take()
}
/// The files the next file chooser gives.
pub fn choose(files: Vec<PathBuf>) {
    CHOOSES.set(Some(files));
}
/// The folder that files are saved in without asking.
pub fn save_in(folder: impl Into<PathBuf>) {
    SAVES.set(Some(folder.into()));
}
/// The file that is printed into.
pub fn print_into(file: impl Into<PathBuf>) {
    PRINTS.set(Some(file.into()));
}

/// Runs the client's application for a test. Where `OWS_TOUR` names no workspace, it does nothing.
pub fn play(act: impl AsyncFnOnce(&Stages) + 'static) {
    if Tour::at().is_none() {
        println!("OWS_TOUR names no workspace: nothing is walked through.");
        return;
    }
    use_own_clipboard();
    keep_to_itself();
    gpui_platform::application()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            // No icon in the Dock, and no place among the applications that are switched between.
            cx.set_activation_policy(ActivationPolicy::Accessory);
            assert_own_clipboard(cx);
            gpui_component::init(cx);
            cx.spawn(async move |cx| {
                act(&Stages { cx: cx.clone() }).await;
                // The process ends here: AppKit's own end would wait for the windows.
                std::process::exit(0);
            })
            .detach();
        });
}

pub struct Stages {
    cx: AsyncApp,
}

impl Stages {
    /// A window with the shell and the apps of `entries`, as the tours have it.
    pub async fn shell(
        &self,
        name: &str,
        look: &str,
        language: Language,
        large: (f32, f32),
        entries: Vec<Entry>,
    ) -> Stage {
        let shell = ows_shell::testing::shell(look, language, entries).expect("OWS_TOUR");
        self.open(name, look, language, large, shell).await
    }

    pub async fn open<V: Render + 'static>(
        &self,
        name: &str,
        look: &str,
        language: Language,
        (width, height): (f32, f32),
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    ) -> Stage {
        let mut cx = self.cx.clone();
        cx.update(|cx| {
            speak(language, cx);
            Look::parse(look).expect("a palette and a mode").apply(cx);
        });
        let bounds = Bounds::new(point(px(0.), px(60.)), size(px(width), px(height)));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            focus: false,
            show: false,
            ..Default::default()
        };
        let opened = cx.open_window(options, |window, cx| {
            let view = build(window, cx);
            cx.new(|cx| Root::new(view, window, cx))
        });
        let window: AnyWindowHandle = opened.await.expect("a window").into();
        let screen = window
            .update(&mut cx, |_, window, _| Screen::of(window))
            .expect("the window is open");
        screen.show_out_of_sight();
        screen.pretend_active();
        let folder = PathBuf::from(std::env::var("OWS_PICTURES").unwrap_or_else(|_| {
            std::env::temp_dir()
                .join("ows-pictures")
                .display()
                .to_string()
        }));
        std::fs::create_dir_all(&folder).unwrap();
        let tag = if language == Language::Chinese {
            "zh"
        } else {
            "en"
        };
        let stage = Stage {
            cx,
            window,
            screen,
            folder,
            prefix: format!("{name}-{}-{tag}", look.replace([':', '.'], "-")),
        };
        stage.settle().await;
        stage
    }
}

pub struct Stage {
    cx: AsyncApp,
    window: AnyWindowHandle,
    screen: Screen,
    folder: PathBuf,
    prefix: String,
}

impl Stage {
    pub fn update<R>(&self, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        self.window
            .update(&mut self.cx.clone(), |_, window, cx| act(window, cx))
            .expect("the window is open")
    }
    pub async fn pass(&self, time: Duration) {
        self.cx.background_executor().timer(time).await;
    }
    /// Lets what is under way come to an end, for a moment, and draws.
    async fn settle(&self) {
        self.pass(Duration::from_millis(30)).await;
        Stands::begin_drawing();
        self.update(|window, _| window.refresh());
        self.screen.draw();
        self.pass(Duration::from_millis(50)).await;
    }
    /// Takes the window from the screen, or brings it back.
    pub fn set_away(&self, away: bool) {
        self.screen.set_away(away);
    }
    /// Works on until `done` answers something.
    pub async fn until<T>(&self, what: &str, mut done: impl AsyncFnMut() -> Option<T>) -> T {
        let until = Instant::now() + PATIENCE;
        loop {
            self.settle().await;
            if let Some(answer) = done().await {
                return answer;
            }
            if Instant::now() > until {
                self.picture("lost").await;
                panic!("{what} did not come; there are {:?}", Stands::names());
            }
        }
    }
    /// What a task of the client comes to, while the window goes on drawing: a dialog that was closed is only gone with
    /// the next frame.
    pub async fn answer<T: 'static>(&self, task: Task<T>) -> T {
        let mut task = std::pin::pin!(task);
        self.until("an answer", async || task.as_mut().now_or_never())
            .await
    }
    pub async fn wait(&self, name: &str) -> Bounds<Pixels> {
        self.until(name, async || Stands::place(name)).await
    }
    pub async fn wait_gone(&self, name: &str) {
        self.until(&format!("the end of {name}"), async || {
            Stands::place(name).is_none().then_some(())
        })
        .await;
    }
    /// Clicks a part of the client, as the system would tell the window.
    pub async fn click(&self, name: &str) {
        let at = self.wait(name).await.center();
        self.click_at(at.x.into(), at.y.into()).await;
    }
    pub async fn click_at(&self, x: f32, y: f32) {
        self.screen.move_mouse(x.into(), y.into());
        self.screen.click(x.into(), y.into());
        self.settle().await;
    }

    /// The page that is on the screen.
    pub async fn page(&self) -> OnPage<'_> {
        let page = self
            .until("a page", async || self.screen.pages().pop())
            .await;
        OnPage {
            stage: self,
            page: page.0,
            place: page.1,
        }
    }

    /// Types into whatever has the keyboard, the client or a page.
    pub async fn write(&self, text: &str) {
        for letter in text.chars() {
            self.screen.key(&letter.to_string(), 0, false);
            self.pass(Duration::from_millis(12)).await;
        }
        self.settle().await;
    }
    /// A key by its name, `enter`, `escape`, `tab`, or a letter with Command.
    pub async fn key(&self, name: &str) {
        let (letters, code) = match name {
            "enter" => ("\r", 36),
            "escape" => ("\u{1b}", 53),
            "tab" => ("\t", 48),
            "backspace" => ("\u{7f}", 51),
            "cmd-a" => ("a", 0),
            "cmd-c" => ("c", 8),
            "cmd-v" => ("v", 9),
            "cmd-z" => ("z", 6),
            "cmd-f" => ("f", 3),
            "cmd-k" => ("k", 40),
            "cmd-=" => ("=", 24),
            "cmd-0" => ("0", 29),
            "cmd-w" => ("w", 13),
            _ => panic!("{name} has no code here"),
        };
        self.screen.key(letters, code, name.starts_with("cmd-"));
        self.settle().await;
    }

    pub async fn shot(&self, name: &str) {
        self.pass(Duration::from_millis(700)).await;
        self.settle().await;
        self.picture(name).await;
    }
    /// What GPUI draws, with the pages where it leaves them room.
    async fn picture(&self, name: &str) {
        let (mut picture, scale) = self.update(|window, cx| {
            window.draw(cx).clear(cx);
            let picture = window.render_to_image().expect("a picture");
            (picture, window.scale_factor())
        });
        for (page, place) in self.screen.pages() {
            let png = picture_of(&page).await.unwrap_or_default();
            if let Ok(page) = image::load_from_memory(&png) {
                let (width, height) = (
                    (f32::from(place.size.width) * scale) as u32,
                    (f32::from(place.size.height) * scale) as u32,
                );
                let page = image::imageops::resize(
                    &page.to_rgba8(),
                    width,
                    height,
                    image::imageops::FilterType::Triangle,
                );
                let left = (f32::from(place.origin.x) * scale) as u32;
                let top = (f32::from(place.origin.y) * scale) as u32;
                lay_under(&mut picture, &page, left, top);
            }
        }
        let file = self.folder.join(format!("{}-{name}.png", self.prefix));
        picture.save(&file).expect("the directory takes pictures");
        println!("{}", file.display());
    }

    pub fn close(self) {
        self.update(|window, _| window.remove_window());
    }
}

/// Puts a page behind the picture: what GPUI left clear shows it.
fn lay_under(picture: &mut RgbaImage, page: &RgbaImage, left: u32, top: u32) {
    for (x, y, below) in page.enumerate_pixels() {
        let (x, y) = (x + left, y + top);
        if x >= picture.width() || y >= picture.height() {
            continue;
        }
        let over = picture.get_pixel_mut(x, y);
        let part = f32::from(over[3]) / 255.;
        for at in 0..3 {
            // What GPUI draws comes with its opacity worked in.
            let mixed = f32::from(over[at]) + f32::from(below[at]) * (1. - part);
            over[at] = mixed.min(255.) as u8;
        }
        over[3] = 255;
    }
}

/// A page on the screen.
pub struct OnPage<'a> {
    stage: &'a Stage,
    page: Page,
    place: Bounds<Pixels>,
}

impl OnPage<'_> {
    /// Runs the body of an asynchronous function in the page, and answers what it returns as text.
    pub async fn run(&self, body: &str) -> String {
        match run(&self.page, body).await {
            Ok(Ok(answer)) => answer,
            Ok(Err(error)) => panic!("the page: {error}\n{body}"),
            Err(_) => panic!("the page is gone"),
        }
    }
    /// Waits until an expression of the page is true.
    pub async fn wait(&self, expression: &str) {
        let body = format!("return ({expression}) ? \"yes\" : \"no\"");
        self.stage
            .until(expression, async || {
                (self.run(&body).await == "yes").then_some(())
            })
            .await;
    }
    /// Clicks the middle of what an expression of the page finds.
    pub async fn click(&self, element: &str) {
        self.wait(element).await;
        let place = self
            .run(&format!(
                "const place = ({element}).getBoundingClientRect(); \
                 return [place.x + place.width / 2, place.y + place.height / 2].join(\" \")"
            ))
            .await;
        let mut at = place.split(' ').map(|part| part.parse::<f32>().unwrap());
        let (x, y) = (at.next().unwrap(), at.next().unwrap());
        self.click_at(x, y).await;
    }
    /// Clicks a point of the page.
    pub async fn click_at(&self, x: f32, y: f32) {
        let origin = self.place.origin;
        self.stage
            .click_at(x + f32::from(origin.x), y + f32::from(origin.y))
            .await;
    }
    /// What an input method does: letters that are being composed, and what they become.
    pub async fn compose(&self, steps: &[&str], becomes: &str) {
        // As fast as a person types. Nothing of it is committed until the last word.
        for step in steps {
            compose(&self.page, step, false);
            self.stage.pass(Duration::from_millis(90)).await;
        }
        compose(&self.page, becomes, true);
        self.stage.settle().await;
    }
    pub fn has_keyboard(&self) -> bool {
        self.stage.screen.keyboard_is_in(&self.page)
    }
    pub fn process(&self) -> Option<i32> {
        process(&self.page)
    }
    pub fn place(&self) -> Bounds<Pixels> {
        self.place
    }
}
