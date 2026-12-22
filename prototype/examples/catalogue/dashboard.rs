use std::f32::consts::TAU;

use gpui::{App, Div, div, prelude::*, px, rgb};
use lightforest_ui::{
    forms::ChoiceStyle,
    layout::{
        Cached, Grid, GridError, Template,
        Track::{Fraction, Pixels},
    },
    mapping::{self, Interpolation},
    media::{self, Comparison},
    plot::{self, Orbit, Scale, Series},
    theme::{Theme, column, label, row},
};

use super::{Cx, Desk, Mix, edit, update};

#[derive(Clone, Copy, PartialEq, Hash)]
pub enum Display {
    Scope,
    Orbit,
    Compare,
}

fn tile(name: &'static str, child: impl IntoElement, t: Theme) -> Div {
    t.surface()
        .p(px(12.))
        .gap(px(10.))
        .child(label(name))
        .child(column().flex_1().child(child))
}

impl Desk {
    pub fn analysis(&self, t: Theme, cx: &Cx) -> Result<Div, GridError> {
        let mix = *self.history.value();
        let color = mix.color.rgb();
        let gain = if mix.enabled { mix.gain } else { 0. };
        let choices = t
            .choices(
                "display",
                ChoiceStyle::Segments,
                [
                    (Display::Scope, "Signal"),
                    (Display::Orbit, "Orbit"),
                    (Display::Compare, "Compare"),
                ],
                &self.mode,
                update(cx, |d, v| d.mode = v),
            )
            .w(px(264.));
        let mut header = t.toolbar().pb(px(10.)).child(choices).child(div().flex_1());
        if self.mode != Display::Compare {
            let change = edit(cx, |m, v| m.interpolation = v);
            header = header
                .child(label("Response").text_color(rgb(t.muted)))
                .child(t.select(
                    "interpolation",
                    [
                        (Interpolation::Smooth, "Smooth"),
                        (Interpolation::Linear, "Linear"),
                        (Interpolation::Constant, "Constant"),
                    ],
                    mix.interpolation,
                    move |mode, cx| change(mode, super::Phase::Commit, cx),
                ));
        }
        let signal = match self.mode {
            Display::Scope | Display::Orbit => self.chart.clone().into_any_element(),
            Display::Compare => {
                header = header.child(t.choices(
                    "comparison",
                    ChoiceStyle::Tabs,
                    [(Comparison::Wipe, "Wipe"), (Comparison::Split, "Split")],
                    &self.comparison,
                    update(cx, |d, v| d.comparison = v),
                ));
                media::compare(
                    "wipe",
                    self.comparison,
                    mix.wipe,
                    plot::scope(t.muted, wave).size_full(),
                    plot::scope(color, move |x| wave(x) * gain).size_full(),
                    edit(cx, |m, v| m.wipe = v),
                )
                .into_any_element()
            }
        };
        let levels = row()
            .gap(px(18.))
            .children(
                [("L", 1. - mix.pan), ("R", mix.pan)].map(|(name, fraction)| {
                    let value = gain * (fraction * 2.).sqrt();
                    row()
                        .flex_1()
                        .gap(px(8.))
                        .child(label(name).text_color(rgb(t.muted)))
                        .child(
                            plot::level(
                                value,
                                Some(value + 0.06),
                                Scale::UNIT,
                                color,
                                format!("{value:.2}"),
                            )
                            .flex_1(),
                        )
                }),
            );
        let primary = t
            .surface()
            .p(px(12.))
            .child(header)
            .child(column().flex_1().child(signal))
            .child(levels.pt(px(10.)));
        let curve = mapping::curve([(0., 0.), mix.point, (1., 1.)], mix.interpolation, color)
            .child(mapping::point_handle(
                "curve",
                mix.point,
                edit(cx, |m, (x, y): (f32, f32)| {
                    m.point = (x.clamp(0.01, 0.99), y)
                }),
            ));
        let grid = Template::new(&["scope scope", "response spectral", "meter meter"])?.tracks(
            &[Fraction(1.); 2],
            &[Fraction(3.), Fraction(2.), Pixels(4.)],
        )?;
        Grid::new(grid)
            .gap(6.)
            .cell("scope", primary)
            .cell("response", tile("Response", curve, t))
            .cell("spectral", tile("Spectrum", self.spectrum.clone(), t))
            .cell("meter", t.progress(gain))
            .build()
    }
}

