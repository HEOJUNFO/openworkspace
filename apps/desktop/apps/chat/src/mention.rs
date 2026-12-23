//! What the field offers while one types: people, agents and apps after `@`, emoji after `:`.

use crate::{composer::Composer, draft::ALL, emoji, text::EVERYONE, wire::Room};
use gpui::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window,
    deferred, div, prelude::*, px,
};
use gpui_base::input::InlineToken;
use ows_api::chat;
use ows_ui::{
    Named, Paints, Words, Workspace,
    parts::{column, quiet, row, symbol},
    people::{self, agent, person},
};

const MOST: usize = 8;

enum Face {
    Person(Option<String>),
    Agent(Option<people::Face>),
    App,
    Everyone,
    Emoji,
}
struct Offer {
    /// The id its token gets. An emoji has none: it is written as it is.
    id: Option<String>,
    name: String,
    lead: Option<SharedString>,
    face: Face,
    /// The heading it stands under.
    group: &'static str,
}
pub struct Offers {
    /// Where the `@` or `:` stands.
    start: usize,
    list: Vec<Offer>,
    chosen: usize,
}

pub fn face(face: &chat::agent_get::Face) -> people::Face {
    people::Face {
        shape: face.shape.clone(),
        color: face.color.clone(),
        eyes: face.eyes.clone(),
    }
}

/// What is asked for before the cursor: the sign, where it stands, and the letters after it.
fn asked(before: &str) -> Option<(char, usize, &str)> {
    let start = before.rfind(['@', ':'])?;
    let sign = before[start..].chars().next()?;
    let (ahead, query) = (&before[..start], &before[start + 1..]);
    let begins = ahead.chars().next_back().is_none_or(char::is_whitespace);
    let length = query.chars().count();
    let fits = length <= 30 && !query.contains(char::is_whitespace);
    (begins && fits && (sign == '@' || length >= 2)).then_some((sign, start, query))
}

fn named(room: &Room, query: &str, editing: bool, cx: &App) -> Vec<Offer> {
    let query = query.to_lowercase();
    let me = &Workspace::of(cx).me.user.id;
    let fits = |name: &str| name.to_lowercase().contains(&query);
    let people = room.people().iter();
    let people = people
        .filter(|person| person.id != *me && fits(&person.name))
        .take(MOST);
    let mut list: Vec<_> = people
        .map(|person| Offer {
            id: Some(format!("person:{}", person.id)),
            name: person.name.clone(),
            lead: person.email.clone().map(SharedString::from),
            face: Face::Person(person.picture.clone()),
            group: "chat.people",
        })
        .collect();
    if room.kind() == "ephemeral" {
        return list;
    }
    if room.allows("mentionEveryone") && "all".starts_with(&query) {
        list.push(Offer {
            id: Some(ALL.into()),
            name: EVERYONE[1..].into(),
            lead: Some(cx.text("chat.everyone")),
            face: Face::Everyone,
            group: "chat.people",
        });
    }
    let agent =
        |kind: &str, id: &str, name: &str, look: Option<&chat::agent_get::Face>, lead: &str| {
            Offer {
                id: Some(format!("{kind}:{id}")),
                name: name.to_owned(),
                lead: Some(cx.text(lead)),
                face: Face::Agent(look.map(face)),
                group: "chat.agents",
            }
        };
    if let Some(own) = room
        .secretary
        .as_ref()
        .filter(|own| !editing && fits(&own.name))
    {
        list.push(agent(
            "secretary",
            &own.id,
            &own.name,
            own.face.as_ref(),
            "chat.secretary.pick",
        ));
    }
    if let Some(own) = room.agent.as_ref().filter(|own| fits(&own.name)) {
        list.push(agent(
            "agent",
            &own.id,
            &own.name,
            own.face.as_ref(),
            "chat.spaceAgent.mention",
        ));
    }
    let others = room.mentionable_organization_agents.iter().flatten();
    list.extend(others.filter(|one| fits(&one.name)).map(|one| {
        let (kind, lead) = ("organizationAgent", "chat.organizationAgent");
        agent(kind, &one.id, &one.name, one.face.as_ref(), lead)
    }));
    let apps = room.mentionable_connectors.iter().flatten();
    list.extend(apps.filter(|app| fits(&app.name)).map(|app| Offer {
        id: Some(format!("connector:{}", app.id)),
        name: app.name.clone(),
        lead: Some(app.description.clone().into()),
        face: Face::App,
        group: "chat.mentionApps",
    }));
    list
}

