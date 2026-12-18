use gpui::{Div, Styled, div};

/// A horizontal flex container with vertically centered children and no gap.
pub fn row() -> Div {
    div().flex().flex_row().items_center().min_w_0()
}
