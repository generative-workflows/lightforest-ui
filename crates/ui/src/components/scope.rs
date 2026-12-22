use gpui::{
    Bounds, Div, ParentElement, PathBuilder, Styled, canvas, div, fill, point, px, rgb, size,
};

use super::PlotSamples;
use crate::style::LINE;
use crate::theme::Theme;

/// A signed trace over an eight-by-four grid. Non-finite samples leave gaps.
pub fn scope(theme: &Theme, samples: PlotSamples<impl AsRef<[f32]> + 'static>) -> Div {
    let theme = *theme;
    let plot = canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let width = b.size.width;
            let height = b.size.height;
            for i in 1..8 {
                let origin = b.origin + point((width * (i as f32 / 8.)).round(), px(0.));
                w.paint_quad(fill(
                    Bounds::new(origin, size(px(1.), height)),
                    theme.surface,
                ));
            }
            for i in 1..4 {
                let origin = b.origin + point(px(0.), (height * (i as f32 / 4.)).round());
                let color = if i == 2 { rgb(LINE) } else { theme.surface };
                w.paint_quad(fill(Bounds::new(origin, size(width, px(1.))), color));
            }
            let values = samples.values.as_ref();
            if values.len() < 2 {
                return;
            }
            let steps = f32::from(width).ceil().max(1.) as usize;
            let mut path = PathBuilder::stroke(px(1.25));
            let mut connected = false;
            // The prototype draws one segment per logical pixel, including both endpoints.
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let x = (samples.start + t * samples.span) * (samples.total - 1) as f32
                    - samples.first as f32;
                let x = x.clamp(0., (values.len() - 1) as f32);
                let index = x as usize;
                let mut v = values[index];
                if x.fract() != 0. {
                    v += (values[index + 1] - v) * x.fract();
                }
                if !v.is_finite() {
                    connected = false;
                    continue;
                }
                let p = b.origin + point(width * t, height * (0.5 - 0.45 * v.clamp(-1., 1.)));
                if connected {
                    path.line_to(p);
                } else {
                    path.move_to(p);
                }
                connected = true;
            }
            if let Ok(path) = path.build() {
                w.paint_path(path, theme.accent);
            }
        },
    );
    div()
        .size_full()
        .bg(theme.canvas)
        .overflow_hidden()
        .child(plot.size_full())
}
