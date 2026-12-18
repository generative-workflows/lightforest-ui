use super::{TimeWindow, TrackEvent, TrackTool, snapping::Alignment};
use crate::{
    gesture::{Drag, Gestures, Phase},
    timeline::{Change, Edit, Operation, Take},
};
use gpui::UniformListScrollHandle;

#[derive(Clone)]
pub struct Surface {
    pub view: TimeWindow,
    pub height: f32,
    pub tool: TrackTool,
    pub snap: u32,
    pub scroll: UniformListScrollHandle,
}

impl Surface {
    fn row(&self, d: &Drag<()>) -> isize {
        let scroll = self.scroll.0.borrow().base_handle.offset().y;
        let y = (d.position.y - d.bounds.origin.y).clamp(
            gpui::px(0.),
            (d.bounds.size.height - gpui::px(0.01)).max(gpui::px(0.)),
        );
        (f32::from(y - scroll) / self.height).floor() as isize
    }
    fn time(&self, d: &Drag<()>) -> u32 {
        self.view.frame(
            f32::from(d.position.x - d.bounds.origin.x) / f32::from(d.bounds.size.width).max(1.),
        )
    }
    pub fn start(
        &self,
        d: Drag<()>,
        rows: &[Vec<Take>],
        selection: &std::collections::HashSet<u64>,
        frame: u32,
        keys: Gestures,
    ) -> Press {
        let track = self.row(&d) as usize;
        let at = self.time(&d);
        let Some(row) = rows.get(track) else {
            return Press::Ignore;
        };
        if self.tool == TrackTool::Range {
            return Press::Range(track, at);
        }
        let width = f32::from(d.bounds.size.width);
        let x = f32::from(d.position.x - d.bounds.origin.x);
        for &take in super::layers(row, selection).rev() {
            let a = self.view.fraction(take.clip.start()) * width;
            let b = self.view.fraction(take.clip.end()) * width;
            if x < a || x >= b {
                continue;
            }
            if take.locked {
                return Press::Ignore;
            }
            let edge = crate::timeline::trim_width(b - a);
            let operation = match (x - a < edge, b - x <= edge, self.tool) {
                (true, _, TrackTool::Roll) => Operation::RollStart,
                (_, true, TrackTool::Roll) => Operation::RollEnd,
                (true, _, TrackTool::Ripple) => Operation::RippleStart,
                (_, true, TrackTool::Ripple) => Operation::RippleEnd,
                (true, _, _) => Operation::Edit(Edit::TrimStart),
                (_, true, _) => Operation::Edit(Edit::TrimEnd),
                (_, _, TrackTool::Slide) => Operation::Slide,
                _ if take.clip.source().is_some() && keys.slip.held(d.modifiers) => {
                    Operation::Edit(Edit::Slip)
                }
                _ => Operation::Edit(Edit::Move),
            };
            if d.modifiers.platform || d.modifiers.control {
                return Press::Toggle(take.id);
            }
            let alignment = Alignment::new(rows, selection, take, operation, frame);
            return Press::Clip {
                take,
                operation,
                alignment,
                moved: false,
                origin: self.view.start(),
            };
        }
        Press::Seek(frame)
    }
}

pub enum Press {
    Ignore,
    Toggle(u64),
    Seek(u32),
    Range(usize, u32),
    Clip {
        take: Take,
        operation: Operation,
        alignment: Alignment,
        moved: bool,
        origin: f64,
    },
}

impl Press {
    pub fn event(&mut self, surface: &Surface, d: Drag<()>, keys: Gestures) -> Option<TrackEvent> {
        let phase = d.phase;
        let fine = keys.single_frame.held(d.modifiers);
        let step = if fine { 0 } else { surface.snap };
        match self {
            Self::Ignore => None,
            Self::Toggle(id) => (phase == Phase::Begin).then_some(TrackEvent::Toggle(*id)),
            Self::Seek(frame) => Some(TrackEvent::Empty(
                if phase == Phase::Cancel {
                    *frame
                } else {
                    surface.time(&d)
                },
                phase,
            )),
            Self::Range(track, anchor) => {
                let end = surface.time(&d);
                Some(TrackEvent::Range(
                    *track,
                    (*anchor).min(end)..(*anchor).max(end),
                    phase,
                ))
            }
            Self::Clip {
                take,
                operation,
                alignment,
                moved,
                origin,
            } => {
                let dx = f64::from(d.delta.x);
                let dy = f64::from(d.delta.y);
                let moving = *operation == Operation::Edit(Edit::Move);
                *moved |= if moving {
                    dx.abs().max(dy.abs()) >= 3.
                } else {
                    dx != 0.
                };
                let ticks = surface.view.span() / f64::from(d.bounds.size.width).max(1.);
                let rows = if moving && *moved {
                    surface.row(&d) - take.track as isize
                } else {
                    0
                };
                let offset = dx * ticks + (surface.view.start() - *origin);
                let (delta, guide) = if !*moved || offset == 0. {
                    (0, None)
                } else {
                    alignment.align(offset, rows, ticks, step)
                };
                let change = Change {
                    id: take.id,
                    operation: *operation,
                    delta,
                    rows,
                };
                Some(TrackEvent::Change(change, phase, guide))
            }
        }
    }
}
