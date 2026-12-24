//! Places in a spreadsheet: a worksheet, a table, a named range or a cell, chosen by name from the workbook that is
//! chosen above them. A step keeps their ids where it can, which stay when rows are put in or names change.

use super::{
    Editor, Fact,
    call::Action,
    form::{hint, labeled, link, of_reference, wrong},
};
use crate::model::{
    expression::is_expression,
    inputs::{Sheet, Target},
    put,
};
use gpui::{Context, Div, SharedString, Window, div, prelude::*, px};
use ows_api::Capability;
use ows_ui::{
    Named, Words,
    parts::{column, quiet},
};
use serde_json::{Value, json};
use std::rc::Rc;

/// A place that has a name in a workbook.
struct Range {
    /// `table` or `name`: the field that keeps it.
    field: &'static str,
    id: String,
    name: String,
    sheet: String,
    range: String,
}
impl Range {
    fn all(workbook: &Value) -> Vec<Self> {
        let of = |list: &str, field: &'static str| {
            let entries = workbook[list].as_array().cloned().unwrap_or_default();
            entries.into_iter().map(move |entry| {
                let text = |key: &str| entry[key].as_str().unwrap_or_default().to_owned();
                Self {
                    field,
                    id: text("id"),
                    name: text("name"),
                    sheet: text("sheet"),
                    range: text("range"),
                }
            })
        };
        let named = of("names", "name").filter(|range| !range.sheet.is_empty());
        named.chain(of("tables", "table")).collect()
    }
    fn key(&self) -> String {
        format!("{}:{}", self.field, self.id)
    }
}

pub fn sheets(workbook: &Value) -> Vec<(String, SharedString)> {
    let sheets = workbook["sheets"].as_array().into_iter().flatten();
    sheets
        .filter_map(|sheet| {
            Some((
                sheet["id"].as_str()?.to_owned(),
                sheet["name"].as_str()?.to_owned().into(),
            ))
        })
        .collect()
}

impl Editor {
    /// The worksheets, tables and named ranges of a spreadsheet.
    pub(super) fn workbook(&mut self, file: &str, cx: &mut Context<Self>) -> Fact {
        self.fact(ows_api::office::RangeList::ID, json!({ "id": file }), cx)
    }

    /// Takes some inputs of a step out and puts others in, as one change.
    pub(super) fn exchange(
        &mut self,
        base: &str,
        clear: &[&str],
        set: &[(&str, Value)],
        cx: &mut Context<Self>,
    ) {
        self.change(
            "",
            |definition| {
                for key in clear {
                    put(definition, &format!("{base}/{key}"), None);
                }
                for (key, value) in set {
                    put(definition, &format!("{base}/{key}"), Some(value.clone()));
                }
            },
            cx,
        );
    }

