//! The person's secretary: Copilot, the assistant one asks, and the Agent, which works for the person on its own.
//! They share a crate because they share their conversations, their decisions and their skills. The page's apps are
//! `modules/copilot/client`.

mod answer;
mod ask;
mod attach;
mod composer;
mod drawn;
mod drive;
mod output;
mod said;
mod shown;
mod sources;
mod talk;
mod turn;
mod visual;

mod copilot;

use ows_ui::{Entry, page};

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
