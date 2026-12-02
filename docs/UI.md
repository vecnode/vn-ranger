# The interface

The window's rules, in one place. `crates/ui/src/theme.rs` holds the values and
`crates/ui/src/widgets.rs` the shapes they are used in; this file says what those values
are for and why they are what they are.

## Two palettes, one product

The window draws in the **Light** palette or the **Dark** one. The choice is a preference:
it is made on **Settings**, stored in `settings.json` in the data folder, and read back by
the next launch. **Light is the default.** It is the window's own choice, not the
desktop's: a new installation opens on paper, and the desktop switching to dark at dusk
does not repaint a window that was asked to stay white.

`theme::apply` sets the egui *theme preference* as well as the visuals, so the system
theme cannot override the window. The native title bar is the one piece of chrome the
application draws no pixels on, and it takes the palette too. egui sends the theme message
with the first frame, but on Windows that message reaches the title and not the caption;
`theme::refresh_window_theme` sends it once more on the first frame the window is up and
focused, which is what makes a dark window open with a dark title bar on a light desktop.

Both palettes are measured by the same tests: 4.5:1 for every text pair, 3:1 for a control
boundary and the scroll bar. A palette that did not pass would not be offered.

## Type

| Token | Size | What it is for |
| --- | --- | --- |
| `PAGE_TITLE` | 21 | The page's own heading. |
| `DIALOG_TITLE` | 14 | A dialog's heading, a step above body text. |
| body | 13 | Prose, table rows, rail labels. |
| button | 12.5 | A control's label. |
| small | 11 | Captions and hints. |
| monospace | 11.5 | Paths, hashes and commands. |
| micro | 10.5 | Uppercase, tracked: group headings and count badges. |

Nothing is set below 10.5 points.

## The rail

The rail is **248 points** wide, the fill of the top bar rather than of the page, and it
lists the pages in three parts:

- **Security** — Overview, Findings, Rule packs, Processes, Startup, Listeners, Changes.
- **Cleaning** — Clean, Actions, Report.
- **Settings** — a single row under a divider, above the footer.

The row is 32 points high, full-bleed, with a 15-point icon at 18 and the label at 43. The
selected row is the accent tint with a 3-point accent bar on its left edge; hover is the
quieter surface. There are no rounded corners on a row.

A count sits at the right edge of the rows that measure something: findings at attention
severity, processes, startup items, listeners, changes since the baseline, the loaded
pack's rules, the last dry run's entries, and quarantined entries. A count is a fact, not a
score, and its hover text says exactly what it counts. A row with no measurement yet shows
no badge.

The foot is 64 points and is a panel of its own, so the two lines stay at the bottom of the
rail: the lock and "Everything stays on this machine", then the version and
"No network · No telemetry".

The rail does not scroll. `the_rail_fits_in_the_smallest_window` measures the list against
`WINDOW_MIN` and `TOP_BAR`; a page added without room fails the test before its button
disappears under the foot.

## The window

`WINDOW_START` is 1240 × 820 and `WINDOW_MIN` is 980 × 700. The width moved with the rail:
60 points of rail wider and 60 points of window wider leave the page exactly as wide as it
was. The height gives the grouped rail the room it needs.

Page content is capped at the window's width and scrolls vertically only. The scroll bar is
solid and six points wide, and its handle clears 3:1 against both the page and a card.
