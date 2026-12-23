//! The head of a conversation: what it is, and what can be opened and done from there.

use crate::{
    Chat,
    agent::{agent_entry, open_agent},
    apps::question_title,
    arrange::{arranges, ask_meeting},
    faces::room_face,
    menus::item,
    panel::Tool,
    place::{Place, RoomPlace, Terms},
    wire::Room,
};
use gpui::{
    AnyElement, ClickEvent, Context, IntoElement, ParentElement, Pixels, Point, Styled, Window,
    prelude::*, px,
};
use gpui_component::{Disableable, Selectable, Sizable, button::Button};
use ows_api::chat;
use ows_ui::{
    Named, Paints, Route, Words, Workspace, open,
    parts::{chip, column, heading, icon_button, main_head, quiet, row, symbol, toast},
    workspace::open_in_browser,
};

/// Where a call is held. The desktop has no calls of its own yet, so the browser opens it.
pub fn call_route(call: &str) -> Route {
    Route::of(["meet", "call", call])
}

impl Chat {
    /// `narrow` puts the tools behind one button, so that the name of the conversation stays to be read.
    pub fn head(&self, room: &Room, narrow: bool, cx: &mut Context<Self>) -> AnyElement {
        let paint = cx.paint();
        let members = room.member_count.unwrap_or(0);
        let lead = match room.kind() {
            "space" => Some(cx.text_with("chat.memberCount", &[("count", members.into())])),
            "group" => Some(cx.text_with("chat.groupOf", &[("count", members.into())])),
            "self" => Some(cx.text("chat.self.subtitle")),
            _ => None,
        };
        let mark = |words: &str| {
            chip(
                cx.text(words),
                paint.surface_container_high,
                paint.on_surface_variant,
            )
        };
        let history = (!matches!(room.kind(), "self" | "ephemeral")).then(|| {
            let on = room.history_enabled != Some(false);
            mark(if on {
                "chat.history.isOn"
            } else {
                "chat.history.isOff"
            })
        });
        let ephemeral = room.ephemeral.as_ref().map(|ends| {
            let over = ends.ended_at.is_some();
            mark(if over {
                "chat.ephemeral.endedBadge"
            } else {
                "chat.ephemeral.badge"
            })
        });
        let gone = (room.peer_departed == Some(true)).then(|| {
            let erased = room.peer_state.as_deref() == Some("erased");
            mark(if erased {
                "chat.deletedUser"
            } else {
                "chat.formerMember"
            })
        });
        let external = (room.external == Some(true)).then(|| {
            chip(
                cx.text("chat.external"),
                paint.warning_container,
                paint.on_warning_container,
            )
        });
        let agent = agent_entry(room, cx);
        let id = room.id.clone();
        let title = row()
            .id("room-title")
            .relative()
            .max_w_full()
            .min_w_0()
            .gap(px(2.))
            .px(px(8.))
            .py(px(2.))
            .rounded(px(6.))
            .cursor_pointer()
            .hover(|title| title.bg(paint.surface_hover))
            .child(heading(room.name(cx)).min_w_0().truncate())
            .child(symbol("keyboard_arrow_down").flex_none().size(px(16.)))
            .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.head_menu(&id, event.position(), window, cx);
            }))
            .named("room-title");
        let under = row()
            .pl(px(8.))
            .max_w_full()
            .overflow_hidden()
            .gap(px(6.))
            .children(lead.map(|lead| quiet(lead, cx)))
            .children(history)
            .children(ephemeral)
            .children(gone)
            .children(external)
            .children(agent);
        main_head(cx)
            .h(px(60.))
            .child(room_face(room, 36., cx))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .items_start()
                    .child(title)
                    .child(under),
            )
            .child(
                row()
                    .flex_none()
                    .gap(px(4.))
                    .children(self.ephemeral_tools(room, cx))
                    .children(self.call_button(room, cx))
                    .children(self.tools(room, narrow, cx)),
            )
            .into_any_element()
    }

    fn call_button(&self, room: &Room, cx: &mut Context<Self>) -> Option<AnyElement> {
        if matches!(room.kind(), "self" | "ephemeral") {
            return None;
        }
        let refused = room.may("call", cx).err();
        let huddle = room.huddle.clone();
        let label = cx.text(if huddle.is_some() {
            "chat.huddle.join"
        } else {
            "chat.call.start"
        });
        let label = match &refused {
            Some(why) => format!("{label} \u{b7} {why}").into(),
            None => label,
        };
        let route = match &huddle {
            Some(call) => call_route(call),
            None => RoomPlace::of(&room.id).route(),
        };
        let icon = if huddle.is_some() {
            "headphones"
        } else {
            "call"
        };
        let button = icon_button("call", icon, label)
            .disabled(refused.is_some())
            .on_click(move |_, window, cx| {
                open_in_browser(&route, cx);
                toast(cx.text("chat.callInBrowser"), window, cx);
            });
        Some(button.named("call").into_any_element())
    }

    fn ephemeral_tools(&self, room: &Room, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(ends) = room
            .ephemeral
            .as_ref()
            .filter(|ends| ends.ended_at.is_none())
        else {
            return vec![];
        };
        let mine = ends.initiator == Workspace::of(cx).me.user.id;
        let (timed, ended) = (room.clone(), room.clone());
        let button = |name: &'static str, label: &str| {
            Button::new(name).small().outline().label(cx.text(label))
        };
        let timers = mine.then(|| {
            button("timers", "chat.ephemeral.timersAction")
                .on_click(
                    cx.listener(move |this, _, window, cx| this.ask_timers(&timed, window, cx)),
                )
                .named("timers")
                .into_any_element()
        });
        let end = button("end-chat", "chat.ephemeral.endAction")
            .on_click(cx.listener(move |this, _, window, cx| this.ask_end(&ended, window, cx)))
            .named("end-chat")
            .into_any_element();
        timers.into_iter().chain([end]).collect()
    }

    /// The buttons that open something beside the conversation.
    fn tools(&self, room: &Room, narrow: bool, cx: &mut Context<Self>) -> Vec<AnyElement> {
        if room.kind() == "ephemeral" {
            return vec![];
        }
        let own = room.kind() == "self";
        let search = Place::Search(Terms {
            room: Some(room.id.clone()),
            ..Terms::default()
        });
        let tasks = Workspace::of(cx).has("todos") && !own;
        let tools = [
            (Tool::Members, true),
            (Tool::Files, true),
            (Tool::Tasks, tasks),
            (Tool::Threads, true),
            (Tool::Board, !own),
        ];
        let tools = tools.into_iter().filter(|(_, there)| *there);
        let tools: Vec<_> = tools.map(|(tool, _)| tool).collect();
        let label = cx.text("chat.searchConversation");
        if narrow {
            let all = icon_button("room-tools", "more_vert", cx.text("chat.menu.tools"))
                .selected(self.tool.is_some())
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    let search = search.clone();
                    let search = item("search-room", "search", label.clone(), move |_, w, cx| {
                        open(search.route(), w, cx);
                    });
                    let tools = tools.iter().map(|tool| {
                        let tool = *tool;
                        let label = cx.text(tool.label());
                        item(tool.name(), tool.icon(), label, move |this, window, cx| {
                            this.use_tool(Some(tool), window, cx);
                        })
                    });
                    let tools = tools.collect();
                    this.pop(event.position(), vec![vec![search], tools], window, cx);
                }));
            return vec![all.named("room-tools").into_any_element()];
        }
        let search = icon_button("search-room", "search", label)
            .on_click(move |_, window, cx| open(search.route(), window, cx))
            .named("search-room")
            .into_any_element();
        let tools = tools.into_iter().map(|tool| {
            let on = self.tool == Some(tool);
            icon_button(tool.name(), tool.icon(), cx.text(tool.label()))
                .selected(on)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.use_tool((this.tool != Some(tool)).then_some(tool), window, cx);
                }))
                .named(tool.name())
                .into_any_element()
        });
        [search].into_iter().chain(tools).collect()
    }

    /// What can be done with the conversation that is open.
    fn head_menu(
        &mut self,
        id: &str,
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(room) = self.shown_room(cx) else {
            return;
        };
        let starred = room.starred == Some(true);
        let change = chat::PreferenceUpdateInput {
            conversation: Some(room.id.clone()),
            starred: Some(!starred),
            ..Default::default()
        };
        let label = cx.text(if starred { "chat.unstar" } else { "chat.star" });
        let link = Workspace::of(cx)
            .api
            .address()
            .at(&format!("/{}", RoomPlace::of(id).route()));
        let keep = vec![
            item("star", "star", label, move |this, window, cx| {
                let change = change.clone();
                this.book
                    .update(cx, |book, cx| book.prefer(change, window, cx));
            }),
            item(
                "copy-link",
                "link",
                cx.text("chat.copyRoomLink"),
                move |_, window, cx| {
                    cx.write_to_clipboard(gpui::ClipboardItem::new_string(link.clone()));
                    toast(cx.text("chat.linkCopied"), window, cx);
                },
            ),
        ];
        let mut manage = vec![];
        let to = |does: fn(&mut Self, &Room, &mut Window, &mut Context<Self>)| {
            let room = room.clone();
            move |this: &mut Self, window: &mut Window, cx: &mut Context<Self>| {
                does(this, &room, window, cx)
            }
        };
        if room.is_group() && room.allows("addMembers") {
            let label = cx.text("chat.addPeople");
            manage.push(item(
                "add-people",
                "person_add",
                label,
                to(Self::add_people),
            ));
        }
        if room.is_space() {
            let label = cx.text("chat.spaceSettings");
            manage.push(item(
                "room-settings",
                "settings",
                label,
                to(Self::space_settings),
            ));
            let label = cx.text("chat.rules.title");
            let show = to(Self::show_forwarding);
            manage.push(item("forwarding", "forward", label, show));
            // Where there is none, a manager who may not appoint one is told why.
            if room.agent.is_some() || room.manages() {
                let label = cx.text(if room.agent.is_some() {
                    "chat.spaceAgent.about"
                } else {
                    "chat.spaceAgent.title"
                });
                let agent = to(|_, room, window, cx| open_agent(room, window, cx));
                manage.push(item("room-agent", "wand_stars", label, agent));
            }
        } else if room.allows("toggleHistory")
            && room.kind() != "ephemeral"
            && room.kind() != "self"
        {
            let on = room.history_enabled != Some(false);
            let label = cx.text(if on {
                "chat.history.turnOff"
            } else {
                "chat.history.turnOn"
            });
            manage.push(item("history", "history", label, to(Self::turn_history)));
        }
        if room.is_group() && room.allows("changeAvatar") {
            let label = cx.text("chat.cover.change");
            manage.push(item("cover", "image", label, to(Self::choose_cover)));
            if room
                .avatar_url
                .as_ref()
                .is_some_and(|cover| !cover.is_empty())
            {
                let label = cx.text("chat.cover.restore");
                manage.push(item("no-cover", "hide_image", label, to(Self::clear_cover)));
            }
        }
        if room.kind() == "group" && room.allows("manageRoles") {
            let label = cx.text("chat.makeSpace");
            manage.push(item(
                "make-space",
                "workspaces",
                label,
                to(Self::make_space),
            ));
        }
        if room.allows("enableApps") && room.kind() != "self" && room.kind() != "ephemeral" {
            let label = cx.text("chat.appsAndIntegrations");
            manage.push(item("apps", "widgets", label, to(Self::show_apps)));
        }
        let asked = room.mentionable_organization_agents.iter().flatten();
        let mut tools: Vec<_> = asked
            .map(|agent| {
                let place = RoomPlace {
                    ask: Some(agent.id.clone()),
                    ..RoomPlace::of(id)
                };
                let label = question_title(&room, &agent.name, cx);
                let name = format!("ask {}", agent.name);
                item(name, "smart_toy", label, move |_, window, cx| {
                    open(place.route(), window, cx)
                })
            })
            .collect();
        if arranges(&room) {
            let label = cx.text("chat.meeting.arrange");
            tools.push(item(
                "arrange",
                "event",
                label,
                to(|_, room, window, cx| ask_meeting(room, None, window, cx)),
            ));
        }
        let mut exit = vec![];
        if room.kind() != "ephemeral" {
            let label = cx.text("chat.clearHistory.action");
            exit.push(item(
                "clear",
                "cleaning_services",
                label,
                to(Self::ask_clear),
            ));
        }
        if room.allows("leave") && room.is_group() {
            let label = cx.text(if room.is_space() {
                "chat.leave"
            } else {
                "chat.leaveGroup"
            });
            exit.push(item("leave", "logout", label, to(Self::ask_leave)));
        }
        if room.is_space() && room.allows("deleteSpace") {
            let label = cx.text("chat.deleteSpace");
            exit.push(item("delete-space", "delete", label, to(Self::ask_delete)));
        }
        if room.kind() == "direct" {
            exit.extend(self.direct_items(&room, cx));
        }
        let news = self.news_items(&room, at, cx);
        self.pop(at, vec![keep, news, tools, manage, exit], window, cx);
    }
}
