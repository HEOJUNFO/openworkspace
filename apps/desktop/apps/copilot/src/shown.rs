//! The parts of an answer that are used and not only read: charts to look into, tabs, forms and drafts. Each is a
//! view of its own, which keeps what the person typed or opened while the conversation around it goes on.

use crate::visual::{Field, Item, Series, Visual, amount};
use gpui::{
    AnyElement, App, AppContext, ClipboardItem, Context, Entity, EventEmitter, FontWeight, Hsla,
    IntoElement, ParentElement, Render, SharedString, Styled, Window, div, prelude::*, px,
    relative,
};
use gpui_component::{
    ActiveTheme, Disableable, Sizable,
    button::{Button, ButtonVariants},
    chart::{LineChart, PieChart},
    input::{Input, InputState, Textarea, TextareaState},
    progress::Progress,
};
use ows_ui::{
    Named, Paints, Words,
    markdown::markdown,
    parts::{card, column, icon_button, quiet, row, symbol},
    pick::choice_button,
    picture::picture,
};
use std::collections::HashSet;

/// Words for the person's message: a filled form.
pub struct Insert(pub String);

/// The pictures an item may name: the files of the turn, by the addresses the answer knows them by.
pub type Pictures = Vec<(String, String)>;

pub struct Shown {
    visual: Visual,
    /// Which series, or which tab.
    chosen: usize,
    /// Whether the numbers of a chart are listed too.
    numbers: bool,
    /// The details that are open.
    open: HashSet<usize>,
    fields: Vec<Entity<InputState>>,
    /// What is chosen in the fields that offer choices, by their place.
    choices: Vec<String>,
    pictures: Pictures,
}
impl EventEmitter<Insert> for Shown {}

impl Shown {
    pub fn new(
        visual: Visual,
        pictures: Pictures,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let fields = match &visual {
            Visual::Form { fields, .. } => fields.clone(),
            _ => vec![],
        };
        let hint = |field: &Field| match field.kind.as_str() {
            "date" => "2026-01-31",
            "time" => "09:00",
            _ => "",
        };
        Self {
            fields: (fields.iter())
                .map(|field| cx.new(|cx| InputState::new(window, cx).placeholder(hint(field))))
                .collect(),
            choices: vec![String::new(); fields.len()],
            visual,
            chosen: 0,
            numbers: false,
            open: HashSet::new(),
            pictures,
        }
    }

