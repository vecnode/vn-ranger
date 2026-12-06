# Port notes — vn-ranger on vn-core v0.3.0

| | |
| --- | --- |
| Branch | `port/vn-core-0.3.0` (cut from `dev` at `be9495f`) |
| Application version | **0.1.9** (was 0.1.8) |
| Shared foundation | `vn-core`, `vn-platform`, `vn-ui`, `vn-shell`, `vn-sys`, `vn-signature`, `vn-binary`, all pinned at `tag = "v0.3.0"` over git |
| Not taken | `vn-net` — absent from `Cargo.toml` **and** from `Cargo.lock` |
| Gate | `cargo xtask ci` (fmt, the four audits, clippy `-D warnings`, the whole test suite), green |
| Later | 0.1.10 moves the same tree to `v0.3.5`; the port record above is unchanged |

The promise this port is held to is the one the application has always made: **no socket at
all**. `Cargo.lock` contains no `vn-net`, `ureq`, `rustls`, `reqwest`, `hyper`, `native-tls`,
`openssl`, `curl` or `isahc`.

## What was deleted

Line counts are physical lines in `git show be9495f:<file>` and in the file at the commit
after the step. Four UI files were the suite's kit; most of the native modules were the
foundation's folder, lock, file, battery and startup-entry policy; one core module was the
foundation's arithmetic.

| File | Before | After | Replaced by |
| --- | ---: | ---: | --- |
| `crates/ui/src/theme.rs` | 482 | 0 | `vn_ui::theme` (palette, type scale, spacing, radii, geometry); the ember `Brand` is [`crates/ui/src/look.rs`](../crates/ui/src/look.rs) |
| `crates/ui/src/widgets.rs` | 268 | 0 | `vn_ui::widgets`; the bordered row and the key/value row are `look::row` / `look::key_value` over the kit's frame and `defs`; `health` and `inventory` are page functions in `views.rs` |
| `crates/ui/src/icons.rs` | 193 | 0 | `vn_ui::icons` (39 line icons on the same grid) |
| `crates/ui/src/fonts.rs` | 48 | 0 | `vn_ui::fonts` (same three faces) |
| `crates/ui/src/lib.rs` — the chrome half | 1 933 | 1 623 | `vn_shell::chrome::{Chrome, View, ShellEvent}`; the dialogs, the command palette and the error card stay |
| `crates/native/src/paths.rs` | 279 | 210 | `vn_platform::paths` for the folder policy, the override, the probe and the fallback note; ranger's file names stay |
| `crates/native/src/instance.rs` | 183 | 87 | `vn_platform::instance` (`window.lock`, `window.wake`, `window.stop`) |
| `crates/native/src/store.rs` | 237 | 211 | `vn_platform::store::write_atomic` for the replace; the file names and shapes are ranger's |
| `crates/native/src/elevation.rs` | 52 | 49 | `vn_platform::elevation::is_elevated`; the UAC prompt is still ranger's |
| `crates/native/src/power.rs` | 105 | 45 | `vn_platform::power::battery` |
| `crates/native/src/autostart/` (5 files) | 744 | 0 | `vn_platform::autostart`; the new `autostart.rs` adapter is 128 lines |
| `crates/native/src/structs.rs` | 228 | 106 | `vn_binary` for the header facts; the Authenticode-blob check stays |
| `crates/core/src/time.rs` | 89 | 0 | `vn_core::time` (`Age`, `Elapsed`, `format_unix`); `vnr_core::{age, utc}` are the two one-line wrappers |
| `crates/core/src/schedule.rs` | 160 | 0 | `vn_core::schedule::{Interval, slept_through}` |
| `crates/core/src/content/pattern.rs` | 618 | 0 | `vn_signature::pattern::{Pattern, Limits, Budget, Token}` |

About **3 300 lines** of duplicate foundation are gone: 2 602 in files deleted whole, plus
the reductions where a thin adapter survives. The port's whole diff is **4 551 lines removed
and 1 718 added across 45 files** (`git diff --stat be9495f..HEAD`), and the additions are
the new chrome half of `crates/ui/src/lib.rs`, `look.rs`, the adapters and these notes. The
views changed only where the widget vocabulary did; no page was rewritten.

`crates/ui/src/lib.rs` and `crates/core/src/lib.rs` keep the module names every page already
imports:

```rust
pub use vn_ui::{fonts, icons, theme, widgets};   // crates/ui/src/lib.rs
pub use vn_core::time;                          // crates/core/src/lib.rs
```

so `crate::theme::palette`, `crate::widgets::card` and `vnr_core::time::…` still resolve.

## What stayed, and why

- **The domain stays whole:** `model`, `rules`, `fields`, `pack`, `sigma`, `skills`, `flows`,
  `report`, `action`, `diff`, `timeline`, `signature`, `journal`, `recovery`, `content`.
  None of it has a second consumer, and moving a domain type upstream is what the rules
  forbid.
