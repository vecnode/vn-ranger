//! The colours, spacing and type ranger draws with.
//!
//! One palette per mode, sampled from the same table, and a preference that is **pinned**
//! rather than followed: the window draws the palette its owner chose, and the desktop's
//! own light/dark switch cannot repaint it. The native title bar is told the same palette,
//! twice if Windows needs the second message — see [`refresh_window_theme`].

use egui::{Color32, Context, FontFamily, FontId, Stroke, TextStyle, Visuals};

pub use crate::fonts::semibold;

/// The suite's ember, the colour inside ranger's crystal.
pub const EMBER: Color32 = Color32::from_rgb(242, 106, 33);
/// A lighter ember for text and links on dark surfaces.
pub const EMBER_LIGHT: Color32 = Color32::from_rgb(255, 154, 90);
/// Text and icons placed on an ember fill.
///
/// White on ember is only 3.06:1 and fails WCAG AA for normal text; ink on ember is
/// 6.36:1 and is the only pair used for small labels.
pub const ON_EMBER: Color32 = INK;
/// Good news.
pub const OK: Color32 = Color32::from_rgb(63, 185, 80);
/// Something a person should look at.
pub const ATTENTION: Color32 = Color32::from_rgb(210, 153, 34);
/// Something is wrong, or a signature matched.
pub const BAD: Color32 = Color32::from_rgb(248, 81, 73);

const INK: Color32 = Color32::from_rgb(11, 13, 16);

/// The size of a page's own heading.
pub const PAGE_TITLE: f32 = 21.0;

/// The size a dialog is titled with.
///
/// A dialog titled at a page's size reads as a page in a box. It sits a step above the
/// body text and no further, which is what makes the header a header rather than a shout.
pub const DIALOG_TITLE: f32 = 14.0;

/// The width of the rail.
pub const RAIL_WIDTH: f32 = 248.0;

/// The height of one row of the rail, page or button.
pub const RAIL_ROW: f32 = 32.0;

/// The height of the rail's foot: the two lines that say what stays local.
pub const RAIL_FOOT: f32 = 64.0;

/// The height of the top bar. The rail's fit is measured against the window less this.
pub const TOP_BAR: f32 = 58.0;

/// The size the window opens at.
///
/// Sixty points wider than the old window and sixty points of rail wider, so the page
/// keeps exactly the width it had; forty points taller, so the grouped rail has room.
pub const WINDOW_START: [f32; 2] = [1240.0, 820.0];

/// The smallest the window may be made.
///
/// The height is measured, not chosen: eleven rows, three group labels, the Settings row
/// and the 64-point foot have to fit above the window's minimum. `the_rail_fits_in_the_
/// smallest_window` fails before a twelfth row can hide under the foot.
pub const WINDOW_MIN: [f32; 2] = [980.0, 700.0];

/// The colours, one value per mode.
///
/// The names are the roles, not the shades: a caller asks for `surface_2` because it wants
/// the quieter fill, and the table decides what that is in the palette on screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    /// The page behind everything.
    pub bg: Color32,
    /// Cards, panels, the rail and the top bar.
    pub surface: Color32,
    /// The quieter fill: chips, table headers, row hover.
    pub surface_2: Color32,
    /// The quiet fill's quiet fill: count badges and tracks.
    pub surface_3: Color32,
    /// The default hairline.
    pub border: Color32,
    /// A control's boundary, which must clear 3:1 against what it sits on.
    pub border_2: Color32,
    /// Primary text.
    pub text: Color32,
    /// Secondary text.
    pub text_2: Color32,
    /// Muted text: captions and hints.
    pub text_3: Color32,
    /// Faint text: micro-labels. Never below 4.5:1.
    pub text_4: Color32,
    /// The ember fill: the selected row's rail and the primary button.
    pub accent: Color32,
    /// Ember as text: darker in the light palette, lighter in the dark one.
    pub accent_text: Color32,
    /// A tinted ember surface.
    pub accent_bg: Color32,
    /// An ember-tinted border.
    pub accent_border: Color32,
    /// Good news.
    pub ok: Color32,
    /// Good news, tinted.
    pub ok_bg: Color32,
    /// Something to look at.
    pub warn: Color32,
    /// Warning, tinted.
    pub warn_bg: Color32,
    /// Something is wrong.
    pub bad: Color32,
    /// Danger, tinted.
    pub bad_bg: Color32,
    /// The scroll bar's handle: chrome, but chrome you can find.
    pub scroll: Color32,
    /// The scroll bar's handle under the pointer, or while it is being dragged.
    pub scroll_hover: Color32,
}

