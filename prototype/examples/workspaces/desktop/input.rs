use super::*;
use gpui::{
    DispatchPhase, KeyDownEvent, Modifiers, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    Point, ScrollEvent, canvas,
};

mod drag;
pub use drag::Drag;

impl Desktop {
    pub fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let key = e.keystroke.key.as_str();
        if self.editor.is_some() {
            self.editor_key(key, w, cx);
            return;
        }
        if self.picker.is_some() {
            self.picker_key(key, w, cx);
            return;
        }
        if !self.focus.is_focused(w) && self.palette.is_none() && self.drag.is_none() {
            return;
        }
        if key == "escape" {
            if self.drag.is_some() {
                self.cancel()
            } else if self.palette.is_some() {
                self.palette = None;
            } else if self.space().maximized() {
                self.run(Command::Fullscreen, cx)
            } else if self.scratch {
                self.scratch = false
            } else {
                return;
            }
        } else if let Some(cmd) = shortcuts::command(&e.keystroke) {
            if !e.is_held
                || matches!(
                    cmd,
                    Command::Resize(_) | Command::Move(_) | Command::Focus(_) | Command::QuickSpawn
                )
            {
                self.run(cmd, cx)
            }
        } else if let Some(menu) = self.palette {
            let (n, step) = match menu {
                Palette::Spawn(_) => (NAMES.len(), 1),
                Palette::Actions => (palette::ACTIONS.len(), 1),
                Palette::Overview => (9, 3),
                Palette::Help => (1, 1),
            };
            match key {
                "up" => self.selected = (self.selected + n - step) % n,
                "down" => self.selected = (self.selected + step) % n,
                "left" | "right" => {
                    if let Palette::Spawn(_) = menu {
                        self.palette = Some(Palette::Spawn(key == "right"))
                    } else {
                        self.selected = (self.selected + if key == "left" { n - 1 } else { 1 }) % n;
                    }
                }
                "enter" => self.choose(
                    match menu {
                        Palette::Spawn(float) => Choice::Spawn(self.selected, float),
                        Palette::Overview => Choice::Command(Command::Switch(self.selected)),
                        Palette::Help => Choice::Dismiss,
                        Palette::Actions => Choice::Command(palette::ACTIONS[self.selected].0),
                    },
                    cx,
                ),
                _ => {
                    if let Ok(n @ 1..=9) = key.parse::<usize>()
                        && menu == Palette::Overview
                    {
                        self.run(Command::Switch(n - 1), cx)
                    }
                }
            }
        } else {
            return;
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn send_on_scroll(&mut self, e: &ScrollEvent, cx: &mut Context<Self>) {
        if self.editor.is_some()
            || self.picker.is_some()
            || self.palette.is_some()
            || self.drag.is_some()
        {
            return;
        }
        let delta = e.delta.pixel_delta(px(32.));
        let y = f32::from(delta.y);
        if y.abs() < 0.5 {
            return;
        }
        let d = if y < 0. { 1 } else { -1 };
        let now = Instant::now();
        if self
            .wheel
            .is_some_and(|t| now.duration_since(t).as_millis() < 145)
        {
            return;
        }
        self.wheel = Some(now);
        self.run(
            Command::Send((self.active as i32 + d).rem_euclid(9) as usize),
            cx,
        );
    }

    // Capture only workspace gestures before a nested knob, text field or camera sees them.
    pub fn events(cx: &Context<Self>) -> impl IntoElement + use<> {
        let owner = cx.weak_entity();
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let local = move |p: Point<Pixels>| {
                    [f32::from(p.x - b.origin.x), f32::from(p.y - b.origin.y)]
                };
                let down = owner.clone();
                w.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
                    if phase == DispatchPhase::Capture && b.contains(&e.position) {
                        let _ = down.update(cx, |s, cx| s.down(e, local(e.position), w, cx));
                    }
                });
                let wheel = owner.clone();
                w.on_mouse_event(move |e: &ScrollEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture
                        && b.contains(&e.position)
                        && e.modifiers.shift
                        && shortcuts::modified(&e.modifiers)
                        && !e.modifiers.control
                    {
                        let _ = wheel.update(cx, |s, cx| s.send_on_scroll(e, cx));
                        cx.stop_propagation();
                    }
                });
                let moving = owner.clone();
                w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture
                        || moving.upgrade().is_none_or(|v| v.read(cx).drag.is_none())
                    {
                        return;
                    }
                    let _ = moving.update(cx, |s, cx| {
                        if s.drag
                            .as_ref()
                            .is_some_and(|g| Some(g.button) != e.pressed_button)
                        {
                            s.cancel()
                        } else {
                            s.travel(local(e.position), e.modifiers, false, cx);
                        }
                        cx.stop_propagation();
                        cx.notify()
                    });
                });
                w.on_mouse_event(move |e: &MouseUpEvent, phase, _, cx| {
                    if phase != DispatchPhase::Capture {
                        return;
                    }
                    let _ = owner.update(cx, |s, cx| {
                        if s.drag.as_ref().is_some_and(|g| g.button == e.button) {
                            s.travel(local(e.position), e.modifiers, true, cx);
                            cx.stop_propagation();
                            cx.notify();
                        }
                    });
                });
            },
        )
        .absolute()
        .inset_0()
    }
}
