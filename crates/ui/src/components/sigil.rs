use gpui::{Div, ParentElement, Pixels, Styled};

use crate::icons::{Lightforest, icon};
use crate::layout::row;
use crate::theme::Theme;

/// A centered Lightforest mark sized by its visible artwork.
pub fn sigil(theme: &Theme, size: Pixels) -> Div {
    // The artwork spans 18 of the SVG's 24 units.
    let mark = icon(Lightforest::Sigil)
        .size(size * (24. / 18.))
        .flex_none()
        .text_color(theme.accent);
    row().size(size).flex_none().justify_center().child(mark)
}
