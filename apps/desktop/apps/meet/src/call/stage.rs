//! The stage of a call: a tile for each person and each screen, as a grid or with one of them large, and over it the
//! captions and the reactions (docs/ui/meet.md, "The stage and the bar").

use super::{
    look::dark,
    picture::{Manner, Picture},
    room::{RISES, Rising, Room},
    tiles::{self, GAP},
};
use gpui::{
    Animation, AnimationExt, AnyElement, App, Context, Div, Entity, FontWeight, Render, Role,
    SharedString, Size, Window, canvas, div, prelude::*, px, size,
};
use ows_api::rtc::call_get::Participant;
use ows_calls::{contract::Source, engine::Track, session::Problem};
use ows_ui::{
    Named, Words,
    palette::Paint,
    parts::{column, row, symbol},
    people,
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
};

/// The strip beside a large tile, or under it where the stage is narrow.
const STRIP: f32 = 0.25;
const NARROW: f32 = 560.;
const FLOATING: (f32, f32) = (234., 132.);

/// How a shared screen stands in its tile.
const PAGE: Manner = Manner {
    mirrored: false,
    whole: true,
    corner: 8.,
};

/// Whose tile, and what it shows.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Tile {
    Person(String),
    /// A shared screen, by whose it is.
    Screen(String),
}

pub struct Stage {
    room: Entity<Room>,
    /// The person wants whoever speaks large, in place of everyone at the same size.
    pub speaker: bool,
    /// Whoever the person made large themselves.
    pinned: Option<String>,
    pictures: HashMap<Tile, (String, Entity<Picture>)>,
    size: Size<f32>,
}

impl Stage {
    pub fn new(room: Entity<Room>, cx: &mut Context<Self>) -> Self {
        cx.observe(&room, |_, _, cx| cx.notify()).detach();
        Self {
            room,
            speaker: false,
            pinned: None,
            pictures: HashMap::new(),
            size: size(960., 600.),
        }
    }

    /// Keeps a picture for each track there is now, and drops those of the others: whoever stops watching a track no
    /// longer has it decoded.
    fn keep(&mut self, cx: &mut Context<Self>) {
        let room = self.room.read(cx);
        let mut wanted: Vec<(Tile, Arc<dyn Track>, Manner)> = vec![];
        let camera = |mirrored| Manner {
            mirrored,
            whole: false,
            corner: 24.,
        };
        for remote in &room.media.remote {
            let (Some(track), who) = (&remote.track, remote.producer.participant.clone()) else {
                continue;
            };
            match remote.producer.source {
                Source::Camera if !remote.producer.paused => {
                    wanted.push((Tile::Person(who), track.clone(), camera(false)));
                }
                Source::Screen => wanted.push((Tile::Screen(who), track.clone(), PAGE)),
                _ => {}
            }
        }
        if room.own.camera == ows_calls::local::Held::On
            && let Some(track) = room.own.tracks.get(&Source::Camera)
        {
            let you = Tile::Person(room.you().to_owned());
            wanted.push((you, track.clone(), camera(true)));
        }
        if let Some(track) = room.own.tracks.get(&Source::Screen) {
            let you = Tile::Screen(room.you().to_owned());
            wanted.push((you, track.clone(), PAGE));
        }
        self.pictures
            .retain(|tile, _| wanted.iter().any(|(known, ..)| known == tile));
        for (tile, track, manner) in wanted {
            let id = track.id();
            if self
                .pictures
                .get(&tile)
                .is_none_or(|(known, _)| *known != id)
            {
                let picture = cx.new(|cx| Picture::new(&track, manner, cx));
                self.pictures.insert(tile, (id, picture));
            }
        }
    }

    fn pin(&mut self, participant: &str, cx: &mut Context<Self>) {
        let again = self.pinned.as_deref() == Some(participant);
        self.pinned = (!again).then(|| participant.to_owned());
        cx.notify();
    }

    fn name(room: &Room, person: &Participant, cx: &App) -> SharedString {
        if person.id == room.you() {
            return cx.text("meet.call.you");
        }
        let agent = person.agent.as_ref();
        match agent.and_then(|agent| agent.for_name.as_ref()) {
            Some(owner) => cx.text_with(
                "meet.agent.of",
                &[
                    ("name", (&person.user.name).into()),
                    ("owner", owner.into()),
                ],
            ),
            None => person.user.name.clone().into(),
        }
    }

