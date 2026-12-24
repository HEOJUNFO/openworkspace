//! Fields that choose something out of the workspace or the day: people, and a time.

use crate::{
    look::Paints,
    parts::{Named, column, icon_button, quiet, row, symbol},
    people::{Face, agent, person},
    texts::Language,
    when::When,
    workspace::{Calls, Words},
};
use gpui::{
    AnyElement, App, AppContext, Context, Div, Entity, EventEmitter, FocusHandle, Focusable,
    InteractiveElement, IntoElement, ParentElement, Render, Role, SharedString, Styled,
    Subscription, Window, deferred, div, prelude::*, px,
};
use gpui_component::{
    Sizable,
    button::Button,
    calendar::Date as Picked,
    date_picker::DatePickerState,
    input::{Input, InputEvent, InputState},
    menu::{DropdownMenu, PopupMenuItem},
};
use jiff::civil::{Date, Time};
use ows_api::contacts::{
    AddressbookResolve, AddressbookResolveInput, AddressbookSearch, AddressbookSearchInput,
    addressbook_search::Result as Found,
};
use std::{collections::HashMap, time::Duration};

/// The list under a field is there only while the field has the focus: whatever dialog is open is its own, and it
/// stands over that one.
const OVER_DIALOGS: usize = usize::MAX / 4;

/// A field for a date, in the person's week and language.
pub fn date_field<V>(
    date: Option<Date>,
    window: &mut Window,
    cx: &mut Context<V>,
) -> Entity<DatePickerState> {
    let first_day = cx.clock().first_day;
    let format = match cx.language() {
        Language::English => "%b %-d, %Y",
        Language::Chinese => "%Y\u{5e74}%-m\u{6708}%-d\u{65e5}",
    };
    cx.new(|cx| {
        let mut state = DatePickerState::new(window, cx)
            .first_day_of_week(first_day)
            .date_format(format);
        state.set_date(Picked::Single(date), window, cx);
        state
    })
}

/// Someone who was chosen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Someone {
    /// `person`, `group`, `agent` or `label`; `address` for an e-mail address that was typed.
    pub kind: String,
    pub id: String,
    pub name: String,
    pub email: Option<String>,
    pub picture: Option<String>,
    pub face: Option<Face>,
    pub title: Option<String>,
    /// Where they were found: `directory`, `contact` and the others `People::finds` names. Empty for who was not.
    pub source: String,
    /// The members a label of contacts stands for.
    pub members: Vec<String>,
    /// A guest of the organization. They are found in its directory like its members.
    pub guest: bool,
}
impl Someone {
    pub fn person(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            kind: "person".into(),
            id: id.into(),
            name: name.into(),
            ..Self::default()
        }
    }
    /// Whether a contact is a member who is there already. Whoever was written to is kept as a contact too, and would
    /// stand in the list twice.
    fn is_again(&self, contact: &Self) -> bool {
        let same = |address: &String| {
            let own = self.email.as_ref();
            own.is_some_and(|own| own.eq_ignore_ascii_case(address))
        };
        self.source == "directory"
            && contact.source != "directory"
            && contact.email.as_ref().is_some_and(same)
    }
    pub fn face(&self, size: f32, cx: &App) -> AnyElement {
        match self.kind.as_str() {
            "person" => person(&self.id, self.name.clone(), self.picture.clone(), size, cx)
                .into_any_element(),
            "agent" => agent(&self.id, self.name.clone(), self.face.clone(), "idle", size)
                .into_any_element(),
            kind => row()
                .justify_center()
                .size(px(size))
                .flex_none()
                .rounded_full()
                .bg(cx.paint().surface_container_high)
                .child(
                    symbol(match kind {
                        "group" => "group",
                        "label" => "label",
                        _ => "mail",
                    })
                    .size(px(size * 0.6)),
                )
                .into_any_element(),
        }
    }
}
impl From<Found> for Someone {
    fn from(found: Found) -> Self {
        Self {
            kind: found.kind,
            id: found.id,
            name: found.name,
            email: found.email,
            picture: found.picture,
            face: found.face.map(|face| Face {
                shape: face.shape,
                color: face.color,
                eyes: face.eyes,
            }),
            title: found.title,
            source: found.source,
            members: found.member_user_ids.unwrap_or_default(),
            guest: found.guest.unwrap_or(false),
        }
    }
}

