//! Where the profile, the key bindings and the log live:
//! $XDG_STATE_HOME/ascii-royale (~/.local/state/ascii-royale, or
//! %LOCALAPPDATA%\ascii-royale on Windows, without that variable).

use std::path::PathBuf;

pub fn state_dir() -> Option<PathBuf> {
    // tests never see the player's own files
    if cfg!(test) && !std::env::var_os("XDG_STATE_HOME").is_some_and(|d| {
        PathBuf::from(d).starts_with(std::env::temp_dir())
    }) {
        return None;
    }
    let set = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = set("XDG_STATE_HOME").or_else(|| {
        if cfg!(windows) {
            set("LOCALAPPDATA")
        } else {
            set("HOME").map(|h| h.join(".local").join("state"))
        }
    })?;
    Some(base.join("ascii-royale"))
}

/// The state folder's `name`; a file from the old place, in
/// ~/.config/ascii-royale, moves over the first time.
pub fn state_file(name: &str) -> Option<PathBuf> {
    let path = state_dir()?.join(name);
    if !path.exists() && !cfg!(test) {
        let old = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
            .map(|c| c.join("ascii-royale").join(name));
        if let Some(old) = old.filter(|p| p.is_file()) {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::rename(old, &path);
        }
    }
    Some(path)
}
