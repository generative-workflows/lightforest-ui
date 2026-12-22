//! Capture the neighbors and travel limits once, before the first drag frame.
use super::{Direction, GAP, Id, Rect, Space};
use std::collections::HashMap;

pub struct SharedDivider {
    axis: usize,
    members: HashMap<Id, (Rect, Direction)>,
    limits: [f32; 2],
    split: Option<(Id, Direction)>,
    area: Rect,
}

impl Space {
    /// Only the portion facing another region acts as a shared handle.
    pub fn shared_divider(
        &self,
        id: Id,
        edge: Direction,
        point: [f32; 2],
        area: Rect,
    ) -> Option<SharedDivider> {
        let frames = self.layout(area, GAP);
        let frame = frames.iter().find(|(key, _)| *key == id)?.1;
        let axis = usize::from(!edge.horizontal());
        let span = |r: Rect| {
            if axis == 0 {
                (r.y, r.y + r.h)
            } else {
                (r.x, r.x + r.w)
            }
        };
        let across = edge.opposite();
        let near = frame.edge(edge);
        let far = near + if edge.leading() { -GAP } else { GAP };
        // The hit area extends into the gutter. At a junction sample
        // just inside the grabbed edge, never a diagonal neighbor.
        let (start, end) = span(frame);
        let at = point[1 - axis].clamp(start, (end - 0.5).max(start));
        let mut sides = Vec::new();
        let mut facing = false;
        for &(key, r) in &frames {
            let (start, end) = span(r);
            let dir = if (r.edge(edge) - near).abs() < 0.5 {
                edge
            } else if (r.edge(across) - far).abs() < 0.5 {
                facing |= (start..end).contains(&at);
                across
            } else {
                continue;
            };
            sides.push((start, end, key, r, dir));
        }
        if !facing {
            return None;
        }

        // Merge overlapping spans, so a long edge connects a stack but a
        // separate row on the same line stays independent.
        sides.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut members = HashMap::new();
        let mut limit = f32::NEG_INFINITY;
        let mut split = None;
        for (start, end, key, r, dir) in sides {
            if start >= limit {
                if members.contains_key(&id) {
                    break;
                }
                members.clear();
                split = None;
            }
            limit = limit.max(end);
            members.insert(key, (r, dir));
            if split.is_none() && !self.floating(key) {
                split = Some((key, dir));
            }
        }
        let fixed = frames
            .into_iter()
            .filter_map(|(key, r)| (!members.contains_key(&key)).then_some(r))
            .collect::<Vec<_>>();
        let mut limits = [f32::NEG_INFINITY, f32::INFINITY];
        for &(r, dir) in members.values() {
            let [lo, hi] = r.resize_limits(dir, area, fixed.iter().copied());
            limits = [limits[0].max(lo), limits[1].min(hi)];
        }
        Some(SharedDivider {
            axis,
            members,
            limits,
            split,
            area,
        })
    }

    /// Apply the total pointer delta to the layout at press, just like a tile resize.
    pub fn resize_divider(&mut self, divider: &SharedDivider, delta: [f32; 2]) {
        let d = delta[divider.axis];
        if !d.is_finite() || d == 0. {
            return;
        }
        if let Some((id, dir)) = divider.split
            && !self
                .floats
                .iter()
                .any(|key| divider.members.contains_key(key))
        {
            self.tiles.resize(id, dir, d, divider.area);
            return;
        }
        let d = d.clamp(divider.limits[0], divider.limits[1]);
        if d == 0. {
            return;
        }

        // A floating view may occupy a reserved slot. Keep the existing
        // split if it moves exactly the requested edges and no others.
        if let Some((id, dir)) = divider.split {
            let mut candidate = self.tiles.clone();
            candidate.resize(id, dir, d, divider.area);
            let before = self.tiled_frames(divider.area, GAP);
            let after = candidate.layout(divider.area, GAP);
            let matches = before.iter().zip(after).all(|(&(key, r), (_, next))| {
                let wanted = divider
                    .members
                    .get(&key)
                    .map_or(r, |&(_, dir)| r.with_edge_delta(dir, d));
                (wanted.x - next.x).abs() < 0.001
                    && (wanted.y - next.y).abs() < 0.001
                    && (wanted.w - next.w).abs() < 0.001
                    && (wanted.h - next.h).abs() < 0.001
            });
            if matches {
                self.tiles = candidate;
            } else {
                // A partial divider cannot be represented by the tree.
                // Reserve just the affected slots, leaving other tiles intact.
                let focus = self.focus;
                for (key, r) in before {
                    if divider.members.contains_key(&key) {
                        self.lift(key, r);
                    }
                }
                self.focus = focus;
            }
        }
        for key in &self.floats {
            if let Some(&(r, dir)) = divider.members.get(key) {
                self.frames.insert(*key, r.with_edge_delta(dir, d));
            }
        }
    }
}
