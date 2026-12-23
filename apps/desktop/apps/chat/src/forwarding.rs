//! Automatic forwarding: what is posted in a space goes on to another conversation, or a chat outside the workspace
//! is brought in. Everyone in the space sees where its messages go; who manages it makes, pauses and removes rules.

use crate::{
    Chat,
    agent::small,
    new::{Finds, Recipients},
    sending::new_id,
    wire::{ListPosts, Post, Room},
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window, div, prelude::*, px,
};
use gpui_component::{
    Disableable, WindowExt,
    button::{Button, ButtonVariants},
    checkbox::Checkbox,
    input::{Input, InputEvent, InputState},
};
use ows_api::chat;
use ows_ui::{
    Answer, Calls, Loaded, Named, Paints, Route, Words, open,
    parts::{Parts, column, failed, icon_button, quiet, row, waiting},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;

/// A rule as the workspace tells of it, with the names of the places it joins.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    rule: Rule,
    version: i64,
    source_name: String,
    flow: Option<String>,
    #[serde(default)]
    receive_private_text: bool,
    destinations: Vec<Destination>,
}
#[derive(Clone, Deserialize)]
struct Rule {
    id: String,
    direction: String,
    state: String,
    stopped: Option<Stopped>,
}
#[derive(Clone, Deserialize)]
struct Stopped {
    why: String,
}
#[derive(Clone, Deserialize)]
struct Destination {
    recipient: Recipient,
    name: String,
    members: Option<Vec<String>>,
}
#[derive(Clone, Deserialize)]
struct Recipient {
    kind: String,
    id: String,
}
/// What a message becomes where it arrives.
#[derive(Clone, Deserialize)]
struct Shown {
    name: String,
    text: String,
    refusal: Option<String>,
}

impl Entry {
    fn comes_in(&self) -> bool {
        self.rule.direction == "incoming"
    }
    fn places(&self) -> String {
        let names: Vec<_> = self.destinations.iter().map(|one| &*one.name).collect();
        names.join(", ")
    }
}

/// The rules of the space that is open.
pub struct Rules {
    room: String,
    entries: Loaded<Vec<Entry>>,
    _follows: Subscription,
}
impl Rules {
    pub fn new(room: String, cx: &mut Context<Self>) -> Self {
        let follows = cx.follow(&["chat.forwardrule."], Self::read);
        let mut this = Self {
            room,
            entries: Loaded::Waiting,
            _follows: follows,
        };
        this.read(cx);
        this
    }
    fn read(&mut self, cx: &mut Context<Self>) {
        let room = self.room.clone();
        cx.work(
            move |api| {
                let (mut entries, mut after) = (vec![], None::<String>);
                loop {
                    let mut input = json!({ "conversation": room, "limit": 100 });
                    if let Some(after) = after {
                        input["after"] = after.into();
                    }
                    let page = api.call_value("chat.forwardrule.list", &input)?;
                    let rules = page["rules"].as_array().into_iter().flatten();
                    entries.extend(rules.filter_map(|rule| Entry::deserialize(rule).ok()));
                    after = page["next"].as_str().map(str::to_owned);
                    if after.is_none() {
                        return Ok(entries);
                    }
                }
            },
            |this, answer, cx| {
                this.entries = match answer {
                    Ok(entries) => Loaded::Ready(entries),
                    Err(error) => Loaded::Failed(error),
                };
                cx.notify();
            },
        );
    }
    /// What everyone in the space is told above it: where its messages go and what comes in.
    pub fn lines(&self, manages: bool, cx: &App) -> Vec<(&'static str, SharedString)> {
        let entries = self.entries.ready().into_iter().flatten();
        let entries: Vec<_> = entries.collect();
        let works = |entry: &&&Entry| entry.rule.state == "active";
        let names = |comes_in: bool| {
            let of = entries.iter().filter(works);
            let of = of.filter(|entry| entry.comes_in() == comes_in);
            let mut names: Vec<_> = of.map(|entry| entry.places()).collect();
            names.dedup();
            names.join(", ")
        };
        let said = |comes_in: bool, name: &'static str, id: &str| {
            let targets = names(comes_in);
            let words = || cx.text_with(id, &[("targets", (&targets).into())]);
            (!targets.is_empty()).then(|| (name, words()))
        };
        let stopped = entries.iter().any(|entry| entry.rule.state == "stopped");
        let stopped =
            (manages && stopped).then(|| ("rules-stopped", cx.text("chat.rules.stoppedNotice")));
        let out = said(false, "rules-out", "chat.rules.header");
        let into = said(true, "rules-in", "chat.rules.sourceHeader");
        [out, into, stopped].into_iter().flatten().collect()
    }
}

