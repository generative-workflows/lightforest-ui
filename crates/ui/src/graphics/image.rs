use std::sync::Arc;

use gpui::{App, Img, RenderImage, Window, img};
use image::{Frame, RgbaImage};
use lightforest_media::{Image, ImageBuffer};

use super::surface::{Surface, read_and_watch};

#[derive(Clone)]
pub enum ImageSource {
    Image(Arc<Image>),
    Surface(Surface),
}

impl From<Arc<Image>> for ImageSource {
    fn from(image: Arc<Image>) -> Self {
        Self::Image(image)
    }
}

impl From<Surface> for ImageSource {
    fn from(surface: Surface) -> Self {
        Self::Surface(surface)
    }
}

/// Display a fixed image or follow a surface for as long as the element is mounted.
pub fn image(source: impl Into<ImageSource>) -> Img {
    let source = source.into();
    img(move |window: &mut Window, cx: &mut App| {
        let pixels = match &source {
            ImageSource::Image(image) => image.clone(),
            ImageSource::Surface(surface) => read_and_watch(surface, window, cx)?,
        };
        // The weak reference reserves this address for the lifetime of the cache entry.
        let key = ("image", Arc::as_ptr(&pixels) as usize);
        let cached = window.use_keyed_state(key, cx, |_, _| {
            (Arc::downgrade(&pixels), Arc::new(render(&pixels)))
        });
        let (_, rendered) = cached.read(cx);
        Some(Ok(rendered.clone()))
    })
}

// GPUI expects BGRA8 in an RGBA container. Preserve the source's transfer function.
fn render(image: &Image) -> RenderImage {
    fn map<P>(buffer: &ImageBuffer<P>, pixel: impl Fn(&P) -> [u8; 4]) -> Vec<u8> {
        buffer
            .pixels()
            .iter()
            .map(pixel)
            .collect::<Vec<_>>()
            .into_flattened()
    }

    fn byte(value: u16) -> u8 {
        ((u32::from(value) + 128) / 257) as u8
    }

    fn normalized(value: f32) -> u8 {
        (value * 255.0).round() as u8
    }

    let bytes = match image {
        Image::Gray8(buf) => map(buf, |&v| [v, v, v, 255]),
        Image::Gray16(buf) => map(buf, |&v| [byte(v), byte(v), byte(v), 255]),
        Image::Rgb8(buf) => map(buf, |&[r, g, b]| [b, g, r, 255]),
        Image::Rgba8(buf) => map(buf, |&[r, g, b, a]| [b, g, r, a]),
        Image::Rgb16(buf) => map(buf, |&[r, g, b]| [byte(b), byte(g), byte(r), 255]),
        Image::Rgba16(buf) => map(buf, |&[r, g, b, a]| [b, g, r, a].map(byte)),
        Image::RgbF32(buf) => map(buf, |&[r, g, b]| {
            [normalized(b), normalized(g), normalized(r), 255]
        }),
        Image::RgbaF32(buf) => map(buf, |&[r, g, b, a]| [b, g, r, a].map(normalized)),
    };
    let bgra = RgbaImage::from_raw(image.width(), image.height(), bytes)
        .expect("each source pixel yields exactly four bytes");
    RenderImage::new([Frame::new(bgra)])
}

#[cfg(test)]
mod tests {
    use lightforest_media::ColorInfo;

    use super::*;

    fn pixel<P>(value: P) -> ImageBuffer<P> {
        ImageBuffer::new(1, 1, vec![value], ColorInfo::UNKNOWN).unwrap()
    }

    #[test]
    fn display_pixels_are_bgra8() {
        for (image, bgra) in [
            (Image::Gray8(pixel(7)), [7, 7, 7, 255]),
            (Image::Gray16(pixel(32768)), [128, 128, 128, 255]),
            (Image::Rgb8(pixel([1, 2, 3])), [3, 2, 1, 255]),
            (Image::Rgba8(pixel([1, 2, 3, 4])), [3, 2, 1, 4]),
            (Image::Rgb16(pixel([0, 257, 65535])), [255, 1, 0, 255]),
            (Image::Rgba16(pixel([0, 257, 514, 771])), [2, 1, 0, 3]),
            (Image::RgbF32(pixel([-1., 0.5, 2.])), [255, 128, 0, 255]),
            (
                Image::RgbaF32(pixel([0., 0.5, 1., 0.25])),
                [255, 128, 0, 64],
            ),
        ] {
            assert_eq!(render(&image).as_bytes(0).unwrap(), bgra);
        }
    }
}
