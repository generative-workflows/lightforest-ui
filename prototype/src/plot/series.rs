//! Plot series are cheap to share with independently updating views.
use std::sync::Arc;

use gpui::{Div, PathBuilder, canvas, div, prelude::*, px, rgb};

use crate::{
    layout::Probe,
    paint::{at, rect, stroke},
    theme::{CANVAS, LINE, MUTED, TextStyle, Theme},
    viewport::{Interval, Orbit, OrbitCamera, PanZoom},
};

#[derive(Clone)]
pub struct Series<const N: usize> {
    pub color: u32,
    pub points: Arc<[[f32; N]]>,
}

#[derive(Clone, Copy, Debug)]
pub struct Scale {
    pub min: f32,
    pub max: f32,
}

impl Scale {
    pub const UNIT: Self = Self { min: 0., max: 1. };
    pub fn normalize(self, x: f32) -> f32 {
        self.fraction(x).clamp(0., 1.)
    }

    /// Map a horizontal interval to units on this axis.
    pub fn visible(self, interval: Interval) -> Self {
        self.portion(interval.at(0.), interval.at(1.))
    }

    fn portion(self, start: f32, end: f32) -> Self {
        let value = |t| self.min + (self.max - self.min) * t;
        Self {
            min: value(start),
            max: value(end),
        }
    }

    fn fraction(self, x: f32) -> f32 {
        if self.min >= self.max || x.is_nan() {
            return 0.;
        }
        (x - self.min) / (self.max - self.min)
    }
}

impl PanZoom {
    /// Plot values increase upward, opposite to screen Y. Give these same
    /// scales to plot_2d and the labels around it.
    pub fn axes(self, [x, y]: [Scale; 2]) -> [Scale; 2] {
        let [left, top] = self.point([0.; 2]);
        let [right, bottom] = self.point([1.; 2]);
        [x.portion(left, right), y.portion(1. - bottom, 1. - top)]
    }
}

impl Orbit {
    /// Orthographic projection of a unit cube around its center. Angles are radians.
    pub fn projection(self) -> impl Fn([f32; 3]) -> [f32; 2] {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        move |p| {
            let [x, y, z] = p.map(|n| n - 0.5);
            [
                0.5 + (x * cy + z * sy) * 0.56,
                0.5 + (y * cp + (x * sy - z * cy) * sp) * 0.56,
            ]
        }
    }

    fn scaled_projection(self, axes: [Scale; 3]) -> impl Fn([f32; 3]) -> [f32; 2] {
        let project = self.projection();
        move |[x, y, z]| {
            project([
                axes[0].normalize(x),
                axes[1].normalize(y),
                axes[2].normalize(z),
            ])
        }
    }

    /// Pick the closest visible sample within a logical pixel radius. Returns its
    /// index and marker position in the same centered square used by plot_3d.
    /// Scans the supplied samples once. Pass the displayed subset for large series.
    pub fn nearest_sample(
        self,
        axes: [Scale; 3],
        points: &[[f32; 3]],
        p: Probe,
        radius: f32,
    ) -> Option<(usize, [f32; 2])> {
        OrbitCamera::from(self).nearest_sample(axes, points, p, radius)
    }
}

impl OrbitCamera {
    /// Project and test through the same zoomed and panned viewport as plot_3d.
    pub fn nearest_sample(
        self,
        axes: [Scale; 3],
        points: &[[f32; 3]],
        p: Probe,
        radius: f32,
    ) -> Option<(usize, [f32; 2])> {
        let project = self.orbit.scaled_projection(axes);
        let side = p.width.min(p.height);
        let mut closest = None;
        let mut distance = radius.max(0.).powi(2);
        for (i, &sample) in points.iter().enumerate() {
            if !sample.into_iter().all(f32::is_finite) {
                continue;
            }
            let [u, v] = project(sample);
            let x = 0.5 + (u - 0.5) * side / p.width;
            let y = 0.5 - (v - 0.5) * side / p.height;
            let [x, y] = self.view.project([x, y]);
            let d = ((x - p.x) * p.width).powi(2) + ((y - p.y) * p.height).powi(2);
            if d <= distance && (0.0..=1.).contains(&x) && (0.0..=1.).contains(&y) {
                distance = d;
                closest = Some((i, [x, y]));
            }
        }
        closest
    }
}

pub fn plot_2d(series: Vec<Series<2>>, axes: [Scale; 2]) -> Div {
    plot(series, move |[x, y]| {
        [axes[0].fraction(x), axes[1].fraction(y)]
    })
    .bg(rgb(CANVAS))
}

/// Accept plain angles or a camera with pan and zoom. Projection, labels and
/// picking use the same centered square.
pub fn plot_3d(series: Vec<Series<3>>, axes: [Scale; 3], camera: impl Into<OrbitCamera>) -> Div {
    let OrbitCamera { orbit, view } = camera.into();
    view.show(cube(series, axes, orbit)).bg(rgb(CANVAS))
}