/// Whether something typed is an e-mail address, alone or behind a name.
fn is_address(typed: &str) -> bool {
    let address = bare(typed);
    let mut halves = address.split('@');
    let (name, host) = (
        halves.next().unwrap_or_default(),
        halves.next().unwrap_or_default(),
    );
    halves.next().is_none()
        && !name.is_empty()
        && host.contains('.')
        && !host.starts_with('.')
        && !host.ends_with('.')
        && !address.contains([' ', '<', '>', '"'])
}
/// The address of `Ada <ada@example.com>`.
fn bare(typed: &str) -> &str {
    let inner = typed
        .trim()
        .strip_suffix('>')
        .and_then(|typed| typed.rsplit_once('<'));
    inner.map_or(typed.trim(), |(_, address)| address.trim())
}
fn typed_address(address: &str) -> Someone {
    Someone {
        kind: "address".into(),
        id: address.to_owned(),
        name: address.to_owned(),
        email: Some(address.to_owned()),
        ..Default::default()
    }
}

/// A department is two groups, with those below it and without, which the server names in English.
pub fn group_name(id: &str, name: &str, cx: &App) -> String {
    let (end, text) = match id.strip_prefix("dept-group:") {
        Some(id) if id.ends_with(":subtree") => (" and below", "ui.people.below"),
        Some(id) if id.ends_with(":direct") => (" (direct only)", "ui.people.direct"),
        _ => return name.to_owned(),
    };
    let name = name.strip_suffix(end).unwrap_or(name);
    cx.text_with(text, &[("department", name.into())])
        .to_string()
}

/// Said when who is chosen changes.
pub struct Chosen;

