//! Both languages say the same, and every text the code names is there.

use std::{fs, path::Path};

const PREFIX: &[&str] = &["copilot."];

/// The words of the page's catalogs, which the build takes, and those of this client alone.
fn words(language: &str) -> String {
    let own = fs::read_to_string(format!("texts/{language}.json")).unwrap();
    let taken = match language {
        "en" => include_str!(concat!(env!("OUT_DIR"), "/en.json")),
        _ => include_str!(concat!(env!("OUT_DIR"), "/zh-CN.json")),
    };
    let mut all: serde_json::Map<_, _> = serde_json::from_str(taken).unwrap();
    all.extend(serde_json::from_str::<serde_json::Map<_, _>>(&own).unwrap());
    serde_json::Value::Object(all).to_string()
}

#[test]
fn texts() {
    let code: Vec<_> = fs::read_dir(Path::new("src"))
        .unwrap()
        .map(|file| fs::read_to_string(file.unwrap().path()).unwrap())
        // Kinds of events and names of fields are no texts: they are written with their dot at the end.
        .collect();
    let code: Vec<_> = code.iter().map(String::as_str).collect();
    ows_ui::texts::check(&words("en"), &words("zh-CN"), &code, PREFIX);
}
