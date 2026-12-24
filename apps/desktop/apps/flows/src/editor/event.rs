//! Which of an event's happenings start the flow: the conversation of a message, the range of a spreadsheet, the
//! meeting of a calendar. Any other event is narrowed by the values of its fields.

use super::{
    Editor, Fact,
    files::Files,
    form::{hint, labeled, wrong},
    sheet::sheets,
    text::{Kind, Line},
};
use crate::{
    model::{
        inputs::Target,
        schedule::{CHAT_MESSAGE, OCCURRENCE_DUE, TABLE_RECORD, metadata},
        variables::types,
    },
    words,
};
use gpui::{Context, Div, SharedString, Window, prelude::*, px};
use ows_api::Capability;
use ows_ui::{Words, Workspace, parts::column};
use serde_json::{Map, Value, json};

const WITH: &str = "/schedule/on/one/with";
const DATA: &str = "/schedule/on/one/with/data";
const SUBJECT: &str = "/schedule/on/one/with/subject";
const MESSAGE: &str = "/document/metadata/chatMessage";
const MENTION: &str = "/document/metadata/ownMention";
const RANGE: &str = "/document/metadata/sheetRange";
const OFFSET: &str = "/document/metadata/calendarOffset";
const ROOMS: &str = ows_api::chat::ConversationList::ID;

type Options = Vec<(String, SharedString)>;

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_owned()
}
fn items(fact: Fact) -> Vec<Value> {
    let known = fact.ready();
    let known = known.as_ref().and_then(|known| known.as_array());
    known.cloned().unwrap_or_default()
}
/// Puts a value that is no longer offered among the choices, so that it is never lost unseen.
fn keep(options: &mut Options, current: &str, label: impl Into<SharedString>) {
    if !current.is_empty() && !options.iter().any(|(value, _)| value == current) {
        options.push((current.to_owned(), label.into()));
    }
}

impl Editor {
    fn conversations(&mut self, any: &str, cx: &mut Context<Self>) -> Options {
        let me = Workspace::of(cx).me.user.id.clone();
        let rooms = items(self.fact(ROOMS, json!({}), cx));
        let mut options = vec![(String::new(), cx.text(any))];
        for room in rooms.iter().filter(|room| room["encrypted"] != true) {
            let mut name = text(room, "name");
            if name.is_empty() {
                let people = room["people"].as_array().into_iter().flatten();
                let others = people.filter(|one| one["id"] != me.as_str());
                let others: Vec<_> = others.map(|one| text(one, "name")).collect();
                name = others.join(", ");
            }
            if name.is_empty() {
                name = cx.text("flows.chat.self").to_string();
            }
            options.push((text(room, "id"), name.into()));
        }
        options
    }

    /// A record of a table: the spreadsheet, and its table or named range.
    pub(super) fn on_table(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let data = self.at(DATA);
        let file = text(&data, "file");
        let write = |this: &mut Self, data: Map<String, Value>, cx: &mut Context<Self>| {
            let mut with = json!({ "type": TABLE_RECORD });
            if !data.is_empty() {
                with["data"] = data.into();
            }
            this.put(WITH, Some(with), cx);
        };
        let files = Files {
            key: format!("{DATA}/file"),
            target: Target::Workbook,
            label: cx.text("flows.table.file"),
            hint: None,
            required: true,
            many: None,
            value: data["file"].clone(),
        };
        let chosen = move |this: &mut Self, file: Option<Value>, cx: &mut Context<Self>| {
            let mut data = Map::new();
            data.extend(file.map(|file| ("file".to_owned(), file)));
            write(this, data, cx);
        };
        let form = column()
            .w_full()
            .gap(px(16.))
            .child(hint(cx.text("flows.table.starterLead"), cx))
            .child(self.drive(files, chosen, window, cx));
        if file.is_empty() {
            return form;
        }
        let places = self.workbook(&file, cx);
        let failed = matches!(places, Fact::Failed);
        let places = places.ready();
        let known = places.as_deref().unwrap_or(&Value::Null);
        let known_sheets = sheets(known);
        let mut ranges: Vec<(String, SharedString, Value)> = vec![];
        for (list, field) in [("tables", "table"), ("names", "name")] {
            for one in known[list].as_array().into_iter().flatten() {
                let Some(sheet) = one["sheet"].as_str() else {
                    continue;
                };
                let of = known_sheets.iter().find(|(id, _)| id == sheet);
                let of = of.map(|(_, name)| name.to_string()).unwrap_or_default();
                let id = text(one, "id");
                let label = format!("{} \u{b7} {of} {}", text(one, "name"), text(one, "range"));
                let next = json!({ "file": file, "sheet": sheet, (field): id });
                ranges.push((format!("{field}:{id}"), label.into(), next));
            }
        }
        let current = ["table", "name"].into_iter().find_map(|field| {
            let id = text(&data, field);
            (!id.is_empty()).then(|| format!("{field}:{id}"))
        });
        let current = current.unwrap_or_default();
        let mut options = vec![(String::new(), cx.text("flows.panel.choose"))];
        options.extend(
            ranges
                .iter()
                .map(|(key, label, _)| (key.clone(), label.clone())),
        );
        keep(&mut options, &current, cx.text("flows.drive.missingRange"));
        let none = places.is_some() && ranges.is_empty();
        let choice = self.select("table", options, &current, cx, move |this, key, _, cx| {
            let found = ranges.iter().find(|(known, _, _)| *known == key);
            let next = found.map_or_else(|| json!({ "file": file }), |(_, _, next)| next.clone());
            if let Value::Object(next) = next {
                write(this, next, cx);
            }
        });
        form.child(
            labeled(format!("{} *", cx.text("flows.table.table")), choice, cx)
                .children(failed.then(|| wrong(cx.text("flows.table.unreadable"), cx)))
                .children(none.then(|| hint(cx.text("flows.table.none"), cx))),
        )
    }

