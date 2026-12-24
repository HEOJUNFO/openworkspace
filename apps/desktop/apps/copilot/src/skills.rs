//! The person's skills: instructions written once, that Copilot, the agent and the flows follow. A new one is written,
//! made from a template, drafted by the agent or read from a file, and is off until it is turned on.

use crate::skill_text::{self, Linked};
use gpui::{
    AnyElement, App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div,
    prelude::*, px,
};
use gpui_component::{Disableable, switch::Switch};
use ows_api::copilot::{
    SkillCopy, SkillCopyInput, SkillCreate, SkillCreateInput, SkillDraft, SkillDraftInput,
    SkillGet, SkillGetInput, SkillList, SkillListInput, SkillPublish, SkillPublishInput,
    SkillShare, SkillShareInput, SkillTemplateList, SkillTemplateListInput, SkillTurnoff,
    SkillTurnoffInput, SkillTurnon, SkillTurnonInput, SkillUnpublish, SkillUnpublishInput,
    SkillUpdate, SkillUpdateInput,
    skill_get::Skill,
    skill_template_list::{Template, Translation},
};
use ows_client::Api;
use ows_ui::{
    Answer, Named, Route, Words, Workspace,
    board::{Board, Body, Reading, Sheet, press, press_first, reading},
    cards::{Tone, block, front, line, lines, note, state},
    files,
    form::{Choice, Form},
    markdown::markdown,
    parts::{Ask, Parts, confirm, empty, quiet, row, toast, toast_note},
};

/// `SKILL_LIMITS` of platform/core/src/skills.ts.
const NAME_MOST: usize = 100;
const LINE_MOST: usize = 1024;

/// What a form begins with.
#[derive(Clone, Default)]
struct Begun {
    name: String,
    description: String,
    instructions: String,
}

pub struct Skills;

pub struct Listed {
    skills: Vec<Skill>,
    flows: Vec<Linked>,
}

fn turn(api: &Api, id: String, on: bool) -> Answer<Skill> {
    match on {
        true => api.call::<SkillTurnon>(&SkillTurnonInput { id }),
        false => api.call::<SkillTurnoff>(&SkillTurnoffInput { id }),
    }
}

/// The switch of a skill, wherever it is shown.
fn switch<S: Sheet>(skill: &Skill, busy: bool, cx: &mut Context<Board<S>>) -> AnyElement {
    let id = skill.id.clone();
    let named = [("name", (&skill.name).into())];
    let label = cx.text_with("copilot.skills.turnOnNamed", &named);
    let name = SharedString::from(format!("turn {}", skill.name));
    let switch = Switch::new(name.clone())
        .checked(skill.state == "on")
        .disabled(busy)
        .accessibility_label(label)
        .on_click(cx.listener(move |board, on: &bool, window, cx| {
            let (id, on) = (id.clone(), *on);
            let said = if on {
                "copilot.skills.turnedOn"
            } else {
                "copilot.skills.turnedOff"
            };
            board.act(said, window, cx, move |api| turn(api, id, on));
        }));
    div()
        .relative()
        .child(switch)
        .named(name)
        .into_any_element()
}

/// The form of a skill's three parts and its flows.
fn form<V: 'static>(
    begun: &Begun,
    flows: &[Linked],
    window: &mut Window,
    cx: &mut Context<V>,
) -> gpui::Entity<Form> {
    let (body, chosen) = skill_text::read(&begun.instructions);
    Form::new(window, cx, |form| {
        let hint = form.app().text("copilot.skills.linePlaceholder");
        form.line("name", "copilot.skills.name", &begun.name)
            .needed();
        form.line("line", "copilot.skills.line", &begun.description)
            .needed()
            .hint(hint);
        form.lines("instructions", "copilot.skills.instructions", body)
            .needed();
        if !flows.is_empty() {
            let choices = flows.iter();
            let choices = choices.map(|flow| Choice::from((&*flow.id, flow.name.clone())));
            let chosen = chosen.into_iter().map(|flow| flow.id);
            form.ticks("flows", "copilot.skills.flows", chosen, choices.collect())
                .help("copilot.skills.flowHelp");
        }
    })
}