impl Chat {
    pub fn show_forwarding(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rules) = self.rules.clone() else {
            return;
        };
        let room = room.clone();
        let view = cx.new(|cx| Forwarding::new(room, rules, window, cx));
        window.open_dialog(cx, move |dialog, _, cx| {
            dialog
                .w(px(600.))
                .title(cx.text("chat.rules.title"))
                .child(view.clone())
        });
    }
}

struct Forwarding {
    room: Room,
    rules: Entity<Rules>,
    finds: Entity<Recipients>,
    /// Where new messages shall go, and what makes a second click not a second rule.
    chosen: Option<(chat::recipient_search::Result, String)>,
    receives: bool,
    sends: bool,
    /// The message that is shown as an example, or words written for it.
    examples: Vec<Post>,
    example: Option<String>,
    words: Entity<InputState>,
    shown: Option<Shown>,
    turn: usize,
    /// Who is behind a place outside the workspace, by rule and place, as far as it tells.
    people: HashMap<(String, String), Members>,
    /// The rule whose removal is to be confirmed.
    removing: Option<String>,
    problem: Option<SharedString>,
    busy: bool,
    _follows: Vec<Subscription>,
}
#[derive(Clone, Default, Deserialize)]
struct Members {
    members: Option<Vec<String>>,
    next: Option<String>,
}

