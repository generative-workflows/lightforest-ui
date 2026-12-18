use super::{Cx, Sample, center, edit};
use crate::stories::Piece::*;
use gpui::{Div, div, prelude::*, px, rgb};
use lightforest_ui::{
    gesture::Modifier,
    mapping::{self, Interpolation},
    plot::{self, Scale, Series},
    theme::{IMAGE, PINK, Theme, column, label, row},
};
use std::f32::consts::TAU;

pub fn signal(x: f32) -> f32 {
    (TAU * x * 4.).sin() * (TAU * x).cos()
}
fn samples<const D: usize>(color: u32, f: impl Fn(f32) -> [f32; D]) -> Series<D> {
    Series {
        color,
        points: (0..=200).map(|n| f(n as f32 / 200.)).collect(),
    }
}
impl Sample {
    pub fn signals(&self, t: Theme, cx: &mut Cx) -> Div {
        let v = *self.history.value();
        let x = v.amount;
        let surface = center();
        let chart = |d: Div| {
            surface
                .child(column().w_full().h(px(166.)).child(d.size_full()))
                .child(self.slider(t, cx))
        };
        let mode = Interpolation::Smooth;
        let range = self.interval;
        let navigate = || {
            let set = super::update(cx, |s, r| s.interval = r);
            range.controls("interval", None, move |r, _, cx| set(r, cx))
        };
        match self.piece {
            ColorWheel => center()
                .child(self.wheel.get_or_init(Default::default).render(
                    "wheel",
                    v.color,
                    220.,
                    edit(cx, |v, c| v.color = c),
                ))
                .child(
                    row()
                        .gap(px(10.))
                        .child(div().size(px(16.)).bg(rgb(v.color.rgb())))
                        .child(label(v.color.to_hex())),
                ),
            ColorPicker => {
                let change = edit(cx, |v, c| v.color = c);
                center().child(
                    self.wheel
                        .get_or_init(Default::default)
                        .picker("color", v.color, cx, change),
                )
            }
            ColorRamp | CurveMapping => {
                use lightforest_ui::gesture::Phase;
                let ramp = self.piece == ColorRamp;
                let delete = t
                    .button("remove")
                    .child("Remove point")
                    .on_click(cx.listener(move |s, _, _, cx| {
                        if ramp {
                            s.ramp.edit(Phase::Commit, |p| {
                                let _ = p.delete();
                            })
                        } else {
                            s.curve.edit(Phase::Commit, |p| {
                                let _ = p.delete();
                            })
                        }
                        cx.notify()
                    }));
                let editor = if ramp {
                    let apply = super::update(cx, |s, (p, phase)| s.ramp.edit(phase, |v| *v = p));
                    self.ramp
                        .value()
                        .ramp("ramp", mode, move |v, p, cx| apply((v, p), cx))
                        .h(px(38.))
                } else {
                    let apply = super::update(cx, |s, (p, phase)| s.curve.edit(phase, |v| *v = p));
                    self.curve
                        .value()
                        .curve("curve", mode, t.accent, move |v, p, cx| apply((v, p), cx))
                        .h(px(175.))
                };
                let hex = super::update(cx, |s, text: String| {
                    if let Some(c) = lightforest_ui::color::Hsv::from_hex(&text) {
                        s.ramp.edit(Phase::Commit, |v| v.replace(c.rgb()))
                    }
                });
                let controls = row().gap(px(12.)).child(delete).when(ramp, |el| {
                    el.child(column().w(px(105.)).child(t.name_field(
                        "stop",
                        format!("#{:06x}", self.ramp.value().value()),
                        hex,
                    )))
                });
                let axes = [Scale { min: 0., max: 120. }, Scale { min: -1., max: 1. }];
                if ramp {
                    center().child(editor).child(controls)
                } else {
                    center()
                        .child(column().w_full().h(px(191.)).child(t.plot_axes(
                            editor,
                            axes,
                            |i, n| {
                                if i == 0 {
                                    format!("{n} f")
                                } else {
                                    format!("{n:.1}")
                                }
                            },
                        )))
                        .child(controls)
                }
            }
            PointHandle => {
                let field = div().relative().bg(rgb(t.canvas));
                center()
                    .child(field.h(px(188.)).w_full().child(mapping::point_handle(
                        "point",
                        v.point,
                        edit(cx, |v, (x, y): (f32, f32)| {
                            v.point = (x.clamp(0.01, 0.99), y)
                        }),
                    )))
                    .child(label(format!(
                        "X   {:.2}         Y   {:.2}",
                        v.point.0, v.point.1
                    )))
            }
            LevelMeter => center()
                .gap(px(8.))
                .children([("Left", x), ("Right", x * 0.9)].map(|(name, value)| {
                    let db = 60. * (value - 1.);
                    row()
                        .gap(px(8.))
                        .w_full()
                        .child(label(name).w(px(56.)).text_color(rgb(t.muted)))
                        .child(
                            plot::level(
                                value,
                                Some(value + 0.06),
                                Scale::UNIT,
                                t.accent,
                                format!("{db:.1} dB"),
                            )
                            .flex_1(),
                        )
                }))
                .child(self.slider(t, cx)),
            Spectrum => {
                let channels = [(x, IMAGE), (1. - x, PINK)].map(|(center, color)| {
                    let bins: Vec<_> = (0..256)
                        .map(|i| {
                            let offset = (i as f32 / 256. - center) * 12.;
                            (0.8 + 0.2 * (i as f32 * 1.7).sin()) / (1. + offset * offset)
                        })
                        .collect();
                    (bins, color)
                });
                chart(
                    t.plot_axes(
                        range
                            .show(plot::spectra(channels, Scale::UNIT))
                            .child(navigate()),
                        [Scale { min: 0., max: 20. }.visible(range), Scale::UNIT],
                        |i, n| {
                            if i == 0 {
                                format!("{n:.2} kHz")
                            } else {
                                format!("{n:.1}")
                            }
                        },
                    ),
                )
            }
            Scope => chart(
                plot::scope(t.accent, move |p| signal(range.at(p) * (0.5 + x)))
                    .relative()
                    .child(navigate()),
            ),
            Plot2D => {
                let axes = self.view.axes([Scale::UNIT, Scale { min: -1., max: 1. }]);
                let set = super::update(cx, |s, v| s.view = v);
                chart(
                    t.plot_axes(
                        plot::plot_2d(
                            vec![
                                samples(IMAGE, |p| [p, signal(p) * 0.88]),
                                samples(PINK, |p| [p, signal(p + x) * 0.64]),
                            ],
                            axes,
                        )
                        .relative()
                        .child(self.view.controls(
                            "plot",
                            None,
                            move |v, _, cx| set(v, cx),
                        )),
                        axes,
                        |i, n| {
                            if i == 0 {
                                format!("{n:.3} s")
                            } else {
                                format!("{n:.2}")
                            }
                        },
                    ),
                )
            }
            Plot3D => {
                let set = super::update(cx, |s, c| s.orbit = c);
                chart(
                    plot::plot_3d(
                        vec![samples(t.accent, |p| {
                            [
                                0.5 + x * 0.5 * (p * TAU * 4.).cos(),
                                p,
                                0.5 + x * 0.5 * (p * TAU * 4.).sin(),
                            ]
                        })],
                        [Scale::UNIT; 3],
                        self.orbit,
                    )
                    .child(self.orbit.controls(
                        "orbit",
                        Modifier::Alt,
                        move |c, _, cx| set(c, cx),
                    )),
                )
            }
            _ => unreachable!("only signal examples dispatch here"),
        }
    }
}