fn wave(x: f32) -> f32 {
    (TAU * 3. * x).sin() * 0.75 + (TAU * 6. * x).sin() * 0.25
}

#[derive(Clone, Copy, PartialEq)]
struct Trace {
    mode: Display,
    color: u32,
    gain: f32,
    pan: f32,
}
impl Trace {
    fn new(mode: Display, mix: Mix) -> Self {
        Self {
            mode,
            color: mix.color.rgb(),
            gain: if mix.enabled { mix.gain } else { 0. },
            pan: if mode == Display::Orbit { mix.pan } else { 0. },
        }
    }
}

#[cfg(test)]
#[derive(Default, Clone, Copy, PartialEq)]
pub struct Builds {
    pub chart: usize,
    pub spectrum: usize,
}
#[cfg(test)]
impl gpui::Global for Builds {}

pub fn spectrum(initial: Mix, cx: &mut Cx) -> Cached {
    fn inputs(mix: &Mix) -> (f32, u32) {
        (if mix.enabled { mix.gain } else { 0. }, mix.color.rgb())
    }
    Cached::observe(
        cx,
        inputs(&initial),
        |d| inputs(d.history.value()),
        |&(gain, color), _cx| {
            #[cfg(test)]
            {
                _cx.default_global::<Builds>().spectrum += 1;
            }
            let bins: [f32; 56] = std::array::from_fn(|i| {
                let x = i as f32;
                gain * (0.32 + 0.68 * (x * 0.91).sin().abs())
                    * (0.5 + 0.5 * (x * 0.22).sin().abs())
                    * (1.3 - x / 65.)
            });
            plot::spectrum(bins, Scale::UNIT, color)
        },
    )
}

pub fn chart(initial: Mix, cx: &mut Cx) -> Cached {
    Cached::observe(
        cx,
        Trace::new(Display::Scope, initial),
        |d| Trace::new(d.mode, *d.history.value()),
        draw_chart,
    )
}

fn draw_chart(trace: &Trace, cx: &mut App) -> Div {
    #[cfg(test)]
    {
        cx.default_global::<Builds>().chart += 1;
    }
    let Trace {
        mode,
        color,
        gain,
        pan,
    } = *trace;
    let border = Theme::app(cx).border;
    match mode {
        Display::Scope | Display::Compare => plot::plot_2d(
            vec![
                Series {
                    color: border,
                    points: (0..512)
                        .map(|i| {
                            let x = i as f32 / 511.;
                            [x, wave(x)]
                        })
                        .collect(),
                },
                Series {
                    color,
                    points: (0..512)
                        .map(|i| {
                            let x = i as f32 / 511.;
                            [x, wave(x) * gain]
                        })
                        .collect(),
                },
            ],
            [Scale::UNIT, Scale { min: -1., max: 1. }],
        ),
        Display::Orbit => {
            let points = (0..520)
                .map(|i| {
                    let x = i as f32 / 519.;
                    [
                        x,
                        0.5 + gain * 0.5 * (TAU * 6. * x).cos(),
                        0.5 + gain * 0.5 * (TAU * 6. * x).sin(),
                    ]
                })
                .collect();
            plot::plot_3d(
                vec![Series { points, color }],
                [Scale::UNIT; 3],
                Orbit {
                    yaw: pan - 0.5,
                    pitch: 0.4,
                },
            )
        }
    }
}
