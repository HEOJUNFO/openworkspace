//! The client from the address to the workspace and out again, with a person's own browser between: `OWS_TOUR` names a
//! workspace that runs, and `OWS_TOUR_BROWSER` a program that opens the page it is given, signed in, and agrees there.

use super::*;
use gpui::AppContext;
use ows_client::{Client, Session, Unavailable, Vault, testing::Relay};
use ows_ui::{Language, tour::Tour};
use std::{
    process::Command,
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct Memory(Mutex<Option<Session>>);
impl Vault for Memory {
    fn keep(&self, session: &Session) -> Result<(), Unavailable> {
        *self.0.lock().unwrap() = Some(session.clone());
        Ok(())
    }
    fn kept(&self) -> Result<Option<Session>, Unavailable> {
        Ok(self.0.lock().unwrap().clone())
    }
    fn forget(&self) -> Result<(), Unavailable> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

fn open(
    name: &str,
    language: Language,
    vault: &Arc<Memory>,
    store: &Store,
) -> (Tour, Entity<Home>) {
    crate::texts();
    ows_shell::init();
    let services = Services {
        client: Client::default(),
        vault: vault.clone(),
        language,
        device: "Mac".into(),
    };
    let (store, mut home) = (store.clone(), None);
    let tour = Tour::open(
        name,
        "slack:light",
        language,
        (1180., 760.),
        |window, cx| {
            ows_shell::keys(cx);
            let view = cx.new(|cx| Home::new(services, store, window, cx));
            home = Some(view.clone());
            view
        },
    );
    (tour, home.unwrap())
}

#[test]
#[ignore = "needs a workspace that runs, and a browser"]
fn from_the_address_to_the_workspace_and_out() {
    let Ok(address) = std::env::var("OWS_TOUR") else {
        return;
    };
    let browser = std::env::var("OWS_TOUR_BROWSER").expect("OWS_TOUR_BROWSER names a program");
    let (vault, store) = (Arc::<Memory>::default(), Store::in_memory());
    let (mut tour, home) = open("connect", Language::Chinese, &vault, &store);
    tour.click("address");
    tour.shot("1-address");
    tour.write(address.strip_prefix("http://").expect("without encryption"));
    tour.keys("enter");
    let page = tour.until("the browser", |cx| home.read(cx).first_run.read(cx).page());
    tour.shot("2-browser");
    let agreed = Command::new(browser).arg(&page).status().unwrap();
    assert!(agreed.success(), "the browser agrees");
    tour.wait("online");
    tour.shot("3-workspace");
    assert!(vault.0.lock().unwrap().is_some(), "the session is kept");

    // The next start opens the workspace at once, and nobody is asked.
    drop((tour, home));
    let (mut tour, home) = open("connect-again", Language::English, &vault, &store);
    tour.wait("online");
    tour.shot("4-next-start");
    tour.click("me");
    tour.click("settings account");
    tour.click("sign-out");
    tour.wait("confirm");
    tour.shot("5-sign-out");
    tour.keys("enter");
    tour.wait("address");
    tour.shot("6-signed-out");
    assert!(
        vault.0.lock().unwrap().is_none(),
        "the computer forgot the session"
    );
    drop(home);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn without_a_network() {
    let Some((address, cookie)) = Tour::at() else {
        return;
    };
    let relay = Relay::to(address.strip_prefix("http://").expect("without encryption"));
    let session = ows_client::testing::session(relay.address.clone(), &cookie);
    let (vault, store) = (
        Arc::new(Memory(Mutex::new(Some(session)))),
        Store::in_memory(),
    );
    let (mut tour, home) = open("offline", Language::English, &vault, &store);
    tour.wait("online");
    tour.click("card tasks");
    tour.wait("list Globex renewal · Demo");
    tour.click("list Globex renewal · Demo");
    tour.shot("1-with-network");

    // The network goes: what is shown stays, and the bar says that it is not connected.
    relay.cut();
    tour.wait("offline");
    assert!(tour.sees("list Globex renewal · Demo"));
    tour.shot("2-network-gone");

    // A start without it shows what was last read.
    drop((tour, home));
    let (mut tour, home) = open("offline-start", Language::Chinese, &vault, &store);
    tour.wait("offline");
    tour.click("card tasks");
    tour.wait("list Globex renewal · Demo");
    tour.shot("3-start");

    // It is back: the client connects by itself.
    relay.mend();
    tour.wait("online");
    tour.pass(std::time::Duration::from_secs(1));
    tour.shot("4-back");
    drop(home);
}
