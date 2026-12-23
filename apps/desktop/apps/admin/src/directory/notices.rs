//! Directory, Notices: a message to everyone, to a group or to one person, and those that were sent.

use crate::common::*;
use ows_api::notifications::{
    NoticeList, NoticeListInput, NoticeSend, NoticeSendInput, notice_list::Notice,
    notice_send::Audience,
};

const CHANNELS: [&str; 3] = ["bell", "push", "mail"];

pub struct Notices {
    sent: Entity<Records<Notice>>,
}
fn reaches(notice: &Notice, cx: &App) -> SharedString {
    let audience = &notice.audience;
    if audience.kind == "organization" {
        return cx.text("admin.notices.everyone");
    }
    let name = audience.name.clone().or_else(|| audience.id.clone());
    let id = format!("admin.notices.audience.{}", audience.kind);
    with(&id, "name", name.unwrap_or_default(), cx)
}
fn channels(notice: &Notice, cx: &App) -> SharedString {
    let channels = notice.channels.iter();
    let channels = channels.map(|channel| cx.text(&format!("admin.notices.channel.{channel}")));
    let channels: Vec<_> = channels.collect();
    channels.join(", ").into()
}
fn state_of(notice: &Notice, cx: &App) -> SharedString {
    if notice.state == "sent" {
        let count = notice.recipients.unwrap_or_default().max(0) as usize;
        return counted("admin.notices.state.sent", count, cx);
    }
    cx.text(&format!("admin.notices.state.{}", notice.state))
}
impl Made for Notices {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let sent = cx.new(|cx| {
            Records::<Notice>::new(
                |notice| notice.id.clone(),
                |api, query| {
                    let answer = api.call::<NoticeList>(&NoticeListInput {
                        limit: Some(50),
                        before: query.after.clone(),
                    })?;
                    let (rows, next) = (answer.notices, answer.next);
                    Ok(Batch { rows, next })
                },
                window,
                cx,
            )
            .column("admin.notices.subject", |notice, _| {
                notice.title.clone().into()
            })
            .drawn(|notice, cx| {
                let urgent = notice.urgency == "high";
                let urgent = urgent.then(|| state(cx.text("admin.notices.urgent"), Tone::Look, cx));
                row()
                    .gap(px(8.))
                    .child(two(notice.title.clone(), notice.text.clone(), cx))
                    .children(urgent)
                    .into_any_element()
            })
            .column("admin.notices.to", reaches)
            .wide(180.)
            .column("admin.notices.where", channels)
            .wide(150.)
            .column("admin.notices.by", |notice, _| {
                notice.author.name.clone().into()
            })
            .wide(150.)
            .column("admin.notices.when", |notice, cx| {
                cx.long(notice.created_at)
            })
            .by(|notice| notice.created_at as f64)
            .wide(170.)
            .column("admin.notices.state", state_of)
            .drawn(|notice, cx| {
                let problem = notice.detail.clone().unwrap_or_default();
                two(state_of(notice, cx), problem, cx)
            })
            .wide(190.)
            .opens(|notice, window, cx| {
                let words_of = notice.text.clone();
                let said = notice.title.clone();
                tell(said, 560., move |_, _| words(words_of.clone()), window, cx);
            })
            .says("campaign", "admin.notices.none", None)
            .follows(&["notifications.notice"], cx)
        });
        Self { sent }
    }
}
fn write(board: &mut Board<Notices>, window: &mut Window, cx: &mut Context<Board<Notices>>) {
    let kinds = choices(
        "admin.notices.kind.",
        ["organization", "group", "person"],
        cx,
    );
    let groups = Known::of(cx).groups.clone();
    let group = groups
        .first()
        .map(|group| group.value.clone())
        .unwrap_or_default();
    let ways = choices("admin.notices.channel.", CHANNELS, cx);
    let form = Form::new(window, cx, |form| {
        form.one("kind", "admin.notices.to", "organization", kinds)
            .pick("group", "admin.notices.group", &group, groups)
            .when("kind", &["group"])
            .people("person", "admin.notices.person", |people| people.one())
            .when("kind", &["person"])
            .line("title", "admin.notices.subject", "")
            .needed()
            .lines("text", "admin.notices.text", "")
            .needed()
            .help("admin.notices.language")
            .ticks("channels", "admin.notices.where", ["bell".to_owned()], ways)
            .help("admin.notices.mailNote")
            .yes("urgent", "admin.notices.urgent", false);
    });
    let ask = asking("admin.notices.title", "admin.notices.send", cx).width(560.);
    let said = "admin.notices.sent";
    board.ask(ask, form, said, window, cx, |api, given| {
        let kind = given.text("kind");
        let id = match kind.as_str() {
            "group" => given.some("group"),
            "person" => given.person("person"),
            _ => None,
        };
        let sent = api.call::<NoticeSend>(&NoticeSendInput {
            audience: Audience { kind, id },
            title: given.text("title"),
            text: given.text("text"),
            channels: given.many("channels"),
            urgency: given.yes("urgent").then(|| "high".into()),
        });
        sent.map(drop)
    });
}
impl Sheet for Notices {
    type Read = ();
    const FOLLOWS: &'static [&'static str] = &[];

    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.notices.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.notices.lead"))
    }
    fn actions(_: &Board<Self>, _: &(), cx: &mut Context<Board<Self>>) -> Parts {
        vec![first("write", "admin.notices.send", cx, write)]
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        filling(vec![], board.sheet.sent.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.sent.update(cx, |list, cx| list.again(cx));
    }
}
