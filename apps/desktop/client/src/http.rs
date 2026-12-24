//! Calls to a workspace before and around signing in. A call goes to the address it was made for and nowhere else:
//! no redirect is followed, and the session's cookie is sent to its own origin alone.

use crate::{AGENT, Address, Link, PROTOCOL, SYSTEM, Session, VERSION, session::Person};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{io, sync::Once, time::Duration};
use ureq::{
    Agent, Body,
    config::ConfigBuilder,
    http::Response,
    tls::{RootCerts, TlsConfig},
    typestate::AgentScope,
};

const INFO: &str = "/workspace-api/desktop";
const EXCHANGE: &str = "/workspace-api/desktop/session";
const SESSION: &str = "/workspace-api/session";
const SIGN_OUT: &str = "/workspace-api/sign-out";

/// What answers at an address: `DesktopInfo` of the contract.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    product: String,
    pub version: String,
    desktop: u32,
    pub sign_in: bool,
    pub protocols: Vec<String>,
}

/// Why an address or a connection did not work, for the application to say in the person's language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Nothing answered: a wrong address, a server that is off, or no network.
    Unreachable,
    /// The system does not trust the certificate, or there is no TLS at that address.
    Untrusted,
    /// Something answered, and it is no Open Workspace.
    NotAWorkspace,
    /// The address sends its visitors to another one.
    Elsewhere(String),
    /// The workspace is older than this client can talk to.
    WorkspaceTooOld,
    /// The workspace speaks a newer version than this client.
    ClientTooOld,
    /// A link's code leads to another account than the link says.
    AnotherAccount,
    Refused(Refusal),
}

/// `DesktopRefusal` of the contract. Whatever it does not name is `Other`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Refusal {
    Code,
    Off,
    Encryption,
    Address,
    Session,
    #[serde(other)]
    Other,
}

#[derive(Serialize)]
struct Exchange<'a> {
    code: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    verifier: Option<&'a str>,
    client: This,
}
#[derive(Serialize)]
struct This {
    version: &'static str,
    system: &'static str,
}

#[derive(Clone)]
pub struct Client {
    agent: Agent,
}

