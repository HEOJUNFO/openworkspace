//! Places in the workspace, by the addresses the page has for them: `#/chat/<id>?message=…`. What the server links to,
//! what the page hands over and what an app opens are all routes, so that a link means the same place everywhere.

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Route {
    pub path: Vec<String>,
    pub query: Vec<(String, String)>,
}

impl Route {
    /// Reads `#/chat/x`, `/#/chat/x` or a whole address of this workspace. Anything else is no place here.
    pub fn parse(link: &str, address: &str) -> Option<Self> {
        let inside = link.strip_prefix(address).unwrap_or(link);
        let hash = inside.trim_start_matches('/').strip_prefix("#/")?;
        let (path, query) = hash.split_once('?').unwrap_or((hash, ""));
        Some(Self {
            path: path
                .split('/')
                .filter(|part| !part.is_empty())
                .map(decode)
                .collect(),
            query: query
                .split('&')
                .filter_map(|pair| pair.split_once('='))
                .map(|(name, value)| (decode(name), decode(value)))
                .collect(),
        })
    }

    pub fn of<const N: usize>(path: [&str; N]) -> Self {
        Self {
            path: path.map(str::to_owned).into(),
            query: vec![],
        }
    }

    pub fn with(mut self, name: &str, value: impl Into<String>) -> Self {
        self.query.push((name.to_owned(), value.into()));
        self
    }

    pub fn part(&self, at: usize) -> Option<&str> {
        self.path.get(at).map(String::as_str)
    }

    pub fn get(&self, name: &str) -> Option<&str> {
        self.query
            .iter()
            .find_map(|(key, value)| (key == name).then_some(value.as_str()))
    }
}

/// As the page writes it.
impl std::fmt::Display for Route {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("#")?;
        for part in &self.path {
            write!(out, "/{}", encode(part))?;
        }
        for (at, (name, value)) in self.query.iter().enumerate() {
            let sign = if at == 0 { '?' } else { '&' };
            write!(out, "{sign}{}={}", encode(name), encode(value))?;
        }
        Ok(())
    }
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let (mut out, mut at) = (vec![], 0);
    while at < bytes.len() {
        let pair = bytes
            .get(at + 1..at + 3)
            .and_then(|pair| std::str::from_utf8(pair).ok());
        match (
            bytes[at],
            pair.and_then(|pair| u8::from_str_radix(pair, 16).ok()),
        ) {
            (b'%', Some(byte)) => {
                out.push(byte);
                at += 3;
            }
            (byte, _) => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~:".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pages_addresses_and_back() {
        let at = "https://work.example.com";
        let route = Route::parse("/#/file/a%20b?commentId=c%26d&x=1", at).unwrap();
        assert_eq!((route.part(0), route.part(1)), (Some("file"), Some("a b")));
        assert_eq!(route.get("commentId"), Some("c&d"));
        assert_eq!(route.to_string(), "#/file/a%20b?commentId=c%26d&x=1");
        assert_eq!(Route::parse(&format!("{at}/{route}"), at), Some(route));
        assert_eq!(Route::parse("https://elsewhere.example/#/file/a", at), None);
        assert_eq!(Route::parse("https://example.com", at), None);
    }
}
