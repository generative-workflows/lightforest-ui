//! Palette and dimensions for Lightforest controls.
mod glyphs;
mod text;

use gpui::{App, Div, FontWeight, Pixels, div, prelude::*, px, rgb};
use std::borrow::Cow;

pub use glyphs::GLYPHS;
pub use text::TextStyle;

pub fn glyph(name: &str) -> Option<&'static str> {
    GLYPHS
        .iter()
        .find_map(|&(key, path)| (key == name).then_some(path))
}

pub const CANVAS: u32 = 0x0a0a0a;
pub const SURFACE: u32 = 0x161616;
pub const CONTROL: u32 = 0x282828;
pub const FIELD: u32 = 0x202020;
pub const SCRUB: u32 = 0x3b3b3b;
pub const FILL: u32 = 0x333333;
pub const NAVIGATION_ACTIVE: u32 = 0x2b2b2b;
pub const HOVER: u32 = 0x383838;
pub const LINE: u32 = 0x323232;
pub const RULE: u32 = 0x404040;
pub const MUTED: u32 = 0xababab;
pub const INK: u32 = 0xfafafa;
pub const BRAND: u32 = 0xe3fba0;
pub const VIDEO: u32 = 0x0cb8f5;
pub const DATA: u32 = 0xcbcbcb;
pub const IMAGE: u32 = 0x2dd4bf;
pub const AUDIO: u32 = 0x5469b2;
pub const PINK: u32 = 0xf472b6;
pub const ERROR: u32 = 0xfca5a5;
pub const WARNING: u32 = 0xf6c065;
pub const HEIGHT: f32 = 32.0;
pub const GAP: f32 = 4.0;

/// Install fonts and initialize the GPUI Base widgets once at application startup.
/// The application chooses its own selection colors and default control theme.
pub fn init(cx: &mut App) -> anyhow::Result<()> {
    cx.text_system().add_fonts(vec![
        Cow::Borrowed(include_bytes!("../assets/Inter-400.ttf")),
        Cow::Borrowed(include_bytes!("../assets/Inter-500.ttf")),
        Cow::Borrowed(include_bytes!("../assets/Inter-600.ttf")),
    ])?;
    gpui_base::init(cx);
    Ok(())
}

pub fn row() -> Div {
    div().flex().flex_row().items_center().min_w_0()
}

pub fn column() -> Div {
    div().flex().flex_col().min_w_0().min_h_0()
}

pub fn surface() -> Div {
    Theme::default().surface()
}

/// Inherit the local font and scale, including inside a zoomed graph node.
pub fn label(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(text.into())
}

/// Numeric cells use a subtler fill when the inspector supplies the background.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CellFill {
    pub idle: u32,
    pub hover: u32,
    pub active: u32,
}

/// Copy once at the root of a View. A child can refine its own copy without
/// mutating the host's defaults or changing another window.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Theme {
    pub canvas: u32,
    pub surface: u32,
    pub control: u32,
    pub scrub: u32,
    pub panel_fill: CellFill,
    pub inline_fill: CellFill,
    pub fill: u32,
    pub line: u32,
    pub field: u32,
    pub foreground: u32,
    pub muted: u32,
    pub accent: u32,
    pub border: u32,
    pub navigation_active: u32,
    pub hover: u32,
    pub height: f32,
    pub gap: f32,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            canvas: CANVAS,
            surface: SURFACE,
            control: CONTROL,
            scrub: SCRUB,
            panel_fill: CellFill {
                idle: CONTROL,
                hover: FILL,
                active: SCRUB,
            },
            inline_fill: CellFill {
                idle: FILL,
                hover: SCRUB,
                active: RULE,
            },
            fill: FILL,
            line: LINE,
            field: FIELD,
            foreground: INK,
            muted: MUTED,
            accent: BRAND,
            border: RULE,
            hover: HOVER,
            navigation_active: NAVIGATION_ACTIVE,
            height: HEIGHT,
            gap: GAP,
        }
    }
}
impl gpui::Global for Theme {}
impl Theme {
    pub fn app(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or_default()
    }
    /// Scale one branch, including button padding and marks, around the same palette.
    pub fn scaled(self, factor: f32) -> Self {
        Self {
            height: self.height * factor,
            gap: self.gap * factor,
            ..self
        }
    }
    /// Detached controls use one gap. Joined cells keep square edges.
    pub fn control_corner(self) -> Pixels {
        px(self.gap)
    }

    pub fn surface(self) -> Div {
        self.control_text()
            .flex()
            .flex_col()
            .min_h_0()
            .size_full()
            .bg(rgb(self.surface))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: u32) -> f32 {
        let linear = |c: u8| {
            let c = f32::from(c) / 255.;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        let [_, r, g, b] = color.to_be_bytes();
        0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
    }

    #[test]
    fn default_text_stays_legible_across_control_states() {
        let t = Theme::default();
        for bg in [
            t.canvas,
            t.surface,
            t.field,
            t.control,
            t.navigation_active,
            t.hover,
            t.border,
            t.fill,
            t.scrub,
            t.panel_fill.idle,
            t.panel_fill.hover,
            t.panel_fill.active,
            t.inline_fill.idle,
            t.inline_fill.hover,
            t.inline_fill.active,
        ] {
            for fg in [t.foreground, t.muted, t.accent] {
                let contrast = (luminance(fg) + 0.05) / (luminance(bg) + 0.05);
                assert!(
                    contrast >= 4.5,
                    "{fg:06x} on {bg:06x} has {contrast:.2} contrast"
                );
            }
        }
    }

    #[test]
    fn default_surfaces_and_interaction_states_have_distinct_levels() {
        let t = Theme::default();
        let increasing = |levels: [u32; 3]| {
            let [a, b, c] = levels.map(luminance);
            assert!(
                a < b && b < c,
                "expected increasing luminance for {levels:x?}"
            );
        };
        increasing([t.canvas, t.surface, t.field]);
        increasing([t.surface, t.line, t.border]);
        increasing([t.surface, t.navigation_active, t.hover]);
        for fill in [t.panel_fill, t.inline_fill] {
            increasing([fill.idle, fill.hover, fill.active]);
        }
    }
}
