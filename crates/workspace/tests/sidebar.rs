use gpui::{
    Context, IntoElement, Modifiers, MouseButton, ParentElement, Render,
    StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext, Window, div, point, px,
    size,
};
use lightforest_ui::gestures::drag::DragHandle;
use lightforest_ui::layout::row;
use lightforest_ui::theme::Theme;
use lightforest_workspace::sidebar::{Sidebar, rail_item, sidebar};

struct Host {
    state: Sidebar,
    drags: DragHandle,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::default();
        let rail = rail_item(&theme, "tool", self.state.is_open(), "A").on_click(cx.listener(
            |host, _, _, cx| {
                host.state.toggle();
                cx.notify();
            },
        ));
        row()
            .size_full()
            .child(self.drags.tracker())
            .child(sidebar(
                &theme,
                self.state,
                &self.drags,
                rail,
                || {
                    assert!(self.state.is_open());
                    div().size_full()
                },
                cx.listener(|host, state, _, cx| {
                    host.state = *state;
                    cx.notify();
                }),
            ))
            .child(div().flex_1().h_full())
    }
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

#[gpui::test]
fn drag_survives_redraws_and_escape_restores_the_preferred_width(cx: &mut TestAppContext) {
    let (host, cx) = cx.add_window_view(|_, cx| Host {
        state: Sidebar::default(),
        drags: DragHandle::new(cx),
    });
    let state = |cx: &mut VisualTestContext| cx.update(|_, cx| host.read(cx).state);
    let edge = |x| point(px(x), px(200.));
    let button = MouseButton::Left;
    let keys = Modifiers::default();
    cx.simulate_resize(size(px(1000.), px(600.)));
    draw(cx);
    let tool = point(px(28.), px(28.));
    cx.simulate_click(tool, keys);
    draw(cx);
    let opened = state(cx);
    assert!(opened.is_open());

    // The 46px rail, 4px outer gap, two borders and half the gutter take 54px.
    cx.simulate_mouse_down(edge(310.), button, keys);
    cx.simulate_mouse_move(edge(370.), button, keys);
    draw(cx);
    cx.simulate_mouse_up(edge(370.), button, keys);
    draw(cx);
    let resized = state(cx);
    assert_ne!(resized, opened);
    assert!(resized.is_open());

    // A narrower window temporarily caps the drawer at 280px.
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);
    cx.simulate_mouse_down(edge(334.), button, keys);
    cx.simulate_mouse_move(edge(280.), button, keys);
    draw(cx);
    assert_ne!(state(cx), resized);
    cx.simulate_mouse_move(edge(100.), button, keys);
    draw(cx);
    assert!(!state(cx).is_open());
    cx.simulate_keystrokes("escape");
    cx.simulate_mouse_up(edge(100.), button, keys);
    draw(cx);
    assert_eq!(state(cx), resized);

    cx.simulate_resize(size(px(1000.), px(600.)));
    draw(cx);
    cx.simulate_mouse_down(edge(370.), button, keys);
    cx.simulate_mouse_move(edge(100.), button, keys);
    draw(cx);
    cx.simulate_mouse_up(edge(100.), button, keys);
    draw(cx);
    assert!(!state(cx).is_open());
    cx.simulate_click(tool, keys);
    draw(cx);
    assert_eq!(state(cx), resized);
    cx.simulate_click(tool, keys);
    draw(cx);

    cx.simulate_mouse_down(edge(54.), button, keys);
    cx.simulate_mouse_move(edge(70.), button, keys);
    draw(cx);
    cx.simulate_mouse_up(edge(70.), button, keys);
    assert!(state(cx).is_open());
}
