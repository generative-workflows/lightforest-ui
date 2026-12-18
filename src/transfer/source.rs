use crate::theme::{TextStyle, Theme, row};
use gpui::{
    AnyElement, Context, CursorStyle, Pixels, Point, Render, SharedString, Subscription, Window,
    div, prelude::*, px, rgb,
};
use std::rc::Rc;

/// The value is the host's payload. Use a cheap key or shared handle for large assets.
pub struct DragSource<T> {
    value: T,
    badge: Badge,
}

#[derive(Clone)]
struct Badge {
    title: SharedString,
    count: usize,
    thumbnail: Option<Rc<dyn Fn() -> AnyElement>>,
}

impl<T: 'static> DragSource<T> {
    pub fn new(value: T, title: impl Into<SharedString>) -> Self {
        Self {
            value,
            badge: Badge {
                title: title.into(),
                count: 1,
                thumbnail: None,
            },
        }
    }

    /// A count is purely visual. Put a collection in the payload to move multiple items.
    pub fn count(mut self, count: usize) -> Self {
        self.badge.count = count;
        self
    }

    /// Build a small, noninteractive preview only while dragging.
    pub fn thumbnail<E: IntoElement>(mut self, make: impl Fn() -> E + 'static) -> Self {
        self.badge.thumbnail = Some(Rc::new(move || make().into_any_element()));
        self
    }

    /// Attach to an identified item or a dedicated grip. GPUI keeps clicks below
    /// the drag threshold and owns the payload even if the source scrolls away.
    pub fn attach<E: StatefulInteractiveElement + Styled>(self, item: E) -> E {
        item.cursor(CursorStyle::OpenHand)
            .on_drag(self.value, move |_, offset, w, cx| {
                let window = w.window_handle().window_id();
                let escape = cx.intercept_keystrokes(move |key, w, cx| {
                    if key.keystroke.key == "escape"
                        && w.window_handle().window_id() == window
                        && cx.stop_active_drag(w)
                    {
                        cx.stop_propagation();
                    }
                });
                cx.new(|_| Preview {
                    offset,
                    badge: self.badge.clone(),
                    _escape: escape,
                })
            })
    }
}

struct Preview {
    offset: Point<Pixels>,
    badge: Badge,
    _escape: Subscription,
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::app(cx);
        // GPUI places the drag view at the item's original grab offset. Keep
        // the badge beside the pointer even when grabbing a very wide row.
        row()
            .relative()
            .left(self.offset.x + px(12.))
            .top(self.offset.y + px(14.))
            .items_center()
            .gap(px(t.gap * 2.))
            .px(px(t.gap * 2.))
            .h(px(t.height))
            .rounded(t.control_corner())
            .bg(rgb(t.control))
            .text_color(rgb(t.foreground))
            .border_1()
            .border_color(rgb(t.border))
            .when_some(self.badge.thumbnail.as_ref(), |el, make| {
                el.child(div().w(px(32.)).h(px(22.)).overflow_hidden().child(make()))
            })
            .child(
                t.text(TextStyle::Label, self.badge.title.clone())
                    .max_w(px(192.))
                    .truncate(),
            )
            .when(self.badge.count > 1, |el| {
                el.child(
                    t.text(TextStyle::Detail, self.badge.count.to_string())
                        .text_color(rgb(t.muted)),
                )
            })
    }
}
