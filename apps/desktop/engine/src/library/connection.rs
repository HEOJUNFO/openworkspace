//! One peer connection of the library, and its sections.

use super::{
    audio::Hold,
    levels::{self, Levels},
    track::{Captured, Received},
};
use libwebrtc::{
    MediaType,
    media_stream_track::MediaStreamTrack,
    peer_connection::{
        AnswerOptions, OfferOptions, PeerConnection, PeerConnectionState, SignalingState,
    },
    peer_connection_factory::{
        ContinualGatheringPolicy, IceServer as Server, IceTransportsType, PeerConnectionFactory,
        RtcConfiguration,
    },
    rtp_parameters::{Priority as Rank, RtpEncodingParameters},
    rtp_transceiver::{RtpTransceiver, RtpTransceiverDirection, RtpTransceiverInit},
    session_description::{SdpType, SessionDescription},
    stats::{QualityLimitationReason, RtcStats},
};
use ows_calls::{
    contract::IceServer,
    engine::{
        Connection, Described, Failure, Later, Limit, ReceivedStatistics, Sending, SentStatistics,
        State, Statistics, Tell, Track, Transceiver,
    },
    rtp::{Encoding, Kind, Priority},
};
use std::{
    any::Any,
    collections::HashMap,
    sync::{Arc, Mutex},
};

pub fn failed(error: impl std::fmt::Display) -> Failure {
    Failure::Other(error.to_string())
}

pub struct Line {
    peer: PeerConnection,
    /// This side's description. The library answers none of its own while an offer waits.
    local: Mutex<Option<String>>,
    levels: Arc<Levels>,
    /// The speaker, for as long as there is a connection.
    hold: Mutex<Option<Hold>>,
}

pub fn configuration(servers: &[IceServer], relay_only: bool) -> RtcConfiguration {
    let mut configuration = RtcConfiguration::default();
    let servers = servers.iter().map(|server| Server {
        urls: server.urls.clone(),
        username: server.username.clone().unwrap_or_default(),
        password: server.credential.clone().unwrap_or_default(),
    });
    configuration.ice_servers = servers.collect();
    // Another network is looked for by itself, before anybody asks for a restart.
    configuration.continual_gathering_policy = ContinualGatheringPolicy::GatherContinually;
    if relay_only {
        configuration.ice_transport_type = IceTransportsType::Relay;
    }
    configuration
}

impl Line {
    pub fn new(
        factory: &PeerConnectionFactory,
        hold: Hold,
        servers: &[IceServer],
        relay_only: bool,
        told: Tell<State>,
    ) -> Result<Self, Failure> {
        let configuration = configuration(servers, relay_only);
        let peer = factory
            .create_peer_connection(configuration)
            .map_err(failed)?;
        peer.on_connection_state_change(Some(Box::new(move |state| {
            told(match state {
                PeerConnectionState::New => State::New,
                PeerConnectionState::Connecting => State::Connecting,
                PeerConnectionState::Connected => State::Connected,
                PeerConnectionState::Disconnected => State::Disconnected,
                PeerConnectionState::Failed => State::Failed,
                PeerConnectionState::Closed => State::Closed,
            });
        })));
        Ok(Self {
            levels: levels::follow(peer.clone()),
            peer,
            local: Mutex::default(),
            hold: Mutex::new(Some(hold)),
        })
    }

    fn describe(&self, description: Described) -> Result<SessionDescription, Failure> {
        let (sdp, kind) = match &description {
            Described::Offer(sdp) => (sdp.as_str(), SdpType::Offer),
            Described::Answer(sdp) => (sdp.as_str(), SdpType::Answer),
            Described::Rollback => ("", SdpType::Rollback),
        };
        SessionDescription::parse(sdp, kind).map_err(failed)
    }

    fn section(&self, transceiver: RtpTransceiver) -> Arc<dyn Transceiver> {
        Arc::new(Section {
            transceiver,
            levels: self.levels.clone(),
        })
    }
}

impl Drop for Line {
    fn drop(&mut self) {
        self.close();
    }
}

impl Connection for Line {
    fn offer(&self, restart: bool) -> Later<String> {
        let peer = self.peer.clone();
        Box::pin(async move {
            let options = OfferOptions {
                ice_restart: restart,
                ..OfferOptions::default()
            };
            let offer = peer.create_offer(options).await.map_err(failed)?;
            Ok(offer.to_string())
        })
    }

    fn answer(&self) -> Later<String> {
        let peer = self.peer.clone();
        Box::pin(async move {
            let answer = peer.create_answer(AnswerOptions::default()).await;
            Ok(answer.map_err(failed)?.to_string())
        })
    }

