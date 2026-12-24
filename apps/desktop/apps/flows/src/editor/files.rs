//! Files in the panel. A step keeps a file's id, chosen from Drive or taken from a link that is pasted; a variable
//! stays an expression until the flow runs as its owner.

use super::{
    Editor, Fact,
    form::{hint, labeled, link, listed, of_reference, reference, wrong},
    text::{Kind, Line},
};
use crate::{
    choose::{Offer, choose},
    model::{
        expression::is_expression,
        inputs::{self, Target},
        variables::types,
    },
};
use gpui::{App, Context, Div, SharedString, Window, div, prelude::*, px};
use ows_api::Capability;
use ows_ui::{
    Named, Paints, When, Words, Workspace,
    parts::{column, icon_button, row, symbol},
};
use serde_json::{Value, json};
use std::rc::Rc;

/// A field that holds files: which, how many, and where what is chosen goes.
pub struct Files {
    /// Its name, which is the pointer of its value where it has one.
    pub key: String,
    pub target: Target,
    pub label: SharedString,
    pub hint: Option<SharedString>,
    pub required: bool,
    /// How many it holds at most; none for a field of one file.
    pub many: Option<u64>,
    pub value: Value,
}

pub fn icon(kind: &str) -> &'static str {
    match kind {
        "folder" | "project" => "folder",
        "sheet" | "base" => "table",
        "slide" => "slideshow",
        "image" => "image",
        "board" => "dashboard",
        "upload" => "draft",
        _ => "description",
    }
}

type Write = Rc<dyn Fn(&mut Editor, Option<Value>, &mut Context<Editor>)>;
type Add = Rc<dyn Fn(&mut Editor, Value, &mut Context<Editor>)>;

impl Editor {
    fn files(&mut self, cx: &mut Context<Self>) -> Fact {
        self.fact(ows_api::drive::FileList::ID, json!({}), cx)
    }
    pub(super) fn file_name(&mut self, id: &str, cx: &mut Context<Self>) -> Option<SharedString> {
        let files = self.files(cx).ready()?;
        let file = files.as_array()?.iter().find(|file| file["id"] == id)?;
        file["name"].as_str().map(|name| name.to_owned().into())
    }

