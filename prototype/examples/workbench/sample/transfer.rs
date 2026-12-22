//! A single library of host-owned assets. Each destination interprets a key locally.
use super::{Cx, Sample, amount, update};
use crate::stories::Piece;
use gpui::{Div, div, prelude::*, px, relative, rgb};
use lightforest_ui::{
    media::{self, Comparison},
    theme::{TextStyle, Theme, column, row},
    timeline::{self, TimeWindow},
    transfer::{DragSource, DropTarget},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shot {
    Dawn,
    Dusk,
    Orbit,
}

impl Shot {
    fn name(self) -> &'static str {
        match self {
            Self::Dawn => "Dawn",
            Self::Dusk => "Dusk",
            Self::Orbit => "Orbit",
        }
    }
    fn color(self) -> u32 {
        match self {
            Self::Dawn => 0xe8b48b,
            Self::Dusk => 0xaba9df,
            Self::Orbit => 0x87c9d4,
        }
    }
}

pub struct Board {
    viewers: [Shot; 2],
    // Hold each still until the next cue.
    cues: [Option<Shot>; 12],
}

#[cfg(all(test, feature = "capture"))]
impl Board {
    pub fn status(&self) -> String {
        let [a, b] = self.viewers;
        format!(
            "{} {} {}",
            a.name(),
            b.name(),
            self.cues[4].map(Shot::name).unwrap_or("-")
        )
    }
}

impl Default for Board {
    fn default() -> Self {
        let mut cues = [None; 12];
        cues[0] = Some(Shot::Dawn);
        cues[7] = Some(Shot::Orbit);
        Self {
            viewers: [Shot::Dawn, Shot::Dusk],
            cues,
        }
    }
}

impl Sample {
    fn library(&self, t: Theme, cx: &Cx) -> Div {
        column()
            .w(px(124.))
            .h_full()
            .flex_none()
            .gap(px(3.))
            .p(px(6.))
            .bg(rgb(t.surface))
            .child(t.text(TextStyle::Label, "Library").px(px(6.)).py(px(4.)))
            .children([Shot::Dawn, Shot::Dusk, Shot::Orbit].map(|shot| {
                let movie = self.movie.clone();
                let tile = column()
                    .id(shot.name())
                    .flex_1()
                    .min_h_0()
                    .p(px(4.))
                    .gap(px(3.))
                    .hover(|s| s.bg(rgb(t.hover)))
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.board.viewers[0] = shot;
                        cx.notify()
                    }))
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .overflow_hidden()
                            .child(self.movie.still(shot as usize)),
                    )
                    .child(t.text(TextStyle::Control, shot.name()));
                DragSource::new(shot, shot.name())
                    .thumbnail(move || movie.still(shot as usize))
                    .attach(tile)
            }))
    }

    fn monitor(&self, t: Theme, cx: &Cx) -> Div {
        let [a, b] = self.board.viewers;
        let target = |side: usize| {
            let set = update(cx, move |s, shot| s.board.viewers[side] = shot);
            DropTarget::new(move |shot: &Shot, _, cx| set(*shot, cx))
        };
        let frame = div()
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .w_full();
        if self.piece == Piece::DragSource {
            return target(0).attach(
                frame
                    .child(self.movie.still(a as usize))
                    .child(t.text_overlay(a.name())),
            );
        }
        let split = self.history.value().amount;
        let picture = media::compare(
            "wipe",
            Comparison::Wipe,
            split,
            self.movie.still(a as usize),
            self.movie.still(b as usize),
            amount(cx),
        );
        let side = |origin, width| {
            div()
                .absolute()
                .top_0()
                .left(relative(origin))
                .w(relative(width))
                .h_full()
        };
        frame
            .child(picture)
            .child(media::comparison_labels(a.name(), b.name()))
            .child(target(0).attach(side(0., split)))
            .child(target(1).attach(side(split, 1. - split)))
    }

    fn strip(&self, cx: &Cx) -> Div {
        let view = TimeWindow::new(12, 0..12);
        let place = update(cx, |s, (i, shot): (usize, Shot)| {
            s.board.cues[i] = Some(shot)
        });
        let target =
            view.drop_target(move |shot: &Shot, tick, cx| place((tick as usize, *shot), cx));
        let cues = &self.board.cues;
        let clips = cues.iter().enumerate().filter_map(|(i, shot)| {
            let shot = (*shot)?;
            let length = cues[i + 1..]
                .iter()
                .position(Option::is_some)
                .map_or(12 - i, |n| n + 1);
            Some(
                timeline::clip(view.fraction(i as u32), length as f32 / 12., shot.color()).child(
                    timeline::clip_face(
                        shot.name(),
                        shot.color(),
                        false,
                        self.movie.still(shot as usize),
                    ),
                ),
            )
        });
        column()
            .w_full()
            .h(px(96.))
            .flex_none()
            .child(timeline::time_scale(12, |i| format!("{i}s")))
            .child(
                target
                    .attach(timeline::track(24).child(div().absolute().inset_0().children(clips))),
            )
    }

    pub fn transfers(&self, t: Theme, cx: &Cx) -> Div {
        row()
            .size_full()
            .bg(rgb(t.canvas))
            .gap(px(3.))
            .child(self.library(t, cx))
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap(px(3.))
                    .child(self.monitor(t, cx))
                    .child(self.strip(cx)),
            )
    }
}