    fn set_local(&self, description: Described) -> Later<()> {
        let described = self.describe(description.clone());
        let peer = self.peer.clone();
        // It is known before the library answers: what it is asked next may already read it.
        *self.local.lock().unwrap() = match description {
            Described::Offer(sdp) | Described::Answer(sdp) => Some(sdp),
            Described::Rollback => peer.current_local_description().map(|it| it.to_string()),
        };
        Box::pin(async move { peer.set_local_description(described?).await.map_err(failed) })
    }

    fn set_remote(&self, description: Described) -> Later<()> {
        let (described, peer) = (self.describe(description), self.peer.clone());
        Box::pin(async move {
            peer.set_remote_description(described?)
                .await
                .map_err(failed)
        })
    }

    fn local(&self) -> Option<String> {
        self.local.lock().unwrap().clone()
    }

    fn waits_for_answer(&self) -> bool {
        self.peer.signaling_state() == SignalingState::HaveLocalOffer
    }

    fn add(
        &self,
        what: Sending,
        sends: bool,
        stream: &str,
        encodings: &[Encoding],
    ) -> Result<Arc<dyn Transceiver>, Failure> {
        let init = RtpTransceiverInit {
            direction: if sends {
                RtpTransceiverDirection::SendOnly
            } else {
                RtpTransceiverDirection::RecvOnly
            },
            stream_ids: match stream {
                "" => vec![],
                stream => vec![stream.to_owned()],
            },
            send_encodings: encodings.iter().map(native).collect(),
        };
        let transceiver = match what {
            Sending::Any(kind) => self.peer.add_transceiver_for_media(media(kind), init),
            Sending::Track(track) => self.peer.add_transceiver(theirs(&*track)?, init),
        };
        Ok(self.section(transceiver.map_err(failed)?))
    }

    fn transceivers(&self) -> Vec<Arc<dyn Transceiver>> {
        let all = self.peer.transceivers().into_iter();
        all.map(|transceiver| self.section(transceiver)).collect()
    }

    fn remove(&self, transceiver: &dyn Transceiver) -> Result<(), Failure> {
        let mid = transceiver.mid();
        let own = self.peer.transceivers().into_iter();
        let own = own
            .filter(|own| own.mid().is_some())
            .find(|own| own.mid() == mid);
        let own = own.ok_or_else(|| failed("there is no such section"))?;
        self.peer.remove_track(own.sender()).map_err(failed)
    }

    fn configure(&self, servers: &[IceServer], relay_only: bool) -> Result<(), Failure> {
        let configuration = configuration(servers, relay_only);
        self.peer.set_configuration(configuration).map_err(failed)
    }

    fn statistics(&self) -> Later<Statistics> {
        let peer = self.peer.clone();
        Box::pin(async move { Ok(statistics(&peer.get_stats().await.map_err(failed)?)) })
    }

    fn close(&self) {
        let hold = self.hold.lock().unwrap().take();
        if hold.is_some() {
            self.peer.close();
        }
    }
}

fn media(kind: Kind) -> MediaType {
    match kind {
        Kind::Audio => MediaType::Audio,
        Kind::Video => MediaType::Video,
    }
}

/// The library's own track behind one of ours.
pub fn theirs(track: &dyn Track) -> Result<MediaStreamTrack, Failure> {
    let any = track as &dyn Any;
    any.downcast_ref::<Captured>()
        .map(Captured::theirs)
        .ok_or_else(|| failed("the track is not this library's"))
}

fn native(encoding: &Encoding) -> RtpEncodingParameters {
    let rank = encoding.network_priority.or(encoding.priority);
    RtpEncodingParameters {
        active: encoding.active.unwrap_or(true),
        max_bitrate: encoding.max_bitrate,
        max_framerate: encoding.max_framerate,
        priority: match rank {
            Some(Priority::High) => Rank::High,
            Some(Priority::Medium) => Rank::Medium,
            Some(Priority::VeryLow) => Rank::VeryLow,
            Some(Priority::Low) | None => Rank::Low,
        },
        rid: encoding.rid.clone().unwrap_or_default(),
        scale_resolution_down_by: encoding.scale_resolution_down_by,
        scalability_mode: encoding.scalability_mode.clone(),
        ..RtpEncodingParameters::default()
    }
}

