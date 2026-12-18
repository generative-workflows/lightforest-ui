//! A native view can be docked without implementing GPUI Base panel traits.

mod docking;
mod frame;
mod insertion;
mod outline;
mod policy;
mod snapshot;

pub mod space;
pub mod tiles;

use crate::theme::*;
use docking::Skin;
use gpui::{
    AnyElement, AnyView, App, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, Pixels,
    SharedString, Stateful, Window, div, prelude::*, px, relative, rgb,
};
use gpui_base::{
    Placement, ResizeHandleContext, RoundedFrameCover,
    dock::{
        AnyDrag, DockAreaRenderer, DragPanel, DropIndicator, Panel, PanelEvent, PanelState,
        TabGroupContext, TabGroupRenderer,
    },
};
use insertion::TabTarget;
use std::rc::Rc;

pub use docking::{region, workspace, workspace_with_policies};
pub use gpui_base::dock::{DockArea, DockAreaState, DockLayout, DockPlacement};
pub use policy::{DropKind, Policy, Tabs, gutter, snap_edge};
pub use snapshot::{LayoutError, restore_layout};

pub struct View {
    key: SharedString,
    title: SharedString,
    content: AnyView,
    focus: FocusHandle,
    closable: bool,
}

impl View {
    pub fn set_closable(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.closable = enabled;
        cx.notify();
    }
    /// Use the initial title as the layout key. Existing saved layouts use this format.
    pub fn new(
        title: impl Into<SharedString>,
        content: impl Into<AnyView>,
        cx: &mut App,
    ) -> Entity<Self> {
        let title = title.into();
        Self::keyed(title.clone(), title, content, cx)
    }

    /// The host supplies a stable, workspace-unique key. Display titles can repeat.
    pub fn keyed(
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
        content: impl Into<AnyView>,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| Self {
            key: key.into(),
            title: title.into(),
            content: content.into(),
            focus: cx.focus_handle(),
            closable: false,
        })
    }

    pub fn key(&self) -> &str {
        &self.key
    }
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn set_title(&mut self, title: impl Into<SharedString>, cx: &mut Context<Self>) {
        let title = title.into();
        if self.title != title {
            self.title = title;
            cx.notify();
        }
    }
}

impl Panel for View {
    fn panel_name(&self) -> &'static str {
        "LightforestView"
    }
    // GPUI Base's panel type is static. Its serialized leaf accepts a runtime key.
    fn dump(&self, _: &App) -> PanelState {
        PanelState::new(self.key.to_string())
    }
    fn closable(&self, _: &App) -> bool {
        self.closable
    }
}

impl EventEmitter<PanelEvent> for View {}

impl Focusable for View {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for View {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Theme::app(cx)
            .surface()
            .track_focus(&self.focus)
            .child(self.content.clone())
    }
}

impl<K: Clone + PartialEq + 'static> DockAreaRenderer for Skin<K> {
    fn tab_group_renderer(&self) -> Rc<dyn TabGroupRenderer> {
        Rc::new(self.clone())
    }

    fn render_split_handle(
        &self,
        _: &ResizeHandleContext,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        Some(
            div()
                .size_full()
                .bg(rgb(Theme::app(cx).canvas))
                .into_any_element(),
        )
    }
}

fn strip_width(t: Theme) -> Pixels {
    px(t.height * 2.6)
}

struct TabPreview {
    title: SharedString,
    grab_y: Pixels,
}

impl Render for TabPreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::app(cx);
        // GPUI anchors the preview at the grab point. Keep it a tab height
        // below the pointer even on diagonal drags across the strip.
        theme
            .text(TextStyle::RegionTab, self.title.clone())
            .relative()
            .top(self.grab_y + px(theme.height))
            .bg(rgb(theme.control))
            .p(px(8.))
            .text_color(rgb(theme.foreground))
    }
}

