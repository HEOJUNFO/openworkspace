//! The operator owns the network boundary. A workspace can only select a provisioned peer.
use crate::{Session, Sessions, complete, event, finish, media, media::Codec};
use anyhow::{Context, Result, ensure};
use ipnet::IpNet;
use rsipstack::{
    EndpointBuilder,
    dialog::{
        authenticate::Credential,
        dialog::{DialogState, DialogStateSender},
        dialog_layer::DialogLayer,
        invitation::InviteOption,
        registration::{Registration, refresh_interval},
    },
    sip::{Method, StatusCode, Uri, prelude::HeadersExt},
    transaction::{
        key::{TransactionKey, TransactionRole},
        make_tag,
        transaction::Transaction,
    },
    transport::{
        SipAddr, SipConnection, TlsConfig, TlsListenerConnection, TransportLayer,
        udp::UdpConnection,
    },
};
use serde::Deserialize;
use serde_json::json;
use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub id: String,
    pub server: String,
    pub number: String,
    pub transport: String,
    pub username: String,
    pub password: String,
    pub register: bool,
    #[serde(default)]
    rebind: bool,
    pub provider: String,
    pub secure: bool,
    pub codec: Option<Codec>,
    pub routes: Vec<Route>,
    pub peers: Vec<String>,
}

#[derive(Deserialize)]
pub struct Tls {
    roots: String,
    bind: Option<SocketAddr>,
    cert: Option<String>,
    key: Option<String>,
}

#[derive(Clone, Deserialize)]
pub struct Route {
    id: String,
    number: String,
}

fn matches_number(number: &str, user: &str) -> bool {
    number == user
        || number.strip_prefix('+').is_some_and(|n| n == user)
        || number
            .strip_prefix("+1")
            .is_some_and(|n| n.len() == 10 && n == user)
        || number
            .strip_prefix("+86")
            .is_some_and(|n| n.len() == 11 && n == user)
}

pub fn target(server: &str, transport: &str, user: &str) -> Result<Uri> {
    let prefix = if user.is_empty() {
        String::new()
    } else {
        format!("{user}@")
    };
    let port = if transport == "tls" && !server.contains(':') {
        ":5061"
    } else {
        ""
    };
    Ok(format!("sip:{prefix}{server}{port};transport={transport}").parse()?)
}

impl Line {
    fn route(&self, request: &str, to: &str) -> Option<String> {
        let registered = self.register && self.username == request;
        let destination = if registered { to } else { request };
        let mut matches = self
            .routes
            .iter()
            .filter(|r| matches_number(&r.number, destination));
        if let Some(route) = matches.next() {
            return matches.next().is_none().then(|| route.id.clone());
        }
        (registered && self.routes.len() == 1 && (to.is_empty() || to == self.username))
            .then(|| self.routes[0].id.clone())
    }

    fn contact(&self, mut address: SocketAddr, tls_port: Option<u16>) -> Result<Uri> {
        if self.transport == "tls" {
            address.set_port(tls_port.unwrap_or(5061));
        }
        // Telnyx identifies the connection on the initial INVITE, before digest auth.
        let user = if !self.username.is_empty() && (self.provider == "telnyx" || self.register) {
            &self.username
        } else {
            "ows"
        };
        target(&address.to_string(), &self.transport, user)
    }

    fn credential(&self) -> Option<Credential> {
        (!self.username.is_empty()).then(|| Credential {
            username: self.username.clone(),
            password: self.password.clone(),
            auth_username: None,
            realm: None,
        })
    }
    fn uri(&self, user: &str) -> Result<Uri> {
        target(&self.server, &self.transport, user)
    }
}

fn diagnosis(text: &str) -> Option<&str> {
    text.split(|c: char| !c.is_ascii_alphanumeric()).find(|v| {
        v.strip_prefix('D')
            .is_some_and(|n| (1..=3).contains(&n.len()) && n.bytes().all(|c| c.is_ascii_digit()))
    })
}

type Routes = Arc<Mutex<HashMap<String, (Line, CancellationToken)>>>;

