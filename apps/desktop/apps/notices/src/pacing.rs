//! When the cards that waited come, once Do not disturb or focus time has ended: one, and the next a while after it.
//! The page's rule is `modules/notifications/client/resume.ts`.

use ows_api::notifications::{
    AttentionNextcardOutput as Next, attention_nextcard::Resume as Window,
};

/// Between two cards of what waited, and what the shortest "later" is.
pub const SHORT: i64 = 15 * 60_000;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Resume {
    #[default]
    None,
    /// Nothing was to be shown until now.
    Quiet,
    Since(Window),
}
impl Resume {
    /// What the next question tells the server, which holds back what waited by it.
    pub fn window(&self) -> Option<Window> {
        match self {
            Self::Since(window) => Some(window.clone()),
            _ => None,
        }
    }

    /// After an answer. Asking again and again does not push the next one further away.
    pub fn after(self, next: &Next) -> Self {
        if next.paused_until.is_some() || next.focus_until.is_some() {
            return Self::Quiet;
        }
        if self == Self::None {
            return self;
        }
        let (Some(item), Some(at)) = (&next.item, next.evaluated_at) else {
            let waits = next.busy || next.waiting_count > 0;
            return if waits { self } else { Self::None };
        };
        let resumed_at = match &self {
            Self::Since(window) if window.last_id == item.id => return self,
            Self::Since(window) => window.resumed_at,
            _ => at,
        };
        Self::Since(Window {
            resumed_at,
            last_id: item.id.clone(),
            next_at: at + SHORT,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ows_api::notifications::attention_list::Item;

    fn next(id: Option<&str>, at: i64) -> Next {
        Next {
            item: id.map(|id| Item {
                id: id.into(),
                ..Default::default()
            }),
            evaluated_at: Some(at),
            ..Default::default()
        }
    }

    #[test]
    fn what_waited_comes_one_by_one() {
        let paused = Next {
            paused_until: Some(5.),
            ..next(None, 1)
        };
        assert_eq!(Resume::None.after(&next(Some("a"), 1)), Resume::None);
        let quiet = Resume::None.after(&paused);
        assert_eq!(quiet, Resume::Quiet);
        let first = quiet.after(&next(Some("a"), 10));
        let window = first.window().expect("a window");
        assert_eq!((window.resumed_at, window.next_at), (10, 10 + SHORT));
        // The same card again leaves it, and another begins the next wait.
        assert_eq!(first.clone().after(&next(Some("a"), 99)), first);
        let second = first
            .after(&next(Some("b"), 100))
            .window()
            .expect("a window");
        assert_eq!((second.resumed_at, second.next_at), (10, 100 + SHORT));
    }

    #[test]
    fn it_ends_when_nothing_waits() {
        let busy = Next {
            busy: true,
            ..next(None, 1)
        };
        assert_eq!(Resume::Quiet.after(&busy), Resume::Quiet);
        assert_eq!(Resume::Quiet.after(&next(None, 1)), Resume::None);
    }
}