/// What was filled in, with the flows in their present versions.
fn filled(given: &ows_ui::form::Given, flows: &[Linked]) -> Begun {
    let chosen = given.many("flows");
    let chosen = flows.iter().filter(|flow| chosen.contains(&flow.id));
    let chosen: Vec<_> = chosen.cloned().collect();
    let cut = |text: String, most: usize| text.trim().chars().take(most).collect();
    Begun {
        name: cut(given.text("name"), NAME_MOST),
        description: cut(given.text("line"), LINE_MOST),
        instructions: skill_text::write(given.text("instructions").trim_end(), &chosen),
    }
}

/// Asks for a new skill and opens it. `begun` is what a template or the agent wrote.
fn create<S: Sheet>(
    begun: Begun,
    template: Option<String>,
    flows: Vec<Linked>,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
    board: &mut Board<S>,
) {
    let form = form(&begun, &flows, window, cx);
    let ask = Ask::new(
        cx.text("copilot.skills.newTitle"),
        cx.text("copilot.skills.create"),
    )
    .width(620.);
    board.ask_then(
        ask,
        form,
        window,
        cx,
        move |api, given| {
            let filled = filled(given, &flows);
            api.call::<SkillCreate>(&SkillCreateInput {
                name: Some(filled.name),
                description: Some(filled.description),
                instructions: Some(filled.instructions),
                template: template.clone(),
                markdown: None,
            })
        },
        |board, skill, window, cx| {
            toast(cx.text("copilot.skills.startsOff"), window, cx);
            show(board, skill.id, window, cx);
        },
    );
}

fn show<S: Sheet>(
    board: &mut Board<S>,
    id: String,
    window: &mut Window,
    cx: &mut Context<Board<S>>,
) {
    board.beside("skill", window, cx, move |_, _| One { id });
}

impl Sheet for Skills {
    type Read = Listed;
    const FOLLOWS: &'static [&'static str] = &["copilot.skill."];

    fn read(&self, _: &Route, _: &App) -> Reading<Listed> {
        reading(|api| {
            Ok(Listed {
                skills: api.call::<SkillList>(&SkillListInput::default())?,
                flows: skill_text::flows(api),
            })
        })
    }
    fn title(&self, _: Option<&Listed>, cx: &App) -> SharedString {
        cx.text("copilot.skills.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("copilot.skills.intro"))
    }
    fn went(board: &mut Board<Self>, window: &mut Window, cx: &mut Context<Board<Self>>) {
        if board.at.part(0) == Some("new") {
            let flows = board.read.ready().map(|read| read.flows.clone());
            let flows = flows.unwrap_or_default();
            create(Begun::default(), None, flows, window, cx, board);
        }
    }
    fn actions(board: &Board<Self>, read: &Listed, cx: &mut Context<Board<Self>>) -> Parts {
        let flows = read.flows.clone();
        let write = press_first("write-skill", "copilot.skills.write", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                create(Begun::default(), None, flows.clone(), window, cx, board);
            }));
        vec![write.into_any_element()]
    }

    fn draw(
        board: &Board<Self>,
        read: &Listed,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let template = press("skill-templates", "copilot.skills.fromTemplate", cx).on_click(
            cx.listener(|board, _, window, cx| {
                board.beside("templates", window, cx, |_, _| Templates);
            }),
        );
        let flows = read.flows.clone();
        let describe = press("describe-skill", "copilot.skills.describe", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                describe(board, flows.clone(), window, cx);
            }));
        let import = press("import-skill", "copilot.skillPicker.tab.import", cx)
            .disabled(board.busy)
            .on_click(cx.listener(|_, _, window, cx| import(window, cx)));
        let ways = row().flex_wrap().gap(px(8.));
        let ways = ways.child(template).child(describe).child(import);
        let mut parts = vec![ways.into_any_element()];
        if read.skills.is_empty() {
            let none = cx.text("copilot.skills.none");
            parts.push(empty("bolt", none, None, cx).into_any_element());
        }
        let group = |skill: &Skill| match (skill.scope.as_str(), skill.mine) {
            ("organization", _) => "organization",
            (_, true) => "yours",
            _ => "shared",
        };
        let groups = ["yours", "organization", "shared"].into_iter();
        let groups = groups.filter_map(|name| {
            let skills = read.skills.iter().filter(|skill| group(skill) == name);
            let rows: Vec<_> = skills.map(|skill| skill_line(board, skill, cx)).collect();
            if rows.is_empty() {
                return None;
            }
            let title = cx.text(&format!("copilot.skills.group.{name}"));
            let block = block(title, None, vec![], cx).child(lines(rows, cx));
            Some(block.into_any_element())
        });
        parts.extend(groups);
        Body::Parts(parts)
    }
}

