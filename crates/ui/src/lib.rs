//! Reusable GPUI primitives for Lightforest.

mod style;

pub mod components;
pub mod gestures;
pub mod graphics;
pub mod icons;
pub mod layout;
pub mod theme;

use std::borrow::Cow;

/// Register these fonts once with GPUI's text system at application startup.
pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(include_bytes!("../assets/Inter-400.ttf")),
        Cow::Borrowed(include_bytes!("../assets/Inter-500.ttf")),
        Cow::Borrowed(include_bytes!("../assets/Inter-600.ttf")),
    ]
}
