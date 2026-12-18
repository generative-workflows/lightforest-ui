use super::*;
use crate::{
    forms::ChoiceStyle,
    number::{NumberField, Range},
};
use gpui::{Bounds, Stateful, size};
use std::{num::NonZeroU32, rc::Rc};

/// In is inclusive. Out is the first frame beyond playback.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaybackRange {
    start: u32,
    end: u32,
    duration: u32,
}
impl PlaybackRange {
    pub fn new(start: u32, end: u32, duration: u32) -> Option<Self> {
        (start < end && end <= duration).then_some(Self {
            start,
            end,
            duration,
        })
    }
    pub fn start(self) -> u32 {
        self.start
    }
    pub fn end(self) -> u32 {
        self.end
    }
    pub fn shift_edge(self, start: bool, delta: i64) -> Self {
        let shift = |v: u32| i64::from(v).saturating_add(delta);
        if start {
            Self {
                start: shift(self.start).clamp(0, (self.end - 1).into()) as u32,
                ..self
            }
        } else {
            Self {
                end: shift(self.end).clamp((self.start + 1).into(), self.duration.into()) as u32,
                ..self
            }
        }
    }
}
pub fn playback_range(
    id: impl Into<ElementId>,
    range: PlaybackRange,
    change: impl Fn(PlaybackRange, Phase, &mut App) + 'static,
) -> Div {
    let id = id.into();
    let send = Rc::new(change);
    let duration = range.duration as f32;
    let left = range.start as f32 / duration;
    let right = range.end as f32 / duration;
    let mid = (left + right) * 0.5;
    row()
        .w_full()
        .h(px(12.))
        .relative()
        .bg(rgb(SURFACE))
        .child(
            div()
                .absolute()
                .left(relative(left))
                .w(relative(right - left))
                .h_full()
                .bg(rgb(CONTROL))
                .border_t_1()
                .border_color(rgb(MUTED)),
        )
        .children(
            [(true, left, "start"), (false, right, "end")].map(|(start, x, key)| {
                let send = send.clone();
                div()
                    .absolute()
                    .inset_0()
                    .child(
                        div()
                            .absolute()
                            .top(px(1.))
                            .bottom(px(1.))
                            .left(relative(x))
                            .ml(px(if start { 0. } else { -6. }))
                            .w(px(6.))
                            .border_t_1()
                            .border_b_1()
                            .when(start, |b| b.border_l_1())
                            .when(!start, |b| b.border_r_1())
                            .border_color(rgb(INK)),
                    )
                    .child(gesture::drag_region(
                        (id.clone(), key),
                        range,
                        CursorStyle::ResizeLeftRight,
                        move |b| {
                            let width = f32::from(b.size.width);
                            let a = if start { 0. } else { mid * width }.max(x * width - 9.);
                            let z = if start { mid * width } else { width }.min(x * width + 9.);
                            Bounds::new(
                                b.origin + at(a, 0.),
                                size(px((z - a).max(0.)), b.size.height),
                            )
                        },
                        move |d, _, cx| {
                            let dt = (f32::from(d.delta.x) * duration
                                / f32::from(d.bounds.size.width).max(1.))
                            .round() as i64;
                            send(d.initial.shift_edge(start, dt), d.phase, cx)
                        },
                    ))
            }),
        )
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum PlaybackMode {
    Once,
    Loop,
}
#[derive(Clone, Copy)]
pub enum TransportAction {
    First,
    Previous,
    Toggle,
    Next,
    Last,
}

pub fn frame_field(
    id: impl Into<ElementId>,
    frame: u32,
    last: NonZeroU32,
    change: impl Fn(u32, Phase, &mut App) + 'static,
) -> NumberField {
    NumberField::new(
        id,
        Range::new(0., last.get() as f32, 1.).expect("positive frame limit"),
        frame.min(last.get()) as f32,
        0.,
        move |v, p, cx| change((v.round() as u32).min(last.get()), p, cx),
    )
}
impl Theme {
    pub fn timecode(self, unit: Unit, frame: u32) -> Div {
        row()
            .flex_none()
            .justify_center()
            .min_w(px(self.height * 3.75))
            .h(px(self.height))
            .bg(rgb(self.canvas))
            .child(
                self.text(TextStyle::Mono, unit.timecode(frame))
                    .text_size(px(self.height * 14. / HEIGHT))
                    .whitespace_nowrap(),
            )
    }
    pub fn in_out_readout(self, unit: Unit, range: PlaybackRange) -> Div {
        row()
            .gap(px(self.gap * 2.5))
            .children(
                [("In", range.start), ("Out", range.end)].map(|(key, tick)| {
                    self.row()
                        .child(
                            self.text(TextStyle::Control, key)
                                .text_color(rgb(self.muted)),
                        )
                        .child(
                            self.text(TextStyle::Mono, unit.format(tick))
                                .whitespace_nowrap(),
                        )
                }),
            )
    }
    pub fn playback_mode(
        self,
        id: impl Into<ElementId>,
        mode: PlaybackMode,
        choose: impl Fn(PlaybackMode, &mut App) + 'static,
    ) -> Stateful<Div> {
        self.choices(
            id,
            ChoiceStyle::Segments,
            [(PlaybackMode::Loop, "Loop"), (PlaybackMode::Once, "Once")],
            &mode,
            choose,
        )
        .w(px(102.))
    }
    pub fn ruler_units(
        self,
        id: impl Into<ElementId>,
        unit: Unit,
        rate: NonZeroU32,
        choose: impl Fn(Unit, &mut App) + 'static,
    ) -> Stateful<Div> {
        self.choices(
            id,
            ChoiceStyle::Segments,
            [(Unit::Seconds(rate), "Seconds"), (Unit::Frames, "Frames")],
            &unit,
            choose,
        )
        .w(px(148.))
    }
    pub fn playback_controls(
        self,
        id: impl Into<ElementId>,
        playing: bool,
        send: impl Fn(TransportAction, &mut App) + 'static,
    ) -> Stateful<Div> {
        use TransportAction::*;
        let send = Rc::new(send);
        self.row().id(id).children(
            [
                (First, "skip-back"),
                (Previous, "minus"),
                (Toggle, if playing { "pause" } else { "play" }),
                (Next, "plus"),
                (Last, "skip-forward"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (action, name))| {
                let send = send.clone();
                self.button(i)
                    .p_0()
                    .size(px(self.height))
                    .rounded(self.control_corner())
                    .flex_none()
                    .when(matches!(action, Toggle), |el| {
                        el.border_1()
                            .border_color(rgb(self.border))
                            .bg(rgb(self.surface))
                    })
                    .child(self.icon(glyph(name).unwrap_or_default()))
                    .on_click(move |_, _, cx| send(action, cx))
            }),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timecode_and_ruler_labels_have_distinct_scales() {
        let unit = Unit::Seconds(NonZeroU32::new(30).unwrap());
        assert_eq!(unit.timecode(105), "00:00:03:15");
        assert_eq!(unit.format(105), "3:15");
        assert_eq!(unit.timecode(30 * 3661), "01:01:01:00");
        assert_eq!(
            Unit::Seconds(NonZeroU32::new(120).unwrap()).timecode(121),
            "00:00:01:001"
        );
        assert_eq!(Unit::Frames.timecode(105), "105");
    }
    #[test]
    fn range_never_crosses() {
        let r = PlaybackRange::new(2, 6, 10).unwrap();
        assert_eq!(r.shift_edge(true, i64::MAX).start, 5);
        assert_eq!(r.shift_edge(false, i64::MIN).end, 3);
        assert!(PlaybackRange::new(2, 2, 10).is_none())
    }
}
