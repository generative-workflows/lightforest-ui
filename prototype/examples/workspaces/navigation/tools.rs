//! The file list and queue are local examples of window-wide tools.
use std::sync::Arc;

use gpui::{Empty, Image, ImageFormat, ObjectFit, StyledImage, img};
use lightforest_ui::{
    navigation::{Action, Entry, Task, TaskState, Tree},
    prelude::*,
    theme::glyph,
};

use crate::change;

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum Item {
    Folder,
    Image(usize),
}

pub struct Files {
    images: [(&'static str, Arc<Image>); 3],
    expanded: bool,
    selected: usize,
    preview_height: f32,
}

impl Files {
    pub fn new() -> Self {
        let dawn = include_bytes!("../../workbench/assets/dawn.png");
        let dusk = include_bytes!("../../workbench/assets/dusk.png");
        let landscape = include_bytes!("../../workbench/assets/landscape.webp");
        let image = |format, bytes: &[u8]| Arc::new(Image::from_bytes(format, bytes.to_vec()));
        Self {
            images: [
                ("Dawn.png", image(ImageFormat::Png, dawn)),
                ("Dusk.png", image(ImageFormat::Png, dusk)),
                ("Landscape.webp", image(ImageFormat::Webp, landscape)),
            ],
            expanded: true,
            selected: 0,
            preview_height: 180.,
        }
    }
}

impl Render for Files {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::app(cx);
        let children = self.images.iter().enumerate().map(|(i, (name, _))| {
            Entry::new(Item::Image(i), *name).glyph(glyph("picture").unwrap_or_default())
        });
        let folder = Entry::new(Item::Folder, "Images")
            .glyph(glyph("folder").unwrap_or_default())
            .branch(children.collect());
        let tree = Tree::new(&[folder], |_| self.expanded).compact().render(
            "images",
            ui,
            Some(Item::Image(self.selected)),
            change(&cx.entity(), |s, action| match action {
                Action::Disclose(_, open) => s.expanded = open,
                Action::Select(Item::Image(i)) | Action::Activate(Item::Image(i)) => s.selected = i,
                _ => {}
            }),
        );
        let preview = img(self.images[self.selected].1.clone())
            .size_full()
            .object_fit(ObjectFit::Contain);
        let resize = change(&cx.entity(), |s, height| s.preview_height = height);
        let files = ui.navigation_footer(
            "preview",
            self.preview_height,
            tree,
            preview,
            move |h, _, cx| resize(h, cx),
        );
        ui.sidebar("Files", Empty, files)
    }
}

pub struct Tasks {
    queue: [TaskState; 2],
}

impl Tasks {
    pub fn new() -> Self {
        Self {
            queue: [TaskState::Queued; 2],
        }
    }
}

impl Render for Tasks {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::app(cx);
        let tasks = ["Render Orbit", "Export Dusk"]
            .into_iter()
            .enumerate()
            .map(|(key, title)| Task {
                key,
                title: title.into(),
                state: self.queue[key],
            })
            .collect();
        ui.task_manager(
            "tasks",
            tasks,
            change(&cx.entity(), |s, key: usize| {
                s.queue[key] = TaskState::Cancelled
            }),
        )
    }
}
