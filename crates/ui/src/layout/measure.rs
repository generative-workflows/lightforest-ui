use std::panic::Location;

use gpui::{
    A11ySubtreeBuilder, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId,
    LayoutId, Pixels, Stateful, Window, accesskit,
};

/// Observe a value derived from the element's window-space bounds.
/// The first paint and subsequent changes schedule a callback after drawing.
/// Use a stable element ID to compare readings across frames.
pub fn observe_layout<E, T>(
    element: Stateful<E>,
    measure: impl Fn(Bounds<Pixels>) -> T + 'static,
    changed: impl Fn(&T, &mut Window, &mut App) + 'static,
) -> impl Element
where
    E: Element,
    T: Copy + PartialEq + 'static,
{
    Observed {
        element,
        measure,
        changed: Some(changed),
    }
}

struct Observed<E, F, G> {
    element: E,
    measure: F,
    changed: Option<G>,
}

// GPUI keys element state by both the global ID and the state type.
struct Reading<T>(T);

impl<E, F, G, T> Element for Observed<E, F, G>
where
    E: Element,
    F: Fn(Bounds<Pixels>) -> T + 'static,
    G: Fn(&T, &mut Window, &mut App) + 'static,
    T: Copy + PartialEq + 'static,
{
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = E::PrepaintState;

    fn id(&self) -> Option<ElementId> {
        self.element.id()
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        self.element.source_location()
    }

    fn a11y_role(&self) -> Option<accesskit::Role> {
        self.element.a11y_role()
    }

    fn write_a11y_info(&self, node: &mut accesskit::Node) {
        self.element.write_a11y_info(node);
    }

    fn a11y_synthetic_children(
        &mut self,
        state: &mut Self::PrepaintState,
        builder: &mut A11ySubtreeBuilder,
    ) {
        self.element.a11y_synthetic_children(state, builder);
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.element.request_layout(id, inspector, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        self.element
            .prepaint(id, inspector, bounds, state, window, cx)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.element
            .paint(id, inspector, bounds, layout, prepaint, window, cx);
        let Some(id) = id else { return };
        let value = (self.measure)(bounds);
        let changed = window.with_element_state(id, |last: Option<Reading<T>>, _| {
            (last.is_none_or(|last| last.0 != value), Reading(value))
        });
        if changed && let Some(listener) = self.changed.take() {
            window.defer(cx, move |window, cx| listener(&value, window, cx));
        }
    }
}
