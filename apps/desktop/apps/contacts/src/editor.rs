//! Writing a contact: the whole form in the content's place, saved at once. Leaving it asks when something would be
//! lost.

mod form;

use crate::known::{
    Contact, ExtraField, Label, NewAddress, NewBirthday, NewContact, NewPhone, Phone, Phonetic,
};
use crate::{
    Contacts,
    facts::{Region, changes_of, join_number, region, regions, split_number},
};
use base64::Engine;
use gpui::{
    AnyElement, App, AppContext, Context, Entity, EventEmitter, IntoElement, SharedString,
    Subscription, Window,
};
use gpui_component::{
    IndexPath,
    input::{InputEvent, InputState, TextareaState},
    searchable_list::{SearchableListItem, SearchableVec},
    select::SelectState,
};
use ows_api::contacts::{ContactCreate, ContactCreateInput, ContactUpdate, ContactUpdateInput};
use ows_ui::{
    Calls, Language, Words, files, main_key,
    parts::{confirm, toast_problem},
};
use std::path::PathBuf;

gpui::actions!(contacts, [Save]);

/// A region in a list that is searched by its name, its code or its calling code.
#[derive(Clone)]
pub struct Place {
    code: &'static str,
    title: SharedString,
    words: String,
    calling: bool,
}
impl Place {
    fn new(region: &'static Region, calling: bool, language: Language) -> Self {
        let name = region.name(language);
        Self {
            code: region.code,
            title: if calling {
                format!("{name} (+{})", region.calling).into()
            } else {
                name.into()
            },
            words: format!("{name} {} +{}", region.code, region.calling).to_lowercase(),
            calling,
        }
    }
}
impl SearchableListItem for Place {
    type Value = &'static str;
    fn title(&self) -> SharedString {
        self.title.clone()
    }
    fn display_title(&self) -> Option<AnyElement> {
        // Beside a number there is room for the code alone.
        let region = region(self.code).filter(|_| self.calling)?;
        Some(format!("{} +{}", region.code, region.calling).into_any_element())
    }
    fn value(&self) -> &Self::Value {
        &self.code
    }
    fn matches(&self, query: &str) -> bool {
        self.words.contains(&query.to_lowercase())
    }
}
type Regions = SelectState<SearchableVec<Place>>;

fn choose_region(
    chosen: Option<&str>,
    calling: bool,
    window: &mut Window,
    cx: &mut Context<Editor>,
) -> Entity<Regions> {
    let language = cx.language();
    let places: Vec<_> = regions()
        .iter()
        .map(|region| Place::new(region, calling, language))
        .collect();
    let at = places
        .iter()
        .position(|place| Some(place.code) == chosen)
        .map(|at| IndexPath::default().row(at));
    cx.new(|cx| SelectState::new(SearchableVec::new(places), at, window, cx).searchable(true))
}

struct PhoneForm {
    /// The number as it was, for one that is not touched.
    was: Phone,
    region: Entity<Regions>,
    rest: Entity<InputState>,
}
struct AddressForm {
    was: NewAddress,
    country: Entity<Regions>,
    lines: Entity<TextareaState>,
    locality: Entity<InputState>,
    region: Entity<InputState>,
    postcode: Entity<InputState>,
}

pub struct Editor {
    contact: Option<Contact>,
    base: NewContact,
    /// What the form said when it was opened, to know whether something changed.
    first: Option<NewContact>,
    labels: Vec<Label>,
    photo: String,
    starred: bool,
    chosen: Vec<String>,
    full: Entity<InputState>,
    given: Entity<InputState>,
    family: Entity<InputState>,
    reading: Entity<InputState>,
    company: Entity<InputState>,
    title: Entity<InputState>,
    emails: Vec<Entity<InputState>>,
    phones: Vec<PhoneForm>,
    addresses: Vec<AddressForm>,
    month: Option<i64>,
    day: Option<i64>,
    year: Entity<InputState>,
    notes: Entity<TextareaState>,
    fields: Vec<(Entity<InputState>, Entity<InputState>)>,
    saving: bool,
    _subscriptions: Vec<Subscription>,
}

/// What the page is told.
pub enum Written {
    Saved(Box<Contact>, Option<Box<Contact>>),
    Left,
}
impl EventEmitter<Written> for Editor {}

