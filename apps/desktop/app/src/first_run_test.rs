//! The first window, driven as a person drives it, against a stand-in for a workspace.

use super::*;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use gpui_component::Root;
use ows_client::{
    Unavailable,
    testing::{CODE, INFO, PERSON, answer, workspace},
};
use std::{
    io::{Read, Write},
    net::TcpStream,
    sync::Mutex,
};

/// A keychain of the test's own.
#[derive(Default)]
struct Memory {
    kept: Mutex<Option<Session>>,
    broken: bool,
}
impl Vault for Memory {
    fn keep(&self, session: &Session) -> Result<(), Unavailable> {
        if self.broken {
            return Err(Unavailable);
        }
        *self.kept.lock().unwrap() = Some(session.clone());
        Ok(())
    }
    fn kept(&self) -> Result<Option<Session>, Unavailable> {
        if self.broken {
            Err(Unavailable)
        } else {
            Ok(self.kept.lock().unwrap().clone())
        }
    }
    fn forget(&self) -> Result<(), Unavailable> {
        *self.kept.lock().unwrap() = None;
        Ok(())
    }
}

fn open(
    cx: &mut TestAppContext,
    vault: Arc<Memory>,
    language: Language,
) -> (Entity<FirstRun>, &mut VisualTestContext) {
    open_by(cx, vault, language, None)
}

/// The client as it starts, by a link where there is one.
fn open_by(
    cx: &mut TestAppContext,
    vault: Arc<Memory>,
    language: Language,
    link: Option<Link>,
) -> (Entity<FirstRun>, &mut VisualTestContext) {
    cx.executor().allow_parking();
    cx.update(|cx| {
        gpui_component::init(cx);
        crate::texts();
        Look::parse("google:light").unwrap().apply(cx);
    });
    let services = Services {
        client: Client::default(),
        vault,
        language,
        device: "Mac".into(),
    };
    let mut view = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let first_run = cx.new(|cx| FirstRun::new(services, window, cx));
        if let Some(link) = link {
            first_run.update(cx, |view, cx| view.open_link(link, cx));
        }
        view = Some(first_run.clone());
        Root::new(first_run, window, cx)
    });
    (view.unwrap(), cx)
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    cx.run_until_parked();
    let at = cx
        .debug_bounds(id)
        .unwrap_or_else(|| panic!("no {id} to click"))
        .center();
    cx.simulate_click(at, Modifiers::none());
    cx.run_until_parked();
}

fn enter(cx: &mut VisualTestContext, address: &str) {
    cx.simulate_input(address);
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
}

fn problem(view: &Entity<FirstRun>, cx: &mut VisualTestContext) -> Option<&'static str> {
    view.read_with(cx, |view, _| {
        view.problem.as_ref().map(|problem| problem.text)
    })
}

/// The page's side: reads the question in the address that was opened, and answers it as the browser would.
fn browser(cx: &VisualTestContext, answer: &str) -> String {
    let page = cx.opened_url().unwrap();
    let query = page.split_once("/#/desktop?").unwrap().1;
    let value = |name: &str| {
        query
            .split('&')
            .find_map(|pair| pair.strip_prefix(name)?.strip_prefix('='))
            .unwrap()
            .to_owned()
    };
    let mut stream = TcpStream::connect(("127.0.0.1", value("port").parse().unwrap())).unwrap();
    write!(
        stream,
        "GET /connected?state={}&{answer} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n",
        value("state")
    )
    .unwrap();
    let mut read = String::new();
    stream.read_to_string(&mut read).unwrap();
    read
}

