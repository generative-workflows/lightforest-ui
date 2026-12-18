use super::headless::Harness;
use anyhow::{Result, ensure};
use gpui::{Context, MouseButton, Render};
use lightforest_ui::prelude::*;

#[derive(Default)]
struct Display {
    presses: usize,
    runs: usize,
}

impl Render for Display {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::app(cx);
        let tile = |color| ui.overlay(div().size(px(16.)).bg(rgb(color)));
        let readout = ui.text_overlay("Sample").inspect("cursor", |text, p| {
            text.marker([p.x, p.y], 0xff0000)
                .stat("X", "value", 0xffffff)
        });
        let run = ui.run_overlay("run", cx.listener(|s, _, _, _| s.runs += 1));
        div()
            .relative()
            .size_full()
            .bg(rgb(0x111111))
            .on_mouse_down(MouseButton::Left, cx.listener(|s, _, _, _| s.presses += 1))
            .child(
                ui.overlays()
                    .inset(20., 12.)
                    .child(tile(0xff0000))
                    .child(tile(0x00ff00))
                    .child(tile(0x0000ff).at(Anchor::TopRight).priority(-1))
                    .child(run)
                    .child(readout.at(Anchor::BottomLeft))
                    .child(tile(0x0000ff).at(Anchor::BottomLeft).priority(3))
                    .child(tile(0x00ff00).at(Anchor::BottomRight))
                    .child(tile(0xff0000).at(Anchor::BottomRight).priority(-1)),
            )
    }
}

pub fn check(scale: f32) -> Result<()> {
    let mut h = Harness::new(320., 200., scale, |_, cx| cx.new(|_| Display::default()))?;
    for hovered in [false, true] {
        if hovered {
            h.move_to(140., 100., false)?;
        }
        let img = h.cx.capture_screenshot(h.window.into())?;
        let pixel = |x: f32, y: f32| img.get_pixel((x * scale) as u32, (y * scale) as u32);
        ensure!(
            pixel(28., 20.)[0] > 240 && pixel(28., 40.)[1] > 240,
            "equal priority order"
        );
        ensure!(
            pixel(292., 56.)[2] > 240,
            "lower priority item follows the Run button"
        );
        ensure!(
            pixel(28., 180.)[2] > 240,
            "pin higher priority below changing label"
        );
        ensure!(
            pixel(292., 180.)[1] > 240 && pixel(292., 160.)[0] > 240,
            "stack bottom up"
        );
        ensure!(
            pixel(8., 20.)[0] < 50 && pixel(28., 6.)[0] < 50,
            "respect insets"
        );
        ensure!(
            (pixel(140., 100.)[0] > 240) == hovered,
            "probe uses whole display"
        );
    }
    h.click(230., 26.)?;
    let state = |h: &mut Harness<Display>| {
        h.cx.update(|cx| h.window.read_with(cx, |s, _| (s.runs, s.presses)))
    };
    ensure!(state(&mut h)? == (1, 0), "Run must consume the press");
    h.click(35., 155.)?;
    let counts = state(&mut h)?;
    ensure!(
        counts == (1, 1),
        "only the label passes presses to the viewer, got {counts:?}"
    );
    Ok(())
}