fn cube(series: Vec<Series<3>>, axes: [Scale; 3], orbit: Orbit) -> Div {
    // Project the box, labels and data in one square so a resize cannot stretch the axes.
    crate::layout::fitted(move |bounds| {
        let side = bounds.width.min(bounds.height);
        let project = orbit.projection();
        let vertices = (0..8).map(move |i| {
            let [x, y] = project([(i & 1) as f32, ((i >> 1) & 1) as f32, (i >> 2) as f32]);
            [x, 1. - y]
        });
        let cube = plot(series, orbit.scaled_projection(axes))
            .relative()
            .size(side)
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, _| {
                        let project = orbit.projection();
                        let screen = |p| {
                            let [x, y] = project(p);
                            b.origin
                                + at(
                                    x * f32::from(b.size.width),
                                    (1. - y) * f32::from(b.size.height),
                                )
                        };
                        let mut path = PathBuilder::stroke(px(1.));
                        for axis in 0..3 {
                            for corner in 0..4 {
                                let mut p = [0.; 3];
                                p[(axis + 1) % 3] = (corner & 1) as f32;
                                p[(axis + 2) % 3] = (corner >> 1) as f32;
                                path.move_to(screen(p));
                                p[axis] = 1.;
                                path.line_to(screen(p));
                            }
                        }
                        stroke(w, path, LINE);
                    },
                )
                .absolute()
                .inset_0(),
            )
            .child(Theme::default().registration_marks(vertices))
            .children(["X", "Y", "Z"].into_iter().enumerate().map(|(i, name)| {
                let mut p = [0.; 3];
                p[i] = 0.5;
                let [x, y] = orbit.projection()(p);
                Theme::default()
                    .text(TextStyle::Caption, name)
                    .text_color(rgb(MUTED))
                    .absolute()
                    .left(gpui::relative(x))
                    .top(gpui::relative(1. - y))
                    .mt(px(3.))
            }));
        crate::theme::row().size_full().justify_center().child(cube)
    })
    .bg(rgb(CANVAS))
}

fn plot<const N: usize>(
    series: Vec<Series<N>>,
    project: impl Fn([f32; N]) -> [f32; 2] + 'static,
) -> Div {
    div().size_full().overflow_hidden().child(
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let (width, height) = (f32::from(b.size.width), f32::from(b.size.height));
                if N == 2 {
                    for i in 1..8 {
                        rect(
                            w,
                            b.origin + at(i as f32 * width / 8., 0.),
                            1.,
                            height,
                            LINE,
                        );
                    }
                    for i in 1..4 {
                        rect(
                            w,
                            b.origin + at(0., i as f32 * height / 4.),
                            width,
                            1.,
                            LINE,
                        );
                    }
                }
                for line in series {
                    let mut path = PathBuilder::stroke(px(super::TRACE_WIDTH));
                    let mut start = true;
                    for &p in line.points.iter() {
                        if p.iter().any(|v| !v.is_finite()) {
                            start = true;
                            continue;
                        }
                        let [x, y] = project(p);
                        let pos = b.origin + at(x * width, (1. - y) * height);
                        if start {
                            path.move_to(pos);
                            start = false;
                        } else {
                            path.line_to(pos)
                        }
                    }
                    stroke(w, path, line.color);
                }
            },
        )
        .size_full(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspect_uses_the_same_square_and_y_direction_as_the_picture() {
        let orbit = Orbit::default();
        let axes = [Scale::UNIT; 3];
        let points = [[f32::NAN, 0., 0.], [0.5; 3], [1., 1., 0.5]];
        let p = Probe {
            x: 0.64,
            y: 0.22,
            width: 200.,
            height: 100.,
        };
        let (i, [x, y]) = orbit.nearest_sample(axes, &points, p, 1.).unwrap();
        assert_eq!(i, 2);
        assert!((x - p.x).abs() < 1e-6 && (y - p.y).abs() < 1e-6);
        assert_eq!(
            orbit.nearest_sample(axes, &points, Probe { x: 0.67, ..p }, 5.),
            None
        );
    }

    #[test]
    fn zoomed_pick_matches_the_projected_square_after_resize() {
        let camera = OrbitCamera {
            orbit: Orbit::default(),
            view: crate::viewport::PanZoom::FIT
                .zoom_at([0.5; 2], 2.)
                .pan([0.1, -0.1]),
        };
        let points = [[1., 0.5, 0.5]];
        for (width, x) in [(200., 0.88), (400., 0.74)] {
            let p = Probe {
                x,
                y: 0.4,
                width,
                height: 100.,
            };
            let pick = camera.nearest_sample([Scale::UNIT; 3], &points, p, 0.01);
            assert_eq!(pick.map(|s| s.0), Some(0));
        }
    }

    #[test]
    fn plot_axes_keep_upward_values_under_the_pointer() {
        let [x, y] = PanZoom::FIT
            .zoom_at([0.25, 0.75], 2.)
            .axes([Scale::UNIT, Scale { min: -1., max: 1. }]);
        assert_eq!(x.fraction(0.25), 0.25);
        assert_eq!(y.fraction(-0.5), 0.25);
        assert!(x.fraction(1.) > 1.);
    }

    #[test]
    fn projection_preserves_center() {
        let project = Orbit {
            yaw: 1.,
            pitch: 0.7,
        }
        .projection();
        assert_eq!(project([0.5; 3]), [0.5; 2]);
        assert_ne!(project([0.; 3]), project([0., 0., 1.]));
    }
}
