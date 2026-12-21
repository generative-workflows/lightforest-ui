use gpui::{
    Div, FontWeight, InteractiveElement, IntoElement, ParentElement, PathBuilder, Pixels,
    SharedString, Styled, Window, canvas, div, point, px, rgb,
};

use crate::layout::row;
use crate::style::{LINE, text};
use crate::theme::Theme;

/// Fixed background and baseline behind a scrolling strip of control tabs.
pub fn control_strip(theme: &Theme) -> Div {
    div()
        .relative()
        .size_full()
        .bg(theme.control)
        .rounded_t(theme.gap * 2.)
        .child(div().absolute().bottom_0().w_full().h(px(1.)).bg(rgb(LINE)))
}

/// A compact outlined settings tab.
pub fn control_tab(theme: &Theme, label: impl Into<SharedString>, active: bool) -> Div {
    let tab = row()
        .relative()
        .flex_none()
        .h_full()
        .cursor_pointer()
        .px(theme.gap * 2.5)
        .rounded_t(theme.gap * 2.);
    if active {
        tab.child(text(theme, FontWeight::NORMAL, label).whitespace_nowrap())
            .bg(theme.surface)
            .text_color(theme.foreground)
            .child(outline(*theme))
    } else {
        tab.text_color(theme.muted)
            .group("control-tab")
            .hover(|s| s.text_color(theme.foreground))
            .child(
                div()
                    .absolute()
                    .inset(theme.gap)
                    .rounded(theme.gap)
                    .group_hover("control-tab", |s| s.bg(theme.control.blend(theme.hover))),
            )
            .child(text(theme, FontWeight::NORMAL, label).whitespace_nowrap())
    }
}

/// An underlined alternative within a row of choices.
pub fn choice_tab(theme: &Theme, label: impl Into<SharedString>, active: bool) -> Div {
    let tab = row()
        .justify_center()
        .h(theme.control_height * 0.875)
        .cursor_pointer()
        .px(theme.gap * 2.)
        .hover(|s| s.bg(theme.control.blend(theme.hover)))
        .child(text(theme, FontWeight::MEDIUM, label).whitespace_nowrap());
    if active {
        tab.text_color(theme.foreground)
            .border_b(theme.control_height / 16.)
            .border_color(theme.foreground)
    } else {
        tab.text_color(theme.muted)
    }
}

// Continue the strip rule around the selected tab, including the outward corners.
fn outline(theme: Theme) -> impl IntoElement {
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
        let r = (self.theme.gap * 2.).min((self.bottom - self.top) * 0.5);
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
        if let Ok(path) = fill.build() {
            w.paint_path(path, self.theme.surface);
        }

        let mut line = PathBuilder::stroke(px(1.));
        line.move_to(p(-r, top));
        line.cubic_bezier_to(
            point(x, top + r),
            p(handle - r, top),
            point(x, top + r - handle),
        );
        line.line_to(start);
        turn(&mut line);
        if let Ok(path) = line.build() {
            w.paint_path(path, rgb(LINE));
        }
    }
}
