//! Apps, Workspace Agent: every member's own agent, the rules all agents keep to in meetings, spaces and files, how
//! often they wake, and what they did.

mod activity;
mod cadence;
mod controls;
mod pending;
mod setup;
mod skills;

use crate::common::*;
use activity::Record;
use controls::{Area, Controls};
use ows_api::{
    admin::{SettingList, SettingListInput, setting_list::Setting},
    copilot::{
        AgentList, AgentListInput, WakePreview, WakePreviewInput, WakePreviewOutput as Preview,
        agent_get::Agent, injection_list::Injection,
    },
    models::{FeatureList, FeatureListInput, feature_list::Feature},
    office::{WorktreeStorage, WorktreeStorageInput, WorktreeStorageOutput as Drafts},
};
pub use {setup::SetupHelp, skills::Skills};

type Page = Board<Agents>;

const PERSONAS: [&str; 6] = ["cheerful", "calm", "playful", "precise", "warm", "direct"];

pub struct Agents {
    list: Entity<Records<Agent>>,
    /// Whom the rules that are shown are for. The tabs share it, as they are of one place.
    scope: Scope,
    controls: Controls,
    flags: Entity<Records<Injection>>,
    activity: Entity<Records<Record>>,
}
pub struct Read {
    /// What the tab that is open needs beyond the lists: which AI features its rules are about.
    features: Vec<Feature>,
    drafts: Option<Drafts>,
    cadence: Vec<Setting>,
    preview: Option<Preview>,
}

impl Made for Agents {
    fn new(window: &mut Window, cx: &mut Context<Page>) -> Self {
        let list = cx.new(|cx| {
            let personas = choices("admin.copilot.persona.", PERSONAS, cx);
            let personas = all_and("admin.assistant.allPersonas", personas, cx);
            Records::<Agent>::new(
                |agent| agent.id.clone(),
                |api, _| Ok(api.call::<AgentList>(&AgentListInput {})?.into()),
                window,
                cx,
            )
            .column("admin.copilot.adminAgents.agent", |agent, _| {
                agent.label.clone().into()
            })
            .drawn(|agent, cx| {
                let face = ows_ui::people::Face {
                    shape: agent.face.shape.clone(),
                    color: agent.face.color.clone(),
                    eyes: agent.face.eyes.clone(),
                };
                let face = Some(face);
                row()
                    .gap(px(10.))
                    .child(ows_ui::people::agent(
                        &agent.id,
                        &agent.label,
                        face,
                        "idle",
                        30.,
                    ))
                    .child(two(
                        agent.label.clone(),
                        Known::person(&agent.person, cx),
                        cx,
                    ))
                    .into_any_element()
            })
            .found_by(|agent, cx| Known::person(&agent.person, cx))
            .column("admin.copilot.agent.persona", |agent, cx| {
                cx.text(&format!("admin.copilot.persona.{}", agent.persona))
            })
            .wide(150.)
            .column("admin.copilot.adminAgents.state", |agent, cx| {
                cx.text(&format!("admin.copilot.adminAgents.{}", agent.state))
            })
            .drawn(|agent, cx| {
                let tone = if agent.state == "active" {
                    Tone::Good
                } else {
                    Tone::Look
                };
                let words = cx.text(&format!("admin.copilot.adminAgents.{}", agent.state));
                chip_in(words, tone, cx)
            })
            .wide(120.)
            .searched("ui.search", window, cx)
            .filtered("persona", personas)
            .fits(|agent, query, _| query.get("persona").is_none_or(|one| one == agent.persona))
            .says("robot_2", "admin.copilot.adminAgents.empty", None)
        });
        Self {
            list,
            scope: Scope::Organization,
            controls: Controls::new(&Scope::Organization, window, cx),
            flags: pending::flags(window, cx),
            activity: activity::list(window, cx),
        }
    }
}
impl Sheet for Agents {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &[admin!("setting"), "copilot.agent", "models."];