/// Waits for what comes from another thread.
fn until(view: &Entity<FirstRun>, cx: &mut VisualTestContext, done: impl Fn(&FirstRun) -> bool) {
    for _ in 0..200 {
        cx.run_until_parked();
        if view.read_with(cx, |view, _| done(view)) {
            return;
        }
        thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("it did not happen");
}

fn session_answer() -> String {
    answer(
        "200 OK",
        "Set-Cookie: ow_session=secret; HttpOnly; Path=/\r\n",
        PERSON,
    )
}
fn link(address: &Address, account: &str) -> Link {
    Link {
        address: address.clone(),
        account: account.into(),
        code: CODE.into(),
        open: Some("#/drive".into()),
    }
}
fn is_connected(view: &FirstRun) -> bool {
    matches!(view.step, Step::Connected(_))
}

#[gpui::test]
fn a_person_connects_in_the_browser_and_signs_out(cx: &mut TestAppContext) {
    let (address, asked) = workspace(vec![
        answer("200 OK", "", INFO),
        session_answer(),
        answer("200 OK", "", "{}"),
    ]);
    let vault = Arc::new(Memory::default());
    let (view, cx) = open(cx, vault.clone(), Language::English);
    enter(cx, &address.name());
    until(&view, cx, |view| matches!(view.step, Step::Browser { .. }));
    assert!(
        asked
            .recv()
            .unwrap()
            .starts_with("GET /workspace-api/desktop ")
    );
    assert!(
        cx.opened_url().unwrap().starts_with(&address.to_string()),
        "the page opens at the address that was entered"
    );

    assert!(browser(cx, &format!("code={CODE}")).contains("ended=connected"));
    until(&view, cx, is_connected);
    assert!(asked.recv().unwrap().contains(CODE));
    assert!(vault.kept.lock().unwrap().is_some());

    view.update(cx, |view, cx| view.sign_out(cx));
    until(&view, cx, |view| matches!(view.step, Step::Address));
    assert!(asked.recv().unwrap().contains("ow_session=secret"));
    assert!(vault.kept.lock().unwrap().is_none());
}

#[gpui::test]
fn declining_and_cancelling_lead_back_to_the_address(cx: &mut TestAppContext) {
    let (address, _asked) = workspace(vec![answer("200 OK", "", INFO), answer("200 OK", "", INFO)]);
    let (view, cx) = open(cx, Arc::default(), Language::Chinese);
    enter(cx, &address.name());
    until(&view, cx, |view| matches!(view.step, Step::Browser { .. }));
    assert!(browser(cx, "error=declined").contains("ended=declined"));
    until(&view, cx, |view| matches!(view.step, Step::Address));
    assert_eq!(problem(&view, cx), Some("error.declined"));
    assert!(cx.debug_bounds("problem").is_some());

    click(cx, "continue");
    until(&view, cx, |view| matches!(view.step, Step::Browser { .. }));
    click(cx, "cancel");
    assert_eq!(problem(&view, cx), None, "stopping is no error");
    view.read_with(cx, |view, _| assert!(matches!(view.step, Step::Address)));
}

#[gpui::test]
fn a_wrong_address_is_explained(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Arc::default(), Language::English);
    click(cx, "continue");
    assert_eq!(problem(&view, cx), Some("error.empty"));
    cx.simulate_input("not an address");
    cx.run_until_parked();
    assert_eq!(
        problem(&view, cx),
        None,
        "the error goes once the person types"
    );
    click(cx, "continue");
    assert_eq!(problem(&view, cx), Some("error.invalid"));
}

#[gpui::test]
fn an_address_without_encryption_is_asked_about_first(cx: &mut TestAppContext) {
    let (view, cx) = open(cx, Arc::default(), Language::English);
    // A name reserved for documentation: nothing may be sent to it, and nothing is before the person agrees.
    enter(cx, "http://workspace.invalid");
    view.read_with(cx, |view, _| assert!(matches!(view.step, Step::Plain(_))));
    assert!(cx.debug_bounds("connect-plain").is_some());
    click(cx, "cancel");
    view.read_with(cx, |view, _| assert!(matches!(view.step, Step::Address)));
}

#[gpui::test]
fn a_workspace_without_accounts_needs_no_browser(cx: &mut TestAppContext) {
    let (address, _asked) = workspace(vec![answer(
        "200 OK",
        "",
        &INFO.replace("\"signIn\":true", "\"signIn\":false"),
    )]);
    let (view, cx) = open(cx, Arc::default(), Language::English);
    enter(cx, &address.name());
    until(&view, cx, is_connected);
    assert_eq!(cx.opened_url(), None);
}

