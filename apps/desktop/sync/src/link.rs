//! What stands in the folder for a document that has no bytes of its own: a sheet, a form, a site. It is a small file
//! that names the workspace and the document. The client opens it there; it holds nothing else, so that a renamed or
//! edited document does not change it.

use serde::{Deserialize, Serialize};

/// The ending the client's package registers. One for every kind, since modules bring their own kinds.
pub const ENDING: &str = "owlink";
/// Larger than this is no link of ours.
const MOST: u64 = 4096;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentLink {
    /// The version of this file's form.
    open_workspace: u32,
    /// The workspace's address, as `https://work.example`.
    pub address: String,
    pub file: String,
    /// The kind of the document, for an icon: `sheet`, `doc`, `form`.
    pub kind: String,
}

impl DocumentLink {
    pub fn new(address: &str, file: &str, kind: &str) -> Self {
        Self {
            open_workspace: 1,
            address: address.to_owned(),
            file: file.to_owned(),
            kind: kind.to_owned(),
        }
    }

    pub fn write(&self) -> Vec<u8> {
        let mut text = serde_json::to_vec_pretty(self).expect("a link is plain data");
        text.push(b'\n');
        text
    }

    /// Reads a file someone gives the client to open. It may come from anywhere: the id is only letters, digits and
    /// dashes, and the caller opens it only in the workspace it is connected to.
    pub fn read(bytes: &[u8]) -> Option<Self> {
        let link: Self = serde_json::from_slice(bytes).ok()?;
        let plain = |id: &str| {
            !id.is_empty()
                && id.len() <= 128
                && id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
        };
        (link.open_workspace == 1 && plain(&link.file)).then_some(link)
    }
}

/// Whether a file could be a link, by its name and size.
pub fn may_be(name: &str, size: u64) -> bool {
    size <= MOST && without_ending(name).is_some()
}

/// The document's name, where a file is called as a link is.
pub fn without_ending(name: &str) -> Option<&str> {
    let (stem, ending) = name.rsplit_once('.')?;
    (ending.eq_ignore_ascii_case(ENDING) && !stem.is_empty()).then_some(stem)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_names_a_document_and_nothing_else_is_one() {
        let link = DocumentLink::new("https://work.example", "sheet-1", "sheet");
        assert_eq!(DocumentLink::read(&link.write()), Some(link.clone()));
        for other in [
            r#"{"openWorkspace":1,"address":"https://a","file":"../../x","kind":"doc"}"#,
            r#"{"openWorkspace":2,"address":"https://a","file":"x","kind":"doc"}"#,
            "[InternetShortcut]",
        ] {
            assert_eq!(DocumentLink::read(other.as_bytes()), None, "{other}");
        }
        assert_eq!(without_ending("Budget.v2.owlink"), Some("Budget.v2"));
        assert_eq!(without_ending(".owlink"), None);
        assert!(!may_be("Budget.owlink", 1 << 20));
    }
}