struct Section {
    transceiver: RtpTransceiver,
    levels: Arc<Levels>,
}
impl Transceiver for Section {
    fn mid(&self) -> Option<String> {
        self.transceiver.mid()
    }
    fn stop(&self) {
        let _ = self.transceiver.stop();
    }
    fn replace(&self, track: Arc<dyn Track>) -> Result<(), Failure> {
        let track = theirs(&*track)?;
        self.transceiver
            .sender()
            .set_track(Some(track))
            .map_err(failed)
    }
    fn received(&self) -> Arc<dyn Track> {
        let track = self.transceiver.receiver().track();
        Arc::new(Received::new(track, self.levels.clone()))
    }
    fn encodings(&self) -> Vec<Encoding> {
        let now = self.transceiver.sender().parameters().encodings;
        now.into_iter()
            .map(|it| Encoding {
                rid: Some(it.rid).filter(|rid| !rid.is_empty()),
                active: Some(it.active),
                max_bitrate: it.max_bitrate,
                max_framerate: it.max_framerate,
                scale_resolution_down_by: it.scale_resolution_down_by,
                scalability_mode: it.scalability_mode,
                ..Encoding::default()
            })
            .collect()
    }
    fn set_encodings(&self, encodings: Vec<Encoding>) -> Result<(), Failure> {
        let sender = self.transceiver.sender();
        // Only what is asked for changes: the rest goes back as the library gave it.
        let mut parameters = sender.parameters();
        for now in &mut parameters.encodings {
            let wish = encodings
                .iter()
                .find(|wish| wish.rid.as_deref().unwrap_or_default() == now.rid);
            let Some(wish) = wish else { continue };
            now.active = wish.active.unwrap_or(true);
            now.max_bitrate = wish.max_bitrate;
            now.max_framerate = wish.max_framerate;
            now.scale_resolution_down_by = wish.scale_resolution_down_by;
        }
        sender.set_parameters(parameters).map_err(failed)
    }
    /// The crate has no way to say it.
    fn delay(&self, _milliseconds: u32) {}
}

fn statistics(rows: &[RtcStats]) -> Statistics {
    let mut all = Statistics::default();
    let mut captured = HashMap::new();
    let mut answers = HashMap::new();
    let mut pairs = HashMap::new();
    let mut chosen = None;
    for row in rows {
        match row {
            RtcStats::MediaSource(row) => {
                captured.insert(row.rtc.id.as_str(), u64::from(row.video.frames));
            }
            RtcStats::RemoteInboundRtp(row) => {
                let far = &row.remote_inbound;
                let times = far.round_trip_time_measurements;
                let answer = (row.rtc.id.clone(), times, far.total_round_trip_time);
                answers.insert(row.rtc.id.as_str(), answer);
            }
            RtcStats::CandidatePair(row) => {
                pairs.insert(row.rtc.id.as_str(), &row.candidate_pair);
            }
            RtcStats::Transport(row) => {
                chosen = Some(row.transport.selected_candidate_pair_id.as_str());
            }
            _ => {}
        }
    }
    let known = |value: f64| (value > 0.).then_some(value);
    if let Some(pair) = chosen.and_then(|id| pairs.get(id)) {
        all.available = known(pair.available_outgoing_bitrate);
        all.round_trip = known(pair.current_round_trip_time).map(|seconds| seconds * 1000.);
    }
    for row in rows {
        match row {
            RtcStats::OutboundRtp(row) => {
                all.at = row.rtc.timestamp as f64 / 1000.;
                let out = &row.outbound;
                all.sent.push(SentStatistics {
                    id: row.rtc.id.clone(),
                    mid: out.mid.clone(),
                    rid: Some(out.rid.clone()).filter(|rid| !rid.is_empty()),
                    packets: Some(row.sent.packets_sent),
                    waited: Some(out.total_packet_send_delay),
                    frames: Some(out.frames_encoded.into()),
                    captured: captured.get(out.media_source_id.as_str()).copied(),
                    limit: Some(match out.quality_limitation_reason {
                        QualityLimitationReason::None => Limit::None,
                        QualityLimitationReason::Cpu => Limit::Computer,
                        QualityLimitationReason::Bandwidth => Limit::Network,
                        QualityLimitationReason::Other => Limit::Other,
                    }),
                    answers: answers.get(out.remote_id.as_str()).cloned(),
                });
            }
            RtcStats::InboundRtp(row) => {
                all.at = row.rtc.timestamp as f64 / 1000.;
                let (sound, inbound) = (row.stream.kind == "audio", &row.inbound);
                all.received.push(ReceivedStatistics {
                    id: row.rtc.id.clone(),
                    track: inbound.track_identifier.clone(),
                    frames: Some(inbound.frames_decoded.into()),
                    freezes: Some(inbound.freeze_count.into()),
                    packets: Some(row.received.packets_received),
                    lost: Some(row.received.packets_lost),
                    decoding: Some(inbound.total_decode_time),
                    height: Some(inbound.frame_height),
                    level: sound.then_some(inbound.audio_level),
                });
            }
            _ => {}
        }
    }
    all
}
