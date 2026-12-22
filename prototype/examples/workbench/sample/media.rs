use super::{Cx, Sample, amount, center};
use crate::stories::Piece::*;
use gpui::{Div, Window, prelude::*, px};
use lightforest_ui::{
    gesture::{self, Modifier, Phase},
    layout::fitted,
    media::{self, Camera, Comparison, Playback, Status},
    theme::{IMAGE, Theme, column, label, row},
};
use std::time::{Duration, Instant};

const LENGTH: f32 = 6.;

// Same audio output as Studio.
const PEAKS: [u8; 48] = [
    149, 89, 117, 122, 129, 110, 201, 149, 143, 153, 153, 120, 228, 175, 146, 168, 108, 170, 245,
    178, 139, 181, 178, 164, 255, 141, 175, 86, 50, 41, 69, 173, 167, 168, 166, 124, 226, 169, 137,
    151, 93, 143, 197, 132, 103, 124, 115, 105,
];

impl Sample {
    pub fn media(&mut self, t: Theme, w: &mut Window, cx: &Cx) -> Div {
        let playing = self.playing.is_some();
        let x = if let Some(start) = self.playing {
            w.request_animation_frame();
            (start.elapsed().as_secs_f32() / LENGTH).fract()
        } else {
            self.history.value().amount
        };
        let owner = cx.weak_entity();
        let playback = move |action, cx: &mut gpui::App| {
            let _ = owner.update(cx, |s, cx| {
                match action {
                    Playback::Toggle if !playing => {
                        s.playing = Instant::now().checked_sub(Duration::from_secs_f32(x * LENGTH))
                    }
                    Playback::Toggle => {
                        s.playing = None;
                        s.history.edit(Phase::Commit, |v| v.amount = x);
                    }
                    Playback::Seek { fraction, phase } => {
                        if s.playing.take().is_some() {
                            s.history.edit(Phase::Commit, |v| v.amount = x);
                        }
                        s.history.edit(phase, |v| v.amount = fraction);
                    }
                }
                cx.notify();
            });
        };
        let image = || self.movie.image(x);
        let frame = || {
            column()
                .w_full()
                .max_w(px(440.))
                .h(px(248.))
                .overflow_hidden()
        };
        match self.piece {
            MediaPreview => {
                let status = [
                    Status::Ready,
                    Status::Empty("No output"),
                    Status::Loading("Loading"),
                    Status::Error("Unavailable"),
                ][self.selected];
                center()
                    .child(frame().child(media::viewer(status, image)))
                    .child(self.modes(["Ready", "Empty", "Load", "Error"], t, cx))
            }
            Media => center()
                .child(frame().child(t.media(Status::Ready, image, label("Preview").p(px(6.)))))
                .child(self.slider(t, cx)),
            Expanded => {
                if self.enabled {
                    let close = super::update(cx, |s, ()| s.enabled = false);
                    t.expanded("close", image(), move |cx| close((), cx))
                } else {
                    center()
                        .child(gpui::div().w(px(140.)).h(px(76.)).child(image()))
                        .child(t.button("open").child("Expand").on_click(cx.listener(
                            |s, _, _, cx| {
                                s.enabled = true;
                                cx.notify()
                            },
                        )))
                }
            }
            Choice => center().children(self.tree.channels().iter().map(|&id| {
                let choose = super::update(cx, |s, i| s.selected = i);
                t.media_choice(
                    ("point", id),
                    format!("Point {id}"),
                    self.selected == id,
                    move |cx| choose(id, cx),
                    t.button(("remove", id)).child("×").on_click(cx.listener(
                        move |s, _, _, cx| {
                            s.tree.remove_channel(id);
                            cx.notify()
                        },
                    )),
                )
            })),
            Placer => {
                let change = super::edit(cx, |v, [a, b]: [f32; 2]| v.point = (a, b));
                let (a, b) = self.history.value().point;
                let picture = image();
                center()
                    .child(frame().child(fitted(move |size| {
                        let stage = media::Stage::new(
                            [size.width.into(), size.height.into()],
                            [800., 450.],
                        );
                        let marker = lightforest_ui::node::marker("1", IMAGE, 1.)
                            .absolute()
                            .left(gpui::relative(a))
                            .top(gpui::relative(b))
                            .mt(px(-12.))
                            .ml(px(-12.));
                        stage.placer(
                            "point",
                            Camera::FIT,
                            gpui::div()
                                .size_full()
                                .relative()
                                .child(picture)
                                .child(marker),
                            change,
                        )
                    })))
                    .child(label(format!("x {a:.3}   y {b:.3}")))
            }
            Stage | StageGrip => {
                let grip = self.piece == StageGrip;
                let camera = if grip && self.camera == Camera::FIT {
                    Camera {
                        scale: 3.,
                        ..Camera::FIT
                    }
                } else {
                    self.camera
                };
                let set = super::update(cx, |s, v| s.camera = v);
                let picture = image();
                let focus = self.focus.clone();
                let view = frame()
                    .track_focus(&focus)
                    .on_mouse_down(gpui::MouseButton::Left, move |_, w, cx| w.focus(&focus, cx))
                    .on_key_down(cx.listener(|s, e: &gpui::KeyDownEvent, _, cx| {
                        match e.keystroke.key.as_str() {
                            "0" => s.camera = Camera::FIT,
                            "+" | "=" => s.camera.scale *= 1.25,
                            "-" => s.camera.scale = (s.camera.scale / 1.25).max(1.),
                            _ => return,
                        }
                        cx.notify();
                        cx.stop_propagation()
                    }))
                    .child(fitted(move |size| {
                        let stage = media::Stage::new(
                            [size.width.into(), size.height.into()],
                            [800., 450.],
                        );
                        let c = camera.hold(stage);
                        let change = move |v, _, cx: &mut gpui::App| set(v, cx);
                        if grip {
                            stage.show(c, picture).child(stage.grip("grip", c, change))
                        } else {
                            stage.interactive("stage", c, picture, change)
                        }
                    }));
                center().child(view).child(
                    t.button("fit")
                        .child(if grip { "Recenter" } else { "Fit" })
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.camera = Camera::FIT;
                            cx.notify()
                        })),
                )
            }
            PlayButton => center()
                .child(
                    t.play_button("play", playing)
                        .on_click(move |_, _, cx| playback(Playback::Toggle, cx)),
                )
                .child(t.clock(x * LENGTH)),
            MuteButton => center()
                .child(
                    t.mute_button("mute", self.muted)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.muted = !s.muted;
                            cx.notify()
                        })),
                )
                .child(label(if self.muted { "Muted" } else { "Sound on" })),
            VideoPlayer => {
                let player = media::Player {
                    style: if self.selected == 0 {
                        media::PlayerStyle::Center
                    } else {
                        media::PlayerStyle::Rail
                    },
                    playing,
                    muted: self.muted,
                    duration: LENGTH,
                    position: x * LENGTH,
                };
                let mute = super::update(cx, |s, v| s.muted = v);
                let rail = if player.style == media::PlayerStyle::Rail {
                    media::RAIL_HEIGHT
                } else {
                    0.
                };
                let view = player.render("movie", t, image(), move |e, cx| match e {
                    media::PlayerEvent::Mute(v) => mute(v, cx),
                    media::PlayerEvent::Playback(e) => playback(e, cx),
                });
                center()
                    .child(frame().child(media::fit_picture([448., 252.], rail, view)))
                    .child(self.modes(["Center", "Rail"], t, cx))
            }
            MediaCompare => {
                let (mode, width) = if self.selected == 0 {
                    (Comparison::Wipe, 800.)
                } else {
                    (Comparison::Split, 1600.)
                };
                let view = media::compare(
                    "compare",
                    mode,
                    x,
                    self.movie.image(0.),
                    self.movie.alternate(),
                    amount(cx),
                )
                .child(media::comparison_labels("Dawn", "Dusk"));
                center()
                    .child(frame().child(media::fit_picture([width, 450.], 0., view)))
                    .child(self.modes(["Wipe", "Split"], t, cx))
            }
            MediaTransport => center().child(
                column()
                    .w_full()
                    .max_w(px(440.))
                    .child(frame().child(image()))
                    .child(media::transport(
                        "transport",
                        playing,
                        x * LENGTH,
                        LENGTH,
                        playback,
                    )),
            ),
            MediaPlayhead => center()
                .child(row().w_full().child(media::seek_bar("seek", x, playback)))
                .child(label(media::clock(x * 90.))),
            Clock => center().child(t.clock(x * 180.)).child(self.slider(t, cx)),
            Waveform => {
                let set = super::update(cx, |s, t| s.interval = t);
                let recording = column()
                    .size_full()
                    .relative()
                    .child(media::waveform(PEAKS, x, 2., media::WAVE_COLORS))
                    .child(gesture::seek(
                        "wave",
                        x,
                        gpui::CursorStyle::PointingHand,
                        amount(cx),
                    ));
                let strip = self.interval.show(recording).child(self.interval.controls(
                    "time",
                    Some(Modifier::Alt),
                    move |v, _, cx| set(v, cx),
                ));
                center()
                    .child(frame().child(strip))
                    .child(self.slider(t, cx))
            }
            _ => unreachable!("only media examples dispatch here"),
        }
    }
}
