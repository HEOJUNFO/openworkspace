//! The parts every app is drawn with. They follow the client's one arrangement: a list on the left in the palette's
//! own color, and the content on the right. What `gpui-component` has is used as it is; these are what it has not.

use crate::{look::Paints, picture::picture, workspace::Words};
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Div, ElementId, FontWeight, Hsla, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, Role, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Icon, Sizable, WindowExt,
    button::{Button, ButtonCustomVariant, ButtonVariants},
    input::{Input, Textarea},
    menu::PopupMenuItem,
    notification::Notification,
    scroll::ScrollableElement,
    skeleton::Skeleton,
    spinner::Spinner,
};
use ows_client::CallError;
use std::rc::Rc;

/// An icon of `icons/`, by its name.
pub fn symbol(name: &str) -> Icon {
    Icon::empty().path(format!("symbols/{name}.svg"))
}

/// A name by which the tour finds an element, and clicks it. A person sees nothing of it.
pub trait Named: Sized {
    fn named(self, name: impl Into<String>) -> Self;
}
impl<E: ParentElement> Named for E {
    #[cfg(not(feature = "testing"))]
    fn named(self, _: impl Into<String>) -> Self {
        self
    }
    #[cfg(feature = "testing")]
    fn named(self, name: impl Into<String>) -> Self {
        let name = name.into();
        self.child(
            gpui::canvas(
                move |bounds, window, _| crate::tour::stands(name, bounds, window),
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
    }
}

/// A field that cannot be written in now. The components fill it with the color of its line, too dark to read what it
/// holds, so it is `field.off(…, cx)` and not `field.disabled(…)`.
pub trait Off: Styled {
    fn off(self, off: bool, cx: &App) -> Self;
}
macro_rules! off {
    ($field:ty) => {
        impl Off for $field {
            fn off(self, off: bool, cx: &App) -> Self {
                let field = self.disabled(off);
                if off {
                    field.bg(cx.paint().surface_container)
                } else {
                    field
                }
            }
        }
    };
}
off!(Input);
off!(Textarea);

pub fn row() -> Div {
    div().flex().flex_row().items_center()
}
pub fn column() -> Div {
    div().flex().flex_col()
}

/// A button that is only an icon: its label is read aloud and shown on hover.
pub fn icon_button(id: impl Into<ElementId>, icon: &str, label: impl Into<SharedString>) -> Button {
    let label = label.into();
    Button::new(id)
        .ghost()
        .compact()
        .icon(symbol(icon).size(px(20.)))
        .accessibility_label(label.clone())
        .tooltip(label)
}

/// The same on the bar over the window, in its colors.
pub fn bar_button(
    id: impl Into<ElementId>,
    icon: &str,
    label: impl Into<SharedString>,
    cx: &App,
) -> Button {
    let on = cx.paint().on_chrome;
    icon_button(id, icon, label).custom(
        ButtonCustomVariant::new(cx)
            .foreground(on)
            .hover(on.opacity(0.14))
            .active(on.opacity(0.24)),
    )
}

/// The same in the list on the left, in its colors.
pub fn side_button(
    id: impl Into<ElementId>,
    icon: &str,
    label: impl Into<SharedString>,
    cx: &App,
) -> Button {
    side_row_button(id, icon, label, false, cx)
}

/// The same in a row of that list, which has colors of its own while it is open.
pub fn side_row_button(
    id: impl Into<ElementId>,
    icon: &str,
    label: impl Into<SharedString>,
    open: bool,
    cx: &App,
) -> Button {
    let paint = cx.paint();
    let on = if open {
        paint.on_chrome_selected
    } else {
        paint.on_chrome_container
    };
    icon_button(id, icon, label).custom(
        ButtonCustomVariant::new(cx)
            .foreground(on)
            .hover(on.opacity(0.14))
            .active(on.opacity(0.24)),
    )
}

/// The list on the left of an app.
pub fn side(cx: &App) -> Div {
    let paint = cx.paint();
    column()
        .w(px(272.))
        .flex_none()
        .h_full()
        .bg(paint.chrome_container)
        .text_color(paint.on_chrome_container)
}
pub fn side_head(title: impl Into<SharedString>, actions: impl IntoElement) -> Div {
    row()
        .justify_between()
        .h(px(52.))
        .flex_none()
        .pl(px(16.))
        .pr(px(8.))
        .child(
            div()
                .text_size(px(17.))
                .font_weight(FontWeight::BOLD)
                .child(title.into()),
        )
        .child(actions)
}
pub fn side_section(title: impl Into<SharedString>) -> Div {
    div()
        .px(px(16.))
        .pt(px(14.))
        .pb(px(4.))
        .text_size(px(12.))
        .opacity(0.8)
        .child(title.into())
}
/// An entry of the list. It is a button to a screen reader, and shows whether it is the one that is open.
pub fn side_row(id: impl Into<ElementId>, open: bool, cx: &App) -> Stateful<Div> {
    let paint = cx.paint();
    row()
        .id(id)
        .role(Role::Button)
        .relative()
        .gap(px(8.))
        .mx(px(8.))
        .px(px(8.))
        .min_h(px(32.))
        .rounded(px(6.))
        .cursor_pointer()
        .map(|row| {
            if open {
                row.bg(paint.chrome_selected)
                    .text_color(paint.on_chrome_selected)
            } else {
                row.hover(|row| row.bg(paint.chrome_hover))
            }
        })
}

/// The head of the content: what is open, and what can be done with it.
pub fn main_head(cx: &App) -> Div {
    row()
        .h(px(52.))
        .flex_none()
        .px(px(16.))
        .gap(px(8.))
        .border_b_1()
        .border_color(cx.paint().outline_variant)
}
pub fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(16.))
        .font_weight(FontWeight::BOLD)
        .min_w_0()
        .truncate()
        .child(text.into())
}
/// Words that stand behind others.
pub fn quiet(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_size(px(12.))
        .text_color(cx.paint().on_surface_variant)
        .child(text.into())
}

