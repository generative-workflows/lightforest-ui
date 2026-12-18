use super::*;
use crate::gesture::Modifier;
use gpui::{DispatchPhase, HitboxBehavior, MouseButton, MouseDownEvent, point};

#[derive(Clone, Copy)]
pub enum SceneAction {
    /// Bounds in graph coordinates, regardless of zoom or drag direction.
    Marquee(Rect, Phase),
    /// Double click and secondary click provide both a hit-test location
    /// in world coordinates and a window position for anchoring a popup.
    Activate {
        world: Point<Pixels>,
        position: Point<Pixels>,
    },
    Context {
        world: Point<Pixels>,
        position: Point<Pixels>,
    },
}

pub type Pan = Rc<dyn Fn(Camera, Phase, &mut App)>;
type Send = Rc<dyn Fn(SceneAction, &mut App)>;

pub fn background(
    id: impl Into<ElementId>,
    camera: Camera,
    pan: Pan,
    input: Option<(Modifier, Send)>,
) -> Div {
    let select = input.clone();
    // Freeze the gesture at pointer-down, even when a modifier is released.
    div()
        .absolute()
        .inset_0()
        .child(drag(id, camera, CursorStyle::OpenHand, move |d, cx| {
            if let Some((key, send)) = &select
                && key.held(d.initial_modifiers)
            {
                let end = d.position - d.bounds.origin;
                let a = d.initial.world(end - d.delta);
                let b = d.initial.world(end);
                let bounds = Bounds::from_corners(
                    point(a.x.min(b.x), a.y.min(b.y)),
                    point(a.x.max(b.x), a.y.max(b.y)),
                );
                send(SceneAction::Marquee(bounds, d.phase), cx);
                return;
            }
            pan(
                Camera {
                    offset: d.initial.offset + d.delta,
                    ..d.initial
                },
                d.phase,
                cx,
            )
        }))
        .when_some(input, |el, (_, send)| {
            el.child(
                canvas(
                    |b, w, _| w.insert_hitbox(b, HitboxBehavior::Normal),
                    move |bounds, hit, w, _| {
                        w.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
                            if phase != DispatchPhase::Bubble || !hit.is_hovered(w) {
                                return;
                            }
                            let position = e.position;
                            let world = camera.world(position - bounds.origin);
                            let action = match e.button {
                                MouseButton::Right => SceneAction::Context { world, position },
                                MouseButton::Left if e.click_count == 2 => {
                                    SceneAction::Activate { world, position }
                                }
                                _ => return,
                            };
                            send(action, cx);
                            cx.stop_propagation()
                        })
                    },
                )
                .absolute()
                .inset_0(),
            )
        })
}
