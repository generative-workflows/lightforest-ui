use gpui::{
    Bounds, Div, ParentElement, Rgba, SharedString, Styled, canvas, div, fill, point, px, relative,
    size,
};

use crate::style::mono;
use crate::theme::Theme;

/// The visible samples of a plot, positioned in the original signal.
/// The fractional view can cut through a bin at either edge.
#[derive(Clone)]
pub struct PlotSamples<T> {
    pub values: T,
    pub first: usize,
    pub total: usize,
    pub start: f32,
    pub span: f32,
}

impl<T: AsRef<[f32]>> PlotSamples<T> {
    pub fn full(values: T) -> Self {
        Self {
            first: 0,
            total: values.as_ref().len(),
            values,
            start: 0.,
            span: 1.,
        }
    }

    // Let GPUI round the ends of the magnified strip before binning into pixels.
    pub(super) fn strip(&self) -> Div {
        div()
            .absolute()
            .top_0()
            .h_full()
            .left(relative(-self.start / self.span))
            .w(relative(self.span.recip()))
    }

    // Preserve the full strip's pixel columns without iterating offscreen data.
    pub(super) fn peaks(&self, count: usize) -> impl Iterator<Item = (usize, f32)> {
        let values = self.values.as_ref();
        let first = self.first * count / self.total;
        let last = ((self.first + values.len()) * count).div_ceil(self.total);
        let index = move |i: usize| {
            (i * self.total / count)
                .saturating_sub(self.first)
                .min(values.len())
        };
        (first..last).map(move |i| {
            let peak = values[index(i)..index(i + 1)]
                .iter()
                .copied()
                .fold(0., f32::max);
            (i, peak.min(1.))
        })
    }
}

/// Normalized bars on a transparent surface. Samples sharing a pixel keep their peak.
pub fn sparkbars(theme: &Theme, values: impl AsRef<[f32]> + 'static) -> Div {
    div()
        .size_full()
        .child(bars(PlotSamples::full(values), theme.accent))
}

/// A muted, monospaced scale label beside a plot.
pub fn axis_label(theme: &Theme, label: impl Into<SharedString>) -> Div {
    mono(theme, label)
        .text_size(theme.control_height * (10. / 32.))
        .text_color(theme.muted)
}

/// Overlay normalized frequency bins in channel order, preserving each channel's peaks.
pub fn spectrum<T: AsRef<[f32]> + 'static>(
    theme: &Theme,
    channels: impl IntoIterator<Item = (PlotSamples<T>, Rgba)>,
) -> Div {
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .bg(theme.canvas)
        .children(
            channels
                .into_iter()
                .map(|(samples, color)| samples.strip().child(bars(samples, color))),
        )
}

fn bars(samples: PlotSamples<impl AsRef<[f32]> + 'static>, color: Rgba) -> impl gpui::IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let count = samples.total.min(width as usize);
            if count == 0 {
                return;
            }
            let step = width / count as f32;
            let bar_width = px((step - 1.).max(1.));
            for (i, peak) in samples.peaks(count) {
                if peak > 0. {
                    let height = bounds.size.height * peak;
                    let origin =
                        bounds.origin + point(px(i as f32 * step), bounds.size.height - height);
                    window.paint_quad(fill(Bounds::new(origin, size(bar_width, height)), color));
                }
            }
        },
    )
    .size_full()
}