pub struct Carrier {
    public: SocketAddr,
    tls_port: Option<u16>,
    pub media: Vec<IpNet>,
    pub layer: Arc<DialogLayer>,
    pub states: DialogStateSender,
    routes: Routes,
    sources: Vec<IpNet>,
}

fn contains(networks: &[IpNet], ip: std::net::IpAddr) -> bool {
    networks.iter().any(|net| net.contains(&ip))
}

pub fn check_rtp(
    networks: &[IpNet],
    sdp: &str,
    codec: Option<Codec>,
    secure: bool,
) -> Result<media::Format> {
    let format = media::formats(
        sdp,
        codec.as_ref().map_or(media::AUTO, std::slice::from_ref),
    )?[0];
    ensure!(
        secure == sdp.lines().any(|l| l.starts_with("a=crypto:")),
        "media encryption"
    );
    let audio = sdp.lines().find(|line| line.starts_with("m=audio "));
    ensure!(
        audio.and_then(|line| line.split_whitespace().nth(2))
            == Some(if secure { "RTP/SAVP" } else { "RTP/AVP" }),
        "unsupported carrier transport"
    );
    let mut connection = false;
    for line in sdp.lines() {
        if let Some(c) = line.strip_prefix("c=IN ") {
            let addr = c
                .split_whitespace()
                .nth(1)
                .context("media address")?
                .parse()?;
            ensure!(contains(networks, addr), "media address");
            connection = true;
        }
        ensure!(
            !line.starts_with("a=candidate:")
                && !line.starts_with("a=ice-")
                && !(line.starts_with("a=rtcp:") && line.contains(" IN ")),
            "unsupported media route"
        );
    }
    ensure!(connection, "missing media");
    Ok(format)
}

impl Carrier {
    fn contact(&self, line: &Line) -> Result<Uri> {
        line.contact(self.public, self.tls_port)
    }

    pub async fn probe(&self, uri: Uri) -> Result<u16> {
        let endpoint = self.layer.endpoint.clone();
        let (conn, _) = endpoint
            .transport_layer
            .lookup(&SipAddr::try_from(&uri)?, None)
            .await?;
        let via = endpoint.get_via(Some(conn.get_addr().clone()), None)?;
        let from = rsipstack::sip::typed::From {
            display_name: None,
            uri: uri.clone(),
            params: vec![],
        }
        .with_tag(make_tag());
        let to = rsipstack::sip::typed::To {
            display_name: None,
            uri: uri.clone(),
            params: vec![],
        };
        let request = endpoint.make_request(Method::Options, uri, via, from, to, 1, None);
        let key = TransactionKey::from_request(&request, TransactionRole::Client)?;
        let mut tx = Transaction::new_client(key, request, endpoint, None);
        tx.send().await?;
        while let Some(msg) = tx.receive().await {
            if let rsipstack::sip::SipMessage::Response(resp) = msg
                && resp.status_code.code() >= 200
            {
                return Ok(resp.status_code.code());
            }
        }
        anyhow::bail!("timeout")
    }