fn skill_line(board: &Board<Skills>, skill: &Skill, cx: &mut Context<Board<Skills>>) -> AnyElement {
    let back = match skill.mine {
        true => vec![switch(skill, board.busy, cx)],
        false => vec![],
    };
    let id = skill.id.clone();
    let name = format!("skill {}", skill.name);
    let words = div()
        .id(SharedString::from(name.clone()))
        .relative()
        .flex_1()
        .min_w_0()
        .cursor_pointer()
        .child(line(
            Some(front("bolt", cx)),
            &skill.name,
            [SharedString::from(&skill.description)],
            vec![],
            cx,
        ))
        .on_click(cx.listener(move |board, _, window, cx| show(board, id.clone(), window, cx)))
        .named(name);
    row()
        .w_full()
        .gap(px(12.))
        .child(words)
        .children(back)
        .into_any_element()
}

/// Lets the agent draft a skill, which the person reads and changes before it is made.
fn describe(
    board: &mut Board<Skills>,
    flows: Vec<Linked>,
    window: &mut Window,
    cx: &mut Context<Board<Skills>>,
) {
    let form = Form::new(window, cx, |form| {
        let hint = form.app().text("copilot.skills.describePlaceholder");
        form.lines("words", "copilot.skills.describeLabel", "")
            .needed()
            .hint(hint);
    });
    let ask = Ask::new(
        cx.text("copilot.skills.describe"),
        cx.text("copilot.skills.draft"),
    )
    .width(560.);
    board.ask_then(
        ask,
        form,
        window,
        cx,
        |api, given| {
            api.call::<SkillDraft>(&SkillDraftInput {
                description: given.text("words"),
            })
        },
        move |_, draft, window, cx| {
            let begun = Begun {
                name: draft.name,
                description: draft.description,
                instructions: draft.instructions,
            };
            let (view, flows) = (cx.entity(), flows.clone());
            // The dialog that asked is still closing.
            window.defer(cx, move |window, cx| {
                view.update(cx, |board, cx| {
                    create(begun, None, flows, window, cx, board)
                });
            });
        },
    );
}

/// Makes a skill of a `SKILL.md`. It stays off, as every new one.
fn import(window: &mut Window, cx: &mut Context<Board<Skills>>) {
    files::choose(
        false,
        window,
        cx,
        |board: &mut Board<Skills>, paths, window, cx| {
            let text = paths
                .first()
                .and_then(|path| std::fs::read_to_string(path).ok());
            let Some(text) = text else {
                return toast_note(cx.text("copilot.own.unreadable"), window, cx);
            };
            let input = SkillCreateInput {
                markdown: Some(text),
                ..Default::default()
            };
            board.act_then(
                window,
                cx,
                move |api| api.call::<SkillCreate>(&input),
                |board, skill, window, cx| {
                    toast(cx.text("copilot.skills.startsOff"), window, cx);
                    show(board, skill.id, window, cx);
                },
            );
        },
    );
}

/// The templates of the workspace and those of the organization.
struct Templates;

struct Offered {
    templates: Vec<Template>,
    flows: Vec<Linked>,
}

