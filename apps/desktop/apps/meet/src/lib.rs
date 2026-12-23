//! Meet: the meetings and calls of the person, and what a meeting leaves behind. The page's app is
//! `modules/meet/client`; the calls themselves are the module `rtc`. `call` holds a call, and everything else here
//! enters one through `join::join`.

mod after;
pub mod call;
mod home;
mod join;
mod meeting;
mod page;

pub use page::entry;
