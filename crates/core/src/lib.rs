//! vn-ranger's pure core.
//!
//! The core knows what a fact, a finding, a signature and a report are, and it knows
//! how to compare them. It does not know what time it is, which files exist, or what
//! operating system it is running on: every one of those is a parameter or a caller's
//! job. That is what lets every decision here have a test beside it.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod action;
pub mod content;
pub mod diff;
pub mod fields;
pub mod flows;
pub mod journal;
pub mod model;
pub mod pack;
pub mod recovery;
pub mod report;
pub mod rules;
pub mod sigma;
pub mod signature;
pub mod skills;
pub mod timeline;
pub mod watch;

pub use diff::{Change, ChangeKind, diff_processes, diff_snapshots};
pub use flows::{Beacon, Sampler, beacon, zeek, zeek_row};
pub use journal::{
    Action, Confirmation, Draft, JournalEntry, Kind as JournalKind, Outcome, Read as JournalRead,
};
pub use model::{
    AgentFact, AutorunFact, AutorunKind, AutorunScope, BeaconFact, CollectorState, CollectorStatus,
    ContentMatch, Counts, FileFact, FlowFact, Host, ListenerFact, PackageFact, ProcessFact, Protocol,
    ScanProfile, SignatureMatch, SignatureReport, SignatureStatus, Snapshot,
};
pub use recovery::{Phase as RecoveryPhase, Verdict as RecoveryVerdict};
pub use rules::{
    BUILTIN_RULES, Confidence, Finding, Rule, Severity, Suppression, apply_suppressions, builtin_rules,
    evaluate, prune_suppressions, sort_findings,
};
pub use signature::{HashAlgorithm, HashSignature, SignatureSet};
pub use skills::{Capability, Kind as SkillKind, SkillMeta, capabilities, read_meta};
pub use timeline::{CSV_HEADER, EventKind, Timeline, TimelineEvent, to_csv};
pub use watch::{Debounce, FileTouch};

/// The suite's time vocabulary: ISO-8601 instants, ages and measured durations.
pub use vn_core::time;

/// A Unix second count as the ISO-8601 instant the interface and the reports print.
///
/// `u64` because that is what a scan stamps; `vn_core::time` takes an `i64` because a
/// timestamp before 1970 is still a timestamp. Nothing ranger records is before 1970.
#[must_use]
pub fn utc(unix: u64) -> String {
    time::format_unix(unix as i64)
}

/// How long ago something happened, in the words a person reads.
///
/// A timestamp of zero is "never recorded", which is the value a collector leaves when it
/// found nothing — not 1970. The unit is the suite's: seconds, minutes, hours, days, weeks,
/// months or years, and a month is thirty days.
#[must_use]
pub fn age(now_unix: u64, then_unix: u64) -> String {
    time::Age::between(now_unix as i64, then_unix as i64).to_string()
}