/// A template in the person's language, where it has it.
fn said(template: &Template, chinese: bool) -> (Begun, String) {
    let words = template.translations.as_ref().filter(|_| chinese);
    let words = words.and_then(|words| words.get("zh-CN"));
    let here = |take: fn(&Translation) -> Option<String>, other: &String| {
        words.and_then(take).unwrap_or_else(|| other.clone())
    };
    let begun = Begun {
        name: here(|words| words.name.clone(), &template.name),
        description: here(|words| words.description.clone(), &template.description),
        instructions: here(|words| words.instructions.clone(), &template.instructions),
    };
    let outcome = words.and_then(|words| words.outcome_summary.clone());
    let outcome = outcome.or_else(|| template.outcome_summary.clone());
    let outcome = outcome.unwrap_or_else(|| begun.description.clone());
    (begun, outcome)
}

impl Sheet for Templates {
    type Read = Offered;
    const FOLLOWS: &'static [&'static str] = &["copilot.skill."];

    fn read(&self, _: &Route, _: &App) -> Reading<Offered> {
        reading(|api| {
            Ok(Offered {
                templates: api.call::<SkillTemplateList>(&SkillTemplateListInput::default())?,
                flows: skill_text::flows(api),
            })
        })
    }
    fn title(&self, _: Option<&Offered>, cx: &App) -> SharedString {
        cx.text("copilot.skills.templates")
    }

    fn draw(
        board: &Board<Self>,
        read: &Offered,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let chinese = Workspace::of(cx).clock.language == ows_ui::Language::Chinese;
        // By their kinds, in the order the workspace gives them, and the organization's own last.
        let mut kinds: Vec<Option<&str>> = vec![];
        for template in &read.templates {
            let kind = template.category.as_deref();
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
        let groups = kinds.into_iter().map(|kind| {
            let title = match kind {
                Some(kind) => cx.text(&format!("copilot.skillPicker.category.{kind}")),
                None => cx.text("copilot.skills.group.organization"),
            };
            let templates = read.templates.iter();
            let templates = templates.filter(|one| one.category.as_deref() == kind);
            let rows = templates.map(|template| {
                let (begun, outcome) = said(template, chinese);
                let name = begun.name.clone();
                let given = [("name", (&name).into())];
                let label = cx.text_with("copilot.skills.customizeNamed", &given);
                let (id, flows) = (template.id.clone(), read.flows.clone());
                let button = press("customize", "copilot.skills.customize", cx)
                    .disabled(board.busy)
                    .tooltip(label)
                    .on_click(cx.listener(move |board, _, window, cx| {
                        let (begun, id) = (begun.clone(), Some(id.clone()));
                        create(begun, id, flows.clone(), window, cx, board);
                    }));
                let button = div()
                    .relative()
                    .child(button)
                    .named(format!("customize {}", template.id));
                let back = vec![button.into_any_element()];
                let icon = Some(front("bolt", cx));
                line(icon, name, [SharedString::from(outcome)], back, cx).into_any_element()
            });
            let rows: Vec<_> = rows.collect();
            let block = block(title, None, vec![], cx).child(lines(rows, cx));
            div()
                .id(SharedString::from(kind.unwrap_or_default().to_owned()))
                .child(block)
                .into_any_element()
        });
        Body::Parts(groups.collect())
    }
}

/// One skill: what it says, whether it is on, and who else has it.
struct One {
    id: String,
}

struct Shown {
    skill: Skill,
    flows: Vec<Linked>,
}