    fn chart(
        &self,
        kind: &str,
        title: &str,
        labels: &[String],
        series: &[Series],
        unit: &str,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let row_shown = &series[self.chosen.min(series.len() - 1)];
        let picker = (series.len() > 1).then(|| {
            let names = series.iter().enumerate();
            let names = names
                .map(|(at, row)| (at, row.name.clone().into()))
                .collect();
            let view = cx.entity();
            choice_button("series", &self.chosen, names, move |at, _, cx| {
                view.update(cx, |this, cx| {
                    this.chosen = at;
                    cx.notify();
                });
            })
        });
        let head = row()
            .justify_between()
            .gap(px(12.))
            .child(strong(title))
            .children(picker)
            .when(series.len() == 1 && series[0].name != title, |head| {
                head.child(quiet(series[0].name.clone(), cx))
            });
        let drawn = match kind {
            "pie" => self.pie(labels, &row_shown.values, unit, cx),
            "line" => self.line(title, labels, series, unit, cx),
            _ => bars(labels, &row_shown.values, unit, cx),
        };
        let numbers = self.numbers.then(|| {
            let head = std::iter::once(cx.text("copilot.visual.category"))
                .chain(series.iter().map(|row| row.name.clone().into()));
            let cell =
                |text: SharedString| div().flex_1().min_w_0().px(px(8.)).py(px(5.)).child(text);
            column()
                .text_size(px(13.))
                .border_1()
                .border_color(paint.outline_variant)
                .rounded(px(6.))
                .child(
                    row()
                        .bg(paint.surface_container)
                        .font_weight(FontWeight::MEDIUM)
                        .children(head.map(cell)),
                )
                .children(labels.iter().enumerate().map(|(at, label)| {
                    let cells = series.iter().map(|row| amount(row.values[at], unit).into());
                    row()
                        .border_t_1()
                        .border_color(paint.outline_variant)
                        .children(std::iter::once(label.clone().into()).chain(cells).map(cell))
                }))
        });
        let toggle = Button::new("numbers")
            .ghost()
            .small()
            .icon(symbol(if self.numbers {
                "keyboard_arrow_up"
            } else {
                "table_chart"
            }))
            .label(cx.text("copilot.visual.data"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.numbers = !this.numbers;
                cx.notify();
            }))
            .named("numbers");
        column()
            .gap(px(12.))
            .child(head)
            .child(drawn)
            .child(row().child(toggle))
            .children(numbers)
            .into_any_element()
    }

    /// Every series on one scale, so that a crossing shows; the chosen one stands out.
    fn line(
        &self,
        title: &str,
        labels: &[String],
        series: &[Series],
        unit: &str,
        cx: &App,
    ) -> AnyElement {
        let all = series.iter().flat_map(|row| row.values.iter().copied());
        let (low, high) = all.fold((0f64, 0f64), |(low, high), value| {
            (low.min(value), high.max(value))
        });
        let line = |at: usize, row: &Series| {
            let points = labels.iter().cloned().zip(row.values.iter().copied());
            let (unit, said) = (unit.to_owned(), unit.to_owned());
            let front = at == self.chosen;
            let ink = tone(at, cx);
            div().absolute().inset_0().child(
                LineChart::new(points)
                    .id(("line", at))
                    .name(row.name.clone())
                    .accessibility_label(title.to_owned())
                    .x(|point: &(String, f64)| point.0.clone())
                    .y(|point: &(String, f64)| point.1)
                    .y_domain(low, high)
                    .y_axis(true)
                    .y_tick_format(move |value| amount(value, &unit))
                    .tooltip_value(move |_, value| amount(value, &said).into())
                    .stroke(if front { ink } else { ink.opacity(0.45) })
                    .linear()
                    .dot()
                    .grid(front)
                    .x_axis(front)
                    .interactive(front)
                    .appear(false),
            )
        };
        // The chosen one is drawn last, over the others.
        let behind = series
            .iter()
            .enumerate()
            .filter(|(at, _)| *at != self.chosen);
        let front = series
            .iter()
            .enumerate()
            .filter(|(at, _)| *at == self.chosen);
        let lines: Vec<_> = behind.chain(front).map(|(at, row)| line(at, row)).collect();
        let legend = (series.len() > 1).then(|| {
            row().flex_wrap().gap(px(14.)).children(
                (series.iter().enumerate()).map(|(at, row)| legend(&row.name, None, tone(at, cx))),
            )
        });
        column()
            .gap(px(8.))
            .child(div().relative().h(px(200.)).w_full().children(lines))
            .children(legend)
            .into_any_element()
    }

    fn pie(&self, labels: &[String], values: &[f64], unit: &str, cx: &App) -> AnyElement {
        let total: f64 = values.iter().sum();
        let slices: Vec<(usize, String, f64)> = (labels.iter().zip(values).enumerate())
            .map(|(at, (label, value))| (at, label.clone(), *value))
            .collect();
        let tones: Vec<_> = (0..slices.len()).map(|at| tone(at, cx)).collect();
        let legends = slices.iter().map(|(at, label, value)| {
            let share = format!(
                "{} \u{b7} {:.0}%",
                amount(*value, unit),
                value * 100. / total
            );
            legend(label, Some(share), tones[*at])
        });
        let legends = column().gap(px(8.)).children(legends.collect::<Vec<_>>());
        row()
            .gap(px(24.))
            .child(
                div().size(px(170.)).flex_none().child(
                    PieChart::new(slices)
                        .id("pie")
                        .value(|slice| slice.2 as f32)
                        .color(move |slice| tones[slice.0])
                        .tooltip_name(|slice| slice.1.clone().into())
                        .outer_radius(78.)
                        .inner_radius(46.)
                        .appear(false),
                ),
            )
            .child(legends)
            .into_any_element()
    }

    fn items(
        &self,
        kind: &str,
        title: &str,
        items: &[Item],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let paint = cx.paint();
        let body = column().gap(px(12.));
        let body = body.when(kind != "details" || items[0].label != title, |body| {
            body.child(strong(title))
        });
        let mut held: Vec<AnyElement> = (items.iter().enumerate())
            .map(|(at, item)| self.held(at, item, window, cx))
            .collect();
        match kind {
            "tabs" => {
                let chosen = self.chosen.min(items.len() - 1);
                let tabs = items.iter().enumerate().map(|(at, item)| {
                    let tab = Button::new(("tab", at)).small().label(item.label.clone());
                    let tab = if at == chosen {
                        tab.secondary()
                    } else {
                        tab.ghost()
                    };
                    tab.on_click(cx.listener(move |this, _, _, cx| {
                        this.chosen = at;
                        cx.notify();
                    }))
                    .named(format!("tab {}", item.label))
                });
                let tabs = row().flex_wrap().gap(px(4.)).children(tabs);
                body.child(tabs)
                    .child(held.swap_remove(chosen))
                    .into_any_element()
            }
            "details" => body
                .children(
                    items
                        .iter()
                        .zip(held)
                        .enumerate()
                        .map(|(at, (item, held))| {
                            let open = self.open.contains(&at);
                            let head = row()
                                .id(("detail", at))
                                .relative()
                                .gap(px(4.))
                                .cursor_pointer()
                                .child(symbol(if open {
                                    "keyboard_arrow_down"
                                } else {
                                    "chevron_right"
                                }))
                                .child(strong(item.label.clone()))
                                .named(format!("detail {}", item.label))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if !this.open.remove(&at) {
                                        this.open.insert(at);
                                    }
                                    cx.notify();
                                }));
                            column()
                                .gap(px(4.))
                                .child(head)
                                .when(open, |detail| detail.child(div().pl(px(20.)).child(held)))
                        }),
                )
                .into_any_element(),
            "timeline" => body
                .children(items.iter().zip(held).map(|(item, held)| {
                    row()
                        .items_start()
                        .gap(px(12.))
                        .child(
                            div()
                                .mt(px(5.))
                                .size(px(9.))
                                .flex_none()
                                .rounded_full()
                                .bg(paint.primary),
                        )
                        .child(
                            column()
                                .min_w_0()
                                .child(strong(item.label.clone()))
                                .child(held),
                        )
                }))
                .into_any_element(),
            _ => {
                let wide = kind == "metrics";
                let cells = items.iter().zip(held).map(|(item, held)| {
                    let label = if wide {
                        quiet(item.label.clone(), cx)
                    } else {
                        strong(item.label.clone())
                    };
                    column()
                        .flex_1()
                        .min_w(px(150.))
                        .gap(px(4.))
                        .p(px(12.))
                        .rounded(px(8.))
                        .bg(paint.surface_container)
                        .child(label)
                        .child(held)
                });
                let cells = cells.collect::<Vec<_>>();
                body.child(
                    row()
                        .items_stretch()
                        .flex_wrap()
                        .gap(px(10.))
                        .children(cells),
                )
                .into_any_element()
            }
        }
    }

    fn held(
        &self,
        at: usize,
        item: &Item,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shown = item.image.as_ref().and_then(|name| {
            let path = self.pictures.iter().find(|(known, _)| known == name)?;
            picture(&path.1, window, cx)
        });
        column()
            .gap(px(6.))
            .min_w_0()
            .children(shown.map(|shown| shown.max_h(px(180.)).rounded(px(6.))))
            .child(markdown(("held", at), item.text.clone(), cx))
            .children(item.progress.map(|share| {
                row()
                    .gap(px(8.))
                    .child(Progress::new(("share", at)).value(share).flex_1())
                    .child(quiet(format!("{share}%"), cx))
            }))
            .into_any_element()
    }

    fn form(&self, title: &str, fields: &[Field], cx: &mut Context<Self>) -> AnyElement {
        let values: Vec<String> = (fields.iter().enumerate())
            .map(|(at, field)| match field.kind.as_str() {
                "select" => self.choices[at].clone(),
                _ => self.fields[at].read(cx).value().trim().to_owned(),
            })
            .collect();
        let whole = values.iter().all(|value| !value.is_empty());
        let filled = fields.iter().zip(&values);
        let filled: Vec<_> = filled
            .map(|(field, value)| format!("{}: {value}", field.label))
            .collect();
        let lines = fields.iter().enumerate().map(|(at, field)| {
            let entry = if field.kind == "select" {
                let none = (String::new(), cx.text("copilot.visual.choose"));
                let options = field.options.iter();
                let options = options.map(|option| (option.clone(), option.clone().into()));
                let view = cx.entity();
                let button = choice_button(
                    "form-choice",
                    &self.choices[at],
                    std::iter::once(none).chain(options).collect(),
                    move |choice, _, cx| {
                        view.update(cx, |this, cx| {
                            this.choices[at] = choice;
                            cx.notify();
                        });
                    },
                );
                div().id(("field", at)).child(button).into_any_element()
            } else {
                div()
                    .relative()
                    .child(Input::new(&self.fields[at]))
                    .named(format!("form {}", field.label))
                    .into_any_element()
            };
            column()
                .gap(px(4.))
                .child(quiet(field.label.clone(), cx))
                .child(entry)
        });
        let lines = lines.collect::<Vec<_>>();
        column()
            .gap(px(12.))
            .child(strong(title))
            .children(lines)
            .child(quiet(cx.text("copilot.visual.local"), cx))
            .child(
                row().child(
                    Button::new("insert")
                        .primary()
                        .label(cx.text("copilot.visual.insert"))
                        .disabled(!whole)
                        .on_click(cx.listener(move |_, _, _, cx| {
                            cx.emit(Insert(filled.join("\n")));
                        }))
                        .named("insert"),
                ),
            )
            .into_any_element()
    }
}

