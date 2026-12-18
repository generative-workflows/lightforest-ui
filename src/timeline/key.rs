//! Independent, time-ordered automation lanes.
use std::rc::Rc;

use gpui::{App, Div, ElementId, PathBuilder, canvas, div, prelude::*, px};

use crate::{
    gesture::Phase,
    mapping::point_handle_with,
    paint::{at, stroke},
    theme::CANVAS,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    pub time: u32,
    pub value: f32,
}

/// Hold the endpoints outside the lane. At a duplicate tick the last key wins.
pub fn key_value_at(keys: &[Key], time: u32, hold: bool) -> Option<f32> {
    let index = keys.partition_point(|key| key.time <= time);
    let first = keys.get(index.saturating_sub(1))?;
    if hold || index == 0 || index == keys.len() {
        return Some(first.value);
    }
    let second = keys[index];
    let t = (time - first.time) as f32 / (second.time - first.time) as f32;
    Some(first.value + (second.value - first.value) * t)
}

/// Positions are whole ticks. IDs stay attached to their controls when keys
/// are reordered by the host. A key can be moved in time and value together.
pub fn key_lane<K: Clone + Into<ElementId> + 'static>(
    keys: &[(K, Key)],
    duration: u32,
    color: u32,
    change: impl Fn(K, Key, Phase, &mut App) + 'static,
) -> Div {
    let span = duration.max(1) as f32;
    let point = |key: Key| (key.time as f32 / span, key.value.clamp(0., 1.));
    let points: Vec<_> = keys.iter().map(|(_, key)| point(*key)).collect();
    let change = Rc::new(change);
    let line = canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let mut path = PathBuilder::stroke(px(1.5));
            for (index, (x, y)) in points.into_iter().enumerate() {
                let p = b.origin
                    + at(
                        f32::from(b.size.width) * x,
                        f32::from(b.size.height) * (1. - y),
                    );
                if index == 0 {
                    path.move_to(p)
                } else {
                    path.line_to(p)
                }
            }
            stroke(w, path, color);
        },
    )
    .absolute()
    .inset_0();
    div()
        .size_full()
        .relative()
        .child(line)
        .children(keys.iter().map(|(id, key)| {
            let change = change.clone();
            let id = id.clone();
            point_handle_with(
                id.clone(),
                point(*key),
                diamond(color),
                move |(x, y), phase, cx| {
                    let time = ((x * span).round() as u32).min(duration);
                    change(id.clone(), Key { time, value: y }, phase, cx)
                },
            )
        }))
}
fn diamond(color: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |b, _, w, _| {
            let center = b.origin + at(7., 7.);
            for (r, ink) in [(7., CANVAS), (5.8, color)] {
                let mut path = PathBuilder::fill();
                path.move_to(center + at(0., -r));
                path.line_to(center + at(r, 0.));
                path.line_to(center + at(0., r));
                path.line_to(center + at(-r, 0.));
                path.close();
                stroke(w, path, ink)
            }
        },
    )
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hold_and_interpolation() {
        let keys = [
            Key {
                time: 5,
                value: 0.2,
            },
            Key {
                time: 15,
                value: 0.8,
            },
        ];
        assert_eq!(key_value_at(&keys, 0, false), Some(0.2));
        assert_eq!(key_value_at(&keys, 10, false), Some(0.5));
        assert_eq!(key_value_at(&keys, 10, true), Some(0.2));
        assert_eq!(key_value_at(&keys, 15, true), Some(0.8));
        assert_eq!(key_value_at(&[], 15, true), None);
    }
}
