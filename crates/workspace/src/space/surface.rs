use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AnyView, App, AppContext, AvailableSpace, Bounds, Context, DispatchPhase, Div, Entity,
    FocusHandle, InteractiveElement, IntoElement, Modifiers, MouseButton, MouseDownEvent,
    ParentElement, PathBuilder, Pixels, Point, RenderImage, RenderOnce, Styled, Task, Window,
    canvas, div, point, prelude::FluentBuilder, px, rgb, rgba, size,
};
use image::{Frame, Rgba, RgbaImage};
use lightforest_ui::gestures::drag::{DragEvent, DragHandle, DragPhase};
use lightforest_ui::theme::Theme;

use super::handles::{self, Handle};
use crate::layout::{Edit, EditOptions, Layout, Preview, Rect, RegionId, Surface};

const FIT_DWELL: Duration = Duration::from_millis(350);
const FIT_TOLERANCE: f32 = 4.;

/// The interactive state of one surface. Use [space] to supply the live region views.
pub struct Space {
    layout: Layout,
    active: Option<ActiveEdit>,
    drags: DragHandle,
    focus: FocusHandle,
    grid: Arc<RenderImage>,
}

struct ActiveEdit {
    handle: Handle,
    edit: Edit,
    hover: Option<Hover>,
}

struct Hover {
    slot: Rect,
    anchor: [f32; 2],
    state: Dwell,
}

enum Dwell {
    Waiting { _timer: Task<()> },
    Ready,
}

impl ActiveEdit {
    fn update(&mut self, pointer: [f32; 2], keys: Modifiers) {
        self.edit.update(pointer, options(keys));
        let Some(hover) = &self.hover else { return };
        // Measure from the start of the dwell so slow movement also breaks it.
        let [x, y] = hover.anchor;
        if self.edit.fit_target() != Some(hover.slot)
            || (pointer[0] - x).hypot(pointer[1] - y) > FIT_TOLERANCE
        {
            self.hover = None;
        } else if matches!(hover.state, Dwell::Ready) {
            self.edit.accept_fit();
        }
    }
}

impl Space {
    pub fn new(layout: Layout, window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| {
            cx.observe_window_activation(window, |space: &mut Self, window, cx| {
                if !window.is_window_active() {
                    space.cancel(cx);
                }
            })
            .detach();
            cx.observe_window_bounds(window, |space: &mut Self, _, cx| space.cancel(cx))
                .detach();
            Self {
                layout,
                active: None,
                drags: DragHandle::new(cx),
                focus: cx.focus_handle(),
                grid: dot_grid(),
            }
        })
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn set_layout(&mut self, layout: Layout, cx: &mut Context<Self>) {
        self.cancel(cx);
        self.layout = layout;
        cx.notify();
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.active.take().is_some() {
            self.drags.abandon(cx);
            cx.notify();
        }
    }

