//! What the search field means: `from:`, `to:`, `subject:`, `body:`, `after:` and `before:` with a date,
//! `has:attachment`, and `in:` with a folder. A value in quotes or parentheses keeps its spaces, and every other word
//! is looked for anywhere. Without `in:`, the whole mailbox is searched.

use crate::Mail;
use crate::known::Condition;
use gpui::{Context, Entity, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Disableable,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Input, InputState},
};
use jiff::{ToSpan, civil::Date, tz::TimeZone};
use ows_api::mail::MessageSearchInput;
use ows_ui::{
    Named, Paints, When, Words,
    parts::{column, field, icon_button, row},
    pick::choice_button,
};

const FOLDERS: [(&str, &str); 6] = [
    ("inbox", "inbox"),
    ("sent", "sent"),
    ("drafts", "drafts"),
    ("draft", "drafts"),
    ("anywhere", "all"),
    ("all", "all"),
];

/// A day as it is written in a search, `2024/01/31` or `2024-01-31`.
fn day(written: &str) -> Option<Date> {
    let mut parts = written
        .split(['/', '-'])
        .map(|part| part.parse::<i16>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if parts.next().is_some() || year < 1000 {
        return None;
    }
    Date::new(year, month as i8, day as i8).ok()
}
fn begins(day: Date, zone: &TimeZone) -> Option<i64> {
    Some(
        day.to_zoned_datetime(zone.clone())
            .ok()?
            .timestamp()
            .as_millisecond(),
    )
}
fn written(at: i64, zone: &TimeZone) -> String {
    let time = jiff::Timestamp::from_millisecond(at).unwrap_or_default();
    time.to_zoned_datetime(zone.clone())
        .strftime("%Y/%m/%d")
        .to_string()
}

/// The words of a search, each with its quotes or parentheses still on.
fn pieces(text: &str) -> Vec<String> {
    let mut out = vec![];
    let mut piece = String::new();
    let mut until = None;
    for letter in text.chars() {
        if let Some(end) = until {
            piece.push(letter);
            if letter == end {
                until = None;
            }
        } else if letter.is_whitespace() {
            out.push(std::mem::take(&mut piece));
        } else {
            let opens = piece.is_empty() || piece.ends_with(':');
            until = match letter {
                '"' if opens => Some('"'),
                '(' if piece.ends_with(':') => Some(')'),
                _ => None,
            };
            piece.push(letter);
        }
    }
    out.push(piece);
    out.retain(|piece| !piece.is_empty());
    out
}
fn bare(value: &str) -> &str {
    let within = |open, close| value.strip_prefix(open)?.strip_suffix(close);
    within('"', '"')
        .or_else(|| within('(', ')'))
        .unwrap_or(value)
        .trim()
}

/// Reads what a person typed into what the server is asked.
pub fn parse(text: &str, zone: &TimeZone) -> MessageSearchInput {
    let mut query = MessageSearchInput {
        folder: Some("all".into()),
        ..Default::default()
    };
    let mut words = vec![];
    for piece in pieces(text) {
        let (operator, value) = piece.split_once(':').unwrap_or(("", &piece));
        let operator = operator.to_lowercase();
        let value = bare(value);
        let some = || (!value.is_empty()).then(|| value.to_owned());
        match operator.as_str() {
            "from" => query.from = some(),
            "to" => query.to = some(),
            "subject" => query.subject = some(),
            "body" => query.body = some(),
            "after" | "before" if day(value).is_some() => {
                let time = day(value).and_then(|day| begins(day, zone));
                if operator == "after" {
                    query.after = time;
                } else {
                    query.before = time;
                }
            }
            "has" | "-has" if value.eq_ignore_ascii_case("attachment") => {
                query.has_attachment = Some(operator == "has");
            }
            "in" if FOLDERS
                .iter()
                .any(|(name, _)| value.eq_ignore_ascii_case(name)) =>
            {
                let found = FOLDERS
                    .iter()
                    .find(|(name, _)| value.eq_ignore_ascii_case(name));
                query.folder = found.map(|(_, folder)| (*folder).to_owned());
            }
            _ => words.push(bare(&piece).to_owned()),
        }
    }
    if !words.is_empty() {
        query.text = Some(words.join(" "));
    }
    query
}

/// Writes a search back as the field shows it, so that the form and the field say the same.
pub fn text(query: &MessageSearchInput, zone: &TimeZone) -> String {
    let quoted = |value: &str| {
        if value.contains(char::is_whitespace) {
            format!("({value})")
        } else {
            value.to_owned()
        }
    };
    let mut parts = vec![];
    let named = [
        ("from", &query.from),
        ("to", &query.to),
        ("subject", &query.subject),
        ("body", &query.body),
    ];
    for (name, value) in named {
        if let Some(value) = value
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            parts.push(format!("{name}:{}", quoted(value)));
        }
    }
    for (name, at) in [("after", query.after), ("before", query.before)] {
        parts.extend(at.map(|at| format!("{name}:{}", written(at, zone))));
    }
    if let Some(has) = query.has_attachment {
        parts.push(
            if has {
                "has:attachment"
            } else {
                "-has:attachment"
            }
            .into(),
        );
    }
    if let Some(folder) = query.folder.as_deref().filter(|folder| *folder != "all") {
        parts.push(format!("in:{folder}"));
    }
    parts.extend(
        query
            .text
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned),
    );
    parts.join(" ")
}

