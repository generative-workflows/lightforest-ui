use gpui::{Div, ElementId, InteractiveElement, Stateful, StatefulInteractiveElement, Styled};

use super::column;

/// A viewport that fills its parent and scrolls overflowing content on either axis.
/// Use a stable ID and give the viewport a bounded size.
pub fn scroll(id: impl Into<ElementId>) -> Stateful<Div> {
    column().id(id).size_full().overflow_scroll()
}
