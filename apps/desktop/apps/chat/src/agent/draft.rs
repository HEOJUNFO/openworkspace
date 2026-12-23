//! What a manager sets for the agent of a space. Nothing of it holds before it is saved.

use super::{DUTIES, SpaceAgent};
use crate::{
    drive::{self, File},
    wire::Room,
};
use gpui::{
    AnyElement, App, AppContext, Context, Entity, FontWeight, IntoElement, ParentElement,
    SharedString, Styled, Window, div, px,
};
use gpui_component::{
    Sizable,
    button::{Button, ButtonVariants},
    input::{Input, InputState, Textarea, TextareaState},
};
use ows_api::chat;
use ows_ui::{
    Named, Paints, Words,
    parts::{column, field, icon_button, quiet, row, symbol},
    pick::choice_button,
};
use serde_json::{Value, json};
use std::collections::HashMap;

/// The acts a manager rules on, in the page's order.
const ACTS: [&str; 7] = [
    "chat.agent.welcome",
    "chat.message.pin",
    "chat.message.unpin",
    "chat.agent.decision",
    "chat.join.admit",
    "chat.member.remove",
    "chat.conversation.update",
];

pub struct Draft {
    /// Which agent a space without one is given: empty for one's own.
    pub who: String,
    /// One's own agent can be appointed.
    pub own: bool,
    pub name: Entity<InputState>,
    named: String,
    pub duties: Vec<String>,
    sources: Vec<chat::agent_get::Source>,
    tone: Entity<InputState>,
    skill: String,
    more: Entity<TextareaState>,
    rules: Vec<Entity<InputState>>,
    welcome: Entity<InputState>,
    start: Entity<TextareaState>,
    contacts: Vec<(Entity<InputState>, String)>,
    /// The acts whose ruling was changed.
    acts: HashMap<String, String>,
}

