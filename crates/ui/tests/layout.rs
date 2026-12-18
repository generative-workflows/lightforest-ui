// GPUI records layout debug selectors only in debug builds.
#![cfg(debug_assertions)]

use gpui::{
    Bounds, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels, Render,
    ScrollHandle, StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext, Window,
    div, point, px, size,
};
use lightforest_ui::{Columns, column, grid, row, scroll, stack};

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
