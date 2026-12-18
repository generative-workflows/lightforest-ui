use super::Theme;
use gpui::{Div, FontFeatures, FontWeight, SharedString, div, prelude::*, px, rgb};
use gpui_base::TypographyTokens;
use std::sync::LazyLock;

static MONO: LazyLock<SharedString> = LazyLock::new(|| TypographyTokens::default().mono);
static TABULAR: LazyLock<FontFeatures> =
    LazyLock::new(|| FontFeatures(vec![("tnum".into(), 1)].into()));

#[derive(Clone, Copy)]
pub enum TextStyle {
    Control,
    RegionTab,
    Detail,
    Action,
    Label,
    Body,
    Title,
    Heading,
    Mono,
    Caption,
    Fine,
    Micro,
    Panel,
}
impl Theme {
    /// Common text defaults for a surface or a detached menu.
    pub fn control_text(self) -> Div {
        self.type_style(TextStyle::Control)
            .text_color(rgb(self.foreground))
    }

    /// Chain text_color, truncate, or whitespace_nowrap on the returned element.
    pub fn text(self, style: TextStyle, value: impl Into<SharedString>) -> Div {
        self.type_style(style).child(value.into())
    }

    /// Style a container whose content supplies the glyphs or editable text.
    /// Foreground color is inherited from the parent.
    pub fn type_style(self, style: TextStyle) -> Div {
        use TextStyle::*;
        let (size, line, weight) = match style {
            Control => (12., 16., FontWeight::NORMAL),
            RegionTab => (13., 18., FontWeight::NORMAL),
            Detail => (10., 16., FontWeight::NORMAL),
            Action | Label => (12., 16., FontWeight::MEDIUM),
            Body => (14., 20., FontWeight::NORMAL),
            Title => (14., 20., FontWeight::MEDIUM),
            Heading => (16., 24., FontWeight::SEMIBOLD),
            Mono => (12., 16., FontWeight::NORMAL),
            Caption => (11., 16., FontWeight::NORMAL),
            Fine => (10., 15., FontWeight::NORMAL),
            Micro => (9., 13.5, FontWeight::NORMAL),
            Panel => (12., 16., FontWeight::SEMIBOLD),
        };
        let scale = self.height / super::HEIGHT;
        div()
            .min_w_0()
            .text_size(px(size * scale))
            .line_height(px(line * scale))
            .font_weight(weight)
            .font_family(if matches!(style, Mono | Detail | Caption | Fine | Micro) {
                MONO.clone()
            } else {
                "Inter".into()
            })
            .font_features(TABULAR.clone())
    }
}
