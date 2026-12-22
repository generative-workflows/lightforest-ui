//! Synchronized A/B display. The host supplies both sources and their clocks.
use gpui::{Anchor, App, CursorStyle, Div, ElementId, div, prelude::*, px, relative, rgb};

use crate::{
    gesture::{Phase, seek},
    layout::fitted,
    theme::{INK, Theme, row},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Comparison {
    Wipe,
    Split,
}

pub fn compare(
    id: impl Into<ElementId>,
    mode: Comparison,
    fraction: f32,
    a: impl IntoElement,
    b: impl IntoElement,
    change: impl Fn(f32, Phase, &mut App) + 'static,
) -> Div {
    let share = fraction.clamp(0., 1.);
    let frame = || div().size_full().min_w_0().overflow_hidden();
    if mode == Comparison::Split {
        return row()
            .relative()
            .gap(px(1.))
            .size_full()
            .child(frame().flex_1().child(a))
            .child(frame().flex_1().child(b));
    }
    let a = a.into_any_element();
    frame()
        .relative()
        .child(b)
        .child(
            fitted(move |s| {
                div()
                    .h_full()
                    .w(s.width * share)
                    .overflow_hidden()
                    .child(div().w(s.width).h_full().flex_none().child(a))
            })
            .absolute()
            .inset_0(),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left(relative(share))
                .w(px(1.))
                .h_full()
                .bg(rgb(INK))
                .child(
                    row()
                        .absolute()
                        .inset_0()
                        .justify_center()
                        .child(Theme::default().solid_icon("M8 6L2 12l6 6z M16 6l6 6-6 6z", 24.)),
                ),
        )
        .child(seek(id, share, CursorStyle::ResizeLeftRight, change))
}

pub fn comparison_labels(
    a: impl Into<gpui::SharedString>,
    b: impl Into<gpui::SharedString>,
) -> Div {
    let ui = Theme::default();
    // Each filename can truncate without covering the label on the opposite side.
    row().absolute().inset_0().children(
        [ui.text_overlay(a), ui.text_overlay(b).at(Anchor::TopRight)]
            .map(|text| div().relative().min_w_0().flex_1().h_full().child(text)),
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub scale: f32,
    pub x: f32,
    pub y: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    pub viewport: [f32; 2],
    pub fitted: [f32; 2],
    pub actual_scale: f32,
}
impl Stage {
    pub fn new([w, h]: [f32; 2], natural: [f32; 2]) -> Self {
        let [nw, nh] = natural.map(|n| n.max(1.));
        let ratio = (w / nw).min(h / nh).clamp(f32::EPSILON, 1.);
        Self {
            viewport: [w, h],
            fitted: [nw * ratio, nh * ratio],
            actual_scale: 1. / ratio,
        }
    }
    pub fn show(self, camera: Camera, child: impl IntoElement) -> Div {
        let camera = camera.hold(self);
        let [w, h] = self.fitted.map(|n| n * camera.scale);
        div().relative().overflow_hidden().size_full().child(
            div()
                .absolute()
                .w(px(w))
                .h(px(h))
                .left(px((self.viewport[0] - w) / 2. + camera.x))
                .top(px((self.viewport[1] - h) / 2. + camera.y))
                .child(child),
        )
    }
}
impl Camera {
    pub const FIT: Self = Self {
        scale: 1.,
        x: 0.,
        y: 0.,
    };
    pub fn hold(self, stage: Stage) -> Self {
        let scale = self.scale.clamp(1., stage.max_scale());
        let limit = |x: f32, i: usize| {
            let edge = ((stage.fitted[i] * scale - stage.viewport[i]) / 2.).max(0.);
            x.clamp(-edge, edge)
        };
        Self {
            scale,
            x: limit(self.x, 0),
            y: limit(self.y, 1),
        }
    }
    /// The anchor is relative to the viewport center.
    pub fn zoom(self, stage: Stage, scale: f32, [x, y]: [f32; 2]) -> Self {
        let scale = scale.clamp(1., stage.max_scale());
        if scale == self.scale {
            return self.hold(stage);
        }
        let ratio = scale / self.scale.max(1.);
        Self {
            scale,
            x: x - (x - self.x) * ratio,
            y: y - (y - self.y) * ratio,
        }
        .hold(stage)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_keeps_anchor_until_clamped() {
        let stage = Stage::new([600., 300.], [1200., 900.]);
        let view = Camera::FIT.zoom(stage, 2., [40., 40.]);
        assert_eq!([view.x, view.y], [-40., -40.]);
        assert_eq!(view.zoom(stage, 1., [40., 40.]), Camera::FIT);
        assert_eq!(view.zoom(stage, 100., [0.; 2]).scale, 12.);
    }
}