impl Forwarding {
    fn new(room: Room, rules: Entity<Rules>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let kinds = ["member", "conversation", "target", "outsidePerson"];
        let from = Finds::Rule {
            from: room.id.clone(),
        };
        let finds = cx.new(|cx| Recipients::new(&kinds, from, window, cx));
        let sample = cx.text("chat.rules.exampleText");
        let words = cx.new(|cx| InputState::new(window, cx).default_value(sample));
        let follows = vec![
            cx.observe(&rules, |_, _, cx| cx.notify()),
            cx.subscribe(
                &finds,
                |this, _, found: &chat::recipient_search::Result, cx| {
                    this.chosen = Some((found.clone(), new_id()));
                    (this.receives, this.sends) = (false, false);
                    this.look(cx);
                },
            ),
            cx.subscribe(&words, |this, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    this.look(cx);
                }
            }),
        ];
        let mut this = Self {
            room,
            rules,
            finds,
            chosen: None,
            receives: false,
            sends: false,
            examples: vec![],
            example: None,
            words,
            shown: None,
            turn: 0,
            people: HashMap::new(),
            removing: None,
            problem: None,
            busy: false,
            _follows: follows,
        };
        this.read_examples(cx);
        this
    }
    fn read_examples(&mut self, cx: &mut Context<Self>) {
        if !self.room.manages() {
            return;
        }
        let input = chat::MessageListInput {
            conversation: self.room.id.clone(),
            limit: Some(20),
            ..Default::default()
        };
        cx.call::<ListPosts>(input, |this, answer, _| {
            let posts = answer.map(|page| page.messages).unwrap_or_default();
            let posts = posts
                .into_iter()
                .filter(|post| post.notice.is_none() && post.is_whole());
            this.examples = posts.filter(|post| !post.text.trim().is_empty()).collect();
            this.examples.reverse();
        });
    }
    /// Whether the chosen place can only be read from.
    fn only_receives(&self) -> bool {
        let target = self.chosen.as_ref().and_then(|one| one.0.target.as_ref());
        target.is_some_and(|target| {
            !target.can.post || (target.paired_writes_only == Some(true) && !self.sends)
        })
    }
    fn recipient(&self) -> Option<Value> {
        let (one, _) = self.chosen.as_ref()?;
        let id = one.target.as_ref().map(|target| target.id.clone());
        let id = id.or_else(|| one.id.clone())?;
        Some(json!({ "kind": one.kind, "id": id }))
    }
    /// Shows what a message becomes at the chosen place. Nothing is sent.
    fn look(&mut self, cx: &mut Context<Self>) {
        self.turn += 1;
        (self.shown, self.problem) = (None, None);
        cx.notify();
        let Some(recipient) = self.recipient().filter(|_| !self.only_receives()) else {
            return;
        };
        let words = self.words.read(cx).value().trim().to_owned();
        let words = if words.is_empty() {
            cx.text("chat.rules.exampleText").to_string()
        } else {
            words
        };
        let mut input =
            json!({ "conversation": self.room.id, "recipient": recipient, "example": words });
        if let Some(message) = &self.example {
            input["message"] = message.clone().into();
        }
        let turn = self.turn;
        cx.work(
            move |api| api.call_value("chat.forwardrule.preview", &input),
            move |this, answer: Answer<Value>, cx| {
                if turn != this.turn {
                    return;
                }
                match answer {
                    Ok(found) => this.shown = Shown::deserialize(&found["destinations"][0]).ok(),
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                cx.notify();
            },
        );
    }
    fn act(
        &mut self,
        capability: &'static str,
        input: Value,
        window: &Window,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, Value, &mut Window, &mut Context<Self>) + 'static,
    ) {
        (self.busy, self.problem, self.removing) = (true, None, None);
        cx.work_in(
            window,
            move |api| api.call_value(capability, &input),
            |this, answer: Answer<Value>, window, cx| {
                this.busy = false;
                match answer {
                    Ok(answer) => then(this, answer, window, cx),
                    Err(error) => this.problem = Some(cx.problem(&error)),
                }
                this.rules.update(cx, Rules::read);
                cx.notify();
            },
        );
        cx.notify();
    }
    fn create(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (Some(recipient), Some((_, operation))) = (self.recipient(), &self.chosen) else {
            return;
        };
        let mut input = json!({
            "conversation": self.room.id, "recipient": recipient, "operation": operation,
        });
        if self.receives {
            input["receivePrivateText"] = true.into();
        }
        if self.sends {
            input["sendPairedText"] = true.into();
        }
        self.act(
            "chat.forwardrule.create",
            input,
            window,
            cx,
            |this, _, _, _| {
                (this.chosen, this.shown) = (None, None);
            },
        );
    }
    fn read_people(&mut self, entry: &Entry, place: &str, window: &Window, cx: &mut Context<Self>) {
        let key = (entry.rule.id.clone(), place.to_owned());
        let before = self.people.get(&key).cloned().unwrap_or_default();
        let mut input = json!({
            "conversation": self.room.id, "rule": entry.rule.id, "target": place,
        });
        if let Some(next) = &before.next {
            input["after"] = next.clone().into();
        }
        cx.work_in(
            window,
            move |api| api.call_value("chat.forwardrule.members", &input),
            |this, answer: Answer<Value>, _, cx| {
                let page = answer
                    .ok()
                    .and_then(|page| Members::deserialize(&page).ok());
                let mut page = page.unwrap_or_default();
                if let Some(new) = &mut page.members {
                    let mut all = before.members.unwrap_or_default();
                    new.retain(|name| !all.contains(name));
                    all.append(new);
                    *new = all;
                }
                this.people.insert(key, page);
                cx.notify();
            },
        );
    }

    fn entry(&self, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let manages = self.room.manages();
        let (from, to) = (entry.source_name.clone(), entry.places());
        let title = match &*entry.rule.direction {
            "incoming" => "chat.rules.incomingDirection",
            "two-way" => "chat.rules.pairedDirection",
            _ => "chat.rules.direction",
        };
        let title = cx.text_with(
            title,
            &[("source", (&from).into()), ("target", (&to).into())],
        );
        let mut state = cx
            .text(&format!("chat.rules.state.{}", entry.rule.state))
            .to_string();
        if let Some(stopped) = &entry.rule.stopped {
            let why = cx.text(&format!("chat.rules.why.{}", stopped.why));
            state = format!("{state} \u{b7} {why}");
        }
        let mut lines: Parts = vec![quiet(state, cx).into_any_element()];
        let goes_out = !entry.comes_in();
        for place in entry.destinations.iter().filter(|_| goes_out) {
            let outside = place.recipient.kind == "target";
            let key = (entry.rule.id.clone(), place.recipient.id.clone());
            let read = self.people.get(&key);
            let people = if outside {
                read.map(|read| read.members.clone())
            } else {
                Some(place.members.clone())
            };
            lines.extend(people.map(|people| {
                let people = match people {
                    Some(people) if people.is_empty() => cx.text("chat.rules.noMembers"),
                    Some(people) => people.join(", ").into(),
                    None => cx.text("chat.rules.unknown"),
                };
                let given = [
                    ("name", (&place.name).into()),
                    ("people", (&*people).into()),
                ];
                let words = cx.text_with("chat.rules.destinationMembers", &given);
                quiet(words, cx).into_any_element()
            }));
            let more = read.is_some_and(|read| read.next.is_some());
            if outside && (read.is_none() || more) {
                let label = if more {
                    "chat.rules.morePeople"
                } else {
                    "chat.rules.showPeople"
                };
                let label = cx.text_with(label, &[("name", (&place.name).into())]);
                let (entry, id) = (entry.clone(), place.recipient.id.clone());
                let button = Button::new(SharedString::from(format!("people {}", key.1)))
                    .link()
                    .label(label)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.read_people(&entry, &id, window, cx);
                    }));
                lines.push(row().child(button).into_any_element());
            }
        }
        if entry.receive_private_text {
            let words = cx.text("chat.rules.receivingPrivateText");
            lines.push(quiet(words, cx).into_any_element());
        }
        if let Some(flow) = &entry.flow {
            let route = Route::of(["flows", "f", flow]);
            lines.push(if manages {
                let button = Button::new("open-flow")
                    .link()
                    .label(cx.text("chat.rules.openFlow"))
                    .on_click(move |_, window, cx| {
                        window.close_dialog(cx);
                        open(route.clone(), window, cx);
                    });
                row().child(button).into_any_element()
            } else {
                quiet(cx.text("chat.rules.managedInFlows"), cx).into_any_element()
            });
        }
        column()
            .relative()
            .gap(px(4.))
            .p(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(cx.paint().outline_variant)
            .child(title)
            .children(lines)
            .children(manages.then(|| self.buttons(entry, cx)))
            .named(format!("rule {to}"))
            .into_any_element()
    }
    fn buttons(&self, entry: &Entry, cx: &mut Context<Self>) -> AnyElement {
        let input = json!({ "rule": entry.rule.id, "expectedVersion": entry.version });
        let does = |capability: &'static str| {
            let input = input.clone();
            move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                this.act(capability, input.clone(), window, cx, |_, _, _, _| {});
            }
        };
        let busy = self.busy;
        let mut buttons: Parts = vec![];
        if self.removing.as_ref() == Some(&entry.rule.id) {
            let keep = |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
                this.removing = None;
                cx.notify();
            };
            buttons.push(small("rule-keep".into(), "chat.cancel", busy, cx, keep));
            let remove = does("chat.forwardrule.remove");
            let label = "chat.rules.confirmRemove";
            buttons.push(small("rule-gone".into(), label, busy, cx, remove));
        } else {
            if entry.flow.is_none() && !entry.receive_private_text {
                let input = input.clone();
                let customize =
                    move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                        let capability = "chat.forwardrule.customize";
                        this.act(
                            capability,
                            input.clone(),
                            window,
                            cx,
                            |_, answer, window, cx| {
                                if let Some(flow) = answer["flow"].as_str() {
                                    window.close_dialog(cx);
                                    open(Route::of(["flows", "f", flow]), window, cx);
                                }
                            },
                        );
                    };
                let label = "chat.rules.customize";
                buttons.push(small("rule-flow".into(), label, busy, cx, customize));
            }
            let (name, label, turn) = if entry.rule.state == "active" {
                (
                    "rule-pause",
                    "chat.rules.pause",
                    does("chat.forwardrule.pause"),
                )
            } else {
                (
                    "rule-resume",
                    "chat.rules.resume",
                    does("chat.forwardrule.resume"),
                )
            };
            buttons.push(small(name.into(), label, busy, cx, turn));
            let id = entry.rule.id.clone();
            let remove = move |this: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
                this.removing = Some(id.clone());
                cx.notify();
            };
            buttons.push(small("rule-remove".into(), "chat.remove", busy, cx, remove));
        }
        row()
            .flex_wrap()
            .justify_end()
            .gap(px(4.))
            .children(buttons)
            .into_any_element()
    }

    /// Making a rule: where to, what it looks like there, and what else it does.
    fn making(&self, cx: &mut Context<Self>) -> AnyElement {
        let Some((one, _)) = &self.chosen else {
            return column()
                .gap(px(6.))
                .child(cx.text("chat.rules.target"))
                .child(self.finds.clone())
                .into_any_element();
        };
        let drop = icon_button("rule-target-gone", "close", cx.text("chat.close"));
        let drop = drop.on_click(cx.listener(|this, _, _, cx| {
            (this.chosen, this.receives, this.sends) = (None, false, false);
            this.look(cx);
        }));
        let target = one.target.as_ref();
        let paired = target.is_some_and(|target| target.paired_writes_only == Some(true));
        let private = target
            .filter(|target| target.private_pairing == Some(true) && target.connection == "app");
        let check = |name: &'static str, label: SharedString, on: bool| {
            Checkbox::new(name)
                .label(label)
                .checked(on)
                .disabled(self.busy)
        };
        let receives = private.map(|target| {
            let label = if self.only_receives() || paired {
                "chat.rules.receiveOnly"
            } else {
                "chat.rules.receivePrivateText"
            };
            let label = cx.text_with(label, &[("platform", (&target.display.platform).into())]);
            check("rule-receives", label, self.receives).on_click(cx.listener(
                |this, on: &bool, _, cx| {
                    this.receives = *on;
                    this.sends &= *on;
                    this.look(cx);
                },
            ))
        });
        let sends = target.filter(|target| paired && target.can.post && self.receives);
        let sends = sends.map(|_| {
            let label = cx.text_with("chat.rules.sendPaired", &[("target", (&one.name).into())]);
            check("rule-sends", label, self.sends).on_click(cx.listener(
                |this, on: &bool, _, cx| {
                    this.sends = *on;
                    this.look(cx);
                },
            ))
        });
        let refused = self
            .shown
            .as_ref()
            .is_some_and(|shown| shown.refusal.is_some());
        let only = self.only_receives();
        let ready = if only {
            self.receives
        } else {
            self.shown.is_some() && !refused
        };
        let label = if only {
            "chat.rules.startReceiving"
        } else {
            "chat.rules.enable"
        };
        let enable = Button::new("rule-enable")
            .primary()
            .label(cx.text(label))
            .loading(self.busy)
            .disabled(self.busy || !ready)
            .on_click(cx.listener(|this, _, window, cx| this.create(window, cx)))
            .named("rule-enable");
        column()
            .gap(px(10.))
            .child(
                row()
                    .gap(px(6.))
                    .child(cx.text("chat.rules.target"))
                    .child(div().min_w_0().truncate().child(one.name.clone()))
                    .child(drop.named("rule-target-gone")),
            )
            .children(receives)
            .children(sends)
            .children((!only).then(|| self.example(cx)))
            .child(row().justify_end().child(enable))
            .into_any_element()
    }
    fn example(&self, cx: &mut Context<Self>) -> AnyElement {
        let choose = |id: Option<String>, label: SharedString, cx: &mut Context<Self>| {
            let on = self.example == id;
            let name = SharedString::from(format!("example {label}"));
            let button = Button::new(name.clone()).label(label).map(|button| {
                if on {
                    button.primary()
                } else {
                    button.outline()
                }
            });
            button
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.example = id.clone();
                    this.look(cx);
                }))
                .named(name)
        };
        // The latest few are enough to see what arrives.
        let posts = self.examples.iter().take(4);
        let posts = posts.map(|post| (post.id.clone(), crate::text::snippet(&post.text, 28)));
        let mut choices = vec![choose(None, cx.text("chat.rules.writeExample"), cx)];
        for (id, words) in posts.collect::<Vec<_>>() {
            choices.push(choose(Some(id), words.into(), cx));
        }
        let own = self.example.is_none().then(|| Input::new(&self.words));
        let shown = self.shown.as_ref().map(|shown| {
            let words = match &shown.refusal {
                Some(why) => cx.text(&format!("chat.forward.refusal.{why}")),
                None => shown.text.clone().into(),
            };
            column()
                .relative()
                .gap(px(4.))
                .p(px(12.))
                .rounded(px(8.))
                .bg(cx.paint().surface_container)
                .child(quiet(shown.name.clone(), cx))
                .child(words)
                .named("rule-preview")
        });
        column()
            .gap(px(8.))
            .child(quiet(cx.text("chat.rules.exampleMessage"), cx))
            .child(div().flex().flex_wrap().gap(px(6.)).children(choices))
            .children(own)
            .children(shown)
            .into_any_element()
    }
}

