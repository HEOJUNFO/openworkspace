//! Apps, Skills: the skills the organization published for everyone, which of them greet a new member, and the skills
//! agents host meetings and manage spaces with.

use crate::{common::*, settings};
use ows_api::copilot::{
    SkillCreate, SkillCreateInput, SkillList, SkillListInput, SkillPublish, SkillPublishInput,
    SkillRoles, SkillRolesInput, SkillUnpublish, SkillUnpublishInput, skill_get::Skill,
    skill_roles::Role,
};
use std::collections::BTreeMap;

type Page = Board<Skills>;

/// The skills a new member is shown, and to which departments each of them is.
const WELCOME: &str = "organization.welcomeSkills";
const DEPARTMENTS: &str = "organization.welcomeSkillDepartments";

pub struct Skills {
    list: Entity<Records<Skill>>,
}

/// The skills new members are shown now.
fn welcome(cx: &App) -> Vec<String> {
    let value = settings::find(WELCOME, cx).and_then(|setting| setting.effective.value);
    value
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default()
}
/// The departments of each skill that is not for all. The setting holds them as text.
fn departments(cx: &App) -> BTreeMap<String, Vec<String>> {
    let value = settings::find(DEPARTMENTS, cx).and_then(|setting| setting.effective.value);
    let text = value.as_ref().and_then(Value::as_str).unwrap_or_default();
    serde_json::from_str(text).unwrap_or_default()
}
/// Whom a skill greets: nobody, all members, or those of some departments.
fn greets(skill: &Skill, cx: &App) -> SharedString {
    if !welcome(cx).contains(&skill.id) {
        return "\u{2014}".into();
    }
    match departments(cx).get(&skill.id) {
        Some(some) if !some.is_empty() => {
            let names = some.iter().map(|id| Known::department(id, cx).to_string());
            names.collect::<Vec<_>>().join(", ").into()
        }
        _ => cx.text("admin.copilot.adminSkills.allMembers"),
    }
}
fn role_name(role: &str, cx: &App) -> SharedString {
    cx.text(if role == "host" {
        "admin.copilot.adminSkills.roleHost"
    } else {
        "admin.copilot.adminSkills.roleSpace"
    })
}

impl Made for Skills {
    fn new(window: &mut Window, cx: &mut Context<Page>) -> Self {
        let greet = on_one(cx, greet);
        let unpublish = on_one(cx, |board: &mut Page, skill: Skill, window, cx| {
            let name = skill.name.clone();
            let title = with("admin.copilot.adminSkills.unpublishNamed", "name", name, cx);
            let words = (
                title,
                cx.text("admin.assistant.unpublishLead"),
                cx.text("admin.copilot.adminSkills.unpublish"),
            );
            let input = SkillUnpublishInput { id: skill.id };
            let said = "admin.assistant.unpublished";
            board.sure(words, true, said, window, cx, move |api| {
                api.call::<SkillUnpublish>(&input)
            });
        });
        let list = cx.new(|cx| {
            Records::<Skill>::new(
                |skill| skill.id.clone(),
                |api, _| {
                    let skills = api.call::<SkillList>(&SkillListInput {})?.into_iter();
                    let ours = skills.filter(|skill| skill.scope == "organization");
                    Ok(ours.collect::<Vec<_>>().into())
                },
                window,
                cx,
            )
            .column("admin.copilot.skills.name", |skill, _| {
                skill.name.clone().into()
            })
            .drawn(|skill, cx| {
                let role = skill.role.as_ref().map(|role| {
                    let name = role_name(role, cx);
                    let first = skill.role_default == Some(true);
                    let words = first.then(|| cx.text("admin.copilot.adminSkills.defaultBadge"));
                    words.map_or(name.clone(), |words| {
                        format!("{name} \u{b7} {words}").into()
                    })
                });
                two(skill.name.clone(), role.unwrap_or_default(), cx)
            })
            .column("admin.copilot.skills.line", |skill, _| {
                skill.description.clone().into()
            })
            .column("admin.copilot.adminSkills.by", |skill, cx| {
                // The skill keeps the name its owner had then, which may have been no more than an id.
                match Known::of(cx).people.get(&skill.owner.id) {
                    Some(person) => person.name.clone().into(),
                    None => skill.owner.name.clone().into(),
                }
            })
            .wide(150.)
            .column("admin.copilot.adminSkills.welcome", greets)
            .wide(170.)
            .searched("ui.search", window, cx)
            .act("greet", "waving_hand", "admin.assistant.greet", greet)
            .act(
                "unpublish",
                "block",
                "admin.copilot.adminSkills.unpublish",
                unpublish,
            )
            .says("wand_stars", "admin.copilot.adminSkills.empty", None)
        });
        Self { list }
    }
}

