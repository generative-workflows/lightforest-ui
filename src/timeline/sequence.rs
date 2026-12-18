//! Integer project ticks. End points are exclusive. Source offsets and fades
//! use the same time base. IDs, track ordering and metadata stay with the host.
use std::num::NonZeroU32;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Unit {
    Frames,
    Seconds(NonZeroU32),
}
fn frame_digits(rate: NonZeroU32) -> usize {
    (rate.get() - 1).checked_ilog10().unwrap_or(0).max(1) as usize + 1
}
impl Unit {
    /// Absolute clock label. Ruler ticks use the shorter format below.
    pub fn timecode(self, tick: u32) -> String {
        let Self::Seconds(rate) = self else {
            return tick.to_string();
        };
        let seconds = tick / rate;
        let remainder = tick % rate;
        let width = frame_digits(rate);
        format!(
            "{:02}:{:02}:{:02}:{remainder:0width$}",
            seconds / 3600,
            seconds / 60 % 60,
            seconds % 60
        )
    }

    pub fn format(self, tick: u32) -> String {
        match self {
            Self::Frames => tick.to_string(),
            Self::Seconds(rate) => {
                let fps = rate.get();
                let digits = frame_digits(rate);
                format!("{}:{:0digits$}", tick / fps, tick % fps)
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Edit {
    Move,
    TrimStart,
    TrimEnd,
    Slip,
    FadeIn,
    FadeOut,
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Source {
    pub offset: u32,
    pub duration: u32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Clip {
    start: u32,
    end: u32,
    source: Option<Source>,
    fade_in: u32,
    fade_out: u32,
}
impl Clip {
    pub fn new(start: u32, end: u32, source: Option<Source>) -> Option<Self> {
        if end <= start || source.is_some_and(|s| s.duration.saturating_sub(s.offset) < end - start)
        {
            return None;
        }
        Some(Self {
            start,
            end,
            source,
            fade_in: 0,
            fade_out: 0,
        })
    }
    pub fn start(self) -> u32 {
        self.start
    }
    pub fn end(self) -> u32 {
        self.end
    }
    pub fn duration(self) -> u32 {
        self.end - self.start
    }
    pub fn source(self) -> Option<Source> {
        self.source
    }
    pub fn fades(self) -> (u32, u32) {
        (self.fade_in, self.fade_out)
    }
    pub fn layer(self, time: u32) -> Option<(u32, f32)> {
        if !(self.start..self.end).contains(&time) {
            return None;
        }
        let elapsed = time - self.start;
        let ramp = |n: u32, d: u32| {
            if d == 0 {
                1.
            } else {
                (n as f32 / d as f32).min(1.)
            }
        };
        Some((
            self.source.map_or(0, |s| s.offset) + elapsed,
            ramp(elapsed, self.fade_in).min(ramp(self.end - time, self.fade_out)),
        ))
    }
    pub fn edit(mut self, edit: Edit, delta: i64, duration: u32) -> Self {
        if duration < self.end {
            return self;
        }
        let shift = |n: u32| i64::from(n).saturating_add(delta).clamp(0, u32::MAX.into()) as u32;
        let len = self.duration();
        match edit {
            Edit::Move => {
                self.start = shift(self.start).min(duration - len);
                self.end = self.start + len;
            }
            Edit::Slip => {
                if let Some(source) = &mut self.source {
                    source.offset = shift(source.offset).min(source.duration - len);
                }
            }
            Edit::TrimStart => {
                let min = self
                    .source
                    .map_or(0, |s| self.start.saturating_sub(s.offset));
                let next = shift(self.start).clamp(min, self.end - 1);
                if let Some(s) = &mut self.source {
                    s.offset =
                        (i64::from(s.offset) + i64::from(next) - i64::from(self.start)) as u32;
                }
                self.start = next;
            }
            Edit::TrimEnd => {
                let max = self.source.map_or(duration, |s| {
                    duration.min(self.start.saturating_add(s.duration - s.offset))
                });
                self.end = shift(self.end).clamp(self.start + 1, max);
            }
            Edit::FadeIn => self.fade_in = shift(self.fade_in).min(len - self.fade_out),
            Edit::FadeOut => {
                self.fade_out = i64::from(self.fade_out)
                    .saturating_sub(delta)
                    .clamp(0, (len - self.fade_in).into()) as u32
            }
        }
        let total = self.fade_in + self.fade_out;
        if total > self.duration() {
            self.fade_in =
                (self.duration() as f64 * self.fade_in as f64 / total as f64).round() as u32;
            self.fade_out = self.duration() - self.fade_in;
        }
        self
    }
    /// A protected lane rejects only newly occupied time. Existing overlaps
    /// survive shrinking, slipping and changes to fades.
    pub fn occupies_new_time(self, previous: Self, other: Self) -> bool {
        let left = self.start.max(other.start);
        let right = self.end.min(other.end);
        left < right && (left < previous.start || right > previous.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_trim_fades_and_slip() {
        let clip = Clip::new(
            10,
            30,
            Some(Source {
                offset: 4,
                duration: 29,
            }),
        )
        .unwrap();
        let left = clip.edit(Edit::TrimStart, -20, 100);
        assert_eq!(left.start(), 6);
        assert_eq!(left.layer(15), clip.layer(15));
        assert_eq!(clip.edit(Edit::TrimEnd, 80, 100).end(), 35);
        assert_eq!(clip.edit(Edit::Slip, 15, 100).layer(10), Some((9, 1.)));
        assert_eq!(clip.layer(30), None);
        let faded = clip
            .edit(Edit::FadeIn, 10, 100)
            .edit(Edit::FadeOut, -10, 100);
        assert_eq!(faded.edit(Edit::TrimEnd, -14, 100).fades(), (3, 3));
    }
    #[test]
    fn trimming_inside_an_overlap_is_safe() {
        let old = Clip::new(0, 40, None).unwrap();
        let other = Clip::new(25, 55, None).unwrap();
        assert!(
            !old.edit(Edit::TrimEnd, -5, 60)
                .occupies_new_time(old, other)
        );
        assert!(old.edit(Edit::Move, 1, 60).occupies_new_time(old, other));
    }
    #[test]
    fn extreme_deltas_never_invert_ranges() {
        for edit in [
            Edit::Move,
            Edit::TrimStart,
            Edit::TrimEnd,
            Edit::FadeIn,
            Edit::FadeOut,
            Edit::Slip,
        ] {
            for delta in [i64::MIN, -1, 0, 1, i64::MAX] {
                let clip = Clip::new(1, 6, None).unwrap().edit(edit, delta, 10);
                assert!(clip.start() < clip.end() && clip.end() <= 10);
            }
        }
        assert_eq!(
            Unit::Seconds(NonZeroU32::new(120).unwrap()).format(132),
            "1:012"
        )
    }
}
