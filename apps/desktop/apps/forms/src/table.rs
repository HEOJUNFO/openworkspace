//! A form that asks for the fields of a table: which table, and which of its fields. The answers go to its columns.

use crate::{Forms, place};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, StatefulInteractiveElement, Styled, Subscription, Window, div, px,
};
use gpui_component::{
    Disableable,
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
    menu::{DropdownMenu, PopupMenuItem},
    scroll::ScrollableElement,
};
use ows_api::{
    drive::{FileSearch, FileSearchInput, FileSearchOutput},
    forms::{
        FormCreateInput, FormFields, FormFieldsInput, FormFieldsOutput, form_create::Question,
        form_fields::Field,
    },
};
use ows_ui::{
    Calls, Loaded, Named, Words,
    parts::{
        Ask, column, empty, failed, field, icon_button, quiet, row, side_row, symbol, waiting_rows,
    },
};
use serde_json::json;

/// The longest title a form takes.
const TITLE: usize = 160;

/// The question that writes into a field of this type, or `None` for one no question fits.
fn question_type(field: &Field) -> Option<&'static str> {
    let choices = field.options.as_ref().is_some_and(|all| !all.is_empty());
    Some(match field.r#type.as_deref()? {
        "text" => "short_answer",
        "singleSelect" if choices => "multiple_choice",
        "multiSelect" if choices => "checkboxes",
        "number" => "number",
        "date" => "date",
        "currency" => "currency",
        "rating" => "rating",
        "email" => "email",
        "phone" => "phone",
        _ => return None,
    })
}
/// Why a field cannot be asked for.
fn refusal(field: &Field) -> &'static str {
    match field.r#type.as_deref() {
        Some("singleSelect" | "multiSelect") => "forms.fieldWithoutChoices",
        _ => "forms.fieldWithoutQuestion",
    }
}

/// `Sign-ups (Responses)` is the table of the form `Sign-ups`.
fn title_from(table: &str) -> String {
    let name = table.trim();
    let end = "(responses)";
    let at = name.len().saturating_sub(end.len());
    let name = match name.get(at..) {
        Some(last) if last.eq_ignore_ascii_case(end) => name[..at].trim(),
        _ => name,
    };
    name.chars().take(TITLE).collect()
}

/// The questions for the chosen fields, in the order of the table.
fn questions(fields: &[Field], chosen: &[String]) -> Vec<Question> {
    let mut questions = vec![];
    for field in fields {
        let (Some(id), Some(kind)) = (&field.id, question_type(field)) else {
            continue;
        };
        if !chosen.contains(id) {
            continue;
        }
        let at = questions.len();
        let options = field.options.iter().flatten().enumerate();
        let options: Vec<_> = options
            .map(|(option, label)| json!({ "id": format!("field-{at}-{option}"), "label": label }))
            .collect();
        questions.push(Question {
            id: format!("field-{at}"),
            order: at as i64,
            section_id: "sec-1".into(),
            base_field_id: Some(id.clone()),
            linked_field: Some(true),
            title: field.name.clone().unwrap_or_default(),
            r#type: kind.into(),
            options: (!options.is_empty()).then_some(options),
            ..Default::default()
        });
    }
    questions
}

struct FromTable {
    bases: Loaded<FileSearchOutput>,
    base: Option<String>,
    table: Option<String>,
    read: Loaded<FormFieldsOutput>,
    chosen: Vec<String>,
    title: Entity<InputState>,
    search: Entity<InputState>,
    turn: usize,
    _typed: Subscription,
}

impl Forms {
    pub(crate) fn ask_for_table(
        &mut self,
        base: Option<String>,
        table: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let dialog = cx.new(|cx| FromTable::new(base, table, window, cx));
        let (shown, this) = (dialog.clone(), cx.entity());
        Ask::new(cx.text("forms.fromTableTitle"), cx.text("forms.create"))
            .width(560.)
            .open(
                move |_, _| shown.clone().into_any_element(),
                move |window, cx| {
                    let Some(input) = dialog.read(cx).form(cx) else {
                        return false;
                    };
                    this.update(cx, |this, cx| this.make(input, window, cx));
                    true
                },
                window,
                cx,
            );
    }
}

impl FromTable {
    fn new(
        base: Option<String>,
        table: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let placeholder = cx.text("forms.search.tables");
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let title = cx.new(|cx| InputState::new(window, cx));
        let typed = cx.subscribe(&search, |this: &mut Self, _, event, cx| {
            if let InputEvent::Change = event {
                if this.base.is_none() {
                    this.read_bases(cx);
                }
                cx.notify();
            }
        });
        let mut this = Self {
            bases: Loaded::Waiting,
            base,
            table,
            read: Loaded::Waiting,
            chosen: vec![],
            title,
            search,
            turn: 0,
            _typed: typed,
        };
        if this.base.is_some() {
            this.read_fields(window, cx);
        } else {
            this.read_bases(cx);
        }
        this
    }

