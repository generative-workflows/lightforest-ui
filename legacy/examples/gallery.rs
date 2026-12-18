#[path = "support/app.rs"]
mod app;
#[cfg(feature = "capture")]
#[path = "gallery/capture.rs"]
mod capture;
#[path = "gallery/history.rs"]
mod history;
#[path = "gallery/inspector.rs"]
mod inspector;
#[path = "gallery/patch.rs"]
mod patch;
#[path = "gallery/rack.rs"]
mod rack;
#[path = "gallery/sequence.rs"]
mod sequence;

use gpui::{
    App, Bounds, Context, Entity, Window, WindowBounds, WindowOptions, prelude::*, px, rgb, size,
};
use gpui_base::dock::DockArea;
use history::Editor;
use lightforest_ui::controls::{button, icon};
use lightforest_ui::{
    region::{DockLayout, Policy, Tabs, View, region, workspace_with_policies},
    theme::*,
};

struct Gallery {
    dock: Entity<DockArea>,
    patch: Entity<Editor>,
    layout: Box<dyn Fn() -> DockLayout>,
    focus: gpui::FocusHandle,
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rail = Theme::app(cx)
            .rail()
            .rounded(px(6.))
            .border_1()
            .border_color(rgb(LINE))
            .child(
                button("restore")
                    .child(icon("M3 4h18v16H3z M15 4v16 M3 15h12"))
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.dock
                            .update(cx, |dock, cx| dock.set_center((this.layout)(), w, cx));
                    })),
            )
            .child(
                button("undo")
                    .child(icon("M9 5L3 11l6 6 M3 11h11q6 0 6 6v2"))
                    .on_click(cx.listener(|this, _, _, cx| Editor::step(&this.patch, false, cx))),
            )
            .child(
                button("redo")
                    .child(icon("M15 5l6 6-6 6 M21 11H10q-6 0-6 6v2"))
                    .on_click(cx.listener(|this, _, _, cx| Editor::step(&this.patch, true, cx))),
            );
        surface()
            .flex_row()
            .p(px(4.))
            .gap(px(3.))
            .bg(rgb(CANVAS))
            .track_focus(&self.focus)
            .on_key_down(cx.listener(|this, e: &gpui::KeyDownEvent, _, cx| {
                if e.keystroke.key == "z"
                    && (e.keystroke.modifiers.platform || e.keystroke.modifiers.control)
                {
                    Editor::step(&this.patch, e.keystroke.modifiers.shift, cx);
                }
            }))
            .child(rail)
            .child(column().flex_1().h_full().child(self.dock.clone()))
    }
}

fn gallery(window: &mut Window, cx: &mut App) -> Entity<Gallery> {
    let patch = cx.new(|_| Editor::default());
    let graph = cx.new(|cx| rack::Rack::new(patch.clone(), cx));
    let controls = cx.new(|cx| inspector::Inspector::new(patch.clone(), cx));
    let presets = cx.new(|_| inspector::Presets(patch.clone()));
    let timeline = cx.new(|cx| sequence::Sequence::new(patch.clone(), cx));
    let graph = View::new("Graph", graph, cx);
    let timeline = View::new("Timeline", timeline, cx);
    let controls = View::new("Inspector", controls, cx);
    let presets = View::new("Presets", presets, cx);
    let policy = Policy::new("editor", Tabs::Horizontal).movable(true);
    let rules = [&graph, &timeline, &controls, &presets].map(|v| (v.clone(), policy));
    let layout = Box::new(move || {
        DockLayout::h_split()
            .child(
                DockLayout::v_split()
                    .child(region(graph.clone()), None)
                    .child(region(timeline.clone()), Some(px(210.))),
                None,
            )
            .child(
                DockLayout::tabs()
                    .panel(controls.clone())
                    .panel(presets.clone()),
                Some(px(314.)),
            )
    });
    cx.new(|cx| {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        Gallery {
            dock: workspace_with_policies(layout(), rules, window, cx),
            patch,
            layout,
            focus,
        }
    })
}

fn main() -> anyhow::Result<()> {
    if cfg!(test) {
        #[cfg(all(test, feature = "capture"))]
        capture::checks::gallery_interactions()?;
        return Ok(());
    }
    #[cfg(feature = "capture")]
    if let Some(path) = std::env::args().nth(1) {
        return capture::run(&path);
    }
    app::run(move |cx| {
        let bounds = Bounds::centered(None, size(px(1288.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Lightforest  ·  Native UI".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            gallery,
        )
        .detach_and_log_err(cx);
    });
    Ok(())
}
