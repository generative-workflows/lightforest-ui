//! Local, read-only pointer sampling for an overlay.
use gpui::{
    AvailableSpace, Bounds, DispatchPhase, Div, ElementId, HitboxBehavior, MouseExitEvent,
    MouseMoveEvent, Pixels, Point, canvas, div, prelude::*,
};

/// Position within the display. X and Y run from 0 to 1, starting at the top left.
/// Width and height are logical pixels, useful for aspect ratios and distance tests.
#[derive(Clone, Copy, Debug)]
pub struct Probe {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Probe {
    fn local(bounds: Bounds<Pixels>, mouse: Point<Pixels>) -> Option<Self> {
        let width = f32::from(bounds.size.width);
        let height = f32::from(bounds.size.height);
        if width <= 0. || height <= 0. || !bounds.contains(&mouse) {
            return None;
        }
        let local = mouse - bounds.origin;
        Some(Self {
            x: f32::from(local.x) / width,
            y: f32::from(local.y) / height,
            width,
            height,
        })
    }

    /// Index of an equally spaced column, including the rightmost edge.
    pub fn bin(self, count: usize) -> Option<usize> {
        count
            .checked_sub(1)
            .map(|last| ((self.x * count as f32) as usize).min(last))
    }
}

pub fn inspect(id: ElementId, render: impl FnOnce(Option<Probe>) -> Div + 'static) -> Div {
    div().absolute().inset_0().overflow_hidden().child(
        canvas(
            move |bounds, w, cx| {
                let hit = w.insert_hitbox(bounds, HitboxBehavior::Normal);
                let cursor = w.use_keyed_state((id, "probe"), cx, |_, _| None::<Point<Pixels>>);
                let sample = cursor.read(cx).and_then(|p| Probe::local(bounds, p));
                let mut content = render(sample).into_any_element();
                content.prepaint_as_root(
                    bounds.origin,
                    bounds.size.map(AvailableSpace::Definite),
                    w,
                    cx,
                );
                (content, hit, cursor)
            },
            |_, (mut content, hit, cursor), w, cx| {
                content.paint(w, cx);
                let moving = cursor.clone();
                w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                    if phase == DispatchPhase::Capture {
                        let next = hit.is_hovered(w).then_some(e.position);
                        if *moving.read(cx) != next {
                            moving.write(cx, next);
                        }
                    }
                });
                w.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture && cursor.read(cx).is_some() {
                        cursor.write(cx, None);
                    }
                });
            },
        )
        .size_full(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    #[test]
    fn sample_is_relative_to_the_clipped_inset_display() {
        let origin = point(px(50.), px(100.));
        let bounds = Bounds::new(origin, size(px(200.), px(50.)));
        let p = Probe::local(bounds, point(px(100.), px(125.))).unwrap();
        assert_eq!((p.x, p.y), (0.25, 0.5));
        assert_eq!(p.bin(4), Some(1));
        assert_eq!(p.bin(0), None);
        assert_eq!(Probe { x: 1., ..p }.bin(4), Some(3));
        assert!(Probe::local(bounds, point(px(20.), px(130.))).is_none());
        assert!(Probe::local(Bounds::new(origin, size(px(0.), px(20.))), origin).is_none());
    }
}