    fn press(
        &mut self,
        event: &MouseDownEvent,
        bounds: Bounds<Pixels>,
        surface: Surface,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<RegionId> {
        let p = local(event.position, bounds);
        let (id, frame, hit) =
            self.layout
                .frames(surface)
                .into_iter()
                .rev()
                .find_map(|(id, frame)| {
                    let hit = Handle::hit_test(frame, p);
                    (hit.is_some() || frame.contains(p)).then_some((id, frame, hit))
                })?;
        if self.layout.focused() != Some(id) {
            self.layout.focus(id);
            cx.notify();
        }
        let keys = event.modifiers;
        let modified = !keys.control && (keys.alt || (!cfg!(target_os = "macos") && keys.platform));
        if !modified && hit == Some(Handle::Grip) && event.click_count == 2 {
            self.layout.toggle_maximized();
            cx.stop_propagation();
            cx.notify();
            return None;
        }
        let handle = match (modified, keys.shift) {
            (true, true) => Handle::nearest_corner(frame, p),
            (true, false) => Handle::Grip,
            (false, _) => hit?,
        };
        let edit = self
            .layout
            .edit(surface, id, p, handle.operation(modified))?;
        self.focus.focus(window, cx);
        self.active = Some(ActiveEdit {
            handle,
            edit,
            hover: None,
        });
        cx.notify();
        Some(id)
    }

    fn drag(&mut self, event: &DragEvent, cx: &mut Context<Self>) {
        match event.phase {
            DragPhase::Start => {}
            DragPhase::Cancel => self.cancel(cx),
            DragPhase::Update => {
                self.update(local(event.position, event.bounds), event.modifiers, cx)
            }
            DragPhase::End => {
                if let Some(mut active) = self.active.take() {
                    active.update(local(event.position, event.bounds), event.modifiers);
                    self.layout = active.edit.finish();
                    cx.notify();
                }
            }
        }
    }

    fn update(&mut self, pointer: [f32; 2], keys: Modifiers, cx: &mut Context<Self>) {
        let Some(active) = &mut self.active else {
            return;
        };
        active.update(pointer, keys);
        if active.hover.is_none()
            && let Some(slot) = active.edit.fit_target()
        {
            let delay = cx.background_executor().timer(FIT_DWELL);
            let timer = cx.spawn(async move |owner, cx| {
                delay.await;
                let _ = owner.update(cx, |space, cx| {
                    if let Some(active) = &mut space.active
                        && let Some(hover) = &mut active.hover
                        && hover.slot == slot
                        && hover.anchor == pointer
                    {
                        hover.state = Dwell::Ready;
                        active.edit.accept_fit();
                        cx.notify();
                    }
                });
            });
            active.hover = Some(Hover {
                slot,
                anchor: pointer,
                state: Dwell::Waiting { _timer: timer },
            });
        }
        cx.notify();
    }
}

fn options(keys: Modifiers) -> EditOptions {
    EditOptions {
        force_float: keys.shift,
        disable_snapping: keys.control,
    }
}

fn local(point: Point<Pixels>, bounds: Bounds<Pixels>) -> [f32; 2] {
    [
        f32::from(point.x - bounds.origin.x),
        f32::from(point.y - bounds.origin.y),
    ]
}

#[derive(IntoElement)]
pub struct SpaceElement {
    state: Entity<Space>,
    theme: Theme,
    views: HashMap<RegionId, AnyView>,
}

/// Build a frame without taking ownership of the application’s region registry.
pub fn space(state: &Entity<Space>, theme: &Theme) -> SpaceElement {
    SpaceElement {
        state: state.clone(),
        theme: *theme,
        views: HashMap::new(),
    }
}

impl SpaceElement {
    /// Supply one live view per layout ID. The same entity can move between slots.
    pub fn regions<V: Into<AnyView>>(
        mut self,
        views: impl IntoIterator<Item = (RegionId, V)>,
    ) -> Self {
        self.views
            .extend(views.into_iter().map(|(id, v)| (id, v.into())));
        self
    }

    fn stage(self, bounds: Bounds<Pixels>, cx: &App) -> Div {
        let ui = self.theme;
        let surface = Surface {
            bounds: Rect {
                x: 0.,
                y: 0.,
                w: bounds.size.width.into(),
                h: bounds.size.height.into(),
            },
            gap: ui.gap.into(),
        };
        let state = self.state.read(cx);
        let grid = state.grid.clone();
        let owner = self.state.clone();
        let modifiers = self.state.clone();
        let mut stage = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .bg(ui.canvas)
            .track_focus(&state.focus)
            .on_modifiers_changed(move |event, window, cx| {
                if modifiers.read(cx).active.is_some() {
                    modifiers.update(cx, |space, cx| {
                        space.update(local(window.mouse_position(), bounds), event.modifiers, cx)
                    });
                }
            })
            .child(state.drags.tracker())
            .child(
                canvas(
                    |_, _, _| (),
                    move |b, _, window, _| {
                        paint_grid(b, grid, window);
                        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                            if phase != DispatchPhase::Capture
                                || event.button != MouseButton::Left
                                || !bounds.contains(&event.position)
                            {
                                return;
                            }
                            let Some(id) = owner.update(cx, |space, cx| {
                                space.press(event, bounds, surface, window, cx)
                            }) else {
                                return;
                            };
                            let handle = owner.read(cx).drags.clone();
                            let weak = owner.downgrade();
                            handle.capture(
                                ("region", id.0).into(),
                                event,
                                bounds,
                                move |event, _, cx| {
                                    let _ = weak.update(cx, |space, cx| space.drag(event, cx));
                                },
                                window,
                                cx,
                            );
                        });
                    },
                )
                .absolute()
                .inset_0(),
            );

