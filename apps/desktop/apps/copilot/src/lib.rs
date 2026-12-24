//! The person's secretary: Copilot, the assistant one asks, and the Agent, which works for the person on its own.
//! They share a crate because they share their conversations, their decisions and their skills. The page's apps are
//! `modules/copilot/client`.

mod answer;
mod approvals;
mod ask;
mod attach;
mod background;
mod bounds;
mod briefing;
mod change;
mod change_details;
mod composer;
mod connected;
mod decks;
mod drawn;
mod drive;
mod frame;
mod gems;
mod images;
mod instructions;
mod lines;
mod material;
mod memory;
mod notebooks;
mod notices;
mod on_screen;
mod output;
mod places;
mod private;
mod profile;
mod proposed;
mod rating;
mod research;
mod reviewed;
mod rules;
mod said;
mod scheduled;
mod search;
mod shown;
mod skill_text;
mod skills;
mod sources;
mod steps;
mod talk;
mod tasks;
mod tools;
mod turn;
mod visual;
mod voice;

mod copilot;
mod own;

use ows_ui::{
    Entry, Route, page,
    setup::{Place, SetupPart, Stands},
};

fn texts() {
    // The page's own words, and those only this client says.
    ows_ui::texts::add(
        include_str!(concat!(env!("OUT_DIR"), "/en.json")),
        include_str!(concat!(env!("OUT_DIR"), "/zh-CN.json")),
    );
    ows_ui::texts::add(
        include_str!("../texts/en.json"),
        include_str!("../texts/zh-CN.json"),
    );
}

pub fn copilot() -> Entry {
    texts();
    Entry {
        id: "copilot",
        name: "copilot.name",
        icon: "smart_toy",
        module: "copilot",
        routes: &["copilot"],
        pinned: true,
        admins: false,
        page: page!(copilot::Copilot),
    }
}

/// Offers the person's own agent on a new computer. The client calls it once, when it starts.
pub fn begin(cx: &mut gpui::App) {
    SetupPart {
        id: "agent",
        name: "copilot.own.name",
        lead: "copilot.own.setup.lead",
        icon: "psychology",
        module: "copilot",
        // Everyone but a guest has one, and what it may do can always be said again.
        stands: |cx| match frame::is_member(cx) {
            true => Stands::Waiting,
            false => Stands::Away,
        },
        place: Place::App(|| Route::of(["agent", "profile"])),
    }
    .add(cx);
}

/// The person's own agent. Guests have none: the page says so.
pub fn agent() -> Entry {
    texts();
    Entry {
        id: "agent",
        name: "copilot.own.name",
        icon: "psychology",
        module: "copilot",
        routes: &["agent"],
        pinned: false,
        admins: false,
        page: page!(own::Own),
    }
}
