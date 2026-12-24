//! What every app of the desktop client is drawn with and works through: colors, texts, times, parts, and the
//! workspace itself. An app is a crate that depends on this one and on no other app.

pub mod apart;
pub mod assets;
pub mod board;
pub mod cards;
pub mod cells;
pub mod cited;
pub mod drive;
pub mod fields;
pub mod files;
pub mod form;
pub mod formatted;
pub mod look;
pub mod markdown;
pub mod money;
pub mod offer;
pub mod palette;
pub mod parts;
pub mod passage;
pub mod people;
pub mod pick;
pub mod picture;
pub mod prose;
pub mod quiet;
pub mod records;
pub mod report;
pub mod route;
pub mod setup;
pub mod texts;
#[cfg(feature = "testing")]
pub mod tour;
pub mod voice;
pub mod when;
pub mod work;
pub mod workspace;

pub use look::{Look, Paints};
pub use ows_client::{CallError, api::Answer};
pub use parts::{Named, Off};
pub use route::Route;
pub use texts::Language;
pub use when::When;
pub use workspace::{
    Calls, Entry, Loaded, News, Page, SettingsPart, Words, Workspace, open, open_link, speak,
};
