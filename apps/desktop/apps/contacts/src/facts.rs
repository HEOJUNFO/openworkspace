//! What is known about contacts, without a window: what a change sends, how dates and addresses read, which contacts
//! are merged with which, and the regions with their calling codes.

use ows_api::contacts::{
    batch_create::{Batch, Contact, Name},
    contact_combine::GroupItem,
    contact_duplicates_all::Pair,
    contact_get::{Address, Birthday, Phone},
};
use ows_ui::Language;
use std::sync::LazyLock;

/// A contact as a change sends it: everything the person can write, with what empties a field said outright.
pub fn changes_of(contact: &Batch) -> Contact {
    let whole = serde_json::to_value(contact).unwrap_or_default();
    let mut changes: Contact = serde_json::from_value(whole).unwrap_or_default();
    changes.starred = Some(contact.starred.unwrap_or_default());
    changes.photo = Some(contact.photo.clone().unwrap_or_default());
    changes.extra_fields = Some(changes.extra_fields.unwrap_or_default());
    changes.label_ids = Some(contact.label_ids.clone().unwrap_or_default());
    changes
}

pub fn named(contact: &Batch) -> GroupItem {
    GroupItem {
        id: contact.id.clone(),
        version: contact.version,
    }
}

/// The date of a birthday, which may have no year.
pub fn birthday(birthday: &Birthday, language: Language) -> String {
    let Birthday { month, day, year } = birthday;
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    match language {
        Language::Chinese => {
            let year = year
                .map(|year| format!("{year}\u{5e74}"))
                .unwrap_or_default();
            format!("{year}{month}\u{6708}{day}\u{65e5}")
        }
        Language::English => {
            let name = MONTHS
                .get((*month as usize).wrapping_sub(1))
                .copied()
                .unwrap_or_default();
            let year = year.map(|year| format!(", {year}")).unwrap_or_default();
            format!("{name} {day}{year}")
        }
    }
}

/// An address on one line, or as its sender wrote it.
pub fn address(address: &Address, language: Language) -> String {
    if let Some(whole) = address.formatted.as_ref().filter(|whole| !whole.is_empty()) {
        return whole.clone();
    }
    let lines = address.lines.iter().flatten().cloned();
    let rest = [
        address.dependent_locality.clone(),
        address.locality.clone(),
        address.region.clone(),
        address.postal_code.clone(),
        region(&address.country).map(|region| region.name(language).to_owned()),
    ];
    let parts = lines.chain(rest.into_iter().flatten());
    let parts: Vec<_> = parts.filter(|part| !part.trim().is_empty()).collect();
    parts.join(", ")
}

/// A place in the world: its code, its calling code and its name.
pub struct Region {
    pub code: &'static str,
    pub calling: &'static str,
    english: &'static str,
    chinese: &'static str,
}
impl Region {
    pub fn name(&self, language: Language) -> &'static str {
        match language {
            Language::English => self.english,
            Language::Chinese => self.chinese,
        }
    }
}
static REGIONS: LazyLock<Vec<Region>> = LazyLock::new(|| {
    include_str!("../texts/regions.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let mut parts = line.split('\t');
            Some(Region {
                code: parts.next()?,
                calling: parts.next()?,
                english: parts.next()?,
                chinese: parts.next()?,
            })
        })
        .collect()
});
pub fn regions() -> &'static [Region] {
    &REGIONS
}
pub fn region(code: &str) -> Option<&'static Region> {
    REGIONS.iter().find(|region| region.code == code)
}

/// A number as a field holds it: the region whose calling code it begins with, and the rest. A number that names no
/// country, such as an extension, has no region.
pub fn split_number(phone: &Phone) -> (Option<&'static Region>, String) {
    let value = phone.value.trim();
    let Some(digits) = value.strip_prefix('+') else {
        return (None, value.to_owned());
    };
    let bare: String = digits.chars().filter(char::is_ascii_digit).collect();
    // Many share a code: the largest of them stands for it.
    let first = |calling: &str| match calling {
        "1" => region("US"),
        "7" => region("RU"),
        "44" => region("GB"),
        "39" => region("IT"),
        "61" => region("AU"),
        "47" => region("NO"),
        "358" => region("FI"),
        "212" => region("MA"),
        "262" => region("RE"),
        "290" => region("SH"),
        "590" => region("GP"),
        "599" => region("CW"),
        calling => REGIONS.iter().find(|region| region.calling == calling),
    };
    let found = (1..=3)
        .rev()
        .filter_map(|length| bare.get(..length))
        .find(|calling| REGIONS.iter().any(|region| region.calling == *calling))
        .and_then(first);
    match found {
        Some(region) => {
            let mut left = region.calling.len();
            let rest = digits.trim_start_matches(|letter: char| {
                let taken = left > 0;
                left -= usize::from(letter.is_ascii_digit() && taken);
                taken
            });
            (Some(region), rest.trim().to_owned())
        }
        None => (None, value.to_owned()),
    }
}
/// And back.
pub fn join_number(region: Option<&Region>, rest: &str) -> String {
    let rest = rest.trim();
    match region {
        Some(region) if !rest.is_empty() && !rest.starts_with('+') => {
            format!("+{} {rest}", region.calling)
        }
        _ => rest.to_owned(),
    }
}

