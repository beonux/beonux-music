// SPDX-License-Identifier: GPL-3.0-or-later
//! What each key does.

use gtk::gdk::{Key, ModifierType};

/// What a person asks for with a key or a button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    /// Play, or hold it.
    Toggle,
    /// To the next song.
    Next,
    /// To the start of the song, or to the one before.
    Previous,
    /// Without sound, or with it again.
    Mute,
    /// Into the search.
    Search,
    /// The look on the whole screen, or not any more.
    Full,
    /// The small player, or the large one again.
    Small,
    /// To the page before.
    Back,
    /// Close the window.
    Close,
    /// Open the user guide.
    Guide,
}

/// The control that has the keys now.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Focus {
    /// None of the two below.
    #[default]
    Page,
    /// The search, which takes every letter.
    Letters,
    /// A button, which the space bar presses.
    Button,
}

/// What this key does. On Beonux a shortcut has the Super key, as on a Mac, and elsewhere
/// the control key. Both work everywhere.
#[must_use]
pub fn deed(key: Key, held: ModifierType, focus: Focus) -> Option<Deed> {
    let command = ModifierType::CONTROL_MASK | ModifierType::SUPER_MASK | ModifierType::META_MASK;
    if held.contains(ModifierType::ALT_MASK) {
        return None;
    }
    if held.intersects(command) {
        return with_command(key);
    }
    let letter = || letter(key).filter(|_| focus != Focus::Letters);
    let space = || (key == Key::space && focus == Focus::Page).then_some(Deed::Toggle);
    plain(key).or_else(letter).or_else(space)
}

/// A letter alone, which is only a letter where a person types.
fn letter(key: Key) -> Option<Deed> {
    match key.to_lower() {
        Key::m => Some(Deed::Mute),
        Key::f => Some(Deed::Full),
        Key::i => Some(Deed::Small),
        _ => None,
    }
}

fn with_command(key: Key) -> Option<Deed> {
    match key.to_lower() {
        Key::f => Some(Deed::Search),
        Key::w | Key::q => Some(Deed::Close),
        Key::Right => Some(Deed::Next),
        Key::Left => Some(Deed::Previous),
        Key::bracketleft => Some(Deed::Back),
        _ => None,
    }
}

/// The keys that some keyboards have for music.
fn plain(key: Key) -> Option<Deed> {
    match key {
        Key::AudioPlay | Key::AudioPause => Some(Deed::Toggle),
        Key::AudioNext => Some(Deed::Next),
        Key::AudioPrev => Some(Deed::Previous),
        Key::Escape => Some(Deed::Back),
        Key::F11 => Some(Deed::Full),
        Key::F1 => Some(Deed::Guide),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: ModifierType = ModifierType::empty();

    #[test]
    fn every_key_does_what_its_shortcut_says() {
        let keys = [
            (Key::space, Deed::Toggle),
            (Key::AudioPlay, Deed::Toggle),
            (Key::AudioNext, Deed::Next),
            (Key::AudioPrev, Deed::Previous),
            (Key::M, Deed::Mute),
            (Key::Escape, Deed::Back),
            (Key::f, Deed::Full),
            (Key::F11, Deed::Full),
            (Key::F1, Deed::Guide),
            (Key::i, Deed::Small),
        ];
        for (key, wanted) in keys {
            assert_eq!(deed(key, NONE, Focus::Page), Some(wanted), "{key:?}");
        }
        for held in [ModifierType::CONTROL_MASK, ModifierType::SUPER_MASK] {
            for (key, wanted) in [
                (Key::f, Some(Deed::Search)),
                (Key::W, Some(Deed::Close)),
                (Key::Right, Some(Deed::Next)),
                (Key::Left, Some(Deed::Previous)),
                (Key::bracketleft, Some(Deed::Back)),
                (Key::space, None),
            ] {
                assert_eq!(deed(key, held, Focus::Letters), wanted, "{key:?}");
            }
        }
    }

    #[test]
    fn the_search_and_the_desktop_keep_their_keys() {
        assert_eq!(deed(Key::space, NONE, Focus::Letters), None);
        assert_eq!(deed(Key::m, NONE, Focus::Letters), None);
        assert_eq!(deed(Key::f, NONE, Focus::Letters), None);
        assert_eq!(deed(Key::space, NONE, Focus::Button), None);
        assert_eq!(
            deed(Key::Left, NONE, Focus::Page),
            None,
            "it moves in the page"
        );
        let alt = ModifierType::ALT_MASK | ModifierType::SUPER_MASK;
        assert_eq!(deed(Key::f, alt, Focus::Page), None);
    }
}
