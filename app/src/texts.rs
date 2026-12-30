// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a person reads.

use beonux_texts::Language;
use beonux_video::ask::Trouble;

/// The French of every text, `English = French`.
pub const FRENCH: &str = include_str!("fr.txt");

/// A title, and a line that says more.
pub type Said = (&'static str, &'static str);

/// While the app looks for songs for the first time.
pub const LOOKING: Said = ("Looking for your music", "This takes a moment.");
/// No song was found.
pub const EMPTY: Said = (
    "No music yet",
    "Put your songs into the folder Music. They appear here by themselves.",
);
/// There are songs, and none names its album.
pub const NO_ALBUM: Said = (
    "No albums yet",
    "Your songs do not say which album they are from. You find them under Songs.",
);
/// There are songs, and none names who plays it.
pub const NOBODY: Said = (
    "No artists yet",
    "Your songs do not say who plays them. You find them under Songs.",
);
/// A search without a result.
pub const NOTHING: Said = ("Nothing found", "Try fewer letters, or another word.");

/// Why a song does not play. It comes after the name of the song.
#[must_use]
pub fn trouble(why: Trouble) -> &'static str {
    match why {
        Trouble::Broken => "This song is damaged.",
        Trouble::Unknown => "Nothing on this computer can read this kind of song.",
        Trouble::Empty | Trouble::Large => "There is nothing to hear in this file.",
        Trouble::Protected => "This song is protected, so other players cannot read it.",
        Trouble::Unlocked => "This computer cannot open songs safely.",
    }
}

/// How many songs there are.
#[must_use]
pub fn songs(count: usize, language: &Language) -> String {
    let word = if count == 1 { "song" } else { "songs" };
    language.say(&format!("{count} {word}"))
}

/// A length in thousandths of a second, as a person would say it.
#[must_use]
pub fn length(length: u64, language: &Language) -> String {
    match (length + 30_000) / 60_000 {
        0 => language.say("under a minute"),
        1 => language.say("1 minute"),
        minutes @ 2..60 => language.say(&format!("{minutes} minutes")),
        minutes => format!("{} h {} min", minutes / 60, minutes % 60),
    }
}

/// A length in thousandths of a second as a clock shows it. Nothing when it is not known.
#[must_use]
pub fn clock(length: u32) -> String {
    if length == 0 {
        return String::new();
    }
    beonux_video::words::clock(u64::from(length) * 1_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_and_counts_are_said_in_both_languages() {
        let (english, french) = (Language::default(), Language::new("fr", FRENCH));
        let all = [0, 60_000, 1_620_000, 5_220_000].map(|time| length(time, &english));
        assert_eq!(
            all,
            ["under a minute", "1 minute", "27 minutes", "1 h 27 min"]
        );
        assert_eq!(length(1_620_000, &french), "27 minutes");
        assert_eq!(
            [1, 6].map(|count| songs(count, &english)),
            ["1 song", "6 songs"]
        );
        assert_eq!(
            [1, 6].map(|count| songs(count, &french)),
            ["1 morceau", "6 morceaux"]
        );
        assert_eq!([0, 252_000].map(clock), ["", "4:12"]);
    }

    #[test]
    fn everything_that_can_go_wrong_has_its_french() {
        let french = Language::new("fr_FR.UTF-8", FRENCH);
        let all = [
            Trouble::Broken,
            Trouble::Unknown,
            Trouble::Empty,
            Trouble::Protected,
            Trouble::Large,
            Trouble::Unlocked,
        ];
        let more = [LOOKING, EMPTY, NO_ALBUM, NOBODY, NOTHING].map(|(title, more)| [title, more]);
        for text in all
            .map(trouble)
            .into_iter()
            .chain(more.into_iter().flatten())
        {
            assert_ne!(french.say(text), text);
        }
    }

    #[test]
    fn no_text_of_the_app_lacks_its_french() {
        let french = Language::new("fr", FRENCH);
        let sources = [
            include_str!("bar.rs"),
            include_str!("side.rs"),
            include_str!("page/entry.rs"),
            include_str!("page/head.rs"),
            include_str!("window/mod.rs"),
            include_str!("window/deeds.rs"),
            include_str!("window/show.rs"),
            include_str!("window/lists.rs"),
            include_str!("window/menu.rs"),
            include_str!("window/notice.rs"),
            include_str!("window/now.rs"),
            include_str!("page/row.rs"),
        ];
        // A person reads what begins with a capital letter. No other text here does.
        let is_app = |line: &&str| !line.starts_with("#[cfg(test)]");
        let lines = sources
            .iter()
            .flat_map(|source| source.lines().take_while(is_app));
        let is_code = |line: &&str| !line.trim_start().starts_with("//");
        let texts = lines
            .filter(is_code)
            .flat_map(|line| line.split('"').skip(1).step_by(2));
        let is_read = |text: &&str| {
            if *text == "BeonuxMusicWindow" {
                return false;
            }
            let mut letters = text.trim_start_matches("{count} ").chars();
            letters.next().is_some_and(char::is_uppercase) || text.starts_with("{count}")
        };
        let mut count = 0;
        for text in texts.filter(is_read) {
            count += 1;
            let has_line = FRENCH.contains(&format!("\n{text} = "));
            assert!(has_line || french.say(text) != text, "no French for {text}");
        }
        assert!(count > 40, "the texts are found: {count}");
    }

    #[test]
    fn every_look_has_its_french() {
        use beonux_music::looks::{Kind, Palette};
        let french = Language::new("fr", FRENCH);
        // These are the same in both languages.
        let same = [Kind::Radial.name(), "Beonux"];
        let names = Kind::ALL.map(Kind::name).into_iter();
        for name in names.chain(Palette::ALL.map(Palette::name)) {
            assert_eq!(french.say(name) == name, same.contains(&name), "{name}");
        }
    }

    #[test]
    fn the_menu_calls_the_app_as_its_window_does() {
        let entry = include_str!("../data/org.beonux.Music.desktop");
        let french = Language::new("fr", FRENCH).say("Audio Player");
        for line in [
            "Name=Audio Player".to_owned(),
            format!("Name[fr]={french}"),
            "Exec=beonux-music %F".to_owned(),
        ] {
            assert!(entry.lines().any(|found| found == line), "no line {line}");
        }
    }
}
