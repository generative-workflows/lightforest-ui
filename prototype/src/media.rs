//! Controlled media surfaces. The host owns its clock, samples and decoder.

mod compare;
mod panels;
mod player;
mod stage;

use crate::{
    gesture::{Phase, seek},
    paint::{at, rect},
    theme::*,
};
use gpui::{App, CursorStyle, Div, ElementId, canvas, div, prelude::*, px, relative, rgb};

pub use compare::{Camera, Comparison, Stage, compare, comparison_labels};
pub use player::{Player, PlayerEvent, PlayerStyle};

pub const RAIL_HEIGHT: f32 = 36.;

/// Fit both the picture and its controls in a bounded panel. Reserve space for
/// a rail below the picture, or pass zero for overlays and stills.
pub fn fit_picture(natural: [f32; 2], rail: f32, content: impl IntoElement) -> Div {
    let content = content.into_any_element();
    crate::layout::fitted(move |bounds| {
        let height = f32::from(bounds.height);
        let rail = rail.clamp(0., height.max(0.));
        let stage = Stage::new([bounds.width.into(), height - rail], natural);
        let [w, h] = stage.fitted;
        row().size_full().justify_center().child(
            column()
                .w(px(w))
                .h(px(h + rail))
                .overflow_hidden()
                .child(content),
        )
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Ready,
    Empty(&'static str),
    Loading(&'static str),
    Error(&'static str),
}

/// Avoid constructing or decoding the media until a frame is available.
pub fn viewer<E: IntoElement>(state: Status, content: impl FnOnce() -> E) -> gpui::AnyElement {
    if state == Status::Ready {
        return content().into_any_element();
    }
    crate::identity::mounted(move |_, cx| Theme::app(cx).viewer(state, || gpui::Empty))
        .into_any_element()
}

impl Theme {
    pub fn viewer<E: IntoElement>(
        self,
        state: Status,
        content: impl FnOnce() -> E,
    ) -> gpui::AnyElement {
        let (symbol, message, color) = match state {
            Status::Ready => return content().into_any_element(),
            Status::Empty(message) => ("M3 4h18v16H3z M3 16l5-5 4 4 3-3 6 6", message, self.muted),
            Status::Loading(message) => ("M19 6a9 9 0 1 1-7-3", message, self.foreground),
            Status::Error(message) => ("M12 3L2 20h20z M12 9v4 M12 16v.3", message, ERROR),
        };
        column()
            .size_full()
            .bg(rgb(self.canvas))
            .items_center()
            .justify_center()
            .gap(px(self.gap * 2.))
            .child(self.icon(symbol))
            .child(
                self.text(TextStyle::Control, message)
                    .text_color(rgb(color)),
            )
            .into_any_element()
    }
}

/// Studio's audio playhead and the center and edge colors of its bars.
pub const WAVE_COLORS: [u32; 2] = [0xc084fc, 0x7e22ce];

/// Draw centered bars from unsigned peak magnitudes and a full-height playhead.
/// Colors are [center, edge]. The playhead uses the center color.
pub fn waveform(
    peaks: impl AsRef<[u8]> + 'static,
    fraction: f32,
    width: f32,
    colors: [u32; 2],
) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let peaks = peaks.as_ref();
            let span = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let n = peaks.len().min(span.max(0.) as usize);
            if n == 0 {
                return;
            }
            let bar = width.clamp(0., span / n as f32);
            for i in 0..n {
                let samples = &peaks[i * peaks.len() / n..(i + 1) * peaks.len() / n];
                let peak = samples.iter().copied().max().unwrap_or_default();
                let level = f32::from(peak) / 255.;
                let half = (height * level).max(bar).min(height) * 0.5;
                let x = (span - bar) * i as f32 / n.saturating_sub(1).max(1) as f32;
                let alpha = ((0.6 + level * 0.25) * 255.).round() as u32;
                let [center, edge] = colors.map(|color| gpui::rgba(color << 8 | alpha));
                for (y, from, to) in [(-half, edge, center), (0., center, edge)] {
                    window.paint_quad(gpui::fill(
                        gpui::Bounds::new(
                            bounds.origin + at(x, height * 0.5 + y),
                            gpui::size(px(bar), px(half)),
                        ),
                        gpui::linear_gradient(
                            180.,
                            gpui::linear_color_stop(from, 0.),
                            gpui::linear_color_stop(to, 1.),
                        ),
                    ));
                }
            }
            let x = (span - bar) * fraction.clamp(0., 1.);
            rect(window, bounds.origin + at(x, 0.), bar, height, colors[0]);
        },
    )
    .size_full()
}

#[derive(Clone, Copy)]
pub enum Playback {
    Toggle,
    Seek { fraction: f32, phase: Phase },
}

pub fn seek_bar(
    id: impl Into<ElementId>,
    fraction: f32,
    update: impl Fn(Playback, &mut App) + 'static,
) -> Div {
    seek_line(id, fraction, false, update)
}

fn seek_line(
    id: impl Into<ElementId>,
    fraction: f32,
    bottom: bool,
    update: impl Fn(Playback, &mut App) + 'static,
) -> Div {
    let fraction = fraction.clamp(0., 1.);
    let tick = div()
        .w(px(2.))
        .h(px(if bottom { 8. } else { 12. }))
        .bg(rgb(INK));
    row()
        .relative()
        .when(bottom, |bar| bar.occlude().items_end().w_full().h(px(16.)))
        .when(!bottom, |bar| bar.flex_1().min_w_0().h(px(28.)))
        .child(
            div()
                .w_full()
                .h(px(2.))
                .bg(gpui::rgba(INK << 8 | 0x38))
                .child(div().w(relative(fraction)).h_full().bg(rgb(INK))),
        )
        .child(
            tick.absolute()
                .left(relative(fraction))
                .ml(px(-2. * fraction))
                .when(bottom, |d| d.bottom_0()),
        )
        .child(seek(
            id,
            fraction,
            CursorStyle::PointingHand,
            move |fraction, phase, cx| {
                update(Playback::Seek { fraction, phase }, cx);
            },
        ))
}

pub fn clock(seconds: f32) -> String {
    let t = seconds as u32;
    format!("{}:{:02}", t / 60, t % 60)
}

pub fn transport(
    id: impl Into<ElementId>,
    playing: bool,
    position: f32,
    duration: f32,
    update: impl Fn(Playback, &mut App) + Clone + 'static,
) -> impl IntoElement {
    rail(Theme::default(), playing, position, duration, update).id(id)
}

fn rail(
    t: Theme,
    playing: bool,
    position: f32,
    duration: f32,
    update: impl Fn(Playback, &mut App) + Clone + 'static,
) -> Div {
    let toggle = update.clone();
    row()
        .w_full()
        .flex_none()
        .h(px(RAIL_HEIGHT))
        .gap(px(8.))
        .child(
            t.play_button("play", playing)
                .on_click(move |_, _, cx| toggle(Playback::Toggle, cx)),
        )
        .child(t.clock(position))
        .child(seek_bar("seek", position / duration.max(0.001), update))
        .child(t.clock(duration).text_color(rgb(t.muted)))
}
