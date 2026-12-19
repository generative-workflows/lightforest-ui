use std::f32::consts::PI;

use gpui::{
    Bounds, Div, ParentElement, PathBuilder, Pixels, Rgba, Styled, canvas, div, fill, point, px,
    rgb, size,
};

use crate::theme::Theme;

/// A 270-degree dial displaying a normalized value. The host supplies interactions.
pub fn dial(theme: &Theme, value: f32, diameter: Pixels) -> Div {
    let theme = *theme;
    let value = value.clamp(0., 1.);
    let diameter = diameter.max(px(1.));
    // Match the original 8-bit track color before the renderer antialiases the arc.
    let color = theme.control.blend(theme.hover);
    let channel = |c: f32| (c * 255.).round() / 255.;
    let track = Rgba {
        r: channel(color.r),
        g: channel(color.g),
        b: channel(color.b),
        a: color.a,
    };
    div().size(diameter).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let center = bounds.center();
                let position = |t: f32, radius: f32| {
                    let angle = PI * (0.75 + 1.5 * t);
                    center
                        + point(
                            diameter * (angle.cos() * radius),
                            diameter * (angle.sin() * radius),
                        )
                };
                for (end, color) in [(1., track), (value, theme.accent)] {
                    if end == 0. {
                        continue;
                    }
                    let mut arc = PathBuilder::stroke(diameter * 0.09);
                    arc.move_to(position(0., 0.41));
                    for i in 1..=56 {
                        arc.line_to(position(end * i as f32 / 56., 0.41));
                    }
                    if let Ok(path) = arc.build() {
                        window.paint_path(path, color);
                    }
                }
                let radius = diameter * 0.30;
                window.paint_quad(
                    fill(
                        Bounds::new(
                            center - point(radius, radius),
                            size(radius * 2., radius * 2.),
                        ),
                        rgb(0x282828),
                    )
                    .corner_radii(radius),
                );
                let mut pointer = PathBuilder::stroke(diameter * 0.06);
                pointer.move_to(position(value, 0.01));
                pointer.line_to(position(value, 0.30));
                if let Ok(path) = pointer.build() {
                    window.paint_path(path, theme.foreground);
                }
            },
        )
        .size_full(),
    )
}
