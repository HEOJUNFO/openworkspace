//! The classification labels of a file, with the values of their fields. The page's `FileLabelsEditor.tsx`.

use crate::{
    details::section,
    file::File,
    form::{Offer, hint, problem, select, tick},
};
use gpui::{
    AnyElement, AppContext, Context, Div, Entity, IntoElement, Render, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, Sizable,
    button::{Button, ButtonVariants},
    date_picker::{DatePicker, DatePickerState},
    input::{Input, InputState},
};
use jiff::civil::Date;
use ows_api::drive::{
    FileLabelList, FileLabelListInput, FileLabelRemove, FileLabelRemoveInput, FileLabelSet,
    FileLabelSetInput, LabelDefinitionList, LabelDefinitionListInput,
    file_list::Label,
    label_definition_list::{Definition, Field},
};
use ows_ui::{
    Calls, Loaded, Named, Paints, When, Words,
    parts::{chip, column, field as line, quiet, row},
};
use serde_json::{Map, Value};

/// What a field of the label that is being given holds until it is saved.
enum Entry {
    Text(Entity<InputState>),
    Day(Entity<DatePickerState>),
    Choice(String),
    Yes(bool),
}
struct Draft {
    definition: Definition,
    entries: Vec<(Field, Entry)>,
}

pub struct Labels {
    file: File,
    attached: Loaded<Vec<Label>>,
    definitions: Vec<Definition>,
    draft: Option<Draft>,
    busy: bool,
    said: Option<Result<SharedString, SharedString>>,
    _follow: Subscription,
}

fn field_id(field: &Field) -> &str {
    field.id.as_deref().unwrap_or(&field.name)
}

impl Labels {
    pub fn new(file: File, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut this = Self {
            file,
            attached: Loaded::Waiting,
            definitions: vec![],
            draft: None,
            busy: false,
            said: None,
            _follow: cx.follow(&["drive.label.", "drive.file.", "files."], Self::read),
        };
        this.read(cx);
        this
    }
    pub fn tell(&mut self, file: File, cx: &mut Context<Self>) {
        self.file = file;
        cx.notify();
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let id = self.file.id.clone();
        let input = FileLabelListInput { id: id.clone() };
        cx.read::<FileLabelList>(&id, input, |this, answer, _| this.attached.take(answer));
        let input = LabelDefinitionListInput {
            include_archived: None,
        };
        cx.read::<LabelDefinitionList>("", input, |this, answer, _| {
            if let Ok(definitions) = answer {
                this.definitions = definitions;
            }
        });
    }

