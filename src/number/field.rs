//! One controlled editor, in display units, using the same scrubber and
//! expression entry as the lower-level kit pieces.
use std::rc::Rc;

use gpui::{App, ClipboardItem, ElementId, IntoElement, RenderOnce, Window, div, prelude::*, px};

use super::{expression, stepped};
use crate::{
    gesture::{Gestures, Phase},
    theme::Theme,
};

#[derive(Clone, Copy, Debug)]
pub struct Range {
    min: f32,
    max: f32,
    step: f32,
}
impl Range {
    pub fn new(min: f32, max: f32, step: f32) -> Option<Self> {
        (min.is_finite()
            && max.is_finite()
            && min < max
            && step.is_finite()
            && step > 0.
            && (max - min).is_finite())
        .then_some(Self { min, max, step })
    }
    pub const PERCENT: Self = Self {
        min: 0.,
        max: 100.,
        step: 1.,
    };
    pub fn quantize(self, value: f32) -> f32 {
        if value.is_nan() || value <= self.min {
            return self.min;
        }
        if value >= self.max {
            return self.max;
        }
        let n = ((f64::from(value) - f64::from(self.min)) / f64::from(self.step)).round();
        ((f64::from(self.min) + n * f64::from(self.step)) as f32).clamp(self.min, self.max)
    }
    pub fn fraction(self, value: f32) -> f32 {
        (self.quantize(value) - self.min) / (self.max - self.min)
    }
}

type Update = Rc<dyn Fn(f32, Phase, &mut App)>;

#[derive(IntoElement)]
pub struct NumberField {
    id: ElementId,
    value: f32,
    range: Range,
    reset: f32,
    change: Update,
    theme: Option<Theme>,
}
impl NumberField {
    pub fn new(
        id: impl Into<ElementId>,
        range: Range,
        value: f32,
        reset: f32,
        change: impl Fn(f32, Phase, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            range,
            value: range.quantize(value),
            reset: range.quantize(reset),
            change: Rc::new(change),
            theme: None,
        }
    }

    /// Override the app theme for both the slider and its text editor.
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = Some(theme);
        self
    }
}
impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            range,
            value,
            reset,
            change,
            theme,
        } = self;
        let theme = theme.unwrap_or_else(|| Theme::app(cx));
        let active = window.use_keyed_state((id.clone(), "scrubbing"), cx, |_, _| false);
        let drag = active.clone();
        let scroll = active.clone();
        let scrub = change.clone();
        let wheel = change.clone();
        let keys = change.clone();
        let text = value.to_string();
        let slider = theme.slider(
            (id.clone(), "drag"),
            range.fraction(value),
            text.clone(),
            move |p, phase, cx| {
                if phase != Phase::Preview {
                    drag.update(cx, |held, _| *held = phase == Phase::Begin);
                }
                scrub(
                    range.quantize(range.min + (range.max - range.min) * p),
                    phase,
                    cx,
                )
            },
        );
        // The inner scrubber consumes the bubble phase. Focus on capture
        // so a single press also routes subsequent keys to this field.
        let handle = window.use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle());
        let focus = handle.read(cx).clone();
        let control = div()
            .id((id.clone(), "keys"))
            .w_full()
            .track_focus(&focus)
            .capture_any_mouse_down(move |event, w, cx| {
                if event.button == gpui::MouseButton::Left && event.click_count == 1 {
                    w.focus(&focus, cx)
                }
            })
            .on_scroll(move |e, _, cx| {
                if !Gestures::app(cx).wheel_step.held(e.modifiers) {
                    return;
                }
                if *scroll.read(cx) {
                    cx.stop_propagation();
                    return;
                }
                let delta = f32::from(e.delta.pixel_delta(px(16.)).y);
                if delta != 0. {
                    wheel(
                        range.quantize(value + delta.signum() * range.step),
                        Phase::Commit,
                        cx,
                    );
                    cx.stop_propagation()
                }
            })
            .on_key_down(move |e, _, cx| {
                let mods = e.keystroke.modifiers;
                let key = e.keystroke.key.as_str();
                let next = if mods.control || mods.platform {
                    match key {
                        "c" => {
                            cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
                            None
                        }
                        "v" => cx
                            .read_from_clipboard()
                            .and_then(|item| item.text())
                            .and_then(|text| expression(&text, &[]))
                            .map(|v| v as f32),
                        _ => return,
                    }
                } else if key == "backspace" {
                    Some(reset)
                } else if let Some(next) =
                    stepped(key, mods.shift, value, (range.min, range.max, range.step))
                {
                    Some(next)
                } else {
                    return;
                };
                if let Some(n) = next.filter(|n| n.is_finite())
                    && !*active.read(cx)
                {
                    keys(range.quantize(n), Phase::Commit, cx);
                }
                cx.stop_propagation()
            })
            .child(slider);
        theme.editable_number(id, text, control, move |v, cx| {
            change(range.quantize(v), Phase::Commit, cx)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fractional_range() {
        let range = Range::new(-1., 1., 0.125).unwrap();
        assert_eq!(range.quantize(0.24), 0.25);
        assert_eq!(range.fraction(-0.25), 0.375);
        assert_eq!(range.quantize(2.), 1.);
        assert!(Range::new(1., 0., 1.).is_none());
        assert!(Range::new(0., 1., 0.).is_none());
    }
}
