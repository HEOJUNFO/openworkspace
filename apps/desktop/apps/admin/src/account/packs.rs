//! Account, Language packs: the organization's own texts for the interface's languages, each version of them, and what
//! the check says before they are published.

use crate::{common::*, settings::value::LANGUAGES};
use ows_api::localization::{
    CatalogGet, CatalogGetInput, CatalogGetOutput as View, CatalogList, CatalogListInput,
    CatalogListOutput as Overview, CatalogPublish, CatalogPublishInput, CatalogRollback,
    CatalogRollbackInput, CatalogValidate, CatalogValidateInput, CatalogValidateOutput as Checked,
    catalog_list::Pack, catalog_publish::Entry as Text,
};
use ows_client::CallError;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs};

type Texts = BTreeMap<String, Text>;

/// A pack as a file: what the page writes, too, so that one made in either is read by both.
#[derive(Deserialize, Serialize)]
struct Bundle {
    #[serde(default)]
    locale: String,
    entries: Texts,
}

/// The texts of the open language as they are changed here, until they are published.
struct Draft {
    locale: String,
    texts: Texts,
    glossary: String,
    checked: Option<Checked>,
}
pub struct Packs {
    draft: Option<Draft>,
}
impl Made for Packs {
    fn new(_: &mut Window, _: &mut Context<Board<Self>>) -> Self {
        Self { draft: None }
    }
}

pub enum Read {
    All(Overview),
    /// A language, with nothing where the organization has no pack for it.
    One(String, Option<Box<View>>),
}

fn language_name(locale: &str) -> SharedString {
    let own = LANGUAGES.iter().find(|(tag, _)| *tag == locale);
    own.map_or(locale, |(_, name)| name).to_owned().into()
}
fn state_name(state: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.localization.packs.state.{state}"))
}
fn published(view: &View) -> Texts {
    let texts = view.entries.iter().map(|(id, text)| {
        let text = Text {
            source: text.source.clone(),
            text: text.text.clone(),
            reviewed: text.reviewed,
        };
        (id.clone(), text)
    });
    texts.collect()
}

/// What is being changed for a language: begun from what is published.
trait Drafts {
    fn draft_of(&mut self, locale: &str) -> &mut Draft;
}
impl Drafts for Board<Packs> {
    fn draft_of(&mut self, locale: &str) -> &mut Draft {
        let is_same = self
            .sheet
            .draft
            .as_ref()
            .is_some_and(|draft| draft.locale == locale);
        if !is_same {
            let view = match self.read.ready() {
                Some(Read::One(_, Some(view))) => Some(view),
                _ => None,
            };
            let texts = view.map(|view| published(view)).unwrap_or_default();
            let glossary = view.and_then(|view| view.current.glossary.clone());
            self.sheet.draft = Some(Draft {
                locale: locale.to_owned(),
                texts,
                glossary: glossary.unwrap_or_default(),
                checked: None,
            });
        }
        self.sheet.draft.as_mut().expect("it was just made")
    }
}

