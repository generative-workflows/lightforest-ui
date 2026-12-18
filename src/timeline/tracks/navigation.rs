use super::*;
use crate::transfer::{DropIndicator, DropLocation, DropTarget};
use gpui::ExternalPaths;

pub fn navigate(
    view: TimeWindow,
    ruler: bool,
    send: Rc<impl Fn(TrackEvent, &mut App) + 'static>,
) -> impl IntoElement {
    canvas(
        |b, w, _| w.insert_hitbox(b, gpui::HitboxBehavior::Normal),
        move |b, hit, w, _| {
            w.on_mouse_event(move |e: &gpui::ScrollEvent, phase, w, cx| {
                if phase != gpui::DispatchPhase::Bubble
                    || !hit.is_hovered(w)
                    || b.size.width <= px(0.)
                {
                    return;
                }
                let delta = e.delta.pixel_delta(px(32.));
                let width = f32::from(b.size.width);
                let at = f32::from(e.position.x - b.origin.x) / width;
                let next = if delta.x.abs() > delta.y.abs() {
                    view.pan(-f64::from(delta.x) / f64::from(width) * view.span())
                } else if ruler || e.modifiers.platform || e.modifiers.control {
                    view.zoom(at, delta.y.into())
                } else {
                    return;
                };
                if next != view {
                    send(TrackEvent::Window(next), cx);
                }
                cx.stop_propagation();
            })
        },
    )
    .absolute()
    .inset_0()
}

impl TimeWindow {
    /// Attach to the time axis of one track. The mark and the drop use the
    /// same tick even after zooming or when dropping at the end of the project.
    pub fn drop_target<T: 'static>(
        self,
        drop: impl Fn(&T, u32, &mut App) + 'static,
    ) -> DropTarget<T> {
        let tick = move |at: DropLocation| self.frame(at.fraction().x).min(self.duration() - 1);
        DropTarget::new(move |value, at, cx| drop(value, tick(at), cx))
            .indicator(move |_, at| DropIndicator::Vertical(self.fraction(tick(at))))
    }
}

pub fn file_target(
    lane: Div,
    view: TimeWindow,
    drop: impl Fn(u32, Vec<PathBuf>, &mut App) + 'static,
) -> Div {
    view.drop_target(move |paths: &ExternalPaths, frame, cx| {
        drop(frame, paths.paths().to_vec(), cx)
    })
    .accepts(|paths, _| !paths.paths().is_empty())
    .attach(lane)
}