    /// The fields of a step that name a place in its spreadsheet. They are typed by hand where the workbook is known
    /// only when the flow runs, or where the person asks for it.
    pub(super) fn sheet_fields(
        &mut self,
        action: &Rc<Action>,
        sheet: Sheet,
        keys: &[&'static str],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let base = action.base.as_str();
        let input = self.at(base);
        let is_dynamic = |value: &Value| value.as_str().is_some_and(is_expression);
        let workbook = &input[sheet.file];
        let dynamic = is_dynamic(workbook);
        let file = workbook
            .as_str()
            .filter(|file| !dynamic && !file.is_empty())
            .map(str::to_owned);
        let form = column().w_full().gap(px(16.));
        // Such a step may name a document or slides too, which have no worksheets.
        let is_sheet = match &file {
            Some(file) if sheet.mixed => {
                let known = self
                    .fact(ows_api::drive::FileList::ID, json!({}), cx)
                    .ready();
                let known = known.as_ref().and_then(|known| known.as_array());
                known.is_some_and(|files| {
                    let mut files = files.iter();
                    files.any(|one| one["id"] == *file && Target::Workbook.accepts(one))
                })
            }
            file => file.is_some(),
        };
        let places = match file.filter(|_| is_sheet) {
            Some(file) => self.workbook(&file, cx),
            None => Fact::Failed,
        };
        let custom = dynamic
            || keys.iter().any(|key| {
                is_dynamic(&input[*key])
                    && (sheet.record || sheet.removal || matches!(*key, "sheet" | "sheetId"))
            });
        if !custom && matches!(places, Fact::Waiting) {
            return form.child(quiet(cx.text("flows.drive.loading"), cx));
        }
        let is_set = keys.iter().any(|key| input.get(*key).is_some());
        if !is_sheet && !dynamic && !sheet.creates && !is_set {
            return div();
        }
        let by_hand = format!("by hand {base}");
        let manual = self.manual.contains_key(&by_hand);
        let failed = is_sheet && matches!(places, Fact::Failed);
        let places = places.ready().filter(|_| !custom && !manual);
        let toggle = |id: &str, on: bool, cx: &mut Context<Self>| {
            let key = by_hand.clone();
            link("by-hand", "edit", cx.text(id))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if on {
                        this.manual.insert(key.clone(), String::new());
                    } else {
                        this.manual.remove(&key);
                    }
                    cx.notify();
                }))
                .named("by-hand")
        };
        let Some(places) = places else {
            let mut form = form
                .children(dynamic.then(|| hint(cx.text("flows.drive.dynamicSheet"), cx)))
                .children(failed.then(|| wrong(cx.text("flows.table.unreadable"), cx)));
            for key in keys {
                form = form.child(self.input(action, key, window, cx));
            }
            return form.children(manual.then(|| toggle("flows.drive.fromWorkbook", false, cx)));
        };

        let text = |key: &str| input[key].as_str().unwrap_or_default().to_owned();
        let known = sheets(&places);
        let (saved_id, saved_name) = match sheet.record {
            true => (text("sheet"), String::new()),
            false => (text("sheetId"), text("sheet")),
        };
        let selected = known.iter().find(|(id, name)| match saved_id.as_str() {
            "" => *name == saved_name,
            saved => id == saved,
        });
        let current = selected.or(known
            .first()
            .filter(|_| saved_id.is_empty() && saved_name.is_empty()));
        let current = current.map(|(id, _)| id.clone()).unwrap_or_default();
        let sheet_key = if sheet.by_id { "sheetId" } else { "sheet" };
        let ranges = Range::all(&places);
        let mut form = form;
        if !sheet.removal {
            let mut options = vec![(String::new(), cx.text("flows.panel.choose"))];
            if selected.is_none() && !saved_id.is_empty() {
                options.push((saved_id.clone(), cx.text("flows.drive.missingSheet")));
            }
            options.extend(known.clone());
            let chosen = selected.map_or(saved_id.clone(), |(id, _)| id.clone());
            let (place, all, names) = (base.to_owned(), keys.to_vec(), known.clone());
            let by_id = sheet.record || sheet.by_id;
            let choice = self.select(
                format!("{base}/{sheet_key}"),
                options,
                &chosen,
                cx,
                move |this, id, _, cx| {
                    let found = names.iter().find(|(known, _)| *known == id);
                    let next = found.map(|(id, name)| match by_id {
                        true => Value::from(id.clone()),
                        false => Value::from(name.to_string()),
                    });
                    let set: Vec<_> = next.map(|next| (sheet_key, next)).into_iter().collect();
                    this.exchange(&place, &all, &set, cx);
                },
            );
            let (place, all) = (base.to_owned(), keys.to_vec());
            let variable = (!sheet.record).then(|| {
                let words = json!({ "type": "string" });
                self.variable(sheet_key, &words, true, cx, move |this, one, _, cx| {
                    this.exchange(&place, &all, &[(sheet_key, of_reference(&one))], cx);
                })
            });
            let mark = if sheet.needs_sheet { " *" } else { "" };
            let label = format!("{}{mark}", cx.text("flows.range.worksheet"));
            let lost = selected.is_none() && !saved_name.is_empty();
            form = form.child(
                labeled(
                    label,
                    ows_ui::parts::row()
                        .gap(px(4.))
                        .child(choice)
                        .children(variable.flatten()),
                    cx,
                )
                .children(lost.then(|| hint(saved_name.clone(), cx))),
            );
        }
        let manual = toggle("flows.drive.manual", true, cx);
        if sheet.record || sheet.removal {
            let fits = ranges.into_iter().filter(|range| match sheet.removal {
                true => range.field == "name",
                false => saved_id.is_empty() || range.sheet == saved_id,
            });
            let fits: Vec<_> = fits.collect();
            let chosen = [("table", text("table")), ("name", text("name"))];
            let chosen = chosen.iter().find(|(_, id)| !id.is_empty());
            let chosen = chosen.map(|(field, id)| format!("{field}:{id}"));
            let chosen = chosen.unwrap_or_default();
            let mut options = vec![(String::new(), cx.text("flows.panel.choose"))];
            if !chosen.is_empty() && !fits.iter().any(|range| range.key() == chosen) {
                options.push((chosen.clone(), cx.text("flows.drive.missingRange")));
            }
            options.extend(fits.iter().map(|range| {
                let sheet = known.iter().find(|(id, _)| *id == range.sheet);
                let sheet = sheet.map(|(_, name)| name.to_string()).unwrap_or_default();
                let label = format!("{} \u{b7} {sheet} {}", range.name, range.range);
                (range.key(), label.into())
            }));
            let none = fits.is_empty();
            let (place, removal) = (base.to_owned(), sheet.removal);
            let choice = self.select(
                format!("{base}/table"),
                options,
                &chosen,
                cx,
                move |this, key, _, cx| {
                    let clear: &[&str] = if removal {
                        &["name"]
                    } else {
                        &["name", "table"]
                    };
                    let set = fits.iter().find(|range| range.key() == key).map(|range| {
                        let mut set = vec![(range.field, Value::from(range.id.clone()))];
                        if !removal {
                            set.push(("sheet", range.sheet.clone().into()));
                        }
                        set
                    });
                    this.exchange(&place, clear, &set.unwrap_or_default(), cx);
                },
            );
            let label = cx.text(if sheet.removal {
                "flows.drive.namedRange"
            } else {
                "flows.table.table"
            });
            let mut problem = None;
            for key in keys {
                problem = problem.or_else(|| self.problem_at(&format!("{base}/{key}"), cx));
            }
            return form.child(
                labeled(format!("{label} *"), choice, cx)
                    .children(none.then(|| hint(cx.text("flows.table.none"), cx)))
                    .children(problem)
                    .child(div().child(manual)),
            );
        }
        let form = form.child(div().child(manual));
        let addresses: Vec<_> = ranges
            .iter()
            .filter(|range| range.sheet == current && !range.range.is_empty())
            .map(|range| {
                let label = format!("{} \u{b7} {}", range.name, range.range);
                (range.range.clone(), SharedString::from(label))
            })
            .collect();
        let mut form = form;
        for key in keys {
            if matches!(*key, "sheet" | "sheetId") {
                continue;
            }
            form = form.child(self.input(action, key, window, cx));
            if addresses.is_empty() {
                continue;
            }
            let label = cx.text(match *key {
                "cell" => "flows.drive.startCell",
                "contextRange" => "flows.drive.context",
                _ => "flows.drive.address",
            });
            let mut options = vec![(String::new(), label)];
            options.extend(addresses.clone());
            let (place, key) = (format!("{base}/{key}"), *key);
            form = form.child(self.select(
                format!("address {place}"),
                options,
                "",
                cx,
                move |this, address, _, cx| {
                    if address.is_empty() {
                        return;
                    }
                    // A cell takes the first one of a range.
                    let value = match (key, address.split_once(':')) {
                        ("cell", Some((first, _))) => first.to_owned(),
                        _ => address,
                    };
                    this.put(&place, Some(value.into()), cx);
                },
            ));
        }
        form
    }
}
