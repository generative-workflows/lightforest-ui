mod demo;
mod import;

use gpui::{
    Context, Div, Entity, ExternalPaths, PathPromptOptions, SharedString, Task, Window, div,
    prelude::*, px, rgb,
};
use lightforest_ui::{
    media::Status,
    model::{Model, ModelView, Renderer},
    theme::{TextStyle, Theme, glyph, row},
    transfer::DropTarget,
};
use std::path::PathBuf;

type Cx<'a> = Context<'a, Preview>;

#[derive(Default)]
pub struct Preview {
    renderer: Option<Renderer>,
    model: Option<Model>,
    title: SharedString,
    view: ModelView,
    load: Option<Task<()>>,
    error: Option<SharedString>,
}

impl Preview {
    pub fn open(cx: &mut gpui::App) -> Entity<Self> {
        cx.new(|cx| {
            let mut s = Self::default();
            s.load(None, cx);
            s
        })
    }

    fn load(&mut self, path: Option<PathBuf>, cx: &mut Cx) {
        let renderer = self.renderer.clone();
        self.error = None;
        let job = cx.background_executor().spawn(async move {
            let (title, parts) = match path {
                Some(path) => (
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    import::read(&path)?,
                ),
                None => ("Rangefinder".to_owned(), demo::rangefinder()),
            };
            let renderer = match renderer {
                Some(r) => r,
                None => Renderer::new().await?,
            };
            let model = renderer.upload(parts)?;
            Ok::<_, anyhow::Error>((renderer, model, title))
        });
        // Replacing the waiting task prevents a late load from taking over.
        self.load = Some(cx.spawn(async move |owner, cx| {
            let result = job.await;
            let _ = owner.update(cx, |s, cx| {
                s.load = None;
                match result {
                    Ok((renderer, model, title)) => {
                        s.renderer = Some(renderer);
                        s.model = Some(model);
                        s.title = title.into();
                        s.view = ModelView::default();
                    }
                    Err(error) => s.error = Some(error.to_string().into()),
                }
                cx.notify()
            });
        }));
        cx.notify();
    }

    fn open_button(&self, t: Theme, cx: &Cx) -> Div {
        row()
            .absolute()
            .left(px(8.))
            .top(px(8.))
            .gap(px(6.))
            .max_w(gpui::relative(0.64))
            .child(
                t.icon_button("open", glyph("folder").unwrap_or_default())
                    .occlude()
                    .aria_label("Open model")
                    .bg(rgb(t.surface))
                    .on_click(cx.listener(|_, _, _, cx| {
                        let pending = cx.prompt_for_paths(PathPromptOptions {
                            files: true,
                            directories: false,
                            multiple: false,
                            prompt: Some("Open 3D model".into()),
                        });
                        cx.spawn(async move |owner, cx| {
                            if let Ok(Ok(Some(mut files))) = pending.await
                                && let Some(path) = files.pop()
                            {
                                let _ = owner.update(cx, |s, cx| s.load(Some(path), cx));
                            }
                        })
                        .detach();
                    })),
            )
            .child(
                t.text(
                    TextStyle::Label,
                    if self.load.is_some() {
                        "Loading…".into()
                    } else {
                        self.title.clone()
                    },
                )
                .truncate(),
            )
    }

    #[cfg(all(test, feature = "capture"))]
    pub fn triangles(&self) -> Option<usize> {
        self.model.as_ref().map(Model::triangle_count)
    }

    #[cfg(all(test, feature = "capture"))]
    pub fn ready(&self) -> bool {
        self.model.is_some() && self.load.is_none() && self.error.is_none()
    }
}

impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Cx) -> impl IntoElement {
        let t = Theme::app(cx);
        let mut surface = div()
            .id("display")
            .size_full()
            .relative()
            .overflow_hidden()
            .bg(rgb(t.surface));
        if let Some(model) = &self.model {
            let orbit = cx.weak_entity();
            let tools = orbit.clone();
            surface = surface
                .child(self.view.viewport("object", model, move |view, _, cx| {
                    let _ = orbit.update(cx, |s, cx| {
                        s.view = view;
                        cx.notify()
                    });
                }))
                .child(
                    self.view
                        .tools("tools", t, move |view, cx| {
                            let _ = tools.update(cx, |s, cx| {
                                s.view = view;
                                cx.notify()
                            });
                        })
                        .absolute()
                        .bottom(px(8.))
                        .right(px(8.)),
                )
                .child(
                    t.text(
                        TextStyle::Control,
                        format!("{} triangles", model.triangle_count()),
                    )
                    .absolute()
                    .bottom(px(14.))
                    .left(px(12.))
                    .text_color(rgb(t.muted)),
                );
        } else {
            surface = surface.child(t.viewer(
                if self.error.is_some() {
                    Status::Error("Unable to display model")
                } else {
                    Status::Loading("Loading model")
                },
                || gpui::Empty,
            ));
        }
        let owner = cx.weak_entity();
        let target = DropTarget::new(move |paths: &ExternalPaths, _, cx| {
            if let Some(path) = paths.paths().first() {
                let _ = owner.update(cx, |s, cx| s.load(Some(path.clone()), cx));
            }
        });
        target.attach(surface.child(self.open_button(t, cx)).when_some(
            self.error.clone(),
            |el, error| {
                el.child(
                    t.text(TextStyle::Control, error)
                        .absolute()
                        .left(px(8.))
                        .top(px(44.))
                        .right(px(8.))
                        .p(px(6.))
                        .bg(rgb(t.surface))
                        .text_color(rgb(0xfca5a5)),
                )
            },
        ))
    }
}