    /// Keeps which messages start the flow. The conversation and the sender are matched by the event itself; the words
    /// and whom they mention are looked for afterwards.
    fn set_message(
        &mut self,
        room: String,
        sender: String,
        contains: String,
        mention: String,
        cx: &mut Context<Self>,
    ) {
        let before = self.at(DATA);
        let same = text(&before, "conversation") == room;
        let with = self.at(WITH);
        self.change(
            if same { MESSAGE } else { "" },
            |definition| {
                let mut kept = Map::new();
                if !contains.is_empty() {
                    kept.insert("contains".into(), contains.into());
                }
                if !mention.is_empty() {
                    kept.insert("mention".into(), mention.into());
                }
                let metadata = metadata(definition);
                metadata.shift_remove("chatMessage");
                if !kept.is_empty() {
                    metadata.insert("chatMessage".into(), kept.into());
                }
                let mut data = match before {
                    Value::Object(data) if same => data,
                    _ => Map::new(),
                };
                data.shift_remove("conversation");
                data.shift_remove("sender");
                for (key, value) in [("conversation", room), ("sender", sender)] {
                    if !value.is_empty() {
                        data.insert(key.into(), value.into());
                    }
                }
                let mut next = if same { with } else { json!({}) };
                next["type"] = CHAT_MESSAGE.into();
                next["data"] = data.into();
                definition["schedule"] = json!({ "on": { "one": { "with": next } } });
            },
            cx,
        );
    }