/// A field for people: type, and choose from who is found with the arrows and Enter, or a click.
pub struct People {
    input: Entity<InputState>,
    chosen: Vec<Someone>,
    found: Vec<Someone>,
    at: usize,
    open: bool,
    turn: usize,
    kinds: Vec<String>,
    sources: Vec<String>,
    /// The addresses behind the labels that were found.
    behind: HashMap<String, Vec<String>>,
    /// How many may be chosen.
    most: usize,
    addresses: bool,
    /// Whether it waits for something to be typed before it offers anyone.
    patient: bool,
    inline: bool,
    /// Whether guests are left out.
    members_only: bool,
    without: Vec<String>,
    _heard: Subscription,
}
impl EventEmitter<Chosen> for People {}
impl Focusable for People {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl People {
    /// Finds members of the organization. What else it finds, and how many it takes, the methods after this say.
    pub fn new(
        placeholder: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder.into()));
        let heard = cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
            InputEvent::Change => {
                // A list that is pasted, or a comma after an address, is taken at once.
                if this.addresses && this.input.read(cx).value().contains([',', ';']) {
                    this.take_typed(window, cx);
                }
                this.look(cx);
            }
            InputEvent::Focus => this.look(cx),
            InputEvent::Blur => {
                // A click on someone found takes the focus first.
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(150))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.open = false;
                        cx.notify();
                    });
                })
                .detach();
            }
            InputEvent::PressEnter { .. } => this.enter(window, cx),
        });
        Self {
            input,
            chosen: vec![],
            found: vec![],
            at: 0,
            open: false,
            turn: 0,
            kinds: vec!["person".into()],
            sources: vec!["directory".into()],
            behind: HashMap::new(),
            most: usize::MAX,
            addresses: false,
            patient: false,
            inline: false,
            members_only: false,
            without: vec![],
            _heard: heard,
        }
    }
    /// What it finds: `person`, `group`, `agent`, `label`, out of `directory`, `group`, `agent`, `contact`, `other`,
    /// `external`, `label`.
    pub fn finds(mut self, kinds: &[&str], sources: &[&str]) -> Self {
        self.kinds = kinds.iter().map(|kind| kind.to_string()).collect();
        self.sources = sources.iter().map(|source| source.to_string()).collect();
        self
    }
    pub fn one(mut self) -> Self {
        self.most = 1;
        self
    }
    /// Stands in a line of its own without a frame, those who are chosen before what is typed, as at the head of a mail.
    /// It suggests nobody until something is typed.
    pub fn inline(mut self) -> Self {
        self.inline = true;
        self
    }
    /// Finds those who have an e-mail address, a label as all the addresses in it, and takes an address nobody is found
    /// for.
    pub fn addresses(mut self) -> Self {
        self.addresses = true;
        self
    }
    /// Offers nobody before something is typed: for a field that has the focus when its dialog opens.
    pub fn patient(mut self) -> Self {
        self.patient = true;
        self
    }
    /// Leaves guests out, for what only members of the organization may be part of.
    pub fn members_only(mut self) -> Self {
        self.members_only = true;
        self
    }
    pub fn without(mut self, ids: impl IntoIterator<Item = String>) -> Self {
        self.without = ids.into_iter().collect();
        self
    }
    /// The same for a field that is there already, when those to leave out are known later.
    pub fn leave_out(&mut self, ids: impl IntoIterator<Item = String>) {
        self.without = ids.into_iter().collect();
    }
    pub fn having(mut self, chosen: Vec<Someone>) -> Self {
        self.chosen = chosen;
        self
    }
    pub fn chosen(&self) -> &[Someone] {
        &self.chosen
    }
    pub fn ids(&self) -> Vec<String> {
        self.chosen.iter().map(|one| one.id.clone()).collect()
    }
    pub fn set(&mut self, chosen: Vec<Someone>, cx: &mut Context<Self>) {
        self.chosen = chosen;
        cx.notify();
    }
    /// Chooses by id what something else keeps by id. The names follow, from the address book.
    pub fn set_ids(&mut self, kind: &str, ids: Vec<String>, cx: &mut Context<Self>) {
        let unnamed = ids.iter().map(|id| Someone {
            kind: kind.into(),
            id: id.clone(),
            name: "\u{2026}".into(),
            ..Default::default()
        });
        self.set(unnamed.collect(), cx);
        if ids.is_empty() {
            return;
        }
        let input = AddressbookResolveInput {
            ids: Some(ids),
            ..Default::default()
        };
        cx.read::<AddressbookResolve>("chosen", input, |this, answer, cx| {
            for found in answer.map(|answer| answer.entries).unwrap_or_default() {
                let known = this.chosen.iter_mut().find(|one| one.id == found.id);
                if let Some(one) = known {
                    one.name = found.name;
                    one.email = found.email;
                    one.picture = found.picture;
                    one.title = found.title;
                }
            }
            cx.notify();
        });
    }
    /// The addresses of who is chosen, where it takes addresses.
    pub fn emails(&self) -> Vec<String> {
        let all = self.chosen.iter();
        all.map(|one| one.email.clone().unwrap_or_else(|| one.id.clone()))
            .collect()
    }
    /// Takes the addresses that are typed and not yet chosen. What is none stays in the field, and is the answer.
    pub fn take_typed(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<String> {
        let typed = self.input.read(cx).value().to_string();
        let parts = typed
            .split([',', ';', '\n'])
            .map(str::trim)
            .filter(|part| !part.is_empty());
        let (good, bad): (Vec<_>, Vec<_>) = parts.partition(|part| is_address(part));
        if good.is_empty() {
            return (!bad.is_empty()).then(|| bad.join(", "));
        }
        for address in good {
            let bare = bare(address);
            if !self
                .emails()
                .iter()
                .any(|one| one.eq_ignore_ascii_case(bare))
            {
                self.chosen.push(typed_address(bare));
            }
        }
        let left = bad.join(", ");
        self.input
            .update(cx, |input, cx| input.set_value(left.clone(), window, cx));
        cx.emit(Chosen);
        cx.notify();
        (!left.is_empty()).then_some(left)
    }
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.chosen.clear();
        self.input
            .update(cx, |input, cx| input.set_value("", window, cx));
        cx.notify();
    }

    fn look(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        let turn = self.turn;
        let query = self.input.read(cx).value().trim().to_owned();
        // Another one would take the place of who is chosen, so nobody is offered unasked: the list would lie over what
        // is under the field whenever the focus comes back to it.
        let full = self.chosen.len() >= self.most;
        if (self.patient || self.inline || full) && query.is_empty() {
            self.found.clear();
            self.open = false;
            return cx.notify();
        }
        let input = AddressbookSearchInput {
            query: Some(query),
            sources: Some(self.sources.clone()),
            kinds: Some(self.kinds.clone()),
            limit: Some(8),
            ..Default::default()
        };
        self.open = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.turn != turn {
                    return;
                }
                cx.call::<AddressbookSearch>(input, move |this, answer, cx| {
                    if let Ok(answer) = answer
                        && this.turn == turn
                    {
                        let known = |one: &Someone| {
                            (this.members_only && one.guest)
                                || this.without.contains(&one.id)
                                || this.chosen.iter().any(|chosen| chosen.id == one.id)
                        };
                        let deliverable = |one: &Found| {
                            let label = one
                                .member_emails
                                .as_ref()
                                .is_some_and(|all| !all.is_empty());
                            !this.addresses || one.email.is_some() || label
                        };
                        let results: Vec<_> = answer
                            .results
                            .into_iter()
                            .filter(|one| deliverable(one))
                            .collect();
                        let behind = results
                            .iter()
                            .filter_map(|one| Some((one.id.clone(), one.member_emails.clone()?)));
                        this.behind = behind.collect();
                        let mut found: Vec<Someone> = vec![];
                        for mut one in results.into_iter().map(Someone::from) {
                            one.name = group_name(&one.id, &one.name, cx);
                            if !known(&one) && !found.iter().any(|other| other.is_again(&one)) {
                                found.push(one);
                            }
                        }
                        this.found = found;
                        this.at = 0;
                        cx.notify();
                    }
                });
            });
        })
        .detach();
    }

    fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(one) = self.found.get(self.at).cloned().filter(|_| self.open) {
            return self.choose(one, window, cx);
        }
        let typed = self.input.read(cx).value().trim().to_owned();
        if self.addresses && is_address(&typed) {
            self.choose(typed_address(bare(&typed)), window, cx);
        }
    }

    fn choose(&mut self, one: Someone, window: &mut Window, cx: &mut Context<Self>) {
        while self.chosen.len() >= self.most {
            self.chosen.remove(0);
        }
        match self
            .behind
            .get(&one.id)
            .filter(|_| self.addresses && one.kind == "label")
        {
            Some(all) => {
                let known = self.emails();
                let new = all.iter().filter(|address| !known.contains(address));
                self.chosen
                    .extend(new.map(|address| typed_address(address)));
            }
            None => self.chosen.push(one),
        }
        self.found.clear();
        self.open = false;
        self.input.update(cx, |input, cx| {
            input.set_value("", window, cx);
            input.focus(window, cx);
        });
        self.turn += 1;
        cx.emit(Chosen);
        cx.notify();
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        if !self.found.is_empty() {
            self.at = (self.at as isize + by).rem_euclid(self.found.len() as isize) as usize;
            cx.notify();
        }
    }
}

