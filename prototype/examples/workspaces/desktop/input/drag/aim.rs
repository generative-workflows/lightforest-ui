//! One pending offer per drag. Leaving a slot, bypassing assistance or
//! ending the gesture drops its timer. The timer never moves the region.
use super::{Context, Desktop, Drag, Instant, Rect};
use gpui::Task;

pub enum Aim {
    Waiting {
        slot: Rect,
        travel: f32,
        deadline: Instant,
        _timer: Task<()>,
    },
    Ready(Rect),
}

impl Aim {
    fn slot(&self) -> Rect {
        match self {
            Self::Waiting { slot, .. } | Self::Ready(slot) => *slot,
        }
    }
}

impl Drag {
    pub fn suggestion(
        &mut self,
        moved: Rect,
        step: f32,
        cx: &mut Context<Desktop>,
    ) -> Option<Rect> {
        let now = cx.background_executor().now();
        let settings = self.targets.settings();
        let passing = self.last_motion.is_some_and(|time| {
            let elapsed = (now - time).as_secs_f32();
            elapsed > 0. && step > settings.pass_through_speed * elapsed
        });
        if step > 0. {
            self.last_motion = Some(now);
        }

        // The source and neighbors are fixed for this gesture, so the same
        // landing rectangle identifies a fit even when the pointer jitters.
        let previous = self.aim.as_ref().map(Aim::slot);
        let r = self.frame;
        let origin = [r.x + r.w * 0.5, r.y + r.h * 0.5];
        let center = self
            .targets
            .pocket_near(moved, previous)
            .filter(|s| !s.contains(origin));
        let hover = self.targets.hover_offer(r, self.pointer, previous);
        let alternate = hover.and_then(|offer| offer.alternate);
        let candidate = center
            .filter(|_| alternate.is_none())
            .or_else(|| hover.map(|offer| offer.slot));
        let Some(slot) = candidate else {
            self.aim = None;
            return None;
        };
        let dwell = settings.hover_delay;
        if previous == Some(slot) {
            match &mut self.aim {
                Some(Aim::Ready(_)) => return Some(slot),
                Some(Aim::Waiting {
                    travel, deadline, ..
                }) => {
                    *travel += step;
                    if *travel > settings.hover_slop {
                        *travel = 0.;
                        *deadline = now + dwell;
                    }
                    return None;
                }
                None => {}
            }
        }
        // Switching sides of a visible gap should not restart the hover timer.
        let switching = matches!(self.aim, Some(Aim::Ready(active)) if alternate == Some(active));
        if switching || dwell.is_zero() || (center == Some(slot) && !passing) {
            self.aim = Some(Aim::Ready(slot));
            return Some(slot);
        }

        // While the pointer travels through one slot, extend its deadline
        // in place instead of creating a task for every mouse event.
        let mut delay = cx.background_executor().timer(dwell);
        let timer = cx.spawn(async move |owner, cx| {
            loop {
                delay.await;
                let remaining = owner.update(cx, |desktop, cx| {
                    let drag = desktop.drag.as_mut()?;
                    let Aim::Waiting {
                        slot: pending,
                        deadline,
                        ..
                    } = drag.aim.as_ref()?
                    else {
                        return None;
                    };
                    if *pending != slot {
                        return None;
                    }
                    let now = cx.background_executor().now();
                    if now < *deadline {
                        return Some(*deadline - now);
                    }
                    drag.aim = Some(Aim::Ready(slot));
                    drag.hint = Some(slot);
                    drag.blocked = None;
                    drag.guides = [None; 2];
                    cx.notify();
                    None
                });
                let Ok(Some(wait)) = remaining else { break };
                delay = cx.background_executor().timer(wait);
            }
        });
        self.aim = Some(Aim::Waiting {
            slot,
            travel: 0.,
            deadline: now + dwell,
            _timer: timer,
        });
        None
    }
}
