//! Draw a sampled signal in the range -1..1. Coordinates along the x axis run from 0 to 1.

mod meter;
mod series;
mod sparkline;

use crate::{paint::*, theme::*};
use gpui::{Div, PathBuilder, canvas, div, prelude::*, px, rgb};

pub use crate::viewport::Orbit;
pub use meter::{level, sparkbars, spectra, spectrum};
pub use series::{Scale, Series, plot_2d, plot_3d};
pub use sparkline::sparkline;

// Keep the data slightly heavier than the 1 px reference grid.
const TRACE_WIDTH: f32 = 1.25;

/// Vertical position on a scope, from the top of the plot to the bottom.
pub fn scope_y(sample: f32) -> f32 {
    0.5 - 0.45 * sample.clamp(-1., 1.)
}

pub fn scope(color: u32, sample: impl Fn(f32) -> f32 + 'static) -> Div {
    div().bg(rgb(CANVAS)).overflow_hidden().child(
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let width = f32::from(b.size.width);
                let height = f32::from(b.size.height);
                for i in 1..8 {
                    let x = (width * i as f32 / 8.).round();
                    rect(w, b.origin + at(x, 0.), 1., height, SURFACE);
                }
                for i in 1..4 {
                    let y = (height * i as f32 / 4.).round();
                    rect(
                        w,
                        b.origin + at(0., y),
                        width,
                        1.,
                        if i == 2 { LINE } else { SURFACE },
                    );
                }
                let mut path = PathBuilder::stroke(px(TRACE_WIDTH));
                let count = width.ceil().max(1.) as usize;
                for i in 0..=count {
                    let t = i as f32 / count as f32;
                    let pt = b.origin + at(width * t, height * scope_y(sample(t)));
                    if i == 0 {
                        path.move_to(pt);
                    } else {
                        path.line_to(pt);
                    }
                }
                stroke(w, path, color);
            },
        )
        .size_full(),
    )
}

/// Labels stay separate from plot data, so units and precision remain host choices.
impl Theme {
    /// Small crosses at normalized display coordinates, measured from the top left.
    /// Mount on a relative surface to mark extents without reserving space.
    pub fn registration_marks(
        self,
        points: impl IntoIterator<Item = [f32; 2]> + 'static,
    ) -> impl gpui::IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, _, w, _| {
                let arm = (self.gap * 0.75).round().max(1.);
                let width = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                for [x, y] in points {
                    if !(0.0..=1.).contains(&x) || !(0.0..=1.).contains(&y) {
                        continue;
                    }
                    let p = bounds.origin + at((x * width).round(), (y * height).round());
                    rect(w, p - at(arm, 0.), arm * 2. + 1., 1., self.muted);
                    rect(w, p - at(0., arm), 1., arm * 2. + 1., self.muted);
                }
            },
        )
        .absolute()
        .inset_0()
    }

    /// Stack channels on a shared surface. Reserve a narrow label column
    /// so the trace can reach full scale without crossing the label.
    pub fn plot_channel(self, name: impl Into<gpui::SharedString>, plot: Div) -> Div {
        row()
            .flex_1()
            .min_h_0()
            .bg(rgb(self.surface))
            .child(
                row()
                    .flex_none()
                    .justify_center()
                    .w(px(self.height * 0.75))
                    .child(self.caption(name)),
            )
            .child(plot.flex_1().h_full().bg(rgb(self.surface)))
    }

    pub fn plot_axes(
        self,
        body: impl gpui::IntoElement,
        axes: [Scale; 2],
        format: impl Fn(usize, f32) -> String,
    ) -> Div {
        let text = |s: String| self.text(TextStyle::Detail, s).text_color(rgb(self.muted));
        let [x, y] = axes;
        let pad = px(self.height * 1.4);
        column()
            .size_full()
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .child(column().w(pad).h_full().justify_between().children(
                        [y.max, (y.max + y.min) * 0.5, y.min].map(|v| text(format(1, v))),
                    ))
                    .child(div().flex_1().min_w_0().h_full().child(body)),
            )
            .child(
                row()
                    .pl(pad)
                    .justify_between()
                    .children([x.min, (x.min + x.max) * 0.5, x.max].map(|v| text(format(0, v)))),
            )
    }
}
impl Orbit {
    /// Drag to orbit. A single gesture retains the original camera for Escape.
    pub fn interactive(
        self,
        id: impl Into<gpui::ElementId>,
        series: Vec<Series<3>>,
        axes: [Scale; 3],
        change: impl Fn(Orbit, crate::gesture::Phase, &mut gpui::App) + 'static,
    ) -> Div {
        plot_3d(series, axes, self)
            .relative()
            .child(self.controls(id, change))
    }
}
