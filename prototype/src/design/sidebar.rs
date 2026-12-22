use std::ops::RangeInclusive;

use gpui::{App, Axis, Div, ElementId, IntoElement, Stateful, prelude::*, px, rgb};
use gpui_base::RoundedFrameCover;

use crate::{
    gesture::Phase,
    menu::Tooltip,
    navigation::drawer_width,
    region::gutter,
    theme::{HEIGHT, Theme, column, row},
};

/// The drawer remembers its preferred width when closed or constrained.
/// Hosts retain which page to reopen. A drag is relative to its initial width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sidebar {
    pub open: bool,
    pub width: f32,
}

impl Sidebar {
    pub fn toggle(&mut self, current: bool) {
        self.open = !current || !self.open;
    }

    /// The width occupied by the drawer alone, excluding the rail and gutter.
    pub fn visible_width(self, limits: &RangeInclusive<f32>) -> f32 {
        if self.open {
            let min = limits.start().max(0.);
            self.width.clamp(min, limits.end().max(min))
        } else {
            0.
        }
    }

    fn resized(self, limits: &RangeInclusive<f32>, delta: f32, phase: Phase) -> Self {
        if matches!(phase, Phase::Begin | Phase::Cancel) || delta == 0. {
            return self;
        }
        let width = drawer_width(self.visible_width(limits), delta, limits.clone());
        if width == 0. {
            return Self {
                open: false,
                ..self
            };
        }
        Self { open: true, width }
    }
}

const RAIL_WIDTH: f32 = 46.;

impl Theme {
    /// A fixed activity rail, optional drawer and unpainted resize gutter.
    /// The drawer is built only when open. Keep its data in the owner.
    pub fn navigation_region<E: IntoElement>(
        self,
        id: impl Into<ElementId>,
        state: Sidebar,
        limits: RangeInclusive<f32>,
        actions: impl IntoElement,
        drawer: impl FnOnce() -> E,
        resize: impl Fn(Sidebar, Phase, &mut App) + 'static,
    ) -> Div {
        let scale = self.height / HEIGHT;
        let rail = self
            .rail()
            .child(
                self.navigation_heading()
                    .w_full()
                    .px_0()
                    .justify_center()
                    .child(self.sigil(20. * scale)),
            )
            .child(actions);
        let body = row()
            .h_full()
            .flex_none()
            .bg(rgb(self.surface))
            .border_1()
            .border_color(rgb(self.line))
            .rounded(self.region_corner())
            .overflow_hidden()
            .child(rail)
            .when(state.open, |body| {
                body.child(
                    column()
                        .child(drawer())
                        .w(px(state.visible_width(&limits)))
                        .h_full()
                        .flex_none()
                        .border_l_1()
                        .border_color(rgb(self.line))
                        .overflow_hidden(),
                )
            })
            .child(
                RoundedFrameCover::uniform(self.region_corner())
                    .frame_border(px(1.))
                    .backdrop(rgb(self.canvas).into()),
            );
        let handle = gutter(id, Axis::Horizontal, move |delta, phase, cx| {
            resize(state.resized(&limits, delta, phase), phase, cx);
        });
        self.region_inset().w_auto().flex_none().child(body).child(
            // Center the hit target on the gutter and extend by two points
            // on each side to absorb fractional pixel rounding.
            handle
                .absolute()
                .top_0()
                .right(px(-self.gap * 0.5 - 2.))
                .w(px(self.gap + 4.)),
        )
    }

    /// The host chooses the action and icon. The rail supplies the hit area,
    /// selection treatment, tooltip and icon sizing.
    pub fn rail_action(self, name: &'static str, path: &str, active: bool) -> Stateful<Div> {
        let icon = Theme {
            foreground: if active { self.foreground } else { self.muted },
            ..self
        };
        self.rail_item(name, active, icon.scaled(1.25).icon(path))
            .tooltip(move |_, cx| cx.new(|_| Tooltip(name.into())).into())
    }

    /// The same pitch positions rail cells and maps drag distances to reorder slots.
    pub fn rail_pitch(self) -> f32 {
        RAIL_WIDTH * self.height / HEIGHT
    }

    pub fn rail(self) -> Div {
        column()
            .items_center()
            .flex_none()
            .h_full()
            .w(px(self.rail_pitch()))
    }

    /// Wrap custom content with the rail's full hit area and inset selected tile.
    pub fn rail_item(
        self,
        id: impl Into<ElementId>,
        active: bool,
        content: impl IntoElement,
    ) -> Stateful<Div> {
        row()
            .id(id)
            .group("rail-action")
            .when(active, |el| el.relative().child(self.selection_tick()))
            .size(px(self.rail_pitch()))
            .flex_none()
            .cursor_pointer()
            .justify_center()
            .child(
                row()
                    .id("tile")
                    .size(px(34. * self.height / HEIGHT))
                    .justify_center()
                    .rounded(self.control_corner())
                    .when(active, |tile| tile.bg(rgb(self.navigation_active)))
                    .group_hover("rail-action", move |s| s.bg(rgb(self.hover)))
                    .group_active("rail-action", move |s| s.bg(rgb(self.border)))
                    .child(content),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constrained_resize_uses_the_visible_edge_and_escape_restores_preference() {
        let sidebar = Sidebar {
            open: true,
            width: 400.,
        };
        let limits = 168.0..=300.;
        assert_eq!(sidebar.visible_width(&limits), 300.);
        assert_eq!(sidebar.visible_width(&(240.0..=200.0)), 240.);
        assert_eq!(sidebar.resized(&limits, -25., Phase::Preview).width, 275.);
        assert_eq!(sidebar.resized(&limits, -25., Phase::Cancel), sidebar);
        assert_eq!(sidebar.resized(&limits, 50., Phase::Commit).width, 300.);
    }

    #[test]
    fn collapse_is_immediate_and_drag_reopens_at_minimum() {
        let sidebar = Sidebar {
            open: true,
            width: 320.,
        };
        let limits = 168.0..=540.;
        let closed = sidebar.resized(&limits, -260., Phase::Preview);
        assert!(!closed.open);
        assert_eq!(closed.width, 320.);
        assert_eq!(closed.visible_width(&limits), 0.);
        assert_eq!(closed.resized(&limits, 2., Phase::Commit), closed);
        assert_eq!(
            closed.resized(&limits, 5., Phase::Preview),
            Sidebar {
                open: true,
                width: 168.
            }
        );
        let mut reopened = closed;
        reopened.toggle(true);
        assert_eq!(reopened, sidebar);
    }
}
