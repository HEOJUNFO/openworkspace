//! Reporting, Product feedback: what members wrote about the workspace, with the picture they sent along.

use crate::common::*;
use ows_api::admin::{
    FeedbackGet, FeedbackGetInput, FeedbackList, FeedbackListInput, feedback_get::Feedback as Issue,
};
use ows_ui::picture::picture;

pub struct Feedback {
    list: Entity<Records<Issue>>,
}
fn reporter(issue: &Issue, cx: &App) -> SharedString {
    match &issue.reporter_name {
        Some(name) if issue.reporter_included => {
            with("admin.feedback.reporterNamed", "name", name, cx)
        }
        _ => cx.text("admin.feedback.reporterAnonymous"),
    }
}
impl Made for Feedback {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        let opened = on(cx, |board: &mut Board<Self>, id: String, window, cx| {
            board
                .sheet
                .list
                .update(cx, |list, cx| list.mark(Some(id.clone()), cx));
            board.beside::<One>(id.clone(), window, cx, |_, _| One { id });
        });
        let list = cx.new(|cx| {
            Records::<Issue>::new(
                |issue| issue.id.clone(),
                |api, _| {
                    let input = FeedbackListInput {
                        limit: Some(100),
                        ..Default::default()
                    };
                    Ok(api.call::<FeedbackList>(&input)?.issues.into())
                },
                window,
                cx,
            )
            .column("admin.feedback.title", |issue, _| {
                issue.summary.clone().into()
            })
            .drawn(|issue, cx| two(issue.summary.clone(), reporter(issue, cx), cx))
            .column("admin.feedback.labels", |issue, _| {
                issue.labels.join(", ").into()
            })
            .wide(200.)
            .column("admin.feedback.routeLabel", |issue, _| {
                issue.page_path.clone().into()
            })
            .wide(180.)
            .column("admin.audit.when", |issue, cx| {
                when(Some(issue.created_at), cx)
            })
            .by(|issue| issue.created_at)
            .wide(170.)
            .searched("ui.search", window, cx)
            .opens(move |issue, window, cx| opened(issue.id.clone(), window, cx))
            .says("chat", "admin.feedback.empty", None)
        });
        Self { list }
    }
}
impl Sheet for Feedback {
    type Read = ();
    fn read(&self, _: &Route, _: &App) -> Reading<()> {
        nothing()
    }
    fn title(&self, _: Option<&()>, cx: &App) -> SharedString {
        cx.text("admin.feedback.title")
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(cx.text("admin.feedback.lead"))
    }
    fn width(&self) -> f32 {
        1080.
    }
    fn draw(board: &Board<Self>, _: &(), _: &mut Window, _: &mut Context<Board<Self>>) -> Body {
        filling(vec![], board.sheet.list.clone())
    }
    fn again(&mut self, cx: &mut Context<Board<Self>>) {
        self.list.update(cx, |list, cx| list.again(cx));
    }
}

struct One {
    id: String,
}
impl Sheet for One {
    type Read = Issue;
    fn read(&self, _: &Route, _: &App) -> Reading<Issue> {
        let id = self.id.clone();
        reading(move |api| api.call::<FeedbackGet>(&FeedbackGetInput { id }))
    }
    fn title(&self, read: Option<&Issue>, _: &App) -> SharedString {
        read.map(|issue| issue.summary.clone().into())
            .unwrap_or_default()
    }
    fn draw(
        _: &Board<Self>,
        issue: &Issue,
        window: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let labels = issue.labels.iter();
        let labels = labels.map(|label| state(label.clone(), Tone::Plain, cx));
        let rows = vec![
            (
                cx.text("admin.feedback.routeLabel"),
                issue.page_path.clone().into(),
            ),
            (cx.text("admin.audit.who"), reporter(issue, cx)),
            (
                cx.text("admin.audit.when"),
                when(Some(issue.created_at), cx),
            ),
            (cx.text("admin.feedback.id"), issue.id.clone().into()),
        ];
        let mut parts = vec![
            row()
                .flex_wrap()
                .gap(px(6.))
                .children(labels)
                .into_any_element(),
            div().child(issue.description.clone()).into_any_element(),
            facts(rows, cx).into_any_element(),
        ];
        if let Some(address) = &issue.screenshot_data_url {
            let shot = picture(address, window, cx);
            let shot = shot.map(|shot| shot.max_w_full().max_h(px(360.)).rounded(px(6.)));
            let title = cx.text("admin.feedback.screenshotAttached");
            parts.push(
                block(title, None, vec![], cx)
                    .children(shot)
                    .into_any_element(),
            );
        }
        Body::Parts(parts)
    }
}
