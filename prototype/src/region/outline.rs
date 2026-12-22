//! Continue the strip's bottom rule around the active tab. The first tab
//! shares the frame's left edge. Painting stays inside the strip's clip.
use crate::{paint::stroke, theme::Theme};
use gpui::{IntoElement, PathBuilder, Pixels, Window, canvas, point, prelude::*, px};

pub fn outline(theme: Theme) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, w, _| {
            let edge = Edge {
                theme,
                top: bounds.top() - px(0.5),
                bottom: bounds.bottom() - px(0.5),
            };
            if bounds.left() > w.content_mask().bounds.left() + px(1.) {
                edge.paint(bounds.left(), -1., w);
            }
            edge.paint(bounds.right(), 1., w);
        },
    )
    .absolute()
    .inset_0()
}

struct Edge {
    theme: Theme,
    top: Pixels,
    bottom: Pixels,
}

impl Edge {
    fn paint(&self, x: Pixels, direction: f32, w: &mut Window) {
        let r = self
            .theme
            .region_corner()
            .min((self.bottom - self.top) * 0.5);
        // Cubic Bézier approximation of a quarter circle, mirrored on the left.
        let handle = r * 0.552_284_8;
        let p = |dx: Pixels, y| point(x + dx * direction, y);
        let top = self.top;
        let bottom = self.bottom;
        let start = point(x, bottom - r);
        let end = p(r, bottom);
        let turn = |path: &mut PathBuilder| {
            path.cubic_bezier_to(end, point(x, bottom - r + handle), p(r - handle, bottom));
        };

        // Cover the straight rule under the outward corner before tracing it.
        let mut fill = PathBuilder::fill();
        fill.move_to(start);
        turn(&mut fill);
        fill.line_to(p(r, bottom + px(0.5)));
        fill.line_to(point(x, bottom + px(0.5)));
        fill.close();
        stroke(w, fill, self.theme.surface);

        let mut line = PathBuilder::stroke(px(1.));
        line.move_to(p(-r, top));
        line.cubic_bezier_to(
            point(x, top + r),
            p(handle - r, top),
            point(x, top + r - handle),
        );
        line.line_to(start);
        turn(&mut line);
        stroke(w, line, self.theme.line);
    }
}