impl Composer {
    /// Looks at what stands before the cursor, and offers what it may become.
    pub fn offer(&mut self, cx: &mut Context<Self>) {
        self.offers = None;
        let field = self.field.read(cx);
        let (text, chosen) = (field.value(), field.selected_range());
        if !chosen.is_empty()
            || field
                .tokens()
                .iter()
                .any(|token| token.range().end == chosen.end)
        {
            return;
        }
        let Some((sign, start, query)) = asked(&text[..chosen.end]) else {
            return;
        };
        let list = if sign == '@' {
            named(&self.room, query, self.is_editing(), cx)
        } else {
            let language = cx.language();
            let found = emoji::find(query).into_iter().take(MOST);
            found
                .map(|emoji| Offer {
                    id: None,
                    name: emoji.glyph.clone(),
                    lead: Some(emoji.name(language).to_owned().into()),
                    face: Face::Emoji,
                    group: "chat.emoji.standard",
                })
                .collect()
        };
        self.offers = (!list.is_empty()).then_some(Offers {
            start,
            list,
            chosen: 0,
        });
    }

    pub fn walk(&mut self, by: isize, cx: &mut Context<Self>) {
        if let Some(offers) = &mut self.offers {
            let count = offers.list.len() as isize;
            offers.chosen = (offers.chosen as isize + by).rem_euclid(count) as usize;
            cx.stop_propagation();
            cx.notify();
        }
    }
    /// Takes the offer that is chosen. Answers whether there was one.
    pub fn take(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(offers) = self.offers.take() else {
            return false;
        };
        let offer = &offers.list[offers.chosen];
        self.field.update(cx, |field, cx| {
            let end = field.selected_range().end;
            field.set_selected_range(offers.start..end, cx);
            match &offer.id {
                Some(id) => {
                    let token = InlineToken::new(id.clone(), format!("@{}", offer.name));
                    if field.replace_with_token(token, window, cx).is_ok() {
                        field.insert(" ", window, cx);
                    }
                }
                None => field.replace(offer.name.clone(), window, cx),
            }
        });
        self.changed(window, cx);
        true
    }

    /// The list of offers, over the field.
    pub fn offered(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let offers = self.offers.as_ref()?;
        let paint = cx.paint();
        let mut group = "";
        let mut rows: Vec<AnyElement> = vec![];
        for (at, offer) in offers.list.iter().enumerate() {
            if offer.group != group {
                group = offer.group;
                let heading = quiet(cx.text(group), cx).px(px(12.)).pt(px(6.));
                rows.push(heading.font_weight(FontWeight::MEDIUM).into_any_element());
            }
            let id = offer.id.as_deref().and_then(|id| id.split_once(':'));
            let id = id.map_or("", |(_, id)| id);
            let sign = |icon| symbol(icon).size(px(20.)).into_any_element();
            let picture = match &offer.face {
                Face::Person(picture) => {
                    let face = person(id, offer.name.clone(), picture.clone(), 24., cx);
                    face.into_any_element()
                }
                Face::Agent(face) => {
                    agent(id, offer.name.clone(), face.clone(), "idle", 24.).into_any_element()
                }
                Face::App => sign("widgets"),
                Face::Everyone => sign("group"),
                Face::Emoji => div()
                    .text_size(px(20.))
                    .child(offer.name.clone())
                    .into_any_element(),
            };
            let name = matches!(offer.face, Face::Emoji)
                .then(|| offer.lead.clone())
                .flatten();
            let lead = offer.lead.clone().filter(|_| name.is_none());
            let name = name.unwrap_or_else(|| offer.name.clone().into());
            let line = row()
                .id(at)
                .relative()
                .gap(px(8.))
                .px(px(12.))
                .py(px(5.))
                .cursor_pointer()
                .when(at == offers.chosen, |line| line.bg(paint.surface_hover))
                .hover(|line| line.bg(paint.surface_hover))
                .child(div().w(px(24.)).flex_none().child(picture))
                .child(div().flex_none().child(name))
                .children(lead.map(|lead| quiet(lead, cx).min_w_0().truncate()))
                // The field keeps the focus: losing it would close the list before the click arrives.
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        window.prevent_default();
                        if let Some(offers) = &mut this.offers {
                            offers.chosen = at;
                        }
                        this.take(window, cx);
                    }),
                );
            rows.push(
                line.named(format!("offer {}", offer.name))
                    .into_any_element(),
            );
        }
        let list = column()
            .id("offers")
            .occlude()
            .absolute()
            .bottom(gpui::relative(1.))
            .left(px(0.))
            .mb(px(6.))
            .w(px(420.))
            .max_h(px(320.))
            .overflow_y_scroll()
            .py(px(4.))
            .bg(paint.surface)
            .border_1()
            .border_color(paint.outline_variant)
            .rounded(px(8.))
            .shadow_lg()
            .children(rows);
        Some(deferred(list).with_priority(1).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::asked;

    #[test]
    fn a_name_is_asked_for_at_the_beginning_of_a_word() {
        assert_eq!(asked("hello @gra"), Some(('@', 6, "gra")));
        assert_eq!(asked("@"), Some(('@', 0, "")));
        assert_eq!(asked("me@example"), None);
        assert_eq!(asked("@grace went"), None);
        assert_eq!(asked("at 10:30"), None);
        assert_eq!(asked("so :smi"), Some((':', 3, "smi")));
        assert_eq!(asked("so :s"), None);
    }
}
