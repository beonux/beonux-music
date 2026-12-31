// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program that a test starts, as this system can lock it in.

use std::path::{Path, PathBuf};

/// Linux locks in any program.
#[cfg(target_os = "linux")]
pub fn closed(program: &Path, _: &str) -> PathBuf {
    program.into()
}

/// macOS locks in an app that is signed for it. Each run has a folder of its own, and the copy stays there.
#[cfg(target_os = "macos")]
pub fn closed(program: &Path, name: &str) -> PathBuf {
    // The whole app is there already: the tests try its own programs.
    let file = program.file_name().unwrap();
    let whole = std::env::var_os("READERS").map(|folder| Path::new(&folder).join(file));
    if let Some(program) = whole.filter(|program| program.is_file()) {
        return program;
    }
    let app = std::env::temp_dir().join(format!("beonux-music-{}/{name}.app", std::process::id()));
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/../mac/bundle.py");
    let mut command = std::process::Command::new(script);
    command.arg("close").arg(program).arg(&app);
    // GStreamer lies here, as mac/parts.py has built it.
    let parts = concat!(env!("CARGO_MANIFEST_DIR"), "/../.parts");
    let parts = std::fs::canonicalize(parts).unwrap();
    let out = command.arg(parts).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    app.join("Contents/MacOS").join(file)
}
