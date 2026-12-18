//! Numeric display, relative dragging, keyboard steps and text entry.

mod expression;
mod field;

use crate::{identity::mounted, theme::*};
use gpui::{App, Div, ElementId, Entity, MouseButton, prelude::*, px, rgb};
use gpui_base::{
    Input,
    input::{InputEvent, InputState},
};
use std::rc::Rc;

pub use expression::expression;
pub use field::{NumberField, Range};

type Session = Option<Entity<InputState>>;

/// The caller translates display units to model units. Invalid entries are discarded.
pub fn editable_number(
    id: impl Into<ElementId>,
    text: String,
    control: impl IntoElement,
    commit: impl Fn(f32, &mut App) + 'static,
) -> impl IntoElement {
    let id = id.into();
    let control = control.into_any_element();
    mounted(move |_, cx| Theme::app(cx).editable_number(id, text, control, commit))
}

impl Theme {
    /// Keep the slider's local palette and height when switching to text entry.
    pub fn editable_number(
        self,
        id: impl Into<ElementId>,
        text: String,
        control: impl IntoElement,
        commit: impl Fn(f32, &mut App) + 'static,
    ) -> impl IntoElement {
        let id = id.into();
        let control = gpui::div().w_full().child(control);
        mounted(move |window, cx| {
            let state = window.use_keyed_state((id, "edit"), cx, |_, _| None::<Entity<InputState>>);
            if let Some(input) = state.read(cx) {
                let cancel = state.clone();
                return row()
                    .w_full()
                    .h(px(self.height))
                    .px(px(10.))
                    .bg(rgb(self.control))
                    .text_color(rgb(self.foreground))
                    .capture_key_down(move |e, _, cx| {
                        if e.keystroke.key == "escape" {
                            cancel.update(cx, |s, cx| {
                                *s = None;
                                cx.notify();
                            });
                            cx.stop_propagation();
                        }
                    })
                    .child(Input::new(input));
            }
            let commit = Rc::new(commit);
            control.capture_any_mouse_down(move |e, window, cx| {
                if e.button != MouseButton::Left || e.click_count != 2 {
                    return;
                }
                cx.stop_propagation();
                state.update(cx, |s: &mut Session, cx| {
                    let input = cx.new(|cx| InputState::new(window, cx));
                    let commit = commit.clone();
                    cx.subscribe(&input, move |s, input, event: &InputEvent, cx| {
                        if !matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur)
                            || s.as_ref() != Some(&input)
                        {
                            return;
                        }
                        *s = None;
                        if let Some(value) =
                            expression(input.read(cx).value().as_ref(), &[]).map(|n| n as f32)
                            && value.is_finite()
                        {
                            commit(value, cx);
                        }
                        cx.notify();
                    })
                    .detach();
                    input.update(cx, |input, cx| {
                        input.set_value(text.clone(), window, cx);
                        input.focus(window, cx);
                        input.select_all(window, cx);
                    });
                    *s = Some(input);
                    cx.notify();
                });
            })
        })
    }
}

/// A click becomes a numeric drag once it passes the movement threshold.
/// The gesture supplies the same precision-adjusted travel as sliders and knobs.
#[derive(Default)]
pub struct Scrub {
    moved: bool,
}
impl Scrub {
    pub fn moved(&self) -> bool {
        self.moved
    }

    pub fn update(&mut self, drag: &crate::gesture::Drag<f32>, min: f32, max: f32) -> Option<f32> {
        if !min.is_finite()
            || !max.is_finite()
            || min >= max
            || !(max - min).is_finite()
            || !drag.initial.is_finite()
        {
            return None;
        }
        let travel = f32::from(drag.precision_delta.x);
        let width = f32::from(drag.bounds.size.width);
        if width <= 0. || !width.is_finite() || !travel.is_finite() {
            return None;
        }
        self.moved |= travel.abs() >= 3.;
        self.moved
            .then(|| (drag.initial + travel / width * (max - min)).clamp(min, max))
    }
}

/// Key steps for a focused slider. The host owns quantization and history.
pub fn stepped(
    key: &str,
    shift: bool,
    value: f32,
    (min, max, step): (f32, f32, f32),
) -> Option<f32> {
    Range::new(min, max, step)?;
    if !value.is_finite() {
        return None;
    }
    let arrow = if shift { 10. } else { 1. };
    let steps = match key {
        "left" | "down" => -arrow,
        "right" | "up" => arrow,
        "pagedown" => -10.,
        "pageup" => 10.,
        "home" => return Some(min),
        "end" => return Some(max),
        _ => return None,
    };
    Some((value + steps * step).clamp(min, max))
}

/// Use the parent cell's height. The fill covers the entire cell, including
/// the inset beside the digits. A plain text entry has no fill.
pub fn number_cell(scale: f32, panel: bool, fill: Option<f32>, scrubbing: bool) -> Div {
    Theme::default().number_cell(scale, panel, fill, scrubbing)
}

impl Theme {
    pub fn number_cell(self, scale: f32, panel: bool, fill: Option<f32>, scrubbing: bool) -> Div {
        let CellFill {
            idle,
            hover,
            active,
        } = if panel {
            self.panel_fill
        } else {
            self.inline_fill
        };
        self.scaled(scale)
            .type_style(TextStyle::Mono)
            .flex()
            .flex_row()
            .items_center()
            .group("numeric-cell")
            .relative()
            .h_full()
            .flex_1()
            .overflow_hidden()
            .px(px(10. * scale))
            .text_color(rgb(self.foreground))
            .when(!panel, |d| d.bg(rgb(self.field)))
            .when_some(fill, |d, amount| {
                d.child(
                    gpui::div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .h_full()
                        .w(gpui::relative(amount.clamp(0., 1.)))
                        .bg(rgb(if scrubbing { active } else { idle }))
                        .when(!scrubbing, |f| {
                            f.group_hover("numeric-cell", |style| style.bg(rgb(hover)))
                        }),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gesture::{Drag, Phase};
    #[test]
    fn invalid_bounds_are_rejected() {
        for range in [(1., 0., 1.), (0., 1., 0.), (f32::NAN, 1., 1.)] {
            assert_eq!(stepped("right", false, 0., range), None);
            assert_eq!(stepped("home", false, 0., range), None);
        }
    }

    #[test]
    fn scrub_uses_adjusted_travel_and_remembers_a_drag() {
        let mut e = Drag {
            initial: 50.,
            delta: Default::default(),
            precision_delta: Default::default(),
            position: Default::default(),
            bounds: Default::default(),
            initial_modifiers: Default::default(),
            modifiers: Default::default(),
            phase: Phase::Preview,
        };
        e.bounds.size.width = px(100.);
        let mut drag = Scrub::default();
        e.precision_delta.x = px(20.);
        assert_eq!(drag.update(&e, 100., 0.), None);
        assert_eq!(drag.update(&e, 0., f32::NAN), None);
        assert!(!drag.moved());
        e.precision_delta.x = px(2.);
        assert_eq!(drag.update(&e, 0., 100.), None);
        e.delta.x = px(30.);
        e.precision_delta.x = px(21.);
        assert_eq!(drag.update(&e, 0., 100.), Some(71.));
        e.precision_delta.x = px(0.);
        assert_eq!(drag.update(&e, 0., 100.), Some(50.));
        assert!(drag.moved());
    }
}
