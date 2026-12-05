//! One ranger window per data directory.
//!
//! Two windows would each scan and each write `last-scan.json`, and the loser of that
//! race sees an access denial. The lock is [`vn_platform::instance`]'s: an advisory
//! exclusive lock on `window.lock`, released by the operating system when the handle
//! closes — including when the process is killed, which a lock *file* cannot promise.
//!
//! The wake and stop requests are files beside it (`window.wake`, `window.stop`), so a
//! second launch can raise or replace the running window without a socket or a pipe.
//!
//! Two things stay this application's: the sentence a person reads when a window is
//! already open, and the rule that a lock which cannot be written is not a reason to have
//! no window at all.

pub use vn_platform::instance::InstanceGuard;

/// Why the instance lock is not held.
#[derive(Debug)]
pub enum LockError {
    /// Another ranger window is running, and it is the one to use.
    Running(String),
    /// The lock file could not be created. That is a fact about this machine, not a reason
    /// to refuse to open a window.
    Unwritable(String),
}

impl std::fmt::Display for LockError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Running(reason) | Self::Unwritable(reason) => formatter.write_str(reason),
        }
    }
}

/// Take the data directory's instance lock, or say which kind of refusal it was.
pub fn acquire() -> Result<InstanceGuard, LockError> {
    InstanceGuard::acquire(&crate::paths::data_dir()).map_err(|error| match error {
        vn_platform::instance::LockError::Held => LockError::Running(
            "Another ranger window is already running for this data folder. Close it, or use that window."
                .to_owned(),
        ),
        vn_platform::instance::LockError::Io(cause) => LockError::Unwritable(format!(
            "The instance lock could not be written: {cause}. Ranger will run anyway, without it."
        )),
    })
}

/// Ask the running window to come forward.
pub fn wake() -> Result<(), String> {
    vn_platform::instance::request_wake(&crate::paths::data_dir())
        .map_err(|error| format!("Could not ask the running window to come forward: {error}"))
}

/// Clear a wake file left by a crash, without raising anything.
pub fn clear_stale_wake() {
    let _ = vn_platform::instance::take_wake(&crate::paths::data_dir());
}

/// Ask the running window to stop, so this build can take its place.
///
/// Only `--replace` writes this. An ordinary second launch raises the window instead, because
/// ending a program a person is reading is not something a shortcut should do quietly.
pub fn request_stop() -> Result<(), String> {
    vn_platform::instance::request_stop(&crate::paths::data_dir())
        .map_err(|error| format!("Could not ask the running window to stop: {error}"))
}

/// Take a stop request, which is the same question as "quit cleanly now".
#[must_use]
pub fn take_stop() -> bool {
    vn_platform::instance::take_stop(&crate::paths::data_dir())
}

/// Clear a stop file left by a crash, so a launch that crashed while replacing does not end
/// the next window the moment it opens.
pub fn clear_stale_stop() {
    let _ = vn_platform::instance::take_stop(&crate::paths::data_dir());
}

/// Take the wake request, which is the same question as "raise the window".
#[must_use]
pub fn take_wake() -> bool {
    vn_platform::instance::take_wake(&crate::paths::data_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refused_lock_says_which_refusal_it_was() {
        // The mapping is the whole adapter: another window is a sentence a person can act
        // on, and an unwritable folder is a fact that must not close the window.
        let running = LockError::Running("already open".to_owned());
        let unwritable = LockError::Unwritable("read-only".to_owned());
        assert!(running.to_string().contains("already open"));
        assert!(unwritable.to_string().contains("read-only"));
    }
}
