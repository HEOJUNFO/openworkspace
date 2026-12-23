//! Knowledge, walked through as a person: `OWS_TOUR=… OWS_TOUR_COOKIE=… cargo test -p ows-knowledge --test tour --
//! --ignored`. `OWS_TOUR_MODEL` is the address of `tests/support/model-stub.mjs`, where the workspace asks it.

use ows_client::{
    Address, Api, Client,
    transfer::{self, Destination},
};
use ows_shell::testing::tour;
use ows_ui::{Language, Route, open, tour::Tour};
use serde_json::{Value, json};
use std::{
    io::{Read, Write},
    net::TcpStream,
    time::Duration,
};

const SETTLE: Duration = Duration::from_millis(600);

fn begin(name: &str, look: &str, language: Language) -> Option<Tour> {
    let mut tour = tour(
        name,
        look,
        language,
        (1280., 800.),
        vec![ows_knowledge::entry()],
    )?;
    tour.update(|window, cx| open(Route::of(["knowledge"]), window, cx));
    tour.wait("place search");
    Some(tour)
}

fn me() -> Api {
    let variable = |name| std::env::var(name).unwrap();
    let cookie = std::fs::read_to_string(variable("OWS_TOUR_COOKIE")).unwrap();
    let address = Address::parse(&variable("OWS_TOUR")).unwrap().unencrypted();
    Api::with_cookie(&Client::default(), address, cookie.trim(), "en-US")
}
fn call(api: &Api, id: &str, input: Value) -> Value {
    api.call_value(id, &input)
        .unwrap_or_else(|error| panic!("{id}: {error:?}"))
}

/// What the stand-in for a model says to the next question.
fn next_answer(answer: Value) -> bool {
    let Ok(address) = std::env::var("OWS_TOUR_MODEL") else {
        return false;
    };
    let post = |path: &str, body: String| {
        let mut to = TcpStream::connect(&address).unwrap();
        let length = body.len();
        write!(
            to,
            "POST /stub/{path} HTTP/1.1\r\nHost: {address}\r\nContent-Type: application/json\r\n\
             Content-Length: {length}\r\nConnection: close\r\n\r\n{body}"
        )
        .unwrap();
        let mut said = String::new();
        to.read_to_string(&mut said).unwrap();
        assert!(said.starts_with("HTTP/1.1 2"), "{said}");
    };
    post("reset", String::new());
    let answers = json!([{ "text": answer.to_string() }]);
    post(
        "script",
        json!({ "model": "gpt-4.1", "responses": answers }).to_string(),
    );
    true
}

/// A file with a word nobody else has, a to-do with the same one, and the word itself. They are gone with this.
struct Made {
    word: String,
    file: String,
    todo: String,
}
impl Made {
    fn new(api: &Api) -> Self {
        let now = std::time::SystemTime::UNIX_EPOCH.elapsed().unwrap();
        let word = format!("quartz{}", now.as_millis() % 100_000_000);
        let path = std::env::temp_dir().join(format!("{word} plan.md"));
        let text = format!("The budget of {word} is 4200 for the spring.\n\nLeave at nine.");
        std::fs::write(&path, text).unwrap();
        let to = Destination {
            name: Some(format!("Knowledge tour {word}.md")),
            media_type: Some("text/markdown".to_owned()),
            ..Default::default()
        };
        let file = transfer::upload(api, &path, &to, |_, _| true)
            .unwrap()
            .unwrap();
        std::fs::remove_file(path).unwrap();
        let todo = json!({ "title": format!("Knowledge tour: order the {word} tiles") });
        let todo = call(api, "todos.item.create", todo);
        let made = Self {
            word: word.clone(),
            file,
            todo: todo["id"].as_str().unwrap().to_owned(),
        };
        // The workspace reads what is in a file a moment after it arrived.
        let found = (0..60).any(|_| {
            std::thread::sleep(Duration::from_secs(1));
            let found = call(api, "knowledge.search", json!({ "query": word })).to_string();
            found.contains("4200") && found.contains("tiles")
        });
        assert!(found, "the workspace never found {word}");
        made
    }
    fn remove(&self, api: &Api) {
        call(api, "todos.item.delete", json!({ "item": self.todo }));
        let path = format!("/workspace-api/files/{}", self.file);
        let _: Value = api.patch(&path, &json!({ "trashedAt": 1 })).unwrap();
        let _: Value = api.delete(&path).unwrap();
    }
}

