use gpui::{App, ElementId, IntoElement, Styled, UniformList, Window, uniform_list};

/// A bounded viewport of equal-height rows. Give each row a stable ID in `build`.
/// GPUI requests the visible range and may measure a row to determine its size.
pub fn virtual_rows<E: IntoElement>(
    id: impl Into<ElementId>,
    count: usize,
    build: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
) -> UniformList {
    uniform_list(id, count, move |range, window, cx| {
        range.map(|index| build(index, window, cx)).collect()
    })
    .size_full()
}
