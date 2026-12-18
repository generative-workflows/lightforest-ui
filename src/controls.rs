//! Controlled widgets. Sliders and knobs take normalized values.
use std::f32::consts::PI;

use gpui::{
    App, CursorStyle, Div, ElementId, PathBuilder, Stateful, canvas, div, prelude::*, px, relative,
    rgb, svg,
};

use crate::{
    gesture::{Drag, Gestures, Phase, drag},
    paint::*,
    theme::*,
};

pub fn icon(path: &str) -> impl IntoElement {
    scaled_icon(path, 1.)
}

pub fn scaled_icon(path: &str, scale: f32) -> impl IntoElement {
    glyph(path, scale, INK)
}

fn glyph(path: &str, scale: f32, color: u32) -> impl IntoElement {
    draw_glyph(
        path,
        scale,
        color,
        crate::theme::glyph("sigil") == Some(path),
    )
}

fn draw_glyph(path: &str, scale: f32, color: u32, solid: bool) -> impl IntoElement {
    let (fill, stroke) = if solid {
        ("black", "none")
    } else {
        ("none", "black")
    };
    let markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="{path}" fill="{fill}" fill-rule="evenodd" stroke="{stroke}" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
    );
    svg()
        .data(markup.as_bytes())
        .when(fill == "black", |icon| icon.flex_none())
        .size(px(16. * scale))
        .text_color(rgb(color))
}

pub fn button(id: impl Into<ElementId>) -> Stateful<Div> {
    Theme::default().button(id)
}
pub fn toggle(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    Theme::default().toggle(id, on)
}
pub fn field(title: impl Into<gpui::SharedString>, value: impl IntoElement) -> Div {
    Theme::default().field(title, value)
}
pub fn slider(
    id: impl Into<ElementId>,
    value: f32,
    text: impl Into<gpui::SharedString>,
    change: impl Fn(f32, Phase, &mut App) + 'static,
) -> Div {
    Theme::default().slider(id, value, text, change)
}
pub fn knob(
    id: impl Into<ElementId>,
    value: f32,
    diameter: f32,
    change: impl Fn(f32, Phase, &mut App) + 'static,
) -> Div {
    Theme::default().knob(id, value, diameter, change)
}

impl Theme {
    /// Filled artwork for media overlays, independent of the stroke icon set.
    pub fn solid_icon(self, path: &str, size: f32) -> impl IntoElement {
        draw_glyph(path, size / 16., self.foreground, true)
    }

    pub fn icon(self, path: &str) -> impl IntoElement {
        glyph(path, self.height / HEIGHT, self.foreground)
    }

