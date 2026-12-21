use gpui::{
    Div, IntoElement, ParentElement, PathBuilder, Point, Rgba, Styled, canvas, div, point, px,
    relative,
};

use crate::theme::Theme;

/// Draw points in supplied order. Offscreen neighbors continue the line to the edges.
pub fn key_curve(theme: &Theme, points: impl AsRef<[Point<f32>]> + 'static, color: Rgba) -> Div {
    // Let layout snap each handle to the device grid before painting its diamond.
    let handles = div()
        .absolute()
        .inset_0()
        .children(points.as_ref().iter().map(|p| {
            diamond(theme.canvas, color)
                .absolute()
                .left(relative(p.x))
                .top(relative(1. - p.y))
                .ml(px(-7.))
                .mt(px(-7.))
                .size(px(14.))
        }));
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .child(
            canvas(
                |_, _, _| (),
                move |b, _, window, _| {
                    let position = |p: &Point<f32>| {
                        b.origin + point(b.size.width * p.x, b.size.height * (1. - p.y))
                    };
                    let points = points.as_ref();
                    let Some(first) = points.first() else {
                        return;
                    };
                    if points.len() > 1 {
                        let mut path = PathBuilder::stroke(px(1.5));
                        path.move_to(position(first));
                        for p in &points[1..] {
                            path.line_to(position(p));
                        }
                        if let Ok(path) = path.build() {
                            window.paint_path(path, color);
                        }
                    }
                },
            )
            .size_full(),
        )
        .child(handles)
}

fn diamond(outline: Rgba, color: Rgba) -> impl IntoElement + Styled {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let center = b.origin + point(px(7.), px(7.));
            for (radius, ink) in [(7., outline), (5.8, color)] {
                let mut path = PathBuilder::fill();
                path.move_to(center + point(px(0.), px(-radius)));
                path.line_to(center + point(px(radius), px(0.)));
                path.line_to(center + point(px(0.), px(radius)));
                path.line_to(center + point(px(-radius), px(0.)));
                path.close();
                if let Ok(path) = path.build() {
                    window.paint_path(path, ink);
                }
            }
        },
    )
}
