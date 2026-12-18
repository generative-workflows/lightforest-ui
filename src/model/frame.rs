//! One outstanding frame per viewport. While the GPU is busy, newer camera
//! edits replace the requested pose. Unrelated repaints reuse the last image.
use super::{Model, ModelView, gpu::Target};
use crate::{
    identity::mounted,
    media::{Status, viewer},
};
use gpui::{App, Context, RenderImage, Task, canvas, div, prelude::*, px};
use std::sync::Arc;

#[derive(Clone, PartialEq)]
struct Request {
    model: Model,
    view: ModelView,
    size: [u32; 2],
    scale: f32,
}

#[derive(Default)]
struct Frames {
    frame: Option<(Request, Arc<RenderImage>)>,
    failed: Option<Request>,
    target: Option<Target>,
    pending: Option<Task<()>>,
}

impl Frames {
    fn clear(&mut self, cx: &mut App) {
        if let Some((_, image)) = self.frame.take() {
            cx.drop_image(image, None);
        }
    }

    fn request(&mut self, next: Request, cx: &mut Context<Self>) {
        if self
            .frame
            .as_ref()
            .is_some_and(|(r, _)| r.model != next.model)
        {
            self.clear(cx)
        }
        if self.pending.is_some()
            || self.failed.as_ref() == Some(&next)
            || self.frame.as_ref().is_some_and(|(r, _)| *r == next)
        {
            return;
        }
        let target = self.target.take();
        self.failed = None;
        let render = cx.background_executor().spawn(async move {
            let target = target
                .filter(|t| t.matches(&next.model, next.size))
                .unwrap_or_else(|| Target::new(&next.model, next.size));
            let result = target.draw(&next.model, next.view, next.scale);
            (next, target, result)
        });
        self.pending = Some(cx.spawn(async move |owner, cx| {
            let (request, target, result) = render.await;
            let _ = owner.update(cx, |s, cx| {
                s.pending = None;
                s.clear(cx);
                match result {
                    Ok(image) => {
                        s.target = Some(target);
                        s.frame = Some((request, image));
                    }
                    Err(_) => s.failed = Some(request),
                }
                cx.notify()
            });
        }));
    }
}

pub fn picture(model: Model, view: ModelView) -> impl IntoElement {
    mounted(move |w, cx| {
        let state = w.use_keyed_state("model-frame", cx, |_, cx| {
            cx.on_release(Frames::clear).detach();
            Frames::default()
        });
        let failed = state
            .read(cx)
            .failed
            .as_ref()
            .is_some_and(|r| r.model == model && r.view == view);
        div()
            .absolute()
            .inset_0()
            .child(
                canvas(
                    move |b, w, cx| {
                        let width = f32::from(b.size.width);
                        let height = f32::from(b.size.height);
                        if width < 1. || height < 1. {
                            return None;
                        }
                        let scale = w.scale_factor().min(2.).min(2048. / width.max(height));
                        let size = [width, height].map(|n| (n * scale).round().max(1.) as u32);
                        state.update(cx, |s, cx| {
                            s.request(
                                Request {
                                    model,
                                    view,
                                    size,
                                    scale,
                                },
                                cx,
                            );
                            s.frame.as_ref().map(|(_, image)| image.clone())
                        })
                    },
                    |b, image, w, _| {
                        if let Some(image) = image {
                            let _ = w.paint_image(b, b, px(0.).into(), image, 0, false);
                        }
                    },
                )
                .size_full(),
            )
            .when(failed, |el| {
                el.child(
                    div()
                        .absolute()
                        .inset_0()
                        .child(viewer(Status::Error("Unable to render model"), || {
                            gpui::Empty
                        })),
                )
            })
    })
}
