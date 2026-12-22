use super::*;
use crate::{
    gesture::{Phase, drag},
    identity::mounted,
};
use gpui::{CursorStyle, div};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RailAction<K> {
    Toggle(K),
    /// The index is relative to the order at press time. Cancel restores the original slot.
    Reorder {
        key: K,
        index: usize,
        phase: Phase,
    },
}
impl Theme {
    /// A click toggles the drawer. Only a deliberate vertical move reorders a tab.
    pub fn navigation<K: Hash + Clone + PartialEq + 'static, E: IntoElement>(
        self,
        id: impl Into<ElementId>,
        tabs: &[K],
        selected: Option<&K>,
        render: impl Fn(&K) -> E,
        change: impl Fn(RailAction<K>, &mut App) + 'static,
    ) -> Stateful<Div> {
        let send = Rc::new(change);
        let pitch = self.rail_pitch();
        let len = tabs.len();
        self.rail()
            .id(id)
            .children(tabs.iter().enumerate().map(|(i, k)| {
                let send = send.clone();
                let key = k.clone();
                self.rail_item(item_id(k), Some(k) == selected, render(k))
                    .relative()
                    .child(mounted(move |w, cx| {
                        let moving = w.use_keyed_state("moving", cx, |_, _| false);
                        drag("reorder", (), CursorStyle::PointingHand, move |e, cx| {
                            let dy = f32::from(e.delta.y);
                            let emit = |index, phase, cx: &mut App| {
                                send(
                                    RailAction::Reorder {
                                        key: key.clone(),
                                        index,
                                        phase,
                                    },
                                    cx,
                                )
                            };
                            if e.phase == Phase::Begin {
                                moving.update(cx, |active, _| *active = false);
                                return;
                            }
                            if !*moving.read(cx) {
                                if e.phase == Phase::Cancel {
                                    return;
                                }
                                if dy.abs() < 4. {
                                    if e.phase == Phase::Commit && f32::from(e.delta.x).abs() < 4. {
                                        send(RailAction::Toggle(key.clone()), cx);
                                    }
                                    return;
                                }
                                moving.update(cx, |active, _| *active = true);
                                emit(i, Phase::Begin, cx);
                            }
                            let index = i
                                .saturating_add_signed((dy / pitch).round() as isize)
                                .min(len - 1);
                            emit(index, e.phase, cx);
                        })
                    }))
            }))
    }
    /// Keep the handle mounted when closed. Hosts retain the last active tab.
    pub fn drawer<E: IntoElement>(
        self,
        id: impl Into<ElementId>,
        width: f32,
        limits: std::ops::RangeInclusive<f32>,
        content: impl FnOnce() -> E,
        change: impl Fn(f32, Phase, &mut App) + 'static,
    ) -> Div {
        let min = limits.start().max(0.);
        let max = limits.end().max(min);
        row()
            .h_full()
            .flex_none()
            .when(width > 0., |d| {
                d.child(
                    column()
                        .h_full()
                        .child(content())
                        .w(px(width.clamp(min, max)))
                        .overflow_hidden(),
                )
            })
            .child(div().relative().h_full().w(px(6.)).child(drag(
                id,
                width,
                CursorStyle::ResizeLeftRight,
                move |e, cx| {
                    let dx = f32::from(e.delta.x);
                    let w = if e.phase == Phase::Cancel {
                        e.initial
                    } else {
                        drawer_width(e.initial, dx, min..=max)
                    };
                    change(w, e.phase, cx)
                },
            )))
    }
}

/// Project drag travel onto the open range. A small movement opens a
/// collapsed drawer at minimum width. Closing takes half that minimum.
pub fn drawer_width(initial: f32, delta: f32, limits: std::ops::RangeInclusive<f32>) -> f32 {
    let min = limits.start().max(0.);
    let max = limits.end().max(min);
    let requested = initial + delta;
    let threshold = if initial > 0. { min * 0.5 } else { 3. };
    if requested <= threshold {
        0.
    } else {
        requested.clamp(min, max)
    }
}
