mod patch;

use super::{Cx, Sample, center, edit};
use crate::stories::Piece::*;
use gpui::{CursorStyle, Div, canvas, div, point, prelude::*, px, rgb};
use lightforest_ui::{
    gesture::{Phase, drag},
    graph::{self, Wire},
    layout::{fitted, place},
    node::{self, NodeFrame},
    theme::{IMAGE, PINK, Theme, column, label},
};

impl Sample {
    pub fn graph(&self, t: Theme, cx: &Cx) -> Div {
        let v = *self.history.value();
        let x = v.amount;
        let on = self.enabled;
        let toggle = cx.listener(|s, _, _, cx| {
            s.enabled = !s.enabled;
            cx.notify()
        });
        match self.piece {
            Canvas if self.enabled => center()
                .p(px(6.))
                .gap(px(6.))
                .child(column().w_full().flex_1().child(self.patch(t, cx)))
                .child(t.button("nodes").child("Move two nodes").on_click(toggle)),
            Canvas => {
                let change = edit(cx, |s, p| s.origin = p);
                let move_sink = edit(cx, |s, p| s.destination = Some(p));
                fitted(move |size| {
                    let clamp = move |p: super::Position| {
                        point(
                            p.x.clamp(px(16.), size.width - px(150.)),
                            p.y.clamp(px(0.), size.height - px(84.)),
                        )
                    };
                    let source = graph::Node {
                        origin: clamp(v.origin),
                        width: 132.,
                    };
                    let sink = graph::Node {
                        origin: clamp(v.destination.unwrap_or_else(|| {
                            point(size.width - px(160.), size.height - px(116.))
                        })),
                        width: 132.,
                    };
                    let output = source.output(0);
                    let input = sink.input(0);
                    graph::graph([Wire {
                        input,
                        output,
                        color: IMAGE,
                    }])
                    .child(
                        source
                            .frame("source", "Source", div(), move |p, phase, cx| {
                                change(clamp(p), phase, cx)
                            })
                            .child(t.progress(x)),
                    )
                    .child(
                        sink.frame("sink", "Output", div(), move |p, phase, cx| {
                            move_sink(clamp(p), phase, cx)
                        })
                        .child(t.progress(0.45)),
                    )
                })
            }
            Placed if self.enabled => {
                let scene = self.scene.get_or_init(|| {
                    std::rc::Rc::new(graph::Scene::new((0..1000).map(|id| {
                        (
                            id,
                            gpui::Bounds::new(
                                point(px((id % 40) as f32 * 148.), px((id / 40) as f32 * 86.)),
                                gpui::size(px(128.), px(66.)),
                            ),
                        )
                    })))
                });
                let next = edit(cx, |v, c| v.scene = c);
                let layer = scene.viewport(
                    "objects",
                    v.scene,
                    move |&id, z| {
                        let style = t.scaled(z);
                        column()
                            .size_full()
                            .bg(rgb(t.surface))
                            .border_1()
                            .border_color(rgb(t.border))
                            .p(px(9. * z))
                            .gap(px(z * 8.))
                            .child(style.text(
                                lightforest_ui::theme::TextStyle::Panel,
                                format!("Node {}", id + 1),
                            ))
                            .child(style.progress((id % 11 + 1) as f32 / 12.))
                    },
                    next,
                );
                center()
                    .gap(px(t.gap))
                    .child(column().w_full().flex_1().bg(rgb(t.canvas)).child(layer))
                    .child(t.button("single").child("Move one object").on_click(toggle))
            }
            Placed => {
                let change = edit(cx, |s, p| s.origin = p);
                fitted(move |size| {
                    div().relative().size_full().overflow_hidden().child(
                        place(lightforest_ui::layout::constrain(
                            v.origin,
                            point(size.width - px(115.), size.height - px(46.)),
                        ))
                        .w(px(115.))
                        .h(px(46.))
                        .bg(rgb(t.fill))
                        .child(center().p_0().child(label("Move me")))
                        .child(drag(
                            "place",
                            v.origin,
                            CursorStyle::OpenHand,
                            move |d, cx| {
                                let p = if d.phase == Phase::Cancel {
                                    d.initial
                                } else {
                                    d.initial + d.delta
                                };
                                change(
                                    point(
                                        p.x.clamp(px(0.), size.width - px(115.)),
                                        p.y.clamp(px(0.), size.height - px(46.)),
                                    ),
                                    d.phase,
                                    cx,
                                )
                            },
                        )),
                    )
                })
            }
            Node => center().bg(rgb(t.canvas)).child(
                NodeFrame {
                    size: point(px(254.), px(138.)),
                    scale: 1.,
                    selected: on,
                    resizable: true,
                    progress: Some(x),
                }
                .render(
                    node::header("Audio input", 1.),
                    place(point(px(20.), px(72.))).child(label("Glass bells.wav")),
                    None::<Div>,
                )
                .id("node")
                .cursor_pointer()
                .on_click(toggle),
            ),
            NodeAction => center().child(
                node::action(
                    t.icon(if on { "M5 12h14 M12 5v14" } else { "M5 12h14" }),
                    1.,
                )
                .id("action")
                .on_click(toggle),
            ),
            NodeHeader => center().child(
                node::header(if on { "Audio input" } else { "Audio output" }, 1.).child(
                    node::action(t.icon("M4 12h2M11 12h2M18 12h2"), 1.)
                        .id("more")
                        .on_click(toggle),
                ),
            ),
            Mark => {
                let marks = [
                    (node::Mark::Platform, "Platform"),
                    (node::Mark::Warning, "Warning"),
                    (node::Mark::Error, "Error"),
                    (node::Mark::Info, "Information"),
                ];
                let (mark, text) = marks[self.count % marks.len()];
                center()
                    .child(
                        t.scaled(1.5)
                            .mark("mark", mark)
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.count += 1;
                                cx.notify()
                            })),
                    )
                    .child(label(text))
            }
            Readout | Summary => {
                let frames = (x * 240.).round() as u32;
                let line = t.readout("Frames", frames.to_string(), Some("film"));
                center()
                    .child(if self.piece == Summary {
                        t.summary().child(line).child(t.readout(
                            "Time",
                            format!("{:.1} s", frames as f32 / 24.),
                            None,
                        ))
                    } else {
                        line
                    })
                    .child(self.slider(t, cx))
            }
            Preview => {
                use node::PreviewSize::*;
                center()
                    .child(column().w_full().h(px(200.)).child(node::preview(
                        [320., 160.],
                        [Small, Medium, Fit][self.selected],
                        move |scale| {
                            NodeFrame {
                                size: point(px(320. * scale), px(160. * scale)),
                                scale,
                                selected: false,
                                resizable: false,
                                progress: Some(x),
                            }
                            .render(
                                node::header("Sampler", scale),
                                place(point(px(16. * scale), px(75. * scale))).child(
                                    t.scaled(scale).text(
                                        lightforest_ui::theme::TextStyle::Body,
                                        "Glass piano",
                                    ),
                                ),
                                None::<Div>,
                            )
                        },
                    )))
                    .child(self.modes(["Small", "Medium", "Fit"], t, cx))
            }
            NodeSection => center().child(
                t.node_section(
                    "section",
                    "Inputs",
                    on,
                    super::update(cx, |s, v| s.enabled = v),
                    t.button("add")
                        .child("+")
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.count += 1;
                            s.enabled = true;
                            cx.notify()
                        })),
                    || {
                        column().children((0..=self.count).map(|i| {
                            node::section_row(1., false)
                                .child(label(format!("Reference image {}", i + 1)))
                        }))
                    },
                ),
            ),
            Port | Wires => {
                let only_ports = self.piece == Port;
                center()
                    .child(
                        canvas(
                            |_, _, _| (),
                            move |b, _, w, _| {
                                let middle = b.center();
                                if only_ports {
                                    let scale = graph::port_scale(0.25 + x * 1.75);
                                    for (offset, connected) in [(-44., true), (44., false)] {
                                        graph::paint_port(
                                            w,
                                            middle + point(px(offset), px(0.)),
                                            IMAGE,
                                            scale,
                                            connected,
                                        );
                                    }
                                } else {
                                    let ports = [
                                        (0, point(px(32.), px(46.)), PINK),
                                        (
                                            1,
                                            point(b.size.width - px(32.), px(26. + x * 108.)),
                                            PINK,
                                        ),
                                    ];
                                    graph::paint_connections(w, b, 1., &ports, &[(0, 1)], None);
                                }
                            },
                        )
                        .w_full()
                        .h(px(160.)),
                    )
                    .child(self.slider(t, cx))
            }
            Annotation => {
                let kind = [
                    node::Annotation::Section,
                    node::Annotation::Title,
                    node::Annotation::Note,
                ][self.selected];
                center()
                    .child(kind.render(point(px(248.), px(124.)), 1., "Take one", IMAGE, false))
                    .child(self.modes(["Section", "Title", "Note"], t, cx))
            }
            Marker => {
                let change = edit(cx, |v, p| v.origin = p);
                center()
                    .child(column().w_full().h(px(170.)).child(fitted(move |size| {
                        div().size_full().relative().bg(rgb(t.canvas)).child(
                            node::draggable_marker(
                                "point",
                                v.origin,
                                point(size.width - px(70.), size.height - px(24.)),
                                node::marker(
                                    if on { "Positive" } else { "Negative" },
                                    if on { IMAGE } else { PINK },
                                    1.,
                                ),
                                change,
                            ),
                        )
                    })))
                    .child(t.button("polarity").child("Swap polarity").on_click(toggle))
            }
            NodeField => center().child(t.control_field("Gain", 1., false, self.slider(t, cx))),
            _ => unreachable!("only graph examples dispatch here"),
        }
    }
}
