//! "Signing in and security": the person's own passkeys, password and second step, and the browsers in which they may
//! open protected files. A passkey is made by a browser, which holds its key, so that part opens there.

use crate::{code::code, common::*};
use gpui_component::ActiveTheme;
use ows_api::identity::{
    AccountGet, AccountGetInput, AccountGetOutput as Account, BrowserList, BrowserListInput,
    PasskeyRemove, PasskeyRemoveInput, PasskeyRename, PasskeyRenameInput, PasswordRemove,
    PasswordRemoveInput, SecondstepDisable, SecondstepDisableInput, account_get::Passkey,
    browser_list::Browser,
};
use serde::Deserialize;
use serde_json::json;

/// What takes a secret of the person is a plain route and no capability, so that no program is offered it.
const PASSWORD: &str = "/workspace-api/account/password";
const SECOND_STEP: &str = "/workspace-api/account/second-step";

#[derive(Default)]
pub struct Security {
    /// The key of a second step that is being set up. It is on this screen alone, until the first code proves it.
    setup: Option<Setup>,
}
pub struct Read {
    /// Nothing for an account that signs in another way, such as through the organization's own directory.
    account: Option<Account>,
    browsers: Option<Vec<Browser>>,
}
/// The key of a second step, which the workspace gives once.
#[derive(Clone, Deserialize)]
struct Setup {
    secret: String,
    uri: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Codes {
    recovery_codes: Vec<String>,
}
type Page = Board<Security>;

fn text(id: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.identity.security.{id}"))
}
fn at_browsers(id: &str, cx: &App) -> SharedString {
    cx.text(&format!("admin.identity.browsers.{id}"))
}
/// What an account without a way in of the workspace's own is refused is no failure of the page.
fn if_any<T>(answer: Answer<T>) -> Answer<Option<T>> {
    match answer {
        Ok(answer) => Ok(Some(answer)),
        Err(CallError::Refused(_)) => Ok(None),
        Err(error) => Err(error),
    }
}

impl Security {
    pub fn new(_: &mut Window, _: &mut Context<Page>) -> Self {
        Self::default()
    }
}
impl Sheet for Security {
    type Read = Read;
    const FOLLOWS: &'static [&'static str] = &["identity."];

    fn read(&self, _: &Route, _: &App) -> Reading<Read> {
        reading(|api| {
            let browsers = if_any(api.call::<BrowserList>(&BrowserListInput {}))?;
            Ok(Read {
                account: if_any(api.call::<AccountGet>(&AccountGetInput {}))?,
                browsers: browsers.map(|found| found.browsers),
            })
        })
    }
    fn title(&self, _: Option<&Read>, cx: &App) -> SharedString {
        text("title", cx)
    }
    fn lead(&self, cx: &App) -> Option<SharedString> {
        Some(text("lead", cx))
    }
    fn tab_of<'a>(&self, _: &'a Route) -> &'a str {
        ""
    }
    fn draw(board: &Page, read: &Read, _: &mut Window, cx: &mut Context<Page>) -> Body {
        let mut parts = vec![];
        match &read.account {
            Some(account) => {
                parts.extend(account.bound_to.as_ref().map(|provider| {
                    let id = "admin.identity.security.boundTo";
                    let words = with(id, "provider", provider, cx);
                    note("info", words, Tone::Plain, cx).into_any_element()
                }));
                parts.push(draw_passkeys(&account.passkeys, cx));
                parts.push(draw_password(account, cx));
                parts.push(draw_second_step(account, board.sheet.setup.as_ref(), cx));
            }
            None => {
                let words = text("notOwn", cx);
                parts.push(note("info", words, Tone::Plain, cx).into_any_element());
            }
        }
        parts.push(draw_browsers(read.browsers.as_deref(), cx));
        Body::Parts(parts)
    }
}

