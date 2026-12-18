mod arrangement;

use super::{Cx, Sample, center, edit};
use crate::stories::Piece::*;
use gpui::{Div, prelude::*, px, rgb};
use lightforest_ui::{
    theme::{IMAGE, PINK, Theme, column, glyph, label, row},
    timeline::{self, Clip, Key, Lane, Unit},
};
use std::num::NonZeroU32;

pub use arrangement::Arrangement;

const END: u32 = 120;
const LANES: [(&str, u32); 6] = [
    ("Kick", 0xeeb36b),
    ("Hats", 0xefd484),
    ("Sub bass", 0x75cdb1),
    ("Keys", 0x81b6e4),
    ("Atmosphere", 0xbba5df),
    ("Locked", 0xe599ae),
];
fn audio_icon(t: Theme, color: u32) -> Div {
    row().opacity(0.65).child(
        Theme {
            foreground: color,
            ..t
        }
        .icon(glyph("waveform").unwrap_or_default()),
    )
}

// Each take stores one peak per 120 PCM samples, in 48 half-height steps.
fn peaks(sound: u64) -> &'static [f32] {
    use std::{collections::HashMap, sync::LazyLock};
    static TAKES: LazyLock<HashMap<&str, Vec<f32>>> = LazyLock::new(|| {
        include_str!("../assets/waveforms.txt")
            .lines()
            .map(|line| {
                let (name, data) = line.split_once(' ').expect("named gallery take");
                let values = data
                    .split_whitespace()
                    .map(|v| v.parse::<f32>().expect("gallery peak") / 48.)
                    .collect();
                (name, values)
            })
            .collect()
    });
    let name = match sound {
        0 => "Pulse-01-144",
        1 | 2 => "Pulse-01-160",
        3 => "Closed-hats-160",
        4 | 8 | 9 => "Bassline-A-160",
        5 => "Dub-chords-160",
        6 => "Room-tone-160",
        7 => "Theme-160",
        _ => return &[],
    };
    &TAKES[name]
}