/// Asks whether a skill greets new members, and those of which departments.
fn greet(board: &mut Page, skill: Skill, window: &mut Window, cx: &mut Context<Page>) {
    let (Some(shown), Some(places)) =
        (settings::find(WELCOME, cx), settings::find(DEPARTMENTS, cx))
    else {
        return;
    };
    let above = |setting: &ows_api::admin::setting_list::Setting| {
        let locked = setting.effective.locked.as_ref();
        locked.is_some_and(|lock| lock["by"] != "organization")
    };
    if above(&shown) {
        return toast(cx.text("admin.assistant.locked"), window, cx);
    }
    let (chosen, all) = (welcome(cx), departments(cx));
    let mine = all.get(&skill.id).cloned().unwrap_or_default();
    let on = chosen.contains(&skill.id);
    let units = Known::of(cx).departments.clone();
    let choose = !units.is_empty() && !above(&places);
    let form = Form::new(window, cx, |form| {
        let named = with(
            "admin.copilot.adminSkills.welcomeNamed",
            "name",
            &skill.name,
            form.app(),
        );
        form.yes("shown", "admin.copilot.adminSkills.welcome", on)
            .called(named);
        if choose {
            form.ticks(
                "units",
                "admin.copilot.adminSkills.departments",
                mine,
                units,
            )
            .help("admin.assistant.noneIsAll")
            .when("shown", &["true"]);
        }
    });
    let ask = asking("admin.copilot.adminSkills.welcome", "ui.save", cx);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        let is_shown = given.yes("shown");
        let mut chosen = chosen.clone();
        chosen.retain(|id| *id != skill.id);
        if is_shown {
            chosen.push(skill.id.clone());
        }
        settings::set(api, &shown, serde_json::json!(chosen))?;
        let mut all = all.clone();
        let units = given.many("units");
        if is_shown && !units.is_empty() {
            all.insert(skill.id.clone(), units);
        } else {
            all.remove(&skill.id);
        }
        if !choose {
            return Ok(());
        }
        settings::set(
            api,
            &places,
            Value::String(serde_json::json!(all).to_string()),
        )
    });
}

/// Publishes the organization's own version of what agents host or manage with, begun from the one that applies.
fn publish(board: &mut Page, role: &Role, window: &mut Window, cx: &mut Context<Page>) {
    let (now, role) = (role.active.clone(), role.role.clone());
    let name = role_name(&role, cx);
    let title = with(
        "admin.copilot.adminSkills.publishRoleForm",
        "role",
        name,
        cx,
    );
    let form = Form::new(window, cx, |form| {
        form.note("admin.copilot.adminSkills.roleSecurityNote")
            .line("name", "admin.copilot.skills.name", &now.name)
            .needed()
            .line("line", "admin.copilot.skills.line", &now.description)
            .needed()
            .lines(
                "instructions",
                "admin.copilot.skills.instructions",
                &now.instructions,
            )
            .needed();
    });
    let ask = Ask::new(title, cx.text("admin.copilot.adminSkills.publishConfirm")).width(640.);
    let work = move |api: &Api, given: &Given| {
        let made = api.call::<SkillCreate>(&SkillCreateInput {
            name: given.some("name"),
            description: given.some("line"),
            instructions: given.some("instructions"),
            ..Default::default()
        })?;
        api.call::<SkillPublish>(&SkillPublishInput {
            id: made.id,
            role: Some(role.clone()),
            default_for_role: Some(true),
        })
    };
    board.ask_then(ask, form, window, cx, work, |_, made, window, cx| {
        let said = with(
            "admin.copilot.adminSkills.rolePublished",
            "name",
            made.name,
            cx,
        );
        toast(said, window, cx);
    });
}

