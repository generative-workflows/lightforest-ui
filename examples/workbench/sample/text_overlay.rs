//! A market chart and a still viewer with a local Run action.
use super::{Cx, Sample};
use gpui::{Anchor, Div, div, prelude::*, relative, rgb};
use lightforest_ui::{
    plot::{self, Scale, Series},
    theme::{IMAGE, Theme},
};

const DAYS: [(f32, f32); 20] = [
    (71.08, 1.6),
    (72.26, 2.8),
    (71.93, 2.1),
    (72.50, 2.3),
    (73.88, 3.1),
    (73.32, 0.8),
    (73.58, 1.2),
    (72.45, 1.5),
    (72.13, 1.9),
    (72.91, 2.7),
    (72.69, 2.3),
    (74.03, 3.3),
    (74.81, 2.2),
    (74.38, 1.8),
    (73.41, 2.2),
    (73.98, 1.4),
    (75.16, 3.4),
    (74.91, 2.6),
    (75.29, 2.5),
    (76.27, 3.8),
];

pub fn daily_chart(ui: Theme) -> Div {
    let x = |i: usize| (i as f32 + 0.5) / DAYS.len() as f32;
    let price = Scale { min: 68., max: 80. };
    let line = Series {
        color: ui.accent,
        points: DAYS
            .iter()
            .enumerate()
            .map(|(i, &(close, _))| [x(i), close])
            .collect(),
    };
    let volume = plot::spectrum(DAYS.map(|(_, v)| v), Scale { min: 0., max: 4. }, IMAGE);
    let title = ui
        .text_overlay("Daily close")
        .description("Simulated · 20 days");
    let overlay = title.inspect("session", move |text, p| {
        let Some(i) = p.bin(DAYS.len()) else {
            return text;
        };
        let (close, volume) = DAYS[i];
        text.description(format!("Day {:02}", i + 1))
            .stat("Close", format!("{close:.2}"), ui.accent)
            .stat("Volume", format!("{volume:.1}M"), IMAGE)
            .guide(x(i))
            .marker([x(i), 1. - price.normalize(close)], ui.accent)
    });
    plot::plot_2d(vec![line], [Scale::UNIT, price])
        .relative()
        .bg(rgb(ui.canvas))
        .child(
            volume
                .absolute()
                .left_0()
                .bottom_0()
                .opacity(0.52)
                .h(relative(0.18)),
        )
        .child(overlay)
}

impl Sample {
    pub fn run_overlay(&self, ui: Theme, cx: &Cx) -> Div {
        let shot = self.count % 2;
        let run = ui.run_overlay(
            "render",
            cx.listener(|s: &mut Self, _, _, cx| {
                s.count += 1;
                cx.notify();
            }),
        );
        let position = ui.text_overlay("Position").at(Anchor::BottomLeft).inspect(
            "position",
            move |text, p| {
                text.stat("X", format!("{:.0}%", p.x * 100.), ui.accent)
                    .stat("Y", format!("{:.0}%", p.y * 100.), IMAGE)
            },
        );
        let name = ui
            .text_overlay(["Dawn.png", "Dusk.png"][shot])
            .description("800 × 450");
        let overlays = ui
            .overlays()
            .child(ui.text_overlay("Light study"))
            .child(run)
            .child(position)
            .child(name.at(Anchor::BottomLeft).priority(10))
            .child(
                ui.text_overlay(format!("Take {:02}", self.count + 1))
                    .at(Anchor::BottomRight),
            );
        div()
            .relative()
            .size_full()
            .child(self.movie.still(shot))
            .child(overlays)
    }
}