    pub async fn open(
        bind: SocketAddr,
        public: SocketAddr,
        tls: Option<Tls>,
        sources: Vec<IpNet>,
        media: Vec<IpNet>,
        calls: Sessions,
    ) -> Result<Arc<Self>> {
        let token = CancellationToken::new();
        let transports = TransportLayer::new(token.clone());
        let udp =
            UdpConnection::create_connection(bind, Some(public), Some(token.child_token())).await?;
        transports.add_transport(udp.into());
        let tls_port = tls.as_ref().and_then(|t| t.bind).map(|a| a.port());
        if let Some(tls) = tls {
            transports.set_tls_config(TlsConfig {
                ca_certs: Some(tls.roots.into_bytes()),
                ..Default::default()
            });
            if let Some(addr) = tls.bind {
                let config = TlsConfig {
                    cert: Some(std::fs::read(tls.cert.context("TLS certificate")?)?),
                    key: Some(std::fs::read(tls.key.context("TLS key")?)?),
                    ..Default::default()
                };
                let external = SocketAddr::new(public.ip(), addr.port());
                let listener = TlsListenerConnection::new(addr, Some(external), config).await?;
                transports.add_transport(SipConnection::TlsListener(listener));
            }
        }
        let endpoint = EndpointBuilder::new()
            .with_cancel_token(token)
            .with_transport_layer(transports)
            .build();
        let mut incoming = endpoint.incoming_transactions()?;
        let layer = Arc::new(DialogLayer::new(endpoint.inner.clone()));
        tokio::spawn(async move {
            let _ = endpoint.inner.serve().await;
        });
        let (states, mut events) = layer.new_dialog_state_channel();
        let carrier = Arc::new(Self {
            layer: layer.clone(),
            states,
            sources,
            media,
            public,
            tls_port,
            routes: Default::default(),
        });
        let shared = calls.clone();
        tokio::spawn(async move {
            while let Some(state) = events.recv().await {
                if let DialogState::Terminated(id, _) = state {
                    layer.remove_dialog(&id);
                    let key = shared.lock().unwrap().iter().find_map(|(key, s)| {
                        if s.dialing {
                            return None;
                        }
                        s.dialog
                            .as_ref()
                            .filter(|d| d.id().call_id == id.call_id)
                            .map(|_| key.clone())
                    });
                    if let Some(key) = key {
                        finish(&shared, &key, "ended", false);
                    }
                }
            }
        });
        let service = carrier.clone();
        tokio::spawn(async move {
            while let Some(mut tx) = incoming.recv().await {
                let Some(addr) = tx
                    .connection
                    .as_ref()
                    .and_then(|c| c.get_remote_addr())
                    .and_then(|a| a.get_socketaddr().ok())
                else {
                    continue;
                };
                if !contains(&service.sources, addr.ip()) {
                    continue;
                }
                if let Some(mut dialog) = service.layer.match_dialog(&tx) {
                    if matches!(
                        tx.original.method,
                        Method::Bye | Method::Ack | Method::Cancel
                    ) {
                        tokio::spawn(async move {
                            let _ = dialog.handle(&mut tx).await;
                        });
                    } else {
                        let _ = tx.reply(StatusCode::MethodNotAllowed).await;
                    }
                    continue;
                }
                if tx.original.method == Method::Options {
                    let _ = tx.reply(StatusCode::OK).await;
                    continue;
                }
                if tx.original.method != Method::Invite {
                    let _ = tx.reply(StatusCode::NotFound).await;
                    continue;
                }
                let user = tx.original.uri.user().unwrap_or_default();
                let to = tx
                    .original
                    .to_header()
                    .ok()
                    .and_then(|h| h.uri().ok())
                    .and_then(|u| u.user().map(str::to_owned))
                    .unwrap_or_default();
                let tls = tx
                    .connection
                    .as_ref()
                    .is_some_and(|c| c.transport() == rsipstack::sip::Transport::Tls);
                let matches: Vec<_> = service
                    .routes
                    .lock()
                    .unwrap()
                    .values()
                    .filter(|(l, _)| {
                        (l.transport == "tls") == tls
                            && l.peers
                                .iter()
                                .any(|p| p.parse::<IpNet>().is_ok_and(|n| n.contains(&addr.ip())))
                    })
                    .filter_map(|(line, _)| Some((line.route(user, &to)?, line.clone())))
                    .collect();
                let [(route, line)] = matches.as_slice() else {
                    let _ = tx.reply(StatusCode::NotFound).await;
                    continue;
                };
                let offer = String::from_utf8_lossy(&tx.original.body).into_owned();
                let Ok(format) = check_rtp(&service.media, &offer, line.codec, line.secure) else {
                    event(json!({"event":"rejected","line":route,"status":488}));
                    let _ = tx.reply(StatusCode::NotAcceptableHere).await;
                    continue;
                };
                let from = tx
                    .original
                    .from_header()
                    .ok()
                    .and_then(|h| h.uri().ok())
                    .and_then(|u| u.user().map(str::to_owned))
                    .unwrap_or_default();
                let Ok(mut dialog) = service.layer.get_or_create_server_invite(
                    &tx,
                    service.states.clone(),
                    None,
                    service.contact(line).ok(),
                ) else {
                    continue;
                };
                let id = rsipstack::transaction::random_text(32);
                calls.lock().unwrap().insert(
                    id.clone(),
                    Session {
                        dialog: Some(dialog.clone()),
                        offer: Some(offer),
                        secure: line.secure,
                        carrier_first: true,
                        ..Default::default()
                    },
                );
                tokio::spawn(async move {
                    let _ = dialog.handle(&mut tx).await;
                });
                event(
                    json!({"event":"incoming","call":id,"line":route,"from":from,"codec":format.codec}),
                );
            }
        });
        Ok(carrier)
    }

