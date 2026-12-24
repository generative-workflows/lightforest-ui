#[cfg(test)]
mod chrome;
#[path = "../support/headless.rs"]
mod headless;
#[cfg(test)]
mod model;
#[cfg(test)]
mod timeline;

use super::{Browser, HEIGHT, STORIES, WIDTH};
use anyhow::Result;
use headless::Harness;
use std::{fs, path::Path};

fn open(index: usize, scale: f32) -> Result<Harness<Browser>> {
    let mut h = Harness::new(WIDTH, HEIGHT, scale, move |w, cx| {
        Browser::open(index, w, cx)
    })?;
    h.draw()?;
    if STORIES[index].piece == crate::stories::Piece::ModelViewer {
        h.draw()?;
    }
    Ok(h)
}
pub fn save(index: usize, file: &str) -> Result<()> {
    let mut h = open(index, 1.)?;
    h.cx.capture_screenshot(h.window.into())?.save(file)?;
    Ok(())
}
pub fn all(dir: &str) -> Result<()> {
    let dir = Path::new(dir);
    fs::create_dir_all(dir)?;
    let mut h = open(0, 1.)?;
    for (index, story) in STORIES.iter().enumerate() {
        h.cx.update(|cx| {
            h.window.update(cx, |b, w, cx| {
                b.show(index, w, cx);
                b.reveal(cx)
            })
        })?;
        h.draw()?;
        h.draw()?;
        h.cx.capture_screenshot(h.window.into())?
            .save(dir.join(format!("{}.png", story.name)))?;
    }
    Ok(())
}

