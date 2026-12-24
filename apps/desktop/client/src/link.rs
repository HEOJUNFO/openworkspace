//! `open-workspace://connect?server=…&account=…&code=…&open=…`: what "Open in the desktop app" on the page hands over. Anyone
//! can write such a link, so it is read strictly, and nothing is sent to its address before the person agreed.

use crate::{Address, handover::is_code};
use std::fmt;
use url::Url;

#[derive(Clone, PartialEq, Eq)]
pub struct Link {
    pub address: Address,
    /// Whose session it hands over, as the page names the account: an email address, or a name.
    pub account: String,
    /// Spent by the first exchange. Never shown and never written to a log.
    pub code: String,
    /// The page's address to open, as `#/…`.
    pub open: Option<String>,
}

impl Link {
    pub fn parse(link: &str) -> Option<Self> {
        let url = Url::parse(link).ok()?;
        if url.scheme() != "open-workspace" || url.host_str() != Some("connect") {
            return None;
        }
        let value = |name: &str| {
            url.query_pairs()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.into_owned())
        };
        let server = value("server")?;
        let address = Address::parse(&server).ok()?;
        let code = value("code")?;
        let account = value("account").filter(|account| is_account(account))?;
        // The page sends its origin and nothing else; an address that says more is not from it.
        if address.to_string() != server || !is_code(&code) {
            return None;
        }
        Some(Self {
            address,
            account,
            code,
            open: value("open").filter(|place| is_place(place)),
        })
    }
}

impl fmt::Debug for Link {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("Link")
            .field("address", &self.address)
            .field("account", &self.account)
            .field("open", &self.open)
            .finish_non_exhaustive()
    }
}

/// Something a person can read and compare: one line, and nothing that turns the text around it.
fn is_account(account: &str) -> bool {
    let hidden = |mark: char| {
        mark.is_control()
            || matches!(mark, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}')
    };
    !account.trim().is_empty() && account.chars().count() <= 320 && !account.contains(hidden)
}

/// An address inside the page, by the rule the server holds too.
fn is_place(place: &str) -> bool {
    place.starts_with("#/")
        && place.len() < 2048
        && place[1..]
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_-./~%?=&+".contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CODE: &str = "0123456789012345678901234567890123456789abc";

    fn link(server: &str, open: &str) -> String {
        let mut url = Url::parse("open-workspace://connect").unwrap();
        url.query_pairs_mut()
            .append_pair("server", server)
            .append_pair("account", "grace@example.com")
            .append_pair("code", CODE)
            .append_pair("open", open);
        url.into()
    }

    #[test]
    fn the_same_place_at_a_domain_or_an_ip_address() {
        for server in [
            "https://work.example.com",
            "http://192.168.20.7:4999",
            "http://127.0.0.1:3010",
        ] {
            let read = Link::parse(&link(server, "#/file/abc123?view=1")).unwrap();
            assert_eq!(
                (read.address.to_string().as_str(), read.open.as_deref()),
                (server, Some("#/file/abc123?view=1"))
            );
            assert_eq!(read.account, "grace@example.com");
            assert!(!format!("{read:?}").contains(CODE), "a code is not printed");
        }
    }

    #[test]
    fn nothing_but_an_origin_a_code_and_a_place_inside_the_page() {
        for place in [
            "https://elsewhere.example",
            "//elsewhere.example",
            "javascript:alert(1)",
            "#//x y",
            "#/a#b",
        ] {
            assert_eq!(
                Link::parse(&link("https://work.example.com", place))
                    .unwrap()
                    .open,
                None,
                "{place}"
            );
        }
        for server in [
            "https://work.example.com/path",
            "work.example.com",
            "file:///etc",
            "https://ada@work.example.com",
        ] {
            assert_eq!(Link::parse(&link(server, "#/files")), None, "{server}");
        }
        for account in ["", "%20", "ada%0Aexample", "%E2%80%AEmoc.elpmaxe"] {
            let link = format!(
                "open-workspace://connect?server=https://work.example.com&code={CODE}&account={account}"
            );
            assert_eq!(Link::parse(&link), None, "{account}");
        }
        assert_eq!(
            Link::parse("https://connect?server=https://work.example.com"),
            None
        );
        assert_eq!(
            Link::parse("open-workspace://connect?server=https://work.example.com&code=short"),
            None
        );
        assert_eq!(Link::parse("open-workspace://settings"), None);
    }
}
