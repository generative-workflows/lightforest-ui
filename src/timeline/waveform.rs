//! A clip crops a single source envelope. Trimming never rescales its peaks.
use std::ops::Range;

use gpui::{PathBuilder, canvas, prelude::*, px};

use super::Clip;
use crate::paint::{at, stroke};

/// Plot a generated signal at display resolution.
pub fn waveform(color: u32, amplitude: impl Fn(f32) -> f32 + 'static) -> impl IntoElement {
    envelope(color, None, usize::MAX, move |i, count| {
        amplitude(i as f32 / count as f32).abs()
    })
}

/// Draw normalized peak magnitudes for the entire asset, in source order.
/// A clip without a source displays the whole slice. Reuse the peaks across edits.
pub fn clip_waveform(
    clip: Clip,
    color: u32,
    peaks: impl AsRef<[f32]> + 'static,
) -> impl IntoElement {
    envelope(color, Some(clip), peaks.as_ref().len(), move |i, count| {
        peak(peaks.as_ref(), i, count)
    })
}

fn peak(peaks: &[f32], i: usize, count: usize) -> f32 {
    let start = i * peaks.len() / count;
    let end = (i + 1) * peaks.len() / count;
    peaks[start..end].iter().copied().fold(0., f32::max)
}

fn source_span(clip: Option<Clip>, width: f32) -> (f32, f32) {
    if let Some(c) = clip
        && let Some(source) = c.source()
    {
        let scale = width / c.duration() as f32;
        return (source.offset as f32 * scale, source.duration as f32 * scale);
    }
    (0., width)
}

fn visible_columns(start: f32, end: f32, step: f32, count: usize) -> Range<usize> {
    (start / step).floor() as usize..((end / step).ceil() as usize).min(count)
}

fn envelope(
    color: u32,
    clip: Option<Clip>,
    samples: usize,
    amplitude: impl Fn(usize, usize) -> f32 + 'static,
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let visible = b.intersect(&window.content_mask().bounds);
            if samples == 0 || visible.size.width <= px(0.) || visible.size.height <= px(0.) {
                return;
            }
            let (offset, span) = source_span(clip, b.size.width.into());
            // Match the SVG source grid. Only decimate large buffers, retaining short attacks.
            let count = if samples <= 1024 {
                samples
            } else {
                samples.min((span * window.scale_factor()).ceil() as usize)
            };
            let step = span / count as f32;
            let start = offset + f32::from(visible.origin.x - b.origin.x);
            let end = start + f32::from(visible.size.width);
            let height = f32::from(b.size.height);
            let mut path = PathBuilder::stroke(px(0.9 * step));
            for i in visible_columns(start, end, step, count) {
                let h = (amplitude(i, count).clamp(0., 1.) * 48.).round().max(1.) * height / 100.;
                let center = b.origin + at((i as f32 + 0.5) * step - offset, height * 0.5);
                path.move_to(center - at(0., h));
                path.line_to(center + at(0., h));
            }
            stroke(window, path, color);
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeline::{Edit, Source};

    #[test]
    fn downsampling_keeps_attacks_and_last_sample() {
        let peaks = [0., 1., 0., 0., 0.7];
        assert_eq!(peak(&peaks, 0, 2), 1.);
        assert_eq!(peak(&peaks, 1, 2), 0.7);
    }

    #[test]
    fn trimming_and_slipping_crop_the_same_source() {
        let clip = Clip::new(
            10,
            50,
            Some(Source {
                offset: 12,
                duration: 80,
            }),
        )
        .unwrap();
        assert_eq!(source_span(Some(clip), 200.), (60., 400.));
        assert_eq!(
            source_span(Some(clip.edit(Edit::TrimStart, 5, 80)), 175.),
            (85., 400.)
        );
        assert_eq!(
            source_span(Some(clip.edit(Edit::Slip, 5, 80)), 200.),
            (85., 400.)
        );
        assert_eq!(visible_columns(85., 260., 2., 200), 42..130);
    }
}
