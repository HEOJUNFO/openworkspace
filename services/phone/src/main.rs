//! Private, versioned line-delimited IPC over the supervisor's inherited pipes.
mod media;
mod sip;
use anyhow::{Context, Result, ensure};
use media::{Leg, Network};
use rsipstack::dialog::invite_dialog::InviteDialog;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::io::{self, AsyncBufReadExt};

#[derive(Default)]
struct Session {
    web: Option<Arc<Leg>>,
    other: Option<Arc<Leg>>,
    dialog: Option<InviteDialog>,
    offer: Option<String>,
    secure: bool,
    dialing: bool,
    // The first leg is retained when the other participant transfers.
    carrier_first: bool,
}

type Sessions = Arc<Mutex<HashMap<String, Session>>>;

fn event(value: Value) {
    println!("{value}");
}

fn finish(calls: &Sessions, key: &str, reason: &str, hangup: bool) {
    complete(calls, key, hangup, json!({"event":reason,"call":key}));
}

fn complete(calls: &Sessions, key: &str, hangup: bool, result: Value) {
    let Some(session) = calls.lock().unwrap().remove(key) else {
        return;
    };
    if let Some(peer) = session.web {
        peer.peer.close();
    }
    if let Some(peer) = session.other {
        peer.peer.close();
    }
    if hangup && let Some(dialog) = session.dialog {
        tokio::spawn(async move {
            let _ = dialog.hangup().await;
        });
    }
    event(result);
}

#[derive(Default)]
struct Engine {
    net: Network,
    sip: Option<Arc<sip::Carrier>>,
    calls: Sessions,
}

