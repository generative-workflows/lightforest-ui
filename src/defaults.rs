//! Everyday compositions of the kit's existing primitives.
use std::panic::Location;

use gpui::{App, ClickEvent, Div, ElementId, SharedString, Stateful, Window, prelude::*, px, rgb};

use crate::{
    identity::mounted,
    layout::{Grid, GridError, Template, column, row},
    theme::{TextStyle, Theme},
};

impl Theme {
    /// Row height for pointer-driven settings. Keep type and glyphs at the
    /// application's scale when reducing the space around them.
    pub fn compact_height(self) -> f32 {
        self.height * 0.875
    }

    /// Height of a fixed grid of compact controls, including interior gaps.
    /// Let ordinary stacks measure their children so wrapped rows can grow.
    pub fn control_rows_height(self, rows: usize) -> f32 {
        rows as f32 * self.compact_height() + rows.saturating_sub(1) as f32 * self.gap
    }

    /// Fill the value column at compact height without shrinking the type.
    /// Apply GPUI modifiers afterwards for a different width or height.
    pub fn control_input<E: Styled>(self, control: E) -> E {
        control.w_full().h(px(self.compact_height()))
    }

    /// A leading column for compact inspector controls. Its rows stay together
    /// when the region grows. The surrounding surface owns the spare space.
    pub fn control_stack(self) -> Div {
        column()
            .flex_none()
            .w_full()
            .max_w(px(self.height * 8.))
            .px(px(self.gap * 2.))
            .py(px(self.gap * 1.5))
            .gap(px(self.gap))
    }

    /// Preferred room for the value before a field or compact row wraps.
    pub fn control_value_width(self) -> f32 {
        self.height * (116. / crate::theme::HEIGHT)
    }

    /// Align short labels. Give the value its own line when it would have less
    /// room than a [Theme::field] value. Taller controls set their own row height.
    pub fn control_row(self, name: impl Into<SharedString>, control: impl IntoElement) -> Div {
        self.row()
            .flex_wrap()
            .flex_none()
            .child(
                self.text(TextStyle::Control, name)
                    .text_color(rgb(self.muted))
                    .w(px(self.height * 2.))
                    .max_w_full()
                    .flex_none()
                    .truncate(),
            )
            .child(
                row()
                    .flex_auto()
                    .flex_basis(px(self.control_value_width()))
                    .min_h(px(self.compact_height()))
                    .child(control),
            )
    }

    /// A control strip. Use the plain layout helpers for flush edges.
    pub fn row(self) -> Div {
        row().gap(px(self.gap))
    }

    /// A vertical stack of related controls.
    pub fn column(self) -> Div {
        column().gap(px(self.gap * 2.))
    }

    /// A padded, full-size content area for a view or grid cell.
    pub fn panel(self) -> Div {
        self.surface().p(px(self.gap * 4.)).gap(px(self.gap * 3.))
    }

    /// A full-size canvas for graphics and media. The region supplies the frame.
    pub fn canvas_surface(self) -> Div {
        self.surface().bg(rgb(self.canvas)).overflow_hidden()
    }

    /// Named cells with the same gutter as the application's dock.
    pub fn grid(self, rows: &[&str]) -> Result<Grid, GridError> {
        Ok(Grid::new(Template::new(rows)?).gap(self.gap))
    }

    pub fn title(self, text: impl Into<SharedString>) -> Div {
        self.text(TextStyle::Title, text).truncate()
    }

    pub fn caption(self, text: impl Into<SharedString>) -> Div {
        self.text(TextStyle::Caption, text)
            .text_color(rgb(self.muted))
            .truncate()
    }

    /// A labeled button with a stable key. Chain regular GPUI modifiers on it.
    pub fn action(self, id: impl Into<ElementId>, title: impl Into<SharedString>) -> Stateful<Div> {
        self.button(id)
            .rounded(self.control_corner())
            .bg(rgb(self.field))
            .child(self.text(TextStyle::Action, title).truncate())
    }
}

/// A short form for a one-off text button. The call site supplies the identity,
/// so changing the caption keeps the same button. Set an ID inside a loop.
#[track_caller]
pub fn button(title: impl Into<SharedString>) -> Button {
    Button {
        id: Location::caller().into(),
        title: title.into(),
    }
}

/// Resolves the application theme when mounted. Use [Theme::action] for
/// an explicit local theme or the full GPUI styling interface.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    title: SharedString,
}

impl Button {
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn on_click(
        self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> impl IntoElement {
        mounted(move |_, cx| self.element(cx).on_click(listener))
    }

    fn element(self, cx: &App) -> Stateful<Div> {
        Theme::app(cx).action(self.id, self.title)
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.element(cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{FlexWrap, div};

    #[test]
    fn compact_grid_counts_only_interior_gaps() {
        let ui = Theme::default();
        assert_eq!(ui.control_rows_height(0), 0.);
        assert_eq!(ui.control_rows_height(1), 28.);
        assert_eq!(ui.control_rows_height(2), 60.);
        assert_eq!(ui.scaled(1.25).control_rows_height(2), 75.);
        assert_eq!(Theme { gap: 6., ..ui }.control_rows_height(3), 96.);
    }

    #[test]
    fn control_defaults_follow_local_scale_and_allow_element_overrides() {
        let ui = Theme::default().scaled(1.25);
        let mut stack = ui.control_stack();
        assert_eq!(stack.style().max_size.width, Some(px(320.).into()));
        let mut input = ui.control_input(div());
        assert_eq!(input.style().size.height, Some(px(35.).into()));
        let mut taller = input.h(px(48.));
        assert_eq!(taller.style().size.height, Some(px(48.).into()));
        let mut row = ui.control_row("Decay", taller);
        assert_eq!(row.style().flex_wrap, Some(FlexWrap::Wrap));
        assert_eq!(row.style().size.height, None);
        let mut wider = stack.max_w(px(360.));
        assert_eq!(wider.style().max_size.width, Some(px(360.).into()));
    }
}
