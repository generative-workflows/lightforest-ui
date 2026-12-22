use super::Clip;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Falloff {
    Linear,
    Smooth,
    EqualPower,
}
impl Falloff {
    fn weight(self, t: f32) -> f32 {
        match self {
            Self::Linear => t,
            Self::Smooth => t * t * (3. - 2. * t),
            Self::EqualPower => (t * std::f32::consts::FRAC_PI_2).sin(),
        }
    }
}

/// An explicit transition at a cut. The host chooses whether two clips share
/// a lane. No transition is created by merely touching or trimming an edge.
#[derive(Clone, Copy, Debug)]
pub struct Transition {
    start: u32,
    end: u32,
    curve: Falloff,
}
impl Transition {
    pub fn start(self) -> u32 {
        self.start
    }
    pub fn end(self) -> u32 {
        self.end
    }
    pub fn limits(left: Clip, right: Clip) -> Option<(u32, u32)> {
        if left.end() != right.start() {
            return None;
        }
        let head = right.source().map_or(u32::MAX, |s| s.offset);
        let tail = left
            .source()
            .map_or(u32::MAX, |s| s.duration - s.offset - left.duration());
        Some((
            (left.duration() - left.fades().0).min(head),
            (right.duration() - right.fades().1).min(tail),
        ))
    }
    pub fn new(left: Clip, right: Clip, before: u32, after: u32, curve: Falloff) -> Option<Self> {
        let (head, tail) = Self::limits(left, right)?;
        if before > head || after > tail || before.max(after) == 0 {
            return None;
        }
        Some(Self {
            start: left.end() - before,
            end: left.end() + after,
            curve,
        })
    }
    /// Passive overlay on the preview. Edge and body gestures still reach the clips.
    pub fn curves(self) -> impl gpui::IntoElement {
        use crate::paint::{at, stroke};
        use gpui::{canvas, prelude::*, px};
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let width = f32::from(b.size.width);
                let height = f32::from(b.size.height);
                for reverse in [false, true] {
                    let mut path = gpui::PathBuilder::stroke(px(1.));
                    for i in 0..=24 {
                        let t = i as f32 / 24.;
                        let y = self.curve.weight(if reverse { 1. - t } else { t });
                        let point = b.origin + at(t * width, (1. - y) * height);
                        if i == 0 {
                            path.move_to(point)
                        } else {
                            path.line_to(point)
                        }
                    }
                    stroke(w, path, crate::theme::INK);
                }
            },
        )
        .size_full()
    }
    /// Outgoing and incoming audio weights. For source-over video, keep
    /// the outgoing layer opaque beneath the incoming layer.
    pub fn weights(self, tick: u32) -> Option<(f32, f32)> {
        if !(self.start..self.end).contains(&tick) {
            return None;
        }
        let t = (tick - self.start) as f32 / (self.end - self.start) as f32;
        Some((self.curve.weight(1. - t), self.curve.weight(t)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeline::Source;
    #[test]
    fn transition_respects_media_handles() {
        let a = Clip::new(
            0,
            10,
            Some(Source {
                offset: 0,
                duration: 13,
            }),
        )
        .unwrap();
        let b = Clip::new(
            10,
            20,
            Some(Source {
                offset: 2,
                duration: 12,
            }),
        )
        .unwrap();
        assert_eq!(Transition::limits(a, b), Some((2, 3)));
        assert!(Transition::new(a, b, 3, 3, Falloff::Smooth).is_none());
        let t = Transition::new(a, b, 2, 2, Falloff::EqualPower).unwrap();
        let (l, r) = t.weights(10).unwrap();
        assert!((l * l + r * r - 1.).abs() < 1e-5);
        assert_eq!(t.weights(12), None);
    }
}
