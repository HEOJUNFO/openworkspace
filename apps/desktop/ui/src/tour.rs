//! The tour: the client itself, drawn by the system's own fonts and renderer without a screen, clicked and typed into
//! as a person does, against a workspace that runs. Each stop is a picture. It is how a screen is looked at and how
//! it is shown that what it does reaches the server.
//!
//! `OWS_TOUR=<address>` names the workspace, `OWS_TOUR_COOKIE=<file>` holds the session's cookie of whoever tours,
//! and `OWS_PICTURES=<directory>` takes the pictures.

use crate::{assets::Assets, look::Look, texts::Language, workspace::speak};
use gpui::{
    AnyWindowHandle, App, Bounds, Entity, ExternalPaths, FileDropEvent, KeyUpEvent, Keystroke,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, PlatformInput,
    Point, Render, ScrollDelta, ScrollEvent, Window, point, px, size,
};
use gpui_component::Root;
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

/// How long a stop waits for what it needs, such as an answer of the server.
const PATIENCE: Duration = Duration::from_secs(20);

thread_local! {
    /// Where each named element stood when the window was last drawn, and in which drawing.
    static STANDS: RefCell<HashMap<String, (Bounds<Pixels>, usize)>> = RefCell::default();
    static DRAWN: RefCell<usize> = const { RefCell::new(0) };
    /// What the person will answer when they are asked for files, and what was opened in the browser.
    static ANSWERS: RefCell<VecDeque<Vec<PathBuf>>> = RefCell::default();
    static OPENED: RefCell<Vec<String>> = RefCell::default();
}

/// The next answer to a dialog for files. None is a dialog that was closed.
pub(crate) fn answered() -> Option<Vec<PathBuf>> {
    Some(ANSWERS.with_borrow_mut(|answers| answers.pop_front().unwrap_or_default()))
}
pub(crate) fn heard(address: &str) {
    OPENED.with_borrow_mut(|opened| opened.push(address.to_owned()));
}

pub(crate) fn stands(name: String, bounds: Bounds<Pixels>, window: &Window) {
    // Something scrolled out of its list is no longer there to be clicked.
    let seen = bounds.intersect(&window.content_mask().bounds);
    let drawn = DRAWN.with_borrow(|drawn| *drawn);
    if seen.size.width > px(1.) && seen.size.height > px(1.) {
        STANDS.with_borrow_mut(|stands| stands.insert(name, (seen, drawn)));
    }
}

/// The named elements of the last drawing, for a tour of a window of its own, such as one with a web view in it. It
/// begins a drawing before it draws, so that what is gone is not found.
pub struct Stands;
impl Stands {
    pub fn begin_drawing() {
        DRAWN.with_borrow_mut(|drawn| *drawn += 1);
    }
    pub fn place(name: &str) -> Option<Bounds<Pixels>> {
        let drawn = DRAWN.with_borrow(|drawn| *drawn);
        STANDS.with_borrow(|stands| {
            stands
                .get(name)
                .and_then(|(bounds, at)| (*at == drawn).then_some(*bounds))
        })
    }
    /// The names that are on the screen, for a stop that does not find its own.
    pub fn names() -> Vec<String> {
        let drawn = DRAWN.with_borrow(|drawn| *drawn);
        STANDS.with_borrow(|stands| {
            let mut names: Vec<_> = stands
                .iter()
                .filter(|(_, (_, at))| *at == drawn)
                .map(|(name, _)| name.clone())
                .collect();
            names.sort();
            names
        })
    }
}

pub struct Tour {
    cx: gpui::HeadlessAppContext,
    window: AnyWindowHandle,
    folder: PathBuf,
    prefix: String,
    /// Where the mouse holds something that is dragged.
    held: Option<Point<Pixels>>,
}

/// A walk that saw an id in place of a text has failed, and says which at its end.
impl Drop for Tour {
    fn drop(&mut self) {
        let lost = crate::texts::lost();
        if !std::thread::panicking() {
            assert!(lost.is_empty(), "these ids have no text: {lost:#?}");
        }
    }
}

impl Tour {
    /// The workspace to tour, and the cookie to tour it with. None where the test is not asked to.
    pub fn at() -> Option<(String, String)> {
        let cookie = std::env::var("OWS_TOUR_COOKIE").ok()?;
        let cookie = std::fs::read_to_string(cookie).expect("OWS_TOUR_COOKIE names a file");
        Some((std::env::var("OWS_TOUR").ok()?, cookie.trim().to_owned()))
    }

