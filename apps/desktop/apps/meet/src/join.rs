//! The way into a call. Everything in this app that starts, joins or answers one comes through `join`, so that where a
//! call is held is decided here and nowhere else.

use gpui::{App, Window};
use ows_ui::{Route, Words, parts::toast, workspace::open_in_browser};

/// What is joined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Room {
    /// A meeting, by its code.
    Meeting(String),
    /// A call without a meeting, by its id; `answer` where it rings and the person takes it.
    Call { id: String, answer: bool },
}

impl Room {
    fn route(&self) -> Route {
        match self {
            Self::Meeting(code) => Route::of(["meet", code]),
            Self::Call { id, answer: false } => Route::of(["meet", "call", id]),
            Self::Call { id, answer: true } => Route::of(["meet", "call", id]).with("answer", "1"),
        }
    }
}

/// Goes into a room. The page holds the call: it opens in the browser, and the person is told so.
pub fn join(room: &Room, window: &mut Window, cx: &mut App) {
    open_in_browser(&room.route(), cx);
    toast(cx.text("meet.join.inBrowser"), window, cx);
}

#[cfg(test)]
mod tests {
    use super::Room;

    #[test]
    fn a_room_has_the_pages_address() {
        let call = |answer| Room::Call {
            id: "c1".into(),
            answer,
        };
        assert_eq!(
            Room::Meeting("abc-defg-hij".into()).route().to_string(),
            "#/meet/abc-defg-hij"
        );
        assert_eq!(call(false).route().to_string(), "#/meet/call/c1");
        assert_eq!(call(true).route().to_string(), "#/meet/call/c1?answer=1");
    }
}
