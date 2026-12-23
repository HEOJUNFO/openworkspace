//! One audio transceiver per leg. Bridge only matching encodings and map payload IDs per leg.
use anyhow::{Context, Result, ensure};
use rustrtc::{
    AudioCapability, MediaCapabilities, MediaKind, PeerConnection, RtcConfiguration,
    RtpRewriteBridgeParams, SdpType, SessionDescription, TransceiverDirection,
};
use std::{
    net::IpAddr,
    sync::{Arc, OnceLock},
    time::Duration,
};

#[derive(Clone, Default)]
pub struct Network {
    pub public_ip: Option<IpAddr>,
    pub range: Option<(u16, u16)>,
}

pub struct Leg {
    pub peer: PeerConnection,
    pub sdp: String,
    pub format: Format,
    pub answer: OnceLock<Format>,
    ssrc: u32,
}

impl Drop for Leg {
    fn drop(&mut self) {
        self.peer.close();
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Codec {
    Pcmu,
    Pcma,
    G722,
    Opus,
}

pub const AUTO: &[Codec] = &[Codec::Pcmu, Codec::Pcma, Codec::G722, Codec::Opus];

impl Codec {
    fn capability(self) -> AudioCapability {
        match self {
            Self::Pcmu => AudioCapability::pcmu(),
            Self::Pcma => AudioCapability::pcma(),
            Self::G722 => AudioCapability::g722(),
            Self::Opus => AudioCapability::opus(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Format {
    pub codec: Codec,
    pt: u8,
    dtmf: Option<u8>,
}

impl Leg {
    pub fn selected(&self) -> Format {
        *self.answer.get().unwrap_or(&self.format)
    }
}

// Honor the peer's order, static RTP assignments and dynamic Opus payloads.
pub fn formats(sdp: &str, allowed: &[Codec]) -> Result<Vec<Format>> {
    let mut sections = sdp.lines().filter(|s| s.starts_with("m="));
    let parts: Vec<_> = sections
        .next()
        .context("audio")?
        .split_whitespace()
        .collect();
    ensure!(
        sections.next().is_none() && parts.len() >= 4 && parts[0] == "m=audio",
        "audio only"
    );
    ensure!(parts[1].parse::<u16>()? > 0, "invalid audio port");
    let mut audio = vec![];
    let mut dtmf = None;
    for item in &parts[3..] {
        let pt = item.parse::<u8>()?;
        ensure!(pt < 128, "payload");
        let prefix = format!("a=rtpmap:{pt} ");
        let name = sdp
            .lines()
            .find_map(|s| s.strip_prefix(&prefix))
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let codec = match (pt, name.as_str()) {
            (0, "" | "pcmu/8000" | "pcmu/8000/1") => Codec::Pcmu,
            (8, "" | "pcma/8000" | "pcma/8000/1") => Codec::Pcma,
            (9, "" | "g722/8000" | "g722/8000/1") => Codec::G722,
            (96..=127, "opus/48000/2") => Codec::Opus,
            (96..=127, "telephone-event/8000") => {
                dtmf = Some(pt);
                continue;
            }
            _ => continue,
        };
        if allowed.contains(&codec) {
            audio.push(Format {
                codec,
                pt,
                dtmf: None,
            });
        }
    }
    ensure!(!audio.is_empty(), "no common codec");
    for fmt in &mut audio {
        fmt.dtmf = dtmf;
    }
    Ok(audio)
}

pub async fn negotiate(
    net: &Network,
    browser: bool,
    codecs: &[Codec],
    secure: bool,
    remote: Option<&str>,
) -> Result<Arc<Leg>> {
    let mut config = if browser {
        RtcConfiguration::webrtc()
    } else {
        RtcConfiguration::sip()
    };
    if secure {
        config.keying = rustrtc::config::Keying::Sdes;
    }
    config.enable_upnp = false;
    // A loopback carrier address cannot replace the host ICE candidate seen by browsers.
    if let Some(ip) = net.public_ip.filter(|ip| !browser || !ip.is_loopback()) {
        if ip.is_loopback() {
            config.bind_ips = vec![ip];
        } else {
            config.external_ips = vec![ip];
        }
    }
    if let Some((lo, hi)) = net.range {
        config.rtp_start_port = Some(lo);
        config.rtp_end_port = Some(hi);
    }
    let mut audio: Vec<_> = codecs.iter().map(|c| c.capability()).collect();
    let mut dtmf = AudioCapability::telephone_event();
    if let Some(sdp) = remote {
        let fmt = formats(sdp, codecs)?[0];
        let mut codec = fmt.codec.capability();
        codec.payload_type = fmt.pt;
        audio = vec![codec];
        if let Some(pt) = fmt.dtmf {
            dtmf.payload_type = pt;
            audio.push(dtmf);
        }
    } else {
        audio.push(dtmf);
    }
    config.media_capabilities = Some(MediaCapabilities {
        audio,
        video: vec![],
        application: None,
        image: vec![],
    });
    let peer = PeerConnection::new(config);
    let t = peer.add_transceiver(MediaKind::Audio, TransceiverDirection::SendRecv);
    let local = if let Some(sdp) = remote {
        peer.set_remote_description(SessionDescription::parse(SdpType::Offer, sdp)?)
            .await?;
        peer.create_answer().await?
    } else {
        peer.create_offer().await?
    };
    peer.set_local_description(local)?;
    peer.wait_for_gathering_complete().await;
    let sdp = peer
        .local_description()
        .context("no local offer")?
        .to_sdp_string();
    let format = formats(&sdp, codecs)?[0];
    if secure {
        ensure!(
            sdp.contains(" RTP/SAVP ") && sdp.contains("a=crypto:"),
            "SDES required"
        );
    }
    let ssrc = t.sender_ssrc().unwrap_or_else(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos()
            + 1
    });
    Ok(Arc::new(Leg {
        peer,
        sdp,
        format,
        answer: OnceLock::new(),
        ssrc,
    }))
}

pub async fn ready(a: &Leg, b: &Leg) -> Result<()> {
    let wait = Duration::from_secs(15);
    tokio::try_join!(
        a.peer.wait_for_rtp_transport_ready(wait),
        b.peer.wait_for_rtp_transport_ready(wait)
    )?;
    Ok(())
}

pub fn bridge(a: &Leg, b: &Leg) -> Result<bool> {
    ensure!(a.selected().codec == b.selected().codec, "codec mismatch");
    let forward = |src: &Leg, dst: &Leg| {
        src.peer.bridge_rtp_with_rewrite_to(
            &dst.peer,
            RtpRewriteBridgeParams {
                out_ssrc: dst.ssrc,
                payload_type: Some(dst.selected().pt),
                dtmf_payload_type: src.selected().dtmf.zip(dst.selected().dtmf),
                strip_extensions: true,
            },
        )
    };
    forward(a, b)?;
    forward(b, a)?;
    Ok(a.selected().dtmf.is_some() && b.selected().dtmf.is_some())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustrtc::{
        media::{MediaSample, MediaStreamTrack},
        rtp::RtpPacket,
    };

    #[test]
    fn match_dynamic_opus_and_static_g722() -> Result<()> {
        let offer = "m=audio 5000 RTP/AVP 108 9 8 99\r\na=rtpmap:108 opus/48000/2\r\na=rtpmap:99 telephone-event/8000\r\n";
        let offered = formats(offer, AUTO)?;
        assert_eq!(offered[0].codec, Codec::Opus);
        assert_eq!(offered[0].pt, 108);
        assert_eq!(offered[0].dtmf, Some(99));
        assert_eq!(offered[1].codec, Codec::G722);
        assert!(formats(offer, &[Codec::Pcmu]).is_err());
        Ok(())
    }

    #[tokio::test]
    async fn loopback_sdes_negotiates_and_receives_audio() -> Result<()> {
        let net = Network {
            public_ip: Some("127.0.0.1".parse()?),
            range: None,
        };
        let a = negotiate(&net, false, AUTO, true, None).await?;
        let b = negotiate(&net, false, &[Codec::Pcma], true, Some(&a.sdp)).await?;
        assert_eq!(b.format.codec, Codec::Pcma);
        a.peer
            .set_remote_description(SessionDescription::parse(SdpType::Answer, &b.sdp)?)
            .await?;
        ready(&a, &b).await?;
        for sequence in 1..=5 {
            let packet = RtpPacket::parse(&[
                128, 8, 0, sequence, 0, 0, 0, sequence, 1, 2, 3, 4, 0x55, 0x66,
            ])?;
            a.peer.send_raw_rtp(packet).await?;
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let receiver = b.peer.get_transceivers()[0]
            .receiver()
            .context("no receiver")?;
        let sample =
            tokio::time::timeout(Duration::from_secs(2), receiver.track().recv()).await??;
        let MediaSample::Audio(frame) = sample else {
            anyhow::bail!("missing audio")
        };
        assert_eq!(frame.payload_type, Some(8));
        Ok(())
    }
}