    pub(super) fn on_message(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let data = self.at(DATA);
        let (room, sender) = (text(&data, "conversation"), text(&data, "sender"));
        let kept = self.at(MESSAGE);
        let (contains, mention) = (text(&kept, "contains"), text(&kept, "mention"));
        let paired = sender.starts_with("rule:");
        let mut rooms = self.conversations("flows.chat.anyRoom", cx);
        keep(&mut rooms, &room, room.clone());
        let words = contains.clone();
        let choice = self.select(
            "conversation",
            rooms,
            &room,
            cx,
            move |this, room, _, cx| {
                let words = if room.is_empty() {
                    String::new()
                } else {
                    words.clone()
                };
                this.set_message(room, String::new(), words, String::new(), cx);
            },
        );
        let form = column().w_full().gap(px(16.)).child(labeled(
            cx.text("flows.chat.conversation"),
            choice,
            cx,
        ));
        if room.is_empty() {
            return form;
        }
        let ask = json!({ "conversation": room });
        let known = self
            .fact(ows_api::chat::ConversationGet::ID, ask.clone(), cx)
            .ready();
        let known = known.as_deref().unwrap_or(&Value::Null).clone();
        let mut people = known["people"].as_array().cloned().unwrap_or_default();
        if known["memberCount"]
            .as_u64()
            .is_some_and(|all| all > people.len() as u64)
        {
            people = items(self.fact(ows_api::chat::MemberList::ID, ask, cx));
        }
        // What a paired channel of another platform brings in comes from the pairing and not from a person.
        let mut channels: Options = vec![];
        if known["kind"] == "space" && known["encrypted"] != true {
            let ask = json!({ "conversation": room, "incomingOnly": true, "limit": 100 });
            let rules = self
                .fact(ows_api::chat::ForwardruleList::ID, ask, cx)
                .ready();
            let rules = rules.as_ref().and_then(|rules| rules["rules"].as_array());
            channels = rules
                .into_iter()
                .flatten()
                .filter_map(|one| {
                    let name = one["destinations"][0]["name"].as_str()?;
                    let id = one["rule"]["id"].as_str()?;
                    Some((format!("rule:{id}"), name.to_owned().into()))
                })
                .collect();
        }
        let mut senders = vec![(String::new(), cx.text("flows.panel.any"))];
        senders.extend(channels.clone());
        senders.extend(
            people
                .iter()
                .map(|one| (text(one, "id"), text(one, "name").into())),
        );
        let lost = match paired {
            true => cx.text("flows.chat.unavailableChannel"),
            false => sender.clone().into(),
        };
        keep(&mut senders, &sender, lost);
        let (at, words, app) = (room.clone(), contains.clone(), mention.clone());
        let from = self.select(
            "sender",
            senders,
            &sender,
            cx,
            move |this, sender, _, cx| {
                let app = match channels.iter().any(|(id, _)| *id == sender) {
                    true => String::new(),
                    false => app.clone(),
                };
                this.set_message(at.clone(), sender, words.clone(), app, cx);
            },
        );
        let (at, of, app) = (room.clone(), sender.clone(), mention.clone());
        let line = Line::new("contains", Kind::Plain, contains.clone().into());
        let typed = self.plain(line, window, cx, move |this, words, cx| {
            this.set_message(at.clone(), of.clone(), words, app.clone(), cx);
        });
        let mut apps = vec![(String::new(), cx.text("flows.panel.any"))];
        if !paired {
            let known = known["mentionableConnectors"]
                .as_array()
                .into_iter()
                .flatten();
            apps.extend(known.map(|app| (text(app, "id"), text(app, "name").into())));
        }
        keep(&mut apps, &mention, mention.clone());
        let mentioned = self.select("mention", apps, &mention, cx, move |this, app, _, cx| {
            this.set_message(room.clone(), sender.clone(), contains.clone(), app, cx);
        });
        form.child(labeled(cx.text("flows.chat.sender"), from, cx))
            .child(labeled(cx.text("flows.chat.contains"), typed, cx))
            .child(
                labeled(cx.text("flows.chat.mention"), mentioned, cx)
                    .children(paired.then(|| hint(cx.text("flows.chat.pairedMentionHint"), cx))),
            )
    }

    /// A mention of the person on a chat platform they linked their account to.
    pub(super) fn on_mention(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let kept = self.at(MENTION);
        let target = text(&kept, "target");
        let sources = items(self.fact(
            ows_api::identity::PlatformMentionsourceList::ID,
            json!({}),
            cx,
        ));
        let mut options = vec![(String::new(), cx.text("flows.chat.chooseLinked"))];
        options.extend(
            sources
                .iter()
                .map(|one| (text(one, "id"), text(one, "name").into())),
        );
        keep(&mut options, &target, target.clone());
        let choice = self.select("linked", options, &target, cx, |this, target, _, cx| {
            this.put(MENTION, Some(json!({ "target": target })), cx);
        });
        let form = column().w_full().gap(px(16.)).child(
            labeled(cx.text("flows.chat.linkedConversation"), choice, cx)
                .child(hint(cx.text("flows.chat.ownMentionsOnly"), cx)),
        );
        if target.is_empty() {
            return form;
        }
        let line = Line::new("contains", Kind::Plain, kept["contains"].clone());
        let typed = self.plain(line, window, cx, move |this, words, cx| {
            let mut next = json!({ "target": target });
            if !words.is_empty() {
                next["contains"] = words.chars().take(512).collect::<String>().into();
            }
            this.put(MENTION, Some(next), cx);
        });
        form.child(labeled(cx.text("flows.chat.contains"), typed, cx))
    }

