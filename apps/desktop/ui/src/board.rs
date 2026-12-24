//! A page that is read whole and drawn from what was read: the wait, the failure with a way to try again, what is read
//! again when something changed, tabs, a pane with details beside it, and what is done from it. An app says what is
//! read and how it is drawn ([`Sheet`]).

use crate::{
    form::{self, Form, Given},
    look::Paints,
    parts::{
        Ask, Named, Parts, column, confirm, failed, heading, icon_button, main_head, quiet, row,
        toast, toast_problem, waiting,
    },
    route::Route,
    workspace::{Calls, Loaded, Page, Words},
};
use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement, KeyDownEvent,
    Render, Role, SharedString, Subscription, WeakEntity, Window, div, prelude::*, px,
};
use gpui_component::scroll::ScrollableElement;
use ows_client::{Api, api::Answer};
use std::rc::Rc;

/// How something is read, off the main thread.
pub type Reading<T> = Box<dyn FnOnce(&Api) -> Answer<T> + Send>;
pub fn reading<T>(read: impl FnOnce(&Api) -> Answer<T> + Send + 'static) -> Reading<T> {
    Box::new(read)
}
/// For a page whose parts read for themselves.
pub fn nothing() -> Reading<()> {
    reading(|_| Ok(()))
}

/// What a page shows under its head.
pub enum Body {
    /// Parts under each other, that are scrolled together.
    Parts(Parts),
    /// Something that fills the room and scrolls itself, such as a list.
    Whole(AnyElement),
}

/// What a page is: what it reads, and how that is drawn.
pub trait Sheet: Sized + 'static {
    type Read: Send + 'static;

    /// The beginnings of the events after which it is read again.
    const FOLLOWS: &'static [&'static str] = &[];

    /// `at` is the place in the page: its tab, or whatever its address names.
    fn read(&self, at: &Route, cx: &App) -> Reading<Self::Read>;
    fn title(&self, read: Option<&Self::Read>, cx: &App) -> SharedString;
    /// A word on what the page is for.
    fn lead(&self, _cx: &App) -> Option<SharedString> {
        None
    }
    /// The tabs: the part of the address, and the id of the name.
    fn tabs(&self, _read: &Self::Read) -> Vec<(&'static str, &'static str)> {
        vec![]
    }
    /// The tab that an address is in. A page whose addresses begin with something else than the tab says which.
    fn tab_of<'a>(&self, at: &'a Route) -> &'a str {
        at.part(0).unwrap_or_default()
    }
    /// What can be done with all of it, at the right of the head.
    fn actions(_board: &Board<Self>, _read: &Self::Read, _cx: &mut Context<Board<Self>>) -> Parts {
        vec![]
    }
    fn draw(
        board: &Board<Self>,
        read: &Self::Read,
        window: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body;
    /// The page is asked for another place in it. What it shows is read again after this.
    fn went(_board: &mut Board<Self>, _window: &mut Window, _cx: &mut Context<Board<Self>>) {}
    /// Something was changed: what reads for itself reads again.
    fn again(&mut self, _cx: &mut Context<Board<Self>>) {}
    /// How wide the parts grow.
    fn width(&self) -> f32 {
        920.
    }
}

type Closed = Rc<dyn Fn(&mut Window, &mut App)>;
type Changed = Rc<dyn Fn(&mut App)>;

pub struct Board<S: Sheet> {
    pub sheet: S,
    pub read: Loaded<S::Read>,
    pub at: Route,
    pub busy: bool,
    beside: Option<(String, AnyView)>,
    /// Takes the keys when a page opens beside, so that Escape closes it.
    focus: FocusHandle,
    /// Set where it stands beside another page: what closes it, and who hears that something changed.
    closed: Option<Closed>,
    changed: Option<Changed>,
    turn: usize,
    _heard: Subscription,
}

impl<S: Sheet> Board<S> {
    pub fn new(
        window: &mut Window,
        cx: &mut Context<Self>,
        make: impl FnOnce(&mut Window, &mut Context<Self>) -> S,
    ) -> Self {
        let sheet = make(window, cx);
        let mut board = Self {
            sheet,
            read: Loaded::Waiting,
            at: Route::default(),
            busy: false,
            beside: None,
            focus: cx.focus_handle(),
            closed: None,
            changed: None,
            turn: 0,
            _heard: cx.follow(S::FOLLOWS, Self::again),
        };
        board.again(cx);
        board
    }

    /// Reads again. What is shown stays until the answer is there.
    pub fn again(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        let read = self.sheet.read(&self.at, cx);
        cx.work(
            move |api| read(&api),
            move |board, answer, _| {
                if board.turn == turn {
                    board.read.take(answer);
                }
            },
        );
    }