impl Render for People {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = cx.paint();
        let chips: Vec<_> = self
            .chosen
            .iter()
            .enumerate()
            .map(|(at, one)| {
                row()
                    .gap(px(4.))
                    .h(px(26.))
                    .pl(px(3.))
                    .rounded_full()
                    .border_1()
                    .border_color(paint.outline_variant)
                    .child(one.face(20., cx))
                    .child(div().max_w(px(180.)).truncate().child(one.name.clone()))
                    .child(
                        icon_button(("without", at), "close", cx.text("ui.remove"))
                            .xsmall()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.chosen.remove(at);
                                cx.emit(Chosen);
                                cx.notify();
                            })),
                    )
                    .named(format!("chosen {}", one.name))
            })
            .collect();
        let found = (self.open && !self.found.is_empty()).then(|| {
            let rows: Vec<_> = self
                .found
                .iter()
                .enumerate()
                .map(|(at, one)| {
                    let chosen = one.clone();
                    row()
                        .id(("found", at))
                        .role(Role::ListBoxOption)
                        .relative()
                        .gap(px(10.))
                        .px(px(10.))
                        .py(px(5.))
                        .cursor_pointer()
                        .when(at == self.at, |row| row.bg(paint.surface_container))
                        .hover(|row| row.bg(paint.surface_container))
                        .child(one.face(28., cx))
                        .child(
                            column()
                                .min_w_0()
                                .child(div().truncate().child(one.name.clone()))
                                .children(
                                    one.title
                                        .clone()
                                        .or(one.email.clone())
                                        .map(|lead| quiet(lead, cx).truncate()),
                                ),
                        )
                        .on_mouse_down(
                            gpui::MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                this.choose(chosen.clone(), window, cx);
                            }),
                        )
                        .named(format!("found {}", one.name))
                })
                .collect();
            deferred(
                column()
                    .id("found")
                    .role(Role::ListBox)
                    .absolute()
                    .top_full()
                    .left_0()
                    .w_full()
                    .min_w(px(260.))
                    .max_h(px(300.))
                    .overflow_y_scroll()
                    .occlude()
                    .mt(px(4.))
                    .py(px(4.))
                    .rounded(px(8.))
                    .border_1()
                    .border_color(paint.outline_variant)
                    .bg(paint.surface)
                    .shadow_lg()
                    .children(rows),
            )
            .with_priority(OVER_DIALOGS)
        });
        column()
            .w_full()
            .gap(px(6.))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, _, cx| {
                match event.keystroke.key.as_str() {
                    "down" => this.step(1, cx),
                    "up" => this.step(-1, cx),
                    "escape" if this.open => {
                        this.open = false;
                        cx.stop_propagation();
                        cx.notify();
                    }
                    "backspace"
                        if this.input.read(cx).value().is_empty()
                            && this.chosen.pop().is_some() =>
                    {
                        cx.emit(Chosen);
                        cx.notify();
                    }
                    _ => {}
                }
            }))
            .map(|field| {
                if self.inline {
                    let typed = Input::new(&self.input).appearance(false).bordered(false);
                    let typed = div().flex_1().min_w(px(140.)).child(typed);
                    let line = row().flex_wrap().gap(px(6.)).children(chips).child(typed);
                    return field.child(div().relative().child(line).children(found));
                }
                field
                    .when(!chips.is_empty(), |field| {
                        field.child(row().flex_wrap().gap(px(6.)).children(chips))
                    })
                    .child(
                        div()
                            .relative()
                            .child(Input::new(&self.input))
                            .children(found),
                    )
            })
    }
}

