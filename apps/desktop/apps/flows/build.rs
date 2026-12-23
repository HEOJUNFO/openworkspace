//! Takes the words of the page's app from its catalogs, so that both say the same and nothing is written twice: the
//! app's own texts, and the names and descriptions of every capability, event and input of a step, which are thousands.
//! What only this client says is in `texts/`.

use serde_json::{Map, Value};
use std::{env, fs, path::Path};

const ROOT: &str = "../../../..";
const WORDS: [(&str, &[&str]); 4] = [
    ("words.en", &["modules/automation/client/messages.ts"]),
    (
        "words.zh-CN",
        &["modules/automation/client/messages.zh-CN.ts"],
    ),
    (
        "names.en",
        &[
            "modules/automation/client/events/messages.ts",
            "platform/client-core/src/i18n/actions/messages.ts",
        ],
    ),
    (
        "names.zh-CN",
        &[
            "modules/automation/client/events/messages.zh-CN.ts",
            "modules/automation/client/actions/messages.zh-CN.ts",
            "modules/automation/client/inputs/messages.zh-CN.ts",
            "platform/client-core/src/i18n/actions/messages.zh-CN.ts",
        ],
    ),
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    for (name, files) in WORDS {
        let mut words = Map::new();
        for file in files {
            let file = format!("{ROOT}/{file}");
            println!("cargo:rerun-if-changed={file}");
            let source =
                fs::read_to_string(&file).unwrap_or_else(|error| panic!("{file}: {error}"));
            let before = words.len();
            entries(&source, &mut words);
            assert!(words.len() > before, "{file} has no texts");
        }
        let out = Path::new(&env::var("OUT_DIR").unwrap()).join(format!("{name}.json"));
        fs::write(out, Value::Object(words).to_string()).unwrap();
    }
}

/// `"id": "text",`, the text on the same line or the next, as every catalog is written.
fn entries(source: &str, words: &mut Map<String, Value>) {
    let mut rest = source;
    while let Some(at) = rest.find("\n  \"") {
        rest = &rest[at + 3..];
        let mut id = serde_json::Deserializer::from_str(rest).into_iter::<String>();
        let Some(Ok(key)) = id.next() else {
            continue;
        };
        let after = rest[id.byte_offset()..].trim_start();
        let Some(after) = after.strip_prefix(':').map(str::trim_start) else {
            continue;
        };
        if !after.starts_with('"') {
            continue;
        }
        let mut text = serde_json::Deserializer::from_str(after).into_iter::<String>();
        if let Some(Ok(text)) = text.next() {
            let key = key.replace("workspace.capability.", "flows.capability.");
            words.insert(key, Value::String(text));
        }
    }
}