fn take_file(locale: String, window: &mut Window, cx: &mut Context<Board<Packs>>) {
    files::choose(
        false,
        window,
        cx,
        move |board: &mut Board<Packs>, paths, window, cx| {
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let wrong = cx.text("admin.packs.noPack");
            let work = move |_: &Api| {
                let content = fs::read_to_string(&path).map_err(|_| gone(wrong.clone()))?;
                serde_json::from_str::<Bundle>(&content).map_err(|_| gone(wrong.clone()))
            };
            board.act_then(
                window,
                cx,
                work,
                move |board, bundle: Bundle, window, cx| {
                    if !bundle.locale.is_empty() && bundle.locale != locale {
                        let words =
                            with("admin.packs.otherLanguage", "language", bundle.locale, cx);
                        return toast(words, window, cx);
                    }
                    let draft = board.draft_of(&locale);
                    draft.texts = bundle.entries;
                    draft.checked = None;
                    cx.notify();
                },
            );
        },
    );
}
fn change_text(
    board: &mut Board<Packs>,
    locale: String,
    id: String,
    text: Text,
    window: &mut Window,
    cx: &mut Context<Board<Packs>>,
) {
    let source = text.source.clone();
    let form = Form::new(window, cx, |form| {
        let source = with(
            "admin.localization.packs.source",
            "source",
            source,
            form.app(),
        );
        form.note_of(source)
            .lines("text", "admin.localization.packs.text", &text.text)
            .needed()
            .yes(
                "reviewed",
                "admin.localization.packs.reviewed",
                text.reviewed,
            );
    });
    let ask = Ask::new(id.clone(), cx.text("admin.packs.keep")).width(560.);
    let work = |_: &Api, given: &Given| Ok((given.text("text"), given.yes("reviewed")));
    board.ask_then(
        ask,
        form,
        window,
        cx,
        work,
        move |board, (words, reviewed), _, cx| {
            let draft = board.draft_of(&locale);
            let text = Text {
                source: text.source.clone(),
                text: words,
                reviewed,
            };
            draft.texts.insert(id.clone(), text);
            draft.checked = None;
            cx.notify();
        },
    );
}
fn change_glossary(
    board: &mut Board<Packs>,
    locale: String,
    window: &mut Window,
    cx: &mut Context<Board<Packs>>,
) {
    let now = board.draft_of(&locale).glossary.clone();
    let form = Form::new(window, cx, |form| {
        form.line("glossary", "admin.localization.packs.glossary", &now);
    });
    let ask = asking("admin.packs.glossary", "admin.packs.keep", cx);
    let work = |_: &Api, given: &Given| Ok(given.text("glossary"));
    board.ask_then(
        ask,
        form,
        window,
        cx,
        work,
        move |board, glossary, _, cx| {
            let draft = board.draft_of(&locale);
            draft.glossary = glossary;
            draft.checked = None;
            cx.notify();
        },
    );
}
fn check(
    board: &mut Board<Packs>,
    locale: String,
    window: &mut Window,
    cx: &mut Context<Board<Packs>>,
) {
    let draft = board.draft_of(&locale);
    let input = CatalogValidateInput {
        locale,
        entries: draft.texts.clone(),
        glossary: Some(draft.glossary.clone()).filter(|glossary| !glossary.is_empty()),
    };
    let work = move |api: &Api| api.call::<CatalogValidate>(&input);
    board.act_then(window, cx, work, |board, checked, _, cx| {
        if let Some(draft) = &mut board.sheet.draft {
            draft.checked = Some(checked);
        }
        cx.notify();
    });
}
/// Everyone who uses the language sees the texts at once: how many is said before.
fn publish(
    board: &mut Board<Packs>,
    locale: String,
    version: i64,
    window: &mut Window,
    cx: &mut Context<Board<Packs>>,
) {
    let draft = board.draft_of(&locale);
    let input = CatalogPublishInput {
        locale: locale.clone(),
        entries: draft.texts.clone(),
        glossary: Some(draft.glossary.clone()).filter(|glossary| !glossary.is_empty()),
        expected_version: version,
    };
    let given = [
        ("count", draft.texts.len().into()),
        ("language", language_name(&locale).to_string().into()),
    ];
    let words = (
        cx.text("admin.packs.publishTitle"),
        cx.text_with("admin.packs.publishLead", &given),
        cx.text("admin.localization.packs.publish"),
    );
    board.sure(words, false, "ui.saved", window, cx, move |api| {
        api.call::<CatalogPublish>(&input)
    });
}

impl Sheet for Packs {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["localization.catalog"];

