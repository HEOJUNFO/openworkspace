//! What a view may load. The view is locked to the workspace: what leads elsewhere opens in the person's browser, and
//! what is no page is refused or saved.

use url::Url;

/// What happens to an address that something in the view asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    Load,
    /// A file of the workspace: it is saved, and the page stays.
    Save,
    Browser,
    Refuse,
}

/// The workspace's address, and the origins its frames may show beside it.
#[derive(Clone, Debug)]
pub(crate) struct Lock {
    home: Option<Url>,
    frames: Vec<Url>,
}

impl Lock {
    pub fn to(home: &str, frames: &[String]) -> Self {
        Self {
            home: Url::parse(home).ok(),
            frames: frames.iter().filter_map(|at| Url::parse(at).ok()).collect(),
        }
    }
    /// For given text, which has no address: nothing is loaded into it.
    pub fn shut() -> Self {
        Self {
            home: None,
            frames: vec![],
        }
    }

    pub fn is_home(&self, address: &str) -> bool {
        let home = self.home.as_ref().map(Url::origin);
        Url::parse(address).is_ok_and(|address| home.is_some_and(|home| home == address.origin()))
    }

    /// The view itself. `asked` is whether a person followed a link.
    pub fn view(&self, address: &str, asked: bool) -> Verdict {
        if address == "about:blank" && self.home.is_none() {
            return if asked {
                Verdict::Refuse
            } else {
                Verdict::Load
            };
        }
        if self.is_home(address) {
            let path = Url::parse(address).map(|url| url.path().to_owned());
            // The workspace is one page. Any other path of it is a file, or what a frame shows.
            return match path.as_deref() {
                Ok("/" | "/index.html") => Verdict::Load,
                _ => Verdict::Save,
            };
        }
        let scheme = address.split(':').next().unwrap_or_default();
        match scheme.to_ascii_lowercase().as_str() {
            "blob" | "data" if self.home.is_some() => Verdict::Save,
            "http" | "https" | "mailto" | "tel" if asked || self.home.is_some() => Verdict::Browser,
            _ => Verdict::Refuse,
        }
    }

    /// A frame within the page.
    pub fn frame(&self, address: &str, asked: bool) -> Verdict {
        let Ok(url) = Url::parse(address) else {
            return Verdict::Refuse;
        };
        let known = self.frames.iter().any(|at| at.origin() == url.origin());
        match url.scheme() {
            _ if self.home.is_none() => Verdict::Refuse,
            _ if known || self.is_home(address) => Verdict::Load,
            "about" | "blob" | "data" => Verdict::Load,
            "http" | "https" | "mailto" | "tel" if asked => Verdict::Browser,
            _ => Verdict::Refuse,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_stays_at_the_workspace() {
        let lock = Lock::to(
            "https://work.example.com",
            &["https://sites.example.com".to_owned()],
        );
        for (address, verdict) in [
            (
                "https://work.example.com/?pack=google#/file/x",
                Verdict::Load,
            ),
            (
                "https://work.example.com/workspace-api/files/x/content",
                Verdict::Save,
            ),
            ("blob:https://work.example.com/7d1c", Verdict::Save),
            ("https://work.example.com.evil.example/", Verdict::Browser),
            ("http://work.example.com/", Verdict::Browser),
            ("https://sites.example.com/t/x/", Verdict::Browser),
            ("https://elsewhere.example/", Verdict::Browser),
            ("mailto:someone@example.com", Verdict::Browser),
            ("file:///etc/passwd", Verdict::Refuse),
            ("javascript:alert(1)", Verdict::Refuse),
            ("about:blank", Verdict::Refuse),
            ("some-app://open", Verdict::Refuse),
        ] {
            assert_eq!(lock.view(address, false), verdict, "{address}");
        }
    }

    #[test]
    fn a_frame_shows_the_workspace_and_the_origins_it_is_given() {
        let lock = Lock::to(
            "https://work.example.com",
            &["https://sites.example.com".to_owned()],
        );
        for (address, asked, verdict) in [
            ("https://sites.example.com/t/x/", false, Verdict::Load),
            ("https://work.example.com/viewer", false, Verdict::Load),
            ("about:srcdoc", false, Verdict::Load),
            ("blob:https://work.example.com/7d1c", false, Verdict::Load),
            ("https://elsewhere.example/", false, Verdict::Refuse),
            ("https://elsewhere.example/", true, Verdict::Browser),
            ("file:///etc/passwd", true, Verdict::Refuse),
        ] {
            assert_eq!(lock.frame(address, asked), verdict, "{address}");
        }
    }

    #[test]
    fn given_text_loads_nothing_and_its_links_open_in_the_browser() {
        let lock = Lock::shut();
        assert_eq!(lock.view("about:blank", false), Verdict::Load);
        assert_eq!(
            lock.view("https://news.example.com/a", true),
            Verdict::Browser
        );
        assert_eq!(
            lock.view("mailto:someone@example.com", true),
            Verdict::Browser
        );
        // What the text does on its own, such as a refresh, goes nowhere.
        assert_eq!(
            lock.view("https://news.example.com/a", false),
            Verdict::Refuse
        );
        assert_eq!(
            lock.frame("https://news.example.com/a", true),
            Verdict::Refuse
        );
    }
}
