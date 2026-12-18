use std::{
    num::NonZeroU32,
    time::{Duration, Instant},
};

use gpui::{Div, div, prelude::*, px, rgb};
use lightforest_ui::{
    forms::ChoiceStyle,
    gesture::Phase,
    theme::{Theme, column, label},
    timeline::{self, Unit},
};

use super::{Cx, DURATION, Desk, edit, update};

impl Desk {
    pub fn timeline(&self, t: Theme, cx: &Cx) -> Div {
        let mix = *self.history.value();
        let unit = if self.seconds {
            Unit::Seconds(NonZeroU32::new(24).expect("24 is nonzero"))
        } else {
            Unit::Frames
        };
        let playing = self.play.is_some();
        let seek = update(cx, move |desk, (x, phase): (f32, Phase)| {
            desk.frame = (x * DURATION as f32).round() as u32;
            desk.play = if playing && phase == Phase::Cancel {
                Instant::now().checked_sub(Duration::from_secs_f32(desk.frame as f32 / 24.))
            } else {
                None
            };
        });
        let voice = timeline::editable_clip(
            "voice",
            mix.clip,
            DURATION,
            1,
            mix.color.rgb(),
            timeline::clip_face(
                self.selected,
                mix.color.rgb(),
                false,
                timeline::waveform(mix.color.rgb(), move |x| {
                    let p = mix.clip.source().map_or(0, |s| s.offset) as f32
                        + x * mix.clip.duration() as f32;
                    mix.gain * (p * 0.74).sin() * (p * 0.17).sin()
                }),
            ),
            edit(cx, |m, v| m.clip = v),
        );

        let transport = t
            .toolbar()
            .px(px(6.))
            .child(
                t.play_button("play", self.play.is_some())
                    .on_click(cx.listener(|d, _, _, cx| {
                        if d.play.take().is_none() {
                            d.play = Instant::now()
                                .checked_sub(Duration::from_secs_f32(d.frame as f32 / 24.));
                        }
                        cx.notify()
                    })),
            )
            .child(label(unit.format(self.frame)).flex_1())
            .child(
                label(format!(
                    "In   {}       Out   {}",
                    unit.format(mix.clip.start()),
                    unit.format(mix.clip.end())
                ))
                .text_color(rgb(t.muted)),
            )
            .child(div().flex_1())
            .child(
                t.choices(
                    "units",
                    ChoiceStyle::Segments,
                    [(false, "Frames"), (true, "Seconds")],
                    &self.seconds,
                    update(cx, |d, v| d.seconds = v),
                )
                .w(px(154.)),
            );
        let keys = [0usize, 1, 2, 3].map(|i| (i, mix.keys[i]));
        let key_change = edit(cx, |m, (i, key): (usize, timeline::Key)| {
            let start = if i == 0 { 0 } else { m.keys[i - 1].time + 1 };
            let end = m.keys.get(i + 1).map_or(DURATION, |k| k.time - 1);
            m.keys[i] = timeline::Key {
                time: key.time.clamp(start, end),
                value: key.value,
            };
        });
        let lanes = column()
            .flex_1()
            .relative()
            .child(timeline::ruler(
                "ruler",
                self.frame as f32 / DURATION as f32,
                8,
                move |i| unit.format(i as u32 * 24),
                move |fraction, phase, cx| seek((fraction, phase), cx),
            ))
            .child(timeline::track(8).child(voice))
            .child(timeline::track(8).child(timeline::key_lane(
                &keys,
                DURATION,
                0xadbfdd,
                move |id, key, phase, cx| key_change((id, key), phase, cx),
            )))
            .child(timeline::playhead(self.frame as f32 / DURATION as f32));
        t.surface().child(lanes).child(transport)
    }
}
