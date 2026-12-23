//! One mail to many, each with the name and the company of who gets it.

use super::{Composer, cards};
use crate::known::Addressee;
use crate::told;
use gpui::{App, Context, Div, Entity, Window, div, prelude::*, px};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
};
use ows_ui::{
    Named, Paints, Words, Workspace,
    parts::{column, icon_button, quiet, row},
    pick::choice_button,
};
use std::collections::BTreeMap;

struct Row {
    address: Entity<InputState>,
    name: Entity<InputState>,
    company: Entity<InputState>,
    _typed: Vec<gpui::Subscription>,
}
pub struct Merge {
    rows: Vec<Row>,
    /// Lines of a table that are pasted.
    csv: Entity<TextareaState>,
    pastes: bool,
    /// Whose mail is shown as it will be.
    shown: usize,
}

impl Merge {
    fn values(&self, cx: &App) -> Vec<[String; 3]> {
        let value = |field: &Entity<InputState>| field.read(cx).value().trim().to_owned();
        let rows = self.rows.iter();
        rows.map(|row| [value(&row.address), value(&row.name), value(&row.company)])
            .collect()
    }
    pub fn addresses(&self, cx: &App) -> Vec<String> {
        let all = self.values(cx).into_iter();
        all.map(|[address, ..]| address)
            .filter(|address| !address.is_empty())
            .collect()
    }
    pub fn wrong(&self, cx: &App) -> Option<String> {
        self.addresses(cx)
            .into_iter()
            .find(|address| !told::is_address(address))
    }
    pub fn recipients(&self, cx: &App) -> Vec<Addressee> {
        let all = self
            .values(cx)
            .into_iter()
            .filter(|[address, ..]| !address.is_empty());
        all.map(|[address, name, company]| Addressee {
            address,
            fields: Some(fields(&name, &company)),
        })
        .collect()
    }
}
fn fields(name: &str, company: &str) -> BTreeMap<String, String> {
    let fields = [("name", name), ("company", company)];
    fields
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .into()
}

/// Puts the values in the places a text leaves for them, `{{name}}`, as the server does.
fn filled(text: &str, fields: &BTreeMap<String, String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let Some(length) = rest[start..].find("}}") else {
            break;
        };
        let key = rest[start + 2..start + length].trim();
        let plain = |letter: char| letter.is_ascii_alphanumeric() || "_.-".contains(letter);
        let end = start + length + 2;
        if key.is_empty() || !key.chars().all(plain) {
            out.push_str(&rest[..start + 2]);
            rest = &rest[start + 2..];
            continue;
        }
        out.push_str(&rest[..start]);
        out.push_str(fields.get(&key.to_lowercase()).map_or("", String::as_str));
        rest = &rest[end..];
    }
    out + rest
}

/// The rows of a pasted table: address, name, company.
fn rows_of(csv: &str) -> Vec<[String; 3]> {
    let rows = csv.lines().map(|line| {
        let mut cells = line
            .split([',', '\t'])
            .map(|cell| cell.trim().trim_matches('"').to_owned());
        std::array::from_fn(|_| cells.next().unwrap_or_default())
    });
    rows.filter(|row: &[String; 3]| row[0].contains('@'))
        .collect()
}