    /// The tab that is open: the one the address names, or the first.
    pub fn tab(&self) -> &str {
        let tabs = self.read.ready().map(|read| self.sheet.tabs(read));
        let tabs = tabs.unwrap_or_default();
        let asked = self.sheet.tab_of(&self.at);
        tabs.iter()
            .find(|(tab, _)| *tab == asked)
            .or(tabs.first())
            .map_or("", |(tab, _)| tab)
    }

    /// Something was changed here: this page, its parts, and the one it stands beside are read again.
    pub fn touched(&mut self, cx: &mut Context<Self>) {
        self.again(cx);
        S::again(&mut self.sheet, cx);
        if let Some(changed) = self.changed.clone() {
            cx.defer(move |cx| changed(cx));
        }
    }

    /// Does something, says that it was done, and reads again. A refusal is said. `said` is a text's id.
    pub fn act<T: Send + 'static>(
        &mut self,
        said: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl FnOnce(&Api) -> Answer<T> + Send + 'static,
    ) {
        self.act_then(window, cx, work, move |_, _, window, cx| {
            if !said.is_empty() {
                toast(cx.text(said), window, cx);
            }
        });
    }
    /// The same, with what is done with the answer.
    pub fn act_then<T: Send + 'static>(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl FnOnce(&Api) -> Answer<T> + Send + 'static,
        then: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        self.busy = true;
        cx.notify();
        cx.work_in(
            window,
            move |api| work(&api),
            move |board, answer, window, cx| {
                board.busy = false;
                match answer {
                    Ok(answer) => then(board, answer, window, cx),
                    Err(error) => toast_problem(&error, window, cx),
                }
                board.touched(cx);
            },
        );
    }

    /// Asks first, for what cannot be taken back or reaches others.
    #[allow(clippy::too_many_arguments)]
    pub fn sure<T: Send + 'static>(
        &mut self,
        (title, lead, action): (SharedString, SharedString, SharedString),
        danger: bool,
        said: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl Fn(&Api) -> Answer<T> + Clone + Send + 'static,
    ) {
        let board = cx.entity();
        confirm(
            title,
            lead,
            action,
            danger,
            move |window, cx| {
                let work = work.clone();
                board.update(cx, |board, cx| {
                    board.act(said, window, cx, move |api| work(api))
                });
            },
            window,
            cx,
        );
    }

    /// Asks for what a form holds, sends it, says that it was done, and reads again.
    pub fn ask<T: Send + 'static>(
        &mut self,
        ask: Ask,
        form: Entity<Form>,
        said: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl Fn(&Api, &Given) -> Answer<T> + Send + Sync + 'static,
    ) {
        self.ask_then(ask, form, window, cx, work, move |_, _, window, cx| {
            if !said.is_empty() {
                toast(cx.text(said), window, cx);
            }
        });
    }
    pub fn ask_then<T: Send + 'static>(
        &mut self,
        ask: Ask,
        form: Entity<Form>,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl Fn(&Api, &Given) -> Answer<T> + Send + Sync + 'static,
        then: impl Fn(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        let board = cx.entity();
        form::ask(
            ask,
            form,
            work,
            move |answer, window, cx| {
                board.update(cx, |board, cx| {
                    then(board, answer, window, cx);
                    board.touched(cx);
                });
            },
            window,
            cx,
        );
    }

    /// Sends what a form in the page holds, where nothing is missing in it. A refusal stands under the form.
    pub fn send<T: Send + 'static>(
        &mut self,
        form: &Entity<Form>,
        window: &mut Window,
        cx: &mut Context<Self>,
        work: impl FnOnce(&Api, &Given) -> Answer<T> + Send + 'static,
        then: impl FnOnce(&mut Self, T, &mut Window, &mut Context<Self>) + 'static,
    ) {
        if form.read(cx).is_busy() {
            return;
        }
        let Some(given) = form.update(cx, |form, cx| form.given(cx)) else {
            return;
        };
        form.update(cx, |form, cx| form.begin(cx));
        let form = form.clone();
        cx.work_in(
            window,
            move |api| work(&api, &given),
            move |board, answer, window, cx| {
                let problem = answer.as_ref().err().map(|error| cx.problem(error));
                form.update(cx, |form, cx| form.refuse(problem, cx));
                if let Ok(answer) = answer {
                    then(board, answer, window, cx);
                }
                cx.notify();
            },
        );
    }

    /// Who hears when something was changed here, where the page is a part of another.
    pub fn tells<O: Sheet>(&mut self, other: WeakEntity<Board<O>>) {
        self.changed = Some(Rc::new(move |cx| {
            let _ = other.update(cx, |board, cx| board.touched(cx));
        }));
    }

    /// Opens a page with details beside this one. `name` says of what they are.
    pub fn beside<D: Sheet>(
        &mut self,
        name: impl Into<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
        make: impl FnOnce(&mut Window, &mut Context<Board<D>>) -> D,
    ) {
        let name = name.into();
        let (closing, changing) = (cx.weak_entity(), cx.weak_entity());
        let pane = cx.new(|cx| {
            let mut pane = Board::new(window, cx, make);
            pane.closed = Some(Rc::new(move |window, cx| {
                let _ = closing.update(cx, |board: &mut Self, cx| board.close(window, cx));
            }));
            pane.tells(changing);
            pane
        });
        self.beside = Some((name, pane.into()));
        window.focus(&self.focus, cx);
        cx.notify();
    }
    /// Of what details stand beside the page.
    pub fn is_beside(&self) -> Option<&str> {
        self.beside.as_ref().map(|(name, _)| name.as_str())
    }
    /// Closes what stands beside the page, or the page itself where it stands beside another.
    pub fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.beside.take().is_none()
            && let Some(closed) = self.closed.clone()
        {
            window.defer(cx, move |window, cx| closed(window, cx));
        }
        S::went(self, window, cx);
        cx.notify();
    }

    /// Goes to another place of the page.
    pub fn turn_to(&mut self, at: Route, window: &mut Window, cx: &mut Context<Self>) {
        let moved = at.path != self.at.path;
        self.at = at;
        if moved {
            self.beside = None;
        }
        S::went(self, window, cx);
        self.again(cx);
        cx.notify();
    }

    fn draw_head(&self, cx: &mut Context<Self>) -> AnyElement {
        let title = self.sheet.title(self.read.ready(), cx);
        let actions = match self.read.ready() {
            Some(read) => S::actions(self, read, cx),
            None => vec![],
        };
        let close = self.closed.is_some().then(|| {
            icon_button("close-details", "close", cx.text("ui.close"))
                .on_click(cx.listener(|board, _, window, cx| board.close(window, cx)))
                .named("close-details")
        });
        main_head(cx)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(heading(title))
                    .named("title"),
            )
            .children(actions)
            .children(close)
            .into_any_element()
    }

    fn draw_tabs(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let tabs = self.sheet.tabs(self.read.ready()?);
        if tabs.len() < 2 {
            return None;
        }
        let paint = cx.paint();
        let open = self.tab().to_owned();
        let tabs: Vec<_> = tabs
            .into_iter()
            .map(|(tab, name)| {
                let is = tab == open;
                row()
                    .id(tab)
                    .role(Role::Tab)
                    .aria_selected(is)
                    .relative()
                    .flex_none()
                    .h(px(40.))
                    .px(px(12.))
                    .cursor_pointer()
                    .border_b_2()
                    .map(|part| {
                        if is {
                            part.border_color(paint.primary).text_color(paint.primary)
                        } else {
                            part.border_color(gpui::transparent_black())
                                .text_color(paint.on_surface_variant)
                                .hover(|part| part.text_color(paint.on_surface))
                        }
                    })
                    .child(cx.text(name))
                    .on_click(cx.listener(move |board, _, window, cx| {
                        board.turn_to(Route::of([tab]), window, cx);
                    }))
                    .named(format!("tab {tab}"))
            })
            .collect();
        Some(
            row()
                .id("tabs")
                .role(Role::TabList)
                .flex_none()
                .w_full()
                .overflow_x_scroll()
                .px(px(8.))
                .border_b_1()
                .border_color(paint.outline_variant)
                .children(tabs)
                .into_any_element(),
        )
    }

    fn draw_body(&self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let read = match &self.read {
            Loaded::Ready(read) => read,
            Loaded::Waiting => return waiting(cx).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|board: &mut Self, _, _, cx| {
                    board.read = Loaded::Waiting;
                    board.again(cx);
                    cx.notify();
                });
                return failed(error, retry, cx).into_any_element();
            }
        };
        let lead = self.sheet.lead(cx).map(|lead| quiet(lead, cx));
        match S::draw(self, read, window, cx) {
            Body::Whole(whole) => column()
                .size_full()
                .children(lead.map(|lead| lead.flex_none().px(px(16.)).pt(px(10.))))
                .child(div().flex_1().min_h_0().child(whole))
                .into_any_element(),
            Body::Parts(parts) => {
                let parts = column()
                    .w_full()
                    .max_w(px(self.sheet.width()))
                    .p(px(16.))
                    .pb(px(40.))
                    .gap(px(14.))
                    .children(lead)
                    .children(parts);
                let parts = div().size_full().overflow_y_scrollbar().child(parts);
                let parts = div().relative().size_full().child(parts);
                parts.named("parts").into_any_element()
            }
        }
    }
}