/// A button that chooses a time of the day out of the half hours, or none where `none` names that.
pub fn time_button(
    id: &'static str,
    value: Option<Time>,
    none: Option<SharedString>,
    chosen: impl Fn(Option<Time>, &mut Window, &mut App) + Clone + 'static,
) -> impl IntoElement {
    let label = value.map_or_else(
        || none.clone().unwrap_or_default(),
        |time| SharedString::from(time.strftime("%H:%M").to_string()),
    );
    div()
        .relative()
        .named(id)
        .child(
            Button::new(id)
                .label(label)
                .dropdown_menu(move |menu, _, _| {
                    let half_hours =
                        (0..48).map(|half| Time::constant(half / 2, half % 2 * 30, 0, 0));
                    let times = none
                        .is_some()
                        .then_some(None)
                        .into_iter()
                        .chain(half_hours.map(Some));
                    times.fold(menu.scrollable(true).max_h(px(280.)), |menu, time| {
                        let chosen = chosen.clone();
                        let label = time.map_or_else(
                            || none.clone().unwrap_or_default(),
                            |time| time.strftime("%H:%M").to_string().into(),
                        );
                        menu.item(
                            PopupMenuItem::new(label)
                                .checked(time == value)
                                .on_click(move |_, window, cx| chosen(time, window, cx)),
                        )
                    })
                }),
        )
}

/// A button that shows which of a few things is chosen, and a menu to choose another.
pub fn choice_button<T: Clone + PartialEq + 'static>(
    id: impl Into<SharedString>,
    value: &T,
    choices: Vec<(T, SharedString)>,
    chosen: impl Fn(T, &mut Window, &mut App) + Clone + 'static,
) -> Div {
    let (id, value) = (id.into(), value.clone());
    let label = choices
        .iter()
        .find(|(choice, _)| *choice == value)
        .map(|(_, label)| label.clone())
        .unwrap_or_default();
    div().relative().named(id.clone()).child(
        Button::new(id)
            .label(label)
            .dropdown_caret(true)
            .dropdown_menu(move |menu, _, _| {
                let menu = menu.scrollable(true).max_h(px(320.));
                choices.iter().fold(menu, |menu, (choice, label)| {
                    let (choice, chosen) = (choice.clone(), chosen.clone());
                    let shown = label.clone();
                    let name = format!("choose {label}");
                    menu.item(
                        PopupMenuItem::element(move |_, _| {
                            div().relative().child(shown.clone()).named(name.clone())
                        })
                        .accessibility_label(label.clone())
                        .checked(choice == value)
                        .on_click(move |_, window, cx| chosen(choice.clone(), window, cx)),
                    )
                })
            }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_member_who_is_a_contact_too_is_found_once() {
        let from = |source: &str, address: &str| Someone {
            source: source.into(),
            email: Some(address.into()),
            ..Someone::person(source, "Grace")
        };
        let member = from("directory", "grace@example.com");
        assert!(member.is_again(&from("contact", "Grace@example.com")));
        assert!(!member.is_again(&from("contact", "other@example.com")));
        assert!(!member.is_again(&from("directory", "grace@example.com")));
        assert!(!from("contact", "grace@example.com").is_again(&member));
    }
}
