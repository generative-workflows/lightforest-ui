//! Workbench owns the fixtures. Decode only the open story, outside rendering.
use std::{io::Cursor, sync::Arc};

use gpui::{AnyElement, ObjectFit, RenderImage, Task, img, prelude::*};
use image::{
    AnimationDecoder, Frame, ImageResult,
    codecs::{png::PngDecoder, webp::WebPDecoder},
};
use lightforest_ui::media::{Status, viewer};

use super::Cx;
use crate::stories::Piece::{self, *};

#[derive(Clone, Default)]
pub struct Movie {
    frames: Arc<[Arc<RenderImage>]>,
    alternate: Option<Arc<RenderImage>>,
    failed: bool,
}

impl Movie {
    pub fn load(piece: Piece, cx: &mut Cx) -> Option<Task<()>> {
        let decode: fn() -> ImageResult<Self> = match piece {
            VideoPlayer | MediaTransport => || {
                Self::decode(WebPDecoder::new(Cursor::new(include_bytes!(
                    "../assets/orbit.webp"
                )))?)
            },
            Media | ClipFilmstrip => Self::landscape,
            ClipStack => || {
                Ok(Self {
                    alternate: Some(dusk()?),
                    ..Self::landscape()?
                })
            },
            RunOverlay | DragSource | DropTarget => || {
                Ok(Self {
                    frames: Arc::from([
                        still(include_bytes!("../assets/dawn.png"))?,
                        dusk()?,
                        still(include_bytes!("../assets/orbit.webp"))?,
                    ]),
                    ..Self::default()
                })
            },
            MediaCompare => || {
                Ok(Self {
                    frames: Arc::from([still(include_bytes!("../assets/dawn.png"))?]),
                    alternate: Some(dusk()?),
                    ..Self::default()
                })
            },
            MediaPreview | Stage | StageGrip | Placer | Expanded => || {
                Ok(Self {
                    frames: Arc::from([dusk()?]),
                    ..Self::default()
                })
            },
            FileTree | FileBrowser => || {
                Self::decode(
                    PngDecoder::new(Cursor::new(include_bytes!("../assets/studio.apng")))?
                        .apng()?,
                )
            },
            _ => return None,
        };
        let frames = cx.background_executor().spawn(async move { decode() });
        Some(cx.spawn(async move |owner, cx| {
            let movie = frames.await.unwrap_or_else(|_| Self {
                failed: true,
                ..Self::default()
            });
            let _ = owner.update(cx, |s, cx| {
                s.movie = movie;
                cx.notify();
            });
        }))
    }

    fn landscape() -> ImageResult<Self> {
        Self::decode(WebPDecoder::new(Cursor::new(include_bytes!(
            "../assets/landscape.webp"
        )))?)
    }

    fn decode<'a>(decoder: impl AnimationDecoder<'a> + 'a) -> ImageResult<Self> {
        let frames = decoder
            .into_frames()
            .map(|f| f.map(|frame| pixels(frame.into_buffer())))
            .collect::<ImageResult<Vec<_>>>()?;
        Ok(Self {
            failed: frames.is_empty(),
            frames: frames.into(),
            alternate: None,
        })
    }

    #[cfg(all(test, feature = "capture"))]
    pub fn ready(&self) -> bool {
        !self.frames.is_empty() && !self.failed
    }

    pub fn still(&self, index: usize) -> AnyElement {
        if let Some(frame) = self.frames.get(index) {
            return img(frame.clone())
                .size_full()
                .object_fit(ObjectFit::Cover)
                .into_any_element();
        }
        self.show(None)
    }
    pub fn image(&self, x: f32) -> AnyElement {
        let i = (x.clamp(0., 1.) * self.frames.len().saturating_sub(1) as f32).round() as usize;
        self.show(self.frames.get(i))
    }

    pub fn alternate(&self) -> AnyElement {
        self.show(self.alternate.as_ref())
    }

    fn show(&self, frame: Option<&Arc<RenderImage>>) -> AnyElement {
        if let Some(frame) = frame {
            return img(frame.clone())
                .size_full()
                .object_fit(ObjectFit::Contain)
                .into_any_element();
        }
        let status = if self.failed {
            Status::Error("Unavailable")
        } else {
            Status::Loading("Loading")
        };
        viewer(status, || gpui::Empty)
    }
}

fn dusk() -> ImageResult<Arc<RenderImage>> {
    still(include_bytes!("../assets/dusk.png"))
}
fn still(bytes: &[u8]) -> ImageResult<Arc<RenderImage>> {
    Ok(pixels(image::load_from_memory(bytes)?.into_rgba8()))
}

fn pixels(mut pixels: image::RgbaImage) -> Arc<RenderImage> {
    for p in pixels.pixels_mut() {
        p.0.swap(0, 2)
    }
    Arc::new(RenderImage::new(vec![Frame::new(pixels)]))
}