    pub fn remove(&self, id: &str) {
        if let Some((_, cancel)) = self.routes.lock().unwrap().remove(id) {
            cancel.cancel();
        }
    }

    pub fn provision(&self, line: Line) -> Result<()> {
        // A new DID or ring policy must not replace an active registrar binding.
        if let Some((active, _)) = self.routes.lock().unwrap().get_mut(&line.id)
            && !line.rebind
            && active.register == line.register
            && active.username == line.username
            && active.password == line.password
            && active.server == line.server
            && active.transport == line.transport
        {
            *active = line;
            return Ok(());
        }
        self.remove(&line.id);
        let stop = CancellationToken::new();
        if line.register {
            let target = line.uri("")?;
            let mut reg = Registration::new(self.layer.endpoint.clone(), line.credential());
            reg.contact = Some(rsipstack::sip::typed::Contact {
                display_name: None,
                uri: self.contact(&line)?,
                params: vec![],
            });
            let key = line.id.clone();
            let cancel = stop.clone();
            tokio::spawn(async move {
                loop {
                    let res = tokio::select! {
                        _=cancel.cancelled()=>break,
                        result=reg.register(target.clone(),None)=>result
                    };
                    let status = res.ok().map(|r| r.status_code.code());
                    let ok = status == Some(200);
                    event(json!({"event":"registration","line":key,"ok":ok,"status":status}));
                    let delay = if ok {
                        refresh_interval(reg.expires())
                    } else {
                        Duration::from_secs(30)
                    };
                    tokio::select! {_=cancel.cancelled()=>break,_=tokio::time::sleep(delay)=>{}}
                }
            });
        }
        self.routes
            .lock()
            .unwrap()
            .insert(line.id.clone(), (line, stop));
        Ok(())
    }