impl Render for Shown {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let visual = self.visual.clone();
        let body = match &visual {
            Visual::Chart {
                kind,
                title,
                labels,
                series,
                unit,
            } => self.chart(kind, title, labels, series, unit, cx),
            Visual::Items { kind, title, items } => self.items(kind, title, items, window, cx),
            Visual::Form { title, fields } => self.form(title, fields, cx),
        };
        card(cx).p(px(16.)).max_w(px(640.)).w_full().child(body)
    }
}

fn strong(text: impl Into<SharedString>) -> gpui::Div {
    div().font_weight(FontWeight::MEDIUM).child(text.into())
}

fn tone(at: usize, cx: &App) -> Hsla {
    let theme = cx.theme();
    let tones = [
        theme.chart_1,
        theme.chart_2,
        theme.chart_3,
        theme.chart_4,
        theme.chart_5,
    ];
    let tone = tones[at % tones.len()];
    if at < tones.len() {
        tone
    } else {
        tone.opacity(0.6)
    }
}

fn legend(name: &str, value: Option<String>, ink: Hsla) -> gpui::Div {
    row()
        .gap(px(8.))
        .text_size(px(13.))
        .child(div().size(px(10.)).rounded(px(3.)).bg(ink))
        .child(name.to_owned())
        .children(value.map(|value| div().opacity(0.8).child(value)))
}

