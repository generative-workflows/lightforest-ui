//! Drive the public controls across actual GPUI frames.
use anyhow::Result;
use gpui::{
    Context, Modifiers, MouseButton, MouseDownEvent, PlatformInput, ScrollDelta, ScrollEvent, point,
};
use lightforest_ui::{
    gesture::Modifier,
    media::{Camera, Stage},
    prelude::*,
    viewport::{Orbit, OrbitCamera},
};

use super::headless::Harness;

#[derive(Clone, Copy)]
struct Viewers {
    plots: [OrbitCamera; 2],
    image: Camera,
    scrolls: usize,
}

impl Render for Viewers {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        column()
            .size_full()
            .on_scroll(cx.listener(|s, _, _, _| s.scrolls += 1))
            .child(row().h(px(200.)).w_full().children([0usize, 1].map(|i| {
                let owner = owner.clone();
                div()
                    .id(i)
                    .size(px(200.))
                    .relative()
                    .child(
                        self.plots[i].controls("camera", Modifier::Alt, move |camera, _, cx| {
                            let _ = owner.update(cx, |s, cx| {
                                s.plots[i] = camera;
                                cx.notify()
                            });
                        }),
                    )
            })))
            .child(div().w_full().h(px(200.)).child(
                Stage::new([400., 200.], [400., 200.]).interactive(
                    "media",
                    self.image,
                    div().size_full(),
                    move |camera, _, cx| {
                        let _ = owner.update(cx, |s, cx| {
                            s.image = camera;
                            cx.notify()
                        });
                    },
                ),
            ))
    }
}

fn state(h: &mut Harness<Viewers>) -> Result<Viewers> {
    h.cx.update(|cx| h.window.read_with(cx, |s, _| *s))
}

fn wheel(x: f32, y: f32, dx: f32, dy: f32) -> PlatformInput {
    PlatformInput::Scroll(ScrollEvent {
        position: point(px(x), px(y)),
        delta: ScrollDelta::Pixels(point(px(dx), px(dy))),
        ..Default::default()
    })
}

pub fn check() -> Result<()> {
    let initial: OrbitCamera = Orbit {
        pitch: 120_f32.to_radians(),
        yaw: 0.,
    }
    .into();
    let mut h = Harness::new(400., 400., 1., |_, cx| {
        cx.new(|_| Viewers {
            plots: [initial; 2],
            image: Camera::FIT,
            scrolls: 0,
        })
    })?;
    h.down(50., 100., 1)?;
    assert_eq!(state(&mut h)?.plots[0], initial);
    h.move_to(80., 120., true)?;
    let rotated = state(&mut h)?.plots;
    assert_ne!(rotated[0].orbit, initial.orbit);
    assert_eq!(rotated[1], initial);
    h.event(wheel(80., 120., 0., 120.))?;
    assert_eq!(state(&mut h)?.plots, rotated);
    h.press("escape")?;
    h.up(80., 120.)?;
    assert_eq!(state(&mut h)?.plots, [initial; 2]);

    // Both trackpad deltas arrive before the next draw.
    h.move_to(50., 100., false)?;
    h.cx.update_window(h.window.into(), |_, w, cx| {
        for _ in 0..2 {
            w.dispatch_event(wheel(50., 100., 0., 120.), cx);
        }
    })?;
    h.draw()?;
    let zoomed = state(&mut h)?.plots;
    assert!((zoomed[0].view.scale() - 2.).abs() < 1e-5);
    assert!((zoomed[0].view.point([0.25, 0.5])[0] - 0.25).abs() < 1e-5);
    assert_eq!(zoomed[1], initial);
    h.event(PlatformInput::MouseDown(MouseDownEvent {
        position: point(px(50.), px(100.)),
        button: MouseButton::Left,
        modifiers: Modifiers {
            alt: true,
            ..Default::default()
        },
        ..Default::default()
    }))?;
    // Releasing Alt mid-gesture must leave the tool fixed.
    h.move_to(70., 105., true)?;
    h.up(70., 105.)?;
    let after = state(&mut h)?;
    assert_eq!(after.plots[0].orbit, initial.orbit);
    assert_ne!(after.plots[0].view, zoomed[0].view);
    assert_eq!(after.scrolls, 0);

    h.move_to(150., 310., false)?;
    h.event(wheel(150., 310., 0., -120.))?;
    h.event(wheel(150., 310., 120., 1.))?;
    assert_eq!(state(&mut h)?.scrolls, 2);
    assert_eq!(state(&mut h)?.image, Camera::FIT);
    h.event(wheel(150., 310., 0., 240.))?;
    assert_eq!(state(&mut h)?.scrolls, 2);
    assert_eq!(state(&mut h)?.image.scale, 2.);
    h.event(wheel(150., 310., 0., 240.))?;
    assert_eq!(state(&mut h)?.image.scale, 4.);
    h.event(wheel(150., 310., 0., 1.))?;
    assert_eq!(state(&mut h)?.scrolls, 3);
    Ok(())
}
