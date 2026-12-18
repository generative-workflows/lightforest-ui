use std::hash::{DefaultHasher, Hash, Hasher};

use gpui::{App, ElementId, IntoElement, RenderOnce, Window};

/// Allocate keyed control state only after GPUI enters the parent's ID scope.
#[derive(IntoElement)]
struct Mounted<F: FnOnce(&mut Window, &mut App) -> E + 'static, E: IntoElement + 'static>(F);

impl<F, E> RenderOnce for Mounted<F, E>
where
    F: FnOnce(&mut Window, &mut App) -> E + 'static,
    E: IntoElement + 'static,
{
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

pub fn mounted<E: IntoElement + 'static>(
    build: impl FnOnce(&mut Window, &mut App) -> E + 'static,
) -> impl IntoElement {
    Mounted(build)
}

/// Keep button presses attached to their logical item as siblings move.
/// This hash is local to a GPUI parent. Never persist it as a document ID.
pub fn item_id(key: &impl Hash) -> ElementId {
    let mut hash = DefaultHasher::new();
    key.hash(&mut hash);
    ElementId::from(hash.finish())
}