    fn read_bases(&mut self, cx: &mut Context<Self>) {
        let words = self.search.read(cx).value().trim().to_owned();
        let input = FileSearchInput {
            r#type: Some("base".into()),
            query: (!words.is_empty()).then_some(words),
            limit: Some(50),
            ..Default::default()
        };
        cx.read::<FileSearch>("bases", input, |this, answer, cx| {
            // A form writes into the table, so only one that may be edited can take it.
            this.bases.take(answer.map(|mut answer| {
                let files = &mut answer.files;
                files.retain(|file| file.role != "viewer" && file.role != "commenter");
                answer
            }));
            cx.notify();
        });
    }

    fn read_fields(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(base) = self.base.clone() else {
            return;
        };
        self.read = Loaded::Waiting;
        self.turn += 1;
        let turn = self.turn;
        let input = FormFieldsInput {
            base_file_id: base,
            table_id: self.table.clone(),
        };
        cx.call_in::<FormFields>(window, input, move |this, answer, window, cx| {
            if this.turn != turn {
                return;
            }
            if let Ok(answer) = &answer
                && this.title.read(cx).value().is_empty()
            {
                let title = title_from(&answer.name);
                this.title
                    .update(cx, |input, cx| input.set_value(title, window, cx));
            }
            this.read.take(answer);
            cx.notify();
        });
        cx.notify();
    }

    fn choose_base(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.base = Some(id);
        self.table = None;
        let placeholder = cx.text("forms.search.fields");
        self.search.update(cx, |search, cx| {
            search.set_value("", window, cx);
            search.set_placeholder(placeholder, window, cx);
        });
        self.read_fields(window, cx);
    }

    /// The form that would be made, once a table, a field and a title are there.
    fn form(&self, cx: &App) -> Option<FormCreateInput> {
        let read = self.read.ready()?;
        let title = self.title.read(cx).value().trim().to_owned();
        let questions = questions(&read.fields, &self.chosen);
        (!title.is_empty() && !questions.is_empty()).then(|| FormCreateInput {
            title,
            base_file_id: self.base.clone(),
            table_id: Some(read.table_id.clone()),
            questions: Some(questions),
            ..Default::default()
        })
    }

    fn draw_bases(&self, cx: &mut Context<Self>) -> AnyElement {
        let bases = match &self.bases {
            Loaded::Waiting => return waiting_rows(5).into_any_element(),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, _, cx| {
                    this.bases = Loaded::Waiting;
                    this.read_bases(cx);
                });
                return failed(error, retry, cx).into_any_element();
            }
            Loaded::Ready(bases) => &bases.files,
        };
        if bases.is_empty() {
            return empty(
                "dataset",
                cx.text("forms.noTables"),
                Some(cx.text("forms.noTablesLead")),
                cx,
            )
            .named("no-tables")
            .into_any_element();
        }
        column()
            .children(bases.iter().map(|base| {
                let id = base.id.clone();
                side_row(SharedString::from(id.clone()), false, cx)
                    .child(symbol("dataset").size(px(18.)))
                    .child(div().flex_1().truncate().child(base.name.clone()))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.choose_base(id.clone(), window, cx);
                    }))
                    .named(format!("base {}", base.name))
            }))
            .into_any_element()
    }

    fn draw_table(&self, read: &FormFieldsOutput, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity();
        let tables = read.tables.clone();
        let choice = (tables.len() > 1).then(|| {
            icon_button("table", "keyboard_arrow_down", cx.text("forms.dataTable")).dropdown_menu(
                move |mut menu, _, _| {
                    for table in &tables {
                        let (Some(id), Some(name)) = (table.id.clone(), table.name.clone()) else {
                            continue;
                        };
                        let this = this.clone();
                        let item = PopupMenuItem::new(name);
                        menu = menu.item(item.on_click(move |_, window, cx| {
                            this.update(cx, |this, cx| {
                                this.table = Some(id.clone());
                                this.chosen.clear();
                                this.read_fields(window, cx);
                            });
                        }));
                    }
                    menu
                },
            )
        });
        row()
            .gap(px(8.))
            .child(symbol("dataset").size(px(18.)))
            .child(div().min_w_0().truncate().child(read.name.clone()))
            .child(quiet(read.table_name.clone(), cx))
            .children(choice.map(|choice| div().named("tables").child(choice)))
            .into_any_element()
    }

    fn draw_fields(&self, read: &FormFieldsOutput, cx: &mut Context<Self>) -> AnyElement {
        let words = self.search.read(cx).value().trim().to_lowercase();
        let shown: Vec<_> = read
            .fields
            .iter()
            .filter(|field| {
                let name = field.name.as_deref().unwrap_or_default();
                name.to_lowercase().contains(&words)
            })
            .collect();
        if shown.is_empty() {
            return quiet(cx.text("forms.noFields"), cx).into_any_element();
        }
        let askable: Vec<String> = shown
            .iter()
            .filter(|field| question_type(field).is_some())
            .filter_map(|field| field.id.clone())
            .collect();
        let all = !askable.is_empty() && askable.iter().all(|id| self.chosen.contains(id));
        let every = row()
            .justify_between()
            .child(
                Checkbox::new("every")
                    .label(cx.text("forms.allFields"))
                    .checked(all)
                    .disabled(askable.is_empty())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.chosen.retain(|id| !askable.contains(id));
                        if !all {
                            this.chosen.extend(askable.iter().cloned());
                        }
                        cx.notify();
                    }))
                    .named("every"),
            )
            .child(quiet(
                cx.text_with("forms.chosenFields", &[("count", self.chosen.len().into())]),
                cx,
            ));
        let lines = shown.into_iter().map(|field| {
            let id = field.id.clone().unwrap_or_default();
            let name = field.name.clone().unwrap_or_default();
            let can = question_type(field).is_some();
            let (toggled, ticked) = (id.clone(), self.chosen.contains(&id));
            row()
                .gap(px(8.))
                .h(px(34.))
                .child(
                    Checkbox::new(SharedString::from(id))
                        .label(name.clone())
                        .checked(ticked)
                        .disabled(!can)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if ticked {
                                this.chosen.retain(|id| *id != toggled);
                            } else {
                                this.chosen.push(toggled.clone());
                            }
                            cx.notify();
                        }))
                        .named(format!("field {name}")),
                )
                .children((!can).then(|| quiet(cx.text(refusal(field)), cx)))
        });
        column()
            .gap(px(4.))
            .child(every)
            .child(
                div()
                    .h(px(220.))
                    .child(column().size_full().overflow_y_scrollbar().children(lines)),
            )
            .child(quiet(cx.text("forms.fieldsLead"), cx))
            .into_any_element()
    }
}

