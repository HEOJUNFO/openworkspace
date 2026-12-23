//! Contacts: the people outside that the organization shares with its members, such as those of its suppliers and
//! clients, for everyone or for some departments.

use crate::common::*;
use ows_api::contacts::{
    ExternalCreate, ExternalCreateInput, ExternalDelete, ExternalDeleteInput, ExternalImport,
    ExternalImportInput, ExternalImportOutput as Preview, ExternalList, ExternalListInput,
    ExternalUpdate, ExternalUpdateInput,
    external_create::{
        Address as NewAddress, Contact as NewContact, Name as NewName, Phone as NewPhone,
        Phonetic as NewPhonetic,
    },
    external_list::Contact,
};
use std::fs;

type Page = Board<Outside>;
const MOST: i64 = 50;
/// What the server takes of a file of contacts at once.
const LARGEST: u64 = 512 * 1024;

pub struct Outside {
    list: Entity<Records<Contact>>,
}

fn seen_by(contact: &Contact, cx: &App) -> SharedString {
    let departments = contact.department_ids.as_deref().unwrap_or_default();
    if departments.is_empty() {
        return cx.text("admin.contacts.admin.csvAll");
    }
    let names = departments
        .iter()
        .map(|id| Known::department(id, cx).to_string());
    names.collect::<Vec<_>>().join(", ").into()
}

