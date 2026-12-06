//! vn-ranger's egui interface.
//!
//! The interface draws a [`World`] and returns [`Action`]s. It does not scan, read a
//! configuration file or start a process: the shell does those things and hands the
//! result back. That boundary is what makes every view a function of data.
//!
//! The window's chrome — the top bar, the rail, the page header, the notice and the theme
//! switch — is [`vn_shell::chrome::Chrome`]'s. What stays here is what ranger does inside a
//! page: the command palette, the dialogs that name a thing before it goes, and the error
//! card. The theme, the widgets, the icons and the fonts are the suite's and are re-exported
//! under the names the pages already use, so `crate::theme::…` is `vn_ui::theme::…`.

#![warn(missing_docs)]
#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

pub mod look;
pub mod views;

mod act;

mod clean;

mod world;

pub use look::BRAND;
pub use world::{
    Action, AutostartState, CleanChoice, CleanItem, CleanReport, CleanSurface, ContentReport, ContentScan,
    DeepCheck, DeepSummary, JournalRow, KeyRow, Live, PackRow, Packs, QuarantineRow, ScanState, TrayState,
    View, WatchReport, World,
};

// The theme, the widget vocabulary, the icon set and the typefaces are the suite's, not this
// application's. Re-exporting them keeps every existing `crate::theme::…`, `crate::widgets::…`
// and `crate::icons::…` path resolving to `vn_ui`, so the pages did not have to learn four new
// paths in a port that is otherwise about deletion.
pub use vn_ui::{fonts, icons, theme, widgets};

use std::cell::{Cell, RefCell};

use egui::{Align2, Margin, RichText, Sense, vec2};
use vn_core::notice::Notice;
use vn_shell::chrome::{self, Chrome, ShellEvent};
use vn_shell::meta::AppMeta;
use vn_shell::prefs::WindowPrefs;
use vn_ui::screen::Screen as _;

use widgets::Tone;

/// The height of the top bar's action controls, so the circle and the button agree.
const ACTION_HEIGHT: f32 = 26.0;

/// Where the project lives. Shown, never fetched: ranger has no network code.
const PROJECT_URL: &str = "https://github.com/vecnode/vn-ranger";

/// How often the shell polls the process table, in seconds.
///
/// The interface repeats the number rather than importing it, because the interface must
/// not know what a worker is; the two are checked against each other by the indicator's
/// behaviour, which is the only place the number is visible.
const POLL_INTERVAL_SECONDS: u64 = 2;

/// How long the indicator may go without a beat before it says so.
///
/// Three missed polls: long enough that a slow scan does not look like a fault, short
/// enough that a stopped thread is visible within a few seconds.
const POLL_STALE_SECONDS: u64 = 3 * POLL_INTERVAL_SECONDS;

/// How long the flash lasts after a poll arrives. A flash, not a fade: one extra frame is
/// affordable, a permanent animation is not.
const LED_FLASH_SECONDS: f64 = 0.22;

/// What the live indicator is saying right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LedState {
    /// The poll is off, or has not reported yet.
    Off,
    /// A poll arrived and the flash is still in its window.
    Flash,
    /// The poll is running and the last beat is recent.
    Steady,
    /// No beat for longer than three intervals.
    Stalled,
}

/// Decide what the indicator should show.
///
/// This is a square wave's opposite: a beat is an event with a timestamp, so the lamp
/// flashes and then goes quiet. A boolean toggled per poll would be a metronome, and a
/// metronome cannot say that the poll has stopped — which is the one thing this lamp is
/// for.
#[must_use]
pub(crate) fn led_state(
    poll_enabled: bool,
    live_beat_unix: Option<u64>,
    now_unix: u64,
    flash_age_seconds: Option<f64>,
) -> LedState {
    if !poll_enabled {
        return LedState::Off;
    }
    let Some(beat_unix) = live_beat_unix else {
        return LedState::Off;
    };
    if now_unix.saturating_sub(beat_unix) > POLL_STALE_SECONDS {
        return LedState::Stalled;
    }
    match flash_age_seconds {
        Some(age) if (0.0..LED_FLASH_SECONDS).contains(&age) => LedState::Flash,
        _ => LedState::Steady,
    }
}

/// How the process table is ordered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SortKey {
    Name,
    Pid,
    User,
    Started,
}

impl SortKey {
    const ALL: [SortKey; 4] = [SortKey::Name, SortKey::Pid, SortKey::User, SortKey::Started];

    fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Pid => "PID",
            Self::User => "User",
            Self::Started => "Started",
        }
    }
}

/// How the process table gathers its rows.
///
/// A busy machine runs the same executable a dozen times, so a flat list answers "what is
/// running" with twelve identical rows. Grouping is the view's own decision and changes
/// nothing about the scan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProcessGrouping {
    /// One row per name, with its pids under it.
    Name,
    /// One row per process, the flat list.
    None,
    /// One row per process, indented under the one that started it.
    Parent,
}

impl ProcessGrouping {
    const ALL: [ProcessGrouping; 3] = [
        ProcessGrouping::Name,
        ProcessGrouping::None,
        ProcessGrouping::Parent,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::None => "None",
            Self::Parent => "Parent",
        }
    }
}

/// Which processes the table shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ProcessFilter {
    All,
    Listening,
    NoPath,
    Scratch,
}

impl ProcessFilter {
    const ALL: [ProcessFilter; 4] = [
        ProcessFilter::All,
        ProcessFilter::Listening,
        ProcessFilter::NoPath,
        ProcessFilter::Scratch,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Listening => "Listening",
            Self::NoPath => "No path",
            Self::Scratch => "Temp or downloads",
        }
    }
}

/// How the findings are ordered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FindingSort {
    Severity,
    Rule,
    Subject,
}

impl FindingSort {
    const ALL: [FindingSort; 3] = [FindingSort::Severity, FindingSort::Rule, FindingSort::Subject];

    fn label(self) -> &'static str {
        match self {
            Self::Severity => "Severity",
            Self::Rule => "Rule",
            Self::Subject => "Subject",
        }
    }
}

/// Which changes the Changes page shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChangeFilter {
    All,
    Processes,
    Startup,
    Network,
    Files,
    Rules,
}

impl ChangeFilter {
    const ALL: [ChangeFilter; 6] = [
        ChangeFilter::All,
        ChangeFilter::Processes,
        ChangeFilter::Startup,
        ChangeFilter::Network,
        ChangeFilter::Files,
        ChangeFilter::Rules,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Processes => "Processes",
            Self::Startup => "Startup",
            Self::Network => "Network",
            Self::Files => "Files",
            Self::Rules => "Rules",
        }
    }
}

