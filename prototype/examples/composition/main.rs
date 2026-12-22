//! Run with `cargo run --example composition`. See mixer.rs for the component tree.
#[path = "../support/app.rs"]
mod app;
#[cfg(feature = "capture")]
mod capture;
mod mixer;

use gpui::{
    App, Bounds, Entity, TitlebarOptions, Window, WindowBounds, WindowOptions, prelude::*, px, size,
};
use mixer::Mixer;

const WIDTH: f32 = 504.;
const HEIGHT: f32 = 164.;

fn mixer(_: &mut Window, cx: &mut App) -> Entity<Mixer> {
    cx.new(|_| Mixer {
        drums: 70,
        bass: 45,
        swapped: false,
    })
}

fn main() -> anyhow::Result<()> {
    #[cfg(feature = "capture")]
    if cfg!(test) || std::env::args().nth(1).is_some() {
        return capture::run();
    }
    app::run(move |cx| {
        let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(384.), px(HEIGHT))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Lightforest  ·  Composition".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            mixer,
        )
        .detach_and_log_err(cx);
    });
    Ok(())
}
