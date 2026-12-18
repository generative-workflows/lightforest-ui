use super::{Stage, stage};

pub fn gallery_interactions() -> anyhow::Result<()> {
    for scale in [1., 1.25, 2.] {
        println!("Checking scale {scale}");
        stage(scale)?.check()?;
        super::docking::check(scale)?;
    }
    Ok(())
}

impl Stage {
    fn patch(&mut self) -> anyhow::Result<crate::patch::Patch> {
        self.cx.update(|cx| {
            self.window
                .read_with(cx, |gallery, cx| gallery.patch.read(cx).value())
        })
    }
    fn layout(&mut self) -> anyhow::Result<gpui_base::dock::PanelState> {
        self.cx.update(|cx| {
            self.window
                .read_with(cx, |gallery, cx| gallery.dock.read(cx).dump(cx).center)
        })
    }
    fn pixels(&mut self) -> anyhow::Result<image::RgbaImage> {
        self.cx.capture_screenshot(self.window.into())
    }

    fn check(&mut self) -> anyhow::Result<()> {
        use crate::patch::Param;
        use anyhow::ensure;
        let original = self.patch()?;
        let pixels = self.pixels()?;
        check_ports(&pixels, 433, 124)?;
        self.down(1160., 130., 1)?;
        self.move_to(1170., 130., true)?;
        self.move_to(1210., 130., true)?;
        ensure!(
            self.patch()?.get(Param::Frequency) > 0.75,
            "slider didn't update the oscillator"
        );
        self.press("escape")?;
        self.up(1210., 130.)?;
        ensure!(
            self.patch()? == original,
            "escape didn't restore the original value"
        );
        self.down(1160., 130., 2)?;
        self.up(1160., 130.)?;
        for key in ["4", "4", "0", "/", "2", "enter"] {
            self.press(key)?;
        }
        ensure!(
            (self.patch()?.get(Param::Frequency) - 1. / 6.).abs() < 0.001,
            "numeric entry did not set 220 Hz"
        );
        self.click(26., 60.)?;
        ensure!(self.patch()? == original, "undo typed input failed");
        println!("Scrub, cancel, numeric entry and undo passed");
        self.down(1036., 355., 1)?;
        self.move_to(1036., 340., true)?;
        self.move_to(1036., 320., true)?;
        self.up(1036., 320.)?;
        let changed = self.patch()?;
        ensure!(changed.get(Param::Drive) > 0.65, "knob didn't raise drive");
        self.click(26., 60.)?;
        ensure!(
            self.patch()? == original,
            "undo didn't revert the entire gesture"
        );
        self.click(26., 96.)?;
        ensure!(self.patch()? == changed, "redo didn't restore the gesture");
        println!("Knob, undo and redo passed");
        self.click(1144., 275.)?;
        ensure!(!self.patch()?.enabled(), "toggle didn't disable processing");
        self.click(1144., 275.)?;
        self.click(1140., 97.)?;
        self.click(1160., 145.)?;
        ensure!(self.patch()?.waveform() == 1, "menu didn't select triangle");
        println!("Switch and waveform selection passed");
        self.down(200., 120., 1)?;
        self.move_to(240., 158., true)?;
        self.up(240., 158.)?;
        let moved = self.pixels()?;

        check_ports(&moved, 473, 162)?;
        ensure!(
            !matches_color(&moved, 433, 124, lightforest_ui::theme::IMAGE),
            "port trail"
        );
        println!("Connected node drag passed");
        self.click(583., 602.)?;
        let timeline = self.pixels()?;
        ensure!(
            (581..586).any(|x| matches_color(&timeline, x, 628, lightforest_ui::theme::INK)),
            "seek did not move the playhead"
        );
        println!("Timeline seek passed");
        let before_layout = self.layout()?;
        let before_dock = self.patch()?;
        self.down(1024., 22., 1)?;
        self.move_to(1000., 22., true)?;
        self.move_to(720., 22., true)?;
        self.move_to(500., 22., true)?;
        self.up(500., 22.)?;
        let after = self.layout()?;
        ensure!(
            after != before_layout && after.children[1].children.len() == 1,
            "tab did not merge {after:?}"
        );
        ensure!(self.patch()? == before_dock, "moving tab lost edits");
        self.click(26., 60.)?;
        ensure!(
            self.patch()?.waveform() == 0,
            "undo after docking lost history"
        );
        self.click(26., 24.)?;
        ensure!(
            self.layout()?.children[1].children.len() == 2,
            "layout restore failed"
        );
        println!("Tab move, retained history and layout reset passed");
        let full_width = self.layout()?;
        self.down(985., 340., 1)?;
        self.move_to(997., 340., true)?;
        self.move_to(1098., 340., true)?;
        self.up(1098., 340.)?;
        ensure!(self.layout()? != full_width, "gutter did not resize");
        println!("Resize passed");
        Ok(())
    }
}
fn matches_color(image: &image::RgbaImage, x: u32, y: u32, color: u32) -> bool {
    let scale = image.width() as f32 / 1288.;
    let pixel = image.get_pixel(
        (x as f32 * scale).round() as u32,
        (y as f32 * scale).round() as u32,
    );
    pixel.0[..3]
        .iter()
        .zip(&color.to_be_bytes()[1..])
        .all(|(a, b)| a.abs_diff(*b) < 25)
}

fn check_ports(image: &image::RgbaImage, x: u32, y: u32) -> anyhow::Result<()> {
    for (x, y) in (0..=13).flat_map(|i| [(x + i, y), (559 - i, 245)]) {
        let scale = image.width() as f32 / 1288.;
        let sx = (x as f32 * scale).round() as u32;
        let sy = (y as f32 * scale).round() as u32;
        let radius = (scale * 4.).ceil() as u32;
        anyhow::ensure!(
            (sy - radius..=sy + radius).any(|row| image.get_pixel(sx, row).0[1] >= 180),
            "wire missing at ({x},{y})"
        );
    }
    Ok(())
}