fn until(tour: &mut Tour, what: &str, done: impl Fn(&mut Tour) -> bool) {
    for _ in 0..200 {
        if done(tour) {
            return;
        }
        tour.pass(Duration::from_millis(60));
    }
    tour.shot("lost");
    panic!("{what}: never; there are {:?}", tour.names());
}

fn choose(tour: &mut Tour, field: &str, value: &str) {
    tour.click(field);
    tour.wait(&format!("choose {value}"));
    tour.click(&format!("choose {value}"));
    tour.pass(SETTLE);
}

fn search(look: &str, language: Language) {
    let Some(mut tour) = begin("knowledge-search", look, language) else {
        return;
    };
    let api = me();
    let made = Made::new(&api);
    let word = &made.word;
    tour.pass(SETTLE);
    tour.shot("nothing-searched");
    tour.click("find");
    tour.write(word);
    tour.wait("source drive.file");
    let source = |tour: &mut Tour| {
        let names = tour.names();
        names
            .iter()
            .filter(|name| name.starts_with("result "))
            .count()
    };
    until(&mut tour, "both are found", |tour| source(tour) >= 2);
    tour.pass(SETTLE);
    tour.shot("found");
    tour.click("source todos.item");
    until(&mut tour, "the to-do alone", |tour| source(tour) == 1);
    tour.shot("todos-alone");
    tour.click("source all");
    until(&mut tour, "both again", |tour| source(tour) >= 2);
    tour.click("more-filters");
    tour.wait("date");
    choose(&mut tour, "date", "today");
    choose(&mut tour, "field", "body");
    tour.shot("filters");
    choose(&mut tour, "date", "custom");
    tour.wait("from");
    tour.shot("days");
    tour.click("clear-filters");
    until(&mut tour, "both once more", |tour| source(tour) >= 2);
    // The model names the third of what it was given, which is the first and only source of its answer.
    let answer = "The budget is **4200** for the spring [3].";
    let answer = json!({ "found": true, "answer": answer, "used": [3] });
    if next_answer(answer) {
        tour.wait("ask");
        tour.click("ask");
        tour.wait("answer");
        tour.pass(Duration::from_millis(1500));
        tour.shot("answer");
        // Both the answer and what was found can be reported; the first of them is told here.
        tour.click("report");
        tour.wait("wrong inaccurate");
        tour.pass(Duration::from_millis(500));
        tour.click("wrong inaccurate");
        tour.click("note");
        tour.write("It was 4300.");
        tour.shot("report");
        tour.click("confirm");
        let told = tour.until("the problem is told", |_| {
            let told = call(&api, "copilot.feedback.list", json!({ "limit": 10 }));
            let told = told["items"].as_array().unwrap().clone();
            let about = made.word.clone();
            told.into_iter()
                .find(|one| one["outputId"].as_str().unwrap().contains(&about))
        });
        assert_eq!(told["note"], "It was 4300.");
        call(&api, "copilot.feedback.delete", json!({ "id": told["id"] }));
        tour.pass(Duration::from_millis(500));
    }
    tour.click("find");
    tour.keys("secondary-a");
    tour.write("zzxxqqnothing");
    tour.wait("empty");
    tour.shot("nothing-found");
    made.remove(&api);
}

