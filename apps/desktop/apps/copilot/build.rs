//! Takes the words of the page's app from its catalogs, so that both say the same and nothing is written twice: the
//! assistant's own texts, and the names of the capabilities its steps call, which are thousands. What only this
//! client says is in `texts/`.

use serde_json::{Map, Value};
use std::{env, fs, path::Path};

const ROOT: &str = "../../../..";
const WORDS: [(&str, [&str; 3]); 2] = [
    (
        "en",
        [
            "modules/copilot/client/messages.ts",
            "platform/client-core/src/i18n/messages.ts",
            "platform/client-core/src/i18n/actions/messages.ts",
        ],
    ),
    (
        "zh-CN",
        [
            "modules/copilot/client/messages.zh-CN.ts",
            "platform/client-core/src/i18n/zh-CN.ts",
            "platform/client-core/src/i18n/actions/messages.zh-CN.ts",
        ],
    ),
];

/// The administration's words, and names the page's catalogs have in one language, since manifests hold the other.
const APART: [&str; 3] = ["copilot.admin.", "copilot.app.", "copilot.kind."];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    for (language, files) in WORDS {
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
        let out = Path::new(&env::var("OUT_DIR").unwrap()).join(format!("{language}.json"));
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
        let mut text = serde_json::Deserializer::from_str(after).into_iter::<String>();
        let Some(Ok(text)) = text.next() else {
            continue;
        };
        // Some families of words are the whole page's: here they are said in the assistant alone.
        let key = key
            .replace("workspace.capability.", "copilot.capability.")
            .replace("workspace.feedback.", "copilot.rating.")
            .replace("workspace.attention.", "copilot.attention.")
            .replace("workspace.search.", "copilot.find.")
            .replace("workspace.voice.", "copilot.hear.")
            .replace("workspace.agentAvatar.", "copilot.whose.");
        if key.starts_with("copilot.") && !APART.iter().any(|apart| key.starts_with(apart)) {
            // The client says the familiar "you" everywhere.
            words.insert(key, Value::String(text.replace('\u{60a8}', "\u{4f60}")));
        }
    }
}
