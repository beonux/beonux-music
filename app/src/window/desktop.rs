// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the media keys and the lock screen reach of the music.

use std::cell::RefCell;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use beonux_music::{Reader, Repeat};
use beonux_video_app::remote::{Again, Item, Now, Order, Remote, Status};
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gio, glib};

use super::show::state;
use super::Window;
use crate::covers::texture;
use crate::session::Session;

/// A cover for the desktop has at most so many points on a side.
const SIDE: u32 = 576;

/// The cover of the present song in a file, as the desktop wants it.
#[derive(Debug, Default)]
pub struct Sleeve {
    song: RefCell<PathBuf>,
    /// The file, once the cover is in it.
    file: RefCell<Option<PathBuf>>,
}

impl Sleeve {
    /// Another song. The old cover is gone. False when it is the same one as before.
    fn change(&self, song: &Path) -> bool {
        let is_other = *self.song.borrow() != song;
        if is_other {
            self.song.replace(song.to_owned());
            // Nobody else writes there, so it can be missing only when a person took it away.
            let file = self.file.take();
            file.into_iter()
                .for_each(|file| fs::remove_file(file).unwrap_or_default());
        }
        is_other
    }

    /// Throw the file away.
    pub fn clear(&self) {
        self.change(Path::new(""));
    }
}

impl Window {
    /// The desktop reaches the music through this.
    pub fn hold(&self, remote: &Rc<Remote>) {
        let window = self.downgrade();
        let hold = remote.hold(move |order| {
            window.upgrade().inspect(|window| window.obey(order));
        });
        hold.take();
        self.imp().hold.replace(Some(hold));
        self.tell_the_desktop();
    }

    pub(super) fn tell_the_desktop(&self) {
        let hold = self.imp().hold.borrow();
        let now = hold.as_ref().zip(self.ask(told));
        now.into_iter().for_each(|(hold, mut now)| {
            now.item.iter_mut().for_each(|item| self.add_cover(item));
            hold.tell(now);
        });
    }

    fn add_cover(&self, item: &mut Item) {
        let sleeve = &self.imp().sleeve;
        if sleeve.change(&item.path) {
            self.draw_cover(item);
        }
        item.picture.clone_from(&sleeve.file.borrow());
    }

    /// Have the cover drawn, and tell the desktop where it is.
    fn draw_cover(&self, item: &Item) {
        let (window, song) = (self.downgrade(), item.path.clone());
        let name = format!("beonux-music-{}-{}.png", std::process::id(), item.number);
        let file = glib::user_runtime_dir().join(name);
        let reader = self.parts().setup.reader.clone();
        glib::spawn_future_local(async move {
            let (from, into) = (song.clone(), file.clone());
            let drawn = gio::spawn_blocking(move || draw(reader, &from, &into));
            let is_drawn = drawn.await.is_ok_and(|drawn| drawn.is_some());
            let window = window.upgrade().filter(|_| is_drawn);
            window.inspect(|window| window.take_cover(&song, file));
        });
    }

    fn take_cover(&self, song: &Path, file: PathBuf) {
        let sleeve = &self.imp().sleeve;
        if *sleeve.song.borrow() == song {
            sleeve.file.replace(Some(file));
            self.tell_the_desktop();
        } else {
            // Another song has come meanwhile.
            fs::remove_file(file).unwrap_or_default();
        }
    }

    fn obey(&self, order: Order) {
        match order {
            Order::Raise => self.present(),
            Order::Quit => self.close(),
            Order::Open(path) => self.open(vec![path]),
            _ => self.change(|session| obey(session, &order)),
        }
    }
}

/// Write the cover of this song into a file. Nothing when it has none.
fn draw(reader: PathBuf, song: &Path, file: &Path) -> Option<()> {
    let song = File::open(song).ok();
    let read = song.and_then(|song| Reader::new(reader).read(song, SIDE).ok());
    let cover = read.and_then(|(_, cover)| cover)?;
    texture(cover).save_to_png(file).ok()
}

fn told(session: &Session) -> Now {
    let bar = state(session);
    let queue = session.queue();
    let status = match (bar.is_playing, session.player().decoders().is_empty()) {
        (true, _) => Status::Playing,
        (false, true) => Status::Stopped,
        (false, false) => Status::Paused,
    };
    let again = match queue.repeat() {
        Repeat::Off => Again::Never,
        Repeat::One => Again::One,
        Repeat::All => Again::All,
    };
    let item = session.now().map(|(id, song)| Item {
        number: id.number().into(),
        path: song.path.clone(),
        title: song.name(),
        artist: song.tags.artist.clone().or(song.owner().map(str::to_owned)),
        album: song.tags.album.clone(),
        length: bar.length,
        picture: None,
    });
    Now {
        status,
        item,
        place: bar.place,
        volume: bar.volume,
        speed: 1.0,
        order: Some((queue.is_shuffled(), again)),
    }
}

/// Do to the music what the desktop asks for.
fn obey(session: &mut Session, order: &Order) {
    let is_playing = session.player().is_playing();
    let is_so = matches!(
        (order, is_playing),
        (Order::Play, true) | (Order::Pause, false)
    );
    match *order {
        Order::Next => session.next(),
        Order::Previous => session.previous(),
        Order::Play | Order::Pause | Order::Toggle if !is_so => session.toggle(),
        Order::Stop => session.stop(),
        Order::Jump(place) => session.jump(place),
        _ => set(session, order),
    }
}

/// The songs always play as fast as they were made.
fn set(session: &mut Session, order: &Order) {
    match *order {
        Order::Volume(volume) => session.set_volume(volume),
        Order::Shuffle(is_shuffled) => session.set_shuffled(is_shuffled),
        Order::Again(Again::Never) => session.set_repeat(Repeat::Off),
        Order::Again(Again::One) => session.set_repeat(Repeat::One),
        Order::Again(Again::All) => session.set_repeat(Repeat::All),
        _ => (),
    }
}
