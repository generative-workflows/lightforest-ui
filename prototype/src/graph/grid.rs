//! Reusable Studio canvas background. Retain one texture per host and
//! paint it behind any number of views without rebuilding individual dots.
use std::sync::Arc;

use gpui::{Bounds, Pixels, RenderImage, Window, px, size};
use image::{Frame, Rgba, RgbaImage};

use super::Camera;
use crate::paint::at;

const TILE: u32 = 384;

#[derive(Clone)]
pub struct DotGrid(Arc<RenderImage>);

impl Default for DotGrid {
    fn default() -> Self {
        let pixels = RgbaImage::from_fn(TILE, TILE, |x, y| {
            if (5..7).contains(&(x % 12)) && (5..7).contains(&(y % 12)) {
                Rgba([42, 39, 39, 255]) // GPUI render images use BGRA.
            } else {
                Rgba([10, 10, 10, 255])
            }
        });
        Self(Arc::new(RenderImage::new(vec![Frame::new(pixels)])))
    }
}

impl DotGrid {
    pub fn paint(&self, w: &mut Window, bounds: Bounds<Pixels>, camera: Camera) {
        let span = TILE as f32 * camera.zoom;
        if !span.is_finite() || span < 1. {
            return;
        }
        let start = |offset: Pixels| f32::from(offset).rem_euclid(span);
        let mut y = start(camera.offset.y);
        if y > 0. {
            y -= span;
        }
        while y < f32::from(bounds.size.height) {
            let mut x = start(camera.offset.x);
            if x > 0. {
                x -= span;
            }
            while x < f32::from(bounds.size.width) {
                let tile = Bounds::new(bounds.origin + at(x, y), size(px(span), px(span)));
                let _ = w.paint_image(tile, tile, Default::default(), self.0.clone(), 0, false);
                x += span;
            }
            y += span;
        }
    }
}