    /// Why there is no picture where there should be one.
    fn missing(room: &Room, participant: &str, source: Source) -> Option<&'static str> {
        let mut remote = room.media.remote.iter();
        let one = remote.find(|it| {
            it.producer.participant == participant
                && it.producer.source == source
                && !it.producer.paused
        })?;
        Some(match one.problem? {
            Problem::UnsupportedCodec => "meet.tile.unsupported",
            Problem::Limit => "meet.tile.limit",
            Problem::Failed => "meet.tile.failed",
        })
    }

    fn person(
        &self,
        id: &str,
        (width, height): (f32, f32),
        paint: &Paint,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let room = self.room.read(cx);
        let person = room.people().find(|person| person.id == id)?;
        let tile = Tile::Person(id.to_owned());
        let picture = self.pictures.get(&tile).map(|(_, picture)| picture.clone());
        let picture = picture.filter(|picture| picture.read(cx).shows());
        let speaks = room.speaking.contains(id);
        let name = Self::name(room, person, cx);
        let small = width < 260. || height < 170.;
        let muted = room.talks(id) == Some(false);
        let connected = person.endpoints.iter().any(|it| it.state != "reconnecting");
        let lost = !person.endpoints.is_empty() && !connected;
        let why = if lost {
            Some("meet.tile.reconnecting")
        } else {
            Self::missing(room, id, Source::Camera)
        };
        let hand = person.hand.is_some();
        let state = room.agents.get(id).map_or("idle", String::as_str);
        let face = (width.min(height) * 0.42).clamp(32., 160.);
        let face = match &person.agent {
            Some(agent) => {
                let own = agent.face.as_ref().map(|face| people::Face {
                    shape: face.shape.clone(),
                    color: face.color.clone(),
                    eyes: face.eyes.clone(),
                });
                people::agent(&agent.of, name.clone(), own, drawn_state(state), face)
            }
            None => {
                let user = &person.user;
                people::person(&user.id, user.name.clone(), user.picture.clone(), face, cx)
            }
        };
        let agent = person.agent.as_ref().map(|_| agent_text(state));
        let label = [
            Some(name.clone()),
            muted.then(|| cx.text("meet.call.micOff")),
            speaks.then(|| cx.text("meet.tile.speaking")),
            hand.then(|| cx.text("meet.call.handRaised")),
        ];
        let label = label.into_iter().flatten().collect::<Vec<_>>().join(", ");
        let shows = picture.is_some();
        let whose = id.to_owned();
        Some(
            div()
                .id(SharedString::from(format!("tile {id}")))
                .role(Role::Button)
                .aria_label(SharedString::from(label))
                .relative()
                .flex_none()
                .w(px(width))
                .h(px(height))
                .rounded(px(24.))
                .overflow_hidden()
                .bg(paint.surface_container)
                .child(row().absolute().size_full().justify_center().child(face))
                .children(picture.map(|picture| div().absolute().size_full().child(picture)))
                .when(speaks, |tile| {
                    // The ring lies over the picture, so that nothing moves when somebody begins to speak.
                    tile.child(
                        div()
                            .absolute()
                            .size_full()
                            .rounded(px(24.))
                            .border(px(3.))
                            .border_color(paint.primary),
                    )
                })
                .child(
                    row()
                        .absolute()
                        .left(px(if small { 8. } else { 12. }))
                        .bottom(px(if small { 6. } else { 10. }))
                        .max_w(px((width - 24.).max(40.)))
                        .gap(px(6.))
                        .when(shows, |name| {
                            // A name stays readable over any picture.
                            name.px(px(8.))
                                .py(px(2.))
                                .rounded(px(12.))
                                .bg(gpui::black().opacity(0.5))
                                .text_color(gpui::white())
                        })
                        .when(hand, |name| {
                            name.child(symbol("back_hand-fill").size(px(16.)))
                        })
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(px(if small { 13. } else { 16. }))
                                .line_height(px(if small { 18. } else { 24. }))
                                .font_weight(FontWeight::MEDIUM)
                                .child(name),
                        )
                        .children(
                            agent.map(|state| mark(cx.text("meet.agent.mark"), state, paint, cx)),
                        ),
                )
                .when(muted, |tile| {
                    tile.child(
                        row()
                            .absolute()
                            .top(px(if small { 6. } else { 12. }))
                            .right(px(if small { 6. } else { 12. }))
                            .size(px(28.))
                            .justify_center()
                            .rounded_full()
                            .bg(gpui::black().opacity(0.5))
                            .text_color(gpui::white())
                            .child(symbol("mic_off-fill").size(px(18.)))
                            .named(format!("muted {whose}")),
                    )
                })
                .children(why.map(|why| {
                    div()
                        .absolute()
                        .top(px(12.))
                        .left(px(12.))
                        .max_w(px((width - 64.).max(60.)))
                        .px(px(8.))
                        .py(px(2.))
                        .rounded(px(8.))
                        .bg(paint.warning_container)
                        .text_color(paint.on_warning_container)
                        .text_size(px(12.))
                        .line_height(px(16.))
                        .child(cx.text(why))
                }))
                .on_click(cx.listener(move |stage, _, _, cx| stage.pin(&whose, cx)))
                .named(if shows {
                    format!("seen {id}")
                } else {
                    format!("face {id}")
                })
                .into_any_element(),
        )
    }

    fn screen(
        &self,
        id: &str,
        (width, height): (f32, f32),
        paint: &Paint,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let room = self.room.read(cx);
        let tile = Tile::Screen(id.to_owned());
        let picture = self.pictures.get(&tile).map(|(_, picture)| picture.clone());
        let who = if id == room.you() {
            cx.text("meet.call.you")
        } else {
            room.name_of(id).unwrap_or_default().to_owned().into()
        };
        let name = cx.text_with("meet.call.screenOf", &[("name", who.as_ref().into())]);
        let why = Self::missing(room, id, Source::Screen);
        div()
            .id(SharedString::from(format!("screen {id}")))
            .role(Role::Image)
            .aria_label(name.clone())
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(px(8.))
            .overflow_hidden()
            .bg(paint.surface_container)
            .children(picture.map(|picture| div().absolute().size_full().child(picture)))
            .children(why.map(|why| {
                row()
                    .absolute()
                    .size_full()
                    .justify_center()
                    .child(cx.text(why))
            }))
            .child(
                div()
                    .absolute()
                    .left(px(12.))
                    .bottom(px(10.))
                    .max_w(px((width - 24.).max(40.)))
                    .truncate()
                    .px(px(8.))
                    .py(px(2.))
                    .rounded(px(12.))
                    .bg(gpui::black().opacity(0.5))
                    .text_color(gpui::white())
                    .font_weight(FontWeight::MEDIUM)
                    .child(name),
            )
            .named(format!("screen {id}"))
            .into_any_element()
    }

    fn draw(
        &self,
        tile: &Tile,
        place: (f32, f32),
        paint: &Paint,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        match tile {
            Tile::Person(id) => self.person(id, place, paint, cx),
            Tile::Screen(id) => Some(self.screen(id, place, paint, cx)),
        }
    }

    /// The tiles, each where it stands.
    fn arranged(&self, paint: &Paint, cx: &mut Context<Self>) -> Div {
        let Size { width, height } = self.size;
        let room = self.room.read(cx);
        let you = room.you().to_owned();
        // One's own comes first, so that it is large only while nobody else shares one.
        let own = room.own.tracks.contains_key(&Source::Screen);
        let mut screens: Vec<Tile> = own.then(|| Tile::Screen(you.clone())).into_iter().collect();
        let mut cameras = HashSet::new();
        for remote in &room.media.remote {
            match remote.producer.source {
                Source::Screen => screens.push(Tile::Screen(remote.producer.participant.clone())),
                Source::Camera if !remote.producer.paused => {
                    cameras.insert(remote.producer.participant.as_str());
                }
                _ => {}
            }
        }
        let shown = tiles::chosen(room.people().collect(), &you, &cameras);
        let everyone: Vec<_> = shown.iter().map(|it| it.id.clone()).collect();
        let others = || everyone.iter().filter(|id| **id != you);
        let large = self.pinned.clone().filter(|id| everyone.contains(id));
        let large = large.or_else(|| {
            let leads = room.leading.clone().filter(|id| everyone.contains(id));
            let first = leads.or_else(|| others().next().cloned());
            first.filter(|_| self.speaker && everyone.len() > 1)
        });
        let person = |id: &String| Tile::Person(id.clone());

        let (main, strip) = match (screens.is_empty(), large) {
            // The screen that was shared last is the one that is talked about.
            (false, _) => {
                let main = screens.pop();
                let rest = screens.into_iter().chain(everyone.iter().map(person));
                (main, rest.collect::<Vec<_>>())
            }
            (true, Some(large)) => {
                let rest = everyone.iter().filter(|id| **id != large).map(person);
                let rest = rest.collect();
                (Some(Tile::Person(large)), rest)
            }
            (true, None) => (None, everyone.iter().map(person).collect()),
        };
        let field = div().relative().size_full();
        if let Some(main) = main {
            return field.child(self.beside(&main, &strip, paint, cx));
        }
        if tiles::floats(everyone.len(), width, height)
            && let Some(other) = others().next().cloned()
        {
            let small = Tile::Person(you);
            return field
                .children(self.draw(&Tile::Person(other), (width, height), paint, cx))
                .child(
                    div()
                        .absolute()
                        .right(px(16.))
                        .bottom(px(16.))
                        .rounded(px(24.))
                        .shadow_lg()
                        .children(self.draw(&small, FLOATING, paint, cx)),
                );
        }
        let grid = tiles::grid(strip.len(), width, height);
        let rows = strip.chunks(grid.columns).map(|tiles| {
            let mut line = row().gap(px(GAP)).justify_center();
            for tile in tiles {
                line = line.children(self.draw(tile, (grid.width, grid.height), paint, cx));
            }
            line
        });
        let rows: Vec<_> = rows.collect();
        field.child(
            column()
                .size_full()
                .items_center()
                .justify_center()
                .gap(px(GAP))
                .children(rows),
        )
    }

    /// One tile large, and the others in a strip at its side or, on a narrow stage, under it.
    fn beside(&self, main: &Tile, strip: &[Tile], paint: &Paint, cx: &mut Context<Self>) -> Div {
        let Size { width, height } = self.size;
        if strip.is_empty() {
            return div().children(self.draw(main, (width, height), paint, cx));
        }
        let below = width < NARROW;
        let (large, small) = if below {
            let high = (height * STRIP).clamp(72., 120.);
            ((width, height - high - GAP), (high * 4. / 3., high))
        } else {
            let wide = (width * STRIP).clamp(160., 320.);
            let high = (wide * 9. / 16.).min(height);
            ((width - wide - GAP, height), (wide, high))
        };
        let mut rest: Vec<AnyElement> = vec![];
        for tile in strip {
            rest.extend(self.draw(tile, small, paint, cx));
        }
        let line = if below { row() } else { column() };
        let line = line.id("strip").gap(px(GAP)).children(rest);
        let line = if below {
            line.w_full().h(px(small.1)).flex_none().overflow_x_scroll()
        } else {
            line.h_full().w(px(small.0)).flex_none().overflow_y_scroll()
        };
        let field = if below { column() } else { row().items_start() };
        field
            .size_full()
            .gap(px(GAP))
            .children(self.draw(main, large, paint, cx))
            .child(line)
    }

    /// What is said, over the foot of the stage.
    fn captions(&self, paint: &Paint, cx: &App) -> Option<Div> {
        let room = self.room.read(cx);
        let lines: Vec<_> = room.captions.lines().collect();
        if !room.captions_on || lines.is_empty() {
            return None;
        }
        let from = lines.len().saturating_sub(3);
        let lines = lines[from..].iter().map(|line| {
            let person = room.people().find(|person| person.id == line.participant);
            let name = person.map_or_else(
                || cx.text("meet.captions.unknown"),
                |person| Self::name(room, person, cx),
            );
            let face = person.map(|person| {
                let user = &person.user;
                people::person(&user.id, user.name.clone(), user.picture.clone(), 40., cx)
            });
            let said = line.translation.as_ref().map_or(&line.text, |it| &it.text);
            row().items_start().gap(px(12.)).children(face).child(
                column()
                    .min_w_0()
                    .child(
                        row()
                            .gap(px(6.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(name)
                            .when(line.by_agent, |name| {
                                name.child(badge(cx.text("meet.agent.mark"), paint))
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(16.))
                            .line_height(px(22.))
                            .child(said.clone()),
                    ),
            )
        });
        Some(
            row()
                .absolute()
                .left_0()
                .right_0()
                .bottom(px(12.))
                .justify_center()
                .child(
                    column()
                        .w_full()
                        .max_w(px(616.))
                        .mx(px(16.))
                        .p(px(12.))
                        .gap(px(8.))
                        .rounded(px(16.))
                        .bg(gpui::black().opacity(0.72))
                        .text_color(gpui::white())
                        .children(lines)
                        .named("captions"),
                ),
        )
    }

    /// Reactions rise at the left, each with the name of who sent it.
    fn reactions(&self, cx: &App) -> impl Iterator<Item = AnyElement> + use<> {
        let room = self.room.read(cx);
        let high = (self.size.height - 90.).max(60.);
        let rising = room.reactions.clone().into_iter();
        rising.map(move |Rising { reaction, lane, .. }| {
            let id = SharedString::from(format!("reaction {}", reaction.id));
            column()
                .absolute()
                .left(px(16. + lane as f32 * 128.))
                .w(px(120.))
                .items_center()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(32.))
                        .line_height(px(40.))
                        .child(reaction.emoji),
                )
                .children(reaction.sender_name.map(|name| {
                    div()
                        .max_w(px(120.))
                        .truncate()
                        .px(px(8.))
                        .rounded_full()
                        .bg(gpui::black().opacity(0.6))
                        .text_color(gpui::white())
                        .text_size(px(12.))
                        .child(name)
                }))
                .with_animation(id, Animation::new(RISES), move |rising, way| {
                    let there = 1. - (1. - way).powi(2);
                    let seen = ((1. - way) / 0.25).min(1.);
                    rising.bottom(px(8. + there * high)).opacity(seen)
                })
                .into_any_element()
        })
    }
}

