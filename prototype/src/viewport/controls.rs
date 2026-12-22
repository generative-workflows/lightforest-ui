use std::rc::Rc;

use gpui::{App, CursorStyle, Div, ElementId, ParentElement, Pixels, Point, Styled, div, px};

use super::{Interval, OrbitCamera, PanZoom};
use crate::gesture::{self, Drag, Modifier, Phase};

fn fractions(p: Point<Pixels>, width: Pixels, height: Pixels) -> [f32; 2] {
    [p.x / width.max(px(1.)), p.y / height.max(px(1.))]
}

fn travel<T>(d: Drag<T>) -> [f32; 2] {
    fractions(d.precision_delta, d.bounds.size.width, d.bounds.size.height)
}

fn layer<T: Copy + PartialEq + 'static>(
    id: ElementId,
    initial: T,
    require: Option<Modifier>,
    drag: impl Fn(Drag<T>) -> T + 'static,
    zoom: impl Fn(T, [f32; 2], f32) -> T + 'static,
    change: impl Fn(T, Phase, &mut App) + 'static,
) -> Div {
    let change = Rc::new(change);
    let send = change.clone();
    let cursor = require.is_none().then_some(CursorStyle::OpenHand);
    let handle = gesture::drag_when(
        id.clone(),
        initial,
        cursor,
        move |keys| require.is_none_or(|key| key.held(keys)),
        move |d, cx| {
            let next = match d.phase {
                Phase::Begin | Phase::Cancel => d.initial,
                _ => drag(d),
            };
            send(next, d.phase, cx);
        },
    );
    let wheel = gesture::zoom_for(
        id,
        initial,
        move |current, b, p, dy| {
            let at = fractions(p - b.origin, b.size.width, b.size.height);
            zoom(current, at, (dy / 240.).clamp(-6., 6.).exp2())
        },
        move |next, cx| change(next, Phase::Commit, cx),
    );
    div().absolute().inset_0().child(handle).child(wheel)
}

impl Interval {
    /// Zoom at the pointer and drag horizontally. Supply a modifier to leave
    /// unmodified presses available for seeking or editing.
    pub fn controls(
        self,
        id: impl Into<ElementId>,
        pan: Option<Modifier>,
        change: impl Fn(Self, Phase, &mut App) + 'static,
    ) -> Div {
        layer(
            id.into(),
            self,
            pan,
            |d| d.initial.pan(travel(d)[0]),
            |v, at, factor| v.zoom_at(at[0], factor),
            change,
        )
    }
}

impl PanZoom {
    /// Pan with plain drag (None) or require a modifier over another tool.
    pub fn controls(
        self,
        id: impl Into<ElementId>,
        pan: Option<Modifier>,
        change: impl Fn(Self, Phase, &mut App) + 'static,
    ) -> Div {
        layer(
            id.into(),
            self,
            pan,
            |d| d.initial.pan(travel(d)),
            Self::zoom_at,
            change,
        )
    }
}

impl OrbitCamera {
    /// Drag to rotate. Hold the chosen modifier at press time to pan instead.
    pub fn controls(
        self,
        id: impl Into<ElementId>,
        pan: Modifier,
        change: impl Fn(Self, Phase, &mut App) + 'static,
    ) -> Div {
        layer(
            id.into(),
            self,
            None,
            move |d| {
                let mut camera = d.initial;
                if pan.held(d.initial_modifiers) {
                    camera.view = camera.view.pan(travel(d));
                } else {
                    let p = d.precision_delta;
                    camera.orbit = camera.orbit.rotated([p.x.into(), p.y.into()]);
                }
                camera
            },
            |c, at, factor| Self {
                view: c.view.zoom_at(at, factor),
                ..c
            },
            change,
        )
    }
}