- **The tray stays** in `crates/native/src/tray.rs`, on `tray-icon` with its `ksni` feature.
  The port does not introduce a `vn-platform` tray feature: the tray is a second door to
  four controls the window already has, and it is unchanged. Verified by running the window:
  `Tray::start` returned `Ok` and the journal carries no `no tray` event.
- **`crates/native/src/hash.rs` stays.** `vn-platform::hash` is streaming SHA-256 only, and
  ranger's `.hdb`/`.hsb` signature databases name MD5, SHA-1 or SHA-256; a SHA-256-only
  hash would silently stop matching two thirds of a ClamAV database. See the gap below.
- **`crates/native/src/watch.rs` stays.** The file watcher is an OS event stream
  (`notify`, non-recursive, debounced per path by `vnr_core::watch::Debounce`).
  `vn-platform::watch::Watcher` is a snapshot-and-diff over a recursive walk: adopting it
  would turn a live watcher into a poll and change what "a change" is. See the gap below.
- **`crates/core/src/watch.rs` stays.** `vn_core::debounce::Debounce` is one quiet period;
  ranger needs per-path coalescing (`BTreeMap<String, (u64, FileTouch)>`), which is a
  different data structure, not a duplicate of it.
- **`crates/core/src/content/ndb.rs` stays.** `vn_signature::ndb::Signature` has a numeric
  offset and no functionality levels; ranger's parser accepts `EP+n` and `S0+n`
  (entry-point and section-relative offsets) and a min/max level range. Adopting the
  crate's `parse_line` would silently stop matching every signature that uses them.
- **The quarantine, the journal, the collectors and Sigma stay**, untouched.

## What visibly changed

These are consequences of using the suite's chrome and vocabulary, not restyling done here:

1. **The window's frame is the suite's.** The top bar carries the crystal, `vn-ranger`, the
   tagline *"A quiet ranger for your machine."* and the light/dark chip; the rail groups the
   eleven pages and draws the counts; the page header carries the label, the subtitle and the
   filter field. `Scan now`, the `Size` menu, the poll lamp, `Cancel`, the `ADMIN` badge and
   the project button moved into the top bar's status slot.
2. **The accent is the suite's tested `EMBER` family**, and the mark is the suite's crystal
   with ranger's ember inlay — the same shape every other `vn-*` window draws.
3. **The notice is the shell's.** A status sentence is one toast in the bottom-right corner
   with one `dismiss`, and it no longer expires by itself after six seconds. The error card
   is still ranger's, drawn above the page.
4. **Byte counts use the suite's units:** `KiB`, `MiB`, `GiB`, and no decimal above 100
   (`312 MiB`, not `312.0 MB`). One clean-card test expectation changed with it.
5. **Timestamps print as ISO-8601** (`2026-12-05T14:40:32Z`) rather than
   `2026-12-05 14:40 UTC`, because that is `vn_core::time::format_unix`.
6. **Ages can read "1 week ago"** where they used to read "7 days ago"; the buckets are
   `vn_core::time`'s.
7. **The data folder moved** to the foundation's policy: `%APPDATA%\vn-ranger` on Windows,
   `~/Library/Application Support/vn-ranger` on macOS, `$XDG_DATA_HOME/vn-ranger` on Linux.
   `VN_RANGER_DATA_DIR` still moves it. An installation upgrading from 0.1.8 keeps its old
   journal and quarantine where they are; the window opens a new profile beside them. Moving
   the files by hand is a `mv` of one folder.
8. **Window one-per-folder is the foundation's lock.** It is `window.lock`, held by the OS
   and released even on a kill, instead of a pid file called `instance.lock`.
9. **The Settings page no longer offers a theme switch**, because the chrome's top bar does;
   its theme card was removed rather than left as a second control for one setting.
10. **Autostart writes the foundation's entry.** On Windows that is a `vn-ranger.cmd` in the
    per-user Startup folder instead of a `Run` registry value; on macOS and Linux it is
    `vn-ranger.plist` / `vn-ranger.desktop` instead of `dev.vecnode.ranger.*`. An entry
    written by 0.1.8 reads as absent and has to be turned off once in the old build; the
    toggle then writes the new one.

## Core gaps found

None of these was worked around by editing `vn-core`; each is why a file stayed.

1. **`vn_ui::modal::show` hard-codes the Portuguese close chip `fechar`.** ranger's
   interface is English, so the kit's modal cannot be used by an English application without
   putting another product's language in a dialog. The dialogs stay ranger's, on
   `egui::Window`, with the kit's type scale.
2. **`vn_platform::hash` is SHA-256 only.** A ClamAV `.hdb`/`.hsb` database names MD5,
   SHA-1 or SHA-256 per line, and ranger's reader hashes a file once for all three. A
   `sha256_file` call cannot serve it, so `hash.rs` stays.
