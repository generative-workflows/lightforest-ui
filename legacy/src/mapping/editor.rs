//! Curves and color ramps share horizontal ordering, selection and gestures.
use super::*;
use crate::gesture::drag;
use std::{rc::Rc, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointError {
    Locked,
    MinimumCount,
    OutOfBounds,
    Duplicate,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Points<T> {
    values: Vec<(f32, T)>,
    selected: usize,
    lock_ends: bool,
    // Value edits preserve handle identity. Replacing the list retires outstanding presses.
    topology: Arc<()>,
}
impl<T> Points<T> {
    /// Keep the returned model in the owner and apply the values from edit callbacks.
    /// Constructing a fresh list or inserting/removing a point retires old handles.
    pub fn new(values: Vec<(f32, T)>) -> Option<Self> {
        if values.len() < 2
            || values.iter().any(|(x, _)| !(0.0..=1.0).contains(x))
            || values.windows(2).any(|p| p[0].0 >= p[1].0)
        {
            return None;
        }
        Some(Self {
            values,
            selected: 0,
            lock_ends: false,
            topology: Arc::new(()),
        })
    }
    pub fn values(&self) -> &[(f32, T)] {
        &self.values
    }
    pub fn selected(&self) -> usize {
        self.selected
    }
    pub fn value(&self) -> &T {
        &self.values[self.selected].1
    }
    pub fn lock_ends(mut self, locked: bool) -> Self {
        self.lock_ends = locked;
        self
    }
    fn locked(&self) -> bool {
        self.lock_ends && (self.selected == 0 || self.selected + 1 == self.values.len())
    }
    pub fn replace(&mut self, value: T) {
        if self.locked() {
            return;
        }
        self.values[self.selected].1 = value
    }
    pub fn delete(&mut self) -> Result<(), PointError> {
        if self.locked() {
            return Err(PointError::Locked);
        }
        if self.values.len() <= 2 {
            return Err(PointError::MinimumCount);
        }
        self.values.remove(self.selected);
        self.selected = self.selected.min(self.values.len() - 1);
        self.topology = Arc::new(());
        Ok(())
    }
    /// Inserting at an occupied position selects the existing point without overwriting it.
    pub fn insert(&mut self, x: f32, value: T) -> Result<(), PointError> {
        if !(0.0..=1.0).contains(&x) {
            return Err(PointError::OutOfBounds);
        }
        let pos = self.values.partition_point(|p| p.0 < x);
        if self.values.get(pos).is_some_and(|p| p.0 == x) {
            self.selected = pos;
            return Err(PointError::Duplicate);
        }
        if self.lock_ends && (pos == 0 || pos == self.values.len()) {
            return Err(PointError::Locked);
        }
        self.values.insert(pos, (x, value));
        self.selected = pos;
        self.topology = Arc::new(());
        Ok(())
    }
    fn reposition(&mut self, x: f32) {
        if self.locked() {
            return;
        }
        let i = self.selected;
        let lo = if i == 0 {
            0.
        } else {
            self.values[i - 1].0.next_up()
        };
        let hi = self.values.get(i + 1).map_or(1., |p| p.0.next_down());
        self.values[i].0 = x.clamp(lo, hi);
    }
}

impl Points<f32> {
    /// Normalize once on entry. Sample the returned values in the original
    /// units with domain_values when the edit is accepted.
    pub fn from_domain(points: &[(f32, f32)], axes: [crate::plot::Scale; 2]) -> Option<Self> {
        if axes
            .iter()
            .any(|s| s.min >= s.max || !(s.max - s.min).is_finite())
            || points.iter().any(|&(x, y)| {
                !(axes[0].min..=axes[0].max).contains(&x)
                    || !(axes[1].min..=axes[1].max).contains(&y)
            })
        {
            return None;
        }
        Self::new(
            points
                .iter()
                .map(|&(x, y)| (axes[0].normalize(x), axes[1].normalize(y)))
                .collect(),
        )
    }
    pub fn domain_values(
        &self,
        axes: [crate::plot::Scale; 2],
    ) -> impl Iterator<Item = (f32, f32)> + '_ {
        let [a, b] = axes;
        self.values
            .iter()
            .map(move |&(x, y)| (a.min + x * (a.max - a.min), b.min + y * (b.max - b.min)))
    }

    pub fn curve(
        &self,
        id: impl Into<ElementId>,
        mode: Interpolation,
        color: u32,
        change: impl Fn(Self, Phase, &mut App) + 'static,
    ) -> Div {
        self.editor(
            id,
            curve(self.values.clone(), mode, color),
            |y| *y,
            |_, y| y,
            |p, y| p.replace(y),
            change,
        )
    }
}
impl Points<u32> {
    pub fn ramp(
        &self,
        id: impl Into<ElementId>,
        mode: Interpolation,
        change: impl Fn(Self, Phase, &mut App) + 'static,
    ) -> Div {
        let values = self.values.clone();
        self.editor(
            id,
            ramp(values.clone(), mode),
            |_| 0.5,
            move |x, _| sample_ramp(&values, x, mode).unwrap_or_default(),
            |_, _| {},
            change,
        )
    }
}
impl<T: Clone + 'static> Points<T> {
    fn editor(
        &self,
        id: impl Into<ElementId>,
        picture: Div,
        y: impl Fn(&T) -> f32 + 'static,
        create: impl Fn(f32, f32) -> T + 'static,
        vertical: impl Fn(&mut Self, f32) + 'static,
        change: impl Fn(Self, Phase, &mut App) + 'static,
    ) -> Div {
        let id = id.into();
        let send = Rc::new(change);
        let add = send.clone();
        let old = self.clone();
        let vertical = Rc::new(vertical);
        let original = Rc::new(self.clone());
        picture
            .child(drag(
                (id.clone(), "insert"),
                (),
                CursorStyle::Crosshair,
                move |d, cx| {
                    let p = d.position - d.bounds.origin;
                    let x = (f32::from(p.x) / f32::from(d.bounds.size.width).max(1.)).clamp(0., 1.);
                    let y = (1. - f32::from(p.y) / f32::from(d.bounds.size.height).max(1.))
                        .clamp(0., 1.);
                    let mut next = old.clone();
                    if d.phase != Phase::Cancel {
                        let _ = next.insert(x, create(x, y));
                    }
                    add(next, d.phase, cx)
                },
            ))
            .child(crate::identity::mounted(move |w, cx| {
                let current = w.use_keyed_state((id.clone(), "handles"), cx, |_, _| {
                    (original.clone(), 0usize)
                });
                let generation = current.update(cx, |(points, generation), _| {
                    if !Arc::ptr_eq(&points.topology, &original.topology) {
                        *generation += 1;
                    }
                    *points = original.clone();
                    *generation
                });
                div()
                    .absolute()
                    .inset_0()
                    .id((id.clone(), generation.to_string()))
                    .children(original.values.iter().enumerate().map(|(i, (x, v))| {
                        let current = current.clone();
                        let send = send.clone();
                        let vertical = vertical.clone();
                        let old = original.clone();
                        let p = (*x, y(v));
                        let selected = original.selected == i;
                        let marker = div()
                            .size(px(if selected { 14. } else { 11. }))
                            .rounded_full()
                            .border_2()
                            .border_color(rgb(if selected { crate::theme::BRAND } else { INK }))
                            .bg(rgb(crate::theme::FIELD));
                        point_handle_with(
                            (id.clone(), i.to_string()),
                            p,
                            marker,
                            move |(x, y), phase, cx| {
                                let (latest, rev) = current.read(cx);
                                if *rev != generation {
                                    let value = (**latest).clone();
                                    send(value, Phase::Cancel, cx);
                                    return;
                                }
                                let mut next = (*old).clone();
                                if phase != Phase::Cancel {
                                    next.selected = i;
                                    next.reposition(x);
                                    vertical(&mut next, y)
                                }
                                send(next, phase, cx)
                            },
                        )
                    }))
            }))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn locked_curve_round_trips_custom_axes() {
        use crate::plot::Scale;
        let axes = [Scale { min: 0., max: 240. }, Scale { min: -2., max: 2. }];
        let values = [(0., -1.), (60., 1.), (240., -2.)];
        let mut p = Points::from_domain(&values, axes).unwrap().lock_ends(true);
        p.replace(1.);
        p.reposition(0.5);
        assert_eq!(p.delete(), Err(PointError::Locked));
        assert_eq!(p.domain_values(axes).collect::<Vec<_>>(), values);
    }
    #[test]
    fn ordered_points_keep_selection_when_neighbors_collide() {
        let mut p = Points::new(vec![(0., 1), (1., 3)]).unwrap();
        p.insert(0.5, 2).unwrap();
        assert_eq!(p.insert(0.5, 20), Err(PointError::Duplicate));
        assert_eq!(*p.value(), 2);
        p.reposition(1.);
        assert!(p.values()[1].0 < 1.);
        p.delete().unwrap();
        assert_eq!(p.delete(), Err(PointError::MinimumCount));
        assert_eq!(p.values(), &[(0., 1), (1., 3)])
    }
}