fn line(
    value: Option<&str>,
    hint: Option<&str>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<InputState> {
    let value = value.unwrap_or_default().to_owned();
    let hint = hint.map(|hint| cx.text(hint)).unwrap_or_default();
    cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(hint)
            .default_value(value)
    })
}
fn lines(
    value: Option<&str>,
    hint: &str,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TextareaState> {
    let value = value.unwrap_or_default().to_owned();
    let hint = cx.text(hint);
    cx.new(|cx| {
        TextareaState::new(window, cx)
            .auto_grow(2, 6)
            .placeholder(hint)
            .default_value(value)
    })
}

impl Draft {
    pub fn of(found: &chat::AgentGetOutput, window: &mut Window, cx: &mut App) -> Self {
        let agent = found.agent.clone().unwrap_or_default();
        let offers = found.offers.clone().unwrap_or_default();
        let first = offers.organization.first();
        let who = match (&offers.space, &offers.own) {
            (Some(space), _) => space.id.clone(),
            (None, Some(_)) => String::new(),
            (None, None) => first.map(|one| one.id.clone()).unwrap_or_default(),
        };
        let named = if agent.agent.kind == "space" {
            agent.agent.name.clone()
        } else {
            offers.space.map(|one| one.name).unwrap_or_default()
        };
        let welcome = agent.welcome.unwrap_or_default();
        let rules = agent.rules.unwrap_or_default();
        let hint = Some("chat.spaceAgent.rulePlaceholder");
        let rules = rules.iter().map(|rule| line(Some(rule), hint, window, cx));
        let rules = rules.collect();
        let hint = Some("chat.spaceAgent.topic");
        let contacts = agent.contacts.unwrap_or_default().into_iter();
        let contacts = contacts.map(|one| (line(Some(&one.topic), hint, window, cx), one.person));
        let contacts = contacts.collect();
        Self {
            who,
            own: offers.own.is_some(),
            name: line(Some(&named), None, window, cx),
            named,
            duties: agent.duties,
            sources: agent.sources,
            tone: line(
                agent.tone.as_deref(),
                Some("chat.spaceAgent.tonePlaceholder"),
                window,
                cx,
            ),
            skill: agent.skill_id.unwrap_or_default(),
            more: lines(
                agent.instructions.as_deref(),
                "chat.spaceAgent.instructionsPlaceholder",
                window,
                cx,
            ),
            rules,
            welcome: line(
                welcome.intro.as_deref(),
                Some("chat.spaceAgent.welcomeIntroPlaceholder"),
                window,
                cx,
            ),
            start: lines(
                welcome.start_here.as_deref(),
                "chat.spaceAgent.welcomeStartPlaceholder",
                window,
                cx,
            ),
            contacts,
            acts: HashMap::new(),
        }
    }

    /// Only an agent that belongs to this space takes its name here; any other is named by whom it belongs to.
    pub fn renames(&self, found: &chat::AgentGetOutput) -> bool {
        match &found.agent {
            Some(agent) => agent.agent.kind == "space",
            None => {
                let space = found
                    .offers
                    .as_ref()
                    .and_then(|offers| offers.space.as_ref());
                space.is_some_and(|space| space.id == self.who)
            }
        }
    }

    /// What was entered, as the workspace takes it.
    pub fn entered(&self, renames: bool, cx: &App) -> Value {
        let text = |line: &Entity<InputState>| line.read(cx).value().trim().to_owned();
        let texts = |lines: &Entity<TextareaState>| lines.read(cx).value().trim().to_owned();
        let duties = DUTIES
            .iter()
            .filter(|duty| self.duties.iter().any(|one| one == *duty));
        let sources = self.sources.iter();
        let sources = sources.map(|one| json!({ "type": one.r#type, "id": one.id }));
        let rules = self.rules.iter().map(text).filter(|rule| !rule.is_empty());
        let contacts = self.contacts.iter().filter_map(|(topic, person)| {
            let topic = text(topic);
            let whole = !topic.is_empty() && !person.is_empty();
            whole.then(|| json!({ "topic": topic, "person": person }))
        });
        let mut input = json!({
            "duties": duties.collect::<Vec<_>>(),
            "tone": text(&self.tone),
            "skill": self.skill,
            "instructions": texts(&self.more),
            "sources": sources.collect::<Vec<_>>(),
            "contacts": contacts.collect::<Vec<_>>(),
            "rules": rules.collect::<Vec<_>>(),
            "welcome": {},
        });
        for (name, value) in [
            ("intro", text(&self.welcome)),
            ("startHere", texts(&self.start)),
        ] {
            if !value.is_empty() {
                input["welcome"][name] = value.into();
            }
        }
        let name = text(&self.name);
        if renames && name != self.named {
            input["displayName"] = name.into();
        }
        if !self.acts.is_empty() {
            let acts = self.acts.iter();
            let acts = acts.map(|(act, ruling)| json!({ "capability": act, "ruling": ruling }));
            input["actRules"] = acts.collect();
        }
        input
    }

    pub fn draw_sources(&self, may: bool, cx: &mut Context<SpaceAgent>) -> AnyElement {
        let paint = cx.paint();
        let sources = self.sources.iter().enumerate().map(|(at, source)| {
            let shut = source.restricted == Some(true);
            let name: SharedString = if shut {
                cx.text("chat.spaceAgent.sourceRestricted")
            } else {
                source.name.clone().unwrap_or(source.id.clone()).into()
            };
            let icon = match source.r#type.as_str() {
                _ if shut => "lock",
                "drive.folder" => "folder",
                _ => "description",
            };
            let unread = source.unreadable_by.map(|count| {
                let words = [("count", count.into())];
                let words = cx.text_with("chat.spaceAgent.unreadableBy", &words);
                let words = quiet(words, cx);
                if count > 0 {
                    words.text_color(paint.error)
                } else {
                    words
                }
            });
            let label = [("name", (&*name).into())];
            let label = cx.text_with("chat.spaceAgent.removeSource", &label);
            let remove = may.then(|| {
                icon_button(("remove-source", at), "close", label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.change(cx, |draft| {
                            draft.sources.remove(at);
                        });
                    }))
                    .named(format!("remove-source {name}"))
            });
            row()
                .gap(px(8.))
                .child(symbol(icon).size(px(18.)))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().child(name.clone()))
                        .children(unread),
                )
                .children(remove)
        });
        let sources: Vec<_> = sources.collect();
        let none = sources
            .is_empty()
            .then(|| quiet(cx.text("chat.spaceAgent.noSources"), cx));
        let add = may.then(|| {
            Button::new("add-source")
                .ghost()
                .small()
                .label(cx.text("chat.spaceAgent.addSource"))
                .on_click(cx.listener(|_, _, window, cx| {
                    let view = cx.entity().downgrade();
                    drive::ask(
                        true,
                        move |file: &File, _, cx| {
                            let kind = if file.folder {
                                "drive.folder"
                            } else {
                                "drive.file"
                            };
                            let source = chat::agent_get::Source {
                                r#type: kind.into(),
                                id: file.id.clone(),
                                name: Some(file.name.clone()),
                                ..Default::default()
                            };
                            let add = |draft: &mut Draft| {
                                if draft.sources.iter().all(|one| one.id != source.id) {
                                    draft.sources.push(source);
                                }
                            };
                            view.update(cx, |this, cx| this.change(cx, add)).ok();
                        },
                        window,
                        cx,
                    );
                }))
                .named("add-source")
        });
        column()
            .gap(px(8.))
            .child(quiet(cx.text("chat.spaceAgent.sourcesMeans"), cx))
            .children(sources)
            .children(none)
            .children(add.map(|add| div().flex().child(add)))
            .into_any_element()
    }

    pub fn draw_behavior(
        &self,
        found: &chat::AgentGetOutput,
        may: bool,
        cx: &mut Context<SpaceAgent>,
    ) -> AnyElement {
        let skill = found.agent.as_ref().and_then(|agent| agent.skill.as_ref());
        let skill = skill.map(|skill| {
            let from = cx.text(if skill.source == "organization" {
                "chat.spaceAgent.skillOrg"
            } else {
                "chat.spaceAgent.skillShipped"
            });
            quiet(format!("{} \u{b7} {from}", skill.name), cx)
        });
        let offered = found.available_skills.as_deref().unwrap_or_default();
        let choice = (may && !offered.is_empty()).then(|| {
            let of_house = (String::new(), cx.text("chat.spaceAgent.skillDefault"));
            let offered = offered.iter().map(|one| {
                let name = if one.is_default {
                    let first = cx.text("chat.spaceAgent.skillDefaultTag");
                    format!("{} ({first})", one.name)
                } else {
                    one.name.clone()
                };
                (one.id.clone(), name.into())
            });
            let choices = [of_house].into_iter().chain(offered).collect();
            let view = cx.entity();
            let choice = choice_button("agent-skill", &self.skill, choices, move |id, _, cx| {
                view.update(cx, |this, cx| this.change(cx, |draft| draft.skill = id));
            });
            let choice = div().flex().child(choice);
            field(cx.text("chat.spaceAgent.skillChoose"), choice, cx)
        });
        let more = Textarea::new(&self.more).disabled(!may);
        let more = div().relative().child(more).named("agent-instructions");
        let tone = Input::new(&self.tone).disabled(!may);
        let tone = div().relative().child(tone).named("agent-tone");
        column()
            .gap(px(12.))
            .children(skill)
            .children(choice)
            .child(field(cx.text("chat.spaceAgent.instructions"), more, cx))
            .child(quiet(cx.text("chat.spaceAgent.skillSecurityNote"), cx))
            .child(field(cx.text("chat.spaceAgent.tone"), tone, cx))
            .into_any_element()
    }

    pub fn draw_rules(&self, may: bool, cx: &mut Context<SpaceAgent>) -> AnyElement {
        let rules = self.rules.iter().enumerate().map(|(at, rule)| {
            let index = [("index", (at as i64 + 1).into())];
            let label = cx.text_with("chat.spaceAgent.removeRule", &index);
            let remove = may.then(|| {
                icon_button(("remove-rule", at), "close", label).on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.change(cx, |draft| {
                            draft.rules.remove(at);
                        });
                    },
                ))
            });
            let line = Input::new(rule).disabled(!may);
            let line = div().relative().flex_1().child(line);
            row()
                .gap(px(8.))
                .child(line.named(format!("agent-rule {}", at + 1)))
                .children(remove)
        });
        let rules: Vec<_> = rules.collect();
        let add = may.then(|| {
            let add = Button::new("add-rule")
                .ghost()
                .small()
                .label(cx.text("chat.spaceAgent.addRule"))
                .on_click(cx.listener(|this, _, window, cx| {
                    let hint = Some("chat.spaceAgent.rulePlaceholder");
                    let rule = line(None, hint, window, cx);
                    rule.update(cx, |rule, cx| rule.focus(window, cx));
                    this.change(cx, |draft| draft.rules.push(rule));
                }));
            div().flex().child(add.named("add-rule"))
        });
        let welcome = Input::new(&self.welcome).disabled(!may);
        let welcome = div().relative().child(welcome).named("agent-welcome");
        let start = Textarea::new(&self.start).disabled(!may);
        let start = div().relative().child(start).named("agent-start");
        column()
            .gap(px(12.))
            .child(quiet(cx.text("chat.spaceAgent.rulesMeans"), cx))
            .children(rules)
            .children(add)
            .child(field(cx.text("chat.spaceAgent.welcomeIntro"), welcome, cx))
            .child(field(cx.text("chat.spaceAgent.welcomeStart"), start, cx))
            .into_any_element()
    }

    /// What the agent may do by itself, what it asks a manager for, and what it never does.
    pub fn draw_acts(
        &self,
        agent: &chat::agent_get::Agent,
        may: bool,
        cx: &mut Context<SpaceAgent>,
    ) -> Option<AnyElement> {
        let acts = agent.acts.as_deref().unwrap_or_default();
        let shown = ACTS.iter().filter_map(|act| {
            let entry = acts.iter().find(|entry| entry.capability == *act)?;
            let label = cx.text(&format!("chat.spaceAgent.act.{}", act.replace('.', "_")));
            let never = entry.most == "never";
            let why = never.then(|| {
                let own = agent.agent.kind == "space" && *act == "chat.agent.decision";
                quiet(
                    cx.text(if own {
                        "chat.spaceAgent.noPersonalDrive"
                    } else {
                        "chat.spaceAgent.actNeverLocked"
                    }),
                    cx,
                )
            });
            let ruling = self.acts.get(*act).unwrap_or(&entry.ruling);
            let name = |ruling: &str, cx: &App| match ruling {
                "free" => cx.text("chat.spaceAgent.ruling.free"),
                "ask" => cx.text("chat.spaceAgent.ruling.ask"),
                _ => cx.text("chat.spaceAgent.ruling.never"),
            };
            let choice = if may && !never {
                let allowed = ["free", "ask", "never"].into_iter();
                let allowed = allowed.filter(|one| entry.most == "free" || *one != "free");
                let choices = allowed.map(|one| (one.to_owned(), name(one, cx))).collect();
                let view = cx.entity();
                let choice = choice_button(*act, ruling, choices, move |ruling, _, cx| {
                    view.update(cx, |this, cx| {
                        this.change(cx, |draft| {
                            draft.acts.insert((*act).into(), ruling);
                        });
                    });
                });
                choice.into_any_element()
            } else {
                name(ruling, cx).into_any_element()
            };
            Some(
                row()
                    .gap(px(12.))
                    .child(column().flex_1().min_w_0().child(label).children(why))
                    .child(choice),
            )
        });
        let shown: Vec<_> = shown.collect();
        (!shown.is_empty()).then(|| {
            column()
                .gap(px(8.))
                .child(title("chat.spaceAgent.actRules", cx))
                .child(quiet(cx.text("chat.spaceAgent.actRulesMeans"), cx))
                .children(shown)
                .into_any_element()
        })
    }

    /// Who answers what the agent cannot.
    pub fn draw_contacts(
        &self,
        room: &Room,
        may: bool,
        cx: &mut Context<SpaceAgent>,
    ) -> Option<AnyElement> {
        if !may && self.contacts.is_empty() {
            return None;
        }
        let nobody = (String::new(), cx.text("chat.spaceAgent.person"));
        let people = room.people().iter();
        let people = people.filter(|person| person.external != Some(true));
        let people = people.map(|person| (person.id.clone(), person.name.clone().into()));
        let people: Vec<(String, SharedString)> = [nobody].into_iter().chain(people).collect();
        let contacts = self
            .contacts
            .iter()
            .enumerate()
            .map(|(at, (topic, person))| {
                let view = cx.entity();
                let who = if may {
                    let name = format!("agent-contact {}", at + 1);
                    choice_button(name, person, people.clone(), move |person, _, cx| {
                        view.update(cx, |this, cx| {
                            this.change(cx, |draft| draft.contacts[at].1 = person);
                        });
                    })
                    .into_any_element()
                } else {
                    room.name_of(person, cx).into_any_element()
                };
                let named = topic.read(cx).value();
                let label = [("topic", (&*named).into())];
                let label = cx.text_with("chat.spaceAgent.removeContact", &label);
                let remove = may.then(|| {
                    icon_button(("remove-contact", at), "close", label).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.change(cx, |draft| {
                                draft.contacts.remove(at);
                            });
                        },
                    ))
                });
                let topic = Input::new(topic).disabled(!may);
                let topic = div().relative().flex_1().child(topic);
                row()
                    .gap(px(8.))
                    .child(topic.named(format!("agent-topic {}", at + 1)))
                    .child(who)
                    .children(remove)
            });
        let contacts: Vec<_> = contacts.collect();
        let add = may.then(|| {
            let add = Button::new("add-contact")
                .ghost()
                .small()
                .label(cx.text("chat.spaceAgent.addContact"))
                .on_click(cx.listener(|this, _, window, cx| {
                    let topic = line(None, Some("chat.spaceAgent.topic"), window, cx);
                    topic.update(cx, |topic, cx| topic.focus(window, cx));
                    this.change(cx, |draft| draft.contacts.push((topic, String::new())));
                }));
            div().flex().child(add.named("add-contact"))
        });
        let list = column()
            .gap(px(8.))
            .child(title("chat.spaceAgent.contacts", cx))
            .child(quiet(cx.text("chat.spaceAgent.contactsMeans"), cx))
            .children(contacts)
            .children(add);
        Some(list.into_any_element())
    }
}

/// The name of a part of the dialog.
pub fn title(id: &str, cx: &App) -> AnyElement {
    div()
        .font_weight(FontWeight::SEMIBOLD)
        .child(cx.text(id))
        .into_any_element()
}