#[cfg(test)]
pub fn checks() -> Result<()> {
    use crate::{find, stories::Piece};
    use anyhow::ensure;
    for scale in [1.25, 1., 2.] {
        let mut h = open(0, scale)?;
        let state = |h: &mut Harness<Browser>| {
            h.cx.update(|cx| {
                h.window
                    .read_with(cx, |b, cx| b.current(cx).read(cx).state())
            })
        };
        let start = state(&mut h)?.2;
        h.down(669., 324., 1)?;
        h.move_to(669., 284., true)?;
        h.up(669., 284.)?;
        ensure!(state(&mut h)?.2 > start, "knob drag");
        chrome::check(&mut h, Piece::Knob, scale)?;
        check_navigation(&mut h)?;
        h.click(27., 398.)?;
        h.click(27., 76.)?;
        ensure!(state(&mut h)?.2 > start, "sidebar lost the knob edit");
        h.click(797., 24.)?;
        ensure!(state(&mut h)?.2 > start, "compact lost state");
        h.click(1040., 24.)?;
        ensure!(state(&mut h)?.2 == start, "reset kept edited value");
        h.click(95., 78.)?;
        for key in ["b", "u", "t"] {
            h.press(key)?;
        }
        h.click(62., 160.)?;
        ensure!(
            state(&mut h)?.0 == Piece::Button,
            "search and select Button"
        );
        h.click(667., 312.)?;
        ensure!(state(&mut h)?.1 == 1, "button click");
        h.click(1040., 24.)?;
        ensure!(state(&mut h)?.1 == 0, "reset a discrete action");
        h.click(205., 78.)?;
        h.click(60., 160.)?;
        ensure!(
            state(&mut h)?.0 == Piece::Knob && state(&mut h)?.2 == start,
            "reopen Knob"
        );
        h.click(27., 398.)?;
        h.click(110., 160.)?;
        ensure!(state(&mut h)?.0 == Piece::TimelineRuler, "timeline filter");
        h.click(27., 76.)?;
        for (i, s) in STORIES.iter().enumerate() {
            ensure!(find(s.name)? == i, "duplicate component {}", s.name);
            h.cx.update(|cx| h.window.update(cx, |b, w, cx| b.show(i, w, cx)))?;
            h.draw()?;
            ensure!(
                h.cx.update(|cx| h
                    .window
                    .read_with(cx, |b, cx| b.current(cx).read(cx).media_ready(cx)))?,
                "Media failed to load for {}",
                s.name
            );
            let value = |h: &mut Harness<Browser>| {
                h.cx.update(|cx| {
                    h.window
                        .read_with(cx, |b, cx| b.current(cx).read(cx).test_value(cx))
                })
            };
            let double = |h: &mut Harness<Browser>| -> Result<()> {
                h.down(485., 331., 2)?;
                h.event(gpui::PlatformInput::MouseUp(gpui::MouseUpEvent {
                    position: gpui::point(gpui::px(485.), gpui::px(331.)),
                    button: gpui::MouseButton::Left,
                    click_count: 2,
                    ..Default::default()
                }))
            };
            match s.piece {
                Piece::MovableGrid => {
                    h.down(440., 242., 1)?;
                    h.move_to(470., 242., true)?;
                    h.move_to(730., 242., true)?;
                    h.up(730., 242.)?;
                    h.click(506., 170.)?;
                    let first = |h: &mut Harness<Browser>| -> Result<_> {
                        let image = h.cx.capture_screenshot(h.window.into())?;
                        Ok(image
                            .get_pixel((440. * scale) as u32, (242. * scale) as u32)
                            .0)
                    };
                    ensure!(
                        first(&mut h)? == [0xb6, 0x68, 0x36, 255],
                        "order lost on swatch switch"
                    );
                    h.down(440., 242., 1)?;
                    h.move_to(470., 242., true)?;
                    h.move_to(910., 350., true)?;
                    h.press("escape")?;
                    h.up(910., 350.)?;
                    ensure!(
                        first(&mut h)? == [0xb6, 0x68, 0x36, 255],
                        "escape moved a swatch"
                    );
                }
                Piece::PanelStrip => {
                    h.click(450., 465.)?;
                    ensure!(value(&mut h)? == "0");
                }
                Piece::PictureSurface => {
                    h.click(706., 478.)?;
                    ensure!(value(&mut h)? == "false");
                }
                Piece::TimingIndicator => {
                    h.down(710., 405., 1)?;
                    h.move_to(585., 405., true)?;
                    h.up(585., 405.)?;
                    ensure!(state(&mut h)?.2 < 0.4);
                }
                Piece::DragSource | Piece::DropTarget => {
                    let transfer = |h: &mut Harness<Browser>, y, x, drop_y| -> Result<()> {
                        h.down(441., y, 1)?;
                        h.move_to(460., y, true)?;
                        h.move_to(x, drop_y, true)?;
                        h.up(x, drop_y)
                    };
                    ensure!(value(&mut h)? == "Dawn Dusk -");
                    transfer(&mut h, 330., 660., 475.)?;
                    ensure!(
                        value(&mut h)? == "Dawn Dusk Dusk",
                        "placement must leave viewers alone"
                    );
                    transfer(&mut h, 445., 881., 271.)?;
                    if s.piece == Piece::DragSource {
                        ensure!(value(&mut h)? == "Orbit Dusk Dusk");
                        h.click(440., 217.)?;
                        ensure!(value(&mut h)? == "Dawn Dusk Dusk", "click file to preview");
                    } else {
                        ensure!(value(&mut h)? == "Dawn Orbit Dusk", "drop onto B");
                        h.down(802., 275., 1)?;
                        h.move_to(600., 275., true)?;
                        h.up(600., 275.)?;
                        ensure!(state(&mut h)?.2 < 0.25, "wipe blocked");
                        transfer(&mut h, 330., 740., 255.)?;
                        ensure!(value(&mut h)? == "Dawn Dusk Dusk", "drop follows wipe");
                        transfer(&mut h, 445., 556., 255.)?;
                        ensure!(value(&mut h)? == "Orbit Dusk Dusk", "drop onto A");
                    }
                }
                Piece::ModelViewer => model::check(&mut h)?,
                Piece::RunOverlay => {
                    h.move_to(600., 320., false)?;
                    h.click(880., 175.)?;
                    ensure!(state(&mut h)?.1 == 1, "Run triggers its local action once");
                    h.click(425., 488.)?;
                    ensure!(state(&mut h)?.1 == 1, "label triggered Run");
                }
                Piece::TextOverlay => {
                    let picture = |h: &mut Harness<Browser>| -> Result<_> {
                        let image = h.cx.capture_screenshot(h.window.into())?;
                        Ok(image::imageops::crop_imm(
                            &image,
                            (392. * scale) as u32,
                            (155. * scale) as u32,
                            (264. * scale) as u32,
                            (58. * scale) as u32,
                        )
                        .to_image())
                    };
                    h.move_to(200., 100., false)?;
                    let resting = picture(&mut h)?;
                    h.move_to(766., 290., false)?;
                    let day = picture(&mut h)?;
                    ensure!(day != resting, "hover displays closing data");
                    h.move_to(769., 330., false)?;
                    ensure!(picture(&mut h)? == day, "same day, same values");
                    h.move_to(794., 330., false)?;
                    ensure!(picture(&mut h)? != day, "next day changes values");
                    h.move_to(200., 100., false)?;
                    ensure!(picture(&mut h)? == resting, "leaving restores the title");
                }
                Piece::Waveform => {
                    h.click(559., 304.)?;
                    ensure!((state(&mut h)?.2 - 0.25).abs() < 0.01, "seek in waveform");
                    h.event(gpui::PlatformInput::Scroll(gpui::ScrollEvent {
                        position: gpui::point(gpui::px(559.), gpui::px(304.)),
                        delta: gpui::ScrollDelta::Pixels(gpui::point(gpui::px(0.), gpui::px(240.))),
                        ..Default::default()
                    }))?;
                    ensure!(
                        (state(&mut h)?.2 - 0.25).abs() < 0.01,
                        "zoom preserves position"
                    );
                    h.click(669., 304.)?;
                    ensure!(
                        (state(&mut h)?.2 - 0.375).abs() < 0.01,
                        "seek within visible recording"
                    );
                }
                Piece::NameField => {
                    double(&mut h)?;
                    h.press("x")?;
                    h.press("escape")?;
                    ensure!(value(&mut h)? == "Summer session", "cancel rename");
                    double(&mut h)?;
                    h.press("n")?;
                    h.press("enter")?;
                    ensure!(
                        value(&mut h)? == "n",
                        "submit rename got {:?}",
                        value(&mut h)?
                    );
                }
                Piece::InputScope => {
                    h.click(660., 309.)?;
                    h.press("up")?;
                    ensure!(value(&mut h)? == "1", "focused shortcut");
                }
                Piece::Canvas => {
                    use gpui::{PlatformInput, ScrollDelta, ScrollEvent, point, px};
                    h.move_to(560., 215., false)?;
                    h.event(PlatformInput::Scroll(ScrollEvent {
                        position: point(px(560.), px(215.)),
                        delta: ScrollDelta::Pixels(point(px(0.), px(100.))),
                        ..Default::default()
                    }))?;
                    ensure!(
                        value(&mut h)? == "(0, 1) 1.1",
                        "zoom scene {}",
                        value(&mut h)?
                    );
                    h.down(560., 215., 1)?;
                    h.move_to(628., 325., true)?;
                    h.up(628., 325.)?;
                    ensure!(
                        value(&mut h)? == "(0, 41) 1.1",
                        "connect after zoom {}",
                        value(&mut h)?
                    );
                    h.down(560., 215., 1)?;
                    h.move_to(628., 215., true)?;
                    h.press("escape")?;
                    h.up(628., 215.)?;
                    ensure!(value(&mut h)? == "(0, 41) 1.1", "cancel wire");
                    use gpui::{Modifiers, MouseButton, MouseDownEvent};
                    let marquee = |h: &mut Harness<Browser>| -> Result<()> {
                        h.move_to(805., 267., false)?;
                        h.event(PlatformInput::MouseDown(MouseDownEvent {
                            position: point(px(805.), px(267.)),
                            button: MouseButton::Left,
                            click_count: 1,
                            modifiers: Modifiers {
                                shift: true,
                                ..Default::default()
                            },
                            ..Default::default()
                        }))?;
                        h.move_to(409., 169., true)
                    };
                    marquee(&mut h)?;
                    ensure!(
                        value(&mut h)? == "selecting",
                        "preview marquee {}",
                        value(&mut h)?
                    );
                    h.press("escape")?;
                    h.up(409., 169.)?;
                    ensure!(value(&mut h)? == "(0, 41) 1.1", "cancel marquee");
                    marquee(&mut h)?;
                    h.up(409., 169.)?;
                    ensure!(
                        value(&mut h)? == "selected 2",
                        "marquee at zoom {}",
                        value(&mut h)?
                    );
                    double(&mut h)?;
                    ensure!(
                        value(&mut h)? == "selected 1",
                        "activate node {}",
                        value(&mut h)?
                    );
                    h.event(PlatformInput::MouseDown(MouseDownEvent {
                        position: point(px(590.), px(261.)),
                        button: MouseButton::Right,
                        click_count: 1,
                        ..Default::default()
                    }))?;
                    ensure!(value(&mut h)? == "menu", "context menu");
                    h.event(PlatformInput::MouseUp(gpui::MouseUpEvent {
                        position: point(px(590.), px(261.)),
                        button: MouseButton::Right,
                        click_count: 1,
                        ..Default::default()
                    }))?;
                    h.click(623., 277.)?;
                    ensure!(
                        value(&mut h)? == "selected 1000",
                        "select all from menu {}",
                        value(&mut h)?
                    );
                    h.down(594., 268., 2)?;
                    h.up(594., 268.)?;
                    ensure!(value(&mut h)? == "menu", "open from empty area");
                    h.click(629., 315.)?;
                    ensure!(
                        value(&mut h)? == "(0, 41) 1.1",
                        "clear selection {}",
                        value(&mut h)?
                    );
                }
                Piece::Placed => {
                    h.down(565., 286., 1)?;
                    h.move_to(600., 286., true)?;
                    h.up(600., 286.)?;
                    ensure!(
                        value(&mut h)? == "47",
                        "pan viewport got {:?}",
                        value(&mut h)?
                    );
                }
                Piece::ColorRamp | Piece::CurveMapping => {
                    h.click(528., 299.)?;
                    ensure!(
                        value(&mut h)? == "4",
                        "insert point in {} got {:?}",
                        s.name,
                        value(&mut h)?
                    );
                    h.down(540., 274., 1)?;
                    h.move_to(618., 285., true)?;
                    h.press("escape")?;
                    h.up(618., 285.)?;
                    ensure!(value(&mut h)? == "4", "cancel insertion in {}", s.name)
                }
                Piece::PlaybackRange => {
                    h.down(514., 331., 1)?;
                    h.move_to(566., 331., true)?;
                    h.up(566., 331.)?;
                    ensure!(
                        value(&mut h)? == "36",
                        "move playback start got {:?}",
                        value(&mut h)?
                    );
                }
                Piece::Placer => {
                    h.click(669., 309.)?;
                    ensure!(value(&mut h)? == "0.5", "center placement");
                }
                Piece::MediaCompare => {
                    h.click(560., 304.)?;
                    ensure!(
                        (state(&mut h)?.2 - 0.25).abs() < 0.01,
                        "wipe seeks across the picture"
                    );
                }
                Piece::VideoPlayer => {
                    let picture = h.cx.capture_screenshot(h.window.into())?;
                    let center = picture
                        .get_pixel(picture.width() * 669 / 1100, picture.height() * 307 / 720);
                    ensure!(center.0[..3].iter().all(|&v| v > 230), "solid play symbol");
                    h.click(863., 401.)?;
                    ensure!(
                        value(&mut h)? == "true false",
                        "center mute {}",
                        value(&mut h)?
                    );
                    h.click(669., 309.)?;
                    ensure!(value(&mut h)? == "true true", "center mute and play");
                    h.click(600., 425.)?;
                    ensure!(value(&mut h)? == "true false", "center scrub pauses");
                    h.click(788., 462.)?;
                    h.click(495., 413.)?;
                    ensure!(value(&mut h)? == "true true", "rail play preserves mute");
                    h.click(600., 413.)?;
                    ensure!(value(&mut h)? == "true false", "rail scrub pauses");
                }
                Piece::TrackTimeline => timeline::check(&mut h)?,
                Piece::FrameScope => {
                    h.click(667., 349.)?;
                    let paused = value(&mut h)?;
                    let lower = |h: &mut Harness<Browser>| {
                        h.cx.update(|cx| {
                            h.window
                                .read_with(cx, |b, cx| b.current(cx).read(cx).lower_meter())
                        })
                    };
                    let before = lower(&mut h)?;
                    h.cx.update_window(h.window.into(), |_, w, cx| w.simulate_next_frame(cx))?;
                    h.draw()?;
                    ensure!(lower(&mut h)? != before, "sibling display stopped");
                    ensure!(
                        paused.starts_with("false") && value(&mut h)? == paused,
                        "pause display {}",
                        paused
                    );
                }
                Piece::Region => {
                    let initial = value(&mut h)?;
                    h.down(690., 170., 1)?;
                    h.move_to(614., 226., true)?;
                    ensure!(
                        !h.cx.update(|cx| cx.has_active_drag()),
                        "default tab started a drag"
                    );
                    h.up(614., 226.)?;
                    h.click(760., 170.)?;
                    ensure!(initial != value(&mut h)?, "select Drums");
                    h.click(690., 173.)?;
                    ensure!(initial == value(&mut h)?, "switch back to Bass")
                }
                Piece::Select | Piece::Menu => chrome::check(&mut h, s.piece, scale)?,
                Piece::Workspace => {
                    chrome::check(&mut h, s.piece, scale)?;
                    h.click(633., 171.)?;
                    ensure!(
                        value(&mut h)? == "Saved true",
                        "save dock got {}",
                        value(&mut h)?
                    );
                    h.cx.update(|cx| {
                        h.window.update(cx, |b, w, cx| {
                            let sample = b.current(cx);
                            sample.update(cx, |s, cx| s.resize_bottom(w, cx));
                        })
                    })?;
                    h.draw()?;
                    ensure!(value(&mut h)? == "Saved false", "bottom dock changed size");
                    h.click(756., 211.)?;
                    ensure!(value(&mut h)? == "Saved false", "switch active tab");
                    h.click(671., 171.)?;
                    ensure!(
                        value(&mut h)? == "Restored true",
                        "restore dock got {}",
                        value(&mut h)?
                    );
                    chrome::tab_drag(&mut h, scale)?;
                    ensure!(value(&mut h)? == "Restored false", "drop should split Lead");
                }
                _ => {}
            }
            if s.piece == Piece::Slider {
                h.down(650., 331., 1)?;
                h.move_to(680., 331., true)?;
                ensure!(state(&mut h)?.2 > start, "slider preview");
                h.press("escape")?;
                h.up(680., 331.)?;
                ensure!(state(&mut h)?.2 == start, "slider cancellation");
            }
            if matches!(
                s.piece,
                Piece::NumericCell
                    | Piece::Table
                    | Piece::Sparkline
                    | Piece::Sparkbars
                    | Piece::VariableRows
                    | Piece::KeyedView
            ) {
                // Changing width affects layout, leaving the mounted example in place.
                let id =
                    h.cx.update(|cx| h.window.read_with(cx, |b, cx| b.current(cx).entity_id()))?;
                h.click(953., 24.)?;
                ensure!(
                    h.cx.update(|cx| h.window.read_with(cx, |b, cx| b.current(cx).entity_id()))?
                        == id,
                    "width remounted sample"
                );
                h.click(790., 24.)?;
                h.click(878., 24.)?;
            }
            ensure!(
                state(&mut h)?.0 == s.piece,
                "selection mismatch for {}",
                s.name
            );
        }
        println!(
            "Workbench passed at {scale}x with {} examples",
            STORIES.len()
        );
    }
    Ok(())
}