impl<S: Sheet> Page for Board<S> {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        self.turn_to(route.clone(), window, cx);
    }
}

impl<S: Sheet> Render for Board<S> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let pane = self.closed.is_some();
        row()
            .items_stretch()
            .size_full()
            .track_focus(&self.focus)
            // What stands beside is the last thing that was opened: Escape closes it first.
            .on_key_down(cx.listener(|board, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" && board.beside.is_some() {
                    cx.stop_propagation();
                    board.close(window, cx);
                }
            }))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .when(pane, |page| page.bg(paint.surface))
                    .child(self.draw_head(cx))
                    .children(self.draw_tabs(cx))
                    .child(div().flex_1().min_h_0().child(self.draw_body(window, cx))),
            )
            .children(self.beside.as_ref().map(|(_, pane)| {
                div()
                    .w(px(440.))
                    .flex_none()
                    .h_full()
                    .border_l_1()
                    .border_color(paint.outline_variant)
                    .child(pane.clone())
            }))
    }
}

/// What an entry of a list does, with the page it is on: for `Records::act`.
pub fn on<S, A, F>(
    cx: &Context<Board<S>>,
    run: F,
) -> impl Fn(A, &mut Window, &mut App) + use<S, A, F> + 'static
where
    S: Sheet,
    A: 'static,
    F: Fn(&mut Board<S>, A, &mut Window, &mut Context<Board<S>>) + 'static,
{
    let board = cx.weak_entity();
    move |given, window, cx| {
        let _ = board.update(cx, |board, cx| run(board, given, window, cx));
    }
}
/// The same for one record: what opens it, or an entry of its menu that is for one alone.
pub fn on_one<S, R, F>(
    cx: &Context<Board<S>>,
    run: F,
) -> impl Fn(Vec<R>, &mut Window, &mut App) + use<S, R, F> + 'static
where
    S: Sheet,
    R: Clone + 'static,
    F: Fn(&mut Board<S>, R, &mut Window, &mut Context<Board<S>>) + 'static,
{
    on(cx, move |board, records: Vec<R>, window, cx| {
        for record in records {
            run(board, record, window, cx);
        }
    })
}

