//! Primary-button drags shared by the elements of a view.
use std::cell::OnceCell;
use std::mem;
use std::rc::Rc;

use gpui::{
    App, AppContext, Bounds, DispatchPhase, Element, ElementId, Entity, InteractiveElement,
    IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, Stateful, Styled, Subscription, Window, canvas,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DragStart {
    Immediate,
    /// Start after moving more than two logical pixels, matching GPUI.
    Threshold,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DragPhase {
    Start,
    Update,
    End,
    Cancel,
}

/// Window coordinates in logical pixels. Origin and bounds are fixed at press time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragEvent {
    pub phase: DragPhase,
    pub origin: Point<Pixels>,
    pub position: Point<Pixels>,
    pub bounds: Bounds<Pixels>,
    pub modifiers: Modifiers,
}

impl DragEvent {
    pub fn displacement(&self) -> Point<Pixels> {
        self.position - self.origin
    }
}

type Listener = Rc<dyn Fn(&DragEvent, &mut Window, &mut App)>;

struct Press {
    id: ElementId,
    origin: Point<Pixels>,
    bounds: Bounds<Pixels>,
    modifiers: Modifiers,
    listener: Listener,
    _escape: Subscription,
}

impl Press {
    fn event(&self, phase: DragPhase, position: Point<Pixels>, modifiers: Modifiers) -> DragEvent {
        DragEvent {
            phase,
            origin: self.origin,
            position,
            bounds: self.bounds,
            modifiers,
        }
    }
}

enum State {
    Idle,
    Pressed(Press),
    Dragging(Press),
    Consumed,
}

/// One active press per view. Attach a single [tracker](Self::tracker) at the root.
#[derive(Clone)]
pub struct DragHandle(Entity<State>);

impl DragHandle {
    pub fn new(cx: &mut App) -> Self {
        Self(cx.new(|_| State::Idle))
    }

    /// Stays true through mouse-up bubbling until the next primary press.
    pub fn is_consumed(&self, cx: &App) -> bool {
        matches!(self.0.read(cx), State::Consumed | State::Dragging(_))
    }

    pub fn active_id<'a>(&self, cx: &'a App) -> Option<&'a ElementId> {
        match self.0.read(cx) {
            State::Pressed(press) | State::Dragging(press) => Some(&press.id),
            _ => None,
        }
    }

    /// Release a disappearing target without calling its listener.
    pub fn abandon(&self, cx: &mut App) {
        if self.active_id(cx).is_some() {
            self.replace(State::Consumed, cx);
        }
    }

    /// Paint once per view so moves and releases keep reaching the pressed
    /// element even outside its bounds. Leave mounted through the next press
    /// if the view filters clicks with `is_consumed`.
    pub fn tracker(&self) -> impl IntoElement + use<> {
        let handle = self.clone();
        canvas(
            |_, _, _| (),
            move |_, _, window, _| {
                let down = handle.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                        down.finish(DragPhase::Cancel, window, cx);
                        if down.is_consumed(cx) {
                            down.replace(State::Idle, cx);
                        }
                    }
                });
                let movement = handle.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture && movement.active_id(cx).is_some() {
                        if event.pressed_button == Some(MouseButton::Left) {
                            movement.advance(event, window, cx);
                        } else {
                            movement.finish(DragPhase::Cancel, window, cx);
                        }
                    }
                });
                window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture && event.button == MouseButton::Left {
                        handle.finish(DragPhase::End, window, cx);
                    }
                });
            },
        )
        .absolute()
    }

    /// Claim a primary press during capture, before nested elements can handle it.
    /// Call from a descendant of the tracker owner, after hit testing the press.
    pub fn capture(
        &self,
        id: ElementId,
        event: &MouseDownEvent,
        bounds: Bounds<Pixels>,
        listener: impl Fn(&DragEvent, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        if event.button != MouseButton::Left || !matches!(self.0.read(cx), State::Idle) {
            return;
        }
        let press = self.press(id, event, bounds, Rc::new(listener), window, cx);
        cx.stop_propagation();
        self.begin(press, window, cx);
    }

    fn press(
        &self,
        id: ElementId,
        event: &MouseDownEvent,
        bounds: Bounds<Pixels>,
        listener: Listener,
        window: &Window,
        cx: &mut App,
    ) -> Press {
        let weak = self.0.downgrade();
        let window_id = window.window_handle().window_id();
        let escape = cx.intercept_keystrokes(move |key, window, cx| {
            if key.keystroke.key == "escape"
                && window.window_handle().window_id() == window_id
                && let Some(state) = weak.upgrade()
            {
                DragHandle(state).finish(DragPhase::Cancel, window, cx);
                cx.stop_propagation();
            }
        });
        Press {
            id,
            origin: event.position,
            modifiers: event.modifiers,
            bounds,
            listener,
            _escape: escape,
        }
    }

    fn replace(&self, next: State, cx: &mut App) -> State {
        self.0.update(cx, |state, _| mem::replace(state, next))
    }

    fn begin(&self, press: Press, window: &mut Window, cx: &mut App) {
        let event = press.event(DragPhase::Start, press.origin, press.modifiers);
        let listener = press.listener.clone();
        self.replace(State::Dragging(press), cx);
        listener(&event, window, cx);
    }

    fn advance(&self, motion: &MouseMoveEvent, window: &mut Window, cx: &mut App) {
        if let State::Pressed(press) = self.0.read(cx)
            && (motion.position - press.origin).magnitude() > 2.
            && let State::Pressed(press) = self.replace(State::Idle, cx)
        {
            self.begin(press, window, cx);
        }
        // A start listener may have abandoned the gesture.
        if let State::Dragging(press) = self.0.read(cx) {
            let event = press.event(DragPhase::Update, motion.position, motion.modifiers);
            let listener = press.listener.clone();
            listener(&event, window, cx);
        }
    }

    fn finish(&self, phase: DragPhase, window: &mut Window, cx: &mut App) {
        let next = match self.0.read(cx) {
            State::Pressed(_) if phase == DragPhase::End => State::Idle,
            State::Pressed(_) | State::Dragging(_) => State::Consumed,
            State::Idle | State::Consumed => return,
        };
        if let State::Dragging(press) = self.replace(next, cx) {
            let event = press.event(phase, window.mouse_position(), window.modifiers());
            (press.listener)(&event, window, cx);
        }
    }
}

