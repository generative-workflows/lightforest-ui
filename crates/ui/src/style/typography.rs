use std::sync::LazyLock;

use gpui::{Div, FontFeatures, FontWeight, ParentElement, SharedString, Styled, div, px};

use crate::theme::Theme;

pub const MONO: &str = if cfg!(target_os = "macos") {
    "Menlo"
} else if cfg!(target_os = "windows") {
    "Consolas"
} else {
    "DejaVu Sans Mono"
};

static TABULAR: LazyLock<FontFeatures> =
    LazyLock::new(|| FontFeatures(vec![("tnum".into(), 1)].into()));

pub fn text(theme: &Theme, weight: FontWeight, label: impl Into<SharedString>) -> Div {
    let scale = theme.control_height / px(32.);
    div()
        .min_w_0()
        .text_size(px(12. * scale))
        .line_height(px(16. * scale))
        .font_weight(weight)
        .font_family("Inter")
        .font_features(TABULAR.clone())
        .child(label.into())
}

pub fn mono(theme: &Theme, value: impl Into<SharedString>) -> Div {
    text(theme, FontWeight::NORMAL, value).font_family(MONO)
}