#[cfg(test)]
fn check_navigation(h: &mut Harness<Browser>) -> Result<()> {
    use anyhow::ensure;

    let read = |h: &mut Harness<Browser>| {
        h.cx.update(|cx| {
            h.window
                .read_with(cx, |b, cx| (b.sidebar_state(), b.current(cx).entity_id()))
        })
    };
    let (initial, id) = read(h)?;
    // Inside the rail cell but outside its visible tile.
    h.click(7., 76.)?;
    ensure!(!read(h)?.0.open, "collapse from rail margin");
    h.down(54., 270., 1)?;
    h.move_to(65., 270., true)?;
    let (open, _) = read(h)?;
    ensure!(
        open.open && open.width == 168.,
        "open at minimum width {open:?}"
    );
    h.move_to(330., 270., true)?;
    ensure!(read(h)?.0.width > initial.width, "live drawer resize");
    h.press("escape")?;
    h.up(330., 270.)?;
    ensure!(!read(h)?.0.open, "escape restored collapsed drawer");
    h.click(28., 76.)?;
    ensure!(read(h)?.0 == initial, "preferred width after escape");
    h.down(240., 270., 1)?;
    h.move_to(64., 270., true)?;
    ensure!(!read(h)?.0.open, "close while dragging");
    h.up(64., 270.)?;
    h.click(28., 76.)?;
    ensure!(read(h)? == (initial, id), "resize replaced the preview");
    Ok(())
}
