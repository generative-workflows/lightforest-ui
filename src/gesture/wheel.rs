use gpui::{
    App, Bounds, DispatchPhase, ElementId, HitboxBehavior, IntoElement, Pixels, Point, ScrollEvent,
    Styled, canvas, px,
};

use super::Press;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollResponse {
    Handled,
    Pass,
}

/// Keep both axes and the modifiers. Pass unused events to the enclosing view.
/// Pair with a drag by supplying its ID and initial value type. Use None and
/// the unit type for a standalone scroll target.
pub fn scroll_for<T: 'static>(
    id: Option<ElementId>,
    mut change: impl FnMut(Bounds<Pixels>, &ScrollEvent, &mut App) -> ScrollResponse + 'static,
) -> impl IntoElement {
    canvas(
        move |b, w, cx| {
            (
                w.insert_hitbox(b, HitboxBehavior::Normal),
                id.map(|id| w.use_keyed_state(id, cx, |_, _| None::<Press<T>>)),
            )
        },
        move |b, (hit, press), w, _| {
            w.on_mouse_event(move |e: &ScrollEvent, phase, w, cx| {
                if phase != DispatchPhase::Bubble || !hit.is_hovered(w) {
                    return;
                }
                if press.as_ref().is_some_and(|s| s.read(cx).is_some())
                    || change(b, e, cx) == ScrollResponse::Handled
                {
                    cx.stop_propagation()
                }
            })
        },
    )
    .absolute()
    .inset_0()
}

/// Pair wheel zoom with a drag target. Return the unchanged view at a limit
/// to let a parent scroll. Several wheel events can arrive before the next
/// draw, so each step starts at the last result for this frame.
pub fn zoom_for<T: Copy + PartialEq + 'static>(
    id: ElementId,
    mut current: T,
    step: impl Fn(T, Bounds<Pixels>, Point<Pixels>, f32) -> T + 'static,
    change: impl Fn(T, &mut App) + 'static,
) -> impl IntoElement {
    scroll_for::<T>(Some(id), move |b, e, cx| {
        let delta = e.delta.pixel_delta(px(32.));
        if delta.y == px(0.) || delta.x.abs() > delta.y.abs() {
            return ScrollResponse::Pass;
        }
        let next = step(current, b, e.position, delta.y.into());
        if next == current {
            return ScrollResponse::Pass;
        }
        current = next;
        change(next, cx);
        ScrollResponse::Handled
    })
}

/// Attach a vertical scroll response in the same local bounds as a drag target.
pub fn wheel(
    change: impl Fn(Bounds<Pixels>, Point<Pixels>, f32, &mut App) + 'static,
) -> impl IntoElement {
    vertical::<()>(None, change)
}

/// Suppress wheel edits during the paired drag.
pub fn wheel_for<T: 'static>(
    id: ElementId,
    change: impl Fn(Bounds<Pixels>, Point<Pixels>, f32, &mut App) + 'static,
) -> impl IntoElement {
    vertical::<T>(Some(id), change)
}

fn vertical<T: 'static>(
    id: Option<ElementId>,
    change: impl Fn(Bounds<Pixels>, Point<Pixels>, f32, &mut App) + 'static,
) -> impl IntoElement {
    scroll_for::<T>(id, move |b, e, cx| {
        let delta = f32::from(e.delta.pixel_delta(px(32.)).y);
        if delta == 0. {
            return ScrollResponse::Pass;
        }
        change(b, e.position, delta, cx);
        ScrollResponse::Handled
    })
}
