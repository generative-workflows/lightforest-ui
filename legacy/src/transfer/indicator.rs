use crate::theme::Theme;
use gpui::{Bounds, Pixels, Window, fill, outline, px, rgb};

/// Insertion lines use fractions of the destination. A line at 1.0 stays inside.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum DropIndicator {
    #[default]
    Outline,
    Vertical(f32),
    Horizontal(f32),
    Hidden,
}

impl DropIndicator {
    pub fn paint(self, mut b: Bounds<Pixels>, w: &mut Window, theme: Theme) {
        let color = rgb(theme.foreground);
        let offset = |size: Pixels, f: f32| {
            (size * f.clamp(0., 1.))
                .round()
                .min((size - px(1.)).max(px(0.)))
        };
        match self {
            Self::Outline => return w.paint_quad(outline(b, color, Default::default())),
            Self::Vertical(f) if f.is_finite() => {
                b.origin.x += offset(b.size.width, f);
                b.size.width = px(1.);
            }
            Self::Horizontal(f) if f.is_finite() => {
                b.origin.y += offset(b.size.height, f);
                b.size.height = px(1.);
            }
            _ => return,
        }
        w.paint_quad(fill(b, color));
    }
}
