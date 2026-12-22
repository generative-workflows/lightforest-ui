use gpui::{Div, canvas, div, prelude::*, px, relative, rgb};

use super::Scale;
use crate::{
    paint::{at, rect},
    theme::{CANVAS, FIELD, INK, TextStyle, Theme, row},
};

pub fn level(
    value: f32,
    peak: Option<f32>,
    scale: Scale,
    color: u32,
    readout: impl Into<gpui::SharedString>,
) -> Div {
    row()
        .gap(px(8.))
        .child(
            div()
                .relative()
                .h(px(8.))
                .flex_1()
                .bg(rgb(FIELD))
                .child(
                    div()
                        .h_full()
                        .w(relative(scale.normalize(value)))
                        .bg(rgb(color)),
                )
                .child(
                    canvas(
                        |_, _, _| (),
                        |b, _, w, _| {
                            for x in (4..f32::from(b.size.width) as usize).step_by(5) {
                                rect(
                                    w,
                                    b.origin + at(x as f32, 0.),
                                    1.,
                                    b.size.height.into(),
                                    CANVAS,
                                );
                            }
                        },
                    )
                    .absolute()
                    .inset_0(),
                )
                .when_some(peak, |el, x| {
                    el.child(
                        div()
                            .absolute()
                            .top_0()
                            .h_full()
                            .left(relative(scale.normalize(x)))
                            .ml(px(-1.))
                            .w(px(1.))
                            .bg(rgb(INK)),
                    )
                }),
        )
        .child(
            Theme::default()
                .text(TextStyle::Mono, readout)
                .whitespace_nowrap(),
        )
}

/// Preserve peaks when the input has more bins than the display has columns.
pub fn spectrum(values: impl AsRef<[f32]> + 'static, scale: Scale, color: u32) -> Div {
    spectra([(values, color)], scale)
}

/// Draw channels in paint order, preserving peaks in each channel.
pub fn spectra<T: AsRef<[f32]> + 'static>(
    channels: impl IntoIterator<Item = (T, u32)> + 'static,
    scale: Scale,
) -> Div {
    bars(channels, scale).bg(rgb(CANVAS))
}

/// Small bars on a transparent surface, suitable for counts or levels in a row.
/// As in spectrum, when several samples share a pixel the peak wins.
pub fn sparkbars(values: impl AsRef<[f32]> + 'static, scale: Scale, color: u32) -> Div {
    bars([(values, color)], scale)
}

fn bars<T: AsRef<[f32]> + 'static>(
    channels: impl IntoIterator<Item = (T, u32)> + 'static,
    scale: Scale,
) -> Div {
    div().size_full().child(
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                for (values, color) in channels {
                    let bins = values.as_ref();
                    let width = f32::from(b.size.width);
                    let height = f32::from(b.size.height);
                    let count = bins.len().min(width.floor() as usize);
                    if count == 0 {
                        continue;
                    }
                    let step = width / count as f32;
                    for i in 0..count {
                        let samples = &bins[i * bins.len() / count..(i + 1) * bins.len() / count];
                        let peak = samples.iter().copied().fold(f32::NEG_INFINITY, f32::max);
                        let h = scale.normalize(peak) * height;
                        if h > 0. {
                            rect(
                                w,
                                b.origin + at(i as f32 * step, height - h),
                                (step - 1.).max(1.),
                                h,
                                color,
                            );
                        }
                    }
                }
            },
        )
        .size_full(),
    )
}
