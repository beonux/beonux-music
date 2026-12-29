// SPDX-License-Identifier: MIT OR Apache-2.0
//! Words as a person types them: without capitals and without accents.

/// Letters that count as another one, each group before the letters it stands for.
const SAME: &[(&str, &str)] = &[
    ("àáâãäåāăąǎ", "a"),
    ("çćĉċč", "c"),
    ("ďđð", "d"),
    ("èéêëēĕėęě", "e"),
    ("ĝğġģ", "g"),
    ("ĥħ", "h"),
    ("ìíîïĩīĭįıǐ", "i"),
    ("ĵ", "j"),
    ("ķ", "k"),
    ("ĺļľŀł", "l"),
    ("ñńņňŉ", "n"),
    ("òóôõöøōŏőǒ", "o"),
    ("ŕŗř", "r"),
    ("śŝşšș", "s"),
    ("ţťŧț", "t"),
    ("ùúûüũūŭůűųǔ", "u"),
    ("ŵ", "w"),
    ("ýÿŷ", "y"),
    ("źżž", "z"),
    ("æ", "ae"),
    ("œ", "oe"),
    ("ß", "ss"),
    ("þ", "th"),
    ("ά", "α"),
    ("έ", "ε"),
    ("ή", "η"),
    ("ίϊΐ", "ι"),
    ("ό", "ο"),
    ("ύϋΰ", "υ"),
    ("ώ", "ω"),
    ("ς", "σ"),
    ("ё", "е"),
    ("’‘ʼ", "'"),
];

/// Accents that stand on their own after a letter.
const ACCENTS: std::ops::RangeInclusive<char> = '\u{300}'..='\u{36f}';

/// From here on people write without spaces, as in Chinese and Japanese.
const NO_SPACES: char = '\u{2e80}';

/// The text without capitals and accents, for comparing.
#[must_use]
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for letter in text.chars() {
        if letter.is_ascii() {
            out.push(letter.to_ascii_lowercase());
        } else {
            letter
                .to_lowercase()
                .for_each(|small| push(small, &mut out));
        }
    }
    out
}

fn push(letter: char, out: &mut String) {
    if ACCENTS.contains(&letter) {
        return;
    }
    match SAME.iter().find(|(group, _)| group.contains(letter)) {
        Some((_, plain)) => out.push_str(plain),
        None => out.push(letter),
    }
}

/// Whether a word of `text` begins with `start`. Both are already [`plain`].
///
/// In writing without spaces, `start` may stand anywhere.
#[must_use]
pub fn has(text: &str, start: &str) -> bool {
    let anywhere = start.starts_with(|first| first >= NO_SPACES);
    text.match_indices(start).any(|(at, _)| {
        anywhere
            || !text[..at]
                .chars()
                .next_back()
                .is_some_and(char::is_alphanumeric)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals_and_accents_do_not_count() {
        assert_eq!(plain("Björk — Jóga"), "bjork — joga");
        assert_eq!(plain("Bjo\u{308}rk"), "bjork");
        assert_eq!(plain("ŒUVRE Straße Łódź"), "oeuvre strasse lodz");
        assert_eq!(plain("ΟΔΌΣ Ёлка"), "οδοσ елка");
        assert_eq!(plain("İstanbul"), "istanbul");
        assert_eq!(plain("Don’t"), "don't");
        assert_eq!(plain("東京 🎵"), "東京 🎵");
    }

    #[test]
    fn no_letter_is_in_two_groups_and_what_comes_out_stays() {
        let all: Vec<char> = SAME.iter().flat_map(|(group, _)| group.chars()).collect();
        for (at, letter) in all.iter().enumerate() {
            assert!(!all[at + 1..].contains(letter), "{letter}");
        }
        for (group, _) in SAME {
            let once = plain(group);
            assert_eq!(plain(&once), once);
        }
    }

    #[test]
    fn a_word_is_found_by_its_beginning() {
        assert!(has("the long way", "long") && has("the long way", "lo"));
        assert!(has("(live) take", "live") && has("rock'n'roll", "roll"));
        assert!(!has("belong", "long") && !has("the long way", "ong"));
        assert!(has("belong to a long way", "long"));
        assert!(has("大東京", "東京") && !has("大阪", "東京"));
        assert!(has("anything", "") && !has("", "a"));
    }
}
