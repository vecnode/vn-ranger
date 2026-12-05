//! Opt-in autostart: one entry, named, shown, removable.
//!
//! Ranger does not install itself. This module is the only place that writes an entry the
//! operating system will run at login, it writes exactly one, and it names that entry so
//! Settings can show the person what they are turning on before they turn it on
//! (`docs/PLAN.md` §6.5).
//!
//! The three mechanisms — a macOS LaunchAgent, a Linux `.desktop` entry and a Windows
//! Startup `.cmd` — are [`vn_platform::autostart`]'s, written idempotently, removed by
//! name, and never privileged. What stays here is the *identity* of ranger's entry and the
//! sentence Settings shows about it.
//!
//! **One entry per machine is a promise with a migration cost.** Before this port the
//! Windows backend used a `Run` registry value called `vn-ranger`, and the macOS and Linux
//! backends used files called `dev.vecnode.ranger.*`. The shared mechanism writes and
//! reads only `vn-ranger.cmd` / `vn-ranger.plist` / `vn-ranger.desktop`, so an entry
//! written by 0.1.8 reads as absent here and has to be turned off in the old build once.
//! The port notes record it.

#[cfg(test)]
use std::path::Path;

/// The entry's name, and the file stem of the entry the platform writes.
pub const NAME: &str = "vn-ranger";

/// The flag a login launch carries, so the window starts in the status area rather than in
/// the middle of whatever the person was doing.
pub const BACKGROUND_FLAG: &str = "--background";

/// Where an entry is, and what it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    /// The plist, desktop file or `.cmd` — exactly as a person would go and look at it.
    pub at: String,
    /// The command line the operating system will run.
    pub command: String,
}

/// What ranger found when it looked for its own entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// Ranger starts at login, from this entry.
    On(Location),
    /// There is no entry.
    Off,
    /// This machine cannot carry an entry, and this is why.
    Unavailable(String),
}

impl State {
    /// Whether the person has asked for autostart.
    #[must_use]
    pub fn is_on(&self) -> bool {
        matches!(self, Self::On(_))
    }
}

/// The entry for this binary, or the sentence saying why it cannot be built.
fn current() -> Result<(vn_platform::autostart::Entry, String), String> {
    let exe = std::env::current_exe()
        .map_err(|error| format!("Could not find where ranger is running from: {error}"))?;
    let entry = vn_platform::autostart::entry(NAME, &exe, &[BACKGROUND_FLAG.to_owned()])
        .map_err(|error| error.to_string())?;
    let command = format!("\"{}\" {BACKGROUND_FLAG}", exe.display());
    Ok((entry, command))
}

/// Look for ranger's entry without writing anything.
#[must_use]
pub fn state() -> State {
    let home = crate::paths::home();
    match vn_platform::autostart::installed(&home, NAME) {
        Ok(false) => State::Off,
        Ok(true) => match current() {
            Ok((entry, command)) => State::On(Location {
                at: vn_platform::autostart::folder(&home)
                    .join(&entry.file_name)
                    .display()
                    .to_string(),
                command,
            }),
            Err(reason) => State::Unavailable(reason),
        },
        Err(error) => State::Unavailable(error.to_string()),
    }
}

/// Write the entry, or say why it could not be written.
///
/// Calling this when the entry already exists rewrites the same bytes: the mechanism is one
/// file, and the command is derived from where the binary is now.
pub fn enable() -> Result<Location, String> {
    let home = crate::paths::home();
    let (entry, command) = current()?;
    let path = vn_platform::autostart::install(&home, &entry).map_err(|error| error.to_string())?;
    Ok(Location {
        at: path.display().to_string(),
        command,
    })
}

/// Remove ranger's entry, and only ranger's entry.
///
/// A missing entry is `Ok(())`. Nothing else on disk is read, rewritten or deleted.
pub fn disable() -> Result<(), String> {
    vn_platform::autostart::remove(&crate::paths::home(), NAME)
        .map(|_removed| ())
        .map_err(|error| error.to_string())
}

/// The command a login launch runs, for a test that has no binary to find.
#[cfg(test)]
fn command_for(exe: &Path) -> String {
    format!("\"{}\" {BACKGROUND_FLAG}", exe.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_one_the_suite_owns_and_the_platform_accepts() {
        assert_eq!(NAME, "vn-ranger");
        assert_eq!(BACKGROUND_FLAG, "--background");
        // The foundation validates an application name; ranger's must pass it, or the
        // toggle would fail on the platform that builds the entry.
        vn_platform::autostart::entry(NAME, Path::new("/opt/vn-ranger"), &[])
            .expect("the name is a valid entry stem");
    }

    #[test]
    fn the_location_names_the_file_and_the_command() {
        let location = Location {
            at: "/home/me/.config/autostart/vn-ranger.desktop".to_owned(),
            command: command_for(Path::new("/opt/vn-ranger")),
        };
        assert!(location.at.ends_with("vn-ranger.desktop"));
        assert_eq!(location.command, "\"/opt/vn-ranger\" --background");
        assert!(State::On(location).is_on());
        assert!(!State::Off.is_on());
    }
}