3. **`vn_platform::watch::Watcher` is not an event stream.** It is a periodic
   snapshot-and-diff over `walk`; ranger's Downloads watcher is fed by the OS and debounced
   per path. There is no live-event primitive in the foundation to adopt.
4. **`vn_core::debounce::Debounce` is one quiet period, not one per path.** The per-path map
   is a different structure; `vnr_core::watch` keeps it.
5. **`vn_signature::ndb` cannot express ranger's offsets or levels.** Its `Signature.offset`
   is `Option<u32>` and it has no min/max functionality level; ranger's `.ndb` parser accepts
   `EP+n`/`S0+n` and two optional levels. The pattern engine itself *is* adopted.
6. **`vn_binary` has no Authenticode-blob fact**, and its import hash is over symbol names
   only (no library prefix), so ranger keeps the blob check and the import-hash values
   change for the same file.
7. **`vn_shell::Chrome` has no setter for the screen.** A page or the command palette that
   asks for another page is honoured by rebuilding the chrome at the end of the frame —
   the same pattern vn-finance and vn-personal use. It works, but it is a rebuild where a
   `set_screen` would do.

## Third-party notices

`THIRD-PARTY-NOTICES.md` is generated from `Cargo.lock` and is regenerated "in the same
change that adds, removes or upgrades a dependency". This port adds the seven first-party
`vn-*` crates and what they reach (`fs4`, `vn-docker`, …), so the page is stale and must be
regenerated **before a release**. It is not regenerated here because the generator the page
describes is a script over `cargo metadata` that is not in this tree, and `cargo xtask ci`
does not check the page.

## How it was verified

- **`cargo xtask ci` is green.** Its own last lines:
  `packs: 12 rules in ranger.core 2026.11.1` · `coverage: 34 rules are in the table` ·
  `signature: 2 built binary/binaries carry no test file` ·
  `content scan: the default build contains no YARA-X` ·
  `Finished \`ci\` profile [unoptimized + debuginfo] target(s) in 3.66s`, exit code 0.
- **The optional `content-scan` feature compiles:**
  `cargo check -p vnr-native --features content-scan` is green on this machine with
  `YRX_REGENERATE_MODULES_RS=false` (a sandbox workaround for yara-x's build script writing
  into the registry source, not a repository change). The gate itself does not build that
  feature; it proves the default build does not contain it.
- **`--report` is unchanged for the same fixture.** A captured report
  (`target/tmp/before2.json`, 858 599 bytes, written by the 0.1.8 binary) was deserialised
  into `Snapshot` and written again through the ported `vnr_native::store::write_json`: the
  output is **byte-for-byte identical** (a throwaway `tests/report_fixture.rs`, run once and
  removed). Two live `--report` runs before and after differ only where the machine differs
  (a startup item appeared, one socket closed, the flow sampler saw fewer contacts; process
  and package counts are the same 45 / 130) — a live scan is never byte-stable, which is why
  the fixture round-trip is the evidence.
- **The headless dispatch still runs before any window:** `--report` wrote a snapshot,
  `--diagnose` printed the folder and journal facts, `--sigma` wrote a pack beside its
  input (its one rule was skipped for naming no false positives, which is the importer's own rule). `--soak` opened the window and appended its first sample
  (`{"at_unix":…,"version":"0.1.9","polls":1,"events":0,"journal_writes":3}`).
  `--elevated-scan` was **not** exercised: it raises a UAC prompt, which this session cannot
  answer.
- **Every view opens.** `every_view_draws_with_an_empty_world` and
  `every_view_draws_with_a_scan_a_baseline_and_a_timeline` draw all eleven screens through
  the real `Chrome` (twice each). In the running window, Overview, Rule packs, Processes,
  Startup and Settings were opened and read (keystrokes and the command palette), and the
  process stayed responsive.
- **The tray starts.** No `no tray` journal event; `Tray::start` returned `Ok`.
- **Three platforms type-check:** `cargo check` for the whole workspace (or the UI and the
  native crate) is green for `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` as well
  as the Windows host. Only Windows was run.

## Bumping the pin

The seven lines live in `[workspace.dependencies]` of the root `Cargo.toml`. Change the
`tag` in all seven (never a branch or a path), run `cargo update -p vn-core -p vn-platform
-p vn-ui -p vn-shell -p vn-sys -p vn-signature -p vn-binary`, and run `cargo xtask ci`.

## Deliberately not done

- **No merge, tag or push to `main`.** The branch is pushed with one commit per step.
- **`crates/native/src/hash.rs`, `crates/native/src/watch.rs` and
  `crates/core/src/watch.rs` are not deleted.** Each is named with its reason above; deleting
  them would have been a regression reported as a port.