impl Editor {
    pub fn new(
        contact: Option<Contact>,
        labels: Vec<Label>,
        label: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut base = contact.as_ref().map(changes_of).unwrap_or_default();
        if contact.is_none() {
            base.label_ids = Some(label.into_iter().collect());
        }
        let text = |value: Option<&String>, window: &mut Window, cx: &mut Context<Self>| {
            let value = value.cloned().unwrap_or_default();
            cx.new(|cx| InputState::new(window, cx).default_value(value))
        };
        let full = text(base.name.full.as_ref(), window, cx);
        let given = text(base.name.given.as_ref(), window, cx);
        let family = text(base.name.family.as_ref(), window, cx);
        let phonetic = base.name.phonetic.clone().unwrap_or_default();
        let reading = text(phonetic.full.as_ref(), window, cx);
        let company = text(base.company.as_ref(), window, cx);
        let title = text(base.title.as_ref(), window, cx);
        let birthday = base.birthday.clone();
        let year = birthday
            .as_ref()
            .and_then(|day| day.year)
            .map(|year| year.to_string());
        let year = text(year.as_ref(), window, cx);
        let notes = base.notes.clone().unwrap_or_default();
        let notes = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 12)
                .default_value(notes)
        });
        let mut this = Self {
            photo: base.photo.clone().unwrap_or_default(),
            starred: base.starred.unwrap_or_default(),
            chosen: base.label_ids.clone().unwrap_or_default(),
            month: birthday.as_ref().map(|day| day.month),
            day: birthday.as_ref().map(|day| day.day),
            contact,
            base,
            first: None,
            labels,
            full,
            given,
            family,
            reading,
            company,
            title,
            emails: vec![],
            phones: vec![],
            addresses: vec![],
            year,
            notes,
            fields: vec![],
            saving: false,
            _subscriptions: vec![],
        };
        let mut emails = this.base.emails.clone().unwrap_or_default();
        if emails.is_empty() {
            emails.push(String::new());
        }
        for email in emails {
            this.add_email(&email, window, cx);
        }
        let numbers = this.contact.as_ref().map(|contact| contact.phones.clone());
        let numbers = numbers.filter(|numbers| !numbers.is_empty());
        for number in numbers.unwrap_or_else(|| vec![Phone::default()]) {
            this.add_phone(number, window, cx);
        }
        for address in this.base.addresses.clone().unwrap_or_default() {
            this.add_address(address, window, cx);
        }
        for field in this.base.extra_fields.clone().unwrap_or_default() {
            this.add_field(&field.label, &field.value, window, cx);
        }
        for input in [
            &this.full,
            &this.given,
            &this.family,
            &this.company,
            &this.title,
        ] {
            let changed = cx.subscribe_in(input, window, Self::heard);
            this._subscriptions.push(changed);
        }
        this.full.update(cx, |full, cx| full.focus(window, cx));
        this.first = Some(this.written(cx));
        this
    }

    fn heard(
        &mut self,
        _: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::PressEnter { .. } => self.save(window, cx),
            InputEvent::Change => cx.notify(),
            _ => {}
        }
    }
    fn input(
        &mut self,
        value: &str,
        placeholder: Option<&str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<InputState> {
        let placeholder = placeholder.map(|id| cx.text(id)).unwrap_or_default();
        let value = value.to_owned();
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .default_value(value)
        });
        self._subscriptions
            .push(cx.subscribe_in(&input, window, Self::heard));
        input
    }
    fn add_email(&mut self, email: &str, window: &mut Window, cx: &mut Context<Self>) {
        let input = self.input(email, None, window, cx);
        self.emails.push(input);
    }
    fn add_phone(&mut self, number: Phone, window: &mut Window, cx: &mut Context<Self>) {
        let (region, rest) = split_number(&number);
        let rest = self.input(&rest, None, window, cx);
        let region = choose_region(region.map(|region| region.code), true, window, cx);
        self.phones.push(PhoneForm {
            was: number,
            region,
            rest,
        });
    }
    fn add_address(&mut self, address: NewAddress, window: &mut Window, cx: &mut Context<Self>) {
        let lines = address.lines.clone().unwrap_or_default().join("\n");
        let form = AddressForm {
            country: choose_region(Some(&address.country.to_uppercase()), false, window, cx),
            lines: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .auto_grow(2, 5)
                    .default_value(lines)
            }),
            locality: self.input(address.locality.as_deref().unwrap_or(""), None, window, cx),
            region: self.input(address.region.as_deref().unwrap_or(""), None, window, cx),
            postcode: self.input(
                address.postal_code.as_deref().unwrap_or(""),
                None,
                window,
                cx,
            ),
            was: address,
        };
        self.addresses.push(form);
    }
    fn add_field(&mut self, label: &str, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        let label = self.input(label, Some("contacts.fieldName"), window, cx);
        let value = self.input(value, Some("contacts.fieldValue"), window, cx);
        self.fields.push((label, value));
    }

    /// The contact as the form has it now.
    fn written(&self, cx: &App) -> NewContact {
        let text = |input: &Entity<InputState>| input.read(cx).value().trim().to_owned();
        let some = |input: &Entity<InputState>| Some(text(input)).filter(|text| !text.is_empty());
        let mut contact = self.base.clone();
        contact.starred = Some(self.starred);
        contact.photo = Some(self.photo.clone());
        contact.label_ids = Some(self.chosen.clone());
        contact.name.full = some(&self.full);
        contact.name.given = some(&self.given);
        contact.name.family = some(&self.family);
        let phonetic = contact.name.phonetic.take().unwrap_or_default();
        let phonetic = Phonetic {
            full: some(&self.reading),
            ..phonetic
        };
        contact.name.phonetic = (phonetic != Phonetic::default()).then_some(phonetic);
        contact.company = some(&self.company);
        contact.title = some(&self.title);
        contact.emails = Some(self.emails.iter().filter_map(some).collect());
        let phones = self.phones.iter().map(|form| {
            let code = form.region.read(cx).selected_value().copied();
            let rest = text(&form.rest);
            let (was_region, was_rest) = split_number(&form.was);
            if code == was_region.map(|region| region.code) && rest == was_rest {
                return NewPhone {
                    value: form.was.value.clone(),
                    e164: form.was.e164.clone(),
                    kind: form.was.kind.clone(),
                };
            }
            NewPhone {
                value: join_number(code.and_then(region), &rest),
                e164: None,
                kind: form.was.kind.clone(),
            }
        });
        contact.phones = Some(phones.filter(|phone| !phone.value.is_empty()).collect());
        let addresses = self.addresses.iter().map(|form| {
            let lines = form.lines.read(cx).value();
            let lines = lines.lines().map(|line| line.trim().to_owned());
            let lines: Vec<_> = lines.filter(|line| !line.is_empty()).collect();
            let country = form.country.read(cx).selected_value().copied();
            let written = NewAddress {
                country: country.unwrap_or_default().to_owned(),
                lines: Some(lines),
                locality: some(&form.locality),
                region: some(&form.region),
                postal_code: some(&form.postcode),
                ..form.was.clone()
            };
            // The line its sender wrote is no longer right once a part of it is changed.
            let formatted = form.was.formatted.clone().filter(|_| written == form.was);
            NewAddress {
                formatted,
                ..written
            }
        });
        contact.addresses = Some(addresses.collect());
        contact.birthday = self.month.zip(self.day).map(|(month, day)| NewBirthday {
            month,
            day,
            year: text(&self.year).parse().ok(),
        });
        contact.notes =
            Some(self.notes.read(cx).value().trim().to_owned()).filter(|notes| !notes.is_empty());
        let fields = self.fields.iter().map(|(label, value)| ExtraField {
            label: text(label),
            value: text(value),
        });
        let fields = fields.filter(|field| !field.label.is_empty() && !field.value.is_empty());
        contact.extra_fields = Some(fields.collect());
        contact
    }
    pub fn is_changed(&self, cx: &App) -> bool {
        self.first.as_ref() != Some(&self.written(cx))
    }
    fn may_save(&self, cx: &App) -> bool {
        let written = self.written(cx);
        let addresses = written.addresses.iter().flatten();
        !self.saving
            && written.name.full.is_some()
            && self.first.as_ref() != Some(&written)
            && addresses
                .into_iter()
                .all(|address| !address.country.is_empty())
    }

    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.may_save(cx) {
            return;
        }
        self.saving = true;
        cx.notify();
        let contact = self.written(cx);
        let before = self.contact.clone().map(Box::new);
        let took = |this: &mut Self,
                    answer: ows_ui::Answer<Contact>,
                    before: Option<Box<Contact>>,
                    window: &mut Window,
                    cx: &mut Context<Self>| {
            this.saving = false;
            match answer {
                Ok(saved) => cx.emit(Written::Saved(Box::new(saved), before)),
                Err(error) => toast_problem(&error, window, cx),
            }
        };
        let Some(old) = &self.contact else {
            let input = ContactCreateInput { contact };
            return cx.call_in::<ContactCreate>(window, input, move |this, answer, window, cx| {
                took(this, answer, None, window, cx);
            });
        };
        let input = ContactUpdateInput {
            id: old.id.clone(),
            expected_version: old.version,
            contact,
        };
        cx.call_in::<ContactUpdate>(window, input, move |this, answer, window, cx| {
            took(this, answer, before, window, cx);
        });
    }

    /// Asks whether what was written may be lost. `then` is what follows.
    pub fn leave(
        &mut self,
        then: impl Fn(&mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        confirm(
            cx.text("contacts.discardTitle"),
            "",
            cx.text("contacts.discard"),
            true,
            then,
            window,
            cx,
        );
    }

    fn choose_photo(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        files::choose(false, window, cx, |_, paths, window, cx| {
            let handle = window.window_handle();
            let path = paths[0].clone();
            cx.work(
                move |_| carried(&path),
                move |this, photo, cx| match photo {
                    Some(photo) => this.photo = photo,
                    None => {
                        let _ = handle.update(cx, |_, window, cx| {
                            let text = cx.text("contacts.noPicture");
                            let note = gpui_component::notification::Notification::error(text);
                            gpui_component::WindowExt::push_notification(window, note, cx);
                        });
                    }
                },
            );
        });
    }
}

