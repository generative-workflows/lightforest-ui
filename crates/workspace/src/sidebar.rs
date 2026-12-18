//! A persistent rail with a collapsible drawer. The host owns the tool selection.
use gpui::{
    AnyElement, App, CursorStyle, Div, ElementId, InteractiveElement, IntoElement, ParentElement,
    Pixels, RenderOnce, Stateful, StatefulInteractiveElement, Styled, Window, canvas, div,
    prelude::FluentBuilder, px, rgb,
};
use lightforest_ui::gestures::drag::{DragExt, DragHandle, DragPhase, DragStart};
use lightforest_ui::layout::{column, row};
use lightforest_ui::theme::Theme;

const RAIL_WIDTH: f32 = 46.;
const RAIL_ITEM_SIZE: f32 = 34.;
const DEFAULT_WIDTH: f32 = 256.;
const MIN_WIDTH: f32 = 216.;
const MAX_WIDTH: f32 = 420.;
const MAX_WIDTH_FRACTION: f32 = 0.35;
const COLLAPSE_FRACTION: f32 = 0.5;
const REOPEN_THRESHOLD: f32 = 3.;
const GUTTER_ID: &str = "sidebar-gutter";

/// The preferred drawer width survives closing and temporary window constraints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sidebar {
    open: bool,
    width: Pixels,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self {
            open: false,
            width: px(DEFAULT_WIDTH),
        }
    }
}

impl Sidebar {
    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn open(&mut self) {
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    fn visible_width(self, available: Pixels) -> Pixels {
        if self.open {
            constrained(self.width, available)
        } else {
            px(0.)
        }
    }

    fn resized(self, available: Pixels, delta: Pixels) -> Self {
        if delta == px(0.) {
            return self;
        }
        let requested = self.visible_width(available) + delta;
        let threshold = if self.open {
            MIN_WIDTH * COLLAPSE_FRACTION
        } else {
            REOPEN_THRESHOLD
        };
        if requested <= px(threshold) {
            Self {
                open: false,
                ..self
            }
        } else {
            Self {
                open: true,
                width: constrained(requested, available),
            }
        }
    }
}

fn constrained(width: Pixels, available: Pixels) -> Pixels {
    let max = (available * MAX_WIDTH_FRACTION).clamp(px(MIN_WIDTH), px(MAX_WIDTH));
    width.clamp(px(MIN_WIDTH), max)
}

/// Render beside a Space. Mount the handle's tracker once in the owning view.
/// The drawer is built only when visible. Apply each proposed state, including cancellation.
pub fn sidebar<E: IntoElement>(
    theme: &Theme,
    state: Sidebar,
    drags: &DragHandle,
    rail: impl IntoElement,
    drawer: impl FnOnce() -> E,
    on_change: impl Fn(&Sidebar, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    SidebarElement {
        theme: *theme,
        state,
        drags: drags.clone(),
        rail: rail.into_any_element(),
        drawer: state.open.then(|| drawer().into_any_element()),
        on_change,
    }
}

#[derive(IntoElement)]
struct SidebarElement<F: Fn(&Sidebar, &mut Window, &mut App) + 'static> {
    theme: Theme,
    state: Sidebar,
    drags: DragHandle,
    rail: AnyElement,
    drawer: Option<AnyElement>,
    on_change: F,
}

impl<F: Fn(&Sidebar, &mut Window, &mut App) + 'static> RenderOnce for SidebarElement<F> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let available = window.viewport_size().width;
        let initial = self.state;
        let line = rgb(0x323232);
        let frame = row()
            .flex_none()
            .h_full()
            .bg(theme.surface)
            .border_1()
            .border_color(line)
            .rounded(theme.gap * 2.)
            .overflow_hidden()
            .child(
                column()
                    .items_center()
                    .flex_none()
                    .h_full()
                    .w(theme.control_height * (RAIL_WIDTH / 32.))
                    .child(self.rail),
            )
            .when_some(self.drawer, |frame, drawer| {
                frame.child(
                    column()
                        .flex_none()
                        .h_full()
                        .w(initial.visible_width(available))
                        .border_l_1()
                        .border_color(line)
                        .overflow_hidden()
                        .child(drawer),
                )
            });

        // Space supplies the shared gap. Extend into this frame, never into its neighbor.
        let gutter = div()
            .id(GUTTER_ID)
            .absolute()
            .top_0()
            .right(-theme.gap)
            .w(theme.gap + px(2.))
            .h_full()
            .cursor(CursorStyle::ResizeLeftRight)
            .on_drag_gesture(
                &self.drags,
                DragStart::Immediate,
                move |event, window, cx| {
                    let next = match event.phase {
                        DragPhase::Start | DragPhase::Cancel => initial,
                        DragPhase::Update | DragPhase::End => {
                            initial.resized(available, event.displacement().x)
                        }
                    };
                    (self.on_change)(&next, window, cx);
                },
            );
        let resizing = self.drags.active_id(cx) == Some(&GUTTER_ID.into());
        row()
            .relative()
            .flex_none()
            .h_full()
            .pl(theme.gap)
            .py(theme.gap)
            .child(frame)
            .child(gutter)
            .when(resizing, |el| {
                el.child(
                    canvas(
                        |_, _, _| (),
                        |_, _, window, _| {
                            window.set_window_cursor_style(CursorStyle::ResizeLeftRight)
                        },
                    )
                    .absolute(),
                )
            })
    }
}

/// A rail cell accepts an icon or custom content, such as a workspace number.
pub fn rail_item(
    theme: &Theme,
    id: impl Into<ElementId>,
    active: bool,
    content: impl IntoElement,
) -> Stateful<Div> {
    let scale = theme.control_height / px(32.);
    row()
        .id(id)
        .group("rail-action")
        .relative()
        .size(px(RAIL_WIDTH * scale))
        .flex_none()
        .justify_center()
        .cursor_pointer()
        .when(active, |cell| {
            cell.child(
                div()
                    .absolute()
                    .left_0()
                    .w(theme.gap * 0.5)
                    .h(theme.gap * 3.)
                    .bg(theme.accent),
            )
        })
        .child(
            row()
                .id("tile")
                .size(px(RAIL_ITEM_SIZE * scale))
                .justify_center()
                .rounded(theme.radius)
                .when(active, |tile| tile.bg(theme.selected))
                .group_hover("rail-action", |style| {
                    style.bg(theme.control.blend(theme.hover))
                })
                .group_active("rail-action", |style| style.bg(theme.border))
                .child(content),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_constrained_drawer_resizes_from_its_visible_edge() {
        let initial = Sidebar {
            open: true,
            width: px(400.),
        };
        assert_eq!(initial.visible_width(px(800.)), px(280.));
        assert_eq!(initial.visible_width(px(1500.)), px(400.));
        assert_eq!(initial.resized(px(800.), px(0.)), initial);
        assert_eq!(initial.resized(px(800.), px(-25.)).width, px(255.));
        assert_eq!(initial.resized(px(1500.), px(60.)).width, px(420.));
    }

    #[test]
    fn collapse_remembers_the_preference_and_reopening_by_drag_starts_at_minimum() {
        let available = px(1200.);
        let mut initial = Sidebar::default();
        initial.open();
        let mut closed = initial.resized(available, px(-148.));
        assert!(!closed.is_open());
        assert_eq!(closed.visible_width(available), px(0.));
        assert_eq!(closed.resized(available, px(3.)), closed);
        assert_eq!(
            closed.resized(available, px(4.)).visible_width(available),
            px(216.)
        );
        closed.toggle();
        assert_eq!(closed, initial);
    }
}
