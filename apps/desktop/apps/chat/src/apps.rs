//! The apps and the organization's agents that can be spoken to in a conversation.

use crate::{Chat, place::RoomPlace, wire::Room};
use gpui::{App, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use gpui_component::{
    WindowExt,
    button::{Button, ButtonVariants},
};
use ows_ui::{
    Loaded, Named, Route, Words, open,
    parts::{Parts, column, empty, quiet, row, symbol},
};

/// What a question to one of the organization's agents is called: some may cite what was said, too.
pub fn question_title(room: &Room, name: &str, cx: &App) -> SharedString {
    let own = room.settings.as_ref();
    let id = if own.is_some_and(|own| own.agent_message_answers == Some(true)) {
        "chat.spaceQuestion.withMessages"
    } else {
        "chat.spaceQuestion"
    };
    cx.text_with(id, &[("name", name.into())])
}

impl Chat {
    pub fn show_apps(&mut self, room: &Room, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity();
        let room = room.clone();
        window.open_dialog(cx, move |dialog, _, cx| {
            let apps = room.mentionable_connectors.iter().flatten().map(|app| {
                let words = column().flex_1().min_w_0().child(app.name.clone());
                row()
                    .relative()
                    .items_start()
                    .gap(px(10.))
                    .child(symbol("widgets").size(px(20.)))
                    .child(words.child(quiet(app.description.clone(), cx)))
                    .named(format!("connector {}", app.name))
                    .into_any_element()
            });
            let agents = room.mentionable_organization_agents.iter().flatten();
            let agents = agents.map(|agent| {
                let route = RoomPlace {
                    ask: Some(agent.id.clone()),
                    ..RoomPlace::of(&room.id)
                };
                let route = route.route();
                let name = SharedString::from(format!("ask {}", agent.name));
                Button::new(name.clone())
                    .ghost()
                    .icon(symbol("smart_toy"))
                    .label(question_title(&room, &agent.name, cx))
                    .on_click(move |_, window, cx| {
                        window.close_dialog(cx);
                        open(route.clone(), window, cx);
                    })
                    .named(name)
                    .into_any_element()
            });
            let shown: Parts = apps.chain(agents).collect();
            let nothing = shown
                .is_empty()
                .then(|| empty("widgets", cx.text("chat.apps.empty"), None, cx).h(px(140.)));
            let speaks = room
                .mentionable_connectors
                .iter()
                .flatten()
                .next()
                .is_some();
            let mention = (speaks && room.allows("post")).then(|| {
                let view = view.clone();
                Button::new("mention-app")
                    .primary()
                    .label(cx.text("chat.apps.mention"))
                    .on_click(move |_, window, cx| {
                        window.close_dialog(cx);
                        view.update(cx, |this, cx| {
                            let Loaded::Ready(timeline) = &this.room else {
                                return;
                            };
                            let composer = timeline.read(cx).composer.clone();
                            composer.update(cx, |composer, cx| composer.insert("@", window, cx));
                        });
                    })
                    .named("mention-app")
            });
            let connections = Button::new("connections")
                .outline()
                .label(cx.text("chat.apps.connections"))
                .on_click(|_, window, cx| {
                    window.close_dialog(cx);
                    open(Route::of(["connections"]), window, cx);
                })
                .named("connections");
            dialog
                .w(px(480.))
                .title(cx.text("chat.appsAndIntegrations"))
                .child(
                    column()
                        .gap(px(12.))
                        .items_start()
                        .children(shown)
                        .children(nothing)
                        .child(
                            row()
                                .w_full()
                                .child(div().flex_1())
                                .gap(px(8.))
                                .child(connections)
                                .children(mention),
                        ),
                )
        });
    }
}