/// A button of a page: its id, which the tour clicks, and the id of its name.
pub fn press(id: &'static str, name: &str, cx: &App) -> gpui_component::button::Button {
    gpui_component::button::Button::new(id)
        .label(cx.text(name))
        .named(id)
}
/// The one that matters most.
pub fn press_first(id: &'static str, name: &str, cx: &App) -> gpui_component::button::Button {
    use gpui_component::button::ButtonVariants;
    gpui_component::button::Button::new(id)
        .primary()
        .label(cx.text(name))
        .named(id)
}

/// A list that takes the room under what stands above it.
pub fn filling(above: Parts, list: impl IntoElement) -> Body {
    // The list has its own distance from the edges.
    let above = (!above.is_empty()).then(|| {
        let above = column()
            .px(px(16.))
            .pt(px(10.))
            .gap(px(12.))
            .children(above);
        above.flex_none()
    });
    Body::Whole(
        column()
            .size_full()
            .children(above)
            .child(div().flex_1().min_h_0().child(list))
            .into_any_element(),
    )
}

/// A button of the page's head, and the one of them that matters most.
pub fn also<S: Sheet>(
    id: &'static str,
    label: &str,
    cx: &Context<Board<S>>,
    run: impl Fn(&mut Board<S>, &mut Window, &mut Context<Board<S>>) + 'static,
) -> AnyElement {
    press(id, label, cx)
        .on_click(cx.listener(move |board, _, window, cx| run(board, window, cx)))
        .into_any_element()
}
pub fn first<S: Sheet>(
    id: &'static str,
    label: &str,
    cx: &Context<Board<S>>,
    run: impl Fn(&mut Board<S>, &mut Window, &mut Context<Board<S>>) + 'static,
) -> AnyElement {
    press_first(id, label, cx)
        .on_click(cx.listener(move |board, _, window, cx| run(board, window, cx)))
        .into_any_element()
}
/// The words of a page before its parts.
pub fn lead(id: &str, cx: &App) -> AnyElement {
    quiet(cx.text(id), cx).into_any_element()
}

/// The words of a form's dialog.
pub fn asking(title: &str, action: &str, cx: &App) -> Ask {
    Ask::new(cx.text(title), cx.text(action)).width(520.)
}
/// The same for something that destroys: Enter does not agree to it.
pub fn asking_twice(title: impl Into<SharedString>, action: &str, cx: &App) -> Ask {
    let mut ask = Ask::new(title, cx.text(action)).width(520.);
    ask.danger = true;
    ask
}

/// A text with one word put in.
pub fn with(id: &str, name: &'static str, value: impl Into<String>, cx: &App) -> SharedString {
    cx.text_with(id, &[(name, value.into().into())])
}
pub fn counted(id: &str, count: usize, cx: &App) -> SharedString {
    cx.text_with(id, &[("count", count.into())])
}
