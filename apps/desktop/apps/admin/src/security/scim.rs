//! Security, SCIM provisioning: where another directory writes the organization's people, and the tokens it uses.

use crate::common::*;
use ows_api::identity::{
    ScimTokenCreate, ScimTokenCreateInput, ScimTokenList, ScimTokenListInput, ScimTokenListOutput,
    ScimTokenRevoke, ScimTokenRevokeInput, scim_token_list::Token,
};

pub struct Provisioning {
    settings: Entity<Settings>,
}
impl Made for Provisioning {
    fn new(window: &mut Window, cx: &mut Context<Board<Self>>) -> Self {
        Self {
            settings: Settings::named(&["identity.scim.ownsDepartmentTree"], window, cx),
        }
    }
}

fn create(
    board: &mut Board<Provisioning>,
    window: &mut Window,
    cx: &mut Context<Board<Provisioning>>,
) {
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.identity.scim.tokenNameLabel", "")
            .needed()
            .number("days", "admin.identity.scim.expiresDaysLabel", None::<i64>)
            .help("admin.identity.scim.expiresDaysHint");
    });
    let ask = asking(
        "admin.identity.scim.createDialogTitle",
        "admin.identity.scim.createToken",
        cx,
    );
    let work = |api: &Api, given: &Given| {
        api.call::<ScimTokenCreate>(&ScimTokenCreateInput {
            name: given.text("name"),
            expires_in_days: given.whole("days"),
        })
    };
    board.ask_then(ask, form, window, cx, work, |board, made, window, cx| {
        board.touched(cx);
        let title = with(
            "admin.identity.scim.issuedTitle",
            "name",
            &made.token.name,
            cx,
        );
        let lead = cx.text("admin.identity.scim.issuedOnceWarning");
        let values = vec![
            (
                "copy-secret",
                "admin.identity.scim.bearerTokenLabel",
                made.bearer_token,
            ),
            (
                "copy-address",
                "admin.identity.scim.baseUrlLabel",
                made.base_url,
            ),
        ];
        handed(title, lead, values, window, cx);
    });
}
fn revoke(
    board: &mut Board<Provisioning>,
    token: Token,
    window: &mut Window,
    cx: &mut Context<Board<Provisioning>>,
) {
    let words = (
        with("admin.identity.scim.revokeTitle", "name", &token.name, cx),
        with("admin.identity.scim.revokeNotice", "name", &token.name, cx),
        cx.text("admin.identity.scim.revoke"),
    );
    board.sure(words, true, "ui.saved", window, cx, move |api| {
        api.call::<ScimTokenRevoke>(&ScimTokenRevokeInput {
            id: token.id.clone(),
        })
    });
}

impl Sheet for Provisioning {
    type Read = ScimTokenListOutput;
    const FOLLOWS: &'static [&'static str] = &["identity.scim"];

    fn read(&self, _: &Route, _: &App) -> Reading<ScimTokenListOutput> {
        reading(|api| api.call::<ScimTokenList>(&ScimTokenListInput::default()))
    }
    fn title(&self, _: Option<&ScimTokenListOutput>, cx: &App) -> SharedString {
        cx.text("admin.page.identity.scim")
    }
    fn actions(_: &Board<Self>, _: &ScimTokenListOutput, cx: &mut Context<Board<Self>>) -> Parts {
        vec![first(
            "create",
            "admin.identity.scim.createToken",
            cx,
            create,
        )]
    }
    fn draw(
        board: &Board<Self>,
        found: &ScimTokenListOutput,
        _: &mut Window,
        cx: &mut Context<Board<Self>>,
    ) -> Body {
        let active = found.tokens.iter().any(|token| token.state == "active");
        let owns = Known::setting("identity.scim.ownsDepartmentTree", cx);
        let owns = owns.and_then(|setting| setting.effective.value.as_ref());
        let waits = owns == Some(&Value::Bool(true)) && !active;
        let mut parts = vec![lead("admin.identity.scim.lead", cx)];
        let words = cx.text("admin.identity.scim.endpointLead");
        parts.push(
            block(
                cx.text("admin.identity.scim.endpointHeading"),
                Some(words),
                vec![],
                cx,
            )
            .child(copied("copy-address", found.base_url.clone(), cx))
            .child(quiet(cx.text("admin.identity.scim.idpGuide"), cx))
            .into_any_element(),
        );
        let words = cx.text("admin.identity.scim.deptOwnershipLead");
        parts.push(
            block(
                cx.text("admin.identity.scim.deptOwnershipHeading"),
                Some(words),
                vec![],
                cx,
            )
            .child(board.sheet.settings.clone())
            .children(waits.then(|| {
                let words = cx.text("admin.identity.scim.ownsDepartmentTreeNeedsToken");
                note("info", words, Tone::Look, cx)
            }))
            .into_any_element(),
        );
        let rows: Parts = found
            .tokens
            .iter()
            .map(|token| draw_token(token, cx))
            .collect();
        let none = rows
            .is_empty()
            .then(|| lead("admin.identity.scim.none", cx));
        let words = cx.text("admin.identity.scim.tokensLead");
        parts.push(
            block(
                cx.text("admin.identity.scim.tokensHeading"),
                Some(words),
                vec![],
                cx,
            )
            .children(none)
            .child(lines(rows, cx))
            .into_any_element(),
        );
        Body::Parts(parts)
    }
}

fn draw_token(token: &Token, cx: &mut Context<Board<Provisioning>>) -> AnyElement {
    let said = |label: &str, time: Option<f64>, none: &str, cx: &App| {
        let time = time.map_or_else(|| cx.text(none), |time| when(Some(time), cx));
        SharedString::from(format!("{} {time}", cx.text(label)))
    };
    let never = "admin.identity.scim.never";
    let under = vec![
        SharedString::from(format!("{}\u{2026}", token.prefix)),
        said(
            "admin.identity.scim.colCreated",
            Some(token.created_at),
            never,
            cx,
        ),
        said(
            "admin.identity.scim.colLastUsed",
            token.last_used_at,
            never,
            cx,
        ),
        said(
            "admin.identity.scim.colExpires",
            token.expires_at,
            never,
            cx,
        ),
    ];
    let active = token.state == "active";
    let words = cx.text(&format!("admin.identity.scim.state.{}", token.state));
    let tone = if active { Tone::Good } else { Tone::Plain };
    let mut back: Parts = vec![state(words, tone, cx).into_any_element()];
    if active {
        let mine = token.clone();
        back.push(
            press("revoke", "admin.identity.scim.revoke", cx)
                .small()
                .on_click(cx.listener(move |board, _, window, cx| {
                    revoke(board, mine.clone(), window, cx);
                }))
                .into_any_element(),
        );
    }
    let icon = front("key", cx);
    line(Some(icon), token.name.clone(), under, back, cx).into_any_element()
}
