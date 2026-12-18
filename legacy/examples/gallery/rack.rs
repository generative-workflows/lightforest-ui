use gpui::{Context, Entity, IntoElement, Pixels, Point, Window, point, prelude::*, px, rgb};
use lightforest_ui::{controls::*, graph::*, plot::scope, theme::*};

use super::{history::Editor, patch::Param};
use lightforest_ui::gesture::Phase;

pub struct Rack {
    patch: Entity<Editor>,
    origins: [Point<Pixels>; 2],
}

fn layout() -> [Point<Pixels>; 2] {
    [point(px(72.), px(58.)), point(px(516.), px(179.))]
}

impl Rack {
    pub fn new(patch: Entity<Editor>, cx: &mut Context<Self>) -> Self {
        cx.observe(&patch, |_, _, cx| cx.notify()).detach();
        Self {
            patch,
            origins: layout(),
        }
    }

    fn node(&self, ix: usize, node: Node, cx: &mut Context<Self>) -> impl IntoElement {
        let patch = self.patch.read(cx).value();
        let (title, fields, color) = if ix == 0 {
            ("Oscillator", [Param::Frequency, Param::Amplitude], IMAGE)
        } else {
            ("Waveshaper", [Param::Drive, Param::Mix], BRAND)
        };
        let rack = cx.entity();
        let action = button(("reset", ix))
            .bg(rgb(CONTROL))
            .w(px(HEIGHT))
            .px_0()
            .child(icon("M3 12a9 9 0 1 1 2.4 6 M3 5v7h7"))
            .on_click(cx.listener(move |this, _, _, cx| {
                let keys = if ix == 0 {
                    [Param::Frequency, Param::Amplitude, Param::Phase]
                } else {
                    [Param::Drive, Param::Bias, Param::Mix]
                };
                Editor::change(&this.patch, cx, Phase::Commit, |patch| patch.reset(&keys));
            }));
        node.frame(title, title, action, move |pos, _, cx| {
            rack.update(cx, |this, cx| {
                let pos = point(pos.x.max(px(24.)), pos.y.max(px(0.)));
                if this.origins[ix] != pos {
                    this.origins[ix] = pos;
                    cx.notify();
                }
            });
        })
        .child(
            scope(color, move |x| patch.signal(x * 0.007, ix == 1))
                .h(px(108.))
                .w_full(),
        )
        .children(fields.map(|key| {
            row()
                .justify_between()
                .child(label(key.title()))
                .child(row().w(px(134.)).child(key.slider(&self.patch, cx)))
        }))
    }
}

impl Render for Rack {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let [source, effect] = self.origins.map(|origin| Node {
            origin,
            width: 296.,
        });
        let wire = Wire {
            output: source.output(0),
            input: effect.input(0),
            color: IMAGE,
        };
        let width = source.origin.x.max(effect.origin.x) + px(source.width + 36.);
        let height = source.origin.y.max(effect.origin.y) + px(285.);
        surface()
            .relative()
            .child(
                column().size_full().id("viewport").overflow_scroll().child(
                    graph([wire])
                        .min_w(width)
                        .min_h(height)
                        .child(self.node(0, source, cx))
                        .child(self.node(1, effect, cx)),
                ),
            )
            .child(
                button("arrange")
                    .absolute()
                    .top(px(12.))
                    .right(px(12.))
                    .bg(rgb(SURFACE))
                    .border_1()
                    .border_color(rgb(RULE))
                    .child(icon(
                        "M4 9V4h5 M15 4h5v5 M20 15v5h-5 M9 20H4v-5 M9 9h6v6H9z",
                    ))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.origins = layout();
                        cx.notify();
                    })),
            )
    }
}