    pub async fn dial(
        self: &Arc<Self>,
        id: String,
        calls: Sessions,
        line: Line,
        number: String,
        leg: Arc<media::Leg>,
    ) -> Result<()> {
        let opt = InviteOption {
            callee: line.uri(&number)?,
            caller: line.uri(&line.number)?,
            credential: line.credential(),
            contact: self.contact(&line)?,
            offer: Some(leg.sdp.as_bytes().to_vec()),
            ..Default::default()
        };
        let (dialog, run) = self.layer.do_invite_future(opt, self.states.clone())?;
        calls
            .lock()
            .unwrap()
            .get_mut(&id)
            .context("cancelled")?
            .dialog = Some(dialog.clone());
        let (_, reply) = run.await?;
        let reply = reply.context("no response")?;
        if !calls.lock().unwrap().contains_key(&id) {
            let _ = dialog.hangup().await;
            return Ok(());
        }
        let status = reply.status_code.code();
        if !(200..300).contains(&status) {
            let detail = if line.provider == "telnyx" {
                reply
                    .wire_reason
                    .as_deref()
                    .and_then(diagnosis)
                    .or_else(|| reply.reason_phrase().and_then(diagnosis))
            } else {
                None
            };
            complete(
                &calls,
                &id,
                false,
                json!({"event":"failed","call":id,"status":status,"detail":detail}),
            );
            return Ok(());
        }
        calls
            .lock()
            .unwrap()
            .get_mut(&id)
            .context("cancelled")?
            .dialing = false;
        let sdp = std::str::from_utf8(&reply.body)?;
        let Ok(format) = check_rtp(&self.media, sdp, line.codec, line.secure) else {
            complete(
                &calls,
                &id,
                true,
                json!({"event":"failed","call":id,"mediaError":true}),
            );
            return Ok(());
        };
        ensure!(
            !media::formats(&leg.sdp, &[format.codec])?.is_empty(),
            "unoffered"
        );
        let _ = leg.answer.set(format);
        leg.peer
            .set_remote_description(rustrtc::SessionDescription::parse(
                rustrtc::SdpType::Answer,
                sdp,
            )?)
            .await?;
        let web = calls
            .lock()
            .unwrap()
            .get(&id)
            .and_then(|s| s.web.clone())
            .context("cancelled")?;
        if web.selected().codec != format.codec {
            // Keep the carrier dialog, replace only the browser audio transport.
            let mut sessions = calls.lock().unwrap();
            let session = sessions.get_mut(&id).context("cancelled")?;
            session.web = session.other.take();
            session.carrier_first = true;
            event(json!({"event":"retune","call":id,"codec":format.codec}));
        } else {
            media::ready(&web, &leg).await?;
            let tones = media::bridge(&web, &leg)?;
            event(json!({"event":"connected","call":id,"tones":tones,"codec":format.codec}));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telnyx_contact_uses_the_account_and_inbound_routing_uses_the_number() -> Result<()> {
        let mut line: Line = serde_json::from_value(json!({
            "id": "connection", "server": "sip.telnyx.com", "transport": "tls",
            "number": "+12025550100", "provider": "telnyx", "username": "WorkspaceUser",
            "password": "", "register": false, "secure": true, "peers": [],
            "routes": [{"id":"sales", "number":"+12025550100"}, {"id":"team", "number":"+12025550101"}]
        }))?;
        assert_eq!(
            line.contact("192.0.2.1:5060".parse()?, Some(5062))?
                .to_string(),
            "sip:WorkspaceUser@192.0.2.1:5062;transport=TLS"
        );
        line.register = true;
        assert_eq!(
            line.route("WorkspaceUser", "2025550101").as_deref(),
            Some("team")
        );
        assert_eq!(line.route("12025550100", "").as_deref(), Some("sales"));
        assert_eq!(line.route("WorkspaceUser", ""), None);
        assert_eq!(line.route("WorkspaceUser", "2025550199"), None);
        Ok(())
    }

    #[test]
    fn audio_and_events_must_match_the_negotiated_line() {
        let networks = ["192.0.2.0/24".parse().unwrap()];
        let offer = "c=IN IP4 192.0.2.10\r\nm=audio 10000 RTP/AVP 8 106\r\na=rtpmap:106 telephone-event/8000\r\n";
        assert!(check_rtp(&networks, offer, Some(Codec::Pcma), false).is_ok());
        assert!(check_rtp(&networks, offer, Some(Codec::Pcmu), false).is_err());
        assert!(
            check_rtp(
                &networks,
                &offer.replace("RTP/AVP", "RTP/SAVP"),
                Some(Codec::Pcma),
                false
            )
            .is_err()
        );
        assert!(
            check_rtp(
                &networks,
                &offer.replace("10000", "70000"),
                Some(Codec::Pcma),
                false
            )
            .is_err()
        );
        assert_eq!(diagnosis("Forbidden (D60)"), Some("D60"));
        assert!(matches_number("+12025550100", "2025550100"));
        assert!(!matches_number("+12025550100", "5550100"));
        assert!(
            check_rtp(
                &networks,
                &format!("{offer}m=video 10002 RTP/AVP 96"),
                Some(Codec::Pcma),
                false
            )
            .is_err()
        );
    }

    #[test]
    fn reject_missing_or_unapproved_media_routes() {
        let networks = ["192.0.2.0/24".parse().unwrap()];
        let audio = "m=audio 10000 RTP/AVP 0\r\n";
        for route in [
            "",
            "c=IN IP4 198.51.100.12",
            "c=IN IP4 192.0.2.1\r\na=rtcp:10001 IN IP4 198.51.100.12",
            "c=IN IP4 192.0.2.1\r\na=ice-ufrag:example",
        ] {
            assert!(check_rtp(&networks, &format!("{audio}{route}"), None, false).is_err());
        }
    }
}