/// The interface's own state: what is on screen, not what is true about the machine.
pub struct Ui {
    pub(crate) view: View,
    pub(crate) search: String,
    pub(crate) selected_process: Option<u32>,
    pub(crate) selected_autorun: Option<String>,
    pub(crate) only_public: bool,
    pub(crate) confirm_elevate: bool,
    pub(crate) dark: bool,
    /// The suite's chrome: the top bar, the rail, the page header, the notice and the
    /// theme switch. Built on the first frame and rebuilt when a page or the palette asks
    /// for another one, because the chrome owns navigation and has no setter for it.
    chrome: Option<Chrome>,
    pub(crate) open_path: Option<String>,
    /// When the last poll arrived, on egui's clock. `None` until one has.
    led_flash: Option<f64>,
    project_open: bool,
    project_rect: egui::Rect,
    suppress_target: Option<vnr_core::Finding>,
    suppress_reason: String,
    /// The startup entry a person asked to remove, waiting for the card to be confirmed.
    startup_ask: Option<String>,
    /// Whether the add form is open, and what has been typed into it.
    pub(crate) startup_add: bool,
    pub(crate) startup_name: String,
    pub(crate) startup_command: String,
    /// Which quarantine entry is waiting for its word, and what has been typed.
    purge_ask: crate::act::PurgeAsk,
    /// What the clean card has ticked, and against which dry run.
    clean: crate::clean::CleanState,
    finding_severity: Option<vnr_core::Severity>,
    finding_query: String,
    finding_sort: FindingSort,
    /// What a person has pasted into the trust form, and the fingerprint they typed.
    pub(crate) pack_public: String,
    pub(crate) pack_print: String,
    process_sort: SortKey,
    process_sort_desc: bool,
    process_filter: ProcessFilter,
    process_group: ProcessGrouping,
    /// The name groups a person has opened, so a collapse survives the next frame.
    process_expanded: std::collections::HashSet<String>,
    autorun_scope: Option<vnr_core::AutorunScope>,
    show_disabled: bool,
    change_filter: ChangeFilter,
    palette_open: bool,
    palette_query: String,
    palette_index: usize,
    watch_new: String,
    error_seen: Option<(String, u64)>,
    error_dismissed: Option<String>,
}

/// One row in the command palette.
struct PaletteEntry {
    label: String,
    hit: PaletteHit,
}

/// What choosing a palette row does.
enum PaletteHit {
    View(View),
    Process(u32),
    Autorun(String),
    Finding(String),
    Action(Action),
}

/// What the shell needs to know about this application.
#[must_use]
pub fn meta() -> AppMeta {
    AppMeta {
        brand: look::BRAND,
        app_id: "vn-ranger",
        version: env!("CARGO_PKG_VERSION"),
    }
}

impl Ui {
    /// Build the interface and install the suite's brand and typefaces once.
    ///
    /// One mark for both themes: the suite's crystal with ranger's ember inlay, which is what
    /// the window icon is built from too.
    #[must_use]
    pub fn new(ctx: &egui::Context) -> Self {
        fonts::install(ctx);
        theme::install(ctx, look::BRAND);
        Self {
            view: View::Overview,
            search: String::new(),
            selected_process: None,
            selected_autorun: None,
            only_public: false,
            confirm_elevate: false,
            // Paper is what a new installation opens on. Dark is one choice away, and the
            // choice is remembered once it is made.
            dark: false,
            chrome: None,
            open_path: None,
            led_flash: None,
            project_open: false,
            project_rect: egui::Rect::NOTHING,
            suppress_target: None,
            suppress_reason: String::new(),
            startup_ask: None,
            startup_add: false,
            startup_name: String::new(),
            startup_command: String::new(),
            purge_ask: crate::act::PurgeAsk::default(),
            clean: crate::clean::CleanState::default(),
            finding_severity: None,
            finding_query: String::new(),
            finding_sort: FindingSort::Severity,
            pack_public: String::new(),
            pack_print: String::new(),
            process_sort: SortKey::Name,
            process_sort_desc: false,
            process_filter: ProcessFilter::All,
            process_group: ProcessGrouping::Name,
            process_expanded: std::collections::HashSet::new(),
            autorun_scope: None,
            show_disabled: true,
            change_filter: ChangeFilter::All,
            palette_open: false,
            palette_query: String::new(),
            palette_index: 0,
            watch_new: String::new(),
            error_seen: None,
            error_dismissed: None,
        }
    }

    /// The chrome for a page and a palette.
    fn chrome_for(&self, view: View, dark: bool) -> Chrome {
        Chrome::new(
            meta(),
            view,
            &WindowPrefs {
                screen: view.slug().to_owned(),
                dark,
            },
        )
    }

