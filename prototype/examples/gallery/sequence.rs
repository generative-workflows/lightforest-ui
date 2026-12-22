use std::time::Instant;

use super::history::Editor;
use gpui::{Context, Entity, Window, prelude::*, px, rgb};
use lightforest_ui::{theme::*, timeline::*};

pub struct Sequence {
    patch: Entity<Editor>,
    position: f32,
    started: Option<Instant>,
}

impl Sequence {
    pub fn new(patch: Entity<Editor>, cx: &mut Context<Self>) -> Self {
        cx.observe(&patch, |_, _, cx| cx.notify()).detach();
        Self {
            patch,
            position: 0.3125,
            started: None,
        }
    }
}

const SECONDS: usize = 8;
const FPS: usize = 24;

impl Render for Sequence {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(time) = self.started {
            let now = Instant::now();
            self.position = (self.position + (now - time).as_secs_f32() / SECONDS as f32) % 1.;
            self.started = Some(now);
            w.request_animation_frame();
        }
        let playing = self.started.is_some();
        let frame = (self.position * (SECONDS * FPS) as f32) as usize;
        let transport = row()
            .h(px(32.))
            .bg(rgb(FIELD))
            .child(
                Theme::default()
                    .play_button("play", playing)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.started = if this.started.is_none() {
                            Some(Instant::now())
                        } else {
                            None
                        };
                        cx.notify();
                    })),
            )
            .child(label(format!("00:{:02}:{:02}", frame / FPS, frame % FPS)));
        let sequence = cx.entity();
        let headers = column()
            .w(px(132.))
            .h_full()
            .border_r_1()
            .border_color(rgb(RULE))
            .child(transport)
            .children(["Oscillator", "Waveshaper"].map(|title| {
                row()
                    .pl(px(15.))
                    .flex_1()
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .child(label(title))
            }));
        let patch = self.patch.read(cx).value();
        let lane = |processed: bool| {
            let (bg, color) = if processed {
                (0x303926, BRAND)
            } else {
                (0x183736, IMAGE)
            };
            track(SECONDS * 4).children(
                [(0., 0.239), (0.25, 0.365), (0.625, 0.12), (0.75, 0.25)].map(|(start, length)| {
                    clip(start, length, bg).child(clip_face(
                        if processed {
                            "Waveshaper"
                        } else {
                            "Oscillator"
                        },
                        color,
                        false,
                        waveform(color, move |x| {
                            let envelope = ((1. - x) * 1.4).min(1.) * (x * 18.).min(1.);
                            let t = start + x * length;
                            patch.signal(t * 0.12, processed) * envelope
                        }),
                    ))
                }),
            )
        };
        row().size_full().child(headers).child(
            column()
                .relative()
                .h_full()
                .flex_1()
                .child(ruler(
                    "seek",
                    self.position,
                    SECONDS,
                    |i| format!("0:{i:02}"),
                    move |x, _, cx| {
                        sequence.update(cx, |this, cx| {
                            this.position = x;
                            cx.notify();
                        });
                    },
                ))
                .child(lane(false))
                .child(lane(true))
                .child(playhead(self.position)),
        )
    }
}