#[test]
#[ignore = "walks through a running workspace"]
fn search_in_english() {
    search("google:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn search_in_chinese() {
    search("slack:dark", Language::Chinese);
}

fn notebooks(look: &str, language: Language) {
    let Some(mut tour) = begin("knowledge-notebooks", look, language) else {
        return;
    };
    let api = me();
    let made = Made::new(&api);
    let word = &made.word;
    let name = format!("Knowledge tour {word}");
    tour.click("new-notebook");
    tour.wait("title");
    tour.pass(SETTLE);
    tour.click("title");
    tour.write(&name);
    tour.click("description");
    tour.write("What the spring costs");
    tour.shot("new");
    tour.click("confirm");
    tour.wait(&format!("notebook {name}"));
    tour.wait("add-source");
    tour.pass(SETTLE);
    tour.shot("empty");

    // A source from the workspace, and one that is pasted.
    tour.click("add-source");
    tour.wait("source-query");
    tour.pass(SETTLE);
    tour.click("source-query");
    tour.write(word);
    tour.keys("enter");
    let add = format!("add The budget of {word}");
    let add: String = add.chars().take(44).collect();
    until(&mut tour, "the file is found", |tour| {
        tour.names().iter().any(|name| name.starts_with(&add))
    });
    tour.pass(SETTLE);
    tour.shot("adding");
    let names = tour.names();
    let add = names.iter().find(|name| name.starts_with(&add)).unwrap();
    let add = add.clone();
    tour.click(&add);
    tour.pass(Duration::from_millis(1500));
    tour.click("from-note");
    tour.wait("note-title");
    tour.click("note-title");
    tour.write("Said on the phone");
    tour.click("note-content");
    tour.write("The tiles arrive on the third of March.");
    tour.shot("adding-note");
    tour.click("add-note");
    tour.wait("use Said on the phone");
    tour.wait_gone("note-title");
    tour.pass(SETTLE);
    tour.shot("sources");

    // Only what is ticked is used.
    tour.click("use Said on the phone");
    tour.pass(SETTLE);
    tour.shot("one-left-out");
    tour.click("use Said on the phone");
    let answer = "The budget is **4200** [1]. The tiles arrive on the third of March [2].";
    if next_answer(json!({ "found": true, "answer": answer, "used": [1, 2] })) {
        tour.click("question");
        tour.write("What does it cost, and when do the tiles arrive?");
        tour.keys("enter");
        tour.wait("citation 1");
        tour.pass(SETTLE);
        tour.shot("answer");
        next_answer(json!({
            "title": "The spring", "used": [1],
            "content": "## Money\n\nThe budget is **4200** [1].\n\n## Days\n\n- Leave at nine [1]",
        }));
        tour.click("notes");
        tour.wait("brief briefing");
        tour.click("brief briefing");
        tour.wait("note briefing");
        tour.pass(SETTLE);
        tour.shot("briefing");
    }

    // Its name, a source and the notebook itself go again.
    tour.click("notebook-more");
    tour.wait("rename");
    tour.shot("menu");
    tour.click("rename");
    tour.wait("title");
    tour.pass(SETTLE);
    tour.click("title");
    tour.keys("secondary-a");
    let renamed = format!("{name}, renamed");
    tour.write(&renamed);
    tour.keys("enter");
    tour.wait(&format!("notebook {renamed}"));
    tour.wait_gone("confirm");
    tour.pass(SETTLE);
    tour.click("remove Said on the phone");
    tour.wait_gone("use Said on the phone");
    tour.shot("renamed");
    tour.right_click(&format!("notebook {renamed}"));
    tour.wait("delete");
    tour.click("delete");
    tour.wait("confirm");
    tour.pass(SETTLE);
    tour.shot("delete");
    tour.click("confirm");
    tour.wait_gone(&format!("notebook {renamed}"));
    tour.wait("find");
    made.remove(&api);
}

#[test]
#[ignore = "walks through a running workspace"]
fn notebooks_in_english() {
    notebooks("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn notebooks_in_chinese() {
    notebooks("google:dark", Language::Chinese);
}

fn people(look: &str, language: Language) {
    let api = std::env::var("OWS_TOUR_MODEL").map(|_| me());
    // Only my own workspace suggests people. There, a to-do says what Ada works on.
    let todo = api.as_ref().map(|api| {
        let title = json!({ "title": "Knowledge tour: plan the harbour budget" });
        let todo = call(api, "todos.item.create", title);
        std::thread::sleep(Duration::from_secs(5));
        todo["id"].clone()
    });
    let Some(mut tour) = begin("knowledge-people", look, language) else {
        return;
    };
    tour.update(|window, cx| open(Route::of(["knowledge", "people"]), window, cx));
    tour.wait("about");
    tour.pass(SETTLE);
    tour.shot("mine");
    let hide = "hide Knowledge tour: plan the harbour budget";
    if todo.is_ok() {
        tour.wait("place people");
        tour.click(hide);
        tour.pass(Duration::from_millis(1200));
        tour.shot("hidden");
    }
    tour.click("about");
    tour.write("harbour");
    tour.keys("enter");
    if todo.is_ok() {
        tour.wait("nobody");
        tour.shot("nobody");
        tour.click(hide);
        tour.pass(Duration::from_millis(1200));
        tour.click("find-people");
        tour.wait("colleague Ada Lovelace");
    }
    tour.pass(SETTLE);
    tour.shot("found");
    if let (Ok(api), Ok(todo)) = (&api, &todo) {
        call(api, "todos.item.delete", json!({ "item": todo }));
    }
}

#[test]
#[ignore = "walks through a running workspace"]
fn people_in_english() {
    people("slack:light", Language::English);
}
#[test]
#[ignore = "walks through a running workspace"]
fn people_in_chinese() {
    people("google:dark", Language::Chinese);
}