/// How many wait. Nothing where none does.
pub fn count(count: usize, cx: &App) -> Option<Div> {
    let paint = cx.paint();
    (count > 0).then(|| {
        row()
            .justify_center()
            .flex_none()
            .h(px(18.))
            .min_w(px(18.))
            .px(px(5.))
            .rounded_full()
            .bg(paint.error)
            .text_color(paint.surface)
            .text_size(px(11.))
            .font_weight(FontWeight::BOLD)
            .child(if count > 99 {
                "99+".to_owned()
            } else {
                count.to_string()
            })
    })
}

/// A word on a colored ground, such as a state.
pub fn chip(text: impl Into<SharedString>, ground: Hsla, ink: Hsla) -> Div {
    row()
        .flex_none()
        .h(px(20.))
        .px(px(8.))
        .rounded(px(5.))
        .bg(ground)
        .text_color(ink)
        .text_size(px(12.))
        .child(text.into())
}

pub fn card(cx: &App) -> Div {
    let paint = cx.paint();
    column()
        .bg(paint.surface)
        .border_1()
        .border_color(paint.outline_variant)
        .rounded(px(8.))
}

/// A person's picture, or the first letter of their name on a color of theirs.
#[derive(IntoElement)]
pub struct Avatar {
    name: SharedString,
    picture: Option<String>,
    size: f32,
    round: bool,
}
pub fn avatar(
    name: impl Into<SharedString>,
    picture: Option<impl Into<String>>,
    size: f32,
) -> Avatar {
    Avatar {
        name: name.into(),
        picture: picture.map(Into::into),
        size,
        round: true,
    }
}
impl Avatar {
    /// For what is no person: an organization, a space, an app.
    pub fn square(mut self) -> Self {
        self.round = false;
        self
    }
}
impl RenderOnce for Avatar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = px(self.size);
        let round = if self.round {
            size / 2.
        } else {
            px(self.size / 5.)
        };
        let shown = self.picture.and_then(|path| picture(&path, window, cx));
        let hue = self.name.bytes().fold(7u32, |hue, byte| {
            hue.wrapping_mul(31).wrapping_add(byte.into())
        }) % 360;
        let ground = gpui::hsla(hue as f32 / 360., 0.42, 0.42, 1.);
        let letter = self.name.chars().find(|letter| letter.is_alphanumeric());
        div()
            .size(size)
            .flex_none()
            .rounded(round)
            .overflow_hidden()
            .map(|frame| match shown {
                Some(picture) => frame.child(picture.size_full().rounded(round)),
                None => frame
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(ground)
                    .text_color(gpui::white())
                    .text_size(size * 0.45)
                    .font_weight(FontWeight::MEDIUM)
                    .child(letter.unwrap_or('?').to_uppercase().to_string()),
            })
    }
}