    /// Chooses a file of the person's Drive by its name.
    pub(super) fn choose_file(
        &mut self,
        target: Target,
        without: &[Value],
        window: &mut Window,
        cx: &mut Context<Self>,
        chosen: impl Fn(&mut Self, Value, &mut Context<Self>) + 'static,
    ) {
        let Some(files) = self.files(cx).ready() else {
            return;
        };
        let files = files.as_array().map(Vec::as_slice).unwrap_or_default();
        let name = |id: &Value| {
            let file = files.iter().find(|file| file["id"] == *id)?;
            file["name"].as_str()
        };
        let mut fit: Vec<_> = files
            .iter()
            .filter(|file| target.accepts(file) && !without.contains(&file["id"]))
            .collect();
        fit.sort_by(|a, b| {
            let at = |file: &Value| file["modifiedAt"].as_f64().unwrap_or_default();
            at(b).total_cmp(&at(a))
        });
        let clock = cx.clock();
        let offers = fit.into_iter().filter_map(|file| {
            let when = clock.day(file["modifiedAt"].as_f64()? as i64);
            let line = match name(&file["parentId"]) {
                Some(folder) => format!("{folder} \u{b7} {when}"),
                None => when.to_string(),
            };
            let offer = Offer::new(file["id"].as_str()?, file["name"].as_str()?.to_owned());
            Some(offer.line(line).icon(icon(file["kind"].as_str()?)))
        });
        let offers = offers.collect();
        let view = cx.entity();
        let title = cx.text(match target {
            Target::Folder => "flows.drive.chooseFolder",
            _ => "flows.drive.choose",
        });
        let chosen = move |id: String, _: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| chosen(this, id.into(), cx));
        };
        let hint = cx.text("flows.choose.search");
        choose(title, hint, offers, chosen, window, cx);
    }

    pub(super) fn drive(
        &mut self,
        files: Files,
        write: impl Fn(&mut Self, Option<Value>, &mut Context<Self>) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let Files {
            key,
            target,
            label,
            hint: said,
            required,
            many,
            value,
        } = files;
        let write: Write = Rc::new(write);
        let mark = if required { " *" } else { "" };
        let mut form = column().w_full().gap(px(6.));
        form = form.children(said.map(|text| hint(text, cx)));
        // A variable may be the whole list.
        if let Some(whole) = reference(&value).filter(|_| many.is_some()) {
            let chip = self.chip(&key, &whole, cx, move |this, _, cx| write(this, None, cx));
            return labeled(format!("{label}{mark}"), form.child(chip), cx);
        }
        let chosen = match &value {
            Value::String(text) if text.is_empty() => vec![],
            Value::String(_) => vec![value.clone()],
            value => listed(value).unwrap_or_default(),
        };
        let paint = cx.paint();
        let known = self.files(cx);
        let failed = matches!(known, Fact::Failed);
        let known = known.ready();
        let mut lost = failed && !chosen.is_empty();
        for (index, id) in chosen.iter().enumerate() {
            let name = format!("{key}/{index}");
            let rest: Vec<_> = chosen
                .iter()
                .enumerate()
                .filter(|(at, _)| *at != index)
                .map(|(_, id)| id.clone())
                .collect();
            let write = write.clone();
            let remove = move |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
                write(this, (!rest.is_empty()).then(|| rest.clone().into()), cx);
            };
            if let Some(reference) = reference(id) {
                form = form.child(self.chip(&name, &reference, cx, remove));
                continue;
            }
            let text = id.as_str().unwrap_or_default();
            let files = known.as_ref().and_then(|files| files.as_array());
            let file = files.and_then(|files| files.iter().find(|file| file["id"] == *id));
            lost |= known.is_some() && file.is_none() && !is_expression(text);
            let title: SharedString = match file.and_then(|file| file["name"].as_str()) {
                Some(name) => name.to_owned().into(),
                None if is_expression(text) => text.to_owned().into(),
                None => cx.text("flows.drive.reference"),
            };
            let kind = file.and_then(|file| file["kind"].as_str());
            let said = cx.text_with("flows.drive.remove", &[("name", title.to_string().into())]);
            let button = SharedString::from(format!("remove {name}"));
            form = form.child(
                row()
                    .gap(px(8.))
                    .px(px(10.))
                    .py(px(4.))
                    .rounded(px(8.))
                    .bg(paint.surface_container)
                    .child(symbol(icon(kind.unwrap_or_default())).size(px(18.)))
                    .child(div().flex_1().min_w_0().truncate().child(title.clone()))
                    .when(self.is_editable(), |line| {
                        line.child(
                            icon_button(button.clone(), "close", said)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    remove(this, window, cx);
                                }))
                                .named(button),
                        )
                    })
                    .named(format!("file {title}")),
            );
        }
        if lost {
            form = form.child(wrong(cx.text("flows.drive.unavailable"), cx));
        }
        let problem = self.problem_at(&key, cx);
        if !self.is_editable() {
            return labeled(format!("{label}{mark}"), form, cx).children(problem);
        }
        let room = many.map_or(chosen.is_empty(), |most| (chosen.len() as u64) < most);
        let (is_list, before) = (many.is_some(), chosen.clone());
        let add = {
            let write = write.clone();
            Rc::new(move |this: &mut Self, id: Value, cx: &mut Context<Self>| {
                let next = if is_list {
                    before.iter().cloned().chain([id]).collect()
                } else {
                    id
                };
                write(this, Some(next), cx);
            })
        };
        let choose_label = cx.text(match (target, room) {
            (Target::Folder, true) => "flows.drive.chooseFolder",
            (Target::Folder, false) => "flows.drive.changeFolder",
            (_, true) => "flows.drive.choose",
            (_, false) => "flows.drive.change",
        });
        let mut actions = row().gap(px(4.)).flex_wrap();
        if room || !is_list {
            let (more, known) = (add.clone(), chosen.clone());
            let name = SharedString::from(format!("choose {key}"));
            actions = actions.child(
                link(name.clone(), "folder", choose_label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let add = more.clone();
                        this.choose_file(target, &known, window, cx, move |this, id, cx| {
                            add(this, id, cx);
                        });
                    }))
                    .named(name),
            );
            let paste = format!("paste {key}");
            let (head, open) = self.disclosure(&paste, cx.text("flows.drive.link"), cx);
            actions = actions.child(head);
            if open {
                form = form.child(self.pasted(&paste, target, &chosen, add.clone(), window, cx));
            }
            // A list may be one variable as long as nothing else is in it.
            let whole = is_list && chosen.is_empty();
            let fits: Vec<_> = self
                .variables
                .iter()
                .filter(|variable| {
                    let kinds = types(&variable.schema);
                    kinds.is_empty()
                        || kinds.contains(&"string")
                        || whole
                            && kinds.contains(&"array")
                            && variable.schema["items"]["type"] == "string"
                })
                .cloned()
                .collect();
            let lists: Vec<_> = fits
                .iter()
                .filter(|variable| types(&variable.schema).contains(&"array"))
                .map(|variable| variable.reference.clone())
                .collect();
            actions =
                actions.children(
                    self.choice_of(&key, fits, true, cx, move |this, one, _, cx| {
                        let value = of_reference(&one);
                        if lists.contains(&one) {
                            write(this, Some(value), cx);
                        } else {
                            add(this, value, cx);
                        }
                    }),
                );
        }
        labeled(format!("{label}{mark}"), form.child(actions), cx).children(problem)
    }

    /// A field for a link to a file of this workspace, which Enter takes.
    fn pasted(
        &mut self,
        key: &str,
        target: Target,
        chosen: &[Value],
        add: Add,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let text = self.manual.get(key).cloned().unwrap_or_default();
        let place = format!("wrong {key}");
        let problem = self.manual.get(&place).cloned();
        let (name, chosen) = (key.to_owned(), chosen.to_vec());
        let typed = self.typed(
            Line::new(&format!("link {key}"), Kind::Name, text.into())
                .hint(cx.text("flows.drive.paste")),
            move |this, value, cx| {
                let text = value.as_ref().and_then(Value::as_str).unwrap_or_default();
                if text.trim().is_empty() {
                    return;
                }
                let address = Workspace::of(cx).api.address().to_string();
                let found = inputs::file_id(text, &address);
                let files = this.files(cx).ready();
                let files = files.as_ref().and_then(|files| files.as_array());
                let file = |id: &str| files?.iter().find(|file| file["id"] == id);
                let refused = match &found {
                    None => Some("flows.drive.invalidLink"),
                    Some(id) if chosen.contains(&id.as_str().into()) => {
                        Some("flows.drive.duplicate")
                    }
                    Some(id) => match file(id) {
                        None => Some("flows.drive.unavailable"),
                        Some(file) if !target.accepts(file) => Some("flows.drive.wrongKind"),
                        Some(_) => None,
                    },
                };
                match (refused, found) {
                    (Some(refused), _) => {
                        // What was pasted stays, to be corrected.
                        this.manual.insert(name.clone(), text.to_owned());
                        this.manual.insert(place.clone(), refused.to_owned());
                    }
                    (None, Some(id)) => {
                        this.manual.remove(&place);
                        this.manual.remove(&name);
                        add(this, id.into(), cx);
                    }
                    _ => {}
                }
                cx.notify();
            },
            window,
            cx,
        );
        column()
            .w_full()
            .gap(px(4.))
            .child(typed)
            .children(problem.map(|id| wrong(cx.text(&id), cx)))
    }
}
