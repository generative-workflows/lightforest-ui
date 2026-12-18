use super::{Camera, Model, ModelView, axes, frame};
use crate::{
    gesture::{self, Phase, ScrollResponse},
    identity::mounted,
    theme::{Theme, row},
};
use gpui::{App, CursorStyle, Div, ElementId, Role, Stateful, div, prelude::*, px, rgb};
use std::rc::Rc;

type Change = Rc<dyn Fn(ModelView, Phase, &mut App)>;

impl ModelView {
    /// Fill the parent. Keep the pose in the host and apply previews as they
    /// arrive. The same model can be displayed by independent viewports.
    pub fn viewport(
        self,
        id: impl Into<ElementId>,
        model: &Model,
        change: impl Fn(Self, Phase, &mut App) + 'static,
    ) -> Stateful<Div> {
        let model = model.clone();
        let change: Change = Rc::new(change);
        let snap = change.clone();
        div()
            .id(id)
            .relative()
            .size_full()
            .overflow_hidden()
            .child(frame::picture(model, self))
            .child(mounted(move |w, cx| {
                let focus = w
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone();
                let drag = change.clone();
                let key = change.clone();
                div()
                    .id("camera")
                    .absolute()
                    .inset_0()
                    .track_focus(&focus)
                    .on_key_down(move |event, _, cx| {
                        let keys = event.keystroke.modifiers;
                        if keys.platform || keys.control || keys.alt {
                            return;
                        }
                        let camera = match event.keystroke.key.as_str() {
                            "left" => self.camera.rotate(0.15, 0.),
                            "right" => self.camera.rotate(-0.15, 0.),
                            "up" => self.camera.rotate(0., 0.15),
                            "down" => self.camera.rotate(0., -0.15),
                            "+" | "=" => self.camera.zoom_by(1.1),
                            "-" => self.camera.zoom_by(1. / 1.1),
                            "home" => Camera::default(),
                            _ => return,
                        };
                        key(Self { camera, ..self }, Phase::Commit, cx);
                        cx.stop_propagation();
                    })
                    .child(gesture::drag_in(
                        "orbit",
                        self,
                        CursorStyle::OpenHand,
                        move |d, w, cx| {
                            if d.phase == Phase::Begin {
                                w.focus(&focus, cx);
                            }
                            let mut next = d.initial;
                            if matches!(d.phase, Phase::Preview | Phase::Commit) {
                                let radius =
                                    d.bounds.size.width.min(d.bounds.size.height).max(px(2.)) * 0.5;
                                let start = d.position - d.delta - d.bounds.center();
                                let end = start + d.precision_delta;
                                next.camera = next.camera.orbit(
                                    [start.x / radius, start.y / radius],
                                    [end.x / radius, end.y / radius],
                                );
                            }
                            drag(next, d.phase, cx)
                        },
                    ))
                    .child({
                        let mut current = self;
                        gesture::scroll_for::<Self>(Some("orbit".into()), move |_, e, cx| {
                            let delta = f32::from(e.delta.pixel_delta(px(32.)).y);
                            let next = current.camera.zoom_by((delta / 240.).clamp(-6., 6.).exp2());
                            if current.camera != next {
                                current.camera = next;
                                change(current, Phase::Commit, cx)
                            }
                            ScrollResponse::Handled
                        })
                    })
            }))
            .child(axes::compass(self.camera, move |camera, cx| {
                snap(Self { camera, ..self }, Phase::Commit, cx)
            }))
    }

    /// Place next to application-owned actions, inside the viewport or elsewhere.
    pub fn tools(
        self,
        id: impl Into<ElementId>,
        t: Theme,
        change: impl Fn(Self, &mut App) + 'static,
    ) -> Stateful<Div> {
        let change = Rc::new(change);
        let wire = change.clone();
        row()
            .id(id)
            .occlude()
            .bg(rgb(t.surface))
            .border_1()
            .border_color(rgb(t.line))
            .child(
                t.icon_button(
                    "wireframe",
                    "M12 2l9 5v10l-9 5-9-5V7z M3 7l9 5 9-5 M12 12v10 M12 2v5 M3 17l5-3 M21 17l-5-3",
                )
                .role(Role::Button)
                .aria_label("Toggle wireframe")
                .when(self.wireframe, |el| el.bg(rgb(t.hover)))
                .on_click(move |_, _, cx| {
                    wire(
                        Self {
                            wireframe: !self.wireframe,
                            ..self
                        },
                        cx,
                    )
                }),
            )
            .child(
                t.icon_button(
                    "reset",
                    "M4 9V4h5 M15 4h5v5 M20 15v5h-5 M9 20H4v-5 M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0",
                )
                .role(Role::Button)
                .aria_label("Reset view")
                .on_click(move |_, _, cx| {
                    change(
                        Self {
                            camera: Camera::default(),
                            ..self
                        },
                        cx,
                    )
                }),
            )
    }
}