impl Sheet for Skills {
    type Read = Vec<Role>;
    const FOLLOWS: &'static [&'static str] = &["copilot.skill.", admin!("setting")];

    fn read(&self, _: &Route, _: &App) -> Reading<Vec<Role>> {
        reading(|api| Ok(api.call::<SkillRoles>(&SkillRolesInput::default())?.roles))
    }
    fn title(&self, _: Option<&Vec<Role>>, cx: &App) -> SharedString {
        cx.text("admin.copilot.adminSkills.title")
    }
    fn actions(_: &Board<Self>, _: &Vec<Role>, cx: &mut Context<Page>) -> Parts {
        vec![
            also("own", "admin.assistant.ownSkills", cx, |_, window, cx| {
                open(Route::of(["admin", "copilot"]), window, cx);
            }),
            also(
                "skills",
                "admin.assistant.openSkills",
                cx,
                |_, window, cx| {
                    open(Route::of(["copilot", "skills"]), window, cx);
                },
            ),
        ]
    }
    fn draw(board: &Page, roles: &Vec<Role>, _: &mut Window, cx: &mut Context<Page>) -> Body {
        let mut parts: Parts = vec![
            lead("admin.copilot.adminSkills.lead", cx),
            div()
                .h(px(340.))
                .child(board.sheet.list.clone())
                .into_any_element(),
        ];
        if !roles.is_empty() {
            let title = cx.text("admin.copilot.adminSkills.rolesTitle");
            let about = cx.text("admin.copilot.adminSkills.rolesLead");
            let rows: Parts = roles.iter().map(|role| draw_role(role, cx)).collect();
            let part = block(title, Some(about), vec![], cx).child(lines(rows, cx));
            parts.push(part.into_any_element());
        }
        Body::Parts(parts)
    }
    fn again(&mut self, cx: &mut Context<Page>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}
fn draw_role(role: &Role, cx: &mut Context<Page>) -> AnyElement {
    let name = role_name(&role.role, cx);
    let (words, tone) = if role.active.source == "organization" {
        ("admin.copilot.adminSkills.sourceOrg", Tone::Good)
    } else {
        ("admin.copilot.adminSkills.sourceShipped", Tone::Plain)
    };
    let label = cx.text("admin.copilot.adminSkills.publishRole");
    let read_label = cx.text("admin.copilot.adminSkills.viewInstructions");
    let (one, instructions) = (role.clone(), role.active.instructions.clone());
    let title = role.active.name.clone();
    let shown = Button::new(SharedString::from(format!("read-{}", role.role)))
        .label(read_label)
        .on_click(move |_, window, cx| {
            let words = instructions.clone();
            tell(
                title.clone(),
                640.,
                move |_, _| {
                    div()
                        .text_size(px(13.))
                        .child(in_lines(&words))
                        .into_any_element()
                },
                window,
                cx,
            );
        })
        .named(format!("read-{}", role.role));
    let publish = Button::new(SharedString::from(format!("publish-{}", role.role)))
        .label(label)
        .on_click(cx.listener(move |board, _, window, cx| publish(board, &one, window, cx)))
        .named(format!("publish-{}", role.role));
    let under = format!("{} \u{2014} {}", role.active.name, role.active.description);
    let back = vec![
        state(cx.text(words), tone, cx).into_any_element(),
        shown.into_any_element(),
        publish.into_any_element(),
    ];
    line(None, name, Some(under.into()), back, cx).into_any_element()
}
/// The instructions as they were written, line by line.
fn in_lines(words: &str) -> Div {
    let lines = words.lines().map(|line| {
        let line = if line.is_empty() { " " } else { line };
        div().child(SharedString::from(line.to_owned()))
    });
    column().children(lines.collect::<Vec<_>>())
}
