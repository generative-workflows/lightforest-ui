//! Find targets once per drag. Screen pixels, rather than ticks, define the
//! distance where an edge catches a guide and the distance where it lets go.
use std::collections::HashSet;

use crate::timeline::{Edit, Operation, Take};

#[derive(Default)]
pub struct Alignment {
    edges: Vec<(usize, i64)>,
    targets: Vec<Vec<i64>>,
    held: Option<(i64, i64)>,
}

impl Alignment {
    pub fn new(
        rows: &[Vec<Take>],
        selection: &HashSet<u64>,
        take: Take,
        op: Operation,
        frame: u32,
    ) -> Self {
        let moving = op == Operation::Edit(Edit::Move);
        let group = moving && selection.contains(&take.id);
        let mut edges = vec![];
        let mut targets = vec![];
        for (row, takes) in rows.iter().enumerate() {
            let mut times = vec![i64::from(frame)];
            for t in takes {
                let (a, b) = (i64::from(t.clip.start()), i64::from(t.clip.end()));
                if t.id == take.id || (group && selection.contains(&t.id)) {
                    match op {
                        Operation::Edit(Edit::TrimStart) => edges.push((row, a)),
                        Operation::Edit(Edit::TrimEnd) => edges.push((row, b)),
                        Operation::Edit(Edit::Move) => edges.extend([(row, a), (row, b)]),
                        _ => {}
                    }
                } else {
                    times.extend([a, b]);
                }
            }
            times.sort_unstable();
            times.dedup();
            targets.push(times)
        }
        Self {
            edges,
            targets,
            held: None,
        }
    }

    pub fn align(
        &mut self,
        delta: f64,
        row_shift: isize,
        ticks_per_pixel: f64,
        step: u32,
    ) -> (i64, Option<u32>) {
        let grid = f64::from(step.max(1));
        let base = (delta / grid).round() as i64 * i64::from(step.max(1));
        if step == 0 {
            self.held = None;
            return (base, None);
        }
        let mut best = None;
        let mut nearest = f64::INFINITY;
        for &(row, edge) in &self.edges {
            let Some(times) = row
                .checked_add_signed(row_shift)
                .and_then(|i| self.targets.get(i))
            else {
                continue;
            };
            let point = edge as f64 + delta;
            let ix = times.partition_point(|&v| (v as f64) < point);
            for &time in &times[ix.saturating_sub(1)..(ix + 1).min(times.len())] {
                let distance = (point - time as f64).abs();
                // Never pull a stationary clip sideways when the press just selects it.
                if time == edge {
                    continue;
                }
                if distance < nearest && distance <= 6. * ticks_per_pixel {
                    nearest = distance;
                    best = Some((time, edge))
                }
            }
            if let Some((held, from)) = self.held
                && from == edge
                && (held as f64 - point).abs() <= 9. * ticks_per_pixel
                && times.binary_search(&held).is_ok()
            {
                best = Some((held, edge));
                break;
            }
        }
        self.held = best;
        best.map_or((base, None), |(target, edge)| {
            (target - edge, Some(target as u32))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guides_catch_hold_release_and_bypass() {
        let mut a = Alignment {
            edges: vec![(0, 34)],
            targets: vec![vec![43], vec![47]],
            held: None,
        };
        let ticks = 120. / 434.;
        for x in [27., 35., 41.] {
            assert_eq!(a.align(x * ticks, 0, ticks, 1), (9, Some(43)));
        }
        assert_eq!(a.align(42. * ticks, 0, ticks, 1), (12, None));
        assert_eq!(a.align(44. * ticks, 1, ticks, 1), (13, Some(47)));
        assert_eq!(a.align(44. * ticks, 1, ticks, 0), (12, None));
    }
}
