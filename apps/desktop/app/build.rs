//! Reads the color tokens of the installed interface packs into one table (decision 0138, item 6): the client names
//! roles, and the packs say their colors. The files are those the page is drawn from.

use serde_json::Value;
use std::{collections::BTreeMap, env, fmt::Write, fs, path::Path};

/// The palettes: the pack, and the palette's file where it is not the pack's own.
const PALETTES: [(&str, Option<&str>); 5] = [
    ("google", None),
    ("slack", None),
    ("slack", Some("slate")),
    ("slack", Some("emerald")),
    ("slack", Some("plum")),
];
/// The roles the client draws with, as the packs name them.
const ROLES: [&str; 17] = [
    "page",
    "surface",
    "surface-hover",
    "on-surface",
    "on-surface-variant",
    "outline",
    "outline-variant",
    "primary",
    "on-primary",
    "primary-container",
    "on-primary-container",
    "focus-ring",
    "error",
    "error-container",
    "on-error-container",
    "chrome",
    "on-chrome",
];

fn main() {
    let packs = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../../interfaces");
    println!("cargo:rerun-if-changed=build.rs");
    let mut out = String::from("#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Colors {\n");
    for role in ROLES {
        writeln!(out, "    pub {}: u32,", role.replace('-', "_")).unwrap();
    }
    writeln!(
        out,
        "}}\npub const PALETTES: [Palette; {}] = [",
        PALETTES.len()
    )
    .unwrap();
    for (pack, palette) in PALETTES {
        let id = palette.map_or(pack.to_owned(), |palette| format!("{pack}.{palette}"));
        writeln!(out, "    Palette {{ id: {id:?},").unwrap();
        for mode in ["light", "dark"] {
            let mut tokens = BTreeMap::new();
            let mut files = vec!["shared".to_owned(), mode.to_owned()];
            files.extend(palette.map(|palette| {
                if mode == "dark" {
                    format!("palette.{palette}.dark")
                } else {
                    format!("palette.{palette}")
                }
            }));
            for file in files {
                let path = packs
                    .join(pack)
                    .join("tokens")
                    .join(format!("{file}.tokens.json"));
                println!("cargo:rerun-if-changed={}", path.display());
                let text = fs::read_to_string(&path)
                    .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                collect(&serde_json::from_str(&text).unwrap(), "", &mut tokens);
            }
            writeln!(out, "        {mode}: Colors {{").unwrap();
            for role in ROLES {
                writeln!(
                    out,
                    "            {}: {:#010x},",
                    role.replace('-', "_"),
                    color(&tokens, &format!("color.{role}"))
                )
                .unwrap();
            }
            writeln!(out, "        }},").unwrap();
        }
        writeln!(out, "    }},").unwrap();
    }
    out.push_str("];\n");
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("palettes.rs"),
        out,
    )
    .unwrap();
}

/// Every token by its path. A later file overrides an earlier one.
fn collect(group: &Value, path: &str, tokens: &mut BTreeMap<String, Value>) {
    for (name, entry) in group
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(name, _)| !name.starts_with('$'))
    {
        let path = if path.is_empty() {
            name.clone()
        } else {
            format!("{path}.{name}")
        };
        match entry.get("$value") {
            Some(value) => drop(tokens.insert(path, value.clone())),
            None => collect(entry, &path, tokens),
        }
    }
}

/// A color as 0xRRGGBBAA, through the references that lead to it.
fn color(tokens: &BTreeMap<String, Value>, name: &str) -> u32 {
    let mut value = tokens
        .get(name)
        .unwrap_or_else(|| panic!("no pack color {name}"));
    for _ in 0..10 {
        let Some(reference) = value.as_str() else {
            break;
        };
        let to = reference.trim_matches(['{', '}']);
        value = tokens
            .get(to)
            .unwrap_or_else(|| panic!("{name} refers to {to}, which is not there"));
    }
    let hex = value["hex"]
        .as_str()
        .unwrap_or_else(|| panic!("{name} is no color"));
    let alpha = (value["alpha"].as_f64().unwrap_or(1.0) * 255.0).round() as u32;
    u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap() << 8 | alpha
}