/// A picture as a contact carries it: its middle, 256 points wide at most.
fn carried(path: &PathBuf) -> Option<String> {
    const SIZE: u32 = 256;
    let picture = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let picture = picture.decode().ok()?;
    let side = picture.width().min(picture.height());
    let left = (picture.width() - side) / 2;
    let top = (picture.height() - side) / 2;
    let middle = picture.crop_imm(left, top, side, side);
    let middle = if side > SIZE {
        middle.resize_exact(SIZE, SIZE, image::imageops::FilterType::Lanczos3)
    } else {
        middle
    };
    let mut bytes = std::io::Cursor::new(vec![]);
    middle.write_to(&mut bytes, image::ImageFormat::Png).ok()?;
    let text = base64::engine::general_purpose::STANDARD.encode(bytes.into_inner());
    Some(format!("data:image/png;base64,{text}"))
}

impl Contacts {
    pub(crate) fn edit(
        &mut self,
        contact: Option<Contact>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let label = match &self.place {
            crate::Place::Label(label) => Some(label.clone()),
            _ => None,
        };
        let labels = self.labels.clone();
        let editor = cx.new(|cx| Editor::new(contact, labels, label, window, cx));
        cx.subscribe_in(&editor, window, |this, _, event, window, cx| {
            this.editor = None;
            if let Written::Saved(saved, before) = event {
                this.say_saved(saved, before.as_deref(), window, cx);
            }
            cx.notify();
        })
        .detach();
        self.editor = Some(editor);
        cx.notify();
    }