impl Sheet for One {
    type Read = Shown;
    const FOLLOWS: &'static [&'static str] = &["copilot.skill."];

    fn read(&self, _: &Route, _: &App) -> Reading<Shown> {
        let id = self.id.clone();
        reading(move |api| {
            Ok(Shown {
                skill: api.call::<SkillGet>(&SkillGetInput { id })?,
                flows: skill_text::flows(api),
            })
        })
    }
    fn title(&self, read: Option<&Shown>, cx: &App) -> SharedString {
        read.map_or_else(
            || cx.text("copilot.skills.title"),
            |read| read.skill.name.clone().into(),
        )
    }
    fn actions(board: &Board<Self>, read: &Shown, cx: &mut Context<Board<Self>>) -> Parts {
        let skill = &read.skill;
        let mut actions = vec![];
        if skill.can_edit {
            let (before, flows) = (skill.clone(), read.flows.clone());
            let edit = press_first("edit-skill", "copilot.own.change", cx)
                .disabled(board.busy)
                .on_click(cx.listener(move |board, _, window, cx| {
                    edit(board, &before, flows.clone(), window, cx);
                }));
            actions.push(edit.into_any_element());
        } else {
            let id = skill.id.clone();
            let copy = press_first("copy-skill", "copilot.skills.copy", cx)
                .disabled(board.busy)
                .on_click(cx.listener(move |board, _, window, cx| {
                    let input = SkillCopyInput { id: id.clone() };
                    let work = move |api: &Api| api.call::<SkillCopy>(&input);
                    board.act_then(window, cx, work, |board, copy, window, cx| {
                        // The copy takes the place of what it was made from.
                        board.sheet.id = copy.id;
                        toast(cx.text("copilot.skills.startsOff"), window, cx);
                    });
                }));
            actions.push(copy.into_any_element());
        }
        actions
    }

    fn draw(
        board: &Board<Self>,
        read: &Shown,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let skill = &read.skill;
        let whose = match (skill.scope.as_str(), skill.mine) {
            ("organization", _) => cx.text("copilot.skills.byOrganization"),
            (_, true) => cx.text("copilot.skills.yours"),
            _ => {
                let given = [("name", (&skill.owner.name).into())];
                cx.text_with("copilot.skills.sharedBy", &given)
            }
        };
        let on = skill.state == "on";
        let (word, tone) = if on {
            ("on", Tone::Good)
        } else {
            ("off", Tone::Plain)
        };
        let word = cx.text(&format!("copilot.skills.{word}"));
        let mut head = row()
            .gap(px(12.))
            .child(div().flex_1().child(quiet(whose, cx)))
            .child(state(word, tone, cx));
        if skill.mine {
            head = head.child(switch(skill, board.busy, cx));
        }
        let mut parts = vec![head.into_any_element()];
        let given = given_to(board, skill, cx);
        if !given.is_empty() {
            let given = row().flex_wrap().gap(px(8.)).children(given);
            parts.push(given.into_any_element());
        }
        if let Some(reason) = &skill.reason {
            parts.push(note("info", reason, Tone::Look, cx).into_any_element());
        }
        if skill.active {
            let given = [("name", (&skill.name).into())];
            let how = cx.text_with("copilot.skills.howToUse", &given);
            parts.push(note("alternate_email", how, Tone::Plain, cx).into_any_element());
        }
        let applies = div().child(SharedString::from(&skill.description));
        let applies = block(cx.text("copilot.skills.line"), None, vec![], cx).child(applies);
        parts.push(applies.into_any_element());
        let (body, linked) = skill_text::read(&skill.instructions);
        let instructions = block(cx.text("copilot.skills.instructions"), None, vec![], cx)
            .child(markdown("skill-instructions", body.to_owned(), cx));
        parts.push(instructions.into_any_element());
        if !linked.is_empty() {
            let rows = linked.iter().map(|flow| linked_line(flow, &read.flows, cx));
            let rows = lines(rows.collect(), cx);
            let help = Some(cx.text("copilot.skills.flowHelp"));
            let flows = block(cx.text("copilot.skills.flows"), help, vec![], cx).child(rows);
            parts.push(flows.into_any_element());
        }
        Body::Parts(parts)
    }
}

/// Who else gets a skill: the organization, as an administrator says, or one person.
fn given_to(board: &Board<One>, skill: &Skill, cx: &mut Context<Board<One>>) -> Parts {
    let mut actions: Parts = vec![];
    let me = &Workspace::of(cx).me;
    let admin = me.workspace.as_ref();
    let admin = admin.is_some_and(|one| ["owner", "admin"].contains(&&*one.role));
    if admin && skill.scope == "personal" {
        actions.push(publish(board, skill, cx));
    }
    if admin && skill.scope == "organization" {
        actions.push(withdraw(board, skill, cx));
    }
    if skill.scope == "personal" && skill.mine {
        let id = skill.id.clone();
        let share = press("share-skill", "copilot.skills.share", cx)
            .disabled(board.busy)
            .on_click(cx.listener(move |board, _, window, cx| {
                share(board, id.clone(), window, cx);
            }));
        actions.push(share.into_any_element());
    }
    actions
}

