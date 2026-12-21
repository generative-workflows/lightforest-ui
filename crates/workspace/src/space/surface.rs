use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use gpui::{
    AnyView, App, AppContext, AvailableSpace, Bounds, Context, DispatchPhase, Div, Entity,
    EventEmitter, FocusHandle, HitboxBehavior, InteractiveElement, IntoElement, Modifiers,
    MouseButton, MouseDownEvent, ParentElement, PathBuilder, Pixels, Point, RenderImage,
    RenderOnce, Styled, Task, Window, canvas, div, point, prelude::FluentBuilder, px, rgb, size,
};
use image::{Frame, Rgba, RgbaImage};
use lightforest_ui::gestures::drag::{DragEvent, DragHandle, DragPhase};
use lightforest_ui::theme::Theme;

use super::gesture::{self, Action, Gesture, Press};
use super::handles;
use crate::layout::{EditOptions, Layout, Preview, Rect, RegionId, Surface};

/// The interactive state of one surface. Use [space] to supply the live region views.
pub struct Space {
    layout: Layout,
    active: Option<ActiveEdit>,
    transition: Option<Transition>,
    drags: DragHandle,
    focus: FocusHandle,
    grid: Arc<RenderImage>,
}

/// A move released beyond this surface. A host can claim it by calling
/// [Space::set_layout] in its handler. Otherwise the previewed move lands locally.
/// The position is in window coordinates so the host can hit-test its own targets.
#[derive(Clone, Copy, Debug)]
pub struct RegionDroppedOutside {
    pub region: RegionId,
    pub position: Point<Pixels>,
}

impl EventEmitter<RegionDroppedOutside> for Space {}

// Animate the displayed frames only. Layout and undo see the committed result.
struct Transition {
    start: Instant,
    before: Layout,
    released: Option<(RegionId, Rect)>,
}

impl Transition {
    fn sample(
        &self,
        surface: Surface,
        frames: &[(RegionId, Rect)],
        now: Instant,
    ) -> Option<Vec<(RegionId, Rect)>> {
        let t = now.duration_since(self.start).as_secs_f32() / 0.145;
        if t >= 1. {
            return None;
        }
        let remaining = (1. - t).powi(3);
        let mut from: HashMap<_, _> = self.before.frames(surface).into_iter().collect();
        if let Some((id, ghost)) = self.released {
            from.insert(id, ghost);
        }
        let mut animated = Vec::with_capacity(frames.len());
        for &(id, target) in frames {
            let old = from
                .get(&id)
                .copied()
                .unwrap_or_else(|| target.centered(target.w * 0.9, target.h * 0.9));
            let r = Rect {
                x: target.x + (old.x - target.x) * remaining,
                y: target.y + (old.y - target.y) * remaining,
                w: target.w + (old.w - target.w) * remaining,
                h: target.h + (old.h - target.h) * remaining,
            };
            // A swap must never animate through another region.
            if animated.iter().any(|&(_, other)| r.intersects(other)) {
                return None;
            }
            animated.push((id, r));
        }
        (animated != frames).then_some(animated)
    }
}