    pub fn button(self, id: impl Into<ElementId>) -> Stateful<Div> {
        row()
            .id(id)
            .justify_center()
            .h(px(self.height))
            .px(px(self.gap * 2.5))
            .gap(px(self.gap * 1.5))
            .text_color(rgb(self.foreground))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(self.hover)))
            .active(move |s| s.bg(rgb(self.border)))
    }

    /// A compact square target with an icon at the normal application scale.
    pub fn icon_button(self, id: impl Into<ElementId>, path: &str) -> Stateful<Div> {
        self.button(id)
            .size(px(self.compact_height()))
            .rounded(self.control_corner())
            .flex_none()
            .px_0()
            .child(self.icon(path))
    }

    pub fn toggle(self, id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
        let scale = self.height / HEIGHT;
        self.button(id).child(
            row()
                .w(px(24. * scale))
                .h(px(14. * scale))
                .p(px(scale))
                .rounded_full()
                .bg(rgb(self.fill))
                .when(on, |el| el.justify_end().bg(rgb(self.foreground)))
                .child(div().rounded_full().size(px(12. * scale)).bg(rgb(if on {
                    self.surface
                } else {
                    self.muted
                }))),
        )
    }

    pub fn field(self, title: impl Into<gpui::SharedString>, value: impl IntoElement) -> Div {
        row()
            .flex_wrap()
            .w_full()
            .min_h(px(self.height))
            .border_b_1()
            .border_color(rgb(self.line))
            .child(
                self.text(TextStyle::Label, title)
                    .whitespace_nowrap()
                    .pl(px(self.gap * 4.))
                    .min_w(px(self.height * 3.))
                    .flex_grow(1.)
                    .w(relative(0.46))
                    .py(px(self.gap))
                    .text_color(rgb(self.muted)),
            )
            .child(
                row()
                    .w(relative(0.54))
                    .min_w(px(self.control_value_width()))
                    .flex_grow(1.)
                    .min_h(px(self.height))
                    .border_l_1()
                    .border_color(rgb(self.line))
                    .child(value),
            )
    }

    pub fn slider(
        self,
        id: impl Into<ElementId>,
        value: f32,
        text: impl Into<gpui::SharedString>,
        change: impl Fn(f32, Phase, &mut App) + 'static,
    ) -> Div {
        row()
            .w_full()
            .h(px(self.height))
            .relative()
            .bg(rgb(self.field))
            .text_color(rgb(self.foreground))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .h_full()
                    .w(relative(value.clamp(0., 1.)))
                    .bg(rgb(self.scrub)),
            )
            .child(
                self.text(TextStyle::Mono, text)
                    .whitespace_nowrap()
                    .pl(px(self.height * 10. / HEIGHT)),
            )
            .child(drag(
                id,
                value,
                CursorStyle::ResizeLeftRight,
                move |d, cx| change(scrub(d, false, Gestures::app(cx)), d.phase, cx),
            ))
    }

    pub fn knob(
        self,
        id: impl Into<ElementId>,
        value: f32,
        diameter: f32,
        change: impl Fn(f32, Phase, &mut App) + 'static,
    ) -> Div {
        Self::knob_target(
            id,
            value,
            div().size(px(diameter)).child(self.dial(value, diameter)),
            change,
        )
    }

    /// Compact parameter with a shared drag target over the dial, label and
    /// readout. Pointer travel and modifiers match the standalone knob.
    pub fn knob_field(
        self,
        id: impl Into<ElementId>,
        name: impl Into<gpui::SharedString>,
        value: f32,
        readout: impl Into<gpui::SharedString>,
        change: impl Fn(f32, Phase, &mut App) + 'static,
    ) -> Div {
        let height = self.compact_height();
        let line = px(height * 0.5);
        let field = row()
            .h(px(height))
            .gap(px(self.gap * 1.5))
            .child(
                div()
                    .flex_none()
                    .size(px(height))
                    .child(self.dial(value, height)),
            )
            .child(
                column()
                    .flex_1()
                    .child(
                        self.text(TextStyle::Label, name)
                            .line_height(line)
                            .truncate(),
                    )
                    .child(self.caption(readout).line_height(line)),
            );
        Self::knob_target(id, value, field, change)
    }

    fn knob_target(
        id: impl Into<ElementId>,
        value: f32,
        content: Div,
        change: impl Fn(f32, Phase, &mut App) + 'static,
    ) -> Div {
        content.relative().child(drag(
            id,
            value.clamp(0., 1.),
            CursorStyle::ResizeUpDown,
            move |d, cx| change(scrub(d, true, Gestures::app(cx)), d.phase, cx),
        ))
    }

    fn dial(self, value: f32, diameter: f32) -> impl IntoElement {
        let value = value.clamp(0., 1.);
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let center = b.center();
                let position = |t: f32, r: f32| {
                    let angle = PI * (0.75 + 1.5 * t);
                    center + at(angle.cos() * r * diameter, angle.sin() * r * diameter)
                };
                for (end, color) in [(1., self.hover), (value, self.accent)] {
                    if end == 0. {
                        continue;
                    }
                    let mut arc = PathBuilder::stroke(px(diameter * 0.09));
                    arc.move_to(position(0., 0.41));
                    for i in 1..=56 {
                        arc.line_to(position(end * i as f32 / 56., 0.41));
                    }
                    stroke(w, arc, color);
                }
                w.paint_quad(
                    gpui::fill(
                        gpui::Bounds::new(
                            center - at(0.3 * diameter, 0.3 * diameter),
                            gpui::size(px(0.6 * diameter), px(0.6 * diameter)),
                        ),
                        rgb(self.control),
                    )
                    .corner_radii(px(diameter * 0.30)),
                );
                let mut pointer = PathBuilder::stroke(px(0.06 * diameter));
                pointer.move_to(position(value, 0.01));
                pointer.line_to(position(value, 0.30));
                stroke(w, pointer, self.foreground);
            },
        )
        .size_full()
    }
}

fn scrub(e: Drag<f32>, vertical: bool, keys: Gestures) -> f32 {
    if matches!(e.phase, Phase::Begin | Phase::Cancel) {
        return e.initial;
    }
    let travel = e.precision_delta;
    let distance = if vertical {
        (f32::from(travel.x) - f32::from(travel.y)) / 150.
    } else {
        f32::from(travel.x) / f32::from(e.bounds.size.width).max(1.)
    };
    let next = e.initial + distance;
    let snapped = if keys.snap.held(e.modifiers) {
        (next * 10.).round() * 0.1
    } else {
        next
    };
    snapped.clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Bounds, Modifiers, point, size};

    fn normal(e: Drag<f32>, vertical: bool) -> f32 {
        scrub(e, vertical, Gestures::default())
    }
    fn movement(dx: f32, dy: f32) -> Drag<f32> {
        Drag {
            initial: 0.5,
            delta: point(px(dx), px(dy)),
            precision_delta: point(px(dx), px(dy)),
            position: Default::default(),
            bounds: Bounds::new(Default::default(), size(px(100.), px(32.))),
            initial_modifiers: Default::default(),
            modifiers: Modifiers::default(),
            phase: Phase::Preview,
        }
    }

    #[test]
    fn slider_span_tracks_control_width_and_clamps() {
        assert_eq!(normal(movement(25., 0.), false), 0.75);
        assert_eq!(normal(movement(-500., 0.), false), 0.);
        assert_eq!(normal(movement(500., 0.), false), 1.);
    }

    #[test]
    fn knob_supports_both_axes_with_precision_and_snap() {
        let mut drag = movement(0., -60.);
        assert_eq!(normal(drag, true), normal(movement(60., 0.), true));
        drag.precision_delta.y = px(-6.);
        assert!((normal(drag, true) - 0.54).abs() < 1e-6);
        drag.modifiers.control = true;
        assert_eq!(normal(drag, true), 0.5);
        drag.initial = 0.54;
        drag.phase = Phase::Cancel;
        assert_eq!(normal(drag, true), 0.54);
    }
}