    /// Opens a window of `width` × `height` with what `build` makes. `look` is a palette and mode, `slack.plum:dark`.
    pub fn open<V: Render + 'static>(
        name: &str,
        look: &str,
        language: Language,
        (width, height): (f32, f32),
        build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> Self {
        // The Mac's platform exists on the main thread alone, and a test runs on another.
        #[cfg(target_os = "macos")]
        let fonts = Arc::new(gpui_platform_apple::AppleTextSystem::new());
        #[cfg(not(target_os = "macos"))]
        let fonts = gpui_platform::current_platform(true).text_system();
        let mut cx = gpui::HeadlessAppContext::with_platform(
            fonts,
            Arc::new(Assets),
            gpui_platform::current_headless_renderer,
        );
        cx.allow_parking();
        cx.update(|cx| {
            gpui_component::init(cx);
            speak(language, cx);
            Look::parse(look).expect("a palette and a mode").apply(cx);
        });
        let window = cx
            .open_window(size(px(width), px(height)), |window, cx| {
                window.activate_window();
                let view = build(window, cx);
                gpui::AppContext::new(cx, |cx| Root::new(view, window, cx))
            })
            .expect("a window without a screen")
            .into();
        cx.simulate_window_scale_factor_change(window, 2.);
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
        let mut tour = Self {
            cx,
            window,
            folder,
            prefix: format!("{name}-{}-{tag}", look.replace([':', '.'], "-")),
            held: None,
        };
        tour.settle();
        tour
    }

    /// Goes on in another window of the client, counted from 0 in the order they were opened. What is clicked, typed
    /// and pictured is there from now on.
    pub fn turn_to(&mut self, window: usize) {
        let window = self.until("the window", |cx| cx.windows().get(window).copied());
        if window != self.window {
            self.window = window;
            self.cx.simulate_window_scale_factor_change(window, 2.);
        }
        self.settle();
    }

    pub fn update<R>(&mut self, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let answer = self
            .cx
            .update_window(self.window, |_, window, cx| act(window, cx))
            .expect("the window is open");
        self.settle();
        answer
    }

    /// Makes the window another size, as a person who drags its corner.
    pub fn resize(&mut self, width: f32, height: f32) {
        self.update(|window, _| window.resize(size(px(width), px(height))));
        // A window without a screen says that it changed only together with its scale.
        self.cx.simulate_window_scale_factor_change(self.window, 2.);
        self.settle();
    }

    /// Lets what is under way come to an end, for a moment, and draws.
    fn settle(&mut self) {
        self.cx.advance_clock(Duration::from_millis(40));
        self.cx.run_until_parked();
        Stands::begin_drawing();
        // What was clicked last may have closed the window: the tour turns to another one then.
        let _ = self
            .cx
            .update_window(self.window, |_, window, cx| window.draw(cx).clear(cx));
        self.cx.run_until_parked();
    }

