use super::Scale;
use crate::paint::{at, rect, stroke};
use gpui::{Div, PathBuilder, canvas, div, prelude::*, px};

/// An inline trace over equally spaced samples. A shared scale makes adjacent
/// traces comparable. Non-finite samples leave gaps. No axes or background.
pub fn sparkline(values: impl AsRef<[f32]> + 'static, scale: Scale, color: u32) -> Div {
    div().size_full().overflow_hidden().child(
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let samples = values.as_ref();
                let width = f32::from(b.size.width);
                let height = f32::from(b.size.height);
                if width < 2. || height < 2. || samples.is_empty() {
                    return;
                }
                let mut path = PathBuilder::stroke(px(super::TRACE_WIDTH));
                let mut start = true;
                for (i, &sample) in samples.iter().enumerate() {
                    if !sample.is_finite() {
                        start = true;
                        continue;
                    }
                    let x = if samples.len() == 1 {
                        width / 2.
                    } else {
                        1. + (width - 2.) * i as f32 / (samples.len() - 1) as f32
                    };
                    let y = 1. + (height - 2.) * (1. - scale.normalize(sample));
                    let pt = b.origin + at(x, y);
                    if start {
                        if samples.get(i + 1).is_none_or(|v| !v.is_finite()) {
                            rect(w, pt - at(1., 1.), 2., 2., color);
                            continue;
                        }
                        path.move_to(pt);
                        start = false;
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
