//! A flow made from nothing, changed in every way the chart and the panel have, and thrown away again.

use crate::begin;
use ows_ui::{Language, tour::Tour};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A name nobody else gives, so that a tour throws away only what it made.
pub fn own_name(what: &str) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let second = now.map(|time| time.as_secs()).unwrap_or_default();
    format!("Tour of flows {what} {second}")
}

/// Begins a flow from nothing and names it.
pub fn make(tour: &mut Tour, what: &str) -> String {
    tour.wait("scratch");
    tour.click("scratch");
    tour.wait("flow-name");
    let name = own_name(what);
    tour.click("flow-name");
    tour.keys("secondary-a");
    tour.write(&name);
    tour.keys("enter");
    name
}
/// Puts a step in at a place of the chart, found by the words typed.
pub fn add(tour: &mut Tour, place: &str, words: &str, entry: &str) {
    tour.wait(&format!("place {place}"));
    tour.click(&format!("place {place}"));
    tour.wait("search-steps");
    tour.click("search-steps");
    tour.write(words);
    tour.wait(&format!("entry {entry}"));
    tour.click(&format!("entry {entry}"));
    tour.wait_gone("add-step");
}
/// Fills a field.
pub fn fill(tour: &mut Tour, name: &str, words: &str) {
    tour.click(name);
    tour.keys("secondary-a");
    tour.write(words);
}
pub fn throw_away(tour: &mut Tour) {
    tour.click("more");
    tour.wait("trash");
    tour.click("trash");
    tour.wait("place mine");
}

fn edit(look: &str, language: Language) {
    let Some(mut tour) = begin("flows-edit", look, language) else {
        return;
    };
    make(&mut tour, "editing");
    tour.shot("empty");
    tour.click("place /do#0");
    tour.wait("search-steps");
    tour.shot("library");
    println!("{:?}", tour.names());
    tour.keys("escape");
    add(&mut tour, "/do#0", "to-do", "todos.todo.create");
    tour.pass(Duration::from_millis(1500));
    tour.shot("step");
    println!("{:?}", tour.names());
    throw_away(&mut tour);
}

#[test]
#[ignore = "needs a workspace that runs"]
fn editing_light_in_english() {
    edit("slack:light", Language::English);
}