#[gpui::test]
fn a_link_sends_nothing_before_the_person_agrees(cx: &mut TestAppContext) {
    let (address, asked) = workspace(vec![session_answer()]);
    let (view, cx) = open(
        cx,
        Arc::new(Memory {
            broken: true,
            ..Memory::default()
        }),
        Language::English,
    );
    let link = link(&address, "grace@example.com");
    until(&view, cx, |view| !view.resuming);
    view.update(cx, |view, cx| view.open_link(link.clone(), cx));
    cx.run_until_parked();
    view.read_with(cx, |view, _| assert!(matches!(view.step, Step::Link(_))));
    assert!(asked.try_recv().is_err());

    click(cx, "follow");
    until(&view, cx, is_connected);
    assert!(asked.recv().unwrap().contains(CODE));
    assert!(
        cx.debug_bounds("notice").is_some(),
        "it says that the computer could not keep the session"
    );

    // At the same address again, nothing is asked and the new code is not used.
    view.update(cx, |view, cx| view.open_link(link, cx));
    cx.run_until_parked();
    assert!(view.read_with(cx, |view, _| is_connected(view)));
    assert!(asked.try_recv().is_err());
}

#[gpui::test]
fn a_link_for_another_account_than_it_says_connects_nothing(cx: &mut TestAppContext) {
    let (address, asked) = workspace(vec![session_answer(), answer("200 OK", "", "{}")]);
    let vault = Arc::new(Memory::default());
    let (view, cx) = open(cx, vault.clone(), Language::Chinese);
    let link = link(&address, "ada@example.com");
    until(&view, cx, |view| !view.resuming);
    view.update(cx, |view, cx| view.open_link(link, cx));
    click(cx, "follow");
    until(&view, cx, |view| matches!(view.step, Step::Address));
    assert_eq!(problem(&view, cx), Some("error.anotherAccount"));
    assert!(vault.kept.lock().unwrap().is_none());
    assert!(asked.recv().unwrap().contains(CODE));
    assert!(
        asked.recv().unwrap().contains("/sign-out"),
        "its session is ended again"
    );
}

