use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use gpui::{App, Task, Window};
use lightforest_media::Image;
use tokio::sync::watch;

/// A replaceable image. Clones refer to the same surface.
#[derive(Clone)]
pub struct Surface {
    id: u64,
    latest: watch::Sender<Option<Arc<Image>>>,
}

impl Surface {
    pub fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            latest: watch::Sender::new(None),
        }
    }

    /// Replace the current image, even when no view is displaying it.
    pub fn present(&self, image: Arc<Image>) {
        self.latest.send_replace(Some(image));
    }

    /// An immutable snapshot, or None before the first presentation.
    pub fn current(&self) -> Option<Arc<Image>> {
        self.latest.borrow().clone()
    }
}

impl Default for Surface {
    fn default() -> Self {
        Self::new()
    }
}

// Keep layout and paint on the same snapshot even if the producer advances.
struct Observed {
    current: Option<Arc<Image>>,
    _listener: Task<()>,
}

/// Return the current image and register a task to request redraws when it changes.
/// GPUI reuses the task while the element is mounted.
pub fn read_and_watch(surface: &Surface, window: &mut Window, cx: &mut App) -> Option<Arc<Image>> {
    let state = window.use_keyed_state::<Observed>(("surface", surface.id), cx, |_, cx| {
        let mut images = surface.latest.subscribe();
        let current = images.borrow_and_update().clone();
        let listener = cx.spawn(async move |state, cx| {
            while images.changed().await.is_ok() {
                let result = state.update(cx, |state, cx| {
                    state.current = images.borrow_and_update().clone();
                    cx.notify();
                });
                if result.is_err() {
                    break;
                }
            }
        });
        Observed {
            current,
            _listener: listener,
        }
    });
    state.read(cx).current.clone()
}

#[cfg(test)]
mod tests {
    use gpui::{Context, IntoElement, Render, TestAppContext};
    use lightforest_media::{ColorInfo, ImageBuffer};

    use super::*;
    use crate::graphics::image;

    #[test]
    fn clones_share_the_latest_image_without_retaining_older_images() {
        let surface = Surface::new();
        let other = surface.clone();
        assert!(surface.current().is_none());
        let pixel = ImageBuffer::new(1, 1, vec![42], ColorInfo::UNKNOWN).unwrap();
        let first = Arc::new(Image::Gray8(pixel.clone()));
        let second = Arc::new(Image::Gray8(pixel));
        surface.present(first.clone());
        assert!(Arc::ptr_eq(&other.current().unwrap(), &first));
        other.present(second.clone());
        assert!(Arc::ptr_eq(&surface.current().unwrap(), &second));
        assert_eq!(Arc::strong_count(&first), 1);
    }

    #[gpui::test]
    fn replacing_a_surface_releases_its_subscription(cx: &mut TestAppContext) {
        struct Preview(Surface);

        impl Render for Preview {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                image(self.0.clone())
            }
        }

        let first = Surface::new();
        let second = Surface::new();
        let (view, cx) = cx.add_window_view(|_, _| Preview(first.clone()));
        cx.run_until_parked();
        assert_eq!(first.latest.receiver_count(), 1);
        view.update(cx, |view, cx| {
            view.0 = second.clone();
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(first.latest.receiver_count(), 0);
        assert_eq!(second.latest.receiver_count(), 1);
    }
}