        let frames;
        let preview = if let Some(active) = &state.active {
            active.edit.preview()
        } else {
            frames = state.layout.frames(surface);
            Preview {
                layout: &state.layout,
                frames: &frames,
                ghost: None,
                destination: None,
                guides: [None; 2],
            }
        };
        let layout = preview.layout;
        for &(id, r) in preview.frames {
            if preview.ghost.is_some_and(|(moving, _)| moving == id) {
                continue;
            }
            if let Some(view) = self.views.get(&id) {
                stage = stage.child(frame(ui, id, r, layout, layout.floating(id), view.clone()));
            }
        }
        if let Some((id, r)) = preview.ghost
            && let Some(view) = self.views.get(&id)
        {
            let opacity = if preview.destination.is_some() {
                0.55
            } else {
                0.86
            };
            stage = stage.child(frame(ui, id, r, layout, true, view.clone()).opacity(opacity));
            if let Some(destination) = preview.destination {
                stage = stage.child(
                    placed(destination)
                        .rounded(ui.gap * 2.)
                        .border_1()
                        .border_color(ui.foreground)
                        .bg(rgba(0xffffff0a)),
                );
            }
        }
        for guide in preview.guides.into_iter().flatten() {
            stage = stage.child(placed(guide).bg(ui.accent).opacity(0.48));
        }
        stage
    }
}

impl RenderOnce for SpaceElement {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let ui = self.theme;
        // Use the actual allocated bounds, including when embedded beside a sidebar.
        div()
            .id(("space", self.state.entity_id()))
            .size_full()
            .bg(ui.canvas)
            .p(ui.gap)
            .child(
                canvas(
                    move |bounds, window, cx| {
                        let cursor = self
                            .state
                            .read(cx)
                            .active
                            .as_ref()
                            .map(|active| active.handle.cursor(true));
                        let mut stage = self.stage(bounds, cx).into_any_element();
                        stage.prepaint_as_root(
                            bounds.origin,
                            bounds.size.map(AvailableSpace::Definite),
                            window,
                            cx,
                        );
                        (stage, cursor)
                    },
                    |_, (mut stage, cursor), window, cx| {
                        stage.paint(window, cx);
                        if let Some(cursor) = cursor {
                            window.set_window_cursor_style(cursor);
                        }
                    },
                )
                .size_full(),
            )
    }
}

pub fn placed(r: Rect) -> Div {
    div()
        .absolute()
        .left(px(r.x))
        .top(px(r.y))
        .w(px(r.w))
        .h(px(r.h))
}

fn frame(ui: Theme, id: RegionId, r: Rect, layout: &Layout, floating: bool, view: AnyView) -> Div {
    let border = if layout.focused() == Some(id) {
        ui.muted
    } else if floating {
        ui.border
    } else {
        rgb(0x323232)
    };
    let radius = ui.gap * 2.;
    let body = placed(r)
        .id(("region", id.0))
        .occlude()
        .rounded(radius)
        .overflow_hidden()
        .bg(ui.surface)
        .border_1()
        .border_color(border)
        .when(floating, |d| d.shadow_lg())
        .child(view)
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let bounds = bounds.dilate(px(1.));
                    let radius = radius
                        .min(bounds.size.width * 0.5)
                        .min(bounds.size.height * 0.5);
                    // GPUI clips children to a rectangle. Cover just the four corner notches.
                    for (corner, x, y) in [
                        (bounds.origin, 1., 1.),
                        (bounds.top_right(), -1., 1.),
                        (bounds.bottom_right(), -1., -1.),
                        (bounds.bottom_left(), 1., -1.),
                    ] {
                        let mut path = PathBuilder::fill();
                        path.move_to(corner);
                        path.line_to(corner + point(radius * x, px(0.)));
                        path.arc_to(
                            point(radius, radius),
                            px(0.),
                            false,
                            x * y < 0.,
                            corner + point(px(0.), radius * y),
                        );
                        path.close();
                        if let Ok(path) = path.build() {
                            window.paint_path(path, ui.canvas);
                        }
                    }
                },
            )
            .absolute()
            .inset_0(),
        );
    div()
        .absolute()
        .inset_0()
        .child(body)
        .when(!layout.maximized(), |frame| {
            frame.children(handles::elements(r, ui, border))
        })
}

const TILE: u32 = 384;

fn dot_grid() -> Arc<RenderImage> {
    let pixels = RgbaImage::from_fn(TILE, TILE, |x, y| {
        if (5..7).contains(&(x % 12)) && (5..7).contains(&(y % 12)) {
            Rgba([42, 39, 39, 255]) // GPUI consumes BGRA bytes.
        } else {
            Rgba([0, 0, 0, 0])
        }
    });
    Arc::new(RenderImage::new(vec![Frame::new(pixels)]))
}

fn paint_grid(bounds: Bounds<Pixels>, grid: Arc<RenderImage>, window: &mut Window) {
    let span = px(TILE as f32);
    let mut y = px(0.);
    while y < bounds.size.height {
        let mut x = px(0.);
        while x < bounds.size.width {
            let tile = Bounds::new(bounds.origin + point(x, y), size(span, span));
            let _ = window.paint_image(tile, tile, Default::default(), grid.clone(), 0, false);
            x += span;
        }
        y += span;
    }
}
