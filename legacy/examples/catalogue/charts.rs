use super::headless::Harness;
use anyhow::Result;
use gpui::Context;
use lightforest_ui::{
    plot::{Scale, sparkbars, sparkline},
    prelude::*,
};

struct Inline;
impl Render for Inline {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        const COLOR: u32 = 0xffffff;
        let strip = || column().h(px(20.)).w_full().flex_none();
        column()
            .size_full()
            .bg(rgb(0x202020))
            .child(strip().child(sparkline(
                [0.5, 0.5, f32::NAN, 0.5, 0.5],
                Scale::UNIT,
                COLOR,
            )))
            .child(strip().child(sparkline([0.5], Scale::UNIT, COLOR)))
            .child(strip().child(sparkline([], Scale::UNIT, COLOR)))
            .child(strip().child(sparkbars([0., 1.], Scale::UNIT, COLOR)))
    }
}

pub fn check() -> Result<()> {
    let mut h = Harness::new(100., 80., 1., |_, cx| cx.new(|_| Inline))?;
    let pixels = h.cx.capture_screenshot(h.window.into())?;
    let sample = |x, y| pixels.get_pixel(x, y).0[0];
    assert!(sample(10, 10) > 120 && sample(90, 10) > 120);
    assert_eq!(sample(50, 10), 32, "gap exposes the row background");
    assert_eq!(sample(50, 30), 255, "one sample is a centered point");
    assert_eq!(sample(50, 50), 32, "empty series is transparent");
    assert_eq!(sample(20, 70), 32);
    assert_eq!(sample(70, 70), 255);
    Ok(())
}
