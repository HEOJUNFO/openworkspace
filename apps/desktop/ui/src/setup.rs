//! What an app offers once on a new computer, under the client's own choices. The person can pass all of it.

use crate::{Route, Workspace};
use gpui::{AnyView, App, Global, Window};

/// Whether there is something to set up now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// Not for this person, or not in this workspace.
    Away,
    Waiting,
    Done,
}

/// Where the person sets it up.
#[derive(Clone)]
pub enum Place {
    /// On the page itself, with a way back to it.
    Here(fn(&mut Window, &mut App) -> AnyView),
    /// In the app, once the page is closed.
    App(fn() -> Route),
}

/// One line of the page: what it is, what it gives, and where it is set up.
#[derive(Clone)]
pub struct SetupPart {
    pub id: &'static str,
    /// The text ids of its name and of what it gives.
    pub name: &'static str,
    pub lead: &'static str,
    pub icon: &'static str,
    /// The module of the workspace it belongs to.
    pub module: &'static str,
    pub stands: fn(&mut App) -> Stands,
    pub place: Place,
}

#[derive(Default)]
struct SetupParts(Vec<SetupPart>);
impl Global for SetupParts {}

impl SetupPart {
    /// Adds the line after those that are there. Once, when the client starts.
    pub fn add(self, cx: &mut App) {
        cx.default_global::<SetupParts>().0.push(self);
    }

    /// The lines of the modules that are on, with how each stands. Those that are not for the person are left out.
    pub fn all(cx: &mut App) -> Vec<(Self, Stands)> {
        let parts = cx.try_global::<SetupParts>();
        let parts = parts.map(|parts| parts.0.clone()).unwrap_or_default();
        let mut all = vec![];
        for part in parts {
            if !Workspace::of(cx).has(part.module) {
                continue;
            }
            let stands = (part.stands)(cx);
            if stands != Stands::Away {
                all.push((part, stands));
            }
        }
        all
    }
}