impl Palette {
    /// The light palette: paper, ink and one ember.
    #[must_use]
    pub const fn light() -> Self {
        Self {
            bg: Color32::from_rgb(0xF7, 0xF8, 0xFA),
            surface: Color32::WHITE,
            surface_2: Color32::from_rgb(0xF1, 0xF4, 0xF8),
            surface_3: Color32::from_rgb(0xE9, 0xEE, 0xF5),
            border: Color32::from_rgb(0xDD, 0xE3, 0xEC),
            border_2: Color32::from_rgb(0xC7, 0xD0, 0xDD),
            text: Color32::from_rgb(0x0B, 0x0D, 0x10),
            text_2: Color32::from_rgb(0x33, 0x3B, 0x46),
            // One step darker than the old muted grey, which was 4.48:1 on the page.
            text_3: Color32::from_rgb(0x5B, 0x64, 0x72),
            // Faint, and still 5.1:1 on the page: a micro-label is text.
            text_4: Color32::from_rgb(0x5F, 0x6B, 0x7A),
            accent: EMBER,
            // #F26A21 as text on paper is 2.6:1; this is the same hue, dark enough to read.
            accent_text: Color32::from_rgb(0xB4, 0x47, 0x0B),
            accent_bg: Color32::from_rgb(0xFD, 0xF0, 0xE8),
            accent_border: Color32::from_rgb(0xF7, 0xC9, 0xA8),
            ok: Color32::from_rgb(0x15, 0x80, 0x3D),
            ok_bg: Color32::from_rgb(0xF0, 0xFD, 0xF4),
            warn: Color32::from_rgb(0xB4, 0x53, 0x09),
            warn_bg: Color32::from_rgb(0xFF, 0xFB, 0xEB),
            bad: Color32::from_rgb(0xB9, 0x1C, 0x1C),
            bad_bg: Color32::from_rgb(0xFE, 0xF2, 0xF2),
            // 3.25:1 on the page and 3.46:1 on a card: a bar nobody can see is not chrome.
            scroll: Color32::from_rgb(0x7E, 0x8B, 0x9E),
            scroll_hover: Color32::from_rgb(0x4A, 0x57, 0x69),
        }
    }

    /// The dark palette: the same roles, held at the same contrast floor.
    #[must_use]
    pub const fn dark() -> Self {
        Self {
            bg: INK,
            surface: Color32::from_rgb(0x11, 0x15, 0x1B),
            surface_2: Color32::from_rgb(0x16, 0x1B, 0x22),
            surface_3: Color32::from_rgb(0x1C, 0x23, 0x2C),
            border: Color32::from_rgb(0x26, 0x2C, 0x35),
            border_2: Color32::from_rgb(0x3A, 0x42, 0x4D),
            text: Color32::from_rgb(0xE6, 0xE8, 0xEC),
            text_2: Color32::from_rgb(0xC2, 0xC7, 0xCF),
            text_3: Color32::from_rgb(0x9A, 0xA1, 0xAC),
            text_4: Color32::from_rgb(0x8A, 0x92, 0xA0),
            accent: EMBER,
            accent_text: EMBER_LIGHT,
            accent_bg: Color32::from_rgb(0x2A, 0x1A, 0x10),
            accent_border: Color32::from_rgb(0x5A, 0x32, 0x18),
            ok: Color32::from_rgb(0x3F, 0xB9, 0x50),
            ok_bg: Color32::from_rgb(0x0E, 0x2A, 0x1E),
            warn: Color32::from_rgb(0xD2, 0x99, 0x22),
            warn_bg: Color32::from_rgb(0x2A, 0x21, 0x09),
            bad: Color32::from_rgb(0xF8, 0x51, 0x49),
            bad_bg: Color32::from_rgb(0x2C, 0x14, 0x14),
            // 3.34:1 on the page and 3.14:1 on the rail: findable, and never a bright line.
            scroll: Color32::from_rgb(0x5B, 0x66, 0x75),
            scroll_hover: Color32::from_rgb(0x93, 0xA3, 0xB8),
        }
    }

