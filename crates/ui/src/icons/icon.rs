use gpui::{Styled, Svg, px, svg};

/// An icon family supplies static SVG markup. GPUI uses the alpha mask to tint it.
pub trait Icon {
    fn svg(&self) -> &'static str;
}

/// A 16 px GPUI SVG. Set its color explicitly with `.text_color(...)`.
///
/// ```
/// use gpui::{Styled, px};
/// use lightforest_ui::icons::{Tabler, icon};
/// use lightforest_ui::theme::Theme;
///
/// let theme = Theme::default();
/// let play = icon(Tabler::Play).size(px(24.)).text_color(theme.foreground);
/// ```
pub fn icon(glyph: impl Icon) -> Svg {
    svg().data(glyph.svg().as_bytes()).size(px(16.))
}

macro_rules! icon_set {
    (
        $(#[$attr:meta])*
        pub enum $family:ident {
            $( $variant:ident($name:literal) = $svg:expr ),+ $(,)?
        }
    ) => {
        $(#[$attr])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $family {
            $( $variant, )+
        }

        impl $family {
            /// Public names and their icons, in declaration order.
            pub const ALL: &'static [(&'static str, Self)] = &[
                $( ($name, Self::$variant), )+
            ];
        }

        impl $crate::icons::Icon for $family {
            fn svg(&self) -> &'static str {
                match self {
                    $( Self::$variant => $svg, )+
                }
            }
        }
    };
}

// Assemble our standard 24-unit outline at compile time.
macro_rules! outline {
    ($path:literal) => {
        concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">"#,
            r#"<path fill="none" stroke="black" stroke-width="1.6" "#,
            r#"stroke-linecap="round" stroke-linejoin="round" d=""#,
            $path,
            r#""/></svg>"#
        )
    };
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use gpui::rgb;

    use super::*;
    use crate::icons::{Lightforest, Tabler};

    #[test]
    fn icon_names_are_unique_within_each_set() {
        fn check<T>(entries: &[(&str, T)]) {
            let mut names = HashSet::new();
            for (name, _) in entries {
                assert!(names.insert(name), "duplicate icon name {name}");
            }
        }

        check(Tabler::ALL);
        check(Lightforest::ALL);
        assert!(Tabler::ALL.contains(&("chevronDown", Tabler::ChevronDown)));
        assert!(Tabler::ALL.contains(&("settings", Tabler::Settings)));
        assert!(Lightforest::ALL.contains(&("settings", Lightforest::Settings)));
    }

    #[test]
    fn gpui_controls_icon_size_and_tint() {
        let mut mark = icon(Lightforest::CheckboxMark);
        assert_eq!(mark.style().size.width, Some(px(16.).into()));
        assert_eq!(mark.style().size.height, Some(px(16.).into()));

        let tint = rgb(0xe3fba0);
        let mut play = icon(Tabler::Play).size(px(24.)).text_color(tint);
        assert_eq!(play.style().size.width, Some(px(24.).into()));
        assert_eq!(play.style().size.height, Some(px(24.).into()));
        assert_eq!(play.style().text.color, Some(tint.into()));
    }
}
