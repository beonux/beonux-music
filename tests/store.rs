// SPDX-License-Identifier: MIT OR Apache-2.0
//! The index on the disk, also when the writing was cut short.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod common;

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;

use beonux_music::index::{sealed, Origin};
use beonux_music::{Index, Store};
use common::song;

/// A folder of its own for each test, gone at its end.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let own = format!("beonux-music-{}-{name}", std::process::id());
        let path = std::env::temp_dir().join(own);
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn data_folder(&self) -> PathBuf {
        self.0.join("data/music")
    }

    fn path(&self, name: &str) -> PathBuf {
        self.data_folder().join(name)
    }

    fn names(&self) -> Vec<String> {
        let entries = fs::read_dir(self.data_folder()).unwrap();
        let names = entries.map(|entry| entry.unwrap().file_name());
        let mut names: Vec<String> = names.map(|name| name.into_string().unwrap()).collect();
        names.sort();
        names
    }

    /// What the app finds when it starts.
    fn opened(&self) -> (Store, usize, Origin) {
        let (store, index, origin) = Store::open(&self.data_folder()).unwrap();
        (store, index.library.songs().len(), origin)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// An index with so many songs.
fn with(songs: u16) -> Index {
    let mut index = Index::default();
    for number in 1..=songs {
        let mut there = song("a", "b", "c", number);
        there.path = format!("/music/{number}").into();
        index.library.put(there);
    }
    index
}

/// A folder in which one song and then two songs were written.
fn written(name: &str) -> Folder {
    let folder = Folder::new(name);
    let (store, songs, origin) = folder.opened();
    assert_eq!((songs, origin), (0, Origin::Nowhere));
    store.write(&with(1)).unwrap();
    store.write(&with(2)).unwrap();
    folder
}

#[test]
fn the_last_index_is_read_and_the_one_before_is_kept() {
    let folder = written("last");
    assert_eq!(folder.names(), ["index", "index.old"]);
    let (_, songs, origin) = folder.opened();
    assert_eq!((songs, origin), (2, Origin::Last));
    let old = fs::read(folder.path("index.old")).unwrap();
    assert_eq!(Index::from_bytes(&old).unwrap().library.songs().len(), 1);
}

#[test]
fn nobody_else_can_read_what_a_person_hears() {
    let folder = written("private");
    let rights = |path: PathBuf| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(rights(folder.data_folder()), 0o700);
    assert_eq!(rights(folder.path("index")), 0o600);
    assert_eq!(rights(folder.path("index.old")), 0o600);
}

#[test]
fn a_stop_at_any_moment_leaves_the_old_or_the_new_index() {
    let next = with(3).to_bytes();
    // The new file grows, then the two names change one after the other.
    for part in [0, 1, next.len() / 2, next.len()] {
        let folder = written(&format!("cut-{part}"));
        fs::write(folder.path("index.new"), &next[..part]).unwrap();
        let (store, songs, origin) = folder.opened();
        assert_eq!((songs, origin), (2, Origin::Last));
        store.write(&with(4)).unwrap();
        assert_eq!(folder.opened().1, 4);
        assert_eq!(folder.names(), ["index", "index.old"]);
    }
    let folder = written("between");
    fs::write(folder.path("index.new"), &next).unwrap();
    fs::rename(folder.path("index"), folder.path("index.old")).unwrap();
    let (store, songs, origin) = folder.opened();
    assert_eq!((songs, origin), (2, Origin::Before));
    store.write(&with(4)).unwrap();
    assert_eq!(folder.opened().1, 4);
    let old = fs::read(folder.path("index.old")).unwrap();
    assert_eq!(Index::from_bytes(&old).unwrap().library.songs().len(), 2);
}

#[test]
fn a_damaged_index_is_put_aside_and_the_one_before_is_used() {
    let folder = written("damaged");
    fs::write(folder.path("index.aside-1"), "an earlier one").unwrap();
    let mut bytes = fs::read(folder.path("index")).unwrap();
    bytes[20] ^= 1;
    fs::write(folder.path("index"), &bytes).unwrap();
    let (store, songs, origin) = folder.opened();
    assert_eq!((songs, origin), (1, Origin::Before));
    assert_eq!(fs::read(folder.path("index.aside-2")).unwrap(), bytes);
    // The good one stays until a new one is there.
    store.write(&with(5)).unwrap();
    assert_eq!(
        folder.names(),
        ["index", "index.aside-1", "index.aside-2", "index.old"]
    );
    assert_eq!(folder.opened().1, 5);
}

#[test]
fn an_index_from_a_newer_app_is_never_overwritten() {
    let folder = written("newer");
    let newer = sealed(2, b"what we do not know yet");
    fs::write(folder.path("index"), &newer).unwrap();
    fs::write(folder.path("index.old"), &newer).unwrap();
    let (store, songs, origin) = folder.opened();
    assert_eq!((songs, origin), (0, Origin::Lost));
    store.write(&with(1)).unwrap();
    for name in ["index.aside-1", "index.aside-2"] {
        assert_eq!(fs::read(folder.path(name)).unwrap(), newer);
    }
}

#[test]
fn a_disk_that_refuses_changes_nothing() {
    let folder = written("refused");
    let (store, ..) = folder.opened();
    // A folder stands where the new file belongs, as when the disk cannot be written.
    fs::create_dir(folder.path("index.new")).unwrap();
    assert!(store.write(&with(3)).is_err());
    assert_eq!(folder.opened().1, 2);
    fs::remove_dir(folder.path("index.new")).unwrap();
    // The one before cannot be replaced.
    fs::remove_file(folder.path("index.old")).unwrap();
    fs::create_dir(folder.path("index.old")).unwrap();
    assert!(store.write(&with(3)).is_err());
    assert_eq!(folder.opened().1, 2);
}

#[test]
fn a_full_disk_keeps_the_last_index() {
    let folder = written("full");
    let (store, ..) = folder.opened();
    // One device has no room, and the other cannot say that it has written.
    for device in ["/dev/full", "/dev/null"] {
        symlink(device, folder.path("index.new")).unwrap();
        assert!(store.write(&with(3)).is_err());
        assert_eq!(folder.opened().1, 2);
        fs::remove_file(folder.path("index.new")).unwrap();
    }
}

#[test]
fn a_folder_without_rights_is_left_as_it_is() {
    let folder = written("rights");
    fs::write(folder.path("index"), "damaged").unwrap();
    // It can be read and not changed, and then not even be read.
    for rights in [0o500, 0o300] {
        fs::set_permissions(folder.data_folder(), fs::Permissions::from_mode(rights)).unwrap();
        let tried = folder.path("tried");
        if fs::read_dir(folder.data_folder()).is_ok() && fs::File::create(&tried).is_ok() {
            fs::remove_file(tried).unwrap();
            continue; // Rights stop nobody here, as when root builds a package.
        }
        assert!(Store::open(&folder.data_folder()).is_err());
    }
    fs::set_permissions(folder.data_folder(), fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(folder.names(), ["index", "index.old"]);
    assert_eq!(folder.opened().2, Origin::Before);
}

#[test]
fn an_index_that_cannot_be_opened_is_not_taken_for_damage() {
    let folder = written("unreadable");
    fs::remove_file(folder.path("index")).unwrap();
    fs::create_dir(folder.path("index")).unwrap();
    assert!(Store::open(&folder.data_folder()).is_err());
    assert_eq!(folder.names(), ["index", "index.old"]);
    assert!(Store::open(&folder.path("index.old")).is_err());
}
