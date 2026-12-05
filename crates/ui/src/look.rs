//! ranger's look: its brand, and the few words its pages use to ask the palette for a colour.
//!
//! The palette, the type scale, the spacing and the radii are [`vn_ui::theme`]'s; an
//! application supplies its name, its sentence, its accent family, its mark inlay and the
//! geometry it was measured against. That is a value, not a file, so there is nothing to keep
//! in step by hand.
//!
//! The accessors below are not a second palette: each one is the kit's own value under the
//! name this application's pages already read it by (`ok`, `warn`, `danger`, `ember`). They
//! take the `Ui` because that is where the context is, and a page that asks for a colour has
//! one.

use egui::{Color32, Ui};

use crate::theme::{self, Accent, Brand, Geometry, Mark, Palette};
use crate::widgets;

/// vn-ranger's identity.
///
/// The tagline is the sentence the top bar has always carried. The accent and the mark are
/// the suite's ember — the colour inside ranger's crystal — and the geometry is the window the
/// application was measured against: a 248-point rail, a 58-point top bar, and 32-point rows.
pub const BRAND: Brand = Brand {
    name: "vn-ranger",
    tagline: "A quiet ranger for your machine.",
    accent: Accent::EMBER,
    mark: Mark::EMBER,
    geometry: Geometry {
        radius: 10,
        radius_small: 6,
        sidebar_width: 248.0,
        content_margin: 20.0,
        content_max_width: 1_440.0,
        window_start: [1_240.0, 820.0],
        window_min: [980.0, 700.0],
        top_bar: 58.0,
        rail_row: 32.0,
        rail_foot: 64.0,
    },
};

/// The palette in force, read from the context the page is drawing on.
#[must_use]
pub fn palette(ui: &Ui) -> Palette {
    theme::palette(ui.ctx())
}

/// Muted text: captions and hints.
#[must_use]
pub fn muted(ui: &Ui) -> Color32 {
    palette(ui).text_3
}

/// A card's hairline.
#[must_use]
pub fn border(ui: &Ui) -> Color32 {
    palette(ui).border
}

/// The surface a card is drawn on.
#[must_use]
pub fn surface(ui: &Ui) -> Color32 {
    palette(ui).surface
}

/// Good news.
#[must_use]
pub fn ok(ui: &Ui) -> Color32 {
    palette(ui).ok
}

/// Something a person should look at.
#[must_use]
pub fn warn(ui: &Ui) -> Color32 {
    palette(ui).warn
}

/// Something is wrong, or a signature matched.
#[must_use]
pub fn danger(ui: &Ui) -> Color32 {
    palette(ui).danger
}

/// The ember fill: the selected row's rail and the primary button.
#[must_use]
pub fn accent(ui: &Ui) -> Color32 {
    palette(ui).accent
}

/// Text and icons placed on an ember fill.
#[must_use]
pub fn accent_fg(ui: &Ui) -> Color32 {
    palette(ui).accent_fg
}

/// A bordered row inside a card, for a list of things a person can act on.
pub fn row<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let palette = palette(ui);
    egui::Frame::new()
        .fill(palette.surface_2)
        .corner_radius(theme::radius_small())
        .inner_margin(egui::Margin::symmetric(10, 8))
        .outer_margin(egui::Margin {
            bottom: 6,
            ..egui::Margin::ZERO
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// One definition: a quiet key and its monospaced value, as ranger's detail panels read.
pub fn key_value(ui: &mut Ui, key: &str, value: &str) {
    // The kit's definition list is the suite's shape for this; a single row is a list of one.
    widgets::defs(
        ui,
        &[widgets::Def {
            label: key,
            value,
            small: None,
        }],
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brand_names_the_application_and_keeps_its_sentence() {
        assert_eq!(BRAND.name, "vn-ranger");
        assert_eq!(BRAND.tagline, "A quiet ranger for your machine.");
    }

    #[test]
    fn the_accent_and_the_mark_are_the_same_family() {
        // An ember accent beside a teal crystal would read as two products in one bar.
        assert_eq!(BRAND.accent, Accent::EMBER);
        assert_eq!(BRAND.mark, Mark::EMBER);
    }

    #[test]
    fn the_geometry_is_the_window_the_application_was_measured_against() {
        assert_eq!(BRAND.geometry.sidebar_width, 248.0);
        assert_eq!(BRAND.geometry.top_bar, 58.0);
        assert_eq!(BRAND.geometry.window_min, [980.0, 700.0]);
    }
}