struct ActiveEdit {
    gesture: Gesture,
    timer: Option<Task<()>>,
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
                transition: None,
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
        if self.layout != layout {
            self.commit(layout, None, cx);
            cx.notify();
        }
    }

    fn commit(&mut self, layout: Layout, released: Option<(RegionId, Rect)>, cx: &App) {
        let before = std::mem::replace(&mut self.layout, layout);
        self.transition = Some(Transition {
            start: cx.background_executor().now(),
            before,
            released,
        });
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
        let keys = event.modifiers;
        let modified = !keys.control && (keys.alt || (!cfg!(target_os = "macos") && keys.platform));
        let mode = if modified && keys.shift {
            Press::Resize
        } else if modified {
            Press::Move
        } else if event.click_count == 2 {
            Press::Double
        } else {
            Press::Single
        };
        let (id, action) = gesture::press(&self.layout, surface, p, mode)?;
        if self.layout.focused() != Some(id) {
            self.layout.focus(id);
            cx.notify();
        }
        if self.transition.take().is_some() {
            cx.notify();
        }
        let handle = match action {
            Action::Focus => return None,
            Action::Maximize => {
                let mut next = self.layout.clone();
                next.toggle_maximized();
                self.commit(next, None, cx);
                cx.stop_propagation();
                cx.notify();
                return None;
            }
            Action::Drag(handle) => handle,
        };
        let gesture = Gesture::new(&self.layout, surface, id, p, handle, mode)?;
        self.focus.focus(window, cx);
        self.active = Some(ActiveEdit {
            gesture,
            timer: None,
        });
        cx.notify();
        Some(id)
    }

    fn drag(&mut self, event: &DragEvent, bounds: Bounds<Pixels>, cx: &mut Context<Self>) {
        match event.phase {
            DragPhase::Start => {}
            DragPhase::Cancel => self.cancel(cx),
            DragPhase::Update => self.update(local(event.position, bounds), event.modifiers, cx),
            DragPhase::End => {
                let Some(active) = &mut self.active else {
                    return;
                };
                let p = local(event.position, bounds);
                active
                    .gesture
                    .update(p, options(event.modifiers), cx.background_executor().now());
                if let Some(region) = active.gesture.outside_drop(p) {
                    cx.emit(RegionDroppedOutside {
                        region,
                        position: event.position,
                    });
                    // Let the host replace the layout first. set_layout cancels the
                    // gesture, so a transfer never records an intermediate move.
                    let owner = cx.weak_entity();
                    cx.defer(move |cx| {
                        let _ = owner.update(cx, Self::finish);
                    });
                } else {
                    self.finish(cx);
                }
            }
        }
    }

    fn finish(&mut self, cx: &mut Context<Self>) {
        let Some(active) = self.active.take() else {
            return;
        };
        if let Some(released) = active.gesture.preview().ghost {
            self.commit(active.gesture.finish(), Some(released), cx);
        } else {
            self.layout = active.gesture.finish();
        }
        cx.notify();
    }

    fn update(&mut self, pointer: [f32; 2], keys: Modifiers, cx: &mut Context<Self>) {
        let Some(active) = &mut self.active else {
            return;
        };
        let previous = active.gesture.deadline();
        let now = cx.background_executor().now();
        active.gesture.update(pointer, options(keys), now);
        if active.gesture.deadline() != previous {
            active.timer = active.gesture.deadline().map(|deadline| {
                let delay = cx
                    .background_executor()
                    .timer(deadline.saturating_duration_since(now));
                cx.spawn(async move |owner, cx| {
                    delay.await;
                    let _ = owner.update(cx, |space, cx| {
                        if let Some(active) = &mut space.active {
                            active.gesture.tick(cx.background_executor().now());
                            cx.notify();
                        }
                    });
                })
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

    fn stage(self, bounds: Bounds<Pixels>, window: &mut Window, cx: &App) -> Div {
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
            .child(
                canvas(|_, _, _| (), move |b, _, w, _| paint_grid(b, grid, w))
                    .absolute()
                    .inset_0(),
            )
            .child(state.drags.tracker());

        let mut frames;
        let preview = if let Some(active) = &state.active {
            active.gesture.preview()
        } else {
            frames = state.layout.frames(surface);
            if let Some(change) = &state.transition
                && let Some(animated) =
                    change.sample(surface, &frames, cx.background_executor().now())
            {
                frames = animated;
                window.request_animation_frame();
            }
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
                let landing = gesture::landing(&preview, id, destination);
                stage = stage.child(handles::destination(ui, destination, landing));
            }
        }
        for guide in preview.guides.into_iter().flatten() {
            stage = stage.child(placed(guide).bg(ui.accent).opacity(0.48));
        }
        if preview.ghost.is_some() {
            stage = stage.child(handles::move_help(ui, options(window.modifiers())));
        }
        // Listen above the region content, respecting any occluding host overlay.
        stage.child(
            canvas(
                |b, w, _| w.insert_hitbox(b, HitboxBehavior::Normal),
                move |_, hitbox, window, _| {
                    window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                        if phase != DispatchPhase::Capture
                            || event.button != MouseButton::Left
                            || !hitbox.is_hovered(window)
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
                            move |event, _, cx| {
                                let _ = weak.update(cx, |space, cx| space.drag(event, bounds, cx));
                            },
                            window,
                            cx,
                        );
                    });
                },
            )
            .absolute()
            .inset_0(),
        )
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
                            .map(|active| active.gesture.handle().cursor(true));
                        let mut stage = self.stage(bounds, window, cx).into_any_element();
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

fn frame(
    ui: Theme,
    id: RegionId,
    r: Rect,
    layout: &Layout,
    floating: bool,
    view: AnyView,
) -> gpui::Stateful<Div> {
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
        .id(("frame", id.0))
        .absolute()
        .inset_0()
        .child(body)
        .when(!layout.maximized(), |frame| {
            frame.children(handles::elements(r, ui))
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