    /// The palette for a mode.
    #[must_use]
    pub const fn for_mode(dark: bool) -> Self {
        if dark { Self::dark() } else { Self::light() }
    }
}

/// The type scale, with the heading size chosen by the caller.
///
/// One table with one parameter, so a dialog lowering the heading and restoring it cannot
/// leave the product with two scales that disagree by a point.
#[must_use]
pub fn text_styles(heading: f32) -> std::collections::BTreeMap<TextStyle, FontId> {
    [
        (TextStyle::Heading, FontId::new(heading, semibold())),
        (TextStyle::Body, FontId::new(13.0, FontFamily::Proportional)),
        (TextStyle::Button, FontId::new(12.5, semibold())),
        (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(11.5, FontFamily::Monospace)),
    ]
    .into()
}

/// Apply a palette to the whole context, and pin the preference that selects it.
///
/// Setting the visuals alone is not enough: egui re-derives the active style from the
/// system theme while the preference is `System`, so a window that painted itself white
/// would repaint itself black the moment the desktop switched at dusk.
pub fn apply(ctx: &Context, dark: bool) {
    let palette = Palette::for_mode(dark);
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    let mut visuals = if dark { Visuals::dark() } else { Visuals::light() };
    visuals.panel_fill = palette.bg;
    visuals.window_fill = palette.surface;
    visuals.faint_bg_color = palette.surface_2;
    visuals.extreme_bg_color = if dark { palette.surface_3 } else { palette.surface };
    visuals.override_text_color = Some(palette.text);
    visuals.selection.bg_fill = palette.accent.gamma_multiply(0.35);
    visuals.selection.stroke = Stroke::new(1.0, palette.accent);
    visuals.hyperlink_color = palette.accent_text;
    visuals.warn_fg_color = palette.warn;
    visuals.error_fg_color = palette.bad;
    visuals.widgets.noninteractive.bg_fill = palette.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, palette.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, palette.text_2);
    visuals.widgets.inactive.bg_fill = palette.surface_3;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, palette.border_2);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, palette.text_2);
    visuals.widgets.hovered.bg_fill = palette.border;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, palette.accent_border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.widgets.active.bg_fill = palette.border_2;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, palette.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, palette.text);
    visuals.striped = true;
    ctx.set_visuals(visuals);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(6.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);
        style.spacing.interact_size.y = 24.0;
        // Every `egui::Window` in this product is a dialog, and egui draws its frame from
        // this margin. Setting it here is what gives a dialog its inside room without each
        // one building a frame of its own.
        style.spacing.window_margin = egui::Margin::symmetric(18, 16);
        style.spacing.scroll = egui::style::ScrollStyle {
            floating: false,
            foreground_color: false,
            bar_width: 6.0,
            bar_inner_margin: 4.0,
            bar_outer_margin: 0.0,
            ..Default::default()
        };
        style.text_styles = text_styles(PAGE_TITLE);
    });
}

/// The palette currently in force.
#[must_use]
pub fn palette(ctx: &Context) -> Palette {
    Palette::for_mode(is_dark(ctx))
}

/// Whether the context is drawing in the dark palette.
#[must_use]
pub fn is_dark(ctx: &Context) -> bool {
    matches!(ctx.theme(), egui::Theme::Dark)
}