    /// Record that a poll just arrived, so the indicator flashes on this frame.
    ///
    /// The flash is a timestamp rather than a toggle, and one repaint is asked for so the
    /// flash ends even when nothing else is drawing. A toggle would read as a metronome
    /// and would keep looking alive after the thread that fed it had stopped.
    pub fn note_poll(&mut self, ctx: &egui::Context) {
        self.led_flash = Some(ctx.input(|input| input.time));
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(LED_FLASH_SECONDS));
    }

    /// Apply the theme loaded from the settings file.
    ///
    /// The palette is built on the next frame rather than here: this method has no context,
    /// and the one place that knows the window is [`Self::show`]. The chrome is rebuilt from
    /// the new mode so the frame it draws is the frame the person asked for.
    pub fn set_dark(&mut self, dark: bool) {
        self.dark = dark;
        self.chrome = None;
    }

    /// Apply the palette now, before the first frame.
    ///
    /// The shell calls this once after reading `settings.json`, so a dark window opens dark
    /// instead of flashing paper for one frame. The first frame also carries the theme
    /// message to the native title bar, which is why the palette has to be in force by then.
    pub fn apply_theme(&mut self, ctx: &egui::Context) {
        theme::apply(ctx, self.dark);
    }

    /// Apply the view loaded from the settings file.
    pub fn set_view(&mut self, view: View) {
        self.view = view;
        self.chrome = None;
    }

    /// The theme currently on screen.
    #[must_use]
    pub fn is_dark(&self) -> bool {
        self.dark
    }

    /// Draw one frame and return what the person asked for.
    pub fn show(&mut self, root: &mut egui::Ui, world: &World) -> Vec<Action> {
        let ctx = root.ctx().clone();
        if ctx.input_mut(|input| {
            input.consume_key(egui::Modifiers::COMMAND, egui::Key::K)
                || input.consume_key(egui::Modifiers::CTRL, egui::Key::K)
        }) {
            self.palette_open = !self.palette_open;
            self.palette_query.clear();
            self.palette_index = 0;
            if self.palette_open {
                let id = palette_input_id();
                ctx.memory_mut(|memory| memory.request_focus(id));
            }
        }
        if self.palette_open
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.palette_open = false;
        }
        if !self.palette_open
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.selected_process = None;
            self.selected_autorun = None;
        }

        if self.chrome.is_none() {
            self.chrome = Some(self.chrome_for(self.view, self.dark));
        }
        let Some(mut chrome) = self.chrome.take() else {
            return Vec::new();
        };

        // The counts are read before the page callback borrows `self` mutably; the closure
        // captures the `Copy` values, not the window.
        let counters = Counters::from_world(world);
        let badges = move |view: View| counters.count_for(view);

        // The top bar's controls are application actions, so they live in the shell's status
        // slot. The closure may not borrow the window: what a click asks for is collected in a
        // cell and drained after the frame, the same way the page's actions are.
        let now = ctx.input(|input| input.time);
        let led = led_state(
            world.poll_enabled,
            world.live.as_ref().map(|live| live.at_unix),
            world.now_unix,
            self.led_flash.map(|at| now - at),
        );
        let status_actions: RefCell<Vec<Action>> = RefCell::new(Vec::new());
        let project = Cell::new(false);
        let project_rect = Cell::new(egui::Rect::NOTHING);
        let status = |ui: &mut egui::Ui| {
            status_bar(ui, world, led, &status_actions, &project_rect, &project);
        };

        // The filter field is the page header's tool on the three table pages. The string is
        // moved out for the frame, edited through the cell by the header, and handed back to
        // the page before it draws, so a keystroke filters the same frame it is typed.
        let header_page = View::from_slug(chrome.screen_slug()).unwrap_or(self.view);
        let search = RefCell::new(std::mem::take(&mut self.search));
        let header_tools = |ui: &mut egui::Ui| {
            if matches!(header_page, View::Processes | View::Startup | View::Listeners) {
                widgets::search_field(ui, &mut search.borrow_mut(), "Filter…", 230.0);
            }
        };

        let notice = world.notice.clone().map(Notice::info);
        let view = chrome::View::<View> {
            badges: Some(&badges),
            status: Some(&status),
            header_tools: Some(&header_tools),
            busy: world.busy(),
            notice,
        };
        let view_before_draw = self.view;
        let mut actions = Vec::new();
        let output = {
            let mut page = |ui: &mut egui::Ui, screen: View| {
                self.view = screen;
                self.search = search.borrow().clone();
                let mut page_actions = Vec::new();
                self.draw_view(ui, world, &mut page_actions, screen);
                page_actions
            };
            chrome.show(root, &view, &mut page)
        };
        self.search = search.into_inner();
        self.project_rect = project_rect.get();
        if project.get() {
            self.project_open = true;
        }
        actions.extend(status_actions.into_inner());
        actions.extend(output.actions);
        for event in output.events {
            match event {
                ShellEvent::SetScreen(screen) => {
                    self.view = screen;
                    actions.push(Action::SetView(screen));
                }
                ShellEvent::SetDark(dark) => {
                    self.dark = dark;
                    actions.push(Action::SetDark(dark));
                }
                ShellEvent::DismissNotice => actions.push(Action::DismissNotice),
            }
        }
        if self.view != view_before_draw {
            actions.push(Action::SetView(self.view));
        }
        if let Some(path) = self.open_path.take() {
            actions.push(Action::OpenPath(path));
        }

        // Application content, not chrome: drawn after the frame so a dialog sits over the
        // page it is about.
        self.modal(&ctx, &mut actions);
        self.project_modal(&ctx);
        self.suppress_modal(&ctx, &mut actions);
        self.startup_modal(&ctx, world, &mut actions);
        self.startup_add_modal(&ctx, &mut actions);
        self.palette(&ctx, world, &mut actions);
        self.toast(&ctx, world);

        // The command palette can ask for another page, and the page callback can too. The
        // chrome has no setter for its screen, so a request rebuilds it once, at the end of
        // the frame, opening on the page that was asked for.
        let current = View::from_slug(chrome.screen_slug()).unwrap_or(self.view);
        let target = if self.view != view_before_draw {
            self.view
        } else {
            current
        };
        if self.view != view_before_draw || chrome.is_dark() != self.dark {
            self.view = target;
            self.chrome = Some(self.chrome_for(target, self.dark));
        } else {
            self.chrome = Some(chrome);
        }
        actions
    }

    fn draw_view(&mut self, ui: &mut egui::Ui, world: &World, actions: &mut Vec<Action>, view: View) {
        match view {
            View::Overview => self.overview(ui, world, actions),
            View::Findings => self.findings(ui, world, actions),
            View::Packs => self.packs(ui, world, actions),
            View::Processes => self.processes(ui, world),
            View::Startup => self.startup(ui, world, actions),
            View::Listeners => self.listeners(ui, world),
            View::Changes => self.changes(ui, world, actions),
            View::Clean => self.clean(ui, world, actions),
            View::Actions => act::view(ui, world, &mut self.purge_ask, &mut self.clean, actions),
            View::Report => self.report(ui, world, actions),
            View::Settings => self.settings(ui, world, actions),
        }
    }

    fn modal(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if !self.confirm_elevate {
            return;
        }
        let mut proceed = false;
        let (_, open) = dialog(ctx, "Administrator scan", 440.0, |ui| {
            ui.label(
                RichText::new(
                    "Windows will ask for consent before the elevated copy starts. The copy reads the machine, writes one snapshot, and exits.",
                )
                .size(11.5),
            );
            widgets::icon_label(
                ui,
                icons::Icon::Check,
                "No deletion, quarantine or configuration change.",
                Tone::Ok,
            );
            widgets::icon_label(
                ui,
                icons::Icon::Check,
                "No service and no standing administrator process.",
                Tone::Ok,
            );
            widgets::icon_label(
                ui,
                icons::Icon::Alert,
                "The elevated copy can read data the standard window cannot.",
                Tone::Warn,
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    self.confirm_elevate = false;
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("Continue").color(look::accent_fg(ui)))
                            .fill(look::accent(ui)),
                    )
                    .clicked()
                {
                    proceed = true;
                }
            });
        });
        if !open {
            self.confirm_elevate = false;
            return;
        }
        if proceed {
            self.confirm_elevate = false;
            actions.push(Action::ScanElevated);
        }
    }

    fn project_modal(&mut self, ctx: &egui::Context) {
        if !self.project_open {
            return;
        }
        let (_, open) = dialog(ctx, "About vn-ranger", 420.0, |ui| {
            ui.horizontal(|ui| {
                vn_ui::brand::tile_inline(ui, 56.0, &look::BRAND.mark);
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("vn-ranger").size(16.0).family(fonts::semibold()));
                    ui.label(
                        RichText::new("A quiet ranger for your machine.")
                            .size(11.5)
                            .color(look::muted(ui)),
                    );
                });
            });
            ui.add_space(6.0);
            ui.label(RichText::new("Project page").size(10.5).color(look::muted(ui)));
            ui.add(
                egui::Label::new(
                    RichText::new(PROJECT_URL)
                        .size(12.5)
                        .monospace()
                        .color(ui.visuals().strong_text_color()),
                )
                .wrap()
                .selectable(true),
            );
            ui.label(
                RichText::new(
                    "Select the address to copy it. Ranger does not open a browser and makes no request of its own.",
                )
                .size(10.5)
                .color(look::muted(ui)),
            );
            ui.add_space(2.0);
            if ui.button("Close").clicked() {
                self.project_open = false;
            }
        });
        if !open {
            self.project_open = false;
        }
    }

    fn palette(&mut self, ctx: &egui::Context, world: &World, actions: &mut Vec<Action>) {
        if !self.palette_open {
            return;
        }
        let needle = self.palette_query.trim().to_lowercase();
        let mut entries = self.palette_entries(world);
        if !needle.is_empty() {
            entries.retain(|entry| entry.label.to_lowercase().contains(&needle));
            entries.sort_by_key(|entry| !entry.label.to_lowercase().starts_with(&needle));
        }
        entries.truncate(10);
        if self.palette_index >= entries.len() {
            self.palette_index = entries.len().saturating_sub(1);
        }

        let down = ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown));
        let up = ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp));
        if down && !entries.is_empty() {
            self.palette_index = (self.palette_index + 1) % entries.len();
        }
        if up {
            self.palette_index = self.palette_index.saturating_sub(1);
        }
        let mut chosen = ctx
            .input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter))
            .then_some(self.palette_index);

        let mut open = true;
        let palette_index = self.palette_index;
        let query = &mut self.palette_query;
        egui::Window::new("Command palette")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_TOP, vec2(0.0, 90.0))
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_width(520.0);
                let id = palette_input_id();
                let response = ui.add(
                    egui::TextEdit::singleline(query)
                        .id(id)
                        .hint_text("Go to a view, a process, a startup item, a finding or an action")
                        .margin(Margin::symmetric(10, 8)),
                );
                if !response.has_focus() && ctx.memory(|memory| memory.focused().is_none()) {
                    response.request_focus();
                }
                ui.add_space(6.0);
                for (index, entry) in entries.iter().enumerate() {
                    let selected = index == palette_index;
                    let response = ui.add(
                        egui::Button::new(RichText::new(entry.label.as_str()).size(12.0).color(
                            if selected {
                                ui.visuals().strong_text_color()
                            } else {
                                ui.visuals().text_color()
                            },
                        ))
                        .fill(if selected {
                            ui.visuals().selection.bg_fill
                        } else {
                            egui::Color32::TRANSPARENT
                        })
                        .frame(false)
                        .min_size(vec2(ui.available_width(), 26.0)),
                    );
                    if response.clicked() {
                        chosen = Some(index);
                    }
                    if response.hovered() {
                        self.palette_index = index;
                    }
                }
                if entries.is_empty() {
                    ui.label(
                        RichText::new("Nothing matches.")
                            .size(11.0)
                            .color(look::muted(ui)),
                    );
                }
            });
        if !open {
            self.palette_open = false;
        }
        if let Some(index) = chosen
            && let Some(entry) = entries.get(index)
        {
            match &entry.hit {
                PaletteHit::View(view) => self.view = *view,
                PaletteHit::Process(pid) => {
                    self.view = View::Processes;
                    self.selected_process = Some(*pid);
                    self.search.clear();
                }
                PaletteHit::Autorun(id) => {
                    self.view = View::Startup;
                    self.selected_autorun = Some(id.clone());
                    self.search.clear();
                }
                PaletteHit::Finding(title) => {
                    self.view = View::Findings;
                    self.finding_query = title.clone();
                    self.finding_severity = None;
                }
                PaletteHit::Action(action) => actions.push(action.clone()),
            }
            self.palette_open = false;
        }
    }

    fn palette_entries(&self, world: &World) -> Vec<PaletteEntry> {
        let mut entries: Vec<PaletteEntry> = View::ALL
            .iter()
            .map(|view| PaletteEntry {
                label: format!("Go to {}", view.label()),
                hit: PaletteHit::View(*view),
            })
            .collect();
        for process in world.processes().iter().take(200) {
            entries.push(PaletteEntry {
                label: format!("Process · {} (pid {})", process.name, process.pid),
                hit: PaletteHit::Process(process.pid),
            });
        }
        if let Some(snapshot) = world.snapshot() {
            for autorun in snapshot.autoruns.iter().take(200) {
                entries.push(PaletteEntry {
                    label: format!("Startup · {} ({})", autorun.name, autorun.kind.label()),
                    hit: PaletteHit::Autorun(autorun.id.clone()),
                });
            }
        }
        for finding in world.findings.iter().take(100) {
            entries.push(PaletteEntry {
                label: format!("Finding · {}", finding.title),
                hit: PaletteHit::Finding(finding.title.to_owned()),
            });
        }
        let actions = [
            ("Run a scan", Action::Scan),
            ("Export JSON", Action::ExportJson),
            ("Export Markdown", Action::ExportMarkdown),
            ("Export findings as JSON", Action::ExportFindingsJson),
            ("Accept this scan as the baseline", Action::AcceptBaseline),
            ("Open the data folder", Action::OpenDataDir),
            ("Toggle the theme", Action::SetDark(!self.dark)),
            ("Quit ranger", Action::Quit),
        ];
        for (label, action) in actions {
            entries.push(PaletteEntry {
                label: label.to_owned(),
                hit: PaletteHit::Action(action),
            });
        }
        entries
    }

    fn toast(&mut self, ctx: &egui::Context, world: &World) {
        let Some(error) = world.error.clone() else {
            self.error_seen = None;
            self.error_dismissed = None;
            return;
        };
        let now = world.now_unix;
        match &mut self.error_seen {
            Some((text, at)) if *text == error => {
                if now.saturating_sub(*at) > 10 {
                    return;
                }
            }
            _ => {
                self.error_seen = Some((error.clone(), now));
                self.error_dismissed = None;
            }
        }
        if self.error_dismissed.as_deref() == Some(error.as_str()) {
            return;
        }
        let mut dismiss = false;
        egui::Area::new(toast_id())
            .anchor(Align2::RIGHT_TOP, vec2(-16.0, 72.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                dismiss = message_card(ui, Tone::Danger, error.as_str());
            });
        if dismiss {
            self.error_dismissed = Some(error);
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }

    /// The card that names the startup entry before it goes.
    ///
    /// It says where the entry lives and what it runs, because those are the two facts a
    /// person needs to recognise it, and it refuses with a sentence rather than a greyed-out
    /// button that explains nothing when the surface needs an administrator.
    fn startup_modal(&mut self, ctx: &egui::Context, world: &World, actions: &mut Vec<Action>) {
        let Some(id) = self.startup_ask.clone() else {
            return;
        };
        let entry = world
            .snapshot()
            .and_then(|snapshot| snapshot.autoruns.iter().find(|entry| entry.id == id))
            .cloned();
        let mut remove = false;
        let mut keep = false;
        let (_, open) = dialog(ctx, "Remove a startup entry", 460.0, |ui| {
            let Some(entry) = entry.as_ref() else {
                ui.label(
                    RichText::new(
                        "That entry is not in the scan this window is showing. Run a scan and \
                         choose it again.",
                    )
                    .size(11.5)
                    .color(look::muted(ui)),
                );
                if ui.button("Close").clicked() {
                    keep = true;
                }
                return;
            };
            let surface = vnr_core::action::StartupSurface::of(entry);
            ui.label(
                RichText::new(entry.name.as_str())
                    .size(13.0)
                    .family(fonts::semibold()),
            );
            look::key_value(ui, "Lives in", surface.label());
            look::key_value(ui, "Registered at", &entry.location);
            look::key_value(ui, "Runs", &entry.command);
            ui.add_space(6.0);
            if let Some(refusal) = surface.refusal() {
                ui.label(RichText::new(refusal.sentence()).size(11.0).color(look::warn(ui)));
                if ui.button("Close").clicked() {
                    keep = true;
                }
                return;
            }
            ui.label(
                RichText::new(
                    "Ranger removes this one value and keeps what it said in the journal, so you \
                     can put it back by hand. Nothing else on this machine changes.",
                )
                .size(11.0)
                .color(look::muted(ui)),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Keep it").clicked() {
                    keep = true;
                }
                if ui.button("Remove it").clicked() {
                    remove = true;
                }
            });
        });
        if !open || keep {
            self.startup_ask = None;
            return;
        }
        if remove {
            if let Some(entry) = entry {
                actions.push(Action::RemoveStartup { id: entry.id });
            }
            self.startup_ask = None;
        }
    }

    /// The form that registers a program to start with this account.
    ///
    /// The check is the core's, not this card's: `StartupChange::Add::check` is what decides
    /// whether a name and a command may be written, so the interface cannot disagree with the
    /// action path about what is acceptable.
    fn startup_add_modal(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        if !self.startup_add {
            return;
        }
        let surface = vnr_core::action::StartupSurface::WinUserRun;
        let change = vnr_core::action::StartupChange::Add {
            surface,
            name: self.startup_name.clone(),
            command: self.startup_command.clone(),
        };
        let problem = change.check().err();
        let mut add = false;
        let mut close = false;
        let (_, open) = dialog(ctx, "Add a startup entry", 480.0, |ui| {
            ui.label(
                RichText::new(format!("It goes into {}.", surface.label()))
                    .size(11.0)
                    .color(look::muted(ui)),
            );
            ui.add_space(4.0);
            ui.label(RichText::new("Name").size(11.0));
            ui.add(
                egui::TextEdit::singleline(&mut self.startup_name)
                    .hint_text("Acme Agent")
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(4.0);
            ui.label(RichText::new("Command").size(11.0));
            ui.add(
                egui::TextEdit::singleline(&mut self.startup_command)
                    .hint_text(r#""C:\Program Files\Acme\acme.exe" --quiet"#)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);
            match problem {
                Some(refusal) => {
                    ui.label(RichText::new(refusal.sentence()).size(11.0).color(look::warn(ui)));
                }
                None => {
                    ui.label(
                        RichText::new(
                            "Ranger writes this one value and records it in the journal first. \
                             Windows runs it at the next sign-in.",
                        )
                        .size(11.0)
                        .color(look::muted(ui)),
                    );
                }
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    close = true;
                }
                let enabled = problem.is_none();
                if ui.add_enabled(enabled, egui::Button::new("Add it")).clicked() {
                    add = true;
                }
            });
        });
        if !open || close {
            self.startup_add = false;
            return;
        }
        if add && problem.is_none() {
            actions.push(Action::AddStartup {
                name: self.startup_name.trim().to_owned(),
                command: self.startup_command.trim().to_owned(),
            });
            self.startup_add = false;
            self.startup_name.clear();
            self.startup_command.clear();
        }
    }

    fn suppress_modal(&mut self, ctx: &egui::Context, actions: &mut Vec<Action>) {
        let Some(finding) = self.suppress_target.clone() else {
            return;
        };
        let (_, open) = dialog(ctx, "Suppress a finding", 440.0, |ui| {
            ui.label(RichText::new(finding.title).size(12.5).family(fonts::semibold()));
            ui.label(
                RichText::new(finding.subject_label.as_str())
                    .size(10.5)
                    .color(look::muted(ui)),
            );
            ui.label(
                RichText::new(
                    "This hides one rule for one subject until it expires. It carries your reason, expires after 30 days, and hides nothing else.",
                )
                .size(11.0)
                .color(look::muted(ui)),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.suppress_reason)
                    .hint_text("Why is this expected?")
                    .margin(Margin::symmetric(8, 6)),
            );
            let valid = self.suppress_reason.trim().len() >= 4;
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(valid, egui::Button::new("Suppress for 30 days"))
                    .clicked()
                {
                    actions.push(Action::SuppressFinding {
                        rule_id: finding.rule_id.to_owned(),
                        subject: finding.subject.clone(),
                        reason: self.suppress_reason.trim().to_owned(),
                    });
                    self.suppress_target = None;
                    self.suppress_reason.clear();
                }
                if ui.button("Cancel").clicked() {
                    self.suppress_target = None;
                    self.suppress_reason.clear();
                }
            });
        });
        if !open {
            self.suppress_target = None;
            self.suppress_reason.clear();
        }
    }
}

