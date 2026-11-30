// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The control channel's key file, one rule for the app (which writes it) and the MCP bridge
//! (which reads it): `<settings>/control-key.<instance>`. See `docs/control-protocol.md`, Keys.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

use std::path::{Path, PathBuf};

pub mod proof;
#[cfg(test)]
mod proof_tests;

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

/// The `instance-id=` value of a `/.flatpak-info` file, only when it is `[A-Za-z0-9_-]+` (it
/// becomes part of a file name).
pub fn parse_instance_id(info: &str) -> Option<String> {
    let v = info.lines().find_map(|l| l.strip_prefix("instance-id="))?.trim();
    (!v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')).then(|| v.to_string())
}

/// The Flatpak instance id, or `None` outside Flatpak.
pub fn instance_id() -> Option<String> {
    parse_instance_id(&std::fs::read_to_string("/.flatpak-info").ok()?)
}

/// `<settings>/control-key.<instance>`, with `<instance>` the Flatpak instance id or
/// `local-<port>`.
pub fn key_path(settings: &Path, port: u16) -> PathBuf {
    key_path_for(settings, instance_id().as_deref(), port)
}

fn key_path_for(settings: &Path, instance: Option<&str>, port: u16) -> PathBuf {
    match instance {
        Some(id) => settings.join(format!("control-key.{id}")),
        None => settings.join(format!("control-key.local-{port}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn instance_id_only_safe_values() {
        assert_eq!(parse_instance_id("[Instance]\ninstance-id=abc_123-X\n").as_deref(), Some("abc_123-X"));
        assert_eq!(parse_instance_id("instance-id= 42 \n").as_deref(), Some("42"));
        // It ends up in a file name.
        assert_eq!(parse_instance_id("instance-id=../etc\n"), None);
        assert_eq!(parse_instance_id("instance-id=a/b\n"), None);
        assert_eq!(parse_instance_id("instance-id=a b\n"), None);
        assert_eq!(parse_instance_id("instance-id=..\n"), None);
        assert_eq!(parse_instance_id("instance-id=\n"), None);
        assert_eq!(parse_instance_id("app=io.github.billsecond.mailcraft\n"), None);
    }

    #[test]
    fn each_user_gets_a_safe_folder_beside_the_program() {
        let program = Path::new("/programs/PrsfMail");
        assert_eq!(user_dir_in(program, "Roy"), program.join("Data").join("Roy"));
        assert_ne!(user_dir_in(program, "Roy"), user_dir_in(program, "Dana"));
        // A name can't climb out of the Data folder or be empty.
        for bad in ["..", "../x", "a/b", "a\\b", "", "   "] {
            let dir = user_dir_in(program, bad);
            assert!(dir.starts_with(program.join("Data")) && dir != program.join("Data"), "{bad:?} → {}", dir.display());
            assert_eq!(dir.parent(), Some(program.join("Data").as_path()), "{bad:?}");
        }
    }

    #[test]
    fn key_file_per_instance() {
        let dir = Path::new("/settings/mailcraft");
        assert_eq!(key_path_for(dir, Some("1234"), 7981), dir.join("control-key.1234"));
        assert_eq!(key_path_for(dir, None, 7981), dir.join("control-key.local-7981"));
        assert_eq!(key_path_for(dir, None, 7982), dir.join("control-key.local-7982"));
        if instance_id().is_none() {
            assert_eq!(key_path(dir, 7981), dir.join("control-key.local-7981"));
        }
    }

    #[test]
    fn settings_dir_is_the_apps_folder() {
        if let Some(d) = settings_dir() {
            let name = d.file_name().and_then(|n| n.to_str()).unwrap_or("");
            assert_eq!(name, FOLDER, "{}", d.display());
        }
    }
}