    pub(super) fn on_reaction(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let data = self.at(DATA);
        let set = |key: &'static str| {
            move |this: &mut Self, value: String, cx: &mut Context<Self>| {
                let mut data = match this.at(DATA) {
                    Value::Object(data) => data,
                    _ => Map::new(),
                };
                match value.as_str() {
                    "" => drop(data.shift_remove(key)),
                    _ => drop(data.insert(key.into(), value.into())),
                }
                this.put(DATA, Some(data.into()), cx);
            }
        };
        let line = Line::new("emoji", Kind::Plain, data["emoji"].clone());
        let emoji = self.plain(line, window, cx, set("emoji"));
        let room = text(&data, "conversation");
        let mut rooms = self.conversations("flows.reaction.allRooms", cx);
        keep(&mut rooms, &room, room.clone());
        let write = set("conversation");
        let choice = self.select(
            "conversation",
            rooms,
            &room,
            cx,
            move |this, room, _, cx| {
                write(this, room, cx);
            },
        );
        column()
            .w_full()
            .gap(px(16.))
            .child(labeled(cx.text("flows.reaction.emoji"), emoji, cx))
            .child(labeled(cx.text("flows.reaction.conversation"), choice, cx))
    }

    pub(super) fn on_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let with = self.at(WITH);
        let value = match &with["subject"] {
            Value::Null => with["data"]["folder"].clone(),
            subject => subject.clone(),
        };
        let files = Files {
            key: SUBJECT.to_owned(),
            target: Target::Folder,
            label: cx.text("flows.folder.container"),
            hint: None,
            required: true,
            many: None,
            value,
        };
        let kind = with["type"].clone();
        let write = move |this: &mut Self, folder: Option<Value>, cx: &mut Context<Self>| {
            let subject = folder.unwrap_or_else(|| "".into());
            this.put(WITH, Some(json!({ "type": kind, "subject": subject })), cx);
        };
        self.drive(files, write, window, cx)
    }

    /// A range of a worksheet: a name of its own, or fixed cells.
    pub(super) fn on_range(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let with = self.at(WITH);
        let kept = self.at(RANGE);
        let (file, sheet) = (text(&with, "subject"), text(&with["data"], "sheetId"));
        let (name, address) = (text(&kept, "name"), text(&kept, "address"));
        let kind = with["type"].clone();
        let write = std::rc::Rc::new(
            move |this: &mut Self, watch: [String; 4], cx: &mut Context<Self>| {
                let [file, sheet, name, address] = watch;
                this.change(
                    RANGE,
                    |definition| {
                        let mut range = Map::new();
                        if !name.is_empty() {
                            range.insert("name".into(), name.into());
                        } else if !address.is_empty() {
                            range.insert("address".into(), address.into());
                        }
                        metadata(definition).insert("sheetRange".into(), range.into());
                        let with = json!({
                            "type": kind,
                            "subject": file,
                            "data": { "sheetId": sheet },
                        });
                        definition["schedule"] = json!({ "on": { "one": { "with": with } } });
                    },
                    cx,
                );
            },
        );
        let files = Files {
            key: SUBJECT.to_owned(),
            target: Target::Workbook,
            label: cx.text("flows.table.file"),
            hint: None,
            required: true,
            many: None,
            value: with["subject"].clone(),
        };
        let set = write.clone();
        let chosen = move |this: &mut Self, file: Option<Value>, cx: &mut Context<Self>| {
            let file = file.as_ref().and_then(Value::as_str).unwrap_or_default();
            let watch = [file.to_owned(), String::new(), String::new(), String::new()];
            set(this, watch, cx);
        };
        let form = column()
            .w_full()
            .gap(px(16.))
            .child(self.drive(files, chosen, window, cx));
        if file.is_empty() {
            return form;
        }
        let places = self.workbook(&file, cx);
        let failed = matches!(places, Fact::Failed);
        let places = places.ready();
        let places = places.as_deref().unwrap_or(&Value::Null);
        let mut options = vec![(String::new(), cx.text("flows.panel.choose"))];
        options.extend(sheets(places));
        keep(&mut options, &sheet, cx.text("flows.drive.missingSheet"));
        let (set, of) = (write.clone(), file.clone());
        let choice = self.select(
            "worksheet",
            options,
            &sheet,
            cx,
            move |this, sheet, _, cx| {
                set(this, [of.clone(), sheet, String::new(), String::new()], cx);
            },
        );
        let form = form
            .children(failed.then(|| wrong(cx.text("flows.table.unreadable"), cx)))
            .child(labeled(cx.text("flows.range.worksheet"), choice, cx));
        if sheet.is_empty() {
            return form;
        }
        let mut options = vec![(String::new(), cx.text("flows.range.fixed"))];
        let names = places["names"].as_array().into_iter().flatten();
        let names = names.filter(|one| one["sheet"] == sheet.as_str());
        options.extend(names.map(|one| {
            let label = format!("{} \u{b7} {}", text(one, "name"), text(one, "range"));
            (text(one, "id"), label.into())
        }));
        keep(&mut options, &name, cx.text("flows.drive.missingRange"));
        let (set, of, on, at) = (write.clone(), file.clone(), sheet.clone(), address.clone());
        let choice = self.select("watch", options, &name, cx, move |this, name, _, cx| {
            set(this, [of.clone(), on.clone(), name, at.clone()], cx);
        });
        let form = form.child(labeled(cx.text("flows.range.watch"), choice, cx));
        if !name.is_empty() {
            return form;
        }
        let line = Line::new("address", Kind::Plain, address.into()).hint("B2:D20");
        let typed = self.plain(line, window, cx, move |this, address, cx| {
            let watch = [file.clone(), sheet.clone(), String::new(), address];
            write(this, watch, cx);
        });
        form.child(labeled(cx.text("flows.range.address"), typed, cx))
    }

    /// So many minutes before or after a meeting.
    pub(super) fn on_meeting(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut value = json!({ "calendar": "", "anchor": "start", "minutes": -15 });
        if let Value::Object(kept) = self.at(OFFSET) {
            for (key, kept) in kept {
                value[key] = kept;
            }
        }
        let one = self.at(WITH).get("subject").map(|one| match one {
            Value::String(text) => text.clone(),
            other => other.to_string(),
        });
        let write = std::rc::Rc::new(
            |this: &mut Self, offset: Value, one: Option<String>, cx: &mut Context<Self>| {
                this.change(
                    OFFSET,
                    |definition| {
                        metadata(definition).insert("calendarOffset".into(), offset);
                        let mut with = json!({ "type": OCCURRENCE_DUE });
                        if let Some(one) = one {
                            with["subject"] = one.into();
                        }
                        definition["schedule"] = json!({ "on": { "one": { "with": with } } });
                    },
                    cx,
                );
            },
        );
        let set = {
            let (write, value, one) = (write.clone(), value.clone(), one.clone());
            std::rc::Rc::new(
                move |this: &mut Self, key: &str, next: Value, cx: &mut Context<Self>| {
                    let mut value = value.clone();
                    value[key] = next;
                    write(this, value, one.clone(), cx);
                },
            )
        };
        let calendars = self.fact(ows_api::calendar::CalendarList::ID, json!({}), cx);
        let failed = matches!(calendars, Fact::Failed);
        let calendars = items(calendars);
        let mut options = vec![(String::new(), cx.text("flows.panel.choose"))];
        let open = calendars.iter().filter(|one| one["access"] != "freeBusy");
        options.extend(open.map(|one| (text(one, "id"), text(one, "name").into())));
        let calendar = text(&value, "calendar");
        keep(&mut options, &calendar, calendar.clone());
        let change = set.clone();
        let calendar = self.select(
            "calendar",
            options,
            &calendar,
            cx,
            move |this, id, _, cx| {
                change(this, "calendar", id.into(), cx);
            },
        );
        let two = |ids: [(&str, &str); 2], cx: &Context<Self>| -> Options {
            ids.map(|(value, label)| (value.to_owned(), cx.text(label)))
                .to_vec()
        };
        let options = two(
            [("all", "flows.offset.all"), ("one", "flows.offset.one")],
            cx,
        );
        let current = if one.is_some() { "one" } else { "all" };
        let (all, change) = (value.clone(), write.clone());
        let scope = self.select("scope", options, current, cx, move |this, scope, _, cx| {
            change(this, all.clone(), (scope == "one").then(String::new), cx);
        });
        let mut form = column()
            .w_full()
            .gap(px(16.))
            .child(
                labeled(cx.text("flows.offset.calendar"), calendar, cx)
                    .children(failed.then(|| wrong(cx.text("flows.hub.loadFailed"), cx))),
            )
            .child(labeled(cx.text("flows.offset.scope"), scope, cx));
        if let Some(one) = one {
            let line = Line::new("meeting", Kind::Plain, one.into());
            let (all, change) = (value.clone(), write.clone());
            let typed = self.plain(line, window, cx, move |this, id, cx| {
                change(this, all.clone(), Some(id.trim().to_owned()), cx);
            });
            form = form.child(labeled(cx.text("flows.offset.event"), typed, cx));
        }
        let options = two(
            [("start", "flows.offset.start"), ("end", "flows.offset.end")],
            cx,
        );
        let change = set.clone();
        let anchor = text(&value, "anchor");
        let anchor = self.select(
            "anchor",
            options,
            &anchor,
            cx,
            move |this, anchor, _, cx| {
                change(this, "anchor", anchor.into(), cx);
            },
        );
        let minutes = value["minutes"].as_i64().unwrap_or(-15);
        let options = two(
            [
                ("before", "flows.offset.before"),
                ("after", "flows.offset.after"),
            ],
            cx,
        );
        let current = if minutes <= 0 { "before" } else { "after" };
        let change = set.clone();
        let direction = self.select(
            "direction",
            options,
            current,
            cx,
            move |this, way, _, cx| {
                let size = minutes.abs().max(1);
                let next = if way == "before" { -size } else { size };
                change(this, "minutes", next.into(), cx);
            },
        );
        let line = Line::new("minutes", Kind::Number, minutes.abs().into());
        let count = self.typed(
            line,
            move |this, value, cx| {
                let count = value.as_ref().and_then(Value::as_i64);
                if let Some(count) = count.filter(|count| *count >= 0) {
                    let next = if minutes > 0 { count } else { -count };
                    set(this, "minutes", next.into(), cx);
                }
            },
            window,
            cx,
        );
        form.child(labeled(cx.text("flows.offset.anchor"), anchor, cx))
            .child(labeled(cx.text("flows.offset.direction"), direction, cx))
            .child(labeled(cx.text("flows.offset.minutes"), count, cx))
    }

    /// Any other event: only happenings whose fields have these values.
    pub(super) fn event_fields(
        &mut self,
        kind: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let form = column().w_full().gap(px(16.));
        let Some(event) = self.catalog.read(cx).event(kind).cloned() else {
            return form;
        };
        let data = self.at(DATA);
        let fields = event.data["properties"].as_object().into_iter().flatten();
        let mut form = form.child(hint(cx.text("flows.panel.filterLead"), cx));
        for (key, schema) in fields {
            let simple = types(schema);
            if !["string", "number", "boolean"]
                .iter()
                .any(|kind| simple.contains(kind))
            {
                continue;
            }
            let (kind, field) = (event.r#type.clone(), key.clone());
            let write = move |this: &mut Self, value: Option<Value>, cx: &mut Context<Self>| {
                let mut data = match this.at(DATA) {
                    Value::Object(data) => data,
                    _ => Map::new(),
                };
                match value.filter(|value| *value != "") {
                    Some(value) => drop(data.insert(field.clone(), value)),
                    None => drop(data.shift_remove(&field)),
                }
                let mut with = json!({ "type": kind });
                if !data.is_empty() {
                    with["data"] = data.into();
                }
                this.change(
                    &format!("{DATA}/{field}"),
                    |definition| crate::model::put(definition, WITH, Some(with)),
                    cx,
                );
            };
            let of_file = event.r#type.starts_with("files.file.");
            if of_file && matches!(key.as_str(), "id" | "parentId") {
                let target = if key == "id" {
                    Target::Entry
                } else {
                    Target::Folder
                };
                let files = Files {
                    key: format!("{DATA}/{key}"),
                    target,
                    label: cx.text(crate::model::inputs::label(target, key)),
                    hint: None,
                    required: false,
                    many: None,
                    value: data[key].clone(),
                };
                form = form.child(self.drive(files, write, window, cx));
                continue;
            }
            let place = format!("filter {key}");
            let shown = match &data[key] {
                Value::Null => Value::Null,
                Value::String(text) => text.clone().into(),
                other => other.to_string().into(),
            };
            let line = Line::new(&place, Kind::Plain, shown).hint(cx.text("flows.panel.any"));
            let typed = self.plain(line, window, cx, move |this, text, cx| {
                write(this, Some(text.into()), cx);
            });
            let path = format!("{}.{key}", event.r#type);
            form = form.child(labeled(words::label(Some(&path), key, cx), typed, cx));
        }
        form
    }
}