impl Render for FromTable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let search = place(
            "search-fields",
            Input::new(&self.search).prefix(symbol("search").size(px(18.))),
        );
        let body = column().gap(px(12.)).named("from-table-dialog");
        if self.base.is_none() {
            return body
                .child(quiet(cx.text("forms.chooseTable"), cx))
                .child(search)
                .child(
                    div().h(px(300.)).child(
                        div()
                            .id("bases")
                            .size_full()
                            .overflow_y_scrollbar()
                            .child(self.draw_bases(cx)),
                    ),
                );
        }
        match &self.read {
            Loaded::Waiting => body.child(waiting_rows(5)),
            Loaded::Failed(error) => {
                let retry = cx.listener(|this, _, window, cx| this.read_fields(window, cx));
                body.child(failed(error, retry, cx))
            }
            Loaded::Ready(read) => body
                .child(self.draw_table(read, cx))
                .child(field(
                    cx.text("forms.title"),
                    place("form-title", Input::new(&self.title)),
                    cx,
                ))
                .child(search)
                .child(self.draw_fields(read, cx)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(id: &str, kind: &str, options: &[&str]) -> Field {
        Field {
            id: Some(id.into()),
            name: Some(id.to_uppercase()),
            r#type: Some(kind.into()),
            primary: None,
            options: Some(options.iter().map(|option| option.to_string()).collect()),
        }
    }

    #[test]
    fn the_title_leaves_out_what_a_response_table_adds() {
        assert_eq!(title_from("Sign-ups (Responses) "), "Sign-ups");
        assert_eq!(title_from("Stock"), "Stock");
        assert_eq!(title_from("\u{62a5}\u{540d}"), "\u{62a5}\u{540d}");
        assert_eq!(title_from(&"a".repeat(200)).len(), TITLE);
    }

    #[test]
    fn chosen_fields_become_questions() {
        let fields = [
            field("name", "text", &[]),
            field("size", "singleSelect", &["S", "M"]),
            field("tags", "multiSelect", &[]),
            field("sum", "formula", &[]),
            field("due", "date", &[]),
        ];
        let chosen = ["due", "size", "tags", "sum"].map(str::to_owned);
        let asked = questions(&fields, &chosen);
        let kinds: Vec<_> = asked.iter().map(|one| one.r#type.as_str()).collect();
        assert_eq!(kinds, ["multiple_choice", "date"]);
        assert_eq!(asked[0].options.as_ref().map(Vec::len), Some(2));
        assert_eq!(asked[1].order, 1);
        assert_eq!(refusal(&fields[2]), "forms.fieldWithoutChoices");
        assert_eq!(refusal(&fields[3]), "forms.fieldWithoutQuestion");
    }
}