    /// Starts giving a label, or changing the values of one the file has.
    fn begin(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.said = None;
        let Some(definition) = self.definitions.iter().find(|one| one.id == id).cloned() else {
            self.draft = None;
            return cx.notify();
        };
        let values = self
            .attached
            .ready()
            .and_then(|labels| labels.iter().find(|label| label.label_id == id))
            .map(|label| label.values.clone())
            .unwrap_or_default();
        let entries = definition
            .fields
            .iter()
            .map(|field| {
                let value = values.get(field_id(field));
                let text = value.map(plain).unwrap_or_default();
                let entry = match field.r#type.as_str() {
                    "boolean" => Entry::Yes(value.and_then(Value::as_bool) == Some(true)),
                    "selection" => Entry::Choice(text),
                    "date" => Entry::Day(cx.new(|cx| {
                        let mut state = DatePickerState::new(window, cx);
                        if let Ok(day) = text.parse::<Date>() {
                            state.set_date(day, window, cx);
                        }
                        state
                    })),
                    _ => Entry::Text(cx.new(|cx| InputState::new(window, cx).default_value(text))),
                };
                (field.clone(), entry)
            })
            .collect();
        self.draft = Some(Draft {
            definition,
            entries,
        });
        cx.notify();
    }

    fn values(&self, cx: &Context<Self>) -> Result<Map<String, Value>, SharedString> {
        let mut values = Map::new();
        for (field, entry) in self.draft.iter().flat_map(|draft| &draft.entries) {
            let value = match entry {
                Entry::Yes(yes) => Value::from(*yes),
                Entry::Choice(id) if id.is_empty() => continue,
                Entry::Choice(id) => Value::from(id.clone()),
                Entry::Day(state) => match state.read(cx).date().start() {
                    Some(day) => Value::from(day.to_string()),
                    None => continue,
                },
                Entry::Text(input) => {
                    let text = input.read(cx).value().trim().to_owned();
                    if text.is_empty() {
                        continue;
                    }
                    if field.r#type == "integer" {
                        let number: i64 = text.parse().map_err(|_| {
                            let name = field.name.as_str();
                            cx.text_with("drive.labels.invalidInteger", &[("field", name.into())])
                        })?;
                        Value::from(number)
                    } else {
                        Value::from(text)
                    }
                }
            };
            values.insert(field_id(field).to_owned(), value);
        }
        Ok(values)
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = &self.draft else {
            return;
        };
        let values = match self.values(cx) {
            Ok(values) => values,
            Err(text) => {
                self.said = Some(Err(text));
                return cx.notify();
            }
        };
        let input = FileLabelSetInput {
            id: self.file.id.clone(),
            label_id: draft.definition.id.clone(),
            values: Some(Value::Object(values)),
        };
        self.busy = true;
        cx.call::<FileLabelSet>(input, |this, answer, cx| {
            this.busy = false;
            this.said = Some(match answer {
                Ok(_) => {
                    this.draft = None;
                    Ok(cx.text("drive.labels.saved"))
                }
                Err(error) => Err(cx.problem(&error)),
            });
            this.read(cx);
        });
        cx.notify();
    }
    fn remove(&mut self, id: String, cx: &mut Context<Self>) {
        self.busy = true;
        let input = FileLabelRemoveInput {
            id: self.file.id.clone(),
            label_id: id.clone(),
        };
        cx.call::<FileLabelRemove>(input, move |this, answer, cx| {
            this.busy = false;
            this.said = Some(match answer {
                Ok(_) => {
                    if let Some(labels) = this.attached.ready_mut() {
                        labels.retain(|label| label.label_id != id);
                    }
                    Ok(cx.text("drive.labels.removed"))
                }
                Err(error) => Err(cx.problem(&error)),
            });
            this.read(cx);
        });
        cx.notify();
    }

    /// The value of a field, in words.
    fn shown(&self, label: &Label, id: &str, value: &Value, cx: &Context<Self>) -> SharedString {
        let field = self
            .definitions
            .iter()
            .find(|one| one.id == label.label_id)
            .and_then(|one| one.fields.iter().find(|field| field_id(field) == id));
        if let Value::Bool(yes) = value {
            return cx.text(if *yes {
                "drive.labels.yes"
            } else {
                "drive.labels.no"
            });
        }
        let text = plain(value);
        let option = field
            .and_then(|field| field.options.as_ref())
            .and_then(|options| options.iter().find(|one| one.id.as_ref() == Some(&text)));
        if let Some(option) = option {
            return option.label.clone().into();
        }
        match (field.map(|field| field.r#type.as_str()), text.parse()) {
            (Some("date"), Ok(day)) => cx.clock().date_of(day).into(),
            _ => text.into(),
        }
    }

    fn draw_label(&self, label: &Label, cx: &mut Context<Self>) -> Div {
        let (id, removed) = (label.label_id.clone(), label.label_id.clone());
        let may = self.file.capabilities.can_edit;
        let names = self
            .definitions
            .iter()
            .find(|one| one.id == label.label_id)
            .map(|one| one.fields.clone())
            .unwrap_or_default();
        let values: Vec<_> = label
            .values
            .as_object()
            .into_iter()
            .flatten()
            .map(|(id, value)| {
                let name = names
                    .iter()
                    .find(|field| field_id(field) == id)
                    .map_or(id.clone(), |field| field.name.clone());
                (name, self.shown(label, id, value, cx))
            })
            .collect();
        let (ground, ink) = colors(label.color.as_deref(), cx);
        column()
            .gap(px(4.))
            .child(
                row()
                    .gap(px(4.))
                    .child(chip(label.label_name.clone(), ground, ink))
                    .child(div().flex_1())
                    .when(may && label.state == "active", |row| {
                        let text = cx.text("drive.labels.editValues");
                        row.child(
                            Button::new(SharedString::from(format!("edit {id}")))
                                .ghost()
                                .xsmall()
                                .label(text)
                                .disabled(self.busy)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.begin(&id, window, cx);
                                }))
                                .named(format!("edit label {}", label.label_name)),
                        )
                    })
                    .when(may, |row| {
                        let text = cx.text("drive.labels.remove");
                        row.child(
                            Button::new(SharedString::from(format!("remove {removed}")))
                                .ghost()
                                .xsmall()
                                .label(text)
                                .disabled(self.busy)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.remove(removed.clone(), cx);
                                }))
                                .named(format!("remove label {}", label.label_name)),
                        )
                    }),
            )
            .children(values.into_iter().map(|(name, value)| {
                row()
                    .gap(px(8.))
                    .child(quiet(name, cx).flex_none())
                    .child(div().min_w_0().child(value))
            }))
    }

    fn draw_entry(&self, at: usize, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (field, entry) = self.draft.as_ref()?.entries.get(at)?;
        let name = format!("field {}", field.name);
        let label = if field.required == Some(true) {
            format!("{} *", field.name)
        } else {
            field.name.clone()
        };
        let view = cx.entity();
        let set = move |change: Entry, cx: &mut gpui::App| {
            view.update(cx, |this, cx| {
                if let Some(entry) = this
                    .draft
                    .as_mut()
                    .and_then(|draft| draft.entries.get_mut(at))
                {
                    entry.1 = change;
                }
                cx.notify();
            });
        };
        Some(match entry {
            Entry::Text(input) => line(
                label,
                div()
                    .relative()
                    .child(Input::new(input).small())
                    .named(name),
                cx,
            )
            .into_any_element(),
            Entry::Day(state) => line(
                label,
                div()
                    .relative()
                    .child(DatePicker::new(state).small().cleanable(true))
                    .named(name),
                cx,
            )
            .into_any_element(),
            Entry::Choice(chosen) => {
                let mut offers = vec![Offer::new("", cx.text("drive.labels.selectPlaceholder"))];
                offers.extend(field.options.iter().flatten().map(|option| {
                    Offer::new(option.id.clone().unwrap_or_default(), option.label.clone())
                }));
                let field = select(name, chosen, offers, self.busy, move |value, _, cx| {
                    set(Entry::Choice(value), cx);
                });
                line(label, row().child(field), cx).into_any_element()
            }
            Entry::Yes(yes) => tick(
                "field-yes",
                label.into(),
                *yes,
                self.busy,
                move |on, _, cx| {
                    set(Entry::Yes(on), cx);
                },
            )
            .into_any_element(),
        })
    }

    fn draw_form(&self, cx: &mut Context<Self>) -> Option<Div> {
        let active: Vec<_> = self
            .definitions
            .iter()
            .filter(|one| one.state == "active")
            .collect();
        if active.is_empty() {
            return None;
        }
        if !self.file.capabilities.can_edit {
            return Some(hint(cx.text("drive.labels.readOnlyNote"), cx));
        }
        let mut offers = vec![Offer::new("", cx.text("drive.labels.selectPlaceholder"))];
        offers.extend(
            active
                .iter()
                .map(|one| Offer::new(&*one.id, one.name.clone())),
        );
        let view = cx.entity();
        let chosen = self
            .draft
            .as_ref()
            .map_or("", |draft| draft.definition.id.as_str());
        let choose = select(
            "choose-label",
            chosen,
            offers,
            self.busy,
            move |id, window, cx| view.update(cx, |this, cx| this.begin(&id, window, cx)),
        );
        let form = column().gap(px(8.)).child(line(
            cx.text("drive.labels.chooseLabel"),
            row().child(choose),
            cx,
        ));
        let Some(draft) = &self.draft else {
            return Some(form);
        };
        let about = draft.definition.description.clone();
        let count = draft.entries.len();
        let save = Button::new("save-label")
            .primary()
            .small()
            .label(cx.text("drive.labels.apply"))
            .disabled(self.busy)
            .on_click(cx.listener(|this, _, _, cx| this.save(cx)))
            .named("save-label");
        Some(
            form.when(!about.is_empty(), |form| form.child(hint(about, cx)))
                .children((0..count).filter_map(|at| self.draw_entry(at, cx)))
                .child(row().child(save)),
        )
    }
}