/// A flow a skill names, and whether it is still what it was.
fn linked_line(flow: &Linked, there: &[Linked], cx: &App) -> AnyElement {
    let now = there.iter().find(|one| one.id == flow.id);
    let changed = match now {
        None => Some("copilot.skills.flowMissing"),
        Some(now) if now.revision != flow.revision => Some("copilot.skills.flowChanged"),
        _ => None,
    };
    let under = changed.map(|text| cx.text(text));
    let name = now.map_or(&flow.name, |now| &now.name);
    line(Some(front("account_tree", cx)), name, under, vec![], cx).into_any_element()
}

fn edit(
    board: &mut Board<One>,
    skill: &Skill,
    flows: Vec<Linked>,
    window: &mut Window,
    cx: &mut Context<Board<One>>,
) {
    let begun = Begun {
        name: skill.name.clone(),
        description: skill.description.clone(),
        instructions: skill.instructions.clone(),
    };
    let form = form(&begun, &flows, window, cx);
    let ask = Ask::new(skill.name.clone(), cx.text("copilot.skills.save")).width(620.);
    let (id, revision) = (skill.id.clone(), skill.revision.unwrap_or_default());
    board.ask(
        ask,
        form,
        "copilot.skills.saved",
        window,
        cx,
        move |api, given| {
            let filled = filled(given, &flows);
            api.call::<SkillUpdate>(&SkillUpdateInput {
                id: id.clone(),
                name: Some(filled.name),
                description: Some(filled.description),
                instructions: Some(filled.instructions),
                expected_revision: revision,
            })
        },
    );
}

fn share(board: &mut Board<One>, id: String, window: &mut Window, cx: &mut Context<Board<One>>) {
    let form = Form::new(window, cx, |form| {
        form.people("people", "copilot.skills.shareWith", |people| {
            people.finds(&["person"], &["directory"])
        })
        .needed()
        .help("copilot.skills.shareHelp");
    });
    let ask = Ask::new(
        cx.text("copilot.skills.share"),
        cx.text("copilot.skills.share"),
    );
    board.ask(
        ask,
        form,
        "copilot.own.shared",
        window,
        cx,
        move |api, given| {
            api.call::<SkillShare>(&SkillShareInput {
                id: id.clone(),
                people: given.many("people"),
            })
        },
    );
}

/// Offers the skill to everyone in the organization, which only an administrator may.
fn publish(board: &Board<One>, skill: &Skill, cx: &mut Context<Board<One>>) -> AnyElement {
    let id = skill.id.clone();
    press("publish-skill", "copilot.skills.publish", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |board, _, window, cx| {
            let ask = (
                cx.text("copilot.skills.publish"),
                cx.text("copilot.own.publishLead"),
                cx.text("copilot.skills.publish"),
            );
            let input = SkillPublishInput {
                id: id.clone(),
                ..Default::default()
            };
            board.sure(
                ask,
                false,
                "copilot.skills.published",
                window,
                cx,
                move |api| api.call::<SkillPublish>(&input),
            );
        }))
        .into_any_element()
}

fn withdraw(board: &Board<One>, skill: &Skill, cx: &mut Context<Board<One>>) -> AnyElement {
    let id = skill.id.clone();
    press("withdraw-skill", "copilot.own.withdraw", cx)
        .disabled(board.busy)
        .on_click(cx.listener(move |_, _, window, cx| {
            let input = SkillUnpublishInput { id: id.clone() };
            let view = cx.entity();
            confirm(
                cx.text("copilot.own.withdraw"),
                cx.text("copilot.own.withdrawLead"),
                cx.text("copilot.own.withdraw"),
                true,
                move |window, cx| {
                    let input = input.clone();
                    let work = move |api: &Api| api.call::<SkillUnpublish>(&input);
                    view.update(cx, |board, cx| {
                        board.act_then(window, cx, work, |board, _, window, cx| {
                            toast(cx.text("copilot.own.withdrawn"), window, cx);
                            // The skill everyone had is gone.
                            board.close(window, cx);
                        });
                    });
                },
                window,
                cx,
            );
        }))
        .into_any_element()
}
