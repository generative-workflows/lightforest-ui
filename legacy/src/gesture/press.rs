//! A press owns its callback until one terminal event, even across a reflow.
use std::rc::Rc;

use gpui::{App, Entity, Modifiers, Pixels, Point, Subscription, Window};

use super::{Drag, Gestures, Phase};

type Change<T> = Rc<dyn Fn(Drag<T>, &mut Window, &mut App)>;
type Target<T> = Entity<Option<Press<T>>>;

pub struct Press<T> {
    start: Drag<T>,
    current: Drag<T>,
    change: Change<T>,
    _escape: Subscription,
    _release: Subscription,
}

impl<T: Copy + 'static> Press<T> {
    pub fn begin(
        target: &Target<T>,
        start: Drag<T>,
        change: Change<T>,
        w: &mut Window,
        cx: &mut App,
    ) {
        Self::cancel(target, w, cx);
        let weak = target.downgrade();
        let window = w.window_handle().window_id();
        let escape = cx.intercept_keystrokes(move |key, w, cx| {
            if key.keystroke.key == "escape"
                && w.window_handle().window_id() == window
                && let Some(target) = weak.upgrade()
            {
                Self::cancel(&target, w, cx);
                cx.stop_propagation();
            }
        });
        // The keyed state survives a redraw. Removing its last rendered target
        // releases it even if no subsequent pointer event reaches the window.
        let release = cx.observe_release_in(target, w, |slot, w, cx| {
            if let Some(press) = slot.take() {
                press.cancelled(w, cx);
            }
        });
        target.update(cx, |slot, _| {
            *slot = Some(Self {
                start,
                current: start,
                change: change.clone(),
                _escape: escape,
                _release: release,
            });
        });
        change(start, w, cx);
    }

    pub fn cancel(target: &Target<T>, w: &mut Window, cx: &mut App) {
        if let Some(press) = target.update(cx, |slot, _| slot.take()) {
            press.cancelled(w, cx);
        }
    }

    fn cancelled(self, w: &mut Window, cx: &mut App) {
        (self.change)(
            Drag {
                phase: Phase::Cancel,
                ..self.start
            },
            w,
            cx,
        );
    }

    pub fn advance(
        target: &Target<T>,
        position: Point<Pixels>,
        modifiers: Modifiers,
        phase: Phase,
        w: &mut Window,
        cx: &mut App,
    ) {
        let event = target.update(cx, |slot, cx| {
            let press = slot.as_mut()?;
            let scale = if Gestures::app(cx).precision.held(modifiers) {
                0.1
            } else {
                1.
            };
            let current = &mut press.current;
            current.precision_delta += (position - current.position) * scale;
            current.position = position;
            current.delta = position - press.start.position;
            current.modifiers = modifiers;
            current.phase = phase;
            let event = (press.change.clone(), *current);
            if phase == Phase::Commit {
                *slot = None;
            }
            Some(event)
        });
        if let Some((change, drag)) = event {
            change(drag, w, cx);
        }
    }
}
