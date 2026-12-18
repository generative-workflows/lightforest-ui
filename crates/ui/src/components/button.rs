use gpui::{Div, ElementId, FontWeight, ParentElement, SharedString, Stateful, Styled};

use super::shared::{control, text};
use crate::theme::Theme;

/// A labeled button. Keep the ID stable when the label changes and attach a GPUI
/// click listener to the returned element.
pub fn button(
    theme: &Theme,
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    control(theme, id)
        .rounded(theme.radius)
        .bg(theme.control)
        .child(text(theme, FontWeight::MEDIUM, label).truncate())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{px, rgb};

    #[test]
    fn uses_the_supplied_theme() {
        let theme = Theme {
            control: rgb(0x123456),
            foreground: rgb(0xabcdef),
            control_height: px(40.),
            gap: px(6.),
            radius: px(8.),
            ..Theme::default()
        };
        let mut element = button(&theme, "add", "Add one");
        let style = element.style();
        assert_eq!(style.size.height, Some(px(40.).into()));
        assert_eq!(style.padding.left, Some(px(15.).into()));
        assert_eq!(style.corner_radii.top_left, Some(px(8.).into()));
        assert_eq!(style.background, Some(theme.control.into()));
        assert_eq!(style.text.color, Some(theme.foreground.into()));
    }
}