/// The top bar's application controls, in the shell's status slot.
///
/// Everything a click asks for is collected in `actions`, and the two facts the frame needs
/// afterwards — whether the project card was opened, and where its circle was drawn — are
/// recorded in cells, because the closure may not borrow the window.
fn status_bar(
    ui: &mut egui::Ui,
    world: &World,
    led: LedState,
    actions: &RefCell<Vec<Action>>,
    project_rect: &Cell<egui::Rect>,
    project: &Cell<bool>,
) {
    let button = project_button(ui).on_hover_text("About this project");
    project_rect.set(button.rect);
    if button.clicked() {
        project.set(true);
    }
    let scan = ui.add_enabled(
        !world.busy(),
        egui::Button::new(
            RichText::new("Scan now")
                .size(12.5)
                .family(fonts::semibold())
                .color(look::accent_fg(ui)),
        )
        .fill(look::accent(ui))
        .min_size(vec2(0.0, ACTION_HEIGHT)),
    );
    if scan.clicked() {
        actions.borrow_mut().push(Action::Scan);
    }
    // The two sizes beside the ordinary scan. A quick scan is what a person reaches for
    // while something is happening; a deep scan is the one that reads bytes and takes a
    // while, so it is named.
    ui.add_enabled_ui(!world.busy(), |ui| {
        ui.menu_button("Size", |ui| {
            for profile in vnr_core::ScanProfile::ALL {
                if ui
                    .button(profile.label())
                    .on_hover_text(profile.one_line())
                    .clicked()
                {
                    actions.borrow_mut().push(Action::ScanProfile(profile));
                    ui.close();
                }
            }
        })
        .response
        .on_hover_text("How much a scan reads");
    });
    if world.poll_enabled && world.poll_led {
        poll_led(ui, led);
    }
    match &world.scan {
        ScanState::Running(step) => {
            ui.spinner();
            ui.label(RichText::new(step.as_str()).size(11.5).color(look::muted(ui)));
            if ui
                .add(egui::Button::new(RichText::new("Cancel").size(10.5)).frame(false))
                .on_hover_text("Stop after the collector that is running now.")
                .clicked()
            {
                actions.borrow_mut().push(Action::CancelScan);
            }
        }
        ScanState::Idle => {
            if world.snapshot().is_some_and(|snapshot| snapshot.elevated) {
                widgets::badge(ui, "ADMIN", Tone::Warn);
            }
        }
    }
}

