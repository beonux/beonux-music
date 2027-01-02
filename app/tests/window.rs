// SPDX-License-Identifier: GPL-3.0-or-later
//! Audio Player as a whole, on a screen that nobody sees.
//!
//! With `SHOTS=FOLDER` and `LIBRARY=FOLDER` one step also saves what every page looks like with
//! that music.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "support/desk.rs"]
mod desk;
#[path = "support/found.rs"]
mod found;
#[path = "support/lists.rs"]
mod lists;
#[path = "support/looks.rs"]
mod looks;
#[path = "support/now.rs"]
mod now;
#[path = "support/person.rs"]
mod person;
#[path = "support/plays.rs"]
mod plays;
#[path = "support/program.rs"]
mod program;
#[path = "support/sliders.rs"]
mod sliders;
#[path = "support/small.rs"]
mod small;
#[path = "support/stage.rs"]
mod stage;
#[path = "support/trouble.rs"]
mod trouble;

/// What is tried, and how.
const TRIES: [(&str, fn()); 82] = [
    ("three songs of an album are one tone again", plays::album),
    ("the time belongs to the song that is heard", plays::time),
    ("a song goes on from the place of the knob", plays::jump),
    ("a jump counts before the song has begun", plays::early_jump),
    ("another song takes the place of the first", plays::another),
    (
        "a jump leaves the song after it alone",
        plays::jump_before_another,
    ),
    (
        "a jump from the end of a song leaves the next one whole",
        plays::jump_from_the_end,
    ),
    ("a decoder that has died is told", plays::dead),
    (
        "a decoder that dies after its song holds nobody up",
        plays::dead_after_the_end,
    ),
    ("a file that is no song is told", plays::broken),
    ("a computer without sound is told", plays::deaf),
    ("the volume is as loud as an ear hears it", plays::volume),
    ("somebody who looks sees what is heard", plays::watched),
    ("the sliders change what is heard", plays::equalized),
    ("the sliders of the page change the sound", sliders::moves),
    ("the sliders stand where a person left them", sliders::keeps),
    ("every slider has room for a finger", sliders::fits),
    ("the look follows the song on its page", now::follows),
    ("a look and its colours are chosen and kept", now::chooses),
    ("the look has the full screen for itself", now::full),
    ("a cover keeps its songs on the full screen", now::wide),
    ("a look is chosen from any page", now::leads),
    ("the hands reach the song and what follows", now::hands),
    ("shuffle and repeat are the same in both places", now::order),
    ("the window wears the colours of a cover", now::wears),
    ("an album plays from one song to the next", person::album),
    ("the bar moves the song and the sound", person::bar),
    ("the keys do what the buttons do", person::keys),
    ("every way leads to its page and back", person::ways),
    ("a playlist is made, named and kept", lists::makes),
    (
        "the songs of a playlist change their places",
        lists::changes,
    ),
    ("a finger carries a line of a playlist", lists::carries),
    ("the menu tells about the app", lists::tells_about_the_app),
    ("the guide opens once, and Quit ends all", lists::guides),
    (
        "the menu asks for the file of a playlist",
        lists::asks_for_files,
    ),
    (
        "a playlist names a song that is unknown",
        lists::names_the_unknown,
    ),
    ("a deleted playlist comes back", lists::deletes),
    ("a page without a playlist changes none", lists::has_none),
    ("what was done is told for a while", lists::told_for_a_while),
    ("other players share their playlists", lists::hands_on),
    ("a playlist waits for a song that is gone", lists::waits),
    ("the menu changes the order of the songs", person::order),
    (
        "a song is wanted again when the next one is heard",
        person::late,
    ),
    ("the window shrinks to its song", small::shrinks),
    (
        "the app for macOS has every symbol",
        looks::brings_its_symbols,
    ),
    ("the small player goes back to its page", small::goes_back),
    ("other pages end the small player", small::ends),
    ("the full screen gives the size back", small::comes_back),
    ("a new window has chosen no button", small::starts_free),
    ("another song begins at its start", found::another_start),
    ("an open list has the keys", found::open_list),
    ("a key brings the controls back", found::unseen_controls),
    ("a turned window changes its buttons", found::turned),
    ("the cover belongs to its song", found::old_cover),
    (
        "nothing is announced behind the last song",
        found::nothing_next,
    ),
    (
        "the key of the search leaves the song",
        found::search_from_listening,
    ),
    (
        "a cover is read again when it is there",
        found::unready_cover,
    ),
    (
        "a new cover takes the place of the old one",
        found::new_cover,
    ),
    ("a carried line can be read", found::carried_line),
    (
        "the song from last time goes on where it was",
        person::again,
    ),
    ("an album can belong to several artists", trouble::mixed),
    (
        "albums that are found leave the page at its top",
        trouble::found,
    ),
    ("songs come and go while the window is open", trouble::gone),
    ("a list that is lost is made again", trouble::forgets),
    ("a long album can be scrolled", person::scrolls),
    (
        "an order that changes late still counts",
        person::late_order,
    ),
    ("a damaged song is told and passed over", trouble::damaged),
    ("a song from elsewhere can be dropped", trouble::dropped),
    (
        "the window opens on a computer that lacks something",
        trouble::poor,
    ),
    (
        "the music ends in peace without a decoder",
        trouble::without_a_decoder,
    ),
    ("a person without music reads what to do", trouble::empty),
    ("the program plays what it is started with", program::run),
    ("the media keys reach the music", desk::keys),
    ("the desktop changes the order of the songs", desk::order),
    ("the desktop gets the cover of the song", desk::cover),
    ("every page has its look", looks::tour),
    ("a narrow window has room for everything", looks::narrow),
    ("a common window has room for everything", looks::middle),
    ("no title stands under the handle", looks::titles),
    ("the largest letters have room too", looks::large),
    ("every control has room for a finger", looks::finger),
    ("nothing lies over the first song", looks::free),
];

fn main() {
    stage::forget_recent_files();
    gtk::init().expect("a screen, such as that of xvfb-run");
    beonux_music_app::program::install_the_style();
    let wanted = std::env::args().nth(1).unwrap_or_default();
    for (name, attempt) in TRIES.into_iter().filter(|(name, _)| name.contains(&wanted)) {
        attempt();
        println!("ok    {name}");
    }
    if wanted.is_empty() {
        stage::reach::assert_that_so_many_were_tried(100);
    }
}
