//! A brief ease on discrete layout changes. Pointer drags always track directly.
use super::*;

pub struct Transition {
    start: Instant,
    previous: Vec<(Id, Rect)>,
    direction: f32,
}

impl Transition {
    pub fn new(previous: Vec<(Id, Rect)>, direction: i32) -> Self {
        Self {
            start: Instant::now(),
            previous,
            direction: direction.signum() as f32,
        }
    }
    pub fn sample(&self, positions: &mut Vec<(Id, Rect)>, width: f32) -> bool {
        let t = self.start.elapsed().as_secs_f32() / 0.145;
        if t >= 1. {
            return false;
        }
        let remaining = (1. - t).powi(3);
        if self.direction != 0. {
            let delta = self.direction * width;
            let mut outgoing = Vec::new();
            for &(id, mut old) in &self.previous {
                if !positions.iter().any(|(key, _)| *key == id) {
                    old.x -= delta * (1. - remaining);
                    outgoing.push((id, old));
                }
            }
            for (id, r) in positions.iter_mut() {
                if !self.previous.iter().any(|(key, _)| key == id) {
                    r.x += delta * remaining
                }
            }
            outgoing.append(positions);
            *positions = outgoing;
        } else {
            for (id, r) in positions {
                let from = self
                    .previous
                    .iter()
                    .find(|(key, _)| key == id)
                    .map(|v| v.1)
                    .unwrap_or_else(|| r.centered(r.w * 0.9, r.h * 0.9));
                r.x += (from.x - r.x) * remaining;
                r.y += (from.y - r.y) * remaining;
                r.w += (from.w - r.w) * remaining;
                r.h += (from.h - r.h) * remaining;
            }
        }
        true
    }
}
