//! Verify what the user sees when controls, overlays and drawings share state.
use anyhow::Result;
use gpui::{
    Modifiers, MouseButton, MouseDownEvent, PlatformInput, ScrollDelta, ScrollEvent, point, px,
};
use image::{RgbaImage, imageops::crop_imm};

use super::{Harness, Workspaces};
use crate::{HEIGHT, WIDTH};

type App = Harness<Workspaces>;

fn picture(h: &mut App) -> Result<RgbaImage> {
    h.cx.capture_screenshot(h.window.into())
}

fn zoom(h: &mut App, x: f32, y: f32) -> Result<()> {
    h.move_to(x, y, false)?;
    h.event(PlatformInput::Scroll(ScrollEvent {
        position: point(px(x), px(y)),
        delta: ScrollDelta::Pixels(point(px(0.), px(240.))),
        ..Default::default()
    }))?;
    h.move_to(28., 240., false)
}

pub fn run() -> Result<()> {
    let mut h = App::new(WIDTH, HEIGHT, 1., Workspaces::new)?;
    let wave = |im: &RgbaImage| crop_imm(im, 100, 135, 750, 300).to_image();
    let bars = |im: &RgbaImage| crop_imm(im, 938, 175, 240, 380).to_image();
    let sound = picture(&mut h)?;
    zoom(&mut h, 440., 300.)?;
    let detail = picture(&mut h)?;
    assert!(wave(&detail) != wave(&sound));
    assert!(bars(&detail) == bars(&sound));
    zoom(&mut h, 1040., 300.)?;
    let band = picture(&mut h)?;
    assert!(wave(&band) == wave(&detail));
    assert!(bars(&band) != bars(&detail));

    h.click(27., 526.)?;
    let color = picture(&mut h)?;
    let left = |im: &RgbaImage| crop_imm(im, 210, 240, 110, 80).to_image();
    let right = |im: &RgbaImage| crop_imm(im, 650, 240, 110, 80).to_image();
    let divider = |im: &RgbaImage| crop_imm(im, 498, 270, 22, 60).to_image();
    zoom(&mut h, 490., 300.)?;
    let close = picture(&mut h)?;
    assert!(left(&close) != left(&color) && right(&close) != right(&color));
    h.move_to(350., 300., false)?;
    h.event(PlatformInput::MouseDown(MouseDownEvent {
        position: point(px(350.), px(300.)),
        button: MouseButton::Left,
        modifiers: Modifiers {
            alt: true,
            ..Default::default()
        },
        ..Default::default()
    }))?;
    h.move_to(405., 315., true)?;
    h.up(405., 315.)?;
    h.move_to(28., 240., false)?;
    let panned = picture(&mut h)?;
    assert!(left(&panned) != left(&close) && right(&panned) != right(&close));
    h.click(405., 315.)?;
    h.move_to(28., 240., false)?;
    let wiped = picture(&mut h)?;
    assert!(left(&panned) == left(&wiped) && right(&panned) == right(&wiped));
    assert!(divider(&panned) != divider(&wiped));
    h.click(1134., 53.)?;
    let split = picture(&mut h)?;
    zoom(&mut h, 310., 300.)?;
    let both = picture(&mut h)?;
    assert!(left(&both) != left(&split) && right(&both) != right(&split));

    h.click(27., 572.)?;
    let angles = |im: &RgbaImage| crop_imm(im, 980, 77, 190, 42).to_image();
    let traces = |im: &RgbaImage| crop_imm(im, 980, 150, 190, 410).to_image();
    let before = picture(&mut h)?;
    h.down(445., 290., 1)?;
    h.move_to(515., 340., true)?;
    let turned = picture(&mut h)?;
    assert!(wave(&turned) != wave(&before) && angles(&turned) != angles(&before));
    assert!(traces(&turned) == traces(&before));
    h.press("escape")?;
    h.up(515., 340.)?;
    h.move_to(28., 240., false)?;
    let restored = picture(&mut h)?;
    assert!(wave(&restored) == wave(&before) && angles(&restored) == angles(&before));
    zoom(&mut h, 460., 315.)?;
    let closer = picture(&mut h)?;
    assert!(wave(&closer) != wave(&before) && angles(&closer) == angles(&before));
    assert!(traces(&closer) == traces(&before));
    // The original sample at (329, 276) has moved around the zoom anchor.
    let readout = |im: &RgbaImage| crop_imm(im, 69, 37, 172, 14).to_image();
    h.move_to(198., 237., false)?;
    assert!(readout(&picture(&mut h)?) != readout(&closer));
    Ok(())
}
