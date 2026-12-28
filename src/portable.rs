//! Portable data location for this fork.
//!
//! All user data (settings, visibility rules, user themes, caches) lives in
//! a `data` directory beside the executable instead of the per-user config
//! directory, so the portable package can be moved or deleted as one folder.

use std::fs;
use std::path::{Path, PathBuf};

/// Directory beside the executable that holds all portable user data.
pub(crate) fn data_dir() -> PathBuf {
    if let Ok(executable) = std::env::current_exe()
        && let Some(parent) = executable.parent()
    {
        return parent.join("data");
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("data")
}

/// Copy a legacy per-user file into the portable data directory on first
/// launch, when the portable target does not exist yet. Best effort: any
/// failure simply leaves the app to start with fresh defaults.
pub(crate) fn migrate_legacy_file(target: &Path, legacy: &Path) {
    if target.exists() || !legacy.is_file() {
        return;
    }
    if let Some(parent) = target.parent()
        && fs::create_dir_all(parent).is_err()
    {
        return;
    }
    let _ = fs::copy(legacy, target);
}