/// The search as a form, for whoever does not know the words for it.
pub struct Options {
    from: Entity<InputState>,
    to: Entity<InputState>,
    subject: Entity<InputState>,
    words: Entity<InputState>,
    after: Entity<InputState>,
    before: Entity<InputState>,
    folder: String,
    attachment: Option<bool>,
    /// What the mailbox's provider cannot look for, and why.
    refused: Vec<Condition>,
    body: Option<String>,
    problem: bool,
}

impl Options {
    pub fn new(
        typed: &str,
        refused: Vec<Condition>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let zone = cx.clock().zone.clone();
        let query = parse(typed, &zone);
        let mut input = |value: Option<String>, hint: &str| {
            let hint = SharedString::from(hint.to_owned());
            cx.new(|cx| {
                let mut state = InputState::new(window, cx).placeholder(hint);
                state.set_value(value.unwrap_or_default(), window, cx);
                state
            })
        };
        // The form names the last day that counts, the words the first that does not.
        let last = query.before.map(|before| written(before - 1, &zone));
        Self {
            from: input(query.from, ""),
            to: input(query.to, ""),
            subject: input(query.subject, ""),
            words: input(query.text, ""),
            after: input(query.after.map(|after| written(after, &zone)), "2026/01/31"),
            before: input(last, "2026/01/31"),
            folder: query.folder.unwrap_or_else(|| "all".into()),
            attachment: query.has_attachment,
            refused,
            body: query.body,
            problem: false,
        }
    }

    /// The search as words, or none where a day is no day.
    fn text(&mut self, cx: &mut Context<Self>) -> Option<String> {
        let zone = cx.clock().zone.clone();
        let read = |field: &Entity<InputState>, cx: &Context<Self>| {
            let value = field.read(cx).value().trim().to_owned();
            (!value.is_empty()).then_some(value)
        };
        let time =
            |field: &Entity<InputState>, later: i64, cx: &Context<Self>| match read(field, cx) {
                None => Ok(None),
                Some(value) => {
                    let day = day(&value).and_then(|day| day.checked_add(later.days()).ok());
                    day.and_then(|day| begins(day, &zone)).map(Some).ok_or(())
                }
            };
        let (after, before) = (time(&self.after, 0, cx), time(&self.before, 1, cx));
        self.problem = after.is_err() || before.is_err();
        cx.notify();
        let query = MessageSearchInput {
            from: read(&self.from, cx),
            to: read(&self.to, cx),
            subject: read(&self.subject, cx),
            text: read(&self.words, cx),
            body: self.body.clone(),
            after: after.ok()?,
            before: before.ok()?,
            has_attachment: self.attachment,
            folder: Some(self.folder.clone()),
            ..Default::default()
        };
        Some(text(&query, &zone))
    }

    fn reason(&self, condition: &str) -> Option<SharedString> {
        let refused = self
            .refused
            .iter()
            .find(|one| one.condition == condition && !one.available)?;
        Some(refused.reason.clone().unwrap_or_default().into())
    }
}