/// How this program calls a server: with the system's own trust store, following nothing, and with every answer's
/// status for the caller to read.
pub fn agent() -> ConfigBuilder<AgentScope> {
    static PROVIDER: Once = Once::new();
    // A second one that asks for a provider finds this one.
    PROVIDER.call_once(|| {
        // Marked deprecated only for having no post-quantum key exchange. The other provider needs CMake and NASM to
        // build on Windows. DT9 looks at it again (apps/desktop/DESIGN.md, "Open").
        #[allow(deprecated)]
        let ring = rustls::crypto::ring::default_provider();
        drop(ring.install_default());
    });
    Agent::config_builder()
        .max_redirects(0)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        .tls_config(
            TlsConfig::builder()
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
}

impl Default for Client {
    fn default() -> Self {
        let config = agent()
            .user_agent(AGENT)
            .timeout_global(Some(Duration::from_secs(20)))
            .timeout_connect(Some(Duration::from_secs(8)))
            .build();
        Self {
            agent: config.into(),
        }
    }
}

impl Client {
    pub(crate) fn agent(&self) -> &Agent {
        &self.agent
    }

    /// Asks what is at an address. The answer's address is another only where the same host moved to HTTPS.
    pub fn find(&self, address: &Address) -> Result<(Address, Found), Failure> {
        self.find_within(address, 3)
    }

    fn find_within(&self, address: &Address, steps: u8) -> Result<(Address, Found), Failure> {
        let response = self.agent.get(address.at(INFO)).call().map_err(failure)?;
        if response.status().is_redirection() {
            let to = response
                .headers()
                .get("location")
                .and_then(|location| Address::parse(location.to_str().ok()?).ok())
                .ok_or(Failure::NotAWorkspace)?;
            let moved = to.host() == address.host()
                && to.to_string().starts_with("https://")
                && to != *address;
            return if moved && steps > 0 {
                self.find_within(&to, steps - 1)
            } else {
                Err(Failure::Elsewhere(to.to_string()))
            };
        }
        let found: Found = read(response).ok_or(Failure::NotAWorkspace)?;
        if found.product != "open-workspace" {
            return Err(Failure::NotAWorkspace);
        }
        match found.desktop {
            PROTOCOL => Ok((address.clone(), found)),
            newer if newer > PROTOCOL => Err(Failure::ClientTooOld),
            _ => Err(Failure::WorkspaceTooOld),
        }
    }

    /// Exchanges a one-time code. `verifier` is the secret of this client's own request, and absent for a link's code.
    pub fn connect(
        &self,
        address: &Address,
        code: &str,
        verifier: Option<&str>,
    ) -> Result<Session, Failure> {
        #[derive(Deserialize)]
        struct Refused {
            reason: Option<Refusal>,
        }
        let response = self
            .agent
            .post(address.at(EXCHANGE))
            .send_json(Exchange {
                code,
                verifier,
                client: This {
                    version: VERSION,
                    system: SYSTEM,
                },
            })
            .map_err(failure)?;
        if !response.status().is_success() {
            let reason = read::<Refused>(response).and_then(|refused| refused.reason);
            return Err(Failure::Refused(reason.unwrap_or(Refusal::Other)));
        }
        let cookie = session_cookie(&response).ok_or(Failure::NotAWorkspace)?;
        let person: Person = read(response).ok_or(Failure::NotAWorkspace)?;
        Ok(Session::new(address.clone(), cookie, person))
    }

    /// Exchanges a link's code. A link names the account it is for, the person agreed to that one, and the session of
    /// another is ended again.
    pub fn follow(&self, link: &Link) -> Result<Session, Failure> {
        let session = self.connect(&link.address, &link.code, None)?;
        if session.person().account() == link.account {
            return Ok(session);
        }
        let _ = self.sign_out(&session);
        Err(Failure::AnotherAccount)
    }

    /// Whether the session still stands. An address that cannot be asked says nothing about it.
    pub fn stands(&self, session: &Session) -> Result<bool, Failure> {
        #[derive(Deserialize)]
        struct Asked {
            principal: Option<serde_json::Value>,
        }
        let response = self
            .agent
            .get(session.address().at(SESSION))
            .header("Cookie", session.cookie())
            .call()
            .map_err(failure)?;
        let asked: Asked = read(response).ok_or(Failure::NotAWorkspace)?;
        Ok(asked.principal.is_some())
    }

    pub fn sign_out(&self, session: &Session) -> Result<(), Failure> {
        let response = self
            .agent
            .post(session.address().at(SIGN_OUT))
            .header("Cookie", session.cookie())
            .send_empty()
            .map_err(failure)?;
        if response.status().is_success() {
            Ok(())
        } else {
            Err(Failure::Refused(Refusal::Other))
        }
    }
}

/// The session's cookie, by the two names the server gives it: with TLS it has the `__Host-` prefix.
fn session_cookie(response: &Response<Body>) -> Option<String> {
    response
        .headers()
        .get_all("set-cookie")
        .iter()
        .find_map(|header| {
            let pair = header.to_str().ok()?.split(';').next()?.trim();
            let (name, value) = pair.split_once('=')?;
            (matches!(name, "ow_session" | "__Host-ow_session") && !value.is_empty())
                .then(|| pair.to_owned())
        })
}

/// A small JSON answer. A page of another product, or one without an end, is none.
fn read<T: DeserializeOwned>(mut response: Response<Body>) -> Option<T> {
    let text = response
        .body_mut()
        .with_config()
        .limit(256 * 1024)
        .read_to_string()
        .ok()?;
    serde_json::from_str(&text).ok()
}

fn failure(error: ureq::Error) -> Failure {
    match error {
        ureq::Error::Rustls(_) | ureq::Error::Tls(_) => Failure::Untrusted,
        // rustls reports a refused certificate through the stream it wraps.
        ureq::Error::Io(error) if error.kind() == io::ErrorKind::InvalidData => Failure::Untrusted,
        ureq::Error::Io(error)
            if error
                .get_ref()
                .is_some_and(|inner| inner.is::<rustls::Error>()) =>
        {
            Failure::Untrusted
        }
        _ => Failure::Unreachable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{CODE, INFO as INFO_BODY, PERSON, answer, workspace};
    use std::net::TcpListener;

    #[test]
    fn an_address_that_moves_on_and_on_is_none() {
        let found = Client::default().find_within(
            &workspace(vec![answer(
                "302 Found",
                "Location: https://127.0.0.1:1/\r\n",
                "",
            )])
            .0,
            0,
        );
        assert_eq!(found, Err(Failure::Elsewhere("https://127.0.0.1:1".into())));
    }

    #[test]
    fn a_link_connects_the_account_it_names_and_no_other() {
        let signed_in = || {
            answer(
                "200 OK",
                "Set-Cookie: ow_session=secret; HttpOnly; Path=/\r\n",
                PERSON,
            )
        };
        let (address, asked) =
            workspace(vec![signed_in(), signed_in(), answer("200 OK", "", "{}")]);
        let link = |account: &str| Link {
            address: address.clone(),
            account: account.into(),
            code: CODE.into(),
            open: None,
        };
        let client = Client::default();
        assert!(client.follow(&link("grace@example.com")).is_ok());
        assert_eq!(
            client.follow(&link("ada@example.com")).err(),
            Some(Failure::AnotherAccount)
        );
        let asked: Vec<_> = asked.iter().take(3).collect();
        assert!(
            asked[2].starts_with("POST /workspace-api/sign-out ")
                && asked[2].contains("ow_session=secret")
        );
    }

    #[test]
    fn an_address_says_what_it_is() {
        let find = |response: String| {
            Client::default()
                .find(&workspace(vec![response]).0)
                .map(|(_, found)| found)
        };
        let found = find(answer("200 OK", "", INFO_BODY)).unwrap();
        assert!(found.sign_in && found.version == "0.9.0");
        assert_eq!(
            find(answer("200 OK", "", "<html>Another product</html>")),
            Err(Failure::NotAWorkspace)
        );
        assert_eq!(
            find(answer("404 Not Found", "", "{}")),
            Err(Failure::NotAWorkspace)
        );
        assert_eq!(
            find(answer(
                "200 OK",
                "",
                &INFO_BODY.replace("open-workspace\",\"v", "another\",\"v")
            )),
            Err(Failure::NotAWorkspace)
        );
        assert_eq!(
            find(answer(
                "200 OK",
                "",
                &INFO_BODY.replace("\"desktop\":1", "\"desktop\":2")
            )),
            Err(Failure::ClientTooOld)
        );
        assert_eq!(
            find(answer(
                "200 OK",
                "",
                &INFO_BODY.replace("\"desktop\":1", "\"desktop\":0")
            )),
            Err(Failure::WorkspaceTooOld)
        );
        assert_eq!(
            find(answer(
                "302 Found",
                "Location: https://elsewhere.example/sign-in\r\n",
                ""
            )),
            Err(Failure::Elsewhere("https://elsewhere.example".into()))
        );
        let free = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .to_string();
        assert_eq!(
            Client::default()
                .find(&Address::parse(&free).unwrap())
                .unwrap_err(),
            Failure::Unreachable
        );
    }

    #[test]
    fn a_server_without_tls_is_not_trusted_as_one_with_it() {
        let (address, _requests) = workspace(vec![answer("400 Bad Request", "", "")]);
        let secure = Address::parse(&format!("https://{}", address.name())).unwrap();
        assert_eq!(
            Client::default().find(&secure).unwrap_err(),
            Failure::Untrusted
        );
    }

    #[test]
    fn a_code_becomes_a_session_that_goes_to_its_own_address() {
        let (address, requests) = workspace(vec![
            answer(
                "200 OK",
                "Set-Cookie: other=1\r\nSet-Cookie: ow_session=token-of-grace; HttpOnly; Path=/\r\n",
                PERSON,
            ),
            answer(
                "200 OK",
                "",
                r#"{"principal":{"user":{"id":"grace"}},"methods":[]}"#,
            ),
            answer("200 OK", "", r#"{"principal":null,"methods":[]}"#),
            answer("204 No Content", "", ""),
        ]);
        let client = Client::default();
        let session = client.connect(&address, CODE, Some("verifier")).unwrap();
        assert_eq!(
            (session.person().name(), session.person().organization()),
            ("Grace Hopper", Some("Example"))
        );
        assert!(
            !format!("{session:?}").contains("token-of-grace"),
            "a session is not printed"
        );
        let request = requests.recv().unwrap();
        assert!(
            request.starts_with("POST /workspace-api/desktop/session "),
            "{request}"
        );
        assert!(
            request.contains(&format!("user-agent: {AGENT}"))
                && !request.to_lowercase().contains("\norigin:"),
            "{request}"
        );
        let sent: serde_json::Value =
            serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap();
        assert_eq!(
            sent,
            serde_json::json!({ "code": CODE, "verifier": "verifier", "client": { "version": VERSION, "system": SYSTEM } })
        );

        assert_eq!(client.stands(&session), Ok(true));
        assert!(
            requests
                .recv()
                .unwrap()
                .contains("cookie: ow_session=token-of-grace\r\n")
        );
        assert_eq!(client.stands(&session), Ok(false));
        assert_eq!(client.sign_out(&session), Ok(()));
    }

    #[test]
    fn a_refusal_keeps_its_reason() {
        for (body, refusal) in [
            (
                r#"{"code":"forbidden","reason":"off","message":"No"}"#,
                Refusal::Off,
            ),
            (
                r#"{"code":"invalid_input","reason":"code","message":"No"}"#,
                Refusal::Code,
            ),
            (r#"{"reason":"something-new"}"#, Refusal::Other),
            ("", Refusal::Other),
        ] {
            let (address, _requests) = workspace(vec![answer("403 Forbidden", "", body)]);
            assert_eq!(
                Client::default().connect(&address, CODE, None).unwrap_err(),
                Failure::Refused(refusal),
                "{body}"
            );
        }
    }
}
