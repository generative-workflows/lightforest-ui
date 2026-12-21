use gpui::{
    Bounds, Div, ParentElement, Styled, canvas, div, fill, linear_color_stop, linear_gradient,
    point, px, rgb, rgba, size,
};

use super::PlotSamples;

const CENTER: u32 = 0xc084fc;
const EDGE: u32 = 0x7e22ce;

/// Centered peak magnitudes and playhead in the full recording’s coordinates.
pub fn waveform(peaks: PlotSamples<impl AsRef<[f32]> + 'static>, playhead: f32) -> Div {
    let strip = peaks.strip();
    let plot = canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let span = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let n = peaks.total.min(span as usize);
            if n == 0 || height <= 0. {
                return;
            }
            let bar = (span / n as f32).min(2.);
            for (i, level) in peaks.peaks(n) {
                let half = (height * level).max(bar).min(height) * 0.5;
                let x = (span - bar) * i as f32 / n.saturating_sub(1).max(1) as f32;
                let alpha = ((0.6 + level * 0.25) * 255.).round() as u32;
                let [center, edge] = [CENTER, EDGE].map(|c| rgba(c << 8 | alpha));
                for (y, from, to) in [(-half, edge, center), (0., center, edge)] {
                    let origin = bounds.origin + point(px(x), px(height * 0.5 + y));
                    window.paint_quad(fill(
                        Bounds::new(origin, size(px(bar), px(half))),
                        linear_gradient(
                            180.,
                            linear_color_stop(from, 0.),
                            linear_color_stop(to, 1.),
                        ),
                    ));
                }
            }
            let x = (span - bar) * playhead.clamp(0., 1.);
            let origin = bounds.origin + point(px(x), px(0.));
            window.paint_quad(fill(
                Bounds::new(origin, size(px(bar), px(height))),
                rgb(CENTER),
            ));
        },
    );
    div()
        .relative()
        .size_full()
        .overflow_hidden()
        .child(strip.child(plot.size_full()))
}
