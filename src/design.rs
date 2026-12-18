//! Lightforest's application frame. The host supplies the views, rail actions
//! and open state. Dock groups and navigation share one spacing scale.
//!
//! ```
//! use gpui::{App, Div, Entity};
//! use lightforest_ui::{design::Sidebar, gesture::Phase, region::DockArea, theme::Theme};
//!
//! fn shell(
//!     theme: Theme, sidebar: Sidebar, actions: Div, drawer: impl FnOnce() -> Div,
//!     workspace: Entity<DockArea>, resize: impl Fn(Sidebar, Phase, &mut App) + 'static,
//! ) -> Div {
//!     let navigation = theme.navigation_region(
//!         "library", sidebar, 168.0..=480.0, actions, drawer, resize,
//!     );
//!     theme.application_frame(navigation, workspace)
//! }
//! ```
mod catalogue;
mod sidebar;

use crate::theme::{HEIGHT, Theme, column, glyph, row};
use gpui::{Div, IntoElement, Stateful, div, prelude::*, px, rgb};

pub use sidebar::Sidebar;

impl Theme {
    /// Compose a persistent navigation region with a dock workspace. Each
    /// adjacent frame owns half the gutter, including at the window edges.
    pub fn application_frame(
        self,
        navigation: impl IntoElement,
        workspace: impl IntoElement,
    ) -> Div {
        self.region_inset()
            .flex_row()
            .child(navigation)
            .child(column().flex_1().h_full().child(workspace))
    }

    /// The outer half of a region's gutter. Inside it, use a framed surface
    /// or a tab group with the appropriate header and body edges.
    pub fn region_inset(self) -> Div {
        self.surface()
            .relative()
            .p(px(self.gap * 0.5))
            .bg(rgb(self.canvas))
    }

    pub fn region_corner(self) -> gpui::Pixels {
        px(self.gap * 2.)
    }

    /// Keep the selection visible when the pointer changes the row background.
    pub fn selected_row(self, row: Stateful<Div>) -> Stateful<Div> {
        row.relative()
            .bg(rgb(self.navigation_active))
            .child(self.selection_tick())
    }

    /// A persistent mark inside the leading edge of a selected row or rail cell.
    /// The parent centers its children vertically and owns the hit area.
    fn selection_tick(self) -> Div {
        div()
            .absolute()
            .left_0()
            .w(px(self.gap * 0.5))
            .h(px(self.gap * 3.))
            .bg(rgb(self.accent))
    }

    /// Use the original filled vector path at the requested visible size.
    pub fn sigil(self, size: f32) -> impl IntoElement {
        let ink = Self {
            foreground: self.accent,
            height: HEIGHT,
            ..self
        };
        row().size(px(size)).flex_none().justify_center().child(
            ink.scaled(size / 12.)
                .icon(glyph("sigil").unwrap_or_default()),
        )
    }

    /// Shared heading for the drawer and the brand cell above the rail.
    pub fn navigation_heading(self) -> Div {
        row()
            .h(px(self.height * 1.5))
            .flex_none()
            .px(px(self.gap * 4.))
            .justify_between()
            .border_b_1()
            .border_color(rgb(self.line))
    }

    /// Align a working control with the rail logo when the drawer needs no title.
    pub fn navigation_controls(self, controls: impl IntoElement) -> Div {
        self.navigation_heading()
            .px(px(self.gap * 2.))
            .child(controls)
    }

    /// A compact row of controls immediately below a dock header.
    pub fn region_toolbar(self) -> Div {
        row()
            .flex_none()
            .h(px(self.height + self.gap * 2.))
            .px(px(self.gap * 3.))
            .gap(px(self.gap * 2.))
            .border_b_1()
            .border_color(rgb(self.line))
    }

    pub fn region_footer(self) -> Div {
        column()
            .flex_none()
            .gap(px(self.gap * 2.))
            .min_h(px(self.height * 3.))
            .justify_center()
            .px(px(self.gap * 5.))
            .py(px(self.gap * 3.))
            .border_t_1()
            .border_color(rgb(self.line))
    }

    /// A floating inspector keeps the square outline of canvas tools.
    pub fn floating_panel(self) -> Div {
        column()
            .occlude()
            .bg(rgb(self.surface).opacity(0.93))
            .border_1()
            .border_color(rgb(self.border))
    }

    pub fn floating_header(self) -> Div {
        row()
            .relative()
            .h(px(self.compact_height()))
            .flex_none()
            .bg(rgb(self.control))
            .gap(px(self.gap))
            .px(px(self.gap))
            .hover(move |s| s.bg(rgb(self.hover)))
    }
}
