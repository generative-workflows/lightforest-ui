use gpui::{Pixels, Rgba, px, rgb, rgba};

/// Application-owned colors and dimensions shared by Lightforest components.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub canvas: Rgba,
    pub surface: Rgba,
    pub control: Rgba,
    pub fill: Rgba,
    pub border: Rgba,

    pub foreground: Rgba,
    pub muted: Rgba,
    pub disabled: Rgba,
    pub accent: Rgba,

    /// Overlay blended over the resting background under the pointer.
    pub hover: Rgba,
    /// Overlay blended over the resting background while pressed.
    pub pressed: Rgba,
    pub selected: Rgba,
    pub focus: Rgba,

    pub error: Rgba,
    pub warning: Rgba,
    pub success: Rgba,

    pub control_height: Pixels,
    pub gap: Pixels,
    pub radius: Pixels,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            canvas: rgb(0x0a0a0a),
            surface: rgb(0x161616),
            control: rgb(0x202020),
            fill: rgb(0x333333),
            border: rgb(0x404040),

            foreground: rgb(0xfafafa),
            muted: rgb(0xababab),
            disabled: rgb(0x808080),
            accent: rgb(0xe3fba0),

            hover: rgba(0xffffff1b),
            pressed: rgba(0xffffff25),
            selected: rgb(0x2b2b2b),
            focus: rgb(0xe3fba0),

            error: rgb(0xfca5a5),
            warning: rgb(0xf6c065),
            success: rgb(0x2dd4bf),

            control_height: px(32.),
            gap: px(4.),
            radius: px(4.),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_control_states_match_the_original_palette() {
        let theme = Theme::default();
        let states = [
            (theme.control, 0x202020),
            (theme.control.blend(theme.hover), 0x383838),
            (theme.control.blend(theme.pressed), 0x404040),
        ];
        for (actual, expected) in states {
            let channels = |color: Rgba| {
                [color.r, color.g, color.b, color.a].map(|value| (value * 255.).round() as u8)
            };
            assert_eq!(channels(actual), channels(rgb(expected)));
        }
    }
}
