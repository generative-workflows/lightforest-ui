use gpui::{Div, Styled, div};

/// A vertical flex container with no gap.
pub fn column() -> Div {
    div().flex().flex_col().min_w_0().min_h_0()
}
