//! Takes the words of the page's own pages from their catalogs, so that both say the same and nothing is written
//! twice. They come from four of them, and get this crate's prefix here. What only this client says is in `texts/`.

use serde_json::{Map, Value};
use std::{env, fs, path::Path};

const ROOT: &str = "../../../..";
const WORDS: [(&str, [&str; 4]); 2] = [
    (
        "en",
        [
            "modules/identity/client/messages.ts",
            "modules/models/client/messages.ts",
            "modules/copilot/client/messages.ts",
            "platform/client-core/src/i18n/messages.ts",
        ],
    ),
    (
        "zh-CN",
        [
            "modules/identity/client/messages.zh-CN.ts",
            "modules/models/client/messages.zh-CN.ts",
            "modules/copilot/client/messages.zh-CN.ts",
            "platform/client-core/src/i18n/zh-CN.ts",
        ],
    ),
];
/// The families of words these pages say, and what each is called here.
const TAKEN: [(&str, &str); 18] = [
    ("identity.agents.", "agents."),
    ("identity.shared.", "agents.shared."),
    ("identity.sa.", "agents.account."),
    ("identity.apps.rule", "agents.app.rule"),
    ("identity.connect.", "agents.connect."),
    ("copilot.rule.", "agents.policy."),
    ("copilot.rules.value.", "agents.policyValue."),
    ("copilot.adminControls.ruling.", "agents.policyValue."),
    ("models.mine.", "agents.learning."),
    ("models.learning.", "agents.learning."),
    ("models.disclosure.ownView", "agents.learning.ownView"),
    ("models.feedback.outputKind.", "agents.output."),
    ("models.feedback.verdict.", "agents.verdict."),
    ("workspace.feedback.reason.", "agents.reason."),
    ("workspace.learning.", "agents.learning."),
    ("workspace.grant", "agents.grant"),
    ("workspace.capability.", "agents.capability."),
    ("workspace.app", "agents.scope"),
];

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
        let taken = TAKEN.iter().find_map(|(family, name)| {
            let rest = key.strip_prefix(family)?;
            Some(format!("{name}{rest}"))
        });
        if let Some(key) = taken {
            // The client says the familiar "you" everywhere.
            words.insert(key, Value::String(text.replace('\u{60a8}', "\u{4f60}")));
        }
    }
}