fn audio_face(title: String, color: u32, selected: bool, clip: Clip, sound: u64) -> Div {
    timeline::clip_face(
        title,
        color,
        selected,
        column()
            .size_full()
            .opacity(0.7)
            .child(timeline::clip_waveform(clip, color, peaks(sound))),
    )
}
impl Sample {
    pub fn timeline(&self, t: Theme, w: &mut gpui::Window, cx: &Cx) -> Div {
        let v = *self.history.value();
        use super::update;
        use lightforest_ui::timeline::{PlaybackMode as Mode, TransportAction as Action};
        let rate = NonZeroU32::new(24).expect("positive frame rate");
        let looped = self.selected == 1;
        let mut x = v.amount;
        if let Some(start) = self.playing {
            let elapsed = start.elapsed().as_secs_f32() / 5.;
            x = if looped {
                elapsed.fract()
            } else {
                elapsed.min(1.)
            };
            if x < 1. {
                w.request_animation_frame()
            }
        }
        let running = self.playing.is_some() && x < 1.;
        let frame = (x * END as f32).round() as u32;
        let seconds = Unit::Seconds(rate);
        let unit = if matches!(self.piece, PlaybackMode | PlaybackControls) || self.selected == 1 {
            seconds
        } else {
            Unit::Frames
        };
        let seek = || {
            let set = update(cx, |s, (fraction, phase)| {
                s.playing = None;
                s.history.edit(phase, |v| v.amount = fraction);
            });
            move |value, phase, cx: &mut gpui::App| set((value, phase), cx)
        };
        let ruler = || timeline::ruler("ruler", x, 5, move |i| unit.format(i as u32 * 24), seek());
        let range = || {
            column()
                .w_full()
                .child(timeline::time_scale(5, |i| unit.format(i as u32 * 24)))
                .child(timeline::playback_range(
                    "range",
                    v.range,
                    edit(cx, |v, r| v.range = r),
                ))
        };
        let units = || {
            t.ruler_units(
                "units",
                unit,
                rate,
                update(cx, |s, u| s.selected = usize::from(u != Unit::Frames)),
            )
        };
        let field = || {
            let seek = seek();
            row()
                .gap(px(12.))
                .flex_none()
                .child(label("Frame").text_color(rgb(t.muted)))
                .child(
                    column().w(px(56.)).child(
                        timeline::frame_field(
                            "frame",
                            frame,
                            NonZeroU32::new(END).expect("positive duration"),
                            move |n, phase, cx| seek(n as f32 / END as f32, phase, cx),
                        )
                        .theme(t.scaled(0.875)),
                    ),
                )
        };
        let lane = || column().w_full().h(px(74.)).relative();
        let readout = || label(format!("Frame   {frame}")).text_color(rgb(t.muted));
        match self.piece {
            TimeScale => center()
                .child(timeline::time_scale(5, |i| unit.format(i as u32 * 24)))
                .child(units()),
            PlaybackRange => center()
                .child(range())
                .child(label(format!("{} frames", v.range.end() - v.range.start()))),
            InOutReadout => center()
                .child(range())
                .child(t.in_out_readout(unit, v.range))
                .child(units()),
            FrameField => center().child(field()).child(t.timecode(seconds, frame)),
            PlaybackControls | PlaybackMode => {
                let action = update(cx, move |s, action| {
                    let next = match action {
                        Action::First => 0,
                        Action::Last => END,
                        Action::Next => (frame + 1).min(END),
                        Action::Previous => frame.saturating_sub(1),
                        Action::Toggle if !running => {
                            let at = if frame == END { 0. } else { x * 5. };
                            s.playing = std::time::Instant::now()
                                .checked_sub(std::time::Duration::from_secs_f32(at));
                            return;
                        }
                        Action::Toggle => frame,
                    };
                    s.playing = None;
                    s.history.edit(lightforest_ui::gesture::Phase::Commit, |v| {
                        v.amount = next as f32 / END as f32
                    });
                });
                let controls = row()
                    .w_full()
                    .flex_wrap()
                    .justify_center()
                    .gap(px(4.))
                    .py(px(4.))
                    .child(t.timecode(seconds, frame))
                    .child(field())
                    .child(t.playback_controls("play", running, action))
                    .when(self.piece == PlaybackMode, |d| {
                        d.child(t.playback_mode(
                            "loop",
                            if looped { Mode::Loop } else { Mode::Once },
                            update(cx, move |s, m| {
                                s.selected = usize::from(m == Mode::Loop);
                                s.playing = None;
                                s.history
                                    .edit(lightforest_ui::gesture::Phase::Commit, |v| v.amount = x);
                            }),
                        ))
                    });
                center()
                    .gap_0()
                    .child(ruler().child(timeline::playhead(x)))
                    .child(controls)
            }
            TrackHeader => center().child(
                column().w_full().h(px(32.)).child(
                    t.track_heading(
                        "track",
                        "Kick",
                        self.enabled,
                        LANES[0].1,
                        audio_icon(t, LANES[0].1),
                        t.mute_button("mute", self.muted)
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.muted = !s.muted;
                                cx.stop_propagation();
                                cx.notify()
                            })),
                    )
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.enabled = !s.enabled;
                        cx.notify()
                    })),
                ),
            ),
            TrackTimeline => self.arrangement(t, cx),
            ClipFilmstrip => {
                let movie = self.movie.clone();
                let start = (x * 60.) as u32;
                let clip = Clip::new(0, END, None).expect("project range");
                center()
                    .child(column().w_full().h(px(48.)).child(timeline::clip_filmstrip(
                        clip,
                        start..start + 60,
                        88.,
                        move |at| movie.image(at as f32 / END as f32),
                    )))
                    .child(self.slider(t, cx))
            }
            TimelineRuler => center()
                .child(ruler().child(timeline::playhead(x)))
                .child(readout()),
            TimelinePlayhead => center()
                .child(
                    lane()
                        .child(ruler())
                        .child(timeline::track(20))
                        .child(timeline::playhead(x)),
                )
                .child(readout()),
            TrackLane => center()
                .child(lane().child(timeline::track([4, 8, 16][self.selected])))
                .child(self.modes(["4", "8", "16"], t, cx)),
            ClipBlock => {
                let c = v.clip;
                let block = timeline::editable_clip(
                    "edit",
                    c,
                    192,
                    3,
                    LANES[0].1,
                    audio_face("Pulse 01".into(), LANES[0].1, false, c, 0),
                    edit(cx, |v, c| v.clip = c),
                );
                center()
                    .px(px(9.))
                    .child(lane().child(timeline::track(32).child(block)))
                    .child(t.clip_fades("fades", c, edit(cx, |v, c| v.clip = c)))
                    .child(label(format!(
                        "In   {}     Out   {}     Source   {}",
                        c.start(),
                        c.end(),
                        c.source().map_or(0, |s| s.offset)
                    )))
            }
            KeyLane => {
                let keys = [(0usize, v.keys[0]), (1, v.keys[1]), (2, v.keys[2])];
                let change = edit(cx, |v, (i, k): (usize, Key)| {
                    let min = if i == 0 { 0 } else { v.keys[i - 1].time + 1 };
                    let max = v.keys.get(i + 1).map_or(END, |next| next.time - 1);
                    v.keys[i] = Key {
                        time: k.time.clamp(min, max),
                        ..k
                    };
                });
                center()
                    .child(
                        lane()
                            .h(px(58.))
                            .child(timeline::track(32).child(timeline::key_lane(
                                &keys,
                                END,
                                LANES[5].1,
                                move |i, k, phase, cx| change((i, k), phase, cx),
                            ))),
                    )
                    .child(label(format!(
                        "Keys     {}     {}     {}",
                        v.keys[0].time, v.keys[1].time, v.keys[2].time
                    )))
            }
            ClipWaveform => center()
                .px_0()
                .child(
                    lane().h(px(48.)).bg(rgb(t.canvas)).child(
                        column()
                            .size_full()
                            .opacity(0.65)
                            .child(timeline::clip_waveform(
                                Clip::new(0, 144, None).expect("full take"),
                                t.foreground,
                                peaks(0).iter().map(|p| x * p).collect::<Vec<_>>(),
                            )),
                    ),
                )
                .child(self.slider(t, cx)),
            Timecode => center()
                .child(t.timecode(seconds, frame))
                .child(self.slider(t, cx)),
            RulerUnits => center()
                .child(ruler().child(timeline::playhead(x)))
                .child(units()),
            ClipStack => {
                let a = v.clip;
                let b = Clip::new(52, 118, None)
                    .expect("52 is less than 118")
                    .edit(timeline::Edit::FadeIn, 25, END)
                    .edit(timeline::Edit::FadeOut, -15, END);
                let movie = self.movie.clone();
                let layers = Lane::new([("A", a), ("B", b)]);
                let visible = layers
                    .layers(frame)
                    .map(|(id, _, _)| *id)
                    .collect::<Vec<_>>();
                let track = |clip: Clip, color, name: &'static str| {
                    let frames = movie.clone();
                    let strip = timeline::clip_filmstrip(clip, 0..END, 58., move |time| {
                        if name == "Dawn" {
                            frames.image(time as f32 / END as f32)
                        } else {
                            frames.alternate()
                        }
                    });
                    timeline::track(20).child(
                        timeline::clip(
                            clip.start() as f32 / END as f32,
                            clip.duration() as f32 / END as f32,
                            color,
                        )
                        .child(timeline::clip_face(name, color, false, strip)),
                    )
                };
                center()
                    .child(
                        lane()
                            .h(px(144.))
                            .child(ruler())
                            .child(track(a, IMAGE, "Dawn"))
                            .child(track(b, PINK, "Dusk"))
                            .child(timeline::playhead(x)),
                    )
                    .child(column().w(px(192.)).h(px(108.)).child(timeline::clip_stack(
                        &layers,
                        frame,
                        move |&id, time| {
                            let x = time as f32 / END as f32;
                            if id == "B" {
                                movie.alternate()
                            } else {
                                movie.image(x)
                            }
                        },
                    )))
                    .child(label(format!("Active layers    {}", visible.join(" + "))))
            }
            _ => unreachable!("only timeline examples dispatch here"),
        }
    }
}