    /// Does something that ends the form, once the person agrees to lose what they wrote.
    pub(crate) fn leave_editor(
        &mut self,
        then: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(editor) = self.editor.clone() else {
            return then(self, window, cx);
        };
        if !editor.read(cx).is_changed(cx) {
            self.editor = None;
            return then(self, window, cx);
        }
        let this = cx.entity();
        editor.update(cx, |editor, cx| {
            let then = move |window: &mut Window, cx: &mut App| {
                this.update(cx, |this, cx| {
                    this.editor = None;
                    then(this, window, cx);
                    cx.notify();
                });
            };
            editor.leave(then, window, cx);
        });
    }
}

/// The keys of the form.
pub fn keys(cx: &mut App) {
    let save = gpui::KeyBinding::new(main_key!("enter"), Save, Some("ContactEditor"));
    let also = gpui::KeyBinding::new(main_key!("s"), Save, Some("ContactEditor"));
    cx.bind_keys([save, also]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_cut_to_its_middle() {
        let folder = std::env::temp_dir().join(format!("ows-contacts-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("wide.png");
        image::RgbImage::new(600, 300).save(&path).unwrap();
        let photo = carried(&path).unwrap();
        let bytes = photo.strip_prefix("data:image/png;base64,").unwrap();
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(bytes)
            .unwrap();
        let picture = image::load_from_memory(&bytes).unwrap();
        assert_eq!((picture.width(), picture.height()), (256, 256));
        std::fs::write(folder.join("no.png"), b"no picture").unwrap();
        assert_eq!(carried(&folder.join("no.png")), None);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
