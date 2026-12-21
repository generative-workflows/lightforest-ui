use gpui::{Div, ParentElement, PathBuilder, Rgba, Styled, canvas, div, point, px};

use super::PlotSamples;

/// Centered peaks without a seek line. A partial bin keeps its source position.
pub fn peak_envelope(samples: PlotSamples<impl AsRef<[f32]> + 'static>, color: Rgba) -> Div {
    div().size_full().overflow_hidden().child(
        canvas(
            |_, _, _| (),
            move |b, _, window, _| {
                let width = f32::from(b.size.width);
                if samples.total == 0 || width <= 0. || samples.span <= 0. {
                    return;
                }
                let (step, bars) = columns(&samples, width, window.scale_factor());
                let height = f32::from(b.size.height);
                let mut path = PathBuilder::stroke(px(0.9 * step));
                for (x, peak) in bars {
                    let half = (peak * 48.).round().max(1.) * height / 100.;
                    let center = b.origin + point(px(x), px(height * 0.5));
                    path.move_to(center - point(px(0.), px(half)));
                    path.line_to(center + point(px(0.), px(half)));
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, color);
                }
            },
        )
        .size_full(),
    )
}

// Preserve small source envelopes. Only bin large ones to device pixels.
fn columns(
    samples: &PlotSamples<impl AsRef<[f32]>>,
    width: f32,
    scale: f32,
) -> (f32, impl Iterator<Item = (f32, f32)>) {
    let source_width = width / samples.span;
    let count = if samples.total <= 1024 {
        samples.total
    } else {
        samples.total.min((source_width * scale).ceil() as usize)
    };
    let step = source_width / count as f32;
    let offset = samples.start * source_width;
    let bars = samples
        .peaks(count)
        .map(move |(i, peak)| ((i as f32 + 0.5) * step - offset, peak));
    (step, bars)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trimming_preserves_both_partial_bars_on_the_source_grid() {
        let samples = PlotSamples {
            values: [0.5, 1.],
            first: 1,
            total: 4,
            start: 0.375,
            span: 0.25,
        };
        let (step, bars) = columns(&samples, 100., 1.);
        assert_eq!(step, 100.);
        assert_eq!(bars.collect::<Vec<_>>(), [(0., 0.5), (100., 1.)]);
    }

    #[test]
    fn only_large_envelopes_bin_to_device_pixels() {
        let small = PlotSamples::full([0.5; 1024]);
        assert_eq!(columns(&small, 10., 1.).1.count(), 1024);
        let mut large = PlotSamples::full([0.; 1025]);
        large.values[1024] = 1.;
        let (step, bars) = columns(&large, 10., 2.);
        assert_eq!(step, 0.5);
        assert_eq!(bars.last(), Some((9.75, 1.)));
    }
}
