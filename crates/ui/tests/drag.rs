use gpui::{
    Context, Entity, InteractiveElement, IntoElement, Modifiers, MouseButton, ParentElement,
    Render, Styled, TestAppContext, VisualTestContext, Window, div, point, px, size,
};
use lightforest_ui::gestures::drag::{DragEvent, DragExt, DragHandle, DragPhase, DragStart};

struct Example {
    handle: DragHandle,
    events: Vec<DragEvent>,
}

impl Render for Example {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let child = div().id("child").size(px(50.)).on_drag_gesture(
            &self.handle,
            DragStart::Threshold,
            cx.listener(|view, event, _, _| view.events.push(*event)),
        );
        div().size_full().child(self.handle.tracker()).child(
            div()
                .id("parent")
                .size(px(100.))
                .child(child)
                .on_drag_gesture(
                    &self.handle,
                    DragStart::Immediate,
                    cx.listener(|view, event, _, _| view.events.push(*event)),
                ),
        )
    }
}

fn example(cx: &mut TestAppContext) -> (Entity<Example>, &mut VisualTestContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Example {
        handle: DragHandle::new(cx),
        events: Vec::new(),
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    (view, cx)
}

#[gpui::test]
fn innermost_target_tracks_motion_outside_its_bounds(cx: &mut TestAppContext) {
    let (view, cx) = example(cx);
    let origin = point(px(20.), px(10.));
    let outside = point(px(120.), px(130.));
    let keys = Modifiers::default();
    let shift = Modifiers {
        shift: true,
        ..keys
    };
    let left = MouseButton::Left;
    cx.simulate_mouse_down(origin, left, keys);
    cx.simulate_mouse_move(origin + point(px(2.), px(0.)), left, keys);
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert!(view.events.is_empty());
        assert_eq!(view.handle.active_id(cx), Some(&"child".into()));
        assert!(!view.handle.is_consumed(cx));
    });
    cx.simulate_mouse_move(outside, left, shift);
    cx.simulate_mouse_up(outside, left, keys);
    cx.update(|_, cx| {
        let view = view.read(cx);
        let [start, update, end] = view.events.as_slice() else {
            panic!("unexpected events {:?}", view.events);
        };
        assert_eq!(start.phase, DragPhase::Start);
        assert_eq!(start.position, origin);
        assert_eq!(start.modifiers, keys);
        assert_eq!(update.phase, DragPhase::Update);
        assert_eq!(update.displacement(), outside - origin);
        assert_eq!(update.bounds.size, size(px(50.), px(50.)));
        assert_eq!(update.modifiers, shift);
        assert_eq!(end.phase, DragPhase::End);
        assert_eq!(end.position, outside);
        assert!(view.handle.is_consumed(cx));
        assert!(view.handle.active_id(cx).is_none());
    });
}

#[gpui::test]
fn lost_button_cancels_but_abandon_silently_consumes_the_press(cx: &mut TestAppContext) {
    let (view, cx) = example(cx);
    let keys = Modifiers::default();
    let parent = point(px(80.), px(80.));
    let left = MouseButton::Left;
    cx.simulate_mouse_down(parent, left, keys);
    cx.simulate_mouse_move(parent, None, keys);
    cx.simulate_mouse_up(parent, left, keys);
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert_eq!(view.events.len(), 2);
        assert_eq!(view.events[0].phase, DragPhase::Start);
        assert_eq!(view.events[1].phase, DragPhase::Cancel);
        assert!(view.handle.is_consumed(cx));
    });
    cx.simulate_mouse_down(parent, left, keys);
    cx.update(|_, cx| {
        let handle = view.read(cx).handle.clone();
        assert_eq!(handle.active_id(cx), Some(&"parent".into()));
        handle.abandon(cx);
        assert!(handle.active_id(cx).is_none());
        assert!(handle.is_consumed(cx));
    });
    cx.simulate_keystrokes("escape");
    cx.simulate_mouse_up(parent, left, keys);
    cx.simulate_click(point(px(10.), px(10.)), keys);
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert_eq!(view.events.len(), 3);
        assert_eq!(view.events[2].phase, DragPhase::Start);
        assert!(!view.handle.is_consumed(cx));
    });
}