#[gpui::test]
fn a_link_that_starts_the_client_waits_for_the_last_session(cx: &mut TestAppContext) {
    let (address, asked) = workspace(vec![
        session_answer(),
        answer("200 OK", "", r#"{"principal":{"user":{"id":"grace"}}}"#),
        answer("200 OK", "", "{}"),
    ]);
    let (other, other_asked) = workspace(vec![session_answer()]);
    let session = Client::default()
        .connect(&address, CODE, None)
        .ok()
        .unwrap();
    let vault = Arc::new(Memory {
        kept: Mutex::new(Some(session)),
        broken: false,
    });
    let to = link(&other, "grace@example.com");
    let (view, cx) = open_by(cx, vault.clone(), Language::English, Some(to));
    until(&view, cx, |view| matches!(view.step, Step::Link(_)));
    assert!(
        view.read_with(cx, |view, _| view.before.is_some()),
        "the workspace of the last start is still there to go back to"
    );

    // Going on leaves that workspace, and its session is not left behind.
    click(cx, "follow");
    until(&view, cx, is_connected);
    assert!(other_asked.recv().unwrap().contains(CODE));
    let kept = vault.kept.lock().unwrap().clone().unwrap();
    assert_eq!(*kept.address(), other);
    until(&view, cx, |_| true);
    let left = asked.iter().take(3).last().unwrap();
    assert!(left.starts_with("POST /workspace-api/sign-out "), "{left}");
}

#[gpui::test]
fn the_next_start_remembers_the_person(cx: &mut TestAppContext) {
    let (address, _asked) = workspace(vec![
        session_answer(),
        answer("200 OK", "", r#"{"principal":{"user":{"id":"grace"}}}"#),
        answer("200 OK", "", r#"{"principal":null}"#),
    ]);
    let session = Client::default()
        .connect(&address, CODE, None)
        .ok()
        .unwrap();
    let vault = Arc::new(Memory {
        kept: Mutex::new(Some(session)),
        broken: false,
    });
    let (view, first) = open(cx, vault.clone(), Language::English);
    until(&view, first, is_connected);

    let (view, second) = open(cx, vault.clone(), Language::English);
    until(&view, second, |view| matches!(view.step, Step::Address));
    assert_eq!(problem(&view, second), Some("error.expired"));
    assert!(
        vault.kept.lock().unwrap().is_none(),
        "a session that has ended is not kept"
    );
}

/// Draws each step into a picture, as the system's own fonts and renderer do, for a person to look at:
/// `OWS_PICTURES=<directory> cargo test -p ows-desktop -- --ignored pictures`. Windows has no renderer without a screen.
#[test]
#[ignore = "needs a graphics device and a directory for the pictures"]
fn pictures() {
    let directory = std::path::PathBuf::from(
        std::env::var("OWS_PICTURES").expect("OWS_PICTURES names a directory"),
    );
    std::fs::create_dir_all(&directory).unwrap();
    let https = Address::parse("work.example.com").unwrap();
    let plain = Address::parse("http://192.168.1.20:3010").unwrap();
    let (address, _asked) = workspace(vec![session_answer()]);
    let session = Client::default()
        .connect(&address, CODE, None)
        .ok()
        .unwrap();
    type Drawn<'a> = &'a dyn Fn() -> (Step, Option<Problem>);
    let steps: [(&str, Drawn); 7] = [
        ("address", &|| (Step::Address, None)),
        ("problem", &|| {
            (Step::Address, Some(problem_of(Failure::Untrusted, &https)))
        }),
        ("plain", &|| (Step::Plain(plain.clone()), None)),
        ("browser", &|| {
            (
                Step::Browser {
                    address: https.clone(),
                    page: String::new(),
                },
                None,
            )
        }),
        ("link", &|| {
            (Step::Link(link(&https, "grace@example.com")), None)
        }),
        ("link-plain", &|| {
            (Step::Link(link(&plain, "grace@example.com")), None)
        }),
        ("connected", &|| {
            (
                Step::Connected(Box::new(Connected {
                    address: https.clone(),
                    session: Some(session.clone()),
                    notice: Some("connected.offline"),
                })),
                None,
            )
        }),
    ];
    let looks = [
        ("google:light", Language::English, 880.),
        ("google:dark", Language::Chinese, 880.),
        ("slack.plum:light", Language::Chinese, 420.),
        ("slack:dark", Language::English, 420.),
    ];
    for (look, language, width) in looks {
        // The Mac's platform exists on the main thread alone, and a test runs on another.
        #[cfg(target_os = "macos")]
        let fonts = Arc::new(gpui_platform_apple::AppleTextSystem::new());
        #[cfg(not(target_os = "macos"))]
        let fonts = gpui_platform::current_platform(true).text_system();
        let mut cx = gpui::HeadlessAppContext::with_platform(
            fonts,
            Arc::new(ows_ui::assets::Assets),
            gpui_platform::current_headless_renderer,
        );
        cx.allow_parking();
        cx.update(|cx| {
            gpui_component::init(cx);
            Look::parse(look).unwrap().apply(cx);
        });
        let services = Services {
            client: Client::default(),
            vault: Arc::<Memory>::default(),
            language,
            device: "Mac".into(),
        };
        let mut view = None;
        let window = cx
            .open_window(gpui::size(px(width), px(640.)), |window, cx| {
                let first_run = cx.new(|cx| FirstRun::new(services, window, cx));
                view = Some(first_run.clone());
                cx.new(|cx| Root::new(first_run, window, cx))
            })
            .unwrap();
        let view = view.unwrap();
        cx.simulate_window_scale_factor_change(window.into(), 2.);
        cx.run_until_parked();
        for (name, step) in steps {
            let (step, problem) = step();
            cx.update_entity(&view, |view, cx| {
                view.go(step, cx);
                view.problem = problem;
            });
            cx.run_until_parked();
            cx.update_window(window.into(), |_, window, cx| window.draw(cx).clear(cx))
                .unwrap();
            let file = format!("{name}-{}-{language:?}.png", look.replace([':', '.'], "-"));
            cx.capture_screenshot(window.into())
                .unwrap()
                .save(directory.join(file))
                .unwrap();
        }
        drop(view);
    }
}