/// Which contacts belong together, out of pairs that match: whoever is in a pair with one of a group is in the group.
/// The first of a group is the one that is kept.
pub fn merge_groups(pairs: &[Pair]) -> Vec<Vec<GroupItem>> {
    let mut groups: Vec<Vec<GroupItem>> = vec![];
    for pair in pairs {
        let (kept, other) = (named(&pair.primary), named(&pair.duplicate));
        let holds = |group: &Vec<GroupItem>| {
            group
                .iter()
                .any(|one| one.id == kept.id || one.id == other.id)
        };
        // The group stays where its first pair stood, so that whom to keep does not depend on the pairs that follow.
        let at = groups.iter().position(holds).unwrap_or(groups.len());
        let (together, apart): (Vec<_>, Vec<_>) = groups.into_iter().partition(holds);
        let mut group: Vec<GroupItem> = vec![];
        for one in together.into_iter().flatten().chain([kept, other]) {
            if !group.iter().any(|had| had.id == one.id) {
                group.push(one);
            }
        }
        groups = apart;
        groups.insert(at, group);
    }
    groups
}

/// The people somebody wrote down, one to a line: a name, an address, or `name <address>`.
pub fn written_down(text: &str) -> Vec<Contact> {
    let contact = |name: &str, email: Option<&str>| Contact {
        name: Name {
            full: Some(name.trim().trim_matches('"').to_owned()),
            ..Default::default()
        },
        emails: email.map(|email| vec![email.trim().to_owned()]),
        ..Default::default()
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| match line.rsplit_once('<') {
            Some((name, rest)) if rest.ends_with('>') => {
                let email = rest.trim_end_matches('>');
                let name = if name.trim().is_empty() { email } else { name };
                contact(name, Some(email))
            }
            _ if line.contains('@') && !line.contains(' ') => {
                contact(line.split('@').next().unwrap_or(line), Some(line))
            }
            _ => contact(line, None),
        })
        .collect()
}

/// The letter a name stands under.
pub fn initial(name: &str) -> String {
    match name.chars().next() {
        Some(letter) if letter.is_alphabetic() => letter.to_uppercase().to_string(),
        _ => "#".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(value: &str) -> Phone {
        Phone {
            value: value.into(),
            ..Default::default()
        }
    }

    #[test]
    fn a_number_and_its_region() {
        let (region, rest) = split_number(&number("+49 30 1234"));
        assert_eq!((region.unwrap().code, rest.as_str()), ("DE", "30 1234"));
        assert_eq!(join_number(region, &rest), "+49 30 1234");
        let (region, rest) = split_number(&number("+15550100"));
        assert_eq!((region.unwrap().code, rest.as_str()), ("US", "5550100"));
        let (region, rest) = split_number(&number("ext. 12"));
        assert!(region.is_none());
        assert_eq!(join_number(None, &rest), "ext. 12");
        assert_eq!(regions().len(), 245);
    }

    #[test]
    fn people_written_down() {
        let people =
            written_down("Mara Quill\n\niris@northwind.example\n Tomas <tomas@harbor.example>\n");
        let names: Vec<_> = people
            .iter()
            .map(|one| (one.name.full.clone().unwrap(), one.emails.clone()))
            .collect();
        assert_eq!(names[0], ("Mara Quill".into(), None));
        assert_eq!(
            names[1],
            ("iris".into(), Some(vec!["iris@northwind.example".into()]))
        );
        assert_eq!(
            names[2],
            ("Tomas".into(), Some(vec!["tomas@harbor.example".into()]))
        );
    }

    #[test]
    fn pairs_that_share_somebody_are_one_group() {
        let of = |id: &str| Batch {
            id: id.into(),
            ..Default::default()
        };
        let pair = |a, b| Pair {
            primary: of(a),
            duplicate: of(b),
            reasons: vec![],
        };
        let groups = merge_groups(&[
            pair("a", "b"),
            pair("c", "d"),
            pair("b", "e"),
            pair("d", "a"),
        ]);
        let ids: Vec<Vec<_>> = groups
            .iter()
            .map(|group| group.iter().map(|one| one.id.as_str()).collect())
            .collect();
        assert_eq!(ids, [["a", "b", "e", "c", "d"]]);
    }

    #[test]
    fn a_change_says_what_is_empty() {
        let changes = changes_of(&Batch {
            id: "one".into(),
            emails: vec!["a@b.example".into()],
            ..Default::default()
        });
        assert_eq!(changes.photo.as_deref(), Some(""));
        assert_eq!(changes.label_ids, Some(vec![]));
        assert_eq!(changes.emails, Some(vec!["a@b.example".into()]));
    }
}
