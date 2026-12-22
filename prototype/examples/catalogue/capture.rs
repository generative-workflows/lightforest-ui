#[cfg(test)]
#[path = "charts.rs"]
mod charts;
#[cfg(test)]
#[path = "collections.rs"]
mod collections;
#[cfg(test)]
#[path = "composition.rs"]
mod composition;
#[path = "../support/headless.rs"]
mod headless;
#[cfg(test)]
#[path = "identity.rs"]
mod identity;
#[cfg(test)]
#[path = "interactions.rs"]
mod interactions;
#[cfg(test)]
#[path = "isolation.rs"]
mod isolation;
#[cfg(test)]
#[path = "model.rs"]
mod model;
#[cfg(test)]
#[path = "navigation.rs"]
mod navigation;
#[cfg(test)]
#[path = "overlays.rs"]
mod overlays;
#[cfg(test)]
#[path = "transfer.rs"]
mod transfer;
#[cfg(test)]
#[path = "viewports.rs"]
mod viewports;
#[cfg(test)]
#[path = "views.rs"]
mod views;
#[cfg(test)]
#[path = "workspace_style.rs"]
mod workspace_style;

use super::{Desk, HEIGHT, WIDTH, desk};

type Stage = headless::Harness<Desk>;

pub fn run() -> anyhow::Result<()> {
    #[cfg(not(test))]
    {
        let args: Vec<_> = std::env::args().collect();
        let scale = args.get(2).map(|s| s.parse()).transpose()?.unwrap_or(1.);
        let mut stage = Stage::new(WIDTH, HEIGHT, scale, desk)?;
        if args[1] == "--bench" {
            return stage.benchmark();
        }
        if let Some(screen) = args.get(3) {
            let display = match screen.as_str() {
                "compact" => None,
                "orbit" => Some(super::dashboard::Display::Orbit),
                "compare" => Some(super::dashboard::Display::Compare),
                _ => anyhow::bail!("Choose compact, orbit or compare"),
            };
            stage.cx.update(|cx| {
                stage.window.update(cx, |desk, _, cx| {
                    if let Some(mode) = display {
                        desk.mode = mode
                    } else {
                        desk.compact = true
                    }
                    cx.notify();
                })
            })?;
            stage.draw()?;
        }
        stage
            .cx
            .capture_screenshot(stage.window.into())?
            .save(&args[1])?;
    }
    #[cfg(test)]
    {
        isolation::check()?;
        views::check()?;
        collections::check()?;
        charts::check()?;
        viewports::check()?;
        model::check()?;
        navigation::check()?;
    }
    #[cfg(test)]
    for scale in [1., 1.25, 2.] {
        overlays::check(scale)?;
        transfer::check(scale)?;
        workspace_style::check(scale)?;
        let mut stage = Stage::new(WIDTH, HEIGHT, scale, desk)?;
        stage.check()?;
        Stage::new(WIDTH, HEIGHT, scale, desk)?.check_interactions()?;
        composition::check(scale)?;
        identity::check(scale)?;
        println!("Catalogue passed at {scale}x");
    }
    Ok(())
}
#[cfg(test)]
impl Stage {
    fn read<T>(&mut self, read: impl FnOnce(&Desk) -> T) -> anyhow::Result<T> {
        self.cx
            .update(|cx| self.window.read_with(cx, |d, _| read(d)))
    }
    fn mix(&mut self) -> anyhow::Result<super::Mix> {
        self.read(|d| *d.history.value())
    }
    fn compact(&mut self) -> anyhow::Result<()> {
        self.cx.update(|cx| {
            self.window.update(cx, |desk, _, cx| {
                desk.compact = !desk.compact;
                cx.notify()
            })
        })?;
        self.draw()
    }
    fn builds(&mut self) -> super::dashboard::Builds {
        self.cx
            .update(|cx| *cx.default_global::<super::dashboard::Builds>())
    }
    fn check(&mut self) -> anyhow::Result<()> {
        use anyhow::ensure;
        let initial = self.mix()?;
        let before = self.builds();
        ensure!(before.chart > 0 && before.spectrum > 0, "initial plots");
        for frame in 0..8 {
            self.cx.update(|cx| {
                self.window.update(cx, |desk, _, cx| {
                    desk.frame = frame;
                    cx.notify()
                })
            })?;
            self.draw()?;
        }
        ensure!(
            self.builds() == before,
            "unchanged plots rebuilt for the playhead"
        );

        let palette = lightforest_ui::theme::Theme {
            border: 0x958683,
            ..Default::default()
        };
        self.cx.update(|cx| cx.set_global(palette));
        self.draw()?;
        let themed = self.builds();
        ensure!(
            themed.chart > before.chart && themed.spectrum > before.spectrum,
            "plots missed an app theme change"
        );
        self.click(811., 70.)?;
        self.click(815., 136.)?;
        ensure!(
            self.mix()?.interpolation == lightforest_ui::mapping::Interpolation::Linear,
            "select"
        );
        self.click(1068., 21.)?;
        self.click(100., 225.)?;
        ensure!(self.read(|d| d.selected)? == "Pad", "tree selection");
        self.click(40., 163.)?;
        ensure!(
            !self.read(|d| d.expanded.contains("Synths"))?,
            "branch disclosure"
        );
        let before = self.builds();
        self.down(958., 125., 1)?;
        self.move_to(958., 103., true)?;
        ensure!(self.mix()?.gain > initial.gain, "knob preview");
        let after = self.builds();
        ensure!(
            after.chart > before.chart && after.spectrum > before.spectrum,
            "plots missed a gain change"
        );
        self.compact()?;
        self.move_to(958., 95., true)?;
        self.up(958., 95.)?;
        ensure!(
            (self.mix()?.gain - 0.88).abs() < 0.01,
            "reflow must retain the press"
        );
        ensure!(
            self.mix()?.pan == initial.pan,
            "event leaked to the other knob"
        );
        self.compact()?;
        self.click(1068., 21.)?;
        ensure!(self.mix()? == initial, "single undo after reflow");
        self.down(1058., 200., 2)?;
        self.up(1058., 200.)?;
        for key in ["1", "0", "0", "/", "4", "enter"] {
            self.press(key)?
        }
        ensure!((self.mix()?.gain - 0.25).abs() < 0.001, "field expression");
        self.click(1058., 200.)?;
        self.press("right")?;
        ensure!((self.mix()?.gain - 0.26).abs() < 0.001, "field step");
        self.press("backspace")?;
        ensure!(self.mix()?.gain == initial.gain, "field reset");
        self.click(900., 234.)?;
        ensure!(!self.mix()?.enabled, "checkbox");
        self.click(1020., 345.)?;
        ensure!(self.mix()?.color != initial.color, "wheel");
        self.down(280., 420., 1)?;
        self.up(325., 450.)?;
        ensure!(
            self.mix()?.point == initial.point,
            "off-handle press moved curve"
        );
        self.down(368., 411., 1)?;
        self.up(396., 425.)?;
        ensure!(self.mix()?.point.0 > initial.point.0, "curve drag");
        self.click(440., 69.)?;
        ensure!(
            self.read(|d| d.mode == super::dashboard::Display::Compare)?,
            "mode"
        );
        self.down(549., 175., 1)?;
        self.up(612., 175.)?;
        ensure!(self.mix()?.wipe > 0.55, "wipe divider");
        self.down(374., 582., 1)?;
        self.move_to(419., 582., true)?;
        let preview = self.mix()?.clip;
        ensure!(
            preview.start() > initial.clip.start() && preview.end() == initial.clip.end(),
            "edge must trim"
        );
        self.press("escape")?;
        self.up(419., 582.)?;
        ensure!(self.mix()?.clip == initial.clip, "escape");
        self.down(572., 590., 1)?;
        self.up(620., 590.)?;
        let moved = self.mix()?.clip;
        ensure!(
            moved.start() > initial.clip.start() && moved.duration() == initial.clip.duration(),
            "body must move"
        );
        self.down(474., 642., 1)?;
        self.up(496., 652.)?;
        let keys = self.mix()?.keys;
        ensure!(
            keys[1].time > initial.keys[1].time && keys[1].value < initial.keys[1].value,
            "keyframe edit"
        );
        self.click(1106., 705.)?;
        ensure!(self.read(|d| d.seconds)?, "time units");
        self.click(55., 99.)?;
        for key in ["g", "l", "s", "a", "s"] {
            self.press(key)?
        }
        ensure!(
            self.read(|d| d.tree.visible().copied().collect::<Vec<_>>())? == ["Glass"],
            "transposed tree search"
        );
        Ok(())
    }
}

#[cfg(not(test))]
impl Stage {
    fn benchmark(&mut self) -> anyhow::Result<()> {
        use std::time::Instant;
        for mode in ["playhead", "knob"] {
            let mut timings = Vec::with_capacity(240);
            for i in 0..256 {
                let start = Instant::now();
                self.cx.update(|cx| {
                    self.window.update(cx, |desk, _, cx| {
                        desk.frame = i % super::DURATION;
                        if mode == "knob" {
                            desk.history.edit(super::Phase::Preview, |mix| {
                                mix.gain = (i % 100) as f32 / 100.
                            });
                        }
                        cx.notify()
                    })
                })?;
                self.draw()?;
                if i >= 16 {
                    timings.push(start.elapsed().as_secs_f64() * 1000.)
                }
            }
            timings.sort_unstable_by(f64::total_cmp);
            println!(
                "{mode} (240 headless frames, milliseconds) median {:.3}, p95 {:.3}, max {:.3}",
                timings[119], timings[227], timings[239]
            );
        }
        Ok(())
    }
}
