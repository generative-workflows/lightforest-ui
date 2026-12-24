//! A standalone, public-API consumer. No Studio state, browser or script VM.
#[path = "../support/app.rs"]
mod app;
mod browser;
#[cfg(feature = "capture")]
mod capture;
#[path = "../support/pictures.rs"]
mod pictures;
mod preview;
mod sample;
mod stories;

use anyhow::{Result, bail};
use browser::Browser;
use gpui::{Bounds, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use stories::STORIES;

const WIDTH: f32 = 1100.;
const HEIGHT: f32 = 720.;

fn find(name: &str) -> Result<usize> {
    STORIES
        .iter()
        .position(|s| s.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| {
            anyhow::anyhow!("Unknown component {name}. Use --list to see available names.")
        })
}

fn main() -> Result<()> {
    #[cfg(all(test, feature = "capture"))]
    {
        capture::checks()?;
    }
    if cfg!(test) {
        return Ok(());
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    let index = match args.as_slice() {
        [] => 0,
        [flag] if flag == "--list" => {
            for story in STORIES {
                println!(
                    "{}\t{}\t{}\t{}",
                    story.name, story.family, story.api, story.hint
                );
            }
            return Ok(());
        }
        #[cfg(feature = "capture")]
        [flag, dir] if flag == "--capture-all" => return capture::all(dir),
        #[cfg(feature = "capture")]
        [flag, name, file] if flag == "--capture" => return capture::save(find(name)?, file),
        [name] => find(name)?,
        _ => bail!("Use workbench [Component] or workbench --list"),
    };
    app::run(move |cx| {
        let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(780.), px(550.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Lightforest Prototype  ·  Component Workbench".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |w, cx| Browser::open(index, w, cx),
        )
        .detach_and_log_err(cx);
    });
    Ok(())
}