    /// Passes time as it is, for the server and for whatever the client waits with a clock for.
    pub fn pass(&mut self, time: Duration) {
        let until = Instant::now() + time;
        while Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
            self.settle();
        }
    }

    /// Works on until `done` answers something.
    pub fn until<T>(&mut self, what: &str, mut done: impl FnMut(&mut App) -> Option<T>) -> T {
        let until = Instant::now() + PATIENCE;
        loop {
            let answer = self.cx.update(&mut done);
            self.settle();
            if let Some(answer) = answer {
                return answer;
            }
            if Instant::now() > until {
                self.picture("lost");
                panic!("{what} did not come; there are {:?}", self.names());
            }
            self.pass(Duration::from_millis(60));
        }
    }

    pub fn sees(&self, name: &str) -> bool {
        self.place(name).is_some()
    }
    /// The first name on the screen, from the top, that begins like this: for what is named by an id of the server's.
    pub fn first(&self, begins: &str) -> Option<String> {
        let drawn = DRAWN.with_borrow(|drawn| *drawn);
        STANDS.with_borrow(|stands| {
            let stands = stands.iter().filter(|(_, (_, at))| *at == drawn);
            let mut fits: Vec<_> = stands
                .filter(|(name, _)| name.starts_with(begins))
                .collect();
            fits.sort_by_key(|(_, (bounds, _))| bounds.origin.y);
            fits.first().map(|(name, _)| name.to_string())
        })
    }
    fn place(&self, name: &str) -> Option<Bounds<Pixels>> {
        Stands::place(name)
    }
    pub fn names(&self) -> Vec<String> {
        Stands::names()
    }

    /// Waits until something is on the screen.
    pub fn wait(&mut self, name: &str) -> Bounds<Pixels> {
        let until = Instant::now() + PATIENCE;
        loop {
            if let Some(place) = self.place(name) {
                return place;
            }
            if Instant::now() > until {
                self.picture("lost");
                panic!("{name} is not on the screen; there are {:?}", self.names());
            }
            self.pass(Duration::from_millis(60));
        }
    }
    pub fn wait_gone(&mut self, name: &str) {
        let until = Instant::now() + PATIENCE;
        while self.sees(name) {
            if Instant::now() > until {
                self.picture("lost");
                panic!("{name} is still on the screen");
            }
            self.pass(Duration::from_millis(60));
        }
    }

    fn send(&mut self, event: PlatformInput) {
        self.update(|window, cx| {
            window.dispatch_event(event, cx);
        });
    }
    fn move_to(&mut self, position: Point<Pixels>, pressed_button: Option<MouseButton>) {
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position,
            modifiers: Modifiers::default(),
            pressed_button,
        }));
    }
    fn press(&mut self, at: Point<Pixels>, button: MouseButton) {
        self.press_with(at, button, Modifiers::default(), 1);
    }
    fn press_with(
        &mut self,
        position: Point<Pixels>,
        button: MouseButton,
        modifiers: Modifiers,
        click_count: usize,
    ) {
        self.move_to(position, None);
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            position,
            button,
            modifiers,
            click_count,
            first_mouse: false,
        }));
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            position,
            button,
            modifiers,
            click_count,
        }));
    }
    /// Where something stands once it no longer moves: a dialog slides into its place, and a click would miss it.
    fn steady(&mut self, name: &str) -> Bounds<Pixels> {
        let mut at = self.wait(name);
        for _ in 0..20 {
            self.pass(Duration::from_millis(30));
            let now = self.wait(name);
            if now == at {
                break;
            }
            at = now;
        }
        at
    }
    pub fn click(&mut self, name: &str) {
        let at = self.steady(name).center();
        self.press(at, MouseButton::Left);
    }
    /// Clicks a place within something, such as a time in a day.
    pub fn click_at(&mut self, at: Point<Pixels>) {
        self.press(at, MouseButton::Left);
    }
    pub fn right_click(&mut self, name: &str) {
        let at = self.steady(name).center();
        self.press(at, MouseButton::Right);
    }
    /// Clicks with keys held, such as `Modifiers::shift()` for a range or `Modifiers::secondary_key()` for one more.
    pub fn click_with(&mut self, name: &str, modifiers: Modifiers) {
        let at = self.wait(name).center();
        self.press_with(at, MouseButton::Left, modifiers, 1);
    }
    pub fn double_click(&mut self, name: &str) {
        let at = self.wait(name).center();
        self.press(at, MouseButton::Left);
        self.press_with(at, MouseButton::Left, Modifiers::default(), 2);
    }
    /// Drags one element onto another. `on_the_way` sees the screen before it is let go.
    pub fn drag(&mut self, name: &str, onto: &str, on_the_way: impl FnOnce(&mut Self)) {
        let from = self.wait(name).center();
        let to = self.wait(onto).center();
        self.drag_between(from, to, on_the_way);
    }
    /// Drags from one place to another, where a place is not all of an element: from a time to a time.
    pub fn drag_between(
        &mut self,
        from: Point<Pixels>,
        to: Point<Pixels>,
        on_the_way: impl FnOnce(&mut Self),
    ) {
        self.move_to(from, None);
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            position: from,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }));
        for step in 1..=4 {
            let part = step as f32 / 4.;
            let position = point(
                from.x + (to.x - from.x) * part,
                from.y + (to.y - from.y) * part,
            );
            self.move_to(position, Some(MouseButton::Left));
        }
        on_the_way(self);
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            position: to,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count: 1,
        }));
    }
    /// Drops files of the computer onto an element, as from its file manager.
    pub fn drop_files(
        &mut self,
        paths: Vec<PathBuf>,
        onto: &str,
        on_the_way: impl FnOnce(&mut Self),
    ) {
        let position = self.wait(onto).center();
        let paths = ExternalPaths(paths.into());
        self.send(PlatformInput::FileDrop(FileDropEvent::Entered {
            position,
            paths,
        }));
        self.send(PlatformInput::FileDrop(FileDropEvent::Pending { position }));
        on_the_way(self);
        self.send(PlatformInput::FileDrop(FileDropEvent::Submit { position }));
    }
    pub fn hover(&mut self, name: &str) {
        let at = self.wait(name).center();
        self.move_to(at, None);
    }
    /// Scrolls the page something is on until it stands well within the window, or the page goes no further.
    pub fn bring(&mut self, name: &str) {
        let size = self.update(|window, _| window.viewport_size());
        let height = size.height;
        let moment = Duration::from_millis(60);
        // It may still be on its way. A long list draws only what is near: that is looked through, up and then down.
        for _ in 0..20 {
            if self.sees(name) {
                break;
            }
            self.pass(moment);
        }
        for step in 0..100 {
            if self.sees(name) {
                break;
            }
            let down = px(if step < 20 { 400. } else { -400. });
            self.send(PlatformInput::Scroll(ScrollEvent {
                position: point(size.width * 0.6, height / 2.),
                delta: ScrollDelta::Pixels(point(px(0.), down)),
                ..Default::default()
            }));
            self.pass(moment);
        }
        let mut before = None;
        loop {
            let at = self.wait(name).center();
            let down = if at.y > height - px(90.) {
                px(240.)
            } else if at.y < px(110.) {
                px(-240.)
            } else {
                return;
            };
            if before.replace(at) == Some(at) {
                return;
            }
            self.send(PlatformInput::Scroll(ScrollEvent {
                position: point(at.x, height / 2.),
                delta: ScrollDelta::Pixels(point(px(0.), -down)),
                ..Default::default()
            }));
            self.pass(Duration::from_millis(40));
        }
    }
    pub fn scroll(&mut self, name: &str, down: f32) {
        let position = self.wait(name).center();
        self.send(PlatformInput::Scroll(ScrollEvent {
            position,
            delta: ScrollDelta::Pixels(point(px(0.), px(-down))),
            ..Default::default()
        }));
    }

    /// Presses the mouse on something and moves it a little, as the beginning of a drag.
    pub fn take_up(&mut self, name: &str) {
        let at = self.steady(name).center();
        self.held = Some(at);
        self.send(PlatformInput::MouseDown(MouseDownEvent {
            position: at,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count: 1,
            first_mouse: false,
        }));
        self.carry_by(0., 4.);
    }
    /// Moves what was taken up.
    pub fn carry_by(&mut self, right: f32, down: f32) {
        let held = self.held.expect("something was taken up");
        self.carry(held + point(px(right), px(down)));
    }
    /// Moves what was taken up onto something, which may only be there while one drags.
    pub fn carry_to(&mut self, name: &str) {
        let at = self.steady(name).center();
        self.carry(at);
    }
    fn carry(&mut self, to: Point<Pixels>) {
        self.held = Some(to);
        self.send(PlatformInput::MouseMove(MouseMoveEvent {
            position: to,
            modifiers: Modifiers::default(),
            pressed_button: Some(MouseButton::Left),
        }));
        self.pass(Duration::from_millis(60));
    }
    pub fn let_go(&mut self) {
        let at = self.held.take().expect("something was taken up");
        self.send(PlatformInput::MouseUp(MouseUpEvent {
            position: at,
            button: MouseButton::Left,
            modifiers: Modifiers::default(),
            click_count: 1,
        }));
    }

    /// Says what the person answers when they are asked for files next, or for the place to save one.
    pub fn answer(&mut self, paths: impl IntoIterator<Item = PathBuf>) {
        ANSWERS.with_borrow_mut(|answers| answers.push_back(paths.into_iter().collect()));
    }
    /// What was handed to the browser since the last time this was asked.
    pub fn opened(&mut self) -> Vec<String> {
        OPENED.take()
    }
    /// Types into whatever has the focus.
    pub fn write(&mut self, text: &str) {
        for letter in text.chars() {
            let keystroke = Keystroke {
                modifiers: Modifiers::default(),
                key: if letter == ' ' {
                    "space".into()
                } else {
                    letter.to_string()
                },
                key_char: Some(letter.to_string()),
            };
            self.cx
                .update_window(self.window, |_, window, cx| {
                    window.dispatch_keystroke(keystroke, cx);
                })
                .expect("the window is open");
        }
        self.settle();
    }
    /// Presses keys as the platform names them: `enter`, `escape`, `secondary-k`.
    pub fn keys(&mut self, keys: &str) {
        let os = self.cx.update(|cx| cx.platform_info().os);
        for key in keys.split(' ') {
            let keystroke = Keystroke::parse_with_os(key, os).expect("a key");
            self.update(|window, cx| {
                window.dispatch_keystroke(keystroke.clone(), cx);
                window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
            });
        }
    }

    /// Takes a picture, once pictures and answers that are on their way had a moment to arrive.
    pub fn shot(&mut self, name: &str) {
        self.pass(Duration::from_millis(700));
        self.picture(name);
    }
    fn picture(&mut self, name: &str) {
        let file = self.folder.join(format!("{}-{name}.png", self.prefix));
        let picture = self.cx.capture_screenshot(self.window).expect("a picture");
        picture.save(&file).expect("the directory takes pictures");
        println!("{}", file.display());
    }
}