impl<K: Clone + PartialEq + 'static> TabGroupRenderer for Skin<K> {
    fn frame(&self, _: &TabGroupContext, _: &mut Window, cx: &mut App) -> Stateful<Div> {
        let theme = Theme::app(cx);
        theme.region_inset().id("region").overflow_hidden()
    }
    fn content_frame(
        &self,
        group: &TabGroupContext,
        _: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let theme = Theme::app(cx);
        let tabs = self.tabs(group, cx);
        let split = group
            .drop_indicator()
            .is_some_and(|i| i.placement().is_some());
        let kind = if split {
            DropKind::Split
        } else {
            DropKind::Merge
        };
        div()
            .can_drop(self.drop_filter(Rc::new(group.clone()), kind))
            .when(!split, |frame| {
                frame
                    .drag_over::<DragPanel>(move |s, _, _, _| s.border_color(rgb(theme.foreground)))
                    .drag_over::<AnyDrag>(move |s, _, _, _| s.border_color(rgb(theme.foreground)))
            })
            .id("content")
            .border_1()
            .border_color(rgb(theme.line))
            .map(|el| match tabs {
                Tabs::Horizontal => el.rounded_b(theme.region_corner()).border_t_0(),
                Tabs::Vertical => el
                    .ml(strip_width(theme))
                    .rounded_r(theme.region_corner())
                    .border_l_0(),
                Tabs::None => el.rounded(theme.region_corner()),
            })
    }

    fn render_active_panel(
        &self,
        panel: AnyView,
        group: &TabGroupContext,
        _: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = Theme::app(cx);
        let radius = theme.region_corner();
        let tabs = self.tabs(group, cx);
        // GPUI clips child views to rectangles. Only the outside corners
        // should show the gutter, so extend the cover past the tab seam.
        let cover = div()
            .absolute()
            .inset_0()
            .when(tabs == Tabs::Horizontal, |el| el.top(-radius))
            .when(tabs == Tabs::Vertical, |el| el.left(-radius))
            .child(div().size_full())
            .child(
                RoundedFrameCover::uniform(radius)
                    .frame_border(px(1.))
                    .backdrop(rgb(theme.canvas).into()),
            );
        div()
            .relative()
            .size_full()
            .child(panel)
            .child(cover)
            .into_any_element()
    }

    fn render_tab_bar(&self, group: &TabGroupContext, _: &mut Window, cx: &mut App) -> AnyElement {
        let theme = Theme::app(cx);
        let mode = self.tabs(group, cx);
        if mode == Tabs::None {
            return gpui::Empty.into_any_element();
        }
        let vertical = mode == Tabs::Vertical;
        let target = Rc::new(group.clone());
        let inserting = !vertical && cx.has_active_drag();
        let filter = self.drop_filter(target.clone(), DropKind::Merge);
        let slot = |zone| self.tab_target(target.clone(), zone, theme);
        let strip = if vertical {
            let inset = px(theme.gap * 0.5);
            row()
                .id("tabs")
                .absolute()
                .bg(rgb(theme.field))
                .border_1()
                .border_color(rgb(theme.line))
                .top(inset)
                .left(inset)
                .bottom(inset)
                .w(strip_width(theme))
                .rounded_l(theme.region_corner())
                .border_r_0()
                .flex_col()
                .overflow_y_scroll()
        } else {
            theme.region_tab_row("tabs")
        };
        let strip = strip
            .children(group.panels().iter().enumerate().map(|(ix, panel)| {
                let title = panel
                    .view()
                    .downcast::<View>()
                    .map(|view| view.read(cx).title.clone())
                    .unwrap_or_else(|_| panel.panel_name(cx).into());
                let tabs = target.clone();
                let target = target.clone();
                let active = ix == group.active_ix();
                let id = panel.panel_id(cx);
                let close = target.clone();
                let key = ("tab", id.as_u64());
                let (tab, close_gap, close_size) = if vertical {
                    let tab = theme
                        .vertical_tab(
                            key,
                            active,
                            theme.text(TextStyle::Label, title.clone()).truncate(),
                        )
                        .w_full()
                        .px(px(theme.gap * 2.))
                        .rounded_none()
                        .rounded_l(theme.region_corner());
                    (tab, px(8.), px(18.))
                } else {
                    let tab = theme
                        .region_tab(
                            key,
                            active,
                            theme.text(TextStyle::RegionTab, title.clone()).truncate(),
                        )
                        .h_full();
                    (tab, px(theme.gap * 1.5), px(theme.height * 0.75))
                };
                tab.when(group.is_panel_closable(id, cx), |tab| {
                    tab.child(
                        row()
                            .id(("close", id.as_u64()))
                            .rounded(theme.control_corner())
                            .ml(close_gap)
                            .size(close_size)
                            .when(!vertical, |el| el.flex_none())
                            .justify_center()
                            .hover(move |s| s.bg(rgb(theme.hover)))
                            .child(theme.icon("M6 6l12 12 M18 6L6 18"))
                            .on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                close.close(id, w, cx);
                            }),
                    )
                })
                .on_click(move |_, window, cx| tabs.select_tab(ix, window, cx))
                .when_some(
                    group
                        .drag_panel(ix, cx)
                        .filter(|_| group.is_draggable() && self.movable(id)),
                    |el, drag| {
                        el.on_drag(drag, move |_, offset, _, cx| {
                            cx.new(|_| TabPreview {
                                title: title.clone(),
                                grab_y: offset.y,
                            })
                        })
                    },
                )
                .when(inserting, |tab| {
                    tab.child(slot(TabTarget::Before(ix)))
                        .child(slot(TabTarget::After(ix)))
                })
                .when(vertical, |tab| {
                    tab.can_drop(filter.clone())
                        .drag_over::<DragPanel>(move |s, _, _, _| {
                            s.border_t_2().border_color(rgb(theme.foreground))
                        })
                        .on_drop(move |drag: &DragPanel, w, cx| {
                            target.drop_panel(drag.clone(), Some(ix), true, w, cx)
                        })
                })
            }))
            .when(inserting, |strip| strip.child(slot(TabTarget::End)))
            .when(vertical, |strip| {
                strip
                    .can_drop(filter)
                    .on_drop(move |drag: &DragPanel, w, cx| {
                        target.drop_panel(drag.clone(), Some(target.panels().len()), true, w, cx)
                    })
            });
        if vertical {
            strip.into_any_element()
        } else {
            frame::strip(theme, strip).into_any_element()
        }
    }

    fn render_drop_indicator(
        &self,
        indicator: DropIndicator,
        _: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        // The frame itself highlights a merge. A split fills half of its
        // inner area, excluding the frame border and any parent offsets.
        let frame = div().absolute().inset_0();
        let half = relative(0.5);
        let preview = match indicator.placement()? {
            Placement::Left => frame.right(half),
            Placement::Right => frame.left(half),
            Placement::Top => frame.bottom(half),
            Placement::Bottom => frame.top(half),
        };
        let skin = self.clone();
        let color = rgb(Theme::app(cx).foreground);
        Some(
            preview
                .drag_over::<DragPanel>(move |style, drag, _, cx| {
                    if skin.owns(drag, cx) {
                        style.border_1().border_color(color)
                    } else {
                        style
                    }
                })
                .drag_over::<AnyDrag>(move |s, _, _, _| s.border_1().border_color(color))
                .into_any_element(),
        )
    }
}