impl Render for Forwarding {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let names: Vec<_> = self.room.people().iter().map(|one| &*one.name).collect();
        let (source, people) = (self.room.name(cx), names.join(", "));
        let given = [("source", (&*source).into()), ("people", (&people).into())];
        let members = cx.text_with("chat.rules.sourceMembers", &given);
        let entries = match &self.rules.read(cx).entries {
            Loaded::Waiting => vec![waiting(cx).into_any_element()],
            Loaded::Failed(error) => {
                let error = error.clone();
                let again = cx.listener(|this, _, _, cx| this.rules.update(cx, Rules::read));
                vec![failed(&error, again, cx).into_any_element()]
            }
            Loaded::Ready(entries) if entries.is_empty() => {
                vec![quiet(cx.text("chat.rules.empty"), cx).into_any_element()]
            }
            Loaded::Ready(entries) => {
                let entries = entries.clone();
                entries.iter().map(|entry| self.entry(entry, cx)).collect()
            }
        };
        let problem = self.problem.clone().map(|problem| {
            div()
                .relative()
                .text_color(cx.paint().error)
                .child(problem)
                .named("form-problem")
        });
        column()
            .gap(px(12.))
            .child(quiet(members, cx))
            .children(entries)
            .children(self.room.manages().then(|| self.making(cx)))
            .children(problem)
    }
}
