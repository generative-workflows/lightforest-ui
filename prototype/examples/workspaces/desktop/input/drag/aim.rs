//! The drag owns its timer. Leaving the gap, disabling snapping, or ending
//! the drag drops the pending task without leaving a window listener behind.
use super::{Context, Desktop, Drag, Rect};
use gpui::Task;
use std::time::Duration;

pub enum Aim {
    Waiting { slot: Rect, _timer: Task<()> },
    Ready(Rect),
}

impl Drag {
    pub fn suggestion(&mut self, moved: Rect, cx: &mut Context<Desktop>) -> Option<Rect> {
        let r = self.frame;
        let origin = [r.x + r.w * 0.5, r.y + r.h * 0.5];
        if let Some(slot) = self.targets.pocket(moved).filter(|r| !r.contains(origin)) {
            self.aim = None;
            return Some(slot);
        }
        // A grip may put the pointer well inside a gap while the center
        // of the dragged region is still outside it. Wait on that gap alone.
        let Some(slot) = self.targets.pocket_at(r, self.pointer) else {
            self.aim = None;
            return None;
        };
        match &self.aim {
            Some(Aim::Ready(target)) if *target == slot => return Some(slot),
            Some(Aim::Waiting { slot: target, .. }) if *target == slot => return None,
            _ => {}
        }
        let delay = cx.background_executor().timer(Duration::from_millis(180));
        let timer = cx.spawn(async move |owner, cx| {
            delay.await;
            let _ = owner.update(cx, |desktop, cx| {
                if let Some(drag) = &mut desktop.drag
                    && matches!(drag.aim, Some(Aim::Waiting {slot: target, ..}) if target == slot)
                {
                    drag.aim = Some(Aim::Ready(slot));
                    drag.hint = Some(slot);
                    drag.guides = [None; 2];
                    cx.notify();
                }
            });
        });
        self.aim = Some(Aim::Waiting {
            slot,
            _timer: timer,
        });
        None
    }
}
