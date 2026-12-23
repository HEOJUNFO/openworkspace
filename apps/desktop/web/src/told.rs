//! What a view is made with, and what it tells the client: how its page is getting on, and the few messages the
//! client's own script in the page sends. A message is checked by its form here, and by where it came from where it
//! arrives.

use crate::lock::Lock;
use serde::Deserialize;
use std::path::PathBuf;

pub(crate) struct Plan {
    pub lock: Lock,
    /// The client's script. None for a view whose text runs none at all.
    pub script: Option<String>,
    /// Whether given text may fetch its pictures.
    pub pictures: bool,
    pub dark: bool,
}

/// How a page ended up not being shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Fault {
    Offline,
    /// The page's process ended, for lack of memory or by a defect.
    Ended,
    Other(String),
}

/// Answers a question the view waits with.
pub(crate) type Reply<T> = Box<dyn FnOnce(T)>;

pub(crate) enum Told {
    /// A page began to load.
    Began,
    /// The page draws.
    Shown,
    /// Everything the page asked for at first is there.
    Done,
    Failed(Fault),
    Said(Said),
    /// An address for the person's browser.
    Browser(String),
    /// The page wants another window for a place of the workspace.
    Window(String),
    /// The page saves a file. The reply says where it goes, or that it does not.
    Save {
        name: String,
        reply: Reply<Option<PathBuf>>,
    },
    Saved(PathBuf),
    NotSaved(String),
}

/// What the client's script in the page may say. Nothing in it is trusted to be more than words.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub(crate) enum Said {
    /// The page's title.
    Title { value: String },
    /// The page is at another of its own places.
    Place { value: String },
    /// A place that is not the page's: the client opens it.
    Open { value: String },
    /// The color behind the page, as the style says it.
    Color { value: String },
    /// Something was typed or clicked in the page, so that it may have changes that are not saved.
    Touched,
}

/// The longest message that is read.
const MOST: usize = 8 * 1024;

impl Said {
    pub fn parse(message: &str) -> Option<Self> {
        (message.len() <= MOST).then(|| serde_json::from_str(message).ok())?
    }
}

/// The `rgb(r, g, b)` and `rgba(r, g, b, a)` of a computed style.
pub(crate) fn color(text: &str) -> Option<gpui::Rgba> {
    let inside = text.split_once('(')?.1.strip_suffix(')')?;
    let mut parts = inside
        .split(',')
        .map(|part| part.trim().parse::<f32>().ok());
    let mut next = || parts.next().flatten().map(|part| part / 255.);
    Some(gpui::Rgba {
        r: next()?,
        g: next()?,
        b: next()?,
        a: 1.,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_messages_that_are_known_are_read() {
        assert_eq!(
            Said::parse(r##"{"kind":"open","value":"#/chat/x"}"##),
            Some(Said::Open {
                value: "#/chat/x".into()
            })
        );
        assert_eq!(Said::parse(r#"{"kind":"touched"}"#), Some(Said::Touched));
        for message in [
            "",
            "open",
            r#"{"kind":"run","value":"rm"}"#,
            r#"{"kind":"open","value":7}"#,
            r#"{"kind":"open","value":"x","more":1}"#,
        ] {
            assert_eq!(Said::parse(message), None, "{message}");
        }
        let long = format!(r#"{{"kind":"title","value":"{}"}}"#, "x".repeat(MOST));
        assert_eq!(Said::parse(&long), None);
    }

    #[test]
    fn a_style_says_its_color() {
        let read = color("rgb(248, 250, 253)").unwrap();
        assert!((read.r - 248. / 255.).abs() < 0.001 && read.a == 1.);
        assert_eq!(color("transparent"), None);
    }
}