/// The states the agents' pictures are drawn in are fewer than those a call knows.
fn drawn_state(state: &str) -> &'static str {
    match state {
        "listening" | "waiting" => "waiting",
        "thinking" => "thinking",
        "speaking" | "presenting" => "working",
        "blocked" => "blocked",
        _ => "idle",
    }
}
fn agent_text(state: &str) -> &'static str {
    match state {
        "listening" => "meet.agent.listening",
        "thinking" => "meet.agent.thinking",
        "speaking" => "meet.agent.speaking",
        "presenting" => "meet.agent.presenting",
        "waiting" => "meet.agent.waiting",
        "held" => "meet.agent.held",
        "blocked" => "meet.agent.blocked",
        _ => "meet.agent.idle",
    }
}

fn badge(text: SharedString, paint: &Paint) -> Div {
    row()
        .flex_none()
        .h(px(18.))
        .px(px(6.))
        .rounded(px(5.))
        .bg(paint.secondary_container)
        .text_color(paint.on_secondary_container)
        .text_size(px(11.))
        .font_weight(FontWeight::MEDIUM)
        .child(text)
}
/// That this is no person, and what it does.
fn mark(ai: SharedString, state: &str, paint: &Paint, cx: &App) -> Div {
    row()
        .flex_none()
        .gap(px(6.))
        .child(badge(ai, paint))
        .child(div().text_size(px(12.)).child(cx.text(state)))
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.keep(cx);
        let paint = dark(cx);
        let stage = cx.weak_entity();
        div()
            .relative()
            .size_full()
            .overflow_hidden()
            .text_color(paint.on_surface)
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let now = bounds.size.map(f32::from);
                        let stage = stage.clone();
                        // A view cannot ask to be drawn again while it is drawn.
                        window.defer(cx, move |_, cx| {
                            let _ = stage.update(cx, |stage, cx| {
                                if stage.size != now {
                                    stage.size = now;
                                    cx.notify();
                                }
                            });
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .size_full(),
            )
            .child(self.arranged(&paint, cx))
            .children(self.reactions(cx))
            .children(self.captions(&paint, cx))
    }
}