fn draw_passkeys(passkeys: &[Passkey], cx: &mut Context<Page>) -> AnyElement {
    let rows = passkeys.iter().map(|passkey| {
        let id = passkey.id.clone();
        let created = with(
            "admin.identity.security.created",
            "date",
            day(Some(passkey.created_at), cx),
            cx,
        );
        let used = passkey.used_at.map(|at| {
            let date = day(Some(at), cx);
            with("admin.identity.security.lastUsed", "date", date, cx)
        });
        let under = match used {
            Some(used) => format!("{created} \u{b7} {used}").into(),
            None => created,
        };
        let (one, other) = (passkey.clone(), passkey.clone());
        let rename = Button::new(SharedString::from(format!("rename-{id}")))
            .label(text("rename", cx))
            .on_click(cx.listener(move |board, _, window, cx| rename(board, &one, window, cx)))
            .named(format!("rename {}", passkey.name));
        let remove = Button::new(SharedString::from(format!("remove-{id}")))
            .label(text("remove", cx))
            .on_click(cx.listener(move |board, _, window, cx| {
                let name = other.name.clone();
                let words = (
                    with("admin.identity.security.removeOf", "name", name, cx),
                    cx.text("admin.security.passkeyLead"),
                    text("remove", cx),
                );
                let input = PasskeyRemoveInput {
                    id: other.id.clone(),
                };
                let said = "admin.security.passkeyGone";
                board.sure(words, true, said, window, cx, move |api| {
                    api.call::<PasskeyRemove>(&input)
                });
            }))
            .named(format!("remove {}", passkey.name));
        let back = vec![rename.into_any_element(), remove.into_any_element()];
        line(
            Some(front("key", cx)),
            passkey.name.clone(),
            Some(under),
            back,
            cx,
        )
        .into_any_element()
    });
    let mut rows: Parts = rows.collect();
    if rows.is_empty() {
        let none = cx.text("admin.security.noPasskeys");
        rows.push(line(None, none, None, vec![], cx).into_any_element());
    }
    let create = also("passkey", "admin.security.createPasskey", cx, |_, _, cx| {
        open_in_browser(&Route::of(["security"]), cx);
    });
    block(
        text("passkeys", cx),
        Some(text("passkeysLead", cx)),
        vec![create],
        cx,
    )
    .child(lines(rows, cx))
    .child(quiet(cx.text("admin.security.passkeyInBrowser"), cx))
    .into_any_element()
}
fn rename(board: &mut Page, passkey: &Passkey, window: &mut Window, cx: &mut Context<Page>) {
    let id = passkey.id.clone();
    let form = Form::new(window, cx, |form| {
        form.line("name", "admin.identity.security.passkeyName", &passkey.name)
            .needed();
    });
    let ask = asking("admin.identity.security.rename", "ui.save", cx);
    board.ask(ask, form, "ui.saved", window, cx, move |api, given| {
        api.call::<PasskeyRename>(&PasskeyRenameInput {
            id: id.clone(),
            name: given.text("name"),
        })
    });
}

fn draw_password(account: &Account, cx: &mut Context<Page>) -> AnyElement {
    let has = account.password.is_some();
    let label = if has {
        "changePassword"
    } else {
        "choosePassword"
    };
    let label = format!("admin.identity.security.{label}");
    let mut actions = vec![also("password", &label, cx, move |board, window, cx| {
        choose_password(board, has, window, cx);
    })];
    if has {
        let label = "admin.identity.security.removePassword";
        actions.push(also("no-password", label, cx, |board, window, cx| {
            let words = (
                text("removePassword", cx),
                cx.text("admin.security.passwordLead"),
                text("removePassword", cx),
            );
            let said = "admin.security.passwordGone";
            board.sure(words, true, said, window, cx, |api| {
                api.call::<PasswordRemove>(&PasswordRemoveInput {})
            });
        }));
    }
    let changed = account.password.as_ref().map(|password| {
        let date = day(password.changed_at, cx);
        with(
            "admin.identity.security.passwordChangedOn",
            "date",
            date,
            cx,
        )
    });
    let said = changed.unwrap_or_else(|| text("noPassword", cx));
    block(text("password", cx), Some(said), actions, cx).into_any_element()
}
fn choose_password(board: &mut Page, has: bool, window: &mut Window, cx: &mut Context<Page>) {
    let form = Form::new(window, cx, |form| {
        if has {
            form.secret("current", "admin.identity.security.currentPassword")
                .needed();
        }
        form.secret("new", "admin.identity.security.newPassword")
            .needed()
            .help("admin.security.passwordHint")
            .secret("again", "admin.security.passwordAgain")
            .needed();
    });
    let wrong = cx.text("admin.security.passwordsDiffer");
    let title = if has {
        "changePassword"
    } else {
        "choosePassword"
    };
    let title = format!("admin.identity.security.{title}");
    let ask = asking(&title, "ui.save", cx);
    let said = "admin.security.passwordSaved";
    board.ask(ask, form, said, window, cx, move |api, given| {
        let new = given.text("new");
        if new != given.text("again") {
            return Err(gone(wrong.clone()));
        }
        let mut input = json!({ "password": new });
        if let Some(current) = given.some("current") {
            input["current"] = json!(current);
        }
        api.put::<Value>(PASSWORD, &input).map(|_| ())
    });
}

