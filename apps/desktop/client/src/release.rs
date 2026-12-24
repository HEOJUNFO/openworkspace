//! The client a workspace gives out (`desktopRoutes.release` of the contract). Nobody is signed in for it, and no
//! cookie goes with it: a package may come from where the project publishes it.

use crate::{
    Address, CallError, Client,
    api::{Answer, STALLED, header},
    transfer,
};
use serde::Deserialize;
use std::path::Path;
use ureq::{Body, http::Response};

const RELEASE: &str = "/workspace-api/desktop/release";
const PACKAGES: &str = "/workspace-api/desktop/packages";
/// From the workspace to the project's release, and from there to its store.
const REDIRECTS: usize = 4;

/// `DesktopRelease` of the contract: the manifest as it was signed, to the byte, and its signature.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Release {
    pub manifest: String,
    pub signature: Option<String>,
}

impl Client {
    /// What the workspace gives out, or nothing where it gives none.
    pub fn release(&self, address: &Address) -> Answer<Option<Release>> {
        let mut response = self.get(&address.at(RELEASE))?;
        match response.status().as_u16() {
            200 => {}
            404 => return Ok(None),
            status => return Err(CallError::Unreadable(format!("{RELEASE}: {status}"))),
        }
        let text = response.body_mut().with_config().limit(256 * 1024);
        let text = text.read_to_string().map_err(|_| CallError::Offline)?;
        serde_json::from_str(&text)
            .map(Some)
            .map_err(|error| CallError::Unreadable(format!("{RELEASE}: {error}")))
    }

    /// Fetches a package into a file, from the workspace or from where it leads. What arrives is not yet checked.
    pub fn package(
        &self,
        address: &Address,
        name: &str,
        to: &Path,
        progress: impl FnMut(u64, Option<u64>) -> bool,
    ) -> Answer<bool> {
        let mut at = address.at(&format!("{PACKAGES}/{name}"));
        for _ in 0..=REDIRECTS {
            let response = self.get(&at)?;
            let status = response.status();
            if status.is_success() {
                let length = header(&response, "content-length").and_then(|text| text.parse().ok());
                return transfer::save(response.into_body().into_reader(), length, to, progress);
            }
            // Away from the workspace only over TLS.
            let next = header(&response, "location").filter(|next| next.starts_with("https://"));
            match next {
                Some(next) if status.is_redirection() => at = next,
                _ => return Err(CallError::Unreadable(format!("{at}: {status}"))),
            }
        }
        Err(CallError::Unreadable(format!("{at}: led elsewhere")))
    }

    fn get(&self, at: &str) -> Answer<Response<Body>> {
        let request = self.agent().get(at).header("Accept-Encoding", "identity");
        let request = request
            .config()
            .timeout_global(None)
            .timeout_recv_response(Some(STALLED))
            .timeout_per_read(Some(STALLED))
            .build();
        request.call().map_err(|_| CallError::Offline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{answer, workspace};

    #[test]
    fn a_workspace_says_what_it_gives_out() {
        let (address, asked) = workspace(vec![
            answer(
                "200 OK",
                "",
                r#"{"manifest":"{}","signature":"c2ln","later":1}"#,
            ),
            answer("404 Not Found", "", "{}"),
        ]);
        let client = Client::default();
        let release = client.release(&address).unwrap().unwrap();
        assert_eq!(
            (release.manifest.as_str(), release.signature.as_deref()),
            ("{}", Some("c2ln"))
        );
        assert_eq!(client.release(&address), Ok(None));
        assert!(!asked.recv().unwrap().to_lowercase().contains("cookie"));
    }

    #[test]
    fn a_package_arrives_whole_or_not_at_all() {
        let folder = std::env::temp_dir().join(format!("ows-package-{}", crate::random::<6>()));
        std::fs::create_dir_all(&folder).unwrap();
        let to = folder.join("client.dmg");
        let (address, asked) = workspace(vec![
            answer("200 OK", "", "the package"),
            answer("302 Found", "Location: http://127.0.0.1/another\r\n", ""),
            "HTTP/1.1 200 OK\r\nContent-Length: 90\r\nConnection: close\r\n\r\ncut".into(),
        ]);
        let client = Client::default();
        assert_eq!(
            client.package(&address, "client.dmg", &to, |_, _| true),
            Ok(true)
        );
        assert_eq!(std::fs::read_to_string(&to).unwrap(), "the package");
        assert!(
            asked
                .recv()
                .unwrap()
                .starts_with("GET /workspace-api/desktop/packages/client.dmg ")
        );
        // Another place without TLS is not followed, and half a file is none.
        for _ in 0..2 {
            assert!(
                client
                    .package(&address, "client.dmg", &to, |_, _| true)
                    .is_err()
            );
        }
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