/// Nothing is here, and why, or what to do about it.
pub fn empty(
    icon: &str,
    title: impl Into<SharedString>,
    lead: Option<SharedString>,
    cx: &App,
) -> Div {
    let paint = cx.paint();
    column()
        .size_full()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .p(px(24.))
        .text_center()
        .child(
            row()
                .justify_center()
                .size(px(72.))
                .rounded_full()
                .bg(paint.surface_container)
                .child(
                    symbol(icon)
                        .size(px(34.))
                        .text_color(paint.on_surface_variant),
                ),
        )
        .child(
            div()
                .pt(px(4.))
                .text_size(px(16.))
                .font_weight(FontWeight::MEDIUM)
                .child(title.into()),
        )
        .when_some(lead, |empty, lead| {
            empty.child(
                div()
                    .max_w(px(420.))
                    .text_color(paint.on_surface_variant)
                    .child(lead),
            )
        })
}

/// What could not be read, and a way to try again.
pub fn failed(
    error: &CallError,
    retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let icon = if *error == CallError::Offline {
        "cloud_off"
    } else {
        "error"
    };
    empty(icon, cx.problem(error), None, cx).child(
        Button::new("retry")
            .label(cx.text("ui.retry"))
            .on_click(retry)
            .named("retry"),
    )
}

/// The place of what is being read.
pub fn waiting(_: &App) -> Div {
    column()
        .relative()
        .size_full()
        .items_center()
        .justify_center()
        .child(Spinner::new().large())
        .named("waiting")
}
/// Rows that stand in for a list while it is read.
pub fn waiting_rows(rows: usize) -> Div {
    column()
        .relative()
        .w_full()
        .gap(px(14.))
        .p(px(16.))
        .children((0..rows).map(|at| {
            row()
                .gap(px(10.))
                .child(
                    div()
                        .flex_none()
                        .child(Skeleton::new().size(px(32.)).rounded_full())
                        .named("waiting"),
                )
                .child(
                    Skeleton::new()
                        .h(px(14.))
                        .w(px([180., 130., 160., 110.][at % 4]))
                        .rounded(px(4.)),
                )
        }))
        .named("waiting")
}

/// An entry of a menu, with an icon and a name the tour finds. An empty icon leaves its place free, for the entries
/// beside the one that is ticked.
pub fn menu_item(
    name: impl Into<SharedString>,
    icon: &'static str,
    label: impl Into<SharedString>,
) -> PopupMenuItem {
    let (name, label) = (name.into(), label.into());
    let read = label.clone();
    PopupMenuItem::element(move |_, _| {
        row()
            .relative()
            .gap(px(10.))
            .child(
                div()
                    .size(px(18.))
                    .children((!icon.is_empty()).then(|| symbol(icon).size(px(18.)))),
            )
            .child(label.clone())
            .named(name.clone())
    })
    .accessibility_label(read)
}

/// Says that something was done. The same words again take the place of those that are there, as one setting after
/// another says that it is saved.
pub fn toast(text: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
    struct Done;
    let text = text.into();
    let note = Notification::success(text.clone()).id1::<Done>(text);
    window.push_notification(note, cx);
}
/// Says that something was done, with a button that takes it back or leads on. It goes by itself after a while, and
/// when the next one comes: only what was done last is taken back.
pub fn toast_with(
    text: impl Into<SharedString>,
    action: impl Into<SharedString>,
    then: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let (action, then) = (action.into(), Rc::new(then));
    struct Last;
    let note = Notification::success(text.into())
        .id::<Last>()
        .action(move |_, _, cx| {
            let then = then.clone();
            Button::new("toast-action")
                .small()
                .label(action.clone())
                .on_click(cx.listener(move |note, _, window, cx| {
                    note.dismiss(window, cx);
                    then(window, cx);
                }))
                .named("toast-action")
        })
        .autohide(true);
    window.push_notification(note, cx);
}
/// Says why something is not done as it was asked.
pub fn toast_note(text: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
    window.push_notification(Notification::warning(text.into()), cx);
}
/// Says that something did not work, and why. The same problem again takes the place of the one that is there.
pub fn toast_problem(error: &CallError, window: &mut Window, cx: &mut App) {
    struct Problem;
    let text = cx.problem(error);
    let note = Notification::error(text.clone()).id1::<Problem>(text);
    window.push_notification(note, cx);
}