impl Made for Outside {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let (change, opened) = (on_one(cx, edit_one), on(cx, edit_one));
        let delete = on_one(cx, |board: &mut Page, contact: Contact, window, cx| {
            let title = "admin.contacts.admin.deleteConfirm";
            let words = (
                with(title, "name", contact.name.full, cx),
                cx.text("admin.outsideContacts.deleteLead"),
                cx.text("admin.contacts.delete"),
            );
            let input = ExternalDeleteInput {
                id: contact.id,
                expected_version: contact.version,
            };
            let said = "admin.contacts.admin.deleted";
            board.sure(words, true, said, window, cx, move |api| {
                api.call::<ExternalDelete>(&input)
            });
        });
        let list = cx.new(|cx| {
            Records::<Contact>::new(
                |contact| contact.id.clone(),
                |api, query| {
                    let found = api.call::<ExternalList>(&ExternalListInput {
                        query: query.words(),
                        after: query.after.clone(),
                        limit: Some(MOST),
                    })?;
                    Ok(Batch {
                        rows: found.contacts,
                        next: found.next,
                    })
                },
                window,
                cx,
            )
            .column("admin.contacts.full", |contact, _| {
                contact.name.full.clone().into()
            })
            .drawn(|contact, cx| {
                let work = [&contact.title, &contact.company];
                let work: Vec<_> = work.into_iter().flatten().cloned().collect();
                two(contact.name.full.clone(), work.join(" \u{b7} "), cx)
            })
            .column("admin.contacts.email", |contact, _| {
                contact.emails.join(", ").into()
            })
            .column("admin.contacts.phone", |contact, _| {
                let phones = contact.phones.iter().map(|phone| phone.value.clone());
                phones.collect::<Vec<_>>().join(", ").into()
            })
            .wide(170.)
            .column("admin.contacts.admin.csvAudience", seen_by)
            .wide(190.)
            .asked("ui.search", window, cx)
            .opens(move |contact, window, cx| opened(contact.clone(), window, cx))
            .act("edit", "edit", "admin.contacts.admin.edit", change)
            .act("delete", "delete", "admin.contacts.admin.delete", delete)
            .says("contacts", "admin.outsideContacts.none", None)
            .saves("shared-contacts.csv")
        });
        Self { list }
    }
}
impl Sheet for Outside {
    type Read = ();
    const FOLLOWS: &'static [&'static str] = &["contacts.external"];

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.contacts.admin.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.contacts.admin.lead"))
    }
    fn actions(_: &Page, _: &(), cx: &mut Context<Page>) -> Parts {
        vec![
            also("import", "admin.contacts.admin.csv", cx, bring),
            first(
                "create",
                "admin.contacts.admin.create",
                cx,
                |board, window, cx| {
                    edit(board, None, window, cx);
                },
            ),
        ]
    }
    fn draw(board: &Page, _: &(), _: &mut Window, _: &mut Context<Page>) -> Body {
        filling(vec![], board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
fn edit_one(board: &mut Page, contact: Contact, window: &mut Window, cx: &mut Context<Page>) {
    edit(board, Some(contact), window, cx);
}
/// The contact as it was, with what the form does not ask for left as it is.
fn given_contact(given: &Given, was: Option<&Contact>) -> NewContact {
    let mut contact = NewContact::default();
    if let Some(was) = was {
        let (name, how) = (&was.name, was.name.phonetic.as_ref());
        contact.name = NewName {
            given: name.given.clone(),
            family: name.family.clone(),
            middle: name.middle.clone(),
            prefix: name.prefix.clone(),
            suffix: name.suffix.clone(),
            order: name.order.clone(),
            language: name.language.clone(),
            phonetic: how.map(|how| NewPhonetic {
                full: how.full.clone(),
                given: how.given.clone(),
                family: how.family.clone(),
            }),
            full: None,
        };
        let addresses = was.addresses.iter().map(|one| {
            let one = serde_json::to_value(one).unwrap_or_default();
            serde_json::from_value::<NewAddress>(one).unwrap_or_default()
        });
        contact.addresses = Some(addresses.collect());
    }
    contact.name.full = given.some("name");
    let others = was
        .into_iter()
        .flat_map(|was| was.emails.iter().skip(1).cloned());
    contact.emails = Some(given.some("email").into_iter().chain(others).collect());
    let first = was.and_then(|was| was.phones.first());
    let phone = given.some("phone").map(|value| NewPhone {
        e164: first
            .filter(|phone| phone.value == value)
            .and_then(|phone| phone.e164.clone()),
        kind: first.and_then(|phone| phone.kind.clone()),
        value,
    });
    let others = was.into_iter().flat_map(|was| was.phones.iter().skip(1));
    let others = others.map(|phone| NewPhone {
        value: phone.value.clone(),
        e164: phone.e164.clone(),
        kind: phone.kind.clone(),
    });
    contact.phones = Some(phone.into_iter().chain(others).collect());
    contact.company = given.some("company");
    contact.title = given.some("title");
    contact.notes = given.some("notes");
    contact.department_ids = Some(given.many("departments")).filter(|ids| !ids.is_empty());
    contact
}
fn edit(board: &mut Page, now: Option<Contact>, window: &mut Window, cx: &mut Context<Page>) {
    let departments = Known::of(cx).departments.clone();
    let was = now.clone().unwrap_or_default();
    let form = Form::new(window, cx, |form| {
        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        let phone = was
            .phones
            .first()
            .map(|phone| phone.value.clone())
            .unwrap_or_default();
        form.line("name", "admin.contacts.full", &was.name.full)
            .needed()
            .line(
                "email",
                "admin.contacts.email",
                was.emails.first().map_or("", |email| email),
            )
            .line("phone", "admin.contacts.phone", &phone)
            .line("company", "admin.contacts.company", &text(&was.company))
            .line("title", "admin.contacts.jobTitle", &text(&was.title))
            .lines("notes", "admin.contacts.notes", &text(&was.notes));
        if !departments.is_empty() {
            let chosen = was.department_ids.clone().unwrap_or_default();
            let label = "admin.contacts.admin.departments";
            form.ticks("departments", label, chosen, departments);
        }
    });
    let title = match now {
        Some(_) => "admin.contacts.admin.edit",
        None => "admin.contacts.admin.create",
    };
    let ask = asking(title, "ui.save", cx).width(560.);
    let said = "admin.contacts.admin.saved";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let contact = given_contact(given, now.as_ref());
        match &now {
            Some(now) => api.call::<ExternalUpdate>(&ExternalUpdateInput {
                id: now.id.clone(),
                expected_version: now.version,
                contact,
            })?,
            None => api.call::<ExternalCreate>(&ExternalCreateInput { contact })?,
        };
        Ok(())
    });
}
/// Reads a file of contacts, says what would be added, and adds it once the person agrees.
fn bring(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let mut places = vec![Choice::from((
        String::new(),
        cx.text("admin.contacts.admin.csvAll"),
    ))];
    places.extend(Known::of(cx).departments.iter().cloned());
    let form = Form::new(window, cx, |form| {
        form.note("admin.contacts.admin.csvLimit")
            .file("file", "admin.contacts.admin.csvFile")
            .needed()
            .pick("department", "admin.contacts.admin.csvAudience", "", places);
    });
    let ask = asking(
        "admin.contacts.admin.csv",
        "admin.contacts.admin.csvPreview",
        cx,
    );
    let wrong = cx.text("admin.contacts.admin.csvInvalid");
    let work = move |api: &Api, given: &Given| {
        let path = given.file("file").ok_or_else(|| gone(wrong.clone()))?;
        let fits = fs::metadata(&path).is_ok_and(|about| about.len() <= LARGEST);
        let csv = fits.then(|| fs::read_to_string(&path).ok()).flatten();
        let mut input = ExternalImportInput {
            csv: csv.ok_or_else(|| gone(wrong.clone()))?,
            department_ids: given.some("department").map(|id| vec![id]),
            commit: Some(false),
        };
        let preview = api.call::<ExternalImport>(&input)?;
        input.commit = Some(true);
        Ok((input, preview))
    };
    board.ask_then(
        ask,
        form,
        window,
        cx,
        work,
        |board, (input, preview), window, cx| {
            confirm(board, input, preview, window, cx);
        },
    );
}
fn confirm(
    board: &mut Page,
    input: ExternalImportInput,
    preview: Preview,
    window: &mut Window,
    cx: &mut Context<Page>,
) {
    let counts =
        |added: i64, skipped: i64| [("count", added.into()), ("duplicates", skipped.into())];
    let summary = counts(preview.pending, preview.existing);
    let mut said = vec![
        cx.text_with("admin.contacts.admin.csvSummary", &summary)
            .to_string(),
    ];
    said.extend(
        preview
            .sample
            .iter()
            .map(|one| format!("{} {}", one.name, one.email)),
    );
    if preview.pending == 0 {
        return toast(said.remove(0), window, cx);
    }
    let form = Form::new(window, cx, |form| {
        for line in said {
            form.note_of(line);
        }
    });
    let ask = asking(
        "admin.contacts.admin.csv",
        "admin.contacts.admin.csvConfirm",
        cx,
    );
    let work = move |api: &Api, _: &Given| api.call::<ExternalImport>(&input);
    board.ask_then(
        ask,
        form,
        window,
        cx,
        work,
        move |board, done, window, cx| {
            let done = counts(done.created, done.existing);
            toast(
                cx.text_with("admin.contacts.admin.csvDone", &done),
                window,
                cx,
            );
            board.touched(cx);
        },
    );
}
