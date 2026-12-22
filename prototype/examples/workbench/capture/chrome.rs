use super::{Browser, Harness};
use crate::stories::Piece;
use anyhow::{Context, Result, ensure};
use lightforest_ui::theme::{CANVAS, FIELD, LINE, NAVIGATION_ACTIVE, RULE, SURFACE};

/// Check the actual composited edges, including the child view and popup layers.
pub fn check(h: &mut Harness<Browser>, piece: Piece, scale: f32) -> Result<()> {
    if matches!(piece, Piece::Select | Piece::Menu) {
        h.click(666., 330.)?;
    }
    let image = h.cx.capture_screenshot(h.window.into())?;
    let unit = |p: f32| (p * scale).round() as u32;
    let color = |x, y| {
        let [r, g, b, _] = image.get_pixel(x, y).0;
        u32::from_be_bytes([0, r, g, b])
    };
    match piece {
        Piece::Knob => {
            ensure!(
                color(unit(180.), unit(158.)) == NAVIGATION_ACTIVE,
                "catalogue selection at {scale}x"
            );
            // The rail and drawer borders can round independently at 1.25x.
            let edge = (unit(57.)..unit(64.))
                .find(|&x| color(x, unit(76.)) > FIELD)
                .context("search field edge")?;
            ensure!(
                color(edge + scale.ceil() as u32, unit(76.)) == FIELD,
                "extra search border at {scale}x, x={edge}"
            );
        }
        Piece::Workspace => {
            // Only the part of the rule outside Lead should be visible.
            let rule = (unit(217.)..=unit(220.))
                .find(|&y| color(unit(520.), y) == LINE)
                .context("tab strip bottom rule")?;
            ensure!(
                color(unit(422.), rule) == SURFACE,
                "active tab is detached at {scale}x"
            );

            // The two bottom corners on either side of the first vertical split.
            let seam = (unit(389.)..unit(420.))
                .find(|&y| color(unit(636.), y) == CANVAS)
                .context("horizontal gutter")?;
            let mut split = (unit(650.)..unit(688.)).filter(|&x| color(x, unit(284.)) == CANVAS);
            let left = split.next().context("left gutter edge")?;
            let right = split.next_back().context("right gutter edge")?;
            let inset = unit(1.) + 1;
            for x in [left - inset, right + inset] {
                ensure!(
                    color(x, seam - inset) == CANVAS,
                    "square dock corner at {x}, {scale}x"
                );
            }
        }
        Piece::Select => {
            let x = unit(690.);
            let edge = (unit(343.)..unit(352.))
                .find(|&y| color(x, y) == RULE)
                .context("Select list border")?;
            ensure!(
                edge <= unit(347.) && color(x, edge - 1) != SURFACE,
                "detached Select at {scale}x"
            );
            h.click(667., 364.)?;
        }
        Piece::Menu => {
            ensure!(
                color(unit(765.), unit(374.)) == SURFACE
                    && (unit(665.)..=unit(667.)).any(|x| color(x, unit(374.)) == RULE),
                "menu surface at {scale}x"
            );
            h.click(711., 374.)?;
        }
        _ => unreachable!(),
    }
    Ok(())
}

/// Drag Drums inside the sample. The surrounding Preview is a separate dock.
pub fn tab_drag(h: &mut Harness<Browser>, scale: f32) -> Result<()> {
    let px = |p: u32| (p as f32 * scale).round() as u32;
    // Use the rendered edge. Font advances can differ across display scales,
    // and fractional edges distribute their coverage across adjacent pixels.
    let frame = h.cx.capture_screenshot(h.window.into())?;
    let end = (px(453)..=px(463))
        .find(|&x| frame.get_pixel(x, px(203)).0[0] > FIELD as u8)
        .context("missing Lead outline")?;
    let check = |h: &mut Harness<Browser>, insertion: Option<u32>, split: bool| -> Result<()> {
        let frame = h.cx.capture_screenshot(h.window.into())?;
        let line = |x, y| (px(y)..px(y + 12)).all(|y| frame.get_pixel(x, y).0[0] > 225);
        let marker = (px(385)..px(665)).find(|&x| line(x, 193) && line(x, 203));
        match insertion {
            Some(edge) => ensure!(
                marker.is_some_and(|x| x.abs_diff(edge) <= px(2)),
                "expected insertion near {edge}, found {marker:?} at {scale}x"
            ),
            None => ensure!(marker.is_none(), "lingering insertion line at {scale}x"),
        }
        ensure!(
            !(px(240)..px(1100)).any(|x| line(x, 105)),
            "tab outline escaped into Preview at {scale}x"
        );
        ensure!(
            (px(527)..px(534)).any(|x| line(x, 254)) == split,
            "left split indicator at {scale}x"
        );
        ensure!(
            (px(403)..px(411))
                .any(|y| (px(455)..px(475)).all(|x| frame.get_pixel(x, y).0[0] > 225))
                == split,
            "split outline must meet the bottom of Lead at {scale}x"
        );
        Ok(())
    };
    // Grab low and aim high so the floating label could obscure the line.
    h.down(766., 215., 1)?;
    h.move_to(755., 215., true)?;
    // Both sides of Lead and the blank space after it.
    for (x, y, edge) in [
        (406., 193., px(395)),
        (440., 193., end - px(2)),
        (495., 205., end - px(2)),
    ] {
        h.move_to(x, y, true)?;
        check(h, Some(edge), false)?;
    }
    h.move_to(420., 280., true)?;
    h.move_to(419., 280., true)?;
    check(h, None, true)?;
    h.up(419., 280.)?;
    check(h, None, false)?;
    Ok(())
}
