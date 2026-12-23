//! The code of a meeting, in the forms people have it: alone, without its dashes, or at the end of a link
//! (`platform/core/src/meeting-code.ts`).

/// `abc-defg-hij` out of what was typed or pasted.
pub fn code_of(text: &str) -> Option<String> {
    let text = text.trim().to_lowercase();
    let tail = text.split(['/', '#', '?']).rfind(|part| !part.is_empty())?;
    let dashed = tail.split('-').map(str::len).eq([3, 4, 3]);
    let letters = tail.replace('-', "");
    let whole = letters.len() == 10 && letters.bytes().all(|byte| byte.is_ascii_lowercase());
    (whole && (dashed || !tail.contains('-')))
        .then(|| format!("{}-{}-{}", &letters[..3], &letters[3..7], &letters[7..]))
}

#[cfg(test)]
mod tests {
    use super::code_of;

    #[test]
    fn a_code_in_the_forms_people_have_it() {
        for text in [
            "abc-defg-hij",
            " ABCDEFGHIJ ",
            "https://work.example.com/#/meet/abc-defg-hij",
            "#/meet/abc-defg-hij/",
        ] {
            assert_eq!(code_of(text).as_deref(), Some("abc-defg-hij"), "{text}");
        }
        for text in [
            "",
            "abc-defg",
            "ab-cdefg-hij",
            "abc-defg-hi1",
            "#/meet/calls",
        ] {
            assert_eq!(code_of(text), None, "{text}");
        }
    }
}
