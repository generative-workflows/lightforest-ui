use super::{Axis, Camera};
use crate::{
    paint::{at, stroke},
    theme::{CANVAS, INK, SURFACE},
};
use gpui::{App, Div, FontWeight, PathBuilder, Role, canvas, div, prelude::*, px, rgb};
use std::rc::Rc;

pub fn compass(camera: Camera, snap: impl Fn(Camera, &mut App) + 'static) -> Div {
    let snap = Rc::new(snap);
    let mut axes = Vec::with_capacity(6);
    for (axis, name, color) in [
        (Axis::X, "X", 0xf87171),
        (Axis::Y, "Y", 0x4ade80),
        (Axis::Z, "Z", 0x60a5fa),
    ] {
        let [x, y, z] = camera.direction(axis);
        for sign in [-1., 1.] {
            axes.push((
                axis,
                name,
                color,
                sign,
                x * 26. * sign,
                -y * 26. * sign,
                z * sign,
            ));
        }
    }
    axes.sort_by(|a, b| a.6.total_cmp(&b.6));
    let mut compass = div().absolute().top(px(6.)).right(px(6.)).size(px(80.));
    for (axis, name, color, sign, x, y, z) in axes {
        let positive = sign > 0.;
        let opacity = if z < 0. { 0.55 } else { 1. };
        if positive {
            compass = compass.child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, _| {
                        let mut path = PathBuilder::stroke(px(2.));
                        path.move_to(b.center());
                        path.line_to(b.center() + at(x, y));
                        stroke(w, path, color);
                    },
                )
                .absolute()
                .inset_0()
                .opacity(opacity),
            );
        }
        let snap = snap.clone();
        let id = format!("{}{name}", if positive { "+" } else { "-" });
        compass = compass.child(
            div()
                .id(gpui::SharedString::from(id.clone()))
                .absolute()
                .left(px(32. + x))
                .top(px(32. + y))
                .size(px(16.))
                .role(Role::Button)
                .aria_label(id)
                .rounded_full()
                .border_2()
                .border_color(rgb(color))
                .bg(rgb(if positive { color } else { SURFACE }))
                .opacity(opacity)
                .occlude()
                .cursor_pointer()
                .hover(|s| s.border_color(rgb(INK)))
                .flex()
                .items_center()
                .justify_center()
                .when(positive, |dot| {
                    dot.text_size(px(10.))
                        .line_height(px(12.))
                        .text_color(rgb(CANVAS))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(name)
                })
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    snap(camera.snap(axis, positive), cx)
                }),
        );
    }
    compass
}
