use std::sync::LazyLock;

use gpui::{
    Div, ElementId, FontFeatures, FontWeight, InteractiveElement, ParentElement, SharedString,
    Stateful, StatefulInteractiveElement, Styled, div, px,
};

use crate::Theme;

static TABULAR: LazyLock<FontFeatures> =
    LazyLock::new(|| FontFeatures(vec![("tnum".into(), 1)].into()));

pub fn control(theme: &Theme, id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .min_w_0()
        .h(theme.control_height)
        .px(theme.gap * 2.5)
        .gap(theme.gap * 1.5)
        .text_color(theme.foreground)
        .cursor_pointer()
        .hover(|style| style.bg(theme.control.blend(theme.hover)))
        .active(|style| style.bg(theme.control.blend(theme.pressed)))
}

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