/// Asks before something that cannot be taken back, or reaches others. `danger` is for what destroys: then Enter does
/// not agree.
pub fn confirm(
    title: impl Into<SharedString>,
    lead: impl Into<SharedString>,
    action: impl Into<SharedString>,
    danger: bool,
    then: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let lead = lead.into();
    let then = std::rc::Rc::new(then);
    let ask = Ask {
        title: title.into(),
        action: action.into(),
        width: 440.,
        danger,
        careful: false,
        closes: false,
        unsaved: None,
        ready: None,
    };
    ask.open(
        move |_, _| div().child(lead.clone()).into_any_element(),
        move |window, cx| {
            // The dialog gives the focus back as it closes. What follows comes after it, and may put it elsewhere.
            let then = then.clone();
            window.defer(cx, move |window, cx| then(window, cx));
            true
        },
        window,
        cx,
    );
}

/// A dialog that asks for something: a title, what is asked, and a button that does it beside Cancel. Enter does it
/// too. The tour finds the buttons as `confirm` and `cancel`.
pub struct Ask {
    pub title: SharedString,
    pub action: SharedString,
    pub width: f32,
    /// What it does destroys something.
    pub danger: bool,
    /// What it does reaches others, such as a decision: it waits for a click, as what destroys does.
    pub careful: bool,
    /// Its only button closes it.
    pub closes: bool,
    /// Whether something written would be lost if it closed now.
    pub unsaved: Option<Unsaved>,
    /// Whether there is something to do yet. Until then the button waits.
    pub ready: Option<Ready>,
}
pub type Unsaved = Rc<dyn Fn(&App) -> bool>;
pub type Ready = Rc<dyn Fn(&App) -> bool>;
impl Ask {
    pub fn new(title: impl Into<SharedString>, action: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            action: action.into(),
            width: 480.,
            danger: false,
            careful: false,
            closes: false,
            unsaved: None,
            ready: None,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
    /// For what reaches others: Enter does not do it, and Cancel has the focus.
    pub fn careful(mut self) -> Self {
        self.careful = true;
        self
    }

    /// For what only shows something, or where each change holds at once: there is nothing to cancel.
    pub fn closes(mut self) -> Self {
        self.closes = true;
        self
    }

    /// For a longer form: closing it asks first where `unsaved` says that something written would be lost.
    pub fn guard(mut self, unsaved: impl Fn(&App) -> bool + 'static) -> Self {
        self.unsaved = Some(Rc::new(unsaved));
        self
    }
    /// For what has to be found out or written first: until `ready` says so, the button cannot be pressed.
    pub fn ready(mut self, ready: impl Fn(&App) -> bool + 'static) -> Self {
        self.ready = Some(Rc::new(ready));
        self
    }
    /// Whether the dialog may close now. Where something would be lost it stays, and the question lies over it.
    fn leave(unsaved: Option<&Unsaved>, window: &mut Window, cx: &mut App) -> bool {
        if !unsaved.is_some_and(|unsaved| unsaved(cx)) {
            return true;
        }
        confirm(
            cx.text("ui.discard.title"),
            cx.text("ui.discard.lead"),
            cx.text("ui.discard"),
            true,
            |window, cx| window.close_dialog(cx),
            window,
            cx,
        );
        false
    }

    /// `body` draws what is asked, usually a view with fields. `then` answers whether the dialog may close.
    pub fn open(
        self,
        body: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
        then: impl Fn(&mut Window, &mut App) -> bool + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        let cancel = cx.text("ui.cancel");
        let then = Rc::new(then);
        window.open_dialog(cx, move |dialog, window, cx| {
            let (entered, clicked) = (then.clone(), then.clone());
            let (left, escaped) = (self.unsaved.clone(), self.unsaved.clone());
            let ready = self.ready.as_ref().is_none_or(|ready| ready(cx));
            let agree = Button::new("confirm")
                .label(self.action.clone())
                .disabled(!ready);
            let agree = if self.danger {
                agree.danger()
            } else {
                agree.primary()
            };
            let waits = self.danger || self.careful;
            // The first in the order of Tab has the focus: the action, unless it destroys.
            let cancel = (!self.closes).then(|| {
                Button::new("cancel")
                    .tab_index(if waits { 0 } else { 1 })
                    .label(cancel.clone())
                    .on_click(move |_, window, cx| {
                        if Self::leave(left.as_ref(), window, cx) {
                            window.close_dialog(cx);
                        }
                    })
                    .named("cancel")
            });
            dialog
                .w(px(self.width))
                .title(self.title.clone())
                .child(body(window, cx))
                .footer(
                    row()
                        .w_full()
                        .justify_end()
                        .gap(px(8.))
                        .children(cancel)
                        .child(agree.named("confirm").on_click(move |_, window, cx| {
                            if clicked(window, cx) {
                                window.close_dialog(cx);
                            }
                        })),
                )
                .on_cancel(move |_, window, cx| Self::leave(escaped.as_ref(), window, cx))
                .on_ok(move |_, window, cx| ready && !waits && entered(window, cx))
        });
    }
}

/// A line of a form or of details: what it is, and what it holds.
pub fn field(label: impl Into<SharedString>, value: impl IntoElement, cx: &App) -> Div {
    column().gap(px(4.)).child(quiet(label, cx)).child(value)
}

/// A part of a page: what it is, what it means, and what it holds.
pub fn part(
    title: impl Into<SharedString>,
    lead: Option<SharedString>,
    body: impl IntoElement,
    cx: &App,
) -> Div {
    let paint = cx.paint();
    column()
        .gap(px(14.))
        .p(px(18.))
        .border_1()
        .border_color(paint.outline_variant)
        .rounded(px(10.))
        .child(
            column()
                .gap(px(4.))
                .child(div().font_weight(FontWeight::BOLD).child(title.into()))
                .children(lead.map(|lead| quiet(lead, cx))),
        )
        .child(body)
}

/// For what acts on a click and is no button, such as a line of a list: Tab reaches it, Enter and Space do what a click
/// does, and whoever comes by the keyboard sees a ring where they are.
pub trait Pressed: StatefulInteractiveElement + Styled {
    fn pressed(self, ring: Hsla) -> Self {
        let ring = BoxShadow::new(px(0.), px(0.), ring)
            .spread_radius(px(2.))
            .inset();
        self.cursor_pointer()
            .tab_index(0)
            .focus_visible(|line| line.shadow(vec![ring]))
    }
}
impl<E: StatefulInteractiveElement + Styled> Pressed for E {}

/// A small control that begins a line, such as a tick: named where it stands, and not over the whole line.
pub fn pointed(control: impl IntoElement, name: impl Into<String>) -> Div {
    row().child(div().relative().child(control).named(name))
}

/// The part of a pane that scrolls, with its content in the middle and no wider than `width`. Under the last line
/// stays room, so that a message in the corner never lies over its buttons.
pub fn pane(name: impl Into<String>, width: f32, content: Div) -> Div {
    div()
        .relative()
        .flex_1()
        .min_h_0()
        .child(
            div().size_full().overflow_y_scrollbar().child(
                content
                    .w_full()
                    .max_w(px(width))
                    .mx_auto()
                    .p(px(20.))
                    .pb(px(88.)),
            ),
        )
        .named(name)
}

/// A strip above the content that says something about all of it.
pub fn banner(icon: &str, text: impl Into<SharedString>, cx: &App) -> Div {
    let paint = cx.paint();
    row()
        .flex_none()
        .gap(px(8.))
        .px(px(16.))
        .py(px(8.))
        .bg(paint.warning_container)
        .text_color(paint.on_warning_container)
        .child(symbol(icon).size(px(18.)))
        .child(div().min_w_0().child(text.into()))
}

/// A list of anything, for `children`.
pub type Parts = Vec<AnyElement>;