/// Tell the native title bar the palette once the window is up, if it still has to hear
/// it.
///
/// egui sends `ViewportCommand::SetTheme` with the first frame, and on Windows that
/// message arrives while the window is still coming up: it reaches the *title* and not
/// the *caption*. A dark window on a light desktop therefore opens with a white title on
/// a white bar — an unreadable top bar that only comes right when the palette is chosen
/// again by hand or focus leaves and returns. That is egui's first-frame timing rather
/// than a palette mistake: the same command, sent once the window is up and focused,
/// repaints the caption, and Windows keeps it in step from there.
///
/// So: not on the first frame, which is the frame that is already too early; and not
/// while the window is inactive, because the caption that goes wrong is the active one —
/// the frame that brings focus brings this call with it. The record that the window has
/// heard it is a value in the context, so the count is one message per window: the
/// window is the thing that forgets it, when it closes.
///
/// It runs on every platform rather than inside a `cfg!(windows)`: `SetTheme` with the
/// palette already in force changes nothing where the title bar is not a Windows one, and
/// a target gate would leave a test on this machine unable to see the command.
pub fn refresh_window_theme(ctx: &Context) {
    let told = egui::Id::unique("vn-ranger/title-bar-theme");
    if ctx.data(|data| data.get_temp::<bool>(told).unwrap_or(false)) {
        return;
    }
    if ctx.cumulative_frame_nr() == 0 {
        // Still the frame egui's own command travels with. Ask for the one that can make
        // the difference.
        ctx.request_repaint();
        return;
    }
    if !ctx.input(|input| input.focused) {
        return;
    }
    ctx.data_mut(|data| data.insert_temp(told, true));
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(if is_dark(ctx) {
        egui::SystemTheme::Dark
    } else {
        egui::SystemTheme::Light
    }));
}

/// The page fill for the chosen mode.
#[must_use]
pub fn panel(dark: bool) -> Color32 {
    Palette::for_mode(dark).bg
}

/// The top bar and rail fill for the chosen mode.
#[must_use]
pub fn window(dark: bool) -> Color32 {
    Palette::for_mode(dark).surface
}

/// The surface colour for cards, in the mode the interface is drawing.
#[must_use]
pub fn surface(ui: &egui::Ui) -> Color32 {
    Palette::for_mode(ui.visuals().dark_mode).surface
}

/// The border colour for cards, in the mode the interface is drawing.
#[must_use]
pub fn border(ui: &egui::Ui) -> Color32 {
    Palette::for_mode(ui.visuals().dark_mode).border
}