fn project_button(ui: &mut egui::Ui) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ACTION_HEIGHT, ACTION_HEIGHT), Sense::click());
    let painter = ui.painter();
    let fill = if response.hovered() {
        ui.visuals().widgets.hovered.bg_fill
    } else {
        ui.visuals().widgets.inactive.bg_fill
    };
    painter.circle_filled(rect.center(), ACTION_HEIGHT / 2.0, fill);
    painter.circle_stroke(
        rect.center(),
        ACTION_HEIGHT / 2.0 - 0.5,
        egui::Stroke::new(1.0, look::border(ui)),
    );
    icons::draw(
        painter,
        rect.shrink(ACTION_HEIGHT * 0.28),
        if response.hovered() {
            ui.visuals().strong_text_color()
        } else {
            look::muted(ui)
        },
        icons::Icon::External,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn poll_led(ui: &mut egui::Ui, state: LedState) {
    let (rect, response) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
    let center = rect.center();
    let painter = ui.painter();
    let (ok, attention) = (look::ok(ui), look::warn(ui));
    match state {
        LedState::Flash => {
            painter.circle_filled(center, 7.5, ok.gamma_multiply(0.18));
            painter.circle_filled(center, 3.5, ok);
        }
        LedState::Steady => {
            painter.circle_filled(center, 3.5, ok.gamma_multiply(0.72));
        }
        LedState::Stalled => {
            painter.circle_filled(center, 7.5, attention.gamma_multiply(0.18));
            painter.circle_filled(center, 3.5, attention);
        }
        LedState::Off => {
            painter.circle_filled(center, 2.5, ok.gamma_multiply(0.35));
        }
    }
    let _ = response.on_hover_text(match state {
        LedState::Flash | LedState::Steady => {
            "The process poll is running: one beat every two seconds, and the dot flashes as each poll arrives."
        }
        LedState::Stalled => {
            "No process poll for more than six seconds. The background thread may have stopped; the window still shows the last one."
        }
        LedState::Off => "The process poll is off, or has not reported yet.",
    });
}

/// What each rail item counts. The shell's badge is one number per screen.
struct Counters {
    findings: Option<usize>,
    processes: Option<usize>,
    startup: Option<usize>,
    listeners: Option<usize>,
    changes: Option<usize>,
    packs: Option<usize>,
    clean: Option<usize>,
    actions: Option<usize>,
}

impl Counters {
    fn from_world(world: &World) -> Self {
        let findings = world.snapshot().map(|_| {
            world
                .findings
                .iter()
                .filter(|finding| finding.severity == vnr_core::Severity::Attention)
                .count()
        });
        let measured = world.snapshot().is_some() || world.live.is_some();
        let processes = measured.then(|| world.processes().len());
        let startup = world.snapshot().map(|snapshot| snapshot.autoruns.len());
        let listeners = world.snapshot().map(|snapshot| snapshot.listeners.len());
        let changes = world.baseline.as_ref().map(|_| world.changes.len());
        let packs = world.packs.active.as_ref().map(|pack| pack.rules);
        let clean = world
            .clean
            .as_ref()
            .map(|report| report.surfaces.iter().map(|surface| surface.entries()).sum());
        Self {
            findings,
            processes,
            startup,
            listeners,
            changes,
            packs,
            clean,
            // The quarantine is a list the window already holds; zero is a real answer.
            actions: Some(world.quarantine.len()),
        }
    }

    fn count_for(&self, view: View) -> Option<usize> {
        match view {
            View::Findings => self.findings,
            View::Processes => self.processes,
            View::Startup => self.startup,
            View::Listeners => self.listeners,
            View::Changes => self.changes,
            View::Packs => self.packs,
            View::Clean => self.clean,
            View::Actions => self.actions,
            View::Overview | View::Report | View::Settings => None,
        }
    }
}

#[allow(deprecated)]
fn palette_input_id() -> egui::Id {
    egui::Id::new("palette-input")
}

#[allow(deprecated)]
fn toast_id() -> egui::Id {
    egui::Id::new("error-toast")
}

/// The widest a message card grows before its sentence has to wrap.
pub(crate) const MESSAGE_WIDTH: f32 = 420.0;

/// The most of the window's height a message card may take.
pub(crate) const MESSAGE_HEIGHT: f32 = 0.5;

/// Draw one message card, and answer whether its dismiss button was pressed.
///
/// A message is a sentence with paths in it, so it is bounded on both axes: a fixed width so
/// it wraps instead of running off the screen, and half the window's height at most, with a
/// scrollbar for the rest. A card that grew with its text would cover the thing it is
/// telling a person about.
fn message_card(ui: &mut egui::Ui, tone: Tone, text: &str) -> bool {
    let mut dismiss = false;
    let palette = look::palette(ui);
    let (colour, background, border) = widgets::colours(tone, &palette);
    egui::Frame::new()
        .fill(background)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_max_width(MESSAGE_WIDTH);
            ui.vertical(|ui| {
                let room = ui.ctx().viewport_rect().height() * MESSAGE_HEIGHT;
                egui::ScrollArea::vertical()
                    .max_height(room)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(text).size(11.5).color(colour)).wrap());
                    });
                ui.add_space(4.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕ dismiss").clicked() {
                        dismiss = true;
                    }
                });
            });
        });
    dismiss
}

