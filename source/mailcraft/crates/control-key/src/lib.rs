// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The control channel's key file, one rule for the app (which writes it) and the MCP bridge
//! (which reads it): `<settings>/control-key.local-<port>`. See `docs/control-protocol.md`, Keys.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use std::path::{Path, PathBuf};

pub mod proof;
#[cfg(test)]
mod proof_tests;
#[cfg(test)]
mod tests;

/// PrsfMail's own folder name, so it never shares data with an installed MailCraft.
pub const FOLDER: &str = if cfg!(any(windows, target_os = "macos")) { "PrsfMail" } else { "prsfmail" };

/// The folder beside the program that holds every user's data (Windows).
pub const DATA: &str = "Data";

/// The app's settings folder (preferences, logs, key files, the mailbox).
///
/// Windows: `<program folder>\Data\<user>\PrsfMail`, one folder per Windows user beside
/// `PrsfMail.exe`; only when the program folder can't be written to (an installed copy in
/// Program Files) `%APPDATA%\PrsfMail`. macOS `~/Library/Application Support/PrsfMail`,
/// otherwise `$XDG_CONFIG_HOME/prsfmail` or `~/.config/prsfmail`.
pub fn settings_dir() -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support").join(FOLDER))
    } else if cfg!(windows) {
        program_user_dir().map(|u| u.join(FOLDER)).or_else(|| std::env::var_os("APPDATA").map(|a| PathBuf::from(a).join(FOLDER)))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|c| c.join(FOLDER))
    }
}

/// This Windows user's folder beside the program (`<program folder>\Data\<user>`), or `None`
/// off Windows or when the program folder can't be written to. Worked out once per run.
pub fn program_user_dir() -> Option<PathBuf> {
    static DIR: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        if !cfg!(windows) {
            return None;
        }
        let exe = std::env::current_exe().ok()?;
        let user = std::env::var("USERNAME").unwrap_or_default();
        let dir = user_dir_in(exe.parent()?, &user);
        writable(&dir).then_some(dir)
    })
    .clone()
}

/// `<program>/Data/<user>`, with the user's name kept to characters safe in a folder name.
pub fn user_dir_in(program: &Path, user: &str) -> PathBuf {
    let safe: String = user.chars().filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' ' | '.')).collect();
    let safe = safe.trim().trim_matches('.').trim();
    program.join(DATA).join(if safe.is_empty() { "user" } else { safe })
}

/// Whether `dir` exists (made if needed) and a file can be written in it.
fn writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".write-test-{}", std::process::id()));
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// `<settings>/control-key.local-<port>`: named by the port the app listens on, so a bridge that
/// connects to a port finds the key of the app on that port. (Inside Flatpak the name once held
/// the instance id, which differs for every `flatpak run`, so a bridge run as an instance of its
/// own never found the app's key, #1199.) Only one app can hold a port, so one file per port is
/// enough, and a stale file from an earlier run is replaced when the app starts.
pub fn key_path(settings: &Path, port: u16) -> PathBuf {
    settings.join(format!("control-key.local-{port}"))
}
