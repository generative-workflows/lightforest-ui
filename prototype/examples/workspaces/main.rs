//! Nine movable workspaces beside a persistent Lightforest rail. The classic
//! demo mounts the same panels in fixed GPUI Base layouts.
#[path = "../support/app.rs"]
mod app;
#[cfg(feature = "capture")]
mod capture;
mod color;
mod desktop;
mod motion;
mod navigation;
mod palette;
mod pane;
mod parts;
#[path = "../support/pictures.rs"]
mod pictures;
mod shortcuts;
mod sound;
mod storyboard;

use anyhow::Result;
use gpui::{Bounds, TitlebarOptions, WindowBounds, WindowOptions, size};
use lightforest_ui::prelude::*;
use navigation::Navigation;
use pane::Workspace;

const WIDTH: f32 = 1200.;
const HEIGHT: f32 = 600.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Sound,
    Color,
    Motion,
}

impl Page {
    const ALL: [(Self, &'static str, &'static str); 3] = [
        (Self::Sound, "Sound", "waveform"),
        (Self::Color, "Color", "picture"),
        (Self::Motion, "Motion", "film"),
    ];
}

struct Workspaces {
    navigation: Entity<Navigation>,
    pages: [Entity<Workspace>; 3],
}

impl Workspaces {
    fn new(w: &mut Window, cx: &mut App) -> Entity<Self> {
        let pages = Page::ALL.map(|(page, ..)| match page {
            Page::Sound => sound::open(w, cx),
            Page::Color => color::open(w, cx),
            Page::Motion => motion::open(w, cx),
        });
        cx.new(|cx| {
            let navigation = cx.new(|cx| Navigation::new(cx));
            cx.subscribe(&navigation, |_, _, _: &Page, cx| cx.notify())
                .detach();
            Self { navigation, pages }
        })
    }

    fn current(&self, cx: &App) -> &Entity<Workspace> {
        &self.pages[self.navigation.read(cx).page() as usize]
    }
}

impl Render for Workspaces {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Theme::app(cx).application_frame(self.navigation.clone(), self.current(cx).clone())
    }
}

/// Update only the entity that owns the interaction.
fn change<T: 'static, V, F: Fn(&mut T, V) + 'static>(
    model: &Entity<T>,
    update: F,
) -> impl Fn(V, &mut App) + use<T, V, F> {
    let model = model.downgrade();
    move |value, cx| {
        let _ = model.update(cx, |data, cx| {
            update(data, value);
            cx.notify();
        });
    }
}

fn main() -> Result<()> {
    #[cfg(test)]
    shortcuts::checks();
    #[cfg(feature = "capture")]
    if cfg!(test) || std::env::args().nth(1).is_some_and(|a| a != "--classic") {
        return capture::run();
    }
    app::run(move |cx| {
        let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Maximized(bounds)),
            window_min_size: Some(size(px(800.), px(510.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Lightforest Prototype".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        if std::env::args().nth(1).as_deref() == Some("--classic") {
            cx.open_window(options, Workspaces::new)
                .detach_and_log_err(cx);
        } else {
            cx.open_window(options, desktop::Desktop::new)
                .detach_and_log_err(cx);
        }
    });
    Ok(())
}