    fn read(&self, at: &Route, _: &App) -> Reading<Read> {
        let (scope, tab) = (
            self.scope.clone(),
            at.part(0).unwrap_or_default().to_owned(),
        );
        reading(move |api| {
            let mut read = Read {
                features: vec![],
                drafts: None,
                cadence: vec![],
                preview: None,
            };
            match tab.as_str() {
                "meetings" | "spaces" => {
                    // Whoever may not see the features still sets the rules.
                    let found = api.call::<FeatureList>(&FeatureListInput::default());
                    read.features = found.map(|found| found.features).unwrap_or_default();
                }
                "pending" => {
                    let found = api.call::<WorktreeStorage>(&WorktreeStorageInput {});
                    read.drafts = found.ok();
                }
                "cadence" => {
                    let (kind, id) = controls::place(&scope);
                    let settings = api.call::<SettingList>(&SettingListInput {
                        scope: kind.into(),
                        department_id: id.clone().filter(|_| kind == "department"),
                        group_id: id.clone().filter(|_| kind == "group"),
                    })?;
                    let ours = |setting: &Setting| cadence::KEYS.contains(&setting.key.as_str());
                    read.cadence = settings.into_iter().filter(ours).collect();
                    let now = cadence::Cadence::of(&read.cadence);
                    let input = WakePreviewInput {
                        scope: Some(kind.into()),
                        target_id: id,
                        wake_minutes: now.minutes,
                        concurrency: Some(now.at_once),
                    };
                    read.preview = Some(api.call::<WakePreview>(&input)?);
                }
                _ => {}
            }
            Ok(read)
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        cx.text("admin.copilot.adminAgents.title")
    }
    fn tabs(&self, _: &Read) -> Vec<(&'static str, &'static str)> {
        vec![
            ("agents", "admin.copilot.adminControls.tab.agents"),
            ("cadence", "admin.copilot.adminControls.tab.cadence"),
            ("meetings", "admin.copilot.adminControls.tab.meetings"),
            ("spaces", "admin.copilot.adminControls.tab.spaces"),
            ("pending", "admin.copilot.adminControls.tab.pending"),
            ("activity", "admin.copilot.adminControls.tab.activity"),
        ]
    }
    fn actions(board: &Page, _: &Read, cx: &mut Context<Page>) -> Parts {
        match board.tab() {
            "agents" => {
                let shared = "admin.copilot.organizationAgents.title";
                let mut actions = vec![also(
                    "rules",
                    "admin.assistant.rules",
                    cx,
                    |_, window, cx| {
                        open(Route::of(["admin", "copilot"]), window, cx);
                    },
                )];
                if Known::may("identity.serviceaccounts.manage", cx) {
                    actions.push(also("shared", shared, cx, |_, window, cx| {
                        go("identity.sharedagents", window, cx);
                    }));
                }
                actions
            }
            "activity" => vec![also(
                "audit",
                "admin.assistant.openAudit",
                cx,
                |_, window, cx| go("console.audit", window, cx),
            )],
            _ => vec![controls::draw_scope(&board.sheet.scope, cx)],
        }
    }
    fn draw(board: &Page, read: &Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        let controls = &board.sheet.controls;
        match board.tab() {
            "cadence" => Body::Parts(cadence::draw(read, cx)),
            "meetings" => Body::Parts(controls.draw(Area::Meetings, &read.features, cx)),
            "spaces" => Body::Parts(controls.draw(Area::Spaces, &read.features, cx)),
            "pending" => {
                let mut parts = controls.draw(Area::Pending, &[], cx);
                parts.extend(pending::draw(board, read.drafts.as_ref(), cx));
                Body::Parts(parts)
            }
            "activity" => filling(
                vec![lead("admin.copilot.adminControls.activityLead", cx)],
                board.sheet.activity.clone(),
            ),
            _ => filling(
                vec![lead("admin.copilot.adminAgents.lead", cx)],
                board.sheet.list.clone(),
            ),
        }
    }
    fn went(board: &mut Page, _: &mut Window, _: &mut Context<Page>) {
        // Each tab needs something else, which is read again now: nothing of the last tab stands under this one.
        board.read = Default::default();
    }
    fn again(&mut self, cx: &mut Context<Page>) {
        self.list.update(cx, |list, cx| list.again(cx));
        self.flags.update(cx, |list, cx| list.again(cx));
        self.activity.update(cx, |list, cx| list.again(cx));
    }
}
