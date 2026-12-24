//! The places of the chat, by the addresses the page has for them: `#/chat/c/<conversation>/t/<thread>/m/<message>`.

use ows_ui::Route;

#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    Home,
    Mentions,
    Starred,
    Browse,
    Threads,
    Search(Terms),
    App(String),
    Room(RoomPlace),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoomPlace {
    pub room: String,
    pub thread: Option<String>,
    pub message: Option<String>,
    /// The organization's agent that is asked here.
    pub ask: Option<String>,
    /// Shown beside the list of Home instead of alone.
    pub beside_home: bool,
}

/// What is looked for. Days are written `2026-12-23`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Terms {
    pub words: String,
    pub kind: Option<String>,
    pub room: Option<String>,
    pub sender: Option<String>,
    pub after: Option<String>,
    pub before: Option<String>,
}

impl Place {
    /// An address the chat does not know is Home, as on the page.
    pub fn read(route: &Route) -> Self {
        let given = |name: &str| {
            let value = route.get(name).filter(|value| !value.is_empty());
            value.map(str::to_owned)
        };
        match (route.part(1), route.part(2)) {
            (Some("mentions"), _) => Self::Mentions,
            (Some("starred"), _) => Self::Starred,
            (Some("browse"), _) => Self::Browse,
            (Some("threads"), _) => Self::Threads,
            (Some("apps"), Some(app)) => Self::App(app.to_owned()),
            (Some("search"), _) => Self::Search(Terms {
                words: given("q").unwrap_or_default(),
                kind: given("type"),
                room: given("conversation"),
                sender: given("sender"),
                after: given("after"),
                before: given("before"),
            }),
            (Some("c"), Some(room)) => {
                let after = |sign: &str| {
                    let rest = route.path.get(3..).unwrap_or_default();
                    let pair = rest
                        .chunks(2)
                        .find(|pair| pair.len() == 2 && pair[0] == sign);
                    pair.map(|pair| pair[1].clone())
                };
                Self::Room(RoomPlace {
                    room: room.to_owned(),
                    thread: after("t"),
                    message: after("m"),
                    ask: given("ask"),
                    beside_home: route.get("pane") == Some("home"),
                })
            }
            _ => Self::Home,
        }
    }

    pub fn route(&self) -> Route {
        match self {
            Self::Home => Route::of(["chat"]),
            Self::Mentions => Route::of(["chat", "mentions"]),
            Self::Starred => Route::of(["chat", "starred"]),
            Self::Browse => Route::of(["chat", "browse"]),
            Self::Threads => Route::of(["chat", "threads"]),
            Self::App(app) => Route::of(["chat", "apps", app]),
            Self::Search(terms) => terms.route(),
            Self::Room(place) => place.route(),
        }
    }
}

impl Terms {
    fn route(&self) -> Route {
        let given = [
            ("q", Some(&self.words).filter(|words| !words.is_empty())),
            ("type", self.kind.as_ref()),
            ("conversation", self.room.as_ref()),
            ("sender", self.sender.as_ref()),
            ("after", self.after.as_ref()),
            ("before", self.before.as_ref()),
        ];
        let route = Route::of(["chat", "search"]);
        given
            .into_iter()
            .fold(route, |route, (name, value)| match value {
                Some(value) => route.with(name, value),
                None => route,
            })
    }
}

impl RoomPlace {
    /// What can still be opened of it, by what the server says has become of the thread and the message it names:
    /// `ok`, `none`, `removed` or `missing`. Of a removed thread its replies may be left.
    pub fn left(&self, thread: &str, message: &str) -> Self {
        let mut left = self.clone();
        let gone = |state: &str| matches!(state, "removed" | "missing");
        if thread == "missing" || (thread == "removed" && message != "ok") {
            left.thread = None;
            left.message = None;
        } else if gone(message) {
            left.message = None;
        }
        left
    }
    pub fn of(room: &str) -> Self {
        Self {
            room: room.to_owned(),
            ..Default::default()
        }
    }
    pub fn thread(mut self, thread: Option<&str>) -> Self {
        self.thread = thread.map(str::to_owned);
        self
    }
    pub fn message(mut self, message: &str) -> Self {
        self.message = Some(message.to_owned());
        self
    }

    pub fn route(&self) -> Route {
        let mut route = Route::of(["chat", "c", &self.room]);
        for (sign, value) in [("t", &self.thread), ("m", &self.message)] {
            if let Some(value) = value {
                route.path.extend([sign.to_owned(), value.clone()]);
            }
        }
        if let Some(ask) = &self.ask {
            route = route.with("ask", ask);
        }
        if self.beside_home {
            route = route.with("pane", "home");
        }
        route
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_are_the_pages_addresses() {
        for link in [
            "#/chat",
            "#/chat/mentions",
            "#/chat/apps/drive",
            "#/chat/c/room",
            "#/chat/c/room/t/root/m/reply",
            "#/chat/c/room/m/message?pane=home",
            "#/chat/search?q=plan&sender=ada&after=2026-12-01",
        ] {
            let route = Route::parse(link, "").unwrap();
            assert_eq!(Place::read(&route).route().to_string(), link);
        }
        let unknown = Route::parse("#/chat/nowhere", "").unwrap();
        assert_eq!(Place::read(&unknown), Place::Home);
    }

    #[test]
    fn a_link_to_something_removed_opens_what_is_left() {
        let link = RoomPlace {
            room: "r".to_owned(),
            thread: Some("t".to_owned()),
            message: Some("m".to_owned()),
            ..RoomPlace::default()
        };
        let left = |thread, message| {
            let left = link.left(thread, message);
            (left.thread.is_some(), left.message.is_some())
        };
        assert_eq!(left("ok", "ok"), (true, true));
        assert_eq!(left("ok", "removed"), (true, false));
        assert_eq!(left("removed", "ok"), (true, true));
        assert_eq!(left("removed", "missing"), (false, false));
        assert_eq!(left("missing", "ok"), (false, false));
    }
}
