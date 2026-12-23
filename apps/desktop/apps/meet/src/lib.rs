//! Meet: the meetings and calls of the person, and what a meeting leaves behind. The page's app is
//! `modules/meet/client`; the call itself is `call`, and everything around it is entered through `join::join`.

mod after;
mod home;
mod join;
mod meeting;
mod page;

pub use page::entry;