impl Engine {
    async fn command(&mut self, r: &Value) -> Result<Value> {
        let id = r["call"].as_str().unwrap_or_default().to_owned();
        let calls = self.calls.clone();
        let codec = match r["codec"].as_str() {
            None | Some("auto") => {
                if r["pcma"] == true {
                    media::Codec::Pcma
                } else {
                    media::Codec::Pcmu
                }
            }
            _ => serde_json::from_value(r["codec"].clone())?,
        };
        match r["op"].as_str().context("op")? {
            "init" => {
                ensure!(r["version"] == 2, "protocol");
                self.net.public_ip = r["publicIp"]
                    .as_str()
                    .map(str::parse::<IpAddr>)
                    .transpose()?;
                self.net.range = serde_json::from_value(r["ports"].clone())?;
                if let Some(addr) = r["bind"].as_str() {
                    let bind: SocketAddr = addr.parse()?;
                    let public =
                        SocketAddr::new(self.net.public_ip.unwrap_or(bind.ip()), bind.port());
                    self.sip = Some(
                        sip::Carrier::open(
                            bind,
                            public,
                            serde_json::from_value(r["tls"].clone())?,
                            serde_json::from_value::<Vec<String>>(r["sources"].clone())?
                                .iter()
                                .map(|s| s.parse())
                                .collect::<Result<_, _>>()?,
                            serde_json::from_value::<Vec<String>>(r["media"].clone())?
                                .iter()
                                .map(|s| s.parse())
                                .collect::<Result<_, _>>()?,
                            calls,
                        )
                        .await?,
                    );
                }
                return Ok(json!({"version":2,"sip":self.sip.is_some()}));
            }
            "probe" => {
                let sip = self.sip.clone().context("no carrier")?;
                let target = sip::target(
                    r["server"].as_str().context("server")?,
                    r["transport"].as_str().context("transport")?,
                    "",
                )?;
                let request = r["request"].clone();
                // Probing a slow provider must not delay active calls on the control pipe.
                tokio::spawn(async move {
                    let status = tokio::time::timeout(Duration::from_secs(4), sip.probe(target))
                        .await
                        .ok()
                        .and_then(Result::ok);
                    event(json!({"request":request,"data":{"status":status}}));
                });
                return Ok(Value::Null);
            }
            "publish" => self
                .sip
                .as_ref()
                .context("no carrier")?
                .provision(serde_json::from_value(r["line"].clone())?)?,
            "remove" => {
                if let Some(sip) = self.sip.as_ref() {
                    sip.remove(&id)
                }
            }
            "end" => finish(&calls, &id, "ended", true),
            "ring" => {
                let map = calls.lock().unwrap();
                let dialog = map
                    .get(&id)
                    .and_then(|v| v.dialog.as_ref())
                    .context("expired")?;
                dialog.ringing(None, None)?;
            }
            "hold" | "resume" | "transfer" => {
                let mut sessions = calls.lock().unwrap();
                let session = sessions.get_mut(&id).context("expired")?;
                let a = session.web.as_ref().context("first leg")?;
                let b = session.other.as_ref().context("second leg")?;
                if r["op"] == "resume" {
                    media::bridge(a, b)?;
                } else {
                    a.peer.clear_rtp_rewrite_bridge();
                    b.peer.clear_rtp_rewrite_bridge();
                    if r["op"] == "transfer" {
                        let keep_first = if session.dialog.is_some() {
                            session.carrier_first
                        } else {
                            r["keepFirst"] == true
                        };
                        let departed = if keep_first {
                            session.other.take()
                        } else {
                            let retained = session.other.take();
                            std::mem::replace(&mut session.web, retained)
                        };
                        if let Some(leg) = departed {
                            leg.peer.close();
                        }
                        session.carrier_first = session.dialog.is_some();
                    }
                }
            }
            "start" | "answer" | "retune" => {
                let sdp = r["sdp"].as_str().context("offer")?;
                ensure!(
                    sdp.contains("UDP/TLS/RTP/SAVPF")
                        && sdp.contains("a=fingerprint:")
                        && !sdp.contains("a=ice-lite"),
                    "browser offer"
                );
                let available = media::formats(sdp, media::AUTO)?;
                let codecs = if r["codec"] == "auto" {
                    media::AUTO
                        .iter()
                        .copied()
                        .filter(|c| available.iter().any(|f| f.codec == *c))
                        .collect::<Vec<_>>()
                } else {
                    vec![codec]
                };
                let web = media::negotiate(&self.net, true, &codecs[..1], false, Some(sdp)).await?;
                let response = json!({"sdp":web.sdp});
                let net = self.net.clone();
                if r["op"] == "start" {
                    ensure!(!calls.lock().unwrap().contains_key(&id), "duplicate");
                    calls.lock().unwrap().insert(
                        id.clone(),
                        Session {
                            web: Some(web.clone()),
                            dialing: !r["line"].is_null(),
                            ..Default::default()
                        },
                    );
                    if !r["line"].is_null() {
                        let sip = self.sip.clone().context("no carrier")?;
                        let line: sip::Line = serde_json::from_value(r["line"].clone())?;
                        let number = r["number"].as_str().context("number")?.to_owned();
                        tokio::spawn(async move {
                            let attempt = async {
                                web.peer
                                    .wait_for_rtp_transport_ready(Duration::from_secs(15))
                                    .await?;
                                let leg = media::negotiate(&net, false, &codecs, line.secure, None)
                                    .await?;
                                calls
                                    .lock()
                                    .unwrap()
                                    .get_mut(&id)
                                    .context("cancelled")?
                                    .other = Some(leg.clone());
                                sip.dial(id.clone(), calls.clone(), line, number, leg).await
                            };
                            if attempt.await.is_err() {
                                finish(&calls, &id, "failed", true);
                            }
                        });
                    }
                } else {
                    let (peer, offer, dialog, secure) = {
                        let mut sessions = calls.lock().unwrap();
                        let s = sessions.get_mut(&id).context("expired")?;
                        ensure!(s.other.is_none(), "claimed");
                        s.other = Some(web.clone());
                        (s.web.clone(), s.offer.take(), s.dialog.clone(), s.secure)
                    };
                    tokio::spawn(async move {
                        let join = async {
                            let other = if let Some(peer) = peer {
                                peer
                            } else {
                                let leg = media::negotiate(
                                    &net,
                                    false,
                                    &[codec],
                                    secure,
                                    Some(&offer.context("offer")?),
                                )
                                .await?;
                                web.peer
                                    .wait_for_rtp_transport_ready(Duration::from_secs(15))
                                    .await?;
                                calls.lock().unwrap().get_mut(&id).context("cancelled")?.web =
                                    Some(leg.clone());
                                dialog.context("dialog")?.accept(
                                    Some(vec![rsipstack::sip::Header::ContentType(
                                        "application/sdp".into(),
                                    )]),
                                    Some(leg.sdp.as_bytes().to_vec()),
                                )?;
                                leg
                            };
                            media::ready(&web, &other).await?;
                            media::bridge(&web, &other)
                        };
                        match join.await {
                            Err(_) => finish(&calls, &id, "failed", true),
                            Ok(tones) => {
                                event(json!({"event":"connected","call":id,"tones":tones}))
                            }
                        }
                    });
                }
                return Ok(response);
            }
            _ => anyhow::bail!("unknown command"),
        }
        Ok(json!({}))
    }
}

#[tokio::main(worker_threads = 2)]
async fn main() -> Result<()> {
    let mut lines = io::BufReader::new(io::stdin()).lines();
    let mut engine = Engine::default();
    while let Some(line) = lines.next_line().await? {
        let r: Value = serde_json::from_str(&line)?;
        match tokio::time::timeout(Duration::from_secs(8), engine.command(&r)).await {
            Ok(Ok(Value::Null)) => (),
            Ok(Ok(data)) => event(json!({"request":r["request"],"data":data})),
            _ => event(json!({"request":r["request"],"error":"phone_unavailable"})),
        }
    }
    Ok(())
}
