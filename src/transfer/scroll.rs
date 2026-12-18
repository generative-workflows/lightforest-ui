use gpui::{App, Pixels, Window, point, px};
use gpui_base::ScrollbarHandle;
use std::rc::Rc;

fn speed(position: Pixels, extent: Pixels) -> f32 {
    let size = f32::from(extent);
    let p = f32::from(position);
    let margin = 24f32.min(size * 0.25);
    if margin <= 0. || !(0.0..=size).contains(&p) {
        return 0.;
    }
    let left = (1. - p / margin).max(0.);
    let right = (1. - (size - p) / margin).max(0.);
    600. * (left * left - right * right)
}

// Queue at most one step from each accepted hover. Repainting decides whether
// to continue, including when a stationary pointer has reached the last item.
pub fn advance(handle: Rc<dyn ScrollbarHandle>, w: &mut Window, cx: &App) {
    let bounds = handle.viewport_bounds();
    let position = w.mouse_position();
    if !bounds.contains(&position) {
        return;
    }
    let p = position - bounds.origin;
    let velocity = point(
        speed(p.x, bounds.size.width),
        speed(p.y, bounds.size.height),
    );
    let size = handle.content_size();
    let min = point(
        (bounds.size.width - size.width).min(px(0.)),
        (bounds.size.height - size.height).min(px(0.)),
    );
    let next = move |offset: gpui::Point<Pixels>, seconds: f32| {
        point(
            (offset.x + px(velocity.x * seconds)).clamp(min.x, px(0.)),
            (offset.y + px(velocity.y * seconds)).clamp(min.y, px(0.)),
        )
    };
    let offset = handle.offset();
    if next(offset, 1.) == offset {
        return;
    }
    let start = cx.background_executor().now();
    w.on_next_frame(move |w, cx| {
        if cx.has_active_drag() && w.mouse_position() == position && handle.offset() == offset {
            handle.set_offset(next(
                offset,
                (cx.background_executor().now() - start)
                    .as_secs_f32()
                    .min(0.05),
            ));
            w.refresh();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scrolls_inward_only_at_edges() {
        for size in [32., 280.] {
            assert_eq!(speed(px(-2.), px(size)), 0.);
            assert_eq!(speed(px(0.), px(size)), 600.);
            assert_eq!(speed(px(size / 2.), px(size)), 0.);
            assert_eq!(speed(px(size), px(size)), -600.);
        }
    }
}
