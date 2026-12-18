use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

use gpui::{App, AppContext, Entity, EntityId, Window};

struct Clock {
    budget: Duration,
    spent: Duration,
    tick: Option<Instant>,
    waiting: HashSet<EntityId>,
}
impl Clock {
    fn new(budget: Duration) -> Self {
        Self {
            budget,
            spent: Duration::ZERO,
            tick: None,
            waiting: HashSet::new(),
        }
    }
    fn sample<T>(&mut self, tick: Instant, sample: impl FnOnce() -> T) -> Option<T> {
        if self.tick.replace(tick) != Some(tick) {
            self.spent = Duration::ZERO;
        }
        if self.spent >= self.budget {
            return None;
        }
        let start = Instant::now();
        let value = sample();
        self.spent += start.elapsed();
        Some(value)
    }
}

/// A cooperative drawing budget shared by a group of live views in one window.
/// Keep the root on the owner. Pass child handles down while building a view.
/// A slow callback can use up the budget but cannot be interrupted mid-call.
#[derive(Clone)]
pub struct FrameScope {
    clock: Entity<Clock>,
    active: bool,
}
impl FrameScope {
    pub fn new(budget: Duration, cx: &mut App) -> Self {
        Self {
            clock: cx.new(|_| Clock::new(budget)),
            active: !budget.is_zero(),
        }
    }

    /// Pausing a branch pauses all of its descendants. Siblings keep updating.
    pub fn child(&self, active: bool) -> Self {
        Self {
            clock: self.clock.clone(),
            active: self.active && active,
        }
    }

    pub fn spent(&self, cx: &App) -> Duration {
        self.clock.read(cx).spent
    }

    /// Subscribe the rendering view for one more frame. Nested displays share
    /// one request per group. Hidden branches stop by skipping this call.
    pub fn poll<T>(&self, window: &Window, cx: &mut App, sample: impl FnOnce() -> T) -> Option<T> {
        if !self.active {
            return None;
        }
        self.clock.update(cx, |clock, cx| {
            if clock.waiting.is_empty() {
                let weak = cx.weak_entity();
                window.on_next_frame(move |_, cx| {
                    let _ = weak.update(cx, |clock, cx| {
                        clock.tick = None;
                        for view in clock.waiting.drain() {
                            App::notify(cx, view);
                        }
                    });
                });
            }
            clock.waiting.insert(window.current_view());
            clock.sample(clock.tick.unwrap_or_else(Instant::now), sample)
        })
    }

    /// Use a caller-supplied clock instead of subscribing to window frames.
    /// Pass the same tick to all displays in the group.
    pub fn run<T>(
        &self,
        tick: Instant,
        visible: bool,
        cx: &mut App,
        sample: impl FnOnce() -> T,
    ) -> Option<T> {
        if !self.active || !visible {
            return None;
        }
        self.clock.update(cx, |clock, _| clock.sample(tick, sample))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_budgets_reset_at_the_next_tick() {
        let tick = Instant::now();
        let mut disabled = Clock::new(Duration::ZERO);
        let mut active = Clock::new(Duration::from_secs(1));
        assert_eq!(disabled.sample(tick, || panic!()), None::<()>);
        assert_eq!(active.sample(tick, || 42), Some(42));
        active.spent = active.budget;
        assert_eq!(active.sample(tick, || panic!()), None::<()>);
        assert_eq!(
            active.sample(tick + Duration::from_millis(8), || 5),
            Some(5)
        );
    }

    #[cfg(feature = "capture")]
    #[gpui::test]
    fn nested_displays_inherit_pause_and_the_same_budget(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            let root = FrameScope::new(Duration::from_millis(1), cx);
            let tick = Instant::now();
            let nested = root.child(true).child(true);
            assert_eq!(
                root.child(false).child(true).run(tick, true, cx, || 1),
                None
            );
            assert_eq!(nested.run(tick, false, cx, || 8), None);
            assert_eq!(nested.run(tick, true, cx, || 2), Some(2));
            root.clock.update(cx, |clock, _| clock.spent = clock.budget);
            assert_eq!(nested.run(tick, true, cx, || 3), None);
            assert_eq!(root.run(tick, true, cx, || 4), None);
            assert_eq!(
                nested.run(tick + Duration::from_millis(8), true, cx, || 5),
                Some(5)
            );
        });
    }
}
