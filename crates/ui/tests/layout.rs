// GPUI records layout debug selectors only in debug builds.
#![cfg(debug_assertions)]

use gpui::{
    Bounds, Context, Div, InteractiveElement, IntoElement, Modifiers, ParentElement, Pixels,
    Render, ScrollDelta, ScrollEvent, ScrollHandle, ScrollStrategy, StatefulInteractiveElement,
    Styled, TestAppContext, UniformListScrollHandle, VisualTestContext, Window, div, point, px,
    size,
};
use lightforest_ui::layout::{
    Columns, column, grid, native::virtual_rows, observe_layout, row, scroll, stack,
};

struct Example<F>(F);

impl<F: Fn() -> Div + 'static> Render for Example<F> {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        (self.0)()
    }
}

fn draw(cx: &mut TestAppContext, build: impl Fn() -> Div + 'static) -> &mut VisualTestContext {
    let (_, window) = cx.add_window_view(|_, _| Example(build));
    window.update(|window, cx| window.draw(cx).clear(cx));
    window
}

#[gpui::test]
fn rows_and_columns_respect_explicit_spacing(cx: &mut TestAppContext) {
    let window = draw(cx, || {
        column().gap(px(8.)).child(div().h(px(10.))).child(
            row()
                .gap(px(4.))
                .child(div().size(px(20.)))
                .child(div().size(px(10.)).debug_selector(|| "second".into())),
        )
    });
    assert_eq!(
        window.debug_bounds("second").unwrap().origin,
        point(px(24.), px(23.))
    );
}

fn cells(cx: &mut TestAppContext, columns: Columns, width: f32) -> [Bounds<Pixels>; 3] {
    let names = ["a", "b", "c"];
    let window = draw(cx, move || {
        div().w(px(width)).h(px(100.)).child(
            grid(columns)
                .w_full()
                .gap(px(8.))
                .children(names.map(|name| div().debug_selector(|| name.into()))),
        )
    });
    names.map(|name| window.debug_bounds(name).unwrap())
}

#[gpui::test]
fn fixed_columns_preserve_empty_tracks(cx: &mut TestAppContext) {
    let items = cells(cx, Columns::Fixed(4), 424.);
    assert_eq!(items[0].size.width, px(100.));
    assert_eq!(items[2].origin, point(px(216.), px(0.)));
}

#[gpui::test]
fn auto_fit_uses_local_width_gap_and_item_count(cx: &mut TestAppContext) {
    let auto = Columns::AutoFit {
        min_width: px(100.),
    };
    let wide = cells(cx, auto, 616.);
    assert_eq!(wide[0].size.width, px(200.));
    let two = cells(cx, auto, 208.);
    assert_eq!(two[1].origin.x, px(108.));
    assert_eq!(two[2].origin, point(px(0.), px(54.)));
    let one = cells(cx, auto, 207.);
    assert_eq!(one[1].origin, point(px(0.), px(36.)));
    assert_eq!(one[2].bottom(), px(100.));
    assert_eq!(cells(cx, auto, 70.)[0].size.width, px(70.));
}

#[gpui::test]
fn stack_layers_share_bounds_and_support_edge_offsets(cx: &mut TestAppContext) {
    let window = draw(cx, || {
        div().child(
            stack()
                .w(px(160.))
                .h(px(100.))
                .child(div().size_full().debug_selector(|| "base".into()))
                .child(
                    div()
                        .absolute()
                        .right(px(4.))
                        .bottom(px(6.))
                        .size(px(12.))
                        .debug_selector(|| "badge".into()),
                ),
        )
    });
    assert_eq!(
        window.debug_bounds("base").unwrap().size,
        size(px(160.), px(100.))
    );
    assert_eq!(
        window.debug_bounds("badge").unwrap().origin,
        point(px(144.), px(82.))
    );
}

#[gpui::test]
fn finished_containers_keep_their_layout_and_accept_listeners(cx: &mut TestAppContext) {
    let window = draw(cx, || {
        stack()
            .w(px(240.))
            .h(px(80.))
            .child(
                grid(Columns::AutoFit {
                    min_width: px(100.),
                })
                .child(div())
                .child(div().debug_selector(|| "cell".into()))
                .into_div()
                .id("grid")
                .on_scroll(|_, _, _| {}),
            )
            .into_div()
            .debug_selector(|| "stack".into())
    });
    let stack = window.debug_bounds("stack").unwrap();
    let cell = window.debug_bounds("cell").unwrap();
    assert_eq!(stack.size, size(px(240.), px(80.)));
    assert_eq!(cell.origin, stack.origin + point(px(120.), px(0.)));
}

