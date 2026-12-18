use crate::theme::Theme;
use gpui::{ElementId, px, rgb};
use gpui_base::{Scrollbar, ScrollbarHandle, ScrollbarMode};

/// Space to reserve at the end of a row when its edges must stay unobstructed.
pub const SCROLLBAR_WIDTH: f32 = 10.;

impl Theme {
    /// Add as a sibling after the scrolling child in a relative, bounded parent.
    /// Share the child's ScrollHandle, UniformListScrollHandle or ListState.
    /// Vertical by default. Use .axis() for horizontal or two-axis scrolling.
    pub fn scrollbar(
        self,
        id: impl Into<ElementId>,
        scroll: &(impl ScrollbarHandle + Clone),
    ) -> Scrollbar {
        Scrollbar::vertical(scroll)
            .id(id)
            .mode(ScrollbarMode::Always)
            .styles(|style| {
                style
                    .track(|track| track.width(px(SCROLLBAR_WIDTH)))
                    .thumb(|thumb| {
                        thumb
                            .bg(rgb(self.hover))
                            .width(px(4.))
                            .radius(px(0.))
                            .min_length(px(22.))
                    })
                    .thumb_hover(|thumb| thumb.bg(rgb(self.muted)).width(px(6.)))
                    .thumb_active(|thumb| thumb.bg(rgb(self.foreground)).width(px(6.)))
            })
    }
}
