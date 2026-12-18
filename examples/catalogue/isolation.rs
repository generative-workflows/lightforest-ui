//! Exercise controls in separate groups and independent transactions.
use super::headless::Harness;
use anyhow::{Result, ensure};
use gpui::{
    Context, MouseButton, MouseUpEvent, PlatformInput, ScrollDelta, ScrollEvent, Window, div,
    point, prelude::*, px,
};
use lightforest_ui::{
    gesture::Phase,
    graph::{Camera, Scene},
    history::History,
    mapping::{Interpolation, Points},
    media,
    number::{NumberField, Range},
    theme::Theme,
    timeline::{Sequence, TrackEvent, TrackTimeline, Unit},
};
use std::rc::Rc;

struct Fields(f32);
impl Render for Fields {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::app(cx);
        let owner = cx.weak_entity();
        t.surface()
            .children(["Piano", "Bass"].map(|name| {
                t.group(
                    name,
                    name,
                    true,
                    |_, _| {},
                    || t.name_field("name", name, |_, _| {}),
                )
            }))
            .child(t.slider("slider", 0.2, "Other", |_, _, _| {}))
            .child(NumberField::new(
                "value",
                Range::PERCENT,
                self.0,
                0.,
                move |v, _, cx| {
                    let _ = owner.update(cx, |s, cx| {
                        s.0 = v;
                        cx.notify()
                    });
                },
            ))
    }
}
fn fields() -> Result<()> {
    let mut h = Harness::new(250., 240., 1., |_, cx| cx.new(|_| Fields(20.)))?;
    let before = h.cx.capture_screenshot(h.window.into())?;
    h.down(50., 48., 2)?;
    h.event(PlatformInput::MouseUp(MouseUpEvent {
        position: point(px(50.), px(48.)),
        button: MouseButton::Left,
        click_count: 2,
        ..Default::default()
    }))?;
    h.draw()?;
    let after = h.cx.capture_screenshot(h.window.into())?;
    let changed = |row| {
        (row..row + 32).any(|y| (0..250).any(|x| before.get_pixel(x, y) != after.get_pixel(x, y)))
    };
    ensure!(
        changed(32) && !changed(96),
        "rename crossed group boundaries"
    );
    h.press("escape")?;
    h.click(75., 176.)?;
    h.down(45., 144., 1)?;
    h.move_to(80., 144., true)?;
    h.press("right")?;
    let value = h.cx.update(|cx| h.window.read_with(cx, |m, _| m.0))?;
    ensure!(value == 21., "unrelated drag suppressed field step");
    h.up(80., 144.)
}
struct Curve(Points<f32>);
impl Render for Curve {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.weak_entity();
        self.0.curve(
            "data",
            Interpolation::Linear,
            0xFFFFFF,
            move |val, _, cx| {
                let _ = weak.update(cx, |m, cx| {
                    m.0 = val;
                    cx.notify();
                });
            },
        )
    }
}
fn curve() -> Result<()> {
    let mut h = Harness::new(400., 200., 1., |_, cx| {
        cx.new(|_| Curve(Points::new(vec![(0., 0.), (0.5, 0.5), (1., 1.)]).unwrap()))
    })?;
    h.down(200., 100., 1)?;
    h.move_to(222., 110., true)?;
    h.cx.update(|cx| {
        h.window.update(cx, |m, _, cx| {
            assert_eq!(m.0.selected(), 1);
            let _ = m.0.delete();
            cx.notify()
        })
    })?;
    h.draw()?;
    h.up(222., 110.)?;
    h.draw()?;
    let points =
        h.cx.update(|cx| h.window.read_with(cx, |m, _| m.0.clone()))?;
    ensure!(
        points.values() == [(0., 0.), (1., 1.)],
        "released drag resurrected point"
    );
    Ok(())
}
struct Sheet {
    timeline: TrackTimeline,
    cancelled: Vec<u32>,
}
impl Render for Sheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        self.timeline.render(
            "tracks",
            78,
            Unit::Frames,
            |_| div(),
            |_| (0, div()),
            move |event, cx| {
                if let TrackEvent::Seek(t, Phase::Cancel) | TrackEvent::Empty(t, Phase::Cancel) =
                    event
                {
                    let _ = owner.update(cx, |m, _| m.cancelled.push(t));
                }
            },
        )
    }
}
fn seek() -> Result<()> {
    let s = Sequence::new(100, vec![false], vec![]).unwrap();
    let mut h = Harness::new(512., 160., 1., |_, cx| {
        cx.new(|_| Sheet {
            timeline: TrackTimeline::new(&s),
            cancelled: vec![],
        })
    })?;
    for y in [15., 61.] {
        h.down(212., y, 1)?;
        h.move_to(312., y, true)?;
        h.press("escape")?;
        h.up(312., y)?;
    }
    let frames =
        h.cx.update(|cx| h.window.read_with(cx, |m, _| m.cancelled.clone()))?;
    ensure!(frames == [78, 78], "inconsistent cancellation {frames:?}");
    Ok(())
}
struct Pan<T>(History<T>);
impl Render for Pan<Camera> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.weak_entity();
        Rc::new(Scene::<usize>::new([])).viewport(
            "scene",
            *self.0.value(),
            |_, _| div(),
            move |val, p, cx| {
                let _ = weak.update(cx, |m, cx| {
                    m.0.edit(p, |c| *c = val);
                    cx.notify();
                });
            },
        )
    }
}
impl Render for Pan<media::Camera> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let weak = cx.weak_entity();
        media::Stage::new([400., 200.], [400., 200.]).interactive(
            "stage",
            *self.0.value(),
            div(),
            move |val, p, cx| {
                let _ = weak.update(cx, |m, cx| {
                    m.0.edit(p, |c| *c = val);
                    cx.notify();
                });
            },
        )
    }
}
fn pan<T: Copy + PartialEq + 'static>(initial: T) -> Result<()>
where
    Pan<T>: Render,
{
    let mut h = Harness::new(400., 200., 1., move |_, cx| {
        cx.new(|_| Pan(History::new(initial, 10)))
    })?;
    let read = |h: &mut Harness<Pan<T>>| {
        h.cx.update(|cx| h.window.read_with(cx, |m, _| *m.0.value()))
    };
    let wheel = || {
        PlatformInput::Scroll(ScrollEvent {
            position: point(px(110.), px(50.)),
            delta: ScrollDelta::Pixels(point(px(0.), px(120.))),
            ..Default::default()
        })
    };
    h.down(50., 50., 1)?;
    h.move_to(110., 50., true)?;
    ensure!(read(&mut h)? != initial, "missing pan");
    h.event(wheel())?;
    h.press("escape")?;
    h.up(110., 50.)?;
    h.move_to(110., 50., false)?;
    ensure!(read(&mut h)? == initial, "wheel committed a pan");
    h.event(wheel())?;
    ensure!(
        read(&mut h)? != initial,
        "wheel stopped working after pan {}",
        std::any::type_name::<T>()
    );
    Ok(())
}
struct StatusView(media::Status);
impl Render for StatusView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme {
            canvas: 0x224466,
            ..Theme::app(cx)
        };
        theme.media(self.0, || div().into_any_element(), div())
    }
}
pub fn check() -> Result<()> {
    use media::Status;
    fields()?;
    seek()?;
    curve()?;
    pan(Camera {
        zoom: 1.,
        offset: Default::default(),
    })?;
    pan(media::Camera {
        scale: 2.,
        x: 0.,
        y: 0.,
    })?;
    for state in [
        Status::Ready,
        Status::Loading("Loading"),
        Status::Empty("Empty"),
        Status::Error("Error"),
    ] {
        let mut view = Harness::new(300., 180., 1., move |_, cx| cx.new(|_| StatusView(state)))?;
        let color = view
            .cx
            .capture_screenshot(view.window.into())?
            .get_pixel(10, 10)
            .0;
        ensure!(color == [34, 68, 102, 255], "lost media theme in {state:?}");
    }
    Ok(())
}
