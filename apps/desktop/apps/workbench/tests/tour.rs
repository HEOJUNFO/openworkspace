//! The workbench, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-workbench --test tour --
//! --ignored`.

use jiff::Timestamp;
use ows_client::Api;
use ows_shell::testing::tour;
use ows_ui::{Language, Route, Workspace, tour::Tour};
use std::{
    cell::RefCell,
    sync::{
        Mutex, MutexGuard, PoisonError,
        atomic::{AtomicI64, Ordering},
    },
    time::Duration,
};

#[path = "tour/company.rs"]
mod company;
#[path = "tour/duties.rs"]
mod duties;
#[path = "tour/history.rs"]
mod history;
#[path = "tour/work.rs"]
mod work;

const LIGHT: (&str, Language) = ("slack:light", Language::Chinese);
const DARK: (&str, Language) = ("slack.emerald:dark", Language::English);

/// One walk at a time: they look at the work of one person, and what one makes would change what another counts.
static ONE: Mutex<()> = Mutex::new(());
thread_local! {
    static HELD: RefCell<Option<MutexGuard<'static, ()>>> = const { RefCell::new(None) };
}

fn open(name: &str, (look, language): (&str, Language)) -> Option<Tour> {
    let mine = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    HELD.with_borrow_mut(|held| *held = Some(mine));
    let mut tour = tour(
        name,
        look,
        language,
        (1280., 860.),
        vec![ows_workbench::entry()],
    )?;
    tour.wait("metric drive");
    // Every card has what it shows.
    tour.wait("refresh");
    Some(tour)
}

/// A name nobody else gives to anything.
fn own(what: &str) -> String {
    // Two walks at once begin in the same moment.
    static MADE: AtomicI64 = AtomicI64::new(0);
    let one = MADE.fetch_add(1, Ordering::Relaxed);
    format!(
        "Workbench {what} {}",
        Timestamp::now().as_millisecond() + one
    )
}
fn api(tour: &mut Tour) -> Api {
    tour.update(|_, cx| Workspace::of(cx).api.clone())
}
/// Asks the workspace itself, as the person whose client it is.
fn ask<C: ows_api::Capability>(tour: &mut Tour, input: &C::Input) -> C::Output {
    api(tour).call::<C>(input).expect(C::ID)
}
/// Follows a link, as a message or another app holds it.
fn go(tour: &mut Tour, link: &str) {
    let route = Route::parse(link, "").expect("a place of the workspace");
    tour.update(|window, cx| ows_ui::open(route, window, cx));
}
/// Waits for something that leads out of the workbench, and answers where it led.
fn led(tour: &mut Tour) -> String {
    for _ in 0..80 {
        if let Some(address) = tour.opened().pop() {
            return address;
        }
        tour.pass(Duration::from_millis(100));
    }
    panic!("nothing was opened");
}
/// Scrolls the overview to what may be below the window, or may still be on its way.
fn reach(tour: &mut Tour, name: &str) {
    for at in 1..60 {
        if tour.sees(name) {
            return;
        }
        let back = at % 12 == 0;
        tour.scroll("overview", if back { -3000. } else { 200. });
        tour.pass(Duration::from_millis(200));
    }
    tour.wait(name);
}
