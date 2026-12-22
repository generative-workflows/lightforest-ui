//! The sheet owns a single gesture even while a dragged clip leaves the
//! viewport. Only an out-of-bounds drag requests another frame.
use super::{
    TrackEvent,
    pointer::{Press, Surface},
};
use crate::{
    gesture::{Drag, Gestures, Phase, drag_region},
    timeline::{Edit, Operation, Take},
};
use gpui::{App, AppContext, Context, IntoElement, Window, px};
use std::{cell::OnceCell, rc::Rc, time::Instant};

type SendEvent = Rc<dyn Fn(TrackEvent, &mut App)>;

struct Session {
    surface: Surface,
    press: Press,
    last: Drag<()>,
    last_edit: Option<(crate::timeline::Change, Option<u32>)>,
    pending: bool,
    send: SendEvent,
}

impl Surface {
    pub fn input(
        self,
        rows: Rc<[Vec<Take>]>,
        selection: Rc<std::collections::HashSet<u64>>,
        frame: u32,
        send: SendEvent,
    ) -> impl IntoElement {
        let state = OnceCell::new();
        drag_region(
            "lane-input",
            (),
            None,
            |b| b,
            move |d, w, cx| {
                let slot = state.get_or_init(|| {
                    cx.new(|_| Session {
                        surface: self.clone(),
                        press: Press::Ignore,
                        last: d,
                        last_edit: None,
                        pending: false,
                        send: send.clone(),
                    })
                });
                slot.update(cx, |session, cx| {
                    if d.phase == Phase::Begin {
                        session.surface = self.clone();
                        session.last_edit = None;
                        session.press = self.start(d, &rows, &selection, frame, Gestures::app(cx));
                    }
                    session.last = d;
                    session.preview(w, cx);
                });
            },
        )
    }
}

impl Session {
    fn excess(&self) -> (f32, f32) {
        let d = self.last;
        if d.phase != Phase::Preview {
            return (0., 0.);
        }
        let outside = |n: f32, size: f32| n - n.clamp(0., size.max(0.));
        let p = d.position - d.bounds.origin;
        let x = outside(p.x.into(), d.bounds.size.width.into());
        let y = outside(p.y.into(), d.bounds.size.height.into());
        match self.press {
            Press::Clip {
                operation: Operation::Edit(Edit::Move),
                moved: true,
                ..
            } => (x, y),
            Press::Clip {
                operation: Operation::Edit(Edit::Slip),
                ..
            } => (0., 0.),
            Press::Range(..) | Press::Clip { moved: true, .. } => (x, 0.),
            _ => (0., 0.),
        }
    }

    fn preview(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(event) = self
            .press
            .event(&self.surface, self.last, Gestures::app(cx))
        {
            // Suppress repeated proposals at the same tick. Terminal phases
            // always reach the host, even if the last preview is identical.
            let repeated = match event {
                TrackEvent::Change(edit, Phase::Preview, guide) => {
                    self.last_edit.replace((edit, guide)) == Some((edit, guide))
                }
                _ => false,
            };
            if !repeated {
                (self.send)(event, cx);
            }
        }
        if self.pending || self.excess() == (0., 0.) {
            return;
        }
        self.pending = true;
        let before = Instant::now();
        let weak = cx.weak_entity();
        w.on_next_frame(move |w, cx| {
            if let Some(session) = weak.upgrade() {
                session.update(cx, |s, cx| {
                    s.pending = false;
                    if s.advance(before.elapsed().as_secs_f32().min(0.05), cx) {
                        s.preview(w, cx);
                    }
                })
            }
        });
    }

    fn advance(&mut self, seconds: f32, cx: &mut App) -> bool {
        let (x, y) = self.excess();
        let distance = |excess: f32| excess.clamp(-60., 60.) * 12. * seconds;
        let view = self.surface.view;
        let width = f64::from(self.last.bounds.size.width).max(1.);
        let next = view.pan(f64::from(distance(x)) * view.span() / width);
        self.surface.view = next;
        let scroll = &self.surface.scroll.0.borrow().base_handle;
        let mut offset = scroll.offset();
        let top = (offset.y - px(distance(y))).clamp(-scroll.max_offset().y, px(0.));
        let shifted = top != offset.y;
        if shifted {
            offset.y = top;
            scroll.set_offset(offset);
        }
        if shifted || next != view {
            // Even when we stay in the same row the list needs to be repainted.
            (self.send)(TrackEvent::Window(next), cx);
        }
        shifted || next != view
    }
}
