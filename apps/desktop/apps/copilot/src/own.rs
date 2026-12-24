//! The page of the person's own agent: the conversation with it, what it does and what it waits for, and everything
//! that says how it works.

use crate::{
    approvals::{self, Approvals},
    background::Background,
    connected::{Connected, Models},
    frame::{Frame, Part, board, board_with, is_member},
    instructions::Instructions,
    memory::Memories,
    private::Private,
    profile::Profile,
    rules::Permissions,
    skills::Skills,
    tasks::{Tasks, face, nobody},
    voice::Voice,
};
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px};
use ows_api::copilot::{
    AgentGet, AgentGetInput, AgentStatus, AgentStatusInput, AgentStatusOutput, agent_get::Agent,
};
use ows_ui::{
    Answer, Calls, Named, Page, Route, Words, open, page,
    parts::{column, row, side, side_section},
};

const PARTS: &[Part] = &[
    Part::new("talk", "forum", "copilot.own.talk", page!(Private)).for_members(),
    Part::new("tasks", "checklist", "copilot.nav.tasks", board!(Tasks)).for_members(),
    Part::new(
        "approvals",
        "fact_check",
        "copilot.nav.approvals",
        board!(Approvals::default()),
    )
    .for_members(),
];
const SETTINGS: &[Part] = &[
    Part::new(
        "profile",
        "mood",
        "copilot.work.settings",
        board_with!(Profile::new),
    )
    .for_members(),
    Part::new(
        "instructions",
        "edit_note",
        "copilot.settings.tab.profile",
        board!(Instructions::default()),
    )
    .for_members(),
    Part::new(
        "memory",
        "psychology",
        "copilot.memory.title",
        board!(Memories),
    )
    .for_members(),
    Part::new(
        "background",
        "schedule",
        "copilot.work.title",
        board!(Background),
    )
    .for_members(),
    Part::new(
        "permissions",
        "verified_user",
        "copilot.work.myAgents",
        board!(Permissions),
    )
    .for_members(),
    Part::new("voice", "mic", "copilot.settings.tab.voice", board!(Voice)).for_members(),
    Part::new(
        "skills",
        "bolt",
        "copilot.settings.tab.skills",
        board!(Skills),
    )
    .for_members(),
    Part::new(
        "apps",
        "apps",
        "copilot.settings.tab.connected",
        board!(Connected),
    )
    .for_members(),
    Part::new("models", "tune", "copilot.keys.title", board!(Models)).for_members(),
];

/// How high the agent stands over the parts.
const HEAD: f32 = 64.;

pub struct Own {
    work: Frame,
    settings: Frame,
    agent: Option<Agent>,
    status: Option<AgentStatusOutput>,
    waiting: usize,
    counted: bool,
    _changed: Subscription,
}

impl Own {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let changed = cx.follow(&["copilot.", "workspace.request."], Self::read);
        let mut this = Self {
            work: Frame::new("agent", PARTS),
            settings: Frame::new("agent", SETTINGS),
            agent: None,
            status: None,
            waiting: 0,
            counted: false,
            _changed: changed,
        };
        this.read(cx);
        this
    }

    fn read(&mut self, cx: &mut Context<Self>) {
        if self.counted || !is_member(cx) {
            return;
        }
        self.counted = true;
        cx.work(
            |api| {
                let agent = api.call::<AgentGet>(&AgentGetInput::default())?;
                let status = api.call::<AgentStatus>(&AgentStatusInput::default())?;
                let waiting = approvals::requests(&api, &agent.id)?.len();
                Ok((agent, status, waiting))
            },
            |this, answer: Answer<_>, _| {
                this.counted = false;
                if let Ok((agent, status, waiting)) = answer {
                    (this.agent, this.status) = (Some(agent), Some(status));
                    this.waiting = waiting;
                }
            },
        );
    }
}

/// Search and notebooks are an app of their own in this client, with the same places in it.
fn elsewhere(route: &Route) -> Option<Route> {
    let moved = matches!(route.part(1), Some("search" | "notebooks"));
    moved.then(|| {
        let mut to = route.clone();
        to.path[0] = "knowledge".into();
        to
    })
}

/// The address a page had before the settings were parts of one app.
fn renamed(name: &str) -> &str {
    match name {
        "" => "tasks",
        "agent" => "profile",
        "connectors" => "apps",
        name => name,
    }
}

impl Page for Own {
    fn go(&mut self, route: &Route, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(to) = elsewhere(route) {
            open(to, window, cx);
            // What was open stays for when the person comes back.
            if self.work.is_open() || self.settings.is_open() {
                return;
            }
        }
        let mut route = route.clone();
        let name = renamed(route.part(1).unwrap_or_default()).to_owned();
        match route.path.get_mut(1) {
            Some(part) => *part = name,
            None => route.path.push(name),
        }
        // One of the two lists has the part. The other has none open then.
        let worked = self.work.go(&route, window, cx);
        let set = self.settings.go(&route, window, cx);
        if !worked && !set {
            self.work.go(&Route::of(["agent", "tasks"]), window, cx);
        }
        cx.notify();
    }
}

impl Render for Own {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !is_member(cx) {
            return nobody(cx);
        }
        let head = self.agent.as_ref().map(|agent| {
            let state = self.status.as_ref().map_or("idle", |status| &status.state);
            let said = cx.text(&format!("copilot.work.state.{state}"));
            row()
                .relative()
                .size_full()
                .px(px(12.))
                .gap(px(10.))
                .child(face(agent, state, 40.))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(div().truncate().child(agent.name.clone()))
                        .child(div().text_size(px(12.)).opacity(0.8).truncate().child(said)),
                )
                .named("agent-head")
        });
        let running = self
            .status
            .as_ref()
            .map_or(0, |status| status.current.len());
        let counts = |part: &str| match part {
            "tasks" => running,
            "approvals" => self.waiting,
            _ => 0,
        };
        let work = self.work.rows(counts, cx);
        let settings = self.settings.rows(|_| 0, cx);
        let body = self.work.view(cx).or_else(|| self.settings.view(cx));
        row()
            .size_full()
            .items_stretch()
            .child(
                side(cx)
                    // Its place is kept while it is read, or the parts would move from under the pointer.
                    .child(div().flex_none().w_full().h(px(HEAD)).children(head))
                    .child(column().flex_none().children(work))
                    .child(side_section(cx.text("copilot.own.settings")))
                    .child(column().flex_none().children(settings)),
            )
            .child(div().flex_1().min_w_0().h_full().children(body))
            .into_any_element()
    }
}
