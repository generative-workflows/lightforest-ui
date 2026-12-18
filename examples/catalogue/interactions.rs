//! Regression checks for changing layout or modifiers during a press.
use anyhow::{Result, ensure};
use gpui::{Modifiers, MouseButton, MouseMoveEvent, PlatformInput, point, px};

use super::{Desk, Stage};
use crate::library;
use lightforest_ui::gesture::{Gestures, Modifier};

impl Stage {
    fn change_view(&mut self, change: impl FnOnce(&mut Desk)) -> Result<()> {
        self.cx.update(|cx| {
            self.window.update(cx, |desk, _, cx| {
                change(desk);
                cx.notify();
            })
        })?;
        self.draw()
    }

    pub fn check_interactions(&mut self) -> Result<()> {
        let original = self.mix()?;
        self.down(1058., 200., 1)?;
        self.move_to(1080., 200., true)?;
        let preview = self.mix()?;
        ensure!(preview != original, "missing Level preview");
        self.press("right")?;
        self.event(PlatformInput::Scroll(gpui::ScrollEvent {
            position: point(px(1080.), px(200.)),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(16.))),
            modifiers: Modifiers {
                control: true,
                ..Default::default()
            },
            ..Default::default()
        }))?;
        ensure!(self.mix()? == preview, "step committed during drag");
        self.press("escape")?;
        self.up(1080., 200.)?;
        ensure!(
            self.mix()? == original,
            "interleaved step prevented cancellation"
        );
        self.down(1020., 345., 1)?;
        self.move_to(1050., 335., true)?;
        ensure!(self.mix()?.color != original.color, "wheel preview");
        self.change_view(|desk| desk.group_open = false)?;
        self.draw()?;
        ensure!(self.mix()? == original, "lost drag target kept its preview");
        self.up(1050., 335.)?;
        self.press("escape")?;
        self.click(900., 234.)?;
        ensure!(!self.mix()?.enabled, "monitor click after target removal");
        self.click(1068., 21.)?;
        ensure!(
            self.mix()? == original,
            "unrelated edit inherited the press"
        );

        let selected = self.read(|d| d.selected)?;
        self.down(100., 225., 1)?;
        self.change_view(|desk| {
            desk.expanded.remove("Synths");
            desk.tree = library::tree(&desk.expanded, "");
        })?;
        self.up(100., 225.)?;
        ensure!(
            self.read(|d| d.selected)? == selected,
            "replacement row received the press"
        );
        self.click(100., 225.)?;
        ensure!(
            self.read(|d| d.selected)? == "Hats",
            "replacement row lost a fresh click"
        );

        self.down(958., 125., 1)?;
        self.move_to(958., 110., true)?;
        ensure!(
            (self.mix()?.gain - 0.78).abs() < 1e-5,
            "initial knob travel"
        );
        self.event(PlatformInput::MouseMove(MouseMoveEvent {
            position: point(px(958.), px(95.)),
            pressed_button: Some(MouseButton::Left),
            modifiers: Modifiers {
                shift: true,
                ..Default::default()
            },
        }))?;
        ensure!(
            (self.mix()?.gain - 0.79).abs() < 1e-5,
            "precision rescaled previous travel"
        );
        self.up(958., 95.)?;
        ensure!(
            (self.mix()?.gain - 0.79).abs() < 1e-5,
            "modifier release moved the knob"
        );

        // Remapping precision also affects a slider nested in a NumberField.
        self.cx.update(|cx| {
            cx.set_global(Gestures {
                precision: Modifier::Alt,
                ..Default::default()
            })
        });
        self.down(1058., 200., 1)?;
        self.event(PlatformInput::MouseMove(MouseMoveEvent {
            position: point(px(1118.), px(200.)),
            pressed_button: Some(MouseButton::Left),
            modifiers: Modifiers {
                alt: true,
                ..Default::default()
            },
        }))?;
        let fine = self.mix()?.gain;
        ensure!(fine > 0.79 && fine < 0.86, "remapped field precision");
        self.press("escape")?;
        self.up(1118., 200.)?;
        ensure!((self.mix()?.gain - 0.79).abs() < 1e-5, "field cancel");

        let frame = self.read(|d| d.frame)?;
        self.down(449., 544., 1)?;
        let at_press = self.read(|d| d.frame)?;
        self.move_to(690., 544., true)?;
        ensure!(
            frame != at_press && self.read(|d| d.frame)? != at_press,
            "ruler preview"
        );
        self.press("escape")?;
        self.up(690., 544.)?;
        ensure!(
            self.read(|d| d.frame)? == frame,
            "ruler cancelled to press position"
        );
        self.click(449., 544.)?;
        ensure!(self.read(|d| d.frame)? == at_press, "ruler click");
        Ok(())
    }
}
