//! Hue in degrees. Saturation and brightness are normalized.
mod picker;

use crate::gesture::{Phase, drag};
use gpui::{
    App, CursorStyle, Div, ElementId, RenderImage, div, img, prelude::*, px, relative, rgb, rgba,
};
use image::{Frame, Rgba, RgbaImage};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

impl Hsv {
    pub fn from_hex(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        u32::from_str_radix(digits, 16).ok().map(Self::from_rgb)
    }
    pub fn to_hex(self) -> String {
        format!("#{:06x}", self.rgb())
    }

    pub fn from_rgb(color: u32) -> Self {
        let [_, r, g, b] = color.to_be_bytes();
        let [r, g, b] = [r, g, b].map(|n| n as f32 / 255.);
        let v = r.max(g).max(b);
        let d = v - r.min(g).min(b);
        let hue = if d == 0. {
            0.
        } else if v == r {
            (g - b) / d
        } else if v == g {
            2. + (b - r) / d
        } else {
            4. + (r - g) / d
        };
        Self {
            h: (hue * 60.).rem_euclid(360.),
            s: if v == 0. { 0. } else { d / v },
            v,
        }
    }
    pub fn rgb(self) -> u32 {
        let h = self.h.rem_euclid(360.) / 60.;
        let v = self.v.clamp(0., 1.);
        let c = v * self.s.clamp(0., 1.);
        let x = c * (1. - (h % 2. - 1.).abs());
        let channels = match h as u8 {
            0 => [c, x, 0.],
            1 => [x, c, 0.],
            2 => [0., c, x],
            3 => [0., x, c],
            4 => [x, 0., c],
            _ => [c, 0., x],
        };
        let [r, g, b] = channels.map(|n| ((v - c + n) * 255.).round() as u8);
        u32::from_be_bytes([0, r, g, b])
    }
    fn at(x: f32, y: f32, v: f32) -> Self {
        Self {
            h: y.atan2(x).to_degrees().rem_euclid(360.),
            s: x.hypot(y).min(1.),
            v,
        }
    }
}

/// Share this texture across all pickers. Changing brightness only changes
/// a black overlay and never uploads a new texture.
pub struct ColorWheel(Arc<RenderImage>);
impl Default for ColorWheel {
    fn default() -> Self {
        const SIDE: u32 = 384;
        let coord = |i: u32| (2. * i as f32 + 1.) / SIDE as f32 - 1.;
        let pixels = RgbaImage::from_fn(SIDE, SIDE, |x, y| {
            let [_, r, g, b] = Hsv::at(coord(x), coord(y), 1.).rgb().to_be_bytes();
            Rgba([b, g, r, 255])
        });
        Self(Arc::new(RenderImage::new(vec![Frame::new(pixels)])))
    }
}

impl ColorWheel {
    pub fn render(
        &self,
        id: impl Into<ElementId>,
        value: Hsv,
        diameter: f32,
        change: impl Fn(Hsv, Phase, &mut App) + 'static,
    ) -> Div {
        let a = value.h.to_radians();
        let offset = |n: f32| relative((1. + value.s * n) * 0.5);
        div()
            .relative()
            .size(px(diameter))
            .flex_none()
            .child(img(self.0.clone()).size_full().rounded_full())
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded_full()
                    .bg(rgba(((1. - value.v) * 255.) as u32)),
            )
            .child(
                div()
                    .absolute()
                    .left(offset(a.cos()))
                    .top(offset(a.sin()))
                    .ml(px(-5.))
                    .mt(px(-5.))
                    .size(px(10.))
                    .rounded_full()
                    .border_2()
                    .border_color(rgb(0xffffff))
                    .shadow_sm(),
            )
            .child(drag(id, value, CursorStyle::Crosshair, move |e, cx| {
                let p = e.position - e.bounds.center();
                let next = if e.phase == Phase::Cancel {
                    e.initial
                } else {
                    let radius = (f32::from(e.bounds.size.width) * 0.5).max(1.);
                    Hsv::at(
                        f32::from(p.x) / radius,
                        f32::from(p.y) / radius,
                        e.initial.v,
                    )
                };
                change(next, e.phase, cx)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn color_round_trip() {
        assert_eq!(Hsv::from_hex("#E3fBA0").unwrap().to_hex(), "#e3fba0");
        assert_eq!(Hsv::from_hex("#+11eef"), None);
        for rgb in [
            0, 0xffffff, 0x121212, 0xc13b2e, 0x11e03a, 0x3b1aac, 0xff00ff,
        ] {
            assert_eq!(Hsv::from_rgb(rgb).rgb(), rgb);
        }
        assert_eq!(
            Hsv::at(0., -2., 0.4),
            Hsv {
                h: 270.,
                s: 1.,
                v: 0.4
            }
        );
    }
}
