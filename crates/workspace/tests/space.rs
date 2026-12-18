use std::time::Duration;

use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, Modifiers, MouseButton,
    ParentElement, Render, StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext,
    Window, div, point, px,
};
use lightforest_ui::theme::Theme;
use lightforest_workspace::layout::{Direction, Layout, Rect, RegionId};
use lightforest_workspace::space::{Space, space};

struct Counter(usize);

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("counter")
            .size_full()
            .on_click(cx.listener(|counter, _, _, _| counter.0 += 1))
    }
}

struct Host {
    state: Entity<Space>,
    regions: [(RegionId, Entity<Counter>); 2],
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(800.))
            .h(px(500.))
            .ml(px(30.))
            .mt(px(20.))
            .child(space(&self.state, &Theme::default()).regions(self.regions.clone()))
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn surface_intercepts_edits_and_keeps_content_live_across_redocking(cx: &mut TestAppContext) {
    let left = RegionId(1);
    let right = RegionId(2);
    let (host, cx) = cx.add_window_view(|window, cx| Host {
        state: Space::new(Layout::split(left, Direction::Right, right), window, cx),
        regions: [left, right].map(|id| (id, cx.new(|_| Counter(0)))),
    });
    draw(cx);
    let keys = Modifiers::default();
    let resize = Modifiers {
        alt: true,
        shift: true,
        ..keys
    };
    let button = MouseButton::Left;
    let start = point(px(350.), px(400.));
    let end = point(px(250.), px(280.));
    cx.simulate_click(start, keys);
    cx.simulate_mouse_down(start, button, resize);
    cx.simulate_mouse_move(end, button, resize);
    draw(cx);
    cx.simulate_keystrokes("escape");
    cx.simulate_mouse_up(end, button, keys);
    draw(cx);
    cx.update(|_, cx| {
        let host = host.read(cx);
        assert!(!host.state.read(cx).layout().floating(left));
        assert_eq!(host.regions[0].1.read(cx).0, 1);
    });
    cx.simulate_mouse_down(start, button, resize);
    cx.simulate_mouse_move(end, button, resize);
    cx.simulate_mouse_up(end, button, resize);
    draw(cx);
    cx.update(|_, cx| {
        let host = host.read(cx);
        let frame = host.state.read(cx).layout().floating_frame(left).unwrap();
        assert_eq!((frame.w, frame.h), (294., 372.));
    });
    let grip = point(px(181.), px(29.));
    let top = point(px(600.), px(27.));
    cx.simulate_mouse_down(grip, button, keys);
    cx.simulate_mouse_move(top, button, keys);
    draw(cx);
    cx.simulate_mouse_up(top, button, keys);
    draw(cx);
    cx.simulate_click(point(px(620.), px(120.)), keys);
    cx.update(|_, cx| {
        let host = host.read(cx);
        assert!(!host.state.read(cx).layout().floating(left));
        assert_eq!(host.regions[0].1.read(cx).0, 2);
        assert_eq!(host.regions[1].1.read(cx).0, 0);
    });
}

#[gpui::test]
fn fitting_requires_a_continuous_dwell_and_releases_on_motion(cx: &mut TestAppContext) {
    let [a, b] = [1, 2].map(RegionId);
    let mut layout = Layout::default();
    layout.float(
        a,
        Rect {
            x: 0.,
            y: 0.,
            w: 300.,
            h: 200.,
        },
    );
    layout.float(
        b,
        Rect {
            x: 500.,
            y: 280.,
            w: 240.,
            h: 180.,
        },
    );
    let (host, cx) = cx.add_window_view(|window, cx| Host {
        state: Space::new(layout.clone(), window, cx),
        regions: [a, b].map(|id| (id, cx.new(|_| Counter(0)))),
    });
    let origin = point(px(654.), px(309.));
    let target = point(px(350.), px(30.));
    let keys = Modifiers::default();
    let button = MouseButton::Left;
    // Horizontal travel from the target, followed by time spent there in ms.
    let cases: &[(&[(f32, u64)], f32)] = &[
        (&[(0., 349)], 180.),
        (&[(0., 350)], 200.),
        (&[(0., 200), (4., 150)], 200.),
        (&[(0., 150), (3., 150), (6., 150)], 180.),
        (&[(0., 350), (5., 0)], 180.),
        (&[(0., 350), (5., 350)], 200.),
    ];
    for &(steps, height) in cases {
        cx.update(|_, cx| {
            let space = host.read(cx).state.clone();
            space.update(cx, |state, cx| state.set_layout(layout.clone(), cx));
        });
        draw(cx);
        cx.simulate_mouse_down(origin, button, keys);
        let mut pointer = target;
        for &(dx, delay) in steps {
            pointer.x = target.x + px(dx);
            cx.simulate_mouse_move(pointer, button, keys);
            cx.run_until_parked();
            cx.executor().advance_clock(Duration::from_millis(delay));
            cx.run_until_parked();
        }
        cx.simulate_mouse_up(pointer, button, keys);
        cx.update(|_, cx| {
            let space = host.read(cx).state.read(cx);
            let frame = space.layout().floating_frame(b).unwrap();
            assert_eq!(frame.x, 304.);
            assert_eq!(frame.h, height, "steps {steps:?}");
        });
    }
}

#[gpui::test]
fn corner_reach_resizes_both_axes_and_leaves_the_interior_clickable(cx: &mut TestAppContext) {
    let [left, right] = [1, 2].map(RegionId);
    let (host, cx) = cx.add_window_view(|window, cx| Host {
        state: Space::new(Layout::split(left, Direction::Right, right), window, cx),
        regions: [left, right].map(|id| (id, cx.new(|_| Counter(0)))),
    });
    draw(cx);
    let keys = Modifiers::default();
    let button = MouseButton::Left;
    // The frame starts at (34, 24). A click 10px in belongs to the counter.
    cx.simulate_click(point(px(44.), px(34.)), keys);
    let start = point(px(47.), px(26.));
    let end = point(px(107.), px(66.));
    cx.simulate_mouse_down(start, button, keys);
    cx.simulate_mouse_move(end, button, keys);
    draw(cx);
    cx.simulate_mouse_up(end, button, keys);
    cx.update(|_, cx| {
        let host = host.read(cx);
        assert_eq!(host.regions[0].1.read(cx).0, 1);
        let frame = host.state.read(cx).layout().floating_frame(left).unwrap();
        assert_eq!((frame.x, frame.y, frame.w, frame.h), (60., 40., 334., 452.));
    });
}
