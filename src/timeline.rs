//! The host owns time. Clip editing uses whole ticks and exclusive ends.
//! The drawing primitives use fractions of the displayed span.
//!
//! ```
//! use lightforest_ui::timeline::{Clip, Edit, Lane, Source};
//!
//! let original = Clip::new(10, 50, Some(Source {offset: 8, duration: 64})).unwrap();
//! let trimmed = original.edit(Edit::TrimStart, 5, 96);
//! let lane = Lane::new([("voice", trimmed)]);
//! assert_eq!(lane.layers(15).next(), Some((&"voice", 13, 1.0)));
//! assert_eq!(lane.layers(50).count(), 0);
//! ```

mod block;
mod editor;
#[cfg(test)]
mod editor_tests;
mod fades;
mod key;
mod lane;
mod links;
mod neighbors;
mod sequence;
mod tracks;
mod transition;
mod transport;
mod waveform;

use crate::{
    gesture::{self, Phase},
    paint::*,
    theme::*,
};
use gpui::{App, CursorStyle, Div, ElementId, canvas, div, prelude::*, px, relative, rgb};
use std::{collections::HashMap, sync::Arc};

pub use block::editable_clip;
pub use editor::{Change, Operation, Placement, Take};
pub use fades::Fade;
pub use key::{Key, key_lane, key_value_at};
pub use lane::Lane;
pub use links::{Link, LinkError};
pub use sequence::{Clip, Edit, Source, Unit};
pub use tracks::{
    TimeWindow, TrackEvent, TrackOptions, TrackOverlay, TrackTimeline, TrackTool, clip_filmstrip,
    clip_stack,
};
pub use transition::{Falloff, Transition};
pub use transport::{PlaybackMode, PlaybackRange, TransportAction, frame_field, playback_range};
pub use waveform::{clip_waveform, waveform};

#[derive(Clone, Debug, PartialEq)]
pub struct Sequence {
    duration: u32,
    locked: Vec<bool>,
    takes: Vec<Take>,
    index: Arc<HashMap<u64, usize>>,
    links: Vec<Link>,
}
const TRIM_HANDLE: f32 = 6.;
const MAX_TRIM_FRACTION: f32 = 1. / 3.;

fn trim_width(width: f32) -> f32 {
    TRIM_HANDLE.min(width * MAX_TRIM_FRACTION)
}

/// Position and seek values are fractions of the visible time range.
pub fn ruler(
    id: impl Into<ElementId>,
    position: f32,
    divisions: usize,
    format: impl Fn(usize) -> String,
    seek: impl Fn(f32, Phase, &mut App) + 'static,
) -> Div {
    time_scale(divisions, format).child(gesture::seek(
        id,
        position,
        CursorStyle::ResizeLeftRight,
        seek,
    ))
}

pub fn time_scale(divisions: usize, format: impl Fn(usize) -> String) -> Div {
    let divisions = divisions.clamp(1, 256);
    let labels: Vec<_> = (0..divisions).map(format).collect();
    div()
        .relative()
        .w_full()
        .h(px(HEIGHT))
        .flex_none()
        .bg(rgb(FIELD))
        .child(crate::layout::fitted(move |bounds| {
            let width = f32::from(bounds.width);
            let step = width / divisions as f32;
            let widest = labels.iter().map(String::len).max().unwrap_or(0) as f32 * 8. + 14.;
            let stride = (widest / step.max(1.)).ceil().max(1.) as usize;
            div()
                .size_full()
                .relative()
                .overflow_hidden()
                .child(grid_lines(divisions, true))
                .children(
                    labels
                        .into_iter()
                        .enumerate()
                        .step_by(stride)
                        .map(|(i, text)| {
                            Theme::default()
                                .text(TextStyle::Caption, text)
                                .absolute()
                                .left(px((step * i as f32).round() + 5.))
                                .bottom(px(2.))
                                .text_color(rgb(DATA))
                                .whitespace_nowrap()
                        }),
                )
        }))
}

// Keep the ruler and lanes on the same pixel grid at fractional zoom.
fn grid_lines(divisions: usize, ruler: bool) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let step = f32::from(b.size.width) / divisions as f32;
            let count = if ruler { 4 } else { 1 };
            for i in 0..divisions * count {
                let x = (step * i as f32 / count as f32).round();
                let major = i % 4 == 0;
                let (height, color) = if ruler {
                    if major { (14., MUTED) } else { (4., RULE) }
                } else {
                    (f32::from(b.size.height), if major { RULE } else { CONTROL })
                };
                rect(w, b.origin + at(x, 0.), 1., height, color);
            }
        },
    )
    .absolute()
    .inset_0()
}

pub fn track(divisions: usize) -> Div {
    row()
        .relative()
        .flex_1()
        .w_full()
        .bg(rgb(SURFACE))
        .border_t_1()
        .border_color(rgb(LINE))
        .child(grid_lines(divisions.clamp(1, 1024), false))
}

pub fn clip(start: f32, length: f32, background: u32) -> Div {
    let start = start.clamp(0., 1.);
    div()
        .absolute()
        .top(px(2.))
        .bottom(px(2.))
        .left(relative(start))
        .w(relative(length.clamp(0., 1. - start)))
        .bg(rgb(background))
        .overflow_hidden()
}

const CLIP_CAPTION_HEIGHT: f32 = 18.;

/// A source preview below a solid caption. Selection highlights the perimeter
/// without displacing samples or changing the clip's track color.
pub fn clip_face(
    title: impl Into<gpui::SharedString>,
    color: u32,
    selected: bool,
    preview: impl IntoElement,
) -> Div {
    column()
        .relative()
        .size_full()
        .border_r_1()
        .border_color(rgb(CANVAS))
        .bg(rgb(SURFACE))
        .child(
            row()
                .flex_none()
                .w_full()
                .h(px(CLIP_CAPTION_HEIGHT))
                .px(px(8.))
                .bg(rgb(color))
                .text_color(rgb(CANVAS))
                .child(Theme::default().text(TextStyle::Label, title).truncate()),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .overflow_hidden()
                .bg(gpui::rgba(color << 8 | if selected { 115 } else { 82 }))
                .child(preview),
        )
        .when(selected, |face| {
            face.child(div().absolute().inset_0().border_2().border_color(rgb(INK)))
        })
}

pub fn playhead(position: f32) -> Div {
    div()
        .absolute()
        .left(relative(position.clamp(0., 1.)))
        .top_0()
        .bottom_0()
        .w(px(1.))
        .bg(rgb(INK))
        .child(
            canvas(
                |_, _, _| (),
                |b, _, w, _| {
                    for y in 0..11 {
                        let x = (10 - y).min(5) as f32;
                        rect(w, b.origin + at(-x, y as f32), x * 2. + 1., 1., INK);
                    }
                },
            )
            .size_full(),
        )
}
