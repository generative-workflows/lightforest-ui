#[cfg(test)]
#[path = "docking.rs"]
mod docking;
#[path = "../support/headless.rs"]
mod headless;

#[cfg(test)]
#[path = "checks.rs"]
pub mod checks;

use super::{Gallery, gallery};

type Stage = headless::Harness<Gallery>;
fn stage(scale: f32) -> anyhow::Result<Stage> {
    Stage::new(1288., 760., scale, gallery)
}

pub fn run(path: &str) -> anyhow::Result<()> {
    let scale = std::env::args()
        .nth(2)
        .map(|s| s.parse())
        .transpose()?
        .unwrap_or(2.);
    let mut view = stage(scale)?;
    let image = view.cx.capture_screenshot(view.window.into())?;
    println!("Rendered {} x {}", image.width(), image.height());
    image.save(path)?;
    Ok(())
}