/// Bars that begin at zero, wherever that stands between the lowest and the highest.
fn bars(labels: &[String], values: &[f64], unit: &str, cx: &App) -> AnyElement {
    let paint = cx.paint();
    let low = values.iter().copied().fold(0., f64::min);
    let high = values.iter().copied().fold(0., f64::max);
    let range = if high > low { high - low } else { 1. };
    let place = |value: f64| ((value - low) / range) as f32;
    column()
        .gap(px(8.))
        .text_size(px(13.))
        .children(labels.iter().zip(values).map(|(label, value)| {
            let ink = if *value < 0. {
                paint.error
            } else {
                paint.primary
            };
            column()
                .gap(px(3.))
                .child(
                    row()
                        .justify_between()
                        .child(label.clone())
                        .child(amount(*value, unit)),
                )
                .child(
                    div()
                        .relative()
                        .h(px(8.))
                        .rounded(px(4.))
                        .bg(paint.surface_container_high)
                        .child(
                            div()
                                .absolute()
                                .h_full()
                                .rounded(px(4.))
                                .left(relative(place(value.min(0.))))
                                .w(relative((value.abs() / range) as f32))
                                .bg(ink),
                        ),
                )
        }))
        .into_any_element()
}

/// A text the assistant proposes, for the person to change and take along.
pub struct Draft {
    text: Entity<TextareaState>,
}

impl Draft {
    pub fn new(text: String, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(3, 14)
                .default_value(text)
        });
        Self { text }
    }
}

impl Render for Draft {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.text.clone();
        card(cx)
            .p(px(12.))
            .gap(px(8.))
            .max_w(px(640.))
            .w_full()
            .child(
                row()
                    .justify_between()
                    .child(quiet(cx.text("copilot.answer.draft"), cx))
                    .child(
                        icon_button(
                            "copy-draft",
                            "content_copy",
                            cx.text("copilot.answer.copyDraft"),
                        )
                        .small()
                        .on_click(move |_, _, cx| {
                            let text = text.read(cx).value().to_string();
                            cx.write_to_clipboard(ClipboardItem::new_string(text));
                        })
                        .named("copy-draft"),
                    ),
            )
            .child(
                div()
                    .relative()
                    .child(Textarea::new(&self.text).aria_label(cx.text("copilot.answer.draft")))
                    .named("draft"),
            )
    }
}