/// A dialog, with one header size and one padding wherever it appears.
///
/// egui titles a window with `TextStyle::Heading`, which the page headings also use, so a
/// dialog opened at that size reads as a page in a box. The scale is lowered for the lifetime
/// of the window and put back afterwards, from the one table in `vn_ui::theme::text_styles`.
///
/// This is drawn with `egui::Window` rather than the kit's modal because the kit's close chip
/// is the Portuguese word "fechar": ranger's interface is English, and adopting it would put a
/// word from another product's language in a dialog. It is reported as a core gap.
fn dialog<R>(
    ctx: &egui::Context,
    title: &str,
    width: f32,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (Option<R>, bool) {
    ctx.all_styles_mut(|style| style.text_styles = theme::text_styles(theme::DIALOG_TITLE));
    let mut open = true;
    let inner = egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .open(&mut open)
        .show(ctx, |ui| {
            ui.set_max_width(width);
            ui.spacing_mut().item_spacing.y = 7.0;
            add(ui)
        })
        .and_then(|response| response.inner);
    ctx.all_styles_mut(|style| style.text_styles = theme::text_styles(theme::PAGE_HEADING));
    (inner, open)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use vnr_core::{EventKind, Host, ProcessFact, Snapshot, Timeline, TimelineEvent};

    fn process() -> ProcessFact {
        ProcessFact {
            pid: 42,
            parent: Some(1),
            name: "agent".to_owned(),
            exe: Some("C:\\agent.exe".to_owned()),
            command: Some("agent.exe --quiet".to_owned()),
            user: Some("me".to_owned()),
            started_at_unix: Some(900),
        }
    }

    fn base_world(snapshot: Option<Snapshot>, baseline: Option<Snapshot>) -> World {
        let changes = match (&baseline, &snapshot) {
            (Some(baseline), Some(snapshot)) => vnr_core::diff_snapshots(baseline, snapshot),
            _ => Vec::new(),
        };
        World {
            snapshot,
            scan: ScanState::Idle,
            error: None,
            notice: None,
            elevated: false,
            can_elevate: false,
            data_dir: PathBuf::from("data"),
            signatures_dir: PathBuf::from("signatures"),
            version: "0.1.2".to_owned(),
            now_unix: 1_000,
            live: None,
            poll_enabled: true,
            poll_led: true,
            watch: WatchReport::default(),
            tray: TrayState::Present,
            paused: false,
            close_to_tray: false,
            autostart: AutostartState::Off,
            skip_on_battery: false,
            baseline,
            baseline_error: None,
            changes,
            timeline: Timeline::new(),
            findings: Vec::new(),
            suppressions: Vec::new(),
            watch_extra: Vec::new(),
            quarantine: Vec::new(),
            clean: None,
            clean_running: false,
            journal: Vec::new(),
            journal_damaged: false,
            journal_chain_broken: None,
            journal_unchained_from: None,
            packs: Packs::default(),
            content: crate::ContentScan::default(),
            deep: crate::DeepCheck::default(),
        }
    }

    fn clean_report() -> CleanReport {
        CleanReport {
            run: 7,
            surfaces: vec![
                CleanSurface {
                    id: "win.temp".to_owned(),
                    label: "Temporary files".to_owned(),
                    roots: 2,
                    opt_in: false,
                    items: vec![
                        CleanItem {
                            path: "C:\\Temp\\a.tmp".to_owned(),
                            bytes: 4_096,
                            is_dir: false,
                        },
                        CleanItem {
                            path: "C:\\Temp\\empty".to_owned(),
                            bytes: 0,
                            is_dir: true,
                        },
                    ],
                    ..CleanSurface::default()
                },
                CleanSurface {
                    id: "mac.logs".to_owned(),
                    label: "User logs".to_owned(),
                    roots: 1,
                    opt_in: true,
                    items: vec![CleanItem {
                        path: "C:\\Logs\\old.log".to_owned(),
                        bytes: 9_000,
                        is_dir: false,
                    }],
                    ..CleanSurface::default()
                },
            ],
            cancelled: false,
        }
    }

    fn draw(view: View, world: &World) {
        egui::__run_test_ui(|root| {
            let ctx = root.ctx().clone();
            let mut ui = Ui::new(&ctx);
            ui.set_view(view);
            let _ = ui.show(root, world);
        });
    }

    #[test]
    fn the_clean_card_draws_its_list() {
        let mut world = base_world(None, None);
        let report = clean_report();
        world.clean = Some(report.clone());
        egui::__run_test_ui(|root| {
            let ctx = root.ctx().clone();
            let mut ui = Ui::new(&ctx);
            ui.set_view(View::Actions);
            ui.clean.begin(&report);
            ui.clean.toggle_open("win.temp");
            let actions = ui.show(root, &world);
            assert!(actions.is_empty(), "drawing a list asks for nothing on its own");
        });
    }

    #[test]
    fn the_clean_confirmation_draws_and_dispatches_nothing_until_clicked() {
        let mut world = base_world(None, None);
        let report = clean_report();
        world.clean = Some(report.clone());
        egui::__run_test_ui(|root| {
            let ctx = root.ctx().clone();
            let mut ui = Ui::new(&ctx);
            ui.set_view(View::Actions);
            ui.clean.begin(&report);
            ui.clean.ask();
            let actions = ui.show(root, &world);
            assert!(actions.is_empty(), "a confirmation is a question, not an act");
        });
    }

    #[test]
    fn a_close_hides_only_when_it_can_be_undone() {
        let mut world = base_world(None, None);
        assert!(
            !world.hide_on_close(false),
            "off by default: a close button closes"
        );

        world.close_to_tray = true;
        assert!(world.hide_on_close(false), "on, with a tray to come back from");

        assert!(
            !world.hide_on_close(true),
            "a quit is a quit, even with close-to-tray on"
        );

        world.tray = TrayState::Absent("no status area".to_owned());
        assert!(
            !world.hide_on_close(false),
            "a window hidden with no tray is a process nobody can reach"
        );

        world.tray = TrayState::Unknown;
        assert!(!world.hide_on_close(false), "an unknown tray is not a tray");
    }

    #[test]
    fn the_rail_groups_cover_every_page() {
        // Eleven pages in three labelled groups. A page added without a group would either
        // repeat a label or disappear from the rail.
        assert_eq!(View::ALL.len(), 11);
        assert_eq!(View::ALL.last(), Some(&View::Settings));
        let mut groups: Vec<&str> = Vec::new();
        for view in View::ALL {
            if groups.last().copied() != Some(view.group()) {
                groups.push(view.group());
            }
        }
        assert_eq!(groups, ["Security", "Cleaning", "Settings"]);
    }

    #[test]
    fn every_view_draws_with_an_empty_world() {
        let world = base_world(None, None);
        for view in View::ALL {
            draw(*view, &world);
        }
    }

    #[test]
    fn every_view_draws_with_a_scan_a_baseline_and_a_timeline() {
        let mut after = Snapshot::empty(Host::default(), false);
        after.processes.push(process());
        let mut before = after.clone();
        before.processes.clear();
        let mut world = base_world(Some(after.clone()), Some(before));
        world.live = Some(Live {
            items: after.processes.clone(),
            at_unix: 999,
            reason: None,
        });
        world.timeline.push(TimelineEvent::new(
            999,
            EventKind::ProcessStarted,
            "agent (pid 42)",
            "C:\\agent.exe",
            "processes",
        ));
        world.watch = WatchReport {
            enabled: true,
            roots: vec!["C:\\Users\\me\\Downloads".to_owned()],
            skipped: Vec::new(),
            error: None,
        };
        world.findings.push(vnr_core::Finding {
            rule_id: "startup.temp-path".to_owned(),
            title: "A startup item runs from a temporary folder".to_owned(),
            severity: vnr_core::Severity::Attention,
            confidence: vnr_core::Confidence::Observed,
            technique: Some("T1547.001".to_owned()),
            subject: "autorun:run:user:Agent".to_owned(),
            subject_label: "Agent (Run key)".to_owned(),
            evidence: vec!["Executable: C:\\Temp\\agent.exe".to_owned()],
            why: "Temporary folders are cleaned by the system.".to_owned(),
            benign: "An installer registered a helper.".to_owned(),
            remediation: "Check the file's publisher.".to_owned(),
            pack: Some("ranger.core 2026.11.1".to_owned()),
        });
        world.suppressions.push(vnr_core::Suppression {
            rule_id: "startup.temp-path".to_owned(),
            subject: "autorun:run:user:Other".to_owned(),
            reason: "Known updater".to_owned(),
            expires_unix: 2_000,
        });
        for view in View::ALL {
            draw(*view, &world);
        }
    }

    fn screen_input(events: Vec<egui::Event>) -> egui::RawInput {
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1180.0, 780.0))),
            events,
            ..Default::default()
        }
    }

    fn frame(ctx: &egui::Context, ui: &mut Ui, world: &World, input: egui::RawInput) -> Vec<Action> {
        let mut actions = Vec::new();
        let output = ctx.run_pass(input, |ctx| {
            let mut root = egui::Ui::new(
                ctx.clone(),
                egui::Id::unique("root"),
                egui::UiBuilder::new().max_rect(ctx.viewport_rect()),
            );
            actions = ui.show(&mut root, world);
        });
        output.drop_without_applying_deltas();
        actions
    }

    fn press(center: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos: center,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        }
    }

    #[test]
    fn the_project_button_returns_its_action() {
        let ctx = egui::Context::default();
        let mut ui = Ui::new(&ctx);
        let world = base_world(None, None);

        let _ = frame(&ctx, &mut ui, &world, screen_input(Vec::new()));
        let center = ui.project_rect.center();
        assert_ne!(
            ui.project_rect,
            egui::Rect::NOTHING,
            "the circle was laid out in the top bar"
        );

        let _ = frame(
            &ctx,
            &mut ui,
            &world,
            screen_input(vec![egui::Event::PointerMoved(center), press(center, true)]),
        );
        let _ = frame(&ctx, &mut ui, &world, screen_input(vec![press(center, false)]));
        assert!(ui.project_open, "clicking the circle must open the project modal");
        // The modal itself draws without a panic on the next frame.
        let _ = frame(&ctx, &mut ui, &world, screen_input(Vec::new()));
    }

    #[test]
    fn the_indicator_is_off_when_the_poll_is_off_or_has_not_reported() {
        assert_eq!(led_state(false, Some(100), 100, Some(0.0)), LedState::Off);
        assert_eq!(led_state(true, None, 100, None), LedState::Off);
    }

    #[test]
    fn a_fresh_beat_flashes_and_then_goes_quiet() {
        assert_eq!(led_state(true, Some(100), 100, Some(0.0)), LedState::Flash);
        assert_eq!(led_state(true, Some(100), 100, Some(0.2)), LedState::Flash);
        assert_eq!(led_state(true, Some(100), 100, Some(0.5)), LedState::Steady);
        assert_eq!(led_state(true, Some(100), 101, None), LedState::Steady);
    }

    #[test]
    fn the_startup_removal_card_draws_for_an_entry_that_is_no_longer_in_the_scan() {
        let ctx = egui::Context::default();
        let mut ui = Ui::new(&ctx);
        let world = base_world(None, None);
        ui.startup_ask = Some("autorun:gone".to_owned());
        let _ = frame(&ctx, &mut ui, &world, screen_input(Vec::new()));
        // Nothing was pressed, so the card stays open and no action was invented for an
        // entry the window cannot see.
        assert!(ui.startup_ask.is_some());
    }

    #[test]
    fn the_add_form_stays_open_and_emits_nothing_while_the_command_is_not_a_program() {
        let ctx = egui::Context::default();
        let mut ui = Ui::new(&ctx);
        let world = base_world(None, None);
        ui.startup_add = true;
        ui.startup_name = "Acme".to_owned();
        ui.startup_command = "acme.exe".to_owned();
        let actions = frame(&ctx, &mut ui, &world, screen_input(Vec::new()));
        assert!(
            ui.startup_add,
            "the card is still open so the command can be corrected"
        );
        assert!(
            !actions
                .iter()
                .any(|action| matches!(action, Action::AddStartup { .. })),
            "an invalid command is never written"
        );
    }

    #[test]
    fn three_missed_beats_are_reported_as_stalled() {
        assert_eq!(led_state(true, Some(100), 106, Some(9.0)), LedState::Steady);
        assert_eq!(led_state(true, Some(100), 107, Some(0.0)), LedState::Stalled);
    }

    #[test]
    fn a_backwards_clock_is_not_a_fault() {
        assert_eq!(led_state(true, Some(200), 100, Some(0.0)), LedState::Flash);
    }
}
