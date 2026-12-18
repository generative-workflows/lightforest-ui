//! Ordered points, normalized editor space. Sampling works in the caller's units.
mod editor;

use crate::{
    gesture::{Phase, drag_region},
    paint::{at, rect, stroke},
    theme::{CANVAS, INK, LINE},
};
use gpui::{
    App, Bounds, CursorStyle, Div, ElementId, PathBuilder, canvas, div, prelude::*, px, relative,
    rgb, size,
};

pub use editor::{PointError, Points};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Interpolation {
    Linear,
    Smooth,
    Constant,
}

fn segment<T>(points: &[(f32, T)], x: f32, mode: Interpolation) -> Option<(usize, usize, f32)> {
    let last = points.len().checked_sub(1)?;
    let i = points.partition_point(|p| p.0 <= x);
    let (a, b) = (i.saturating_sub(1), i.min(last));
    let t = if a == b || mode == Interpolation::Constant {
        0.
    } else {
        (x - points[a].0) / (points[b].0 - points[a].0)
    };
    Some((a, b, t))
}

fn smooth(t: f32) -> f32 {
    t * t * (3. - 2. * t)
}

pub fn sample_curve(points: &[(f32, f32)], x: f32, mode: Interpolation) -> Option<f32> {
    let (a, b, t) = segment(points, x, mode)?;
    let (u, v) = (points[a].1, points[b].1);
    if t == 0. || mode != Interpolation::Smooth {
        return Some(u + (v - u) * t);
    }
    let slope = |i: usize| {
        let (x, y) = points[i];
        let (x2, y2) = points[i + 1];
        if x2 > x { (y2 - y) / (x2 - x) } else { 0. }
    };
    let tangent = |i: usize| {
        if i == 0 || i + 1 == points.len() {
            return slope(a);
        }
        let (l, r) = (slope(i - 1), slope(i));
        if l * r <= 0. {
            0.
        } else {
            2. * l * r / (l + r)
        }
    };
    Some(
        u + (v - u) * smooth(t)
            + (points[b].0 - points[a].0) * t * (1. - t) * ((1. - t) * tangent(a) - t * tangent(b)),
    )
}

/// Interpolate packed color channels independently (RGB or RGBA).
pub fn sample_ramp(stops: &[(f32, u32)], x: f32, mode: Interpolation) -> Option<u32> {
    let (a, b, t) = segment(stops, x, mode)?;
    let t = if mode == Interpolation::Smooth {
        smooth(t)
    } else {
        t
    };
    let mut bytes = stops[a].1.to_be_bytes();
    for (ch, last) in bytes.iter_mut().zip(stops[b].1.to_be_bytes()) {
        *ch = (*ch as f32 + (last as f32 - *ch as f32) * t).round() as u8;
    }
    Some(u32::from_be_bytes(bytes))
}

pub fn ramp(stops: impl AsRef<[(f32, u32)]> + 'static, mode: Interpolation) -> Div {
    div().relative().w_full().h(px(18.)).child(
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let width = f32::from(b.size.width).ceil() as usize;
                for i in 0..width {
                    if let Some(color) =
                        sample_ramp(stops.as_ref(), i as f32 / (width.max(2) - 1) as f32, mode)
                    {
                        rect(
                            w,
                            b.origin + at(i as f32, 0.),
                            1.,
                            b.size.height.into(),
                            color,
                        );
                    }
                }
            },
        )
        .size_full(),
    )
}

/// A reusable handle for curve points, keyframes and color stops.
/// Place in a relative container. The coordinates use an upward Y axis.
pub fn point_handle(
    id: impl Into<ElementId>,
    point: (f32, f32),
    change: impl Fn((f32, f32), Phase, &mut App) + 'static,
) -> Div {
    point_handle_with(
        id,
        point,
        div()
            .size(px(10.))
            .rounded_full()
            .bg(rgb(INK))
            .border_1()
            .border_color(rgb(CANVAS)),
        change,
    )
}

/// Reuse the normalized editor coordinates and hit area with a custom marker.
pub fn point_handle_with(
    id: impl Into<ElementId>,
    point: (f32, f32),
    marker: impl IntoElement,
    change: impl Fn((f32, f32), Phase, &mut App) + 'static,
) -> Div {
    div()
        .absolute()
        .inset_0()
        .child(
            crate::theme::row()
                .absolute()
                .justify_center()
                .left(relative(point.0))
                .top(relative(1. - point.1))
                .ml(px(-7.))
                .mt(px(-7.))
                .size(px(14.))
                .child(marker),
        )
        .child(drag_region(
            id,
            point,
            CursorStyle::OpenHand,
            move |b| {
                let center = b.origin
                    + at(
                        f32::from(b.size.width) * point.0,
                        f32::from(b.size.height) * (1. - point.1),
                    );
                Bounds::new(center - at(7., 7.), size(px(14.), px(14.))).intersect(&b)
            },
            move |d, _, cx| {
                let dx = f32::from(d.delta.x) / f32::from(d.bounds.size.width).max(1.);
                let dy = f32::from(d.delta.y) / f32::from(d.bounds.size.height).max(1.);
                change(
                    (
                        (d.initial.0 + dx).clamp(0., 1.),
                        (d.initial.1 - dy).clamp(0., 1.),
                    ),
                    d.phase,
                    cx,
                )
            },
        ))
}

pub fn curve(points: impl AsRef<[(f32, f32)]> + 'static, mode: Interpolation, color: u32) -> Div {
    div().relative().size_full().bg(rgb(CANVAS)).child(
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let (width, height) = (f32::from(b.size.width), f32::from(b.size.height));
                for n in 1..4 {
                    rect(
                        w,
                        b.origin + at(width * n as f32 / 4., 0.),
                        1.,
                        height,
                        LINE,
                    );
                    rect(
                        w,
                        b.origin + at(0., height * n as f32 / 4.),
                        width,
                        1.,
                        LINE,
                    );
                }
                let mut path = PathBuilder::stroke(px(1.5));
                let count = width.ceil().max(1.) as usize;
                for i in 0..=count {
                    let x = i as f32 / count as f32;
                    let Some(y) = sample_curve(points.as_ref(), x, mode) else {
                        return;
                    };
                    let p = b.origin + at(x * width, (1. - y.clamp(0., 1.)) * height);
                    if i == 0 {
                        path.move_to(p)
                    } else {
                        path.line_to(p)
                    }
                }
                stroke(w, path, color)
            },
        )
        .size_full(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extrema_and_equal_stops() {
        let points = [(0., 0.), (0.3, 1.), (1., 0.)];
        for i in 0..101 {
            assert!(
                (0.0..=1.).contains(
                    &sample_curve(&points, i as f32 / 100., Interpolation::Smooth).unwrap()
                )
            );
        }
        assert_eq!(sample_curve(&[], 1., Interpolation::Linear), None);
        assert_eq!(
            sample_curve(&[(0., 1.), (0., 3.)], 0., Interpolation::Smooth),
            Some(3.)
        );
        assert_eq!(
            sample_ramp(&[(0., 0xff0000), (1., 0xff)], 0.5, Interpolation::Linear),
            Some(0x800080)
        );
    }
}
