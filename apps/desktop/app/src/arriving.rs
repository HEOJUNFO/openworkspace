//! What leads into the client from outside: a link of the page, and a document of the sync folder that the person
//! opened. Both may come from anyone, so both are read strictly.

use ows_client::Link;
use ows_sync::link::{DocumentLink, may_be};
use std::path::PathBuf;
use url::Url;

pub enum Arriving {
    Link(Link),
    Document(DocumentLink),
}

impl Arriving {
    /// Reads what the system hands over: a link's address, or a file as a path or an address of its own.
    pub fn read(words: &str) -> Option<Self> {
        if let Some(link) = Link::parse(words) {
            return Some(Self::Link(link));
        }
        let path = path(words)?;
        let about = path.metadata().ok()?;
        let name = path.file_name()?.to_str()?;
        if !about.is_file() || !may_be(name, about.len()) {
            return None;
        }
        DocumentLink::read(&std::fs::read(&path).ok()?).map(Self::Document)
    }

    /// The same words for a client that runs already, and in another folder.
    pub fn words(argument: String) -> Option<String> {
        match Self::read(&argument)? {
            Self::Link(_) => Some(argument),
            Self::Document(_) => Some(
                std::path::absolute(path(&argument)?)
                    .ok()?
                    .to_str()?
                    .to_owned(),
            ),
        }
    }
}

fn path(words: &str) -> Option<PathBuf> {
    match Url::parse(words) {
        Ok(url) if url.scheme() == "file" => url.to_file_path().ok(),
        // `C:\Work` reads as an address too.
        _ => (!words.is_empty()).then(|| PathBuf::from(words)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_of_the_sync_folder_is_read_by_path_and_by_address() {
        let folder = std::env::temp_dir().join(format!("ows arriving {}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let document = DocumentLink::new("https://work.example", "sheet-1", "sheet");
        let file = folder.join("Budget 2027.owlink");
        std::fs::write(&file, document.write()).unwrap();
        for words in [
            file.to_str().unwrap().to_owned(),
            Url::from_file_path(&file).unwrap().to_string(),
        ] {
            assert!(
                matches!(Arriving::read(&words), Some(Arriving::Document(read)) if read == document),
                "{words}"
            );
            assert_eq!(Arriving::words(words).as_deref(), file.to_str());
        }
        // Neither another file of that form nor one that only has the name.
        let other = folder.join("Budget.json");
        std::fs::write(&other, document.write()).unwrap();
        let empty = folder.join("Empty.owlink");
        std::fs::write(&empty, "{}").unwrap();
        for file in [other, empty, folder.join("Gone.owlink"), folder.clone()] {
            assert!(Arriving::read(file.to_str().unwrap()).is_none(), "{file:?}");
        }
        assert!(Arriving::read("").is_none());
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