    fn read(&self, route: &Route, _: &App) -> Reading<Read> {
        let locale = route.part(0).unwrap_or_default().to_owned();
        reading(move |api| {
            if locale.is_empty() {
                return Ok(Read::All(api.call::<CatalogList>(&CatalogListInput {})?));
            }
            let input = CatalogGetInput {
                locale: locale.clone(),
                version: None,
            };
            let view = match api.call::<CatalogGet>(&input) {
                Ok(view) => Some(Box::new(view)),
                Err(CallError::Refused(refused)) if refused.code == "not_found" => None,
                Err(error) => return Err(error),
            };
            Ok(Read::One(locale, view))
        })
    }
    fn title(&self, read: Option<&Read>, cx: &App) -> SharedString {
        match read {
            Some(Read::One(locale, _)) => language_name(locale),
            _ => cx.text("admin.localization.packs.title"),
        }
    }
    fn went(board: &mut Board<Self>, _: &mut Window, _: &mut Context<Board<Self>>) {
        board.sheet.draft = None;
    }
    fn draw(
        board: &Board<Self>,
        read: &Read,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        match read {
            Read::All(all) => draw_all(all, cx),
            Read::One(locale, view) => {
                let view = view.as_deref();
                Body::Parts(vec![
                    lead("admin.localization.packs.languageLead", cx),
                    draw_state(board, locale, view, cx),
                    draw_texts(board, locale, view, cx),
                    draw_history(locale, view, cx),
                ])
            }
        }
    }
}
fn draw_all(all: &Overview, cx: &mut Context<Board<Packs>>) -> Body {
    let columns = [
        ("admin.localization.packs.language", Some(230.)),
        ("admin.localization.packs.release", Some(170.)),
        ("admin.localization.packs.organizationPack", None),
        ("admin.organization.actions", Some(110.)),
    ];
    let is_managed = all.mode == "managed";
    let rows = all.languages.iter().map(|language| {
        let usable = language.bundled == "complete" || is_managed || language.pack.is_some();
        let pack = language.pack.as_ref().map(|pack| {
            let given = [
                ("version", pack.version.into()),
                ("entries", pack.entries.into()),
                ("reviewed", pack.reviewed.into()),
            ];
            cx.text_with("admin.localization.packs.version", &given)
        });
        let pack = pack.unwrap_or_else(|| {
            cx.text(if usable {
                "admin.localization.packs.none"
            } else {
                "admin.localization.packs.needsManaged"
            })
        });
        let locale = language.locale.clone();
        let manage = usable.then(|| {
            Button::new(SharedString::from(format!("manage {locale}")))
                .link()
                .small()
                .label(cx.text("admin.localization.packs.manage"))
                .on_click({
                    let locale = locale.clone();
                    move |_, window, cx| {
                        let place = ["admin", "p", "localization.packs", &locale];
                        open(Route::of(place), window, cx);
                    }
                })
                .named(format!("manage {locale}"))
                .into_any_element()
        });
        vec![
            two(language_name(&locale), locale, cx),
            words(state_name(&language.bundled, cx)),
            words(pack),
            manage.unwrap_or_else(|| div().into_any_element()),
        ]
    });
    let rows = rows.collect();
    let mode = if is_managed {
        "admin.localization.packs.mode.managed"
    } else {
        "admin.localization.packs.mode.bundled"
    };
    Body::Parts(vec![
        lead("admin.localization.packs.lead", cx),
        note("info", cx.text(mode), Tone::Plain, cx).into_any_element(),
        table(heads(&columns, cx), rows, cx).into_any_element(),
    ])
}
fn draw_state(
    board: &Board<Packs>,
    locale: &str,
    view: Option<&View>,
    cx: &mut Context<Board<Packs>>,
) -> AnyElement {
    let draft = board.sheet.draft.as_ref();
    let now = view.map(published).unwrap_or_default();
    let texts = draft.map_or(&now, |draft| &draft.texts);
    let glossary = view
        .and_then(|view| view.current.glossary.clone())
        .unwrap_or_default();
    let changed = draft.is_some_and(|draft| draft.texts != now || draft.glossary != glossary);
    let shown = draft.map_or(&glossary, |draft| &draft.glossary);
    let version = view.map_or(0, |view| view.current.version);
    let about = match view {
        Some(view) => {
            let given = [
                ("version", version.into()),
                (
                    "when",
                    at(&view.current.published_at, cx).to_string().into(),
                ),
            ];
            cx.text_with("admin.localization.packs.current", &given)
        }
        None => cx.text("admin.localization.packs.none"),
    };
    let reviewed = texts.values().filter(|text| text.reviewed).count();
    let counts = [
        ("entries", texts.len().into()),
        ("reviewed", reviewed.into()),
    ];
    let counts = cx.text_with("admin.localization.packs.entryCounts", &counts);
    let place = locale.to_owned();
    let edit = also(
        "glossary",
        "admin.packs.glossary",
        cx,
        move |board, window, cx| {
            change_glossary(board, place.clone(), window, cx);
        },
    );
    let place = locale.to_owned();
    let check = press("check", "admin.localization.packs.check", cx)
        .disabled(board.busy || texts.is_empty())
        .on_click(cx.listener(move |board, _, window, cx| check(board, place.clone(), window, cx)))
        .into_any_element();
    let place = locale.to_owned();
    let publish = press_first("publish", "admin.localization.packs.publish", cx)
        .disabled(board.busy || !changed || texts.is_empty())
        .on_click(cx.listener(move |board, _, window, cx| {
            publish(board, place.clone(), version, window, cx);
        }))
        .into_any_element();
    let checked = draft
        .and_then(|draft| draft.checked.as_ref())
        .map(|checked| {
            let given = [
                ("entries", checked.entries.into()),
                ("reviewed", checked.reviewed.into()),
            ];
            let head = checked.valid.then(|| {
                let words = cx.text_with("admin.localization.packs.valid", &given);
                note("check_circle", words, Tone::Good, cx)
            });
            let problems = checked.problems.iter().map(|one| (Tone::Bad, &one.message));
            let warnings = checked
                .warnings
                .iter()
                .map(|one| (Tone::Look, &one.message));
            let all = problems.chain(warnings);
            column()
                .gap(px(8.))
                .children(head)
                .children(all.map(|(tone, message)| note("warning", message.clone(), tone, cx)))
        });
    let mut rows = vec![(cx.text("admin.localization.packs.texts"), counts)];
    if !shown.is_empty() {
        rows.push((cx.text("admin.packs.glossary"), shown.clone().into()));
    }
    block(
        cx.text("admin.localization.packs.coverage"),
        Some(about),
        vec![edit, check, publish],
        cx,
    )
    .child(facts(rows, cx))
    .children(changed.then(|| note("edit", cx.text("admin.packs.changed"), Tone::Look, cx)))
    .children(checked)
    .into_any_element()
}
/// Rows are few enough to draw at once: the page shows as many.
const MOST: usize = 200;
fn draw_texts(
    board: &Board<Packs>,
    locale: &str,
    view: Option<&View>,
    cx: &mut Context<Board<Packs>>,
) -> AnyElement {
    let texts = match &board.sheet.draft {
        Some(draft) => draft.texts.clone(),
        None => view.map(published).unwrap_or_default(),
    };
    let place = locale.to_owned();
    let upload = also(
        "upload",
        "admin.localization.packs.upload",
        cx,
        move |_, window, cx| {
            take_file(place.clone(), window, cx);
        },
    );
    let (place, content) = (locale.to_owned(), texts.clone());
    let save = press("save-pack", "admin.packs.save", cx)
        .disabled(texts.is_empty())
        .on_click(cx.listener(move |_, _, window, cx| {
            let bundle = Bundle {
                locale: place.clone(),
                entries: content.clone(),
            };
            let content = serde_json::to_vec_pretty(&bundle).unwrap_or_default();
            files::keep(&format!("{place}.json"), content, window, cx);
        }))
        .into_any_element();
    let place = Route::of(["admin", "p", "localization.packs", locale]);
    let browser = also("in-browser", "admin.openInBrowser", cx, move |_, _, cx| {
        open_in_browser(&place, cx);
    });
    let count = texts.len();
    let rows = texts.into_iter().take(MOST).map(|(id, text)| {
        let mut under = vec![text.source.clone().into()];
        if !text.reviewed {
            under.push(cx.text("admin.localization.packs.draft"));
        }
        let (place, key, words) = (locale.to_owned(), id.clone(), text.clone());
        let name = SharedString::from(format!("edit {id}"));
        let edit = icon_button(name.clone(), "edit", cx.text("admin.change"))
            .on_click(cx.listener(move |board, _, window, cx| {
                change_text(board, place.clone(), key.clone(), words.clone(), window, cx);
            }))
            .named(name)
            .into_any_element();
        let (place, key) = (locale.to_owned(), id.clone());
        let name = SharedString::from(format!("remove {id}"));
        let remove = icon_button(
            name.clone(),
            "close",
            cx.text("admin.localization.packs.remove"),
        )
        .on_click(cx.listener(move |board, _, _, cx| {
            let draft = board.draft_of(&place);
            draft.texts.remove(&key);
            draft.checked = None;
            cx.notify();
        }))
        .named(name)
        .into_any_element();
        let title = format!("{id}: {}", text.text);
        line(None, title, under, vec![edit, remove], cx).into_any_element()
    });
    let rows: Parts = rows.collect();
    let more = (count > MOST).then(|| {
        quiet(
            counted("admin.localization.packs.more", count - MOST, cx),
            cx,
        )
    });
    block(
        cx.text("admin.localization.packs.texts"),
        Some(cx.text("admin.packs.fromFile")),
        vec![browser, save, upload],
        cx,
    )
    .child(lines(rows, cx))
    .children(more)
    .into_any_element()
}
fn draw_history(locale: &str, view: Option<&View>, cx: &mut Context<Board<Packs>>) -> AnyElement {
    let Some(view) = view else {
        return div().into_any_element();
    };
    let current = view.current.version;
    let columns = [
        ("admin.localization.packs.versionColumn", Some(190.)),
        ("admin.localization.packs.publishedBy", None),
        ("admin.localization.packs.publishedAt", Some(170.)),
        ("admin.localization.packs.texts", Some(190.)),
        ("admin.organization.actions", Some(130.)),
    ];
    let rows = view.history.iter().map(|pack: &Pack| {
        let mut name = pack.version.to_string();
        if let Some(restores) = pack.restores {
            let restores = [("version", restores.into())];
            let words = cx.text_with("admin.localization.packs.restores", &restores);
            name = format!("{name} \u{b7} {words}");
        }
        let counts = [
            ("entries", pack.entries.into()),
            ("reviewed", pack.reviewed.into()),
        ];
        let by = Known::of(cx).people.get(&pack.published_by);
        let by = by.map_or(&pack.published_by, |person| &person.name).clone();
        let input = CatalogRollbackInput {
            locale: locale.to_owned(),
            version: pack.version,
            expected_version: current,
        };
        let restore = (pack.version != current).then(|| {
            Button::new(SharedString::from(format!("restore {}", pack.version)))
                .link()
                .small()
                .label(cx.text("admin.localization.packs.restore"))
                .on_click(cx.listener(move |board, _, window, cx| {
                    let input = input.clone();
                    board.sheet.draft = None;
                    let words = (
                        cx.text("admin.packs.restoreTitle"),
                        cx.text("admin.packs.restoreLead"),
                        cx.text("admin.localization.packs.restore"),
                    );
                    board.sure(words, false, "ui.saved", window, cx, move |api| {
                        api.call::<CatalogRollback>(&input)
                    });
                }))
                .named(format!("restore {}", pack.version))
                .into_any_element()
        });
        vec![
            words(name),
            words(by),
            words(at(&pack.published_at, cx)),
            words(cx.text_with("admin.localization.packs.entryCounts", &counts)),
            restore.unwrap_or_else(|| div().into_any_element()),
        ]
    });
    let rows = rows.collect();
    block(
        cx.text("admin.localization.packs.history"),
        None,
        vec![],
        cx,
    )
    .child(table(heads(&columns, cx), rows, cx))
    .into_any_element()
}
