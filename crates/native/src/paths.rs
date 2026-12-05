//! Where ranger keeps its own data.
//!
//! One directory per user, chosen by the platform's own convention, holding only files
//! ranger wrote. Removing the directory resets the application.
//!
//! The folder policy — an absolute environment override, the platform's per-user
//! directories, a writability probe and the fallback — is [`vn_platform::paths`]'s. What
//! stays here is the list of files ranger keeps inside that folder, because their names are
//! this application's contract with an existing installation.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use vn_platform::paths::Paths;

/// The environment variable that moves ranger's data directory.
///
/// It exists for two callers that cannot use the platform directory: the soak harness,
/// which needs a disposable profile, and a person who wants a second, inspectable
/// profile beside their daily one. The value must be an absolute path; a relative one is
/// refused, because a data directory that moves with the working directory is how a
/// "portable" tool ends up writing into whatever folder launched it.
pub const DATA_DIR_ENV: &str = "VN_RANGER_DATA_DIR";

/// The name the platform's folders are built from.
const APP: &str = "vn-ranger";

/// The prefix of the override variable, as `vn_platform::paths` spells it.
const ENV_PREFIX: &str = "VN_RANGER";

/// The folders ranger owns, resolved once at the first call.
fn paths() -> &'static Paths {
    static CHOSEN: OnceLock<Paths> = OnceLock::new();
    CHOSEN.get_or_init(|| {
        Paths::for_app(APP, ENV_PREFIX).unwrap_or_else(|error| {
            // A refused override or a machine with no home folder is not a reason to have
            // no data directory; it is a reason to say where the files went. The window
            // shows `data_dir_note` for exactly this.
            log::warn!("vn-ranger: {error}; using a folder under the temporary directory");
            Paths::under(APP, std::env::temp_dir().join("vn-ranger-data"))
        })
    })
}

/// The application's data directory.
///
/// On Windows this is under `%APPDATA%`, on macOS under `Application Support`, and on
/// Linux under `$XDG_DATA_HOME` or `~/.local/share`. `VN_RANGER_DATA_DIR`, when it holds
/// an absolute path, replaces all three.
#[must_use]
pub fn data_dir() -> PathBuf {
    paths().data_dir.clone()
}

/// The user's home directory, for the folders outside the data directory.
#[must_use]
pub fn home() -> PathBuf {
    paths().home.clone()
}

/// Why the data directory is the one it is, when it is not the usual one.
///
/// The sentence comes from the foundation: it knows which folder refused a write and
/// which one took over.
#[must_use]
pub fn data_dir_note() -> Option<String> {
    paths().fallback_note.clone()
}

/// Where triage exports are written: one folder per export, each with a manifest.
#[must_use]
pub fn exports_dir() -> PathBuf {
    data_dir().join("exports")
}

/// Where exported reports are written.
#[must_use]
pub fn reports_dir() -> PathBuf {
    data_dir().join("reports")
}

/// Where local `.hdb` and `.hsb` signature databases are read from.
#[must_use]
pub fn signatures_dir() -> PathBuf {
    data_dir().join("signatures")
}

/// The file a second launch touches to ask the running window to come forward.
///
/// Kept for the log line and the diagnostics; the request itself is
/// [`vn_platform::instance`]'s `window.wake`.
#[must_use]
pub fn wake_path() -> PathBuf {
    data_dir().join("wake")
}

/// Where the last snapshot is kept, so a launch shows something before the scan ends.
#[must_use]
pub fn last_snapshot_path() -> PathBuf {
    data_dir().join("last-scan.json")
}

/// Where the accepted baseline is kept.
///
/// The baseline is a snapshot a person chose to keep, not the newest scan. It is only
/// written when someone asks for it.
#[must_use]
pub fn baseline_path() -> PathBuf {
    data_dir().join("baseline.json")
}

/// Where the person's suppressions are kept.
#[must_use]
pub fn suppressions_path() -> PathBuf {
    data_dir().join("suppressions.json")
}

/// Where the interface preferences are kept.
#[must_use]
pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

/// The action journal: one append-only file plus its rotations.
#[must_use]
pub fn journal_path() -> PathBuf {
    data_dir().join("journal.ndjson")
}

/// Where quarantined files live, one directory per entry.
#[must_use]
pub fn quarantine_dir() -> PathBuf {
    data_dir().join("quarantine")
}

/// Where rule packs and their public keys live.
#[must_use]
pub fn packs_dir() -> PathBuf {
    data_dir().join("packs")
}

/// Where the extra watched folders are kept.
#[must_use]
pub fn watch_roots_path() -> PathBuf {
    data_dir().join("watch-roots.json")
}

/// The folders the file watcher reads.
///
/// Only directories that exist are returned, so the interface never claims to watch a
/// folder the system does not have. The temporary directory is watched on every
/// platform; the startup folders are the ones the collectors already read.
#[must_use]
pub fn watch_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(dirs) = directories::UserDirs::new() {
        for dir in [dirs.download_dir(), dirs.desktop_dir()].into_iter().flatten() {
            roots.push(dir.to_path_buf());
        }
    }
    let home = home();
    roots.push(home.join(".config").join("autostart"));
    roots.push(home.join("Library").join("LaunchAgents"));
    if let Some(appdata) = std::env::var_os("APPDATA") {
        roots.push(
            PathBuf::from(appdata)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Startup"),
        );
    }
    roots.push(std::env::temp_dir());
    roots.retain(|path| path.is_dir());
    let mut seen = std::collections::HashSet::new();
    roots.retain(|path| seen.insert(path.clone()));
    roots
}

/// Create a directory and every parent that is missing.
pub fn ensure_dir(path: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(path)
}

/// Whether this program may create a file in `directory`.
#[must_use]
pub fn writable(directory: &Path) -> bool {
    vn_platform::paths::probe(directory)
}

/// A report path with a sortable, human-readable timestamp.
#[must_use]
pub fn report_path(extension: &str) -> PathBuf {
    reports_dir().join(format!(
        "vn-ranger-{}.{}",
        crate::now_unix(),
        extension.trim_start_matches('.')
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_names_are_the_contract_an_installation_already_has() {
        // A rename here silently opens a new profile, so the names are pinned.
        assert_eq!(
            last_snapshot_path().file_name().and_then(|name| name.to_str()),
            Some("last-scan.json")
        );
        assert_eq!(
            journal_path().file_name().and_then(|name| name.to_str()),
            Some("journal.ndjson")
        );
        assert_eq!(
            settings_path().file_name().and_then(|name| name.to_str()),
            Some("settings.json")
        );
        assert!(signatures_dir().ends_with("signatures"));
        assert!(quarantine_dir().ends_with("quarantine"));
    }

    #[test]
    fn watch_roots_exist_and_are_unique() {
        let roots = watch_roots();
        assert!(
            !roots.is_empty(),
            "the temporary directory always exists and is watched"
        );
        let mut unique = std::collections::HashSet::new();
        for root in &roots {
            assert!(root.is_dir(), "{} should be a directory", root.display());
            assert!(unique.insert(root.clone()), "{} appears twice", root.display());
        }
    }
}
