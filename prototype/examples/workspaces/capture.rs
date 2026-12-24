#[cfg(test)]
#[path = "checks.rs"]
mod checks;
#[path = "../support/headless.rs"]
pub mod headless;
#[cfg(test)]
#[path = "viewer_checks.rs"]
mod viewer_checks;

use super::{Page, Workspaces};
use anyhow::Result;
use headless::Harness;

#[cfg(test)]
pub fn run() -> Result<()> {
    crate::storyboard::checks::run()?;
    crate::desktop::checks::run()?;
    checks::run()
}

#[cfg(not(test))]
pub fn run() -> Result<()> {
    let mut h = Harness::new(1728., 1080., 2., Workspaces::new)?;
    let dir = std::env::args()
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("Provide an output directory"))?;
    std::fs::create_dir_all(&dir)?;
    crate::desktop::snapshots(&dir)?;
    let pages = Page::ALL.map(|(page, name, _)| (page, name, None));
    let files = (Page::Sound, "Files", Some(crate::navigation::Tool::Files));
    for (page, name, tool) in pages.into_iter().chain([files]) {
        h.window.update(&mut h.cx, |this, _, cx| {
            this.navigation.update(cx, |nav, cx| {
                nav.select(page, cx);
                if let Some(tool) = tool {
                    nav.toggle(tool, cx);
                }
            });
        })?;
        h.draw()?;
        // Show a sampled point in each workspace and the resting state in Files.
        let (x, y) = match (page, tool) {
            (_, Some(_)) => (28., 240.),
            (Page::Sound, _) => (608., 504.),
            (Page::Color, _) => (965., 345.),
            (Page::Motion, _) => (425., 496.),
        };
        h.cx.update_window(h.window.into(), |_, w, cx| {
            w.dispatch_event(
                gpui::PlatformInput::MouseMove(gpui::MouseMoveEvent {
                    position: gpui::point(gpui::px(x), gpui::px(y)),
                    ..Default::default()
                }),
                cx,
            );
        })?;
        h.draw()?;
        h.cx.capture_screenshot(h.window.into())?
            .save(format!("{dir}/{}.png", name.to_lowercase()))?;
    }
    Ok(())
}