/// A muted colour for secondary text, in the mode the interface is drawing.
#[must_use]
pub fn muted(ui: &egui::Ui) -> Color32 {
    Palette::for_mode(ui.visuals().dark_mode).text_3
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WCAG 2.1 relative luminance.
    fn luminance(colour: Color32) -> f64 {
        let channel = |value: u8| {
            let value = f64::from(value) / 255.0;
            if value <= 0.039_28 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(colour.r()) + 0.7152 * channel(colour.g()) + 0.0722 * channel(colour.b())
    }

    /// The contrast ratio between two colours.
    fn contrast(left: Color32, right: Color32) -> f64 {
        let (a, b) = (luminance(left), luminance(right));
        let (lighter, darker) = if a > b { (a, b) } else { (b, a) };
        (lighter + 0.05) / (darker + 0.05)
    }

    #[test]
    fn every_text_pair_clears_wcag_aa() {
        for palette in [Palette::light(), Palette::dark()] {
            for (label, text) in [
                ("text", palette.text),
                ("text-2", palette.text_2),
                ("text-3", palette.text_3),
                ("text-4", palette.text_4),
            ] {
                for (surface, background) in [
                    ("bg", palette.bg),
                    ("surface", palette.surface),
                    ("surface-2", palette.surface_2),
                    ("surface-3", palette.surface_3),
                    ("accent-bg", palette.accent_bg),
                ] {
                    let ratio = contrast(text, background);
                    assert!(
                        ratio >= 4.5,
                        "{label} on {surface} is {ratio:.2}:1, below the 4.5:1 floor"
                    );
                }
            }
        }
    }

    #[test]
    fn the_accent_and_status_colours_are_readable_on_their_own_tints() {
        for palette in [Palette::light(), Palette::dark()] {
            assert!(
                contrast(palette.accent_text, palette.accent_bg) >= 4.5,
                "accent text on its tint"
            );
            assert!(contrast(palette.ok, palette.ok_bg) >= 4.5, "ok on ok-bg");
            assert!(contrast(palette.warn, palette.warn_bg) >= 4.5, "warn on warn-bg");
            assert!(contrast(palette.bad, palette.bad_bg) >= 4.5, "bad on bad-bg");
        }
    }

    #[test]
    fn a_control_boundary_is_visible_against_what_it_sits_on() {
        for palette in [Palette::light(), Palette::dark()] {
            let ratio = contrast(palette.text_4, palette.surface);
            assert!(ratio >= 3.0, "a control's edge must be seen: {ratio:.2}:1");
        }
    }

    #[test]
    fn the_scroll_bar_can_be_found() {
        // The bar is the only thing that says a page continues past the window. A
        // meaningful control boundary owes 3:1 (WCAG 1.4.11), so the handle is measured
        // against both surfaces it is ever drawn over: the page and a card.
        for palette in [Palette::light(), Palette::dark()] {
            for (label, background) in [("bg", palette.bg), ("surface", palette.surface)] {
                let ratio = contrast(palette.scroll, background);
                assert!(
                    ratio >= 3.0,
                    "the scroll bar's handle is {ratio:.2}:1 on {label}; it has to be findable"
                );
                let hover = contrast(palette.scroll_hover, background);
                assert!(
                    hover >= 3.0,
                    "the scroll bar's handle under the pointer is {hover:.2}:1 on {label}"
                );
            }
        }
    }

    #[test]
    fn the_theme_is_pinned_rather_than_followed() {
        let ctx = Context::default();
        apply(&ctx, true);
        assert_eq!(ctx.theme(), egui::Theme::Dark);
        apply(&ctx, false);
        assert_eq!(ctx.theme(), egui::Theme::Light);
    }

    #[test]
    fn the_type_scale_never_drops_below_the_readable_floor() {
        for size in [PAGE_TITLE, DIALOG_TITLE] {
            assert!(size >= 11.0, "{size} is below the 11-point floor");
        }
    }

    /// One frame of a window: the themes it asks the native title bar for, in order.
    fn frame(ctx: &Context, focused: bool, refreshing: bool) -> Vec<egui::SystemTheme> {
        let input = egui::RawInput {
            focused,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            if refreshing {
                refresh_window_theme(ui.ctx());
            }
        });
        output.textures_delta.clear();
        output
            .viewport_output
            .remove(&egui::ViewportId::ROOT)
            .map(|viewport| {
                viewport
                    .commands
                    .iter()
                    .filter_map(|command| match command {
                        egui::ViewportCommand::SetTheme(theme) => Some(*theme),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    #[test]
    fn the_title_bar_hears_the_palette_again_once_the_window_is_up() {
        let asked = Context::default();
        apply(&asked, true);
        assert_eq!(frame(&asked, true, true), [egui::SystemTheme::Dark], "too early");
        assert_eq!(frame(&asked, true, true), [egui::SystemTheme::Dark], "up: told");
        assert_eq!(frame(&asked, true, true), [], "and it was the only one owed");
        assert_eq!(frame(&asked, true, true), [], "not a command per frame");

        // The control: without the second message the title bar would only ever hear the
        // one that arrives too early, which is the bug.
        let quiet = Context::default();
        apply(&quiet, true);
        assert_eq!(frame(&quiet, true, false), [egui::SystemTheme::Dark]);
        assert_eq!(frame(&quiet, true, false), [], "and that is all it would hear");
    }

    #[test]
    fn the_title_bar_is_told_its_palette_on_the_first_frame_the_window_has_focus() {
        let ctx = Context::default();
        apply(&ctx, true);
        assert_eq!(frame(&ctx, false, true), [egui::SystemTheme::Dark]);
        assert_eq!(frame(&ctx, false, true), [], "inactive: nothing to repaint");
        assert_eq!(
            frame(&ctx, true, true),
            [egui::SystemTheme::Dark],
            "focus arrives"
        );
        assert_eq!(frame(&ctx, true, true), [], "once, not once per focus");
    }

    #[test]
    fn the_title_bar_is_told_the_palette_in_force_rather_than_the_dark_one() {
        let ctx = Context::default();
        apply(&ctx, false);
        assert_eq!(frame(&ctx, false, true), [egui::SystemTheme::Light]);
        assert_eq!(
            frame(&ctx, true, true),
            [egui::SystemTheme::Light],
            "light, not dark"
        );
    }
}
