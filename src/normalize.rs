use crate::data::tables;

/// The matching key for a country or subdivision name.
///
/// ASCII letters are lowercased. Letters from U+00C0 to U+017F (Latin-1 and
/// Latin Extended-A) fold to ASCII, so "Côte d'Ivoire" matches "cote divoire"
/// and "ß" matches "ss". Periods and apostrophes are dropped ("U.S.A." is
/// "usa"), "&" reads as "and", and other punctuation and whitespace separate
/// words. Runs of spaces collapse, and a leading "the" is dropped. Other
/// characters, such as Greek or Cyrillic letters, are kept unchanged.
///
/// ```
/// assert_eq!(countries::normalize("  Côte  d’Ivoire "), "cote divoire");
/// assert_eq!(countries::normalize("The Gambia"), "gambia");
/// ```
pub fn normalize(text: &str) -> String {
    let fold = &tables().fold;
    let mut raw = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            'A'..='Z' => raw.push(c.to_ascii_lowercase()),
            'a'..='z' | '0'..='9' => raw.push(c),
            '&' => raw.push_str(" and "),
            '.' | '\'' | '\u{2018}' | '\u{2019}' | '\u{02BC}' => {}
            '\0'..='\u{BF}' | '\u{2010}'..='\u{2015}' => raw.push(' '),
            '\u{C0}'..='\u{17F}' => raw.push_str(fold[c as usize - 0xC0]),
            _ => raw.push(c),
        }
    }
    let out = raw
        .split(' ')
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    match out.strip_prefix("the ") {
        Some(rest) => rest.to_string(),
        None => out,
    }
}
