//! The call in the app: shown in place of everything else while the person is at it, and led from to what it leaves
//! behind when it is over.

use super::{Go, Meet, Place, Session};
use crate::{
    call::{self, CallView, Desk, Ending, Room, Stand},
    home::Home,
};
use gpui::{AppContext, Context, Div, Entity, ParentElement, Styled, Window, div, px};
use gpui_component::button::{Button, ButtonVariants};
use ows_ui::{
    CallError, Loaded, Named, Paints, Words,
    parts::{column, heading, icon_button, main_head, quiet, row, symbol, toast},
};
use std::time::SystemTime;

impl Meet {
    /// Keeps to the call there is, which another app or a window of its own may have changed as well.
    pub(super) fn follow(
        &mut self,
        desk: Entity<Desk>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (room, apart) = {
            let desk = desk.read(cx);
            (desk.room.clone(), desk.window.is_some())
        };
        if let Some(room) = &room {
            let room = room.read(cx);
            if room.stand == Stand::Lobby
                && let Loaded::Failed(CallError::Refused(refused)) = &room.meeting
                && refused.code == "not_found"
            {
                return self.lead_nowhere(window, cx);
            }
            match left(room) {
                None => self.told = false,
                Some(session) if !self.told => {
                    self.told = true;
                    return self.tell_end(session, apart, window, cx);
                }
                // Its own window said how it ended, and is closed now.
                Some(_) if !apart => return call::put_away(cx),
                Some(_) => {}
            }
        }
        // A window of its own shows it instead of the app.
        let room = room.filter(|_| !apart);
        let known = self.call.as_ref().map(|(of, _)| *of);
        if room.as_ref().map(Entity::entity_id) != known {
            self.at_call = room.is_some();
            self.call = room.map(|room| {
                let of = room.entity_id();
                (of, cx.new(|cx| CallView::new(room, false, window, cx)))
            });
            self.tell_desk(cx);
        }
        cx.notify();
    }

    /// A link or a code that is of no meeting is told at home, where another one can be typed.
    fn lead_nowhere(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.turn(Place::Meetings, window, cx);
        self.home.update(cx, Home::tell_no_such_code);
        call::put_away(cx);
    }

    /// Opens what the meeting leaves behind for whoever was looking at the call. Others only hear that it is over.
    fn tell_end(
        &mut self,
        session: Session,
        apart: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(ending) = session.left else { return };
        if self.here && (self.at_call || apart) {
            self.at_call = false;
            self.over.clear();
            self.lead(Go::Held(session), window, cx);
        } else if !apart {
            toast(cx.text(ending.text()), window, cx);
        }
        // Its own window says how it ended until the person closes it.
        if !apart {
            call::put_away(cx);
        }
        cx.notify();
    }

    /// Shows the call, or another place of the app while the call goes on.
    pub(super) fn look_at_call(&mut self, at_call: bool, cx: &mut Context<Self>) {
        self.at_call = at_call;
        self.tell_desk(cx);
    }

    /// The strip that leads back to the call stands wherever the call itself is not seen.
    pub(super) fn tell_desk(&self, cx: &mut Context<Self>) {
        let shown = self.here && self.at_call;
        self.desk.update(cx, |desk, cx| desk.show(shown, cx));
    }

    /// The call in the whole of the app. Before it begins and once it is over, a head leads back out of it.
    pub(super) fn draw_call(&self, cx: &mut Context<Self>) -> Option<Div> {
        let (_, view) = self.call.as_ref().filter(|_| self.at_call)?;
        let room = self.desk.read(cx).room.clone()?;
        let stand = room.read(cx).stand;
        let outside = matches!(stand, Stand::Lobby | Stand::Elsewhere | Stand::Over(_));
        let title = room.read(cx).title(cx);
        let head = outside.then(|| {
            main_head(cx)
                .child(
                    icon_button("back", "arrow_back", cx.text("meet.recordingFile.back"))
                        .on_click(cx.listener(|this, _, window, cx| {
                            call::put_away(cx);
                            this.focus(window, cx);
                        }))
                        .named("back"),
                )
                .child(div().flex_1().min_w_0().child(heading(title).truncate()))
        });
        let view = div().flex_1().min_h_0().child(view.clone());
        Some(column().size_full().children(head).child(view))
    }

    /// The line that says where the call is while a window of its own shows it.
    pub(super) fn draw_apart(&self, cx: &mut Context<Self>) -> Option<Div> {
        let desk = self.desk.read(cx);
        desk.window?;
        // What is over is said in the window itself.
        desk.room.as_ref().filter(|room| room.read(cx).goes_on())?;
        let paint = cx.paint();
        Some(
            row()
                .flex_none()
                .gap(px(10.))
                .px(px(16.))
                .py(px(8.))
                .bg(paint.surface_container)
                .child(symbol("pip").size(px(20.)))
                .child(
                    column()
                        .flex_1()
                        .min_w_0()
                        .child(cx.text("meet.window.title"))
                        .child(quiet(cx.text("meet.window.lead"), cx)),
                )
                .child(
                    div().relative().child(
                        Button::new("show-window")
                            .label(cx.text("meet.window.show"))
                            .on_click(|_, _, cx| call::open_apart(cx))
                            .named("show-window"),
                    ),
                )
                .child(
                    div().relative().child(
                        Button::new("bring-back")
                            .primary()
                            .label(cx.text("meet.window.back"))
                            .on_click(|_, _, cx| call::bring_back(cx))
                            .named("bring-back-here"),
                    ),
                ),
        )
    }
}

/// The time of a meeting the person was in and that is over for them. Whoever was not let in, or was sent away, has
/// nothing to read of it, and a call without a meeting only says that it is over: the list of calls has the rest.
fn left(room: &Room) -> Option<Session> {
    let Stand::Over(ending @ (Ending::Left | Ending::Ended)) = room.stand else {
        return None;
    };
    let joined = room.joined.as_ref();
    let joined = joined.filter(|joined| joined.admission.outcome != "wait")?;
    let now = SystemTime::UNIX_EPOCH.elapsed().unwrap_or_default();
    let now = now.as_millis() as i64;
    // Whoever leaves before anything was read of the call was in it for a moment only.
    let known = room.roster.as_ref().map(|roster| &roster.call);
    Some(Session {
        call: joined.call.id.clone(),
        meeting: Some(room.meeting.ready()?.id.clone()),
        started: known.map_or(now, |call| call.started_at.unwrap_or(call.created_at)),
        ended: (ending == Ending::Ended).then_some(now),
        left: Some(ending),
    })
}
