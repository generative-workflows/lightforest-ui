//! Reusable GPUI elements and the Lightforest design system.

mod components;
mod icons;
mod layout;
mod theme;

use std::borrow::Cow;

pub use components::{button, checkbox, label, progress, rule, switch};
pub use icons::{Icon, Lightforest, Tabler, icon};
pub use layout::{Columns, Grid, Stack, column, grid, row, scroll, stack};
pub use theme::Theme;

/// Register these fonts once with GPUI's text system at application startup.
pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(include_bytes!("../assets/Inter-400.ttf")),
        Cow::Borrowed(include_bytes!("../assets/Inter-500.ttf")),
    ]
}
