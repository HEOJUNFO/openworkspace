//! Search: the names that are offered while one types, the words in files, the filters, and an answer from the files.

use super::*;
use gpui::{point, px};

fn choose(tour: &mut Tour, chip: &str, value: &str) {
    tour.click(chip);
    tour.wait(&format!("choose {value}"));
    tour.click(&format!("choose {value}"));
    tour.pass(Duration::from_millis(400));
}

/// Clicks along the first line of an answer until the number in it opens its source, one of the files.
fn follow_number(tour: &mut Tour, files: &[String]) {
    let line = tour.wait("answer");
    let mut at = point(line.left(), line.top() + px(10.));
    while !files.iter().any(|file| tour.sees(file)) {
        at.x += px(6.);
        assert!(
            at.x < line.right(),
            "no number in the answer leads to a source"
        );
        tour.click_at(at);
        tour.pass(Duration::from_millis(30));
    }
}

fn search(look: &str, language: Language) {
    let Some(mut tour) = begin("drive-search", look, language) else {
        return;
    };
    let mark = mark();
    // A word nobody else has in their files.
    let word = format!("quartz{}", mark.rsplit(' ').next().unwrap());
    folder(&mut tour, &mark);
    let plan = format!("{word} plan.txt");
    let inside = format!("The budget of {word} is 4200 for the spring.");
    let here = local(&mark, &[(&plan, "Leave at nine."), ("notes.md", &inside)]);
    let dropped = vec![here.join(&plan), here.join("notes.md")];
    tour.drop_files(dropped, "files", |_| {});
    tour.wait(&format!("file {plan}"));
    tour.wait("file notes.md");
    tour.wait("close-transfers");
    tour.click("close-transfers");
    std::fs::remove_dir_all(here).unwrap();

    // The workspace reads what is in a file a moment after it arrived.
    let me = Person::me();
    let read = |_: &u32| {
        std::thread::sleep(Duration::from_secs(1));
        let found = me.call(
            "knowledge.search",
            json!({ "query": word, "type": "drive.file" }),
        );
        found.to_string().contains("4200")
    };
    assert!((0..40).any(|time| read(&time)), "notes.md was never read");

    // Names are offered while one types; the arrows and Enter take one.
    tour.click("find-files");
    tour.wait("advanced");
    tour.write(&word);
    tour.wait(&format!("suggested {plan}"));
    tour.pass(Duration::from_millis(400));
    tour.shot("suggested");
    tour.keys("enter");
    tour.wait("title-only");
    tour.wait(&format!("file {plan}"));
    tour.wait("file notes.md");
    tour.pass(Duration::from_millis(400));
    tour.shot("found");

    tour.click("title-only");
    tour.wait_gone("file notes.md");
    tour.shot("title-only");
    tour.click("title-only");
    tour.wait("file notes.md");
    choose(&mut tour, "filter-people", "me");
    choose(&mut tour, "filter-days", "today");
    choose(&mut tour, "filter-location", "my-files");
    tour.wait(&format!("file {plan}"));
    tour.shot("filtered");
    choose(&mut tour, "filter-people", "-me");
    tour.wait("empty");
    tour.shot("nothing");
    tour.click("clear-filters");
    tour.wait(&format!("file {plan}"));

    // Days of one's own begin with those that hold.
    choose(&mut tour, "filter-days", "today");
    choose(&mut tour, "filter-days", "custom");
    tour.wait("from");
    tour.pass(Duration::from_millis(400));
    tour.click("from");
    tour.pass(Duration::from_millis(400));
    tour.shot("days");
    tour.keys("escape");
    tour.pass(Duration::from_millis(400));
    tour.click("apply-days");
    tour.wait_gone("from");
    tour.wait(&format!("file {plan}"));
    tour.shot("days-chosen");

    // The model names the second of what it was given, which is the first and only source of its answer.
    let answer = "The budget is **4200** for the spring [2].";
    next_answer(json!({ "found": true, "answer": answer, "used": [2] }));
    if tour.sees("overview") {
        tour.click("overview");
        tour.wait("answer");
        tour.pass(Duration::from_millis(600));
        tour.shot("answer");
        // Only an answer that was found can be wrong.
        if tour.sees("report") {
            tour.click("report");
            tour.wait("wrong inaccurate");
            tour.pass(Duration::from_millis(500));
            tour.click("wrong out_of_date");
            tour.shot("report");
            tour.click("confirm");
            let told = tour.until("the problem is told", |_| {
                let told = me.call("copilot.feedback.list", json!({ "limit": 10 }));
                let told = told["items"].as_array().unwrap().clone();
                told.into_iter()
                    .find(|one| one["outputId"].as_str().unwrap().contains(&word))
            });
            assert_eq!(told["reasons"], json!(["out_of_date"]));
            me.call("copilot.feedback.delete", json!({ "id": told["id"] }));
            tour.pass(Duration::from_millis(500));
        }
        follow_number(
            &mut tour,
            &[&plan, "notes.md"]
                .map(|name| format!("shown {}", me.file(name).unwrap()["id"].as_str().unwrap())),
        );
        let again = Route::of(["search"]).with("q", &word);
        tour.update(|window, cx| open(again, window, cx));
        tour.wait(&format!("file {plan}"));
    }

    // Everything at once.
    tour.click("find-files");
    tour.wait("advanced");
    tour.click("advanced");
    tour.wait("with-words");
    tour.pass(Duration::from_millis(500));
    tour.shot("advanced");
    tour.click("reset");
    tour.click("with-name");
    tour.write(&word);
    choose(&mut tour, "in-place", "my-files");
    choose(&mut tour, "changed", "week");
    tour.shot("advanced-filled");
    tour.click("search");
    tour.wait_gone("with-name");
    tour.wait(&format!("file {plan}"));
    tour.shot("advanced-found");

    // What was searched is offered again, and forgotten where one likes.
    tour.click("find-files");
    tour.keys("secondary-a backspace");
    tour.wait(&format!("search {word}"));
    tour.pass(Duration::from_millis(400));
    tour.shot("recent");
    tour.click(&format!("forget {word}"));
    tour.wait_gone(&format!("search {word}"));
    tour.keys("escape");
    clean(&mut tour, &mark);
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
