//! What is told while the call runs and kept nowhere: who speaks, captions, reactions, and what agents do.

use super::{Rising, Room, Voice};
use gpui::Context;
use ows_api::meet::{
    CaptionsList, CaptionsListInput, CaptionsSet, CaptionsSetInput, ReactionSend,
    ReactionSendInput, ReactionSet, ReactionSetInput, ReactionSummary, ReactionSummaryInput,
};
use ows_calls::{
    contract::{Caption, LiveMessage, Reaction, Source, Translation},
    local::Held,
};
use ows_ui::{Calls as _, Words};
use std::{
    collections::BTreeSet,
    time::{Duration, Instant},
};

const REACTIONS: usize = 12;
const LANES: usize = 3;
/// From this level on somebody speaks, and for this long after it they still do.
const LOUD: f32 = 0.03;
const HOLDS: Duration = Duration::from_millis(900);
/// Who speaks this long takes the large place of the speaker layout. A cough does not.
const LEADS: Duration = Duration::from_millis(800);

impl Room {
    /// Who speaks, by how loud their microphones are. Answers whether that changed.
    pub(super) fn listen(&mut self, now: Instant) -> bool {
        let mut levels: Vec<_> = self
            .media
            .remote
            .iter()
            .filter_map(|it| {
                let speaks = it.producer.source == Source::Microphone && !it.producer.paused;
                let track = it.track.as_ref().filter(|_| speaks)?;
                Some((it.producer.participant.clone(), track.level()))
            })
            .collect();
        if self.own.microphone == Held::On
            && let Some(track) = self.own.tracks.get(&Source::Microphone)
        {
            levels.push((self.you().to_owned(), track.level()));
        }
        for (who, _) in levels.into_iter().filter(|(_, level)| *level > LOUD) {
            let voice = self.voices.entry(who);
            voice
                .or_insert(Voice {
                    since: now,
                    last: now,
                })
                .last = now;
        }
        self.voices.retain(|_, voice| now - voice.last < HOLDS);
        let speaking: BTreeSet<_> = self.voices.keys().cloned().collect();
        let you = self.you().to_owned();
        let stays = self
            .leading
            .as_ref()
            .is_some_and(|who| speaking.contains(who));
        let next = self
            .voices
            .iter()
            .filter(|(who, voice)| **who != you && now - voice.since >= LEADS);
        let next = next
            .min_by_key(|(_, voice)| voice.since)
            .map(|(who, _)| who.clone());
        let mut changed = false;
        // Nobody speaking leaves the last one where they are.
        if !stays && next.is_some() && next != self.leading {
            self.leading = next;
            changed = true;
        }
        if speaking != self.speaking {
            self.speaking = speaking;
            changed = true;
        }
        changed
    }

    pub(super) fn hear(&mut self, messages: Vec<LiveMessage>) {
        for message in messages {
            match message {
                LiveMessage::Caption { caption } if self.captions_on => {
                    self.captions.add(caption, self.began.elapsed());
                }
                LiveMessage::AgentState { participant, state } => {
                    self.agents.insert(participant, state);
                }
                LiveMessage::Reaction { reaction } => self.rise(reaction),
                LiveMessage::Reactions { enabled } => self.reactions_on = enabled,
                _ => {}
            }
        }
    }

    pub fn toggle_captions(&mut self, cx: &mut Context<Self>) {
        let Some(call) = self.id().map(str::to_owned) else {
            return;
        };
        self.captions_busy = true;
        let input = CaptionsSetInput {
            call,
            on: !self.captions_on,
        };
        cx.call::<CaptionsSet>(input, |room, answer, cx| {
            room.captions_busy = false;
            match answer {
                Ok(answer) => {
                    room.captions_on = answer.on;
                    if !answer.on {
                        room.captions.clear();
                    }
                }
                Err(error) => {
                    let text = cx.problem(&error);
                    let settled = ["not_configured", "not_enabled", "unsupported", "forbidden"];
                    if settled.contains(&error.code()) {
                        room.captions_why = Some(text.clone());
                    }
                    room.problem = Some(text);
                }
            }
        });
        cx.notify();
    }

    /// Fetches what the live channel may have missed.
    pub(super) fn sync_captions(&mut self, cx: &mut Context<Self>) {
        self.synced_at = Some(Instant::now());
        let Some(call) = self.id().map(str::to_owned) else {
            return;
        };
        let input = CaptionsListInput {
            call,
            after: Some(self.caption_position),
            limit: None,
        };
        cx.call::<CaptionsList>(input, |room, answer, _| {
            let (Ok(answer), true) = (answer, room.captions_on) else {
                return;
            };
            for said in answer.captions {
                let caption = Caption {
                    id: said.id,
                    participant: said.participant,
                    by_agent: said.by_agent.unwrap_or_default(),
                    text: said.text,
                    whole: said.r#final,
                    translation: said.translation.map(|it| Translation {
                        language: it.language,
                        text: it.text,
                    }),
                    start_at: said.start_at,
                    end_at: said.end_at,
                };
                room.captions.add(caption, room.began.elapsed());
            }
            room.caption_position = room.caption_position.max(answer.position);
        });
    }

    fn rise(&mut self, reaction: Reaction) {
        if self.seen.contains(&reaction.id) {
            return;
        }
        self.seen.push(reaction.id.clone());
        if self.seen.len() > 200 {
            self.seen.remove(0);
        }
        // The lane that was free for the longest.
        let last = |lane: &usize| {
            let all = self.reactions.iter().filter(|it| it.lane == *lane);
            all.map(|it| it.sent).max()
        };
        let lane = (0..LANES).min_by_key(last).unwrap_or(0);
        self.reactions.push(Rising {
            reaction,
            sent: Instant::now(),
            lane,
        });
        if self.reactions.len() > REACTIONS {
            self.reactions.remove(0);
        }
    }

    pub(super) fn sync_reactions(&mut self, cx: &mut Context<Self>) {
        let Some(call) = self.id().map(str::to_owned) else {
            return;
        };
        let input = ReactionSummaryInput {
            call,
            window_seconds: Some(15),
        };
        cx.call::<ReactionSummary>(input, |room, answer, _| {
            if let Ok(answer) = answer {
                room.reactions_on = answer.enabled;
            }
        });
    }

    pub fn react(&mut self, emoji: &str, cx: &mut Context<Self>) {
        let Some(call) = self.id().map(str::to_owned) else {
            return;
        };
        let input = ReactionSendInput {
            call,
            emoji: emoji.to_owned(),
        };
        cx.call::<ReactionSend>(input, |room, answer, cx| match answer {
            Ok(answer) => room.rise(Reaction {
                id: answer.reaction.id,
                emoji: answer.reaction.emoji,
                at: answer.reaction.at,
                sender_name: answer.reaction.sender_name,
            }),
            Err(error) => {
                room.problem = Some(cx.problem(&error));
                room.sync_reactions(cx);
            }
        });
    }

    pub fn let_react(&mut self, enabled: bool, cx: &mut Context<Self>) {
        let Some(call) = self.id().map(str::to_owned) else {
            return;
        };
        cx.call::<ReactionSet>(
            ReactionSetInput { call, enabled },
            |room, answer, cx| match answer {
                Ok(answer) => room.reactions_on = answer.enabled,
                Err(error) => room.problem = Some(cx.problem(&error)),
            },
        );
    }
}