#[gpui::test]
fn observation_tracks_only_the_projection_and_precedes_input(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Example {
        left: f32,
        width: f32,
        readings: Vec<Pixels>,
        clicks: Vec<Option<Pixels>>,
    }

    impl Render for Example {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let target = div()
                .id("target")
                .w(px(self.width))
                .h(px(20.))
                .debug_selector(|| "target".into())
                .on_click(cx.listener(|view, _, _, _| {
                    view.clicks.push(view.readings.last().copied());
                }));
            row().pl(px(self.left)).child(observe_layout(
                target,
                |bounds| bounds.size.width,
                cx.listener(|view, width, _, _| view.readings.push(*width)),
            ))
        }
    }

    let (view, cx) = cx.add_window_view(|_, _| Example {
        width: 80.,
        ..Default::default()
    });
    for (left, width) in [(0., 80.), (20., 80.), (20., 120.)] {
        cx.update(|window, cx| {
            view.update(cx, |view, cx| {
                view.left = left;
                view.width = width;
                cx.notify();
            });
            window.draw(cx).clear(cx);
        });
        let bounds = cx.debug_bounds("target").unwrap();
        assert_eq!(bounds.left(), px(left));
        assert_eq!(bounds.size, size(px(width), px(20.)));
        cx.simulate_click(bounds.center(), Modifiers::default());
    }
    cx.update(|_, cx| {
        let view = view.read(cx);
        assert_eq!(view.readings, [px(80.), px(120.)]);
        assert_eq!(view.clicks, [Some(px(80.)), Some(px(80.)), Some(px(120.))]);
    });
}

#[gpui::test]
fn scrolling_moves_content_and_preserves_the_observed_viewport(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct List {
        viewports: Vec<Bounds<Pixels>>,
        rows: Vec<Bounds<Pixels>>,
    }

    impl Render for List {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let row = observe_layout(
                div().id("row").flex_none().h(px(240.)),
                |b| b,
                cx.listener(|list, bounds, _, _| list.rows.push(*bounds)),
            );
            let viewport = scroll("list").w(px(120.)).h(px(60.)).child(row);
            div().p(px(10.)).child(observe_layout(
                viewport,
                |b| b,
                cx.listener(|list, bounds, _, _| list.viewports.push(*bounds)),
            ))
        }
    }

    let (view, cx) = cx.add_window_view(|_, _| List::default());
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.simulate_event(ScrollEvent {
        position: point(px(40.), px(40.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-20.))),
        ..Default::default()
    });
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.update(|_, cx| {
        let list = view.read(cx);
        assert_eq!(
            list.viewports,
            [Bounds::new(
                point(px(10.), px(10.)),
                size(px(120.), px(60.))
            )]
        );
        assert_eq!(
            list.rows.iter().map(|b| b.top()).collect::<Vec<_>>(),
            [px(10.), px(-10.)]
        );
    });
}

#[gpui::test]
fn scroll_has_a_bounded_viewport(cx: &mut TestAppContext) {
    let handle = ScrollHandle::new();
    let tracked = handle.clone();
    draw(cx, move || {
        div().w(px(160.)).h(px(100.)).child(
            scroll("items")
                .track_scroll(&tracked)
                .child(div().flex_none().w(px(220.)).h(px(180.))),
        )
    });
    assert_eq!(handle.max_offset(), point(px(60.), px(80.)));
}

#[gpui::test]
fn virtual_rows_builds_only_the_requested_window(cx: &mut TestAppContext) {
    let handle = UniformListScrollHandle::new();
    let tracked = handle.clone();
    let window = draw(cx, move || {
        div().w(px(160.)).h(px(60.)).child(
            virtual_rows("items", 10_000, |index, _, _| {
                assert!(
                    matches!(index, 0..=2 | 9_997..=9_999),
                    "built offscreen row {index}"
                );
                div()
                    .id(index)
                    .h(px(20.))
                    .debug_selector(move || format!("row-{index}"))
            })
            .track_scroll(&tracked),
        )
    });
    assert_eq!(window.debug_bounds("row-0").unwrap().top(), px(0.));
    assert_eq!(window.debug_bounds("row-2").unwrap().bottom(), px(60.));

    handle.scroll_to_item(9_999, ScrollStrategy::Bottom);
    window.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(window.debug_bounds("row-9997").unwrap().top(), px(0.));
    assert_eq!(window.debug_bounds("row-9999").unwrap().bottom(), px(60.));
}