impl Mail {
    pub(crate) fn turn_options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.options.take().is_none() {
            let typed = self.search.read(cx).value().to_string();
            let refused = self
                .current()
                .and_then(|mailbox| mailbox.conditions.clone());
            let options =
                cx.new(|cx| Options::new(&typed, refused.unwrap_or_default(), window, cx));
            options
                .read(cx)
                .from
                .clone()
                .update(cx, |from, cx| from.focus(window, cx));
            self.options = Some(options);
        }
        cx.notify();
    }

    fn search_by_options(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(options) = self.options.clone() else {
            return;
        };
        if let Some(text) = options.update(cx, |options, cx| options.text(cx)) {
            self.options = None;
            self.search_for(&text, window, cx);
        }
    }

    /// The form under the search field.
    pub(crate) fn draw_options(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        let options = self.options.clone()?;
        let paint = cx.paint();
        let form = options.read(cx);
        let input = |name: &'static str, text: &str, condition: &str, of: &Entity<InputState>| {
            let reason = form.reason(condition);
            let input = Input::new(of).disabled(reason.is_some());
            let input = div()
                .relative()
                .child(input)
                .named(format!("option {name}"));
            field(cx.text(text), input, cx)
                .flex_1()
                .children(reason.map(|reason| ows_ui::parts::quiet(reason, cx)))
        };
        let folders = [
            ("all", "mail.folder.all"),
            ("inbox", "mail.folder.inbox"),
            ("sent", "mail.folder.sent"),
            ("drafts", "mail.folder.drafts"),
        ];
        let folders = folders.map(|(folder, text)| (folder.to_owned(), cx.text(text)));
        let (folder, attachment) = (options.clone(), options.clone());
        let problem = form.problem.then(|| {
            div()
                .relative()
                .text_color(paint.error)
                .child(cx.text("mail.web.invalidDate"))
                .named("options-problem")
        });
        let form = column()
            .gap(px(12.))
            .child(
                row()
                    .items_start()
                    .gap(px(12.))
                    .child(input("from", "mail.web.from", "from", &form.from))
                    .child(input("to", "mail.web.to", "to", &form.to)),
            )
            .child(input(
                "subject",
                "mail.web.subject",
                "subject",
                &form.subject,
            ))
            .child(input("words", "mail.web.hasWords", "text", &form.words))
            .child(
                row()
                    .items_start()
                    .gap(px(12.))
                    .child(input("after", "mail.web.after", "after", &form.after))
                    .child(input("before", "mail.web.before", "before", &form.before)),
            )
            .children(problem)
            .child(
                row()
                    .gap(px(20.))
                    .child(row().gap(px(8.)).child(cx.text("mail.web.searchIn")).child(
                        choice_button(
                            "option-folder",
                            &form.folder,
                            folders.into(),
                            move |chosen, _, cx| {
                                folder.update(cx, |options, cx| {
                                    options.folder = chosen;
                                    cx.notify();
                                });
                            },
                        ),
                    ))
                    .child(
                        div().relative().named("option-attachment").child(
                            Checkbox::new("option-attachment")
                                .label(cx.text("mail.web.hasAttachment"))
                                .disabled(form.reason("hasAttachment").is_some())
                                .checked(form.attachment == Some(true))
                                .on_change(move |on: &bool, _, cx| {
                                    attachment.update(cx, |options, cx| {
                                        options.attachment = on.then_some(true);
                                        cx.notify();
                                    });
                                }),
                        ),
                    ),
            )
            .child(
                row()
                    .justify_end()
                    .gap(px(8.))
                    .child(
                        Button::new("options-cancel")
                            .outline()
                            .label(cx.text("mail.web.cancel"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.options = None;
                                cx.notify();
                            }))
                            .named("options-cancel"),
                    )
                    .child(
                        Button::new("options-search")
                            .primary()
                            .label(cx.text("mail.web.search"))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.search_by_options(window, cx);
                            }))
                            .named("options-search"),
                    ),
            );
        let panel = div()
            .id("options")
            .occlude()
            .absolute()
            .top(px(52.))
            .left(px(12.))
            .w(px(600.))
            .max_w_full()
            .p(px(16.))
            .rounded(px(10.))
            .bg(paint.surface)
            .text_color(paint.on_surface)
            .border_1()
            .border_color(paint.outline_variant)
            .shadow_lg()
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "enter" => this.search_by_options(window, cx),
                    "escape" => {
                        this.options = None;
                        cx.notify();
                    }
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .child(form);
        Some(gpui::deferred(panel).with_priority(2))
    }

    /// The search field, with what clears it and what opens the form.
    pub(crate) fn draw_search(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let options = icon_button("search-options", "tune", cx.text("mail.web.searchOptions"))
            .on_click(cx.listener(|this, _, window, cx| this.turn_options(window, cx)))
            .named("search-options");
        row()
            .gap(px(4.))
            .flex_1()
            .max_w(px(560.))
            .child(
                div().relative().flex_1().named("search").child(
                    Input::new(&self.search)
                        .prefix(ows_ui::parts::symbol("search").size(px(18.)))
                        .cleanable(true),
                ),
            )
            .child(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokyo() -> TimeZone {
        TimeZone::get("Asia/Tokyo").unwrap()
    }

    #[test]
    fn the_words_of_a_search_are_understood() {
        let query = parse(
            "from:ada subject:(year end) after:2026/01/01 -has:attachment in:sent \"exact words\" plan -has:x",
            &tokyo(),
        );
        assert_eq!(query.from.as_deref(), Some("ada"));
        assert_eq!(query.subject.as_deref(), Some("year end"));
        assert_eq!(query.after, Some(1_767_193_200_000));
        assert_eq!(query.has_attachment, Some(false));
        assert_eq!(query.folder.as_deref(), Some("sent"));
        assert_eq!(query.text.as_deref(), Some("exact words plan -has:x"));
        assert_eq!(
            parse("after:soon", &tokyo()).text.as_deref(),
            Some("after:soon")
        );
        assert_eq!(parse("in:nowhere", &tokyo()).folder.as_deref(), Some("all"));
        assert_eq!(
            parse("a:b http://x.example/", &tokyo()).text.as_deref(),
            Some("a:b http://x.example/")
        );
    }

    #[test]
    fn a_search_is_written_as_it_is_read() {
        let typed = "from:ada subject:(year end) after:2026/01/01 before:2026/02/01 has:attachment in:inbox two words";
        assert_eq!(text(&parse(typed, &tokyo()), &tokyo()), typed);
    }
}
