//! The small pages about who acts for the person and what is learned from them: the agents and apps that hold a
//! permission of theirs, what each did, the agents they look after for the organization, connecting an assistant, and
//! what of their work was used for learning. The page's are in `modules/identity/client` and `modules/models/client`.

mod access;
mod activity;
mod agents;
mod connect;
mod learning;
mod narrow;
mod phrase;
mod shared;

use gpui::AppContext;
use ows_ui::{Entry, board::Board, page};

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

/// Who acts for the person, and what each did.
pub fn agents() -> Entry {
    texts();
    Entry {
        id: "agents",
        name: "agents.own.name",
        icon: "verified_user",
        module: "identity",
        routes: &["agents"],
        pinned: false,
        admins: false,
        page: page!(agents::Agents),
    }
}

/// How an assistant or a program is connected.
pub fn connect() -> Entry {
    texts();
    Entry {
        id: "connect",
        name: "agents.connect.title",
        icon: "link",
        module: "identity",
        routes: &["connect"],
        pinned: false,
        admins: false,
        page: |window, cx| {
            Box::new(cx.new(|cx| Board::new(window, cx, |_, _| connect::Connect::default())))
        },
    }
}

/// What of the person's work was used for learning.
pub fn learning() -> Entry {
    texts();
    Entry {
        id: "my-learning",
        name: "agents.own.learning",
        icon: "school",
        module: "models",
        routes: &["my-learning"],
        pinned: false,
        admins: false,
        page: |window, cx| Box::new(cx.new(|cx| Board::new(window, cx, |_, _| learning::Learning))),
    }
}