impl Composer {
    /// From one mail to all to one for each, and back.
    pub(super) fn turn_merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.merge.take().is_none() {
            let chosen = self.everyone(cx);
            let hint = cx.text("mail.merge.csvPlaceholder");
            let mut merge = Merge {
                rows: vec![],
                csv: cx.new(|cx| TextareaState::new(window, cx).placeholder(hint)),
                pastes: false,
                shown: 0,
            };
            let rows = chosen
                .into_iter()
                .map(|address| [address, String::new(), String::new()]);
            let mut rows: Vec<_> = rows.collect();
            rows.resize(rows.len().max(1), Default::default());
            merge.rows = rows.iter().map(|row| self.row(row, window, cx)).collect();
            self.merge = Some(merge);
        }
        self.problem = None;
        cx.notify();
    }
    fn row(&self, values: &[String; 3], window: &mut Window, cx: &mut Context<Self>) -> Row {
        let hints = [
            "mail.merge.emailPlaceholder",
            "mail.merge.namePlaceholder",
            "mail.merge.companyPlaceholder",
        ];
        let mut typed = vec![];
        let [address, name, company] = std::array::from_fn(|at| {
            let hint = cx.text(hints[at]);
            let value = values[at].clone();
            let field = cx.new(|cx| {
                InputState::new(window, cx)
                    .default_value(value)
                    .placeholder(hint)
            });
            typed.push(cx.subscribe(&field, move |this, _, event, cx| {
                if let InputEvent::Change = event {
                    if at == 0 {
                        this.check_cards(cx);
                    }
                    cx.notify();
                }
            }));
            field
        });
        Row {
            address,
            name,
            company,
            _typed: typed,
        }
    }
    fn load_rows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(merge) = &self.merge else { return };
        let rows = rows_of(&merge.csv.read(cx).value());
        if rows.is_empty() {
            return;
        }
        let rows: Vec<_> = rows.iter().map(|row| self.row(row, window, cx)).collect();
        if let Some(merge) = &mut self.merge {
            merge.rows = rows;
            merge.pastes = false;
            merge.shown = 0;
            merge
                .csv
                .update(cx, |csv, cx| csv.set_value("", window, cx));
        }
        self.check_cards(cx);
        cx.notify();
    }

    pub(super) fn draw_merge(&self, cx: &mut Context<Self>) -> Option<Div> {
        let merge = self.merge.as_ref()?;
        let many = merge.rows.len() > 1;
        let rows = merge.rows.iter().enumerate().map(|(at, one)| {
            let cell = |name: &str, field| {
                let name = format!("{name} {}", at + 1);
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(field).small())
                    .named(name)
            };
            let away = many.then(|| {
                icon_button(("away-row", at), "close", cx.text("mail.merge.removeRow"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(merge) = &mut this.merge {
                            merge.rows.remove(at);
                            merge.shown = 0;
                        }
                        cx.notify();
                    }))
                    .named(format!("away-row {}", at + 1))
            });
            row()
                .gap(px(6.))
                .child(cell("row-address", &one.address))
                .child(cell("row-name", &one.name))
                .child(cell("row-company", &one.company))
                .children(away)
        });
        let rows: Vec<_> = rows.collect();
        let add = Button::new("add-row")
            .small()
            .outline()
            .label(cx.text("mail.merge.addRecipient"))
            .on_click(cx.listener(|this, _, window, cx| {
                let row = this.row(&Default::default(), window, cx);
                if let Some(merge) = &mut this.merge {
                    merge.rows.push(row);
                }
                cx.notify();
            }))
            .named("add-row");
        let paste = Button::new("paste-rows")
            .small()
            .ghost()
            .label(cx.text("mail.merge.importCsv"))
            .on_click(cx.listener(|this, _, _, cx| {
                if let Some(merge) = &mut this.merge {
                    merge.pastes = !merge.pastes;
                }
                cx.notify();
            }))
            .named("paste-rows");
        let pasted = merge.pastes.then(|| {
            let load = Button::new("load-rows")
                .small()
                .outline()
                .label(cx.text("mail.merge.applyCsv"))
                .on_click(cx.listener(|this, _, window, cx| this.load_rows(window, cx)))
                .named("load-rows");
            column()
                .gap(px(6.))
                .child(
                    div()
                        .relative()
                        .child(Textarea::new(&merge.csv).h(px(72.)))
                        .named("rows"),
                )
                .child(row().child(load))
        });
        Some(
            column()
                .relative()
                .gap(px(8.))
                .p(px(10.))
                .rounded(px(8.))
                .bg(cx.paint().surface_container)
                .child(quiet(cx.text("mail.merge.help"), cx))
                .children(rows)
                .child(row().gap(px(8.)).child(add).child(paste))
                .children(pasted)
                .children(self.draw_filled(merge, cx))
                .named("merge"),
        )
    }

    /// One of the mails as it will be.
    fn draw_filled(&self, merge: &Merge, cx: &mut Context<Self>) -> Option<Div> {
        let all = merge.values(cx);
        let [address, name, company] = all.get(merge.shown)?;
        if address.is_empty() {
            return None;
        }
        let fields = fields(name, company);
        let subject = filled(&self.subject.read(cx).value(), &fields);
        let origin = Workspace::of(cx).api.address().to_string();
        let text = filled(&self.editor.read(cx).rich().text, &fields);
        let (text, _) = cards::added(&text, None, &self.cards, &origin);
        let choices = all.iter().enumerate().map(|(at, [address, ..])| {
            let label = if address.is_empty() {
                format!("#{}", at + 1)
            } else {
                address.clone()
            };
            (at, label.into())
        });
        let view = cx.entity();
        let whose = (all.len() > 1).then(|| {
            choice_button(
                "shown-row",
                &merge.shown,
                choices.collect(),
                move |at, _, cx| {
                    view.update(cx, |this, cx| {
                        if let Some(merge) = &mut this.merge {
                            merge.shown = at;
                        }
                        cx.notify();
                    });
                },
            )
        });
        Some(
            column()
                .relative()
                .gap(px(4.))
                .p(px(8.))
                .rounded(px(6.))
                .bg(cx.paint().surface)
                .child(
                    row()
                        .justify_between()
                        .child(quiet(cx.text("mail.merge.preview"), cx))
                        .children(whose),
                )
                .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(subject))
                .child(div().child(text))
                .named("filled"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_filled_as_the_server_fills_them() {
        let fields = fields("Ada", "Acme");
        assert_eq!(
            filled("Hello {{name}} of {{ Company }}", &fields),
            "Hello Ada of Acme"
        );
        assert_eq!(filled("{{other}}!", &fields), "!");
        assert_eq!(
            filled("{{ not one }} {{name", &fields),
            "{{ not one }} {{name"
        );
    }

    #[test]
    fn a_pasted_table_is_read() {
        let rows = rows_of("email,name,company\nada@example.com, Ada, Acme\nbob@example.com\n\n");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], ["ada@example.com", "Ada", "Acme"]);
        assert_eq!(rows[1], ["bob@example.com", "", ""]);
    }
}
