use std::ops::Range;

/// Keep fractions across wheel events. Only the time selected for an edit
/// and the labels on the ruler need to land on whole ticks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimeWindow {
    start: f64,
    span: f64,
    duration: u32,
}

impl TimeWindow {
    pub fn new(duration: u32, range: Range<u32>) -> Self {
        let duration = duration.max(1);
        let start = range.start.min(duration - 1);
        Self {
            start: start.into(),
            span: (range.end.clamp(start + 1, duration) - start).into(),
            duration,
        }
    }
    pub fn duration(self) -> u32 {
        self.duration
    }
    pub fn start(self) -> f64 {
        self.start
    }
    pub fn span(self) -> f64 {
        self.span
    }
    pub fn range(self) -> Range<u32> {
        self.frame(0.)..self.frame(1.)
    }
    pub fn fraction(self, tick: u32) -> f32 {
        ((f64::from(tick) - self.start) / self.span) as f32
    }
    pub fn frame(self, fraction: f32) -> u32 {
        (self.start + f64::from(fraction.clamp(0., 1.)) * self.span).round() as u32
    }
    pub fn zoom(self, at: f32, delta: f32) -> Self {
        let factor = (-f64::from(delta) * 0.005).clamp(-4., 4.).exp();
        let span =
            (self.span * factor).clamp(f64::from(self.duration.min(8)), f64::from(self.duration));
        let start = self.start + f64::from(at.clamp(0., 1.)) * (self.span - span);
        Self {
            start: start.clamp(0., f64::from(self.duration) - span),
            span,
            ..self
        }
    }
    pub fn pan(self, ticks: f64) -> Self {
        Self {
            start: (self.start + ticks).clamp(0., f64::from(self.duration) - self.span),
            ..self
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zoom_keeps_anchor_across_small_events_and_pan_clamps() {
        let view = TimeWindow::new(120, 0..120);
        for at in [0., 0.25, 0.5, 0.9, 1.] {
            let zoomed = view.zoom(at, 100.);
            let split = (0..10).fold(zoomed, |v, _| v.zoom(at, 1.));
            assert!((split.span() - zoomed.zoom(at, 10.).span()).abs() < 1e-9);
            assert_eq!(split.range(), zoomed.zoom(at, 10.).range());
            assert_eq!(split.frame(at), view.frame(at));
            assert_eq!(zoomed.pan(-100.).range().start, 0);
            assert_eq!(zoomed.pan(100.).range().end, 120);
            assert_eq!(zoomed.zoom(at, -10000.), view);
        }
        assert_eq!(TimeWindow::new(1, 3..9).zoom(0., 100.).range(), 0..1);
        assert_eq!(TimeWindow::new(u32::MAX, 0..u32::MAX).frame(1.), u32::MAX);
    }
}