pub trait DragExt: Sized {
    /// Use a stable element ID unique within the handle. The press keeps its
    /// listener across redraws. Use `cx.listener` to access current view state.
    fn on_drag_gesture(
        self,
        handle: &DragHandle,
        start: DragStart,
        listener: impl Fn(&DragEvent, &mut Window, &mut App) + 'static,
    ) -> Self;
}

impl<E: Element + InteractiveElement + ParentElement> DragExt for Stateful<E> {
    fn on_drag_gesture(
        self,
        handle: &DragHandle,
        start: DragStart,
        listener: impl Fn(&DragEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let Some(id) = Element::id(&self) else {
            return self;
        };
        let handle = handle.clone();
        let listener = Rc::new(listener);
        // GPUI's mouse-down listener gets the hit test and bubbling order,
        // but only the paint pass has the bounds for this frame.
        let bounds = Rc::new(OnceCell::new());
        let measured = bounds.clone();
        self.child(
            canvas(
                |_, _, _| (),
                move |bounds, _, _, _| {
                    let _ = measured.set(bounds);
                },
            )
            .absolute()
            .inset_0(),
        )
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            let Some(&bounds) = bounds.get() else { return };
            if !matches!(handle.0.read(cx), State::Idle) {
                return;
            }
            let press = handle.press(id.clone(), event, bounds, listener.clone(), window, cx);
            match start {
                DragStart::Immediate => handle.begin(press, window, cx),
                DragStart::Threshold => {
                    handle.replace(State::Pressed(press), cx);
                }
            }
        })
    }
}
