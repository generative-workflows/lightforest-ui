use super::headless::Harness;
use anyhow::{Result, ensure};
use gpui::{Context, PlatformInput, ScrollDelta, ScrollEvent, point};
use lightforest_ui::{
    model::{Axis, Camera, Material, MeshPart, Model, ModelView, Renderer, Vertex},
    prelude::*,
};

struct Inspector {
    model: Model,
    view: ModelView,
    scrolls: usize,
}
impl Render for Inspector {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let tools = owner.clone();
        let t = Theme::app(cx);
        t.surface()
            .relative()
            .on_scroll(cx.listener(|s, _, _, _| s.scrolls += 1))
            .child(self.view.viewport("shape", &self.model, move |v, _, cx| {
                let _ = owner.update(cx, |s, cx| {
                    s.view = v;
                    cx.notify()
                });
            }))
            .child(
                self.view
                    .tools("tools", t, move |v, cx| {
                        let _ = tools.update(cx, |s, cx| {
                            s.view = v;
                            cx.notify()
                        });
                    })
                    .absolute()
                    .bottom_0()
                    .right_0(),
            )
    }
}

pub fn check() -> Result<()> {
    let renderer = pollster::block_on(Renderer::new())?;
    let face = |z, color| MeshPart {
        vertices: [[-1., -1., z], [1., -1., z], [0., 1., z]]
            .map(Vertex::new)
            .into(),
        indices: vec![0, 1, 2],
        material: Material {
            color,
            ..Default::default()
        },
    };
    let model = renderer.upload(vec![
        face(0.2, [1., 0., 0., 1.]),
        face(-0.2, [0., 1., 0., 1.]),
    ])?;
    let initial = ModelView {
        camera: Camera::default().snap(Axis::Z, true),
        wireframe: false,
    };
    let mut h = Harness::new(320., 240., 1., move |_, cx| {
        cx.new(|_| Inspector {
            model,
            view: initial,
            scrolls: 0,
        })
    })?;
    h.draw()?;
    let read = |h: &mut Harness<Inspector>| h.cx.update(|cx| h.window.read_with(cx, |s, _| s.view));
    let image = h.cx.capture_screenshot(h.window.into())?;
    let [r, g, _, _] = image.get_pixel(160, 120).0;
    ensure!(
        r > 140 && g < 100,
        "near red triangle must occlude green, got {r} {g}"
    );
    h.down(145., 120., 1)?;
    h.move_to(200., 95., true)?;
    ensure!(read(&mut h)? != initial, "orbit");
    h.press("escape")?;
    h.up(200., 95.)?;
    ensure!(read(&mut h)? == initial, "cancel orbit");
    h.down(145., 120., 1)?;
    h.move_to(200., 95., true)?;
    h.move_to(145., 120., true)?;
    h.up(145., 120.)?;
    ensure!(read(&mut h)? == initial, "closed orbit");
    h.event(PlatformInput::Scroll(ScrollEvent {
        position: point(px(140.), px(95.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(65.))),
        ..Default::default()
    }))?;
    ensure!(read(&mut h)?.camera.zoom() > 1.);
    ensure!(h.cx.update(|cx| h.window.read_with(cx, |s, _| s.scrolls))? == 0);
    h.click(300., 46.)?;
    ensure!(read(&mut h)?.camera.direction(Axis::X)[2] > 0.99, "click X");
    h.click(274., 46.)?;
    ensure!(read(&mut h)?.camera.direction(Axis::X)[2] < -0.99, "flip X");
    h.click(276., 226.)?;
    ensure!(read(&mut h)?.wireframe);
    h.click(306., 226.)?;
    ensure!(read(&mut h)?.camera == Camera::default() && read(&mut h)?.wireframe);
    h.click(130., 110.)?;
    h.press("left")?;
    ensure!(read(&mut h)?.camera != Camera::default());
    h.press("home")?;
    ensure!(read(&mut h)?.camera == Camera::default());
    Ok(())
}