/// A value as a field of text holds it.
fn plain(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        value => value.to_string(),
    }
}

/// The ground and the ink of a label's badge, from the roles of the palette that come closest to the color an
/// administrator chose.
fn colors(color: Option<&str>, cx: &gpui::App) -> (gpui::Hsla, gpui::Hsla) {
    let paint = cx.paint();
    match color {
        Some("red" | "purple") => (paint.error_container, paint.on_error_container),
        Some("green") => (paint.success_container, paint.on_success_container),
        Some("orange" | "yellow") => (paint.warning_container, paint.on_warning_container),
        Some("blue") => (paint.primary_container, paint.on_primary_container),
        _ => (paint.surface_container_high, paint.on_surface),
    }
}

impl Render for Labels {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let part = section(cx.text("drive.labels.heading"), cx);
        let part = match &self.attached {
            Loaded::Waiting => part,
            Loaded::Failed(error) => part.child(problem(cx.problem(error), cx)),
            Loaded::Ready(labels) if labels.is_empty() => {
                part.child(quiet(cx.text("drive.labels.noneAttached"), cx))
            }
            Loaded::Ready(labels) => {
                let labels: Vec<_> = labels
                    .iter()
                    .map(|label| self.draw_label(label, cx))
                    .collect();
                part.children(labels)
            }
        };
        part.children(self.said.as_ref().map(|said| match said {
            Ok(text) => hint(text.clone(), cx).into_any_element(),
            Err(text) => problem(text.clone(), cx).into_any_element(),
        }))
        .children(self.draw_form(cx))
    }
}
