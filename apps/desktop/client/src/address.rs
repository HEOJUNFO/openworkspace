//! The address of a workspace as a person types it: a domain or an IP address, with or without scheme and port.

use std::fmt;
use url::{Host, Url};

/// The origin of a workspace. Nothing but scheme, host and port is kept of what was typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    origin: Url,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressError {
    Empty,
    Invalid,
}

impl Address {
    /// Reads what a person typed or pasted. Without a scheme it is HTTPS, and HTTP only for this computer.
    pub fn parse(typed: &str) -> Result<Self, AddressError> {
        let typed = typed.trim();
        if typed.is_empty() {
            return Err(AddressError::Empty);
        }
        if typed.contains("://") {
            return Self::of(Url::parse(typed).map_err(|_| AddressError::Invalid)?);
        }
        let address =
            Self::of(Url::parse(&format!("https://{typed}")).map_err(|_| AddressError::Invalid)?)?;
        Ok(if address.is_this_computer() {
            address.unencrypted()
        } else {
            address
        })
    }

    fn of(url: Url) -> Result<Self, AddressError> {
        let named = !url.username().is_empty() || url.password().is_some();
        if !matches!(url.scheme(), "https" | "http") || named || url.host().is_none() {
            return Err(AddressError::Invalid);
        }
        let mut origin = url;
        origin.set_path("/");
        origin.set_query(None);
        origin.set_fragment(None);
        Ok(Self { origin })
    }

    /// Whether nothing in between can read along: TLS, or this computer.
    pub fn is_private(&self) -> bool {
        self.origin.scheme() == "https" || self.is_this_computer()
    }

    pub fn is_this_computer(&self) -> bool {
        match self.origin.host() {
            Some(Host::Domain(name)) => name == "localhost",
            Some(Host::Ipv4(ip)) => ip.is_loopback(),
            Some(Host::Ipv6(ip)) => ip.is_loopback(),
            None => false,
        }
    }

    /// The same host without encryption, for a person who was told and chose so. A port that was typed is kept.
    pub fn unencrypted(&self) -> Self {
        let mut origin = self.origin.clone();
        let _ = origin.set_scheme("http");
        Self { origin }
    }

    /// The host and port to show, without the scheme.
    pub fn name(&self) -> String {
        let host = self.origin.host_str().unwrap_or_default();
        match self.origin.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_owned(),
        }
    }

    pub fn host(&self) -> &str {
        self.origin.host_str().unwrap_or_default()
    }

    /// `path` begins with a slash.
    pub fn at(&self, path: &str) -> String {
        format!("{self}{path}")
    }
}

impl fmt::Display for Address {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.origin.as_str().trim_end_matches('/'))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_domain_or_an_ip_address_with_or_without_a_port() {
        for (typed, origin) in [
            ("work.example.com", "https://work.example.com"),
            ("  Work.Example.com/  ", "https://work.example.com"),
            ("192.168.20.7:4999", "https://192.168.20.7:4999"),
            ("http://192.168.20.7:4999", "http://192.168.20.7:4999"),
            ("[2001:db8::7]:8443", "https://[2001:db8::7]:8443"),
            (
                "https://work.example.com/#/file/abc?view=1",
                "https://work.example.com",
            ),
            ("localhost:3010", "http://localhost:3010"),
            ("127.0.0.1:3010", "http://127.0.0.1:3010"),
            ("[::1]:3010", "http://[::1]:3010"),
        ] {
            assert_eq!(
                Address::parse(typed)
                    .map(|found| found.to_string())
                    .as_deref(),
                Ok(origin),
                "{typed}"
            );
        }
        assert_eq!(Address::parse("  "), Err(AddressError::Empty));
        for typed in [
            "ftp://work.example.com",
            "https://ada@work.example.com",
            "two words",
            "https://",
            "work.example.com:99999",
        ] {
            assert_eq!(Address::parse(typed), Err(AddressError::Invalid), "{typed}");
        }
    }

    #[test]
    fn only_tls_and_this_computer_are_private() {
        let private = |typed| Address::parse(typed).unwrap().is_private();
        assert!(
            private("work.example.com") && private("localhost:3010") && private("http://127.0.0.1")
        );
        assert!(!private("http://192.168.20.7") && !private("http://localhost.example.com"));
        let plain = Address::parse("192.168.20.7:4999").unwrap().unencrypted();
        assert_eq!(
            (plain.to_string().as_str(), plain.name().as_str()),
            ("http://192.168.20.7:4999", "192.168.20.7:4999")
        );
    }
}