fn draw_second_step(
    account: &Account,
    setup: Option<&Setup>,
    cx: &mut Context<Page>,
) -> AnyElement {
    if let Some(setup) = setup {
        return draw_setup(setup, cx);
    }
    let (said, action) = match &account.second_step {
        Some(step) => {
            let given = [
                ("date", day(step.since, cx).to_string().into()),
                ("count", step.recovery_codes_left.unwrap_or_default().into()),
            ];
            let said = cx.text_with("admin.identity.security.twoStepOn", &given);
            let label = "admin.identity.security.turnOff";
            let off = also("second-step-off", label, cx, |board, window, cx| {
                let words = (
                    cx.text("admin.security.stepOffTitle"),
                    cx.text("admin.security.stepOffLead"),
                    text("turnOff", cx),
                );
                let said = "admin.security.stepOff";
                board.sure(words, true, said, window, cx, |api| {
                    api.call::<SecondstepDisable>(&SecondstepDisableInput {})
                });
            });
            (said, Some(off))
        }
        // The step belongs to a password: a passkey proves both at once.
        None if account.password.is_none() => (text("twoStepNeedsPassword", cx), None),
        None => {
            let label = "admin.identity.security.setUp";
            let set_up = also("second-step", label, cx, |board, window, cx| {
                let work = |api: &Api| api.post::<Setup>(SECOND_STEP, &json!({}));
                board.act_then(window, cx, work, |board, setup, _, cx| {
                    board.sheet.setup = Some(setup);
                    cx.notify();
                });
            });
            (text("twoStepOff", cx), Some(set_up))
        }
    };
    let actions = action.into_iter().collect();
    block(text("twoStep", cx), Some(said), actions, cx).into_any_element()
}
/// The key, as a picture for the phone and as text for a program on this computer.
fn draw_setup(setup: &Setup, cx: &mut Context<Page>) -> AnyElement {
    let uri = setup.uri.clone();
    let actions = vec![
        also("cancel-step", "ui.cancel", cx, |board, _, cx| {
            board.sheet.setup = None;
            cx.notify();
        }),
        also(
            "open-step",
            "admin.identity.security.openInApp",
            cx,
            move |_, _, cx| {
                cx.open_url(&uri);
            },
        ),
        first("code", "admin.security.enterCode", cx, confirm),
    ];
    let uri = covered(setup.uri.clone());
    let picture = code(&uri, 200., cx.text("admin.security.scan"), cx);
    block(text("twoStep", cx), Some(text("scanLead", cx)), actions, cx)
        .children(picture.map(|picture| row().child(picture)))
        .child(copied_secret("step-key", setup.secret.clone(), cx))
        .into_any_element()
}
/// Asks for the first code the phone makes, which turns the step on, and shows the codes for the day it is lost.
fn confirm(board: &mut Page, window: &mut Window, cx: &mut Context<Page>) {
    let form = Form::new(window, cx, |form| {
        form.line("code", "admin.security.enterCode", "").needed();
    });
    let ask = asking(
        "admin.identity.security.twoStep",
        "admin.identity.security.turnOn",
        cx,
    );
    let work = |api: &Api, given: &Given| {
        let input = json!({ "code": given.text("code").trim() });
        api.put::<Codes>(SECOND_STEP, &input)
    };
    board.ask_then(ask, form, window, cx, work, |board, codes, window, cx| {
        board.sheet.setup = None;
        let title = text("backupCodes", cx);
        let all = codes.recovery_codes.join("\n");
        tell(
            title,
            520.,
            move |_, cx| {
                shown_once(text("backupCodesLead", cx), all.clone(), cx)
                    .font_family(cx.theme().mono_font_family.clone())
                    .into_any_element()
            },
            window,
            cx,
        );
    });
}

fn draw_browsers(browsers: Option<&[Browser]>, cx: &mut Context<Page>) -> AnyElement {
    let manage = also(
        "browsers",
        "admin.security.manageBrowsers",
        cx,
        |_, _, cx| {
            open_in_browser(&Route::of(["security"]), cx);
        },
    );
    let part = |actions, cx: &App| {
        block(
            at_browsers("title", cx),
            Some(at_browsers("lead", cx)),
            actions,
            cx,
        )
    };
    let Some(browsers) = browsers else {
        let none = quiet(at_browsers("unavailable", cx), cx);
        return part(vec![], cx).child(none).into_any_element();
    };
    if browsers.is_empty() {
        let none = quiet(at_browsers("none", cx), cx);
        return part(vec![], cx).child(none).into_any_element();
    }
    let rows = browsers.iter().map(|browser| {
        let given = [
            ("name", browser.name.clone().into()),
            ("system", browser.system.clone().into()),
        ];
        let name = cx.text_with("admin.identity.browsers.name", &given);
        let has = |state: &str| browser.approvals.iter().any(|one| one.state == state);
        let (words, tone) = if let Some(at) = browser.revoked_at {
            let date = when(Some(at), cx);
            let words = with("admin.identity.browsers.revoked", "date", date, cx);
            (words, Tone::Plain)
        } else if has("approved") {
            (at_browsers("approved", cx), Tone::Good)
        } else if has("pending") {
            (at_browsers("waiting", cx), Tone::Look)
        } else {
            (at_browsers("notApproved", cx), Tone::Plain)
        };
        let key = at_browsers(
            if browser.hardware {
                "hardware"
            } else {
                "software"
            },
            cx,
        );
        let date = when(Some(browser.verified_at), cx);
        let verified = with("admin.identity.browsers.verified", "date", date, cx);
        let under = format!("{key} \u{b7} {verified}");
        let back = vec![state(words, tone, cx).into_any_element()];
        line(
            Some(front("computer", cx)),
            name,
            Some(under.into()),
            back,
            cx,
        )
        .into_any_element()
    });
    let rows: Parts = rows.collect();
    part(vec![manage], cx)
        .child(lines(rows, cx))
        .child(quiet(cx.text("admin.security.browsersInBrowser"), cx))
        .into_any_element()
}
