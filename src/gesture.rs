//! One pointer gesture for node movement, scrubbing and seeking.

mod press;
mod shortcuts;
mod wheel;

use gpui::{
    App, Bounds, CursorStyle, DispatchPhase, ElementId, HitboxBehavior, IntoElement, Modifiers,
    MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Styled, canvas,
};
use press::Press;
use std::rc::Rc;

pub use shortcuts::{Gestures, Modifier};
pub use wheel::{ScrollResponse, scroll_for, wheel, wheel_for, zoom_for};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Begin,
    Preview,
    Commit,
    Cancel,
}

#[derive(Clone, Copy)]
pub struct Drag<T> {
    pub initial: T,
    /// Raw travel for placement and hit testing.
    pub delta: Point<Pixels>,
    /// Travel with the app's precision modifier applied only to each new segment.
    pub precision_delta: Point<Pixels>,
    pub position: Point<Pixels>,
    pub bounds: Bounds<Pixels>,
    pub initial_modifiers: Modifiers,
    pub modifiers: Modifiers,
    pub phase: Phase,
}

/// Cancel a pointer edit when the platform missed a mouse-up outside the window.
pub fn lost_button(event: &MouseMoveEvent) -> bool {
    event.pressed_button != Some(MouseButton::Left)
}

/// Fill the parent with a drag target. Freeze the initial value at press time.
/// Use an ID unique within the enclosing view. Escape returns to the initial position.
pub fn drag<T: Copy + 'static>(
    id: impl Into<ElementId>,
    initial: T,
    cursor: CursorStyle,
    on_change: impl Fn(Drag<T>, &mut App) + 'static,
) -> impl IntoElement {
    drag_in(id, initial, cursor, move |event, _, cx| {
        on_change(event, cx)
    })
}

/// Seek in a horizontal range. Press and preview use the pointer's absolute
/// position. Cancel always returns the value from before the press.
pub fn seek(
    id: impl Into<ElementId>,
    fraction: f32,
    cursor: CursorStyle,
    change: impl Fn(f32, Phase, &mut App) + 'static,
) -> impl IntoElement {
    drag(id, fraction.clamp(0., 1.), cursor, move |e, cx| {
        let fraction = if e.phase == Phase::Cancel {
            e.initial
        } else {
            let x = f32::from(e.position.x - e.bounds.origin.x);
            (x / f32::from(e.bounds.size.width).max(1.)).clamp(0., 1.)
        };
        change(fraction, e.phase, cx);
    })
}

/// Like drag, with access to the originating window for focus transfers.
pub fn drag_in<T: Copy + 'static>(
    id: impl Into<ElementId>,
    initial: T,
    cursor: CursorStyle,
    on_change: impl Fn(Drag<T>, &mut gpui::Window, &mut App) + 'static,
) -> impl IntoElement {
    drag_region(id, initial, cursor, |bounds| bounds, on_change)
}

/// Restrict the press hitbox while preserving parent coordinates for the gesture.
/// Useful for a handle on a curve, a divider, or a subrange on a timeline.
pub fn drag_region<T: Copy + 'static>(
    id: impl Into<ElementId>,
    initial: T,
    cursor: impl Into<Option<CursorStyle>>,
    hit: impl FnOnce(Bounds<Pixels>) -> Bounds<Pixels> + 'static,
    on_change: impl Fn(Drag<T>, &mut gpui::Window, &mut App) + 'static,
) -> impl IntoElement {
    drag_target(id.into(), initial, cursor.into(), hit, |_| true, on_change)
}

/// Only claim a drag when the press matches. Later modifier changes cannot
/// move the gesture to a different target.
pub fn drag_when<T: Copy + 'static>(
    id: impl Into<ElementId>,
    initial: T,
    cursor: impl Into<Option<CursorStyle>>,
    accept: impl Fn(Modifiers) -> bool + 'static,
    change: impl Fn(Drag<T>, &mut App) + 'static,
) -> impl IntoElement {
    drag_target(
        id.into(),
        initial,
        cursor.into(),
        |b| b,
        accept,
        move |d, _, cx| change(d, cx),
    )
}

fn drag_target<T: Copy + 'static>(
    id: ElementId,
    initial: T,
    cursor: Option<CursorStyle>,
    hit: impl FnOnce(Bounds<Pixels>) -> Bounds<Pixels> + 'static,
    accept: impl Fn(Modifiers) -> bool + 'static,
    on_change: impl Fn(Drag<T>, &mut gpui::Window, &mut App) + 'static,
) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let hit = window.insert_hitbox(hit(bounds), HitboxBehavior::Normal);
            let state = window.use_keyed_state(id, cx, |_, _| None::<Press<T>>);
            (hit, state)
        },
        move |bounds, (hit, state), window, _| {
            if let Some(cursor) = cursor {
                window.set_cursor_style(cursor, &hit);
            }
            let down = Rc::new(on_change);
            let pressed = state.clone();
            window.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
                if phase != DispatchPhase::Bubble
                    || e.button != MouseButton::Left
                    || !hit.is_hovered(w)
                    || !accept(e.modifiers)
                {
                    return;
                }
                let start = Drag {
                    initial,
                    delta: Point::default(),
                    precision_delta: Point::default(),
                    position: e.position,
                    bounds,
                    initial_modifiers: e.modifiers,
                    modifiers: e.modifiers,
                    phase: Phase::Begin,
                };
                Press::begin(&pressed, start, down.clone(), w, cx);
                cx.stop_propagation();
            });
            let moving = state.clone();
            window.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                if phase != DispatchPhase::Capture || moving.read(cx).is_none() {
                    return;
                }
                if lost_button(e) {
                    Press::cancel(&moving, w, cx);
                } else {
                    Press::advance(&moving, e.position, e.modifiers, Phase::Preview, w, cx);
                }
            });
            window.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                if phase == DispatchPhase::Capture
                    && e.button == MouseButton::Left
                    && state.read(cx).is_some()
                {
                    Press::advance(&state, e.position, e.modifiers, Phase::Commit, w, cx);
                }
            });
        },
    )
    .absolute()
    .inset_0()
}
