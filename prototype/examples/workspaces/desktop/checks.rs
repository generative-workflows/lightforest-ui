use super::*;
use crate::capture::headless::Harness;
use anyhow::Result;
use gpui::{Modifiers, MouseDownEvent, PlatformInput, point};
use std::time::Duration;

fn check_region_editor(scale: f32, undo: &'static str) -> Result<()> {
    let mut h = Harness::new(1200., 720., scale, Desktop::new)?;
    let focused = h
        .window
        .update(&mut h.cx, |d, _, _| d.space().focused())?
        .unwrap();
    h.press("alt-l")?;
    assert!(
        h.window
            .update(&mut h.cx, |d, _, _| d.labels == LabelMode::Focused)?
    );
    h.press("alt-l")?;
    assert!(
        h.window
            .update(&mut h.cx, |d, _, _| d.labels == LabelMode::Numbers)?
    );
    h.press("alt-l")?;
    assert!(
        h.window
            .update(&mut h.cx, |d, _, _| d.labels == LabelMode::Hidden)?
    );
    h.press("f2")?;
    assert!(h.window.update(&mut h.cx, |d, _, _| d.targeted(focused))?);
    h.press("b->b")?;
    h.press("enter")?;
    assert_eq!(
        h.window
            .update(&mut h.cx, |d, _, _| d.names.get(&focused).cloned())?
            .as_deref(),
        Some("b")
    );
    h.press(if cfg!(target_os = "macos") {
        "cmd-i"
    } else {
        "ctrl-i"
    })?;
    assert!(h.window.update(&mut h.cx, |d, _, _| d.targeted(focused))?);
    h.press("x->x")?;
    h.press("enter")?;
    assert_eq!(
        h.cx.update(|cx| cx.read_from_clipboard().and_then(|item| item.text())),
        Some(format!(
            "Lightforest · Workspace 1 · Region {focused} · b (Waveform)\n\nx"
        ))
    );
    h.press(undo)?;
    assert!(
        h.window
            .update(&mut h.cx, |d, _, _| !d.names.contains_key(&focused))?
    );
    h.press(if cfg!(target_os = "macos") {
        "cmd-shift-i"
    } else {
        "ctrl-shift-i"
    })?;
    h.click(1080., 400.)?;
    let picked = h
        .window
        .update(&mut h.cx, |d, _, _| d.space().focused())?
        .unwrap();
    assert_ne!(picked, focused);
    assert!(h.window.update(&mut h.cx, |d, _, _| d.targeted(picked))?);
    h.press("escape")?;
    h.window.update(&mut h.cx, |d, _, cx| {
        d.current().focus(focused);
        cx.notify()
    })?;
    h.draw()?;
    // Changing the target keeps the typed prompt and only changes its address.
    h.press(if cfg!(target_os = "macos") {
        "cmd-i"
    } else {
        "ctrl-i"
    })?;
    h.press("z->z")?;
    h.click(281., 646.)?;
    h.click(1080., 400.)?;
    h.press("enter")?;
    assert_eq!(
        h.cx.update(|cx| cx.read_from_clipboard().and_then(|c| c.text())),
        Some(format!(
            "Lightforest · Workspace 1 · Region {picked} · Spectrum\n\nz"
        ))
    );

    Ok(())
}

pub fn run() -> Result<()> {
    for scale in [1., 1.25, 2.] {
        let undo = if cfg!(target_os = "macos") {
            "cmd-z"
        } else {
            "ctrl-z"
        };
        let redo = if cfg!(target_os = "macos") {
            "cmd-shift-z"
        } else {
            "ctrl-shift-z"
        };
        check_region_editor(scale, undo)?;
        let mut h = Harness::new(1200., 720., scale, Desktop::new)?;
        let state = |h: &mut Harness<Desktop>| {
            h.cx.update(|cx| {
                h.window.read_with(cx, |d, _| {
                    (d.index(), d.space().clone(), d.area, d.views.len())
                })
            })
            .unwrap()
        };
        let initial = state(&mut h);
        assert_eq!(initial.1.ids().len(), 3);
        let duplicate = if cfg!(target_os = "macos") {
            "cmd-d"
        } else {
            "ctrl-d"
        };
        h.press(duplicate)?;
        let tiled_copy = state(&mut h);
        assert_eq!(tiled_copy.1.ids().len(), 4);
        assert!(!tiled_copy.1.has_floats());
        assert_ne!(tiled_copy.1.focused(), initial.1.focused());
        h.press(undo)?;
        assert_eq!(state(&mut h), initial);
        // Switching global tools keeps the canvas width stable. Closing restores it.
        h.click(27., 106.)?;
        assert_eq!(state(&mut h).2.w, initial.2.w - 256.);
        h.click(27., 142.)?;
        assert_eq!(state(&mut h).2.w, initial.2.w - 256.);
        h.click(27., 142.)?;
        assert_eq!(state(&mut h).2, initial.2);

        let first = initial.1.focused().unwrap();
        // Option-scroll reaches Waveform without changing workspaces.
        h.move_to(430., 420., false)?;
        let before = h.cx.capture_screenshot(h.window.into())?;
        h.event(PlatformInput::Scroll(gpui::ScrollEvent {
            position: point(px(430.), px(420.)),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(240.))),
            modifiers: Modifiers {
                alt: true,
                ..Default::default()
            },
            ..Default::default()
        }))?;
        assert_eq!(state(&mut h).0, 0);
        assert!(before != h.cx.capture_screenshot(h.window.into())?);
        let resize_press = |h: &mut Harness<Desktop>, x: f32, y: f32, click_count| {
            h.event(PlatformInput::MouseDown(MouseDownEvent {
                position: point(px(x), px(y)),
                button: MouseButton::Left,
                click_count,
                modifiers: Modifiers {
                    alt: true,
                    shift: true,
                    ..Default::default()
                },
                ..Default::default()
            }))
        };

        let resize = |h: &mut Harness<Desktop>, x, y| resize_press(h, x, y, 1);

        // Start directly from the default Waveform tile. A click or a
        // cancelled resize must leave the split tree intact.
        let original = initial.1.layout(initial.2, 4.);
        let wave = original[0].1;
        let x = 56. + wave.x + wave.w - 30.;
        let y = 4. + wave.y + wave.h - 30.;
        let (spectrum, bars) = original[2];
        let grip = (56. + bars.x + bars.w * 0.5, 4. + bars.y + 5.);
        // The fully tiled workspace still swaps regions on a center drop.
        h.down(grip.0, grip.1, 1)?;
        h.move_to(420., 350., true)?;
        h.up(420., 350.)?;
        assert_eq!(state(&mut h).1.layout(initial.2, 4.)[0], (spectrum, wave));
        h.press(undo)?;
        h.click(300., 300.)?;
        assert_eq!(state(&mut h).1, initial.1);

        // Make room by narrowing Waveform. Spectrum is still a tile. Its
        // grip should place it on the exposed canvas without a prior resize.
        resize(&mut h, x, y)?;
        h.move_to(x - 410., y, true)?;
        h.up(x - 410., y)?;
        let narrowed = state(&mut h).1;
        h.press("alt-shift-f")?;
        let filled = state(&mut h).1;
        assert_eq!(filled.floating_frame(first), Some(wave));
        assert_eq!(filled.layout(initial.2, 4.)[..2], original[1..]);

        // Filled Waveform is floating against a tiled stack. The entire
        // common border moves, even when grabbed next to just Spectrum.
        let divider = 56. + wave.w + 2.;
        h.down(divider, 400., 1)?;
        h.move_to(divider - 40., 400., true)?;
        let joined = state(&mut h).1;
        assert_eq!(joined.floating_frame(first).unwrap().w, wave.w - 40.);
        for (id, r) in &original[1..] {
            let resized = joined
                .layout(initial.2, 4.)
                .into_iter()
                .find(|(i, _)| i == id)
                .unwrap()
                .1;
            assert!((resized.x - r.x + 40.).abs() < 0.001);
            assert!((resized.w - r.w - 40.).abs() < 0.001);
            assert_eq!((resized.y, resized.h), (r.y, r.h));
        }
        h.press("escape")?;
        h.up(divider - 40., 400.)?;
        assert_eq!(
            state(&mut h).1.layout(initial.2, 4.),
            filled.layout(initial.2, 4.)
        );
        h.click(180., 300.)?;
        h.press(undo)?;
        assert_eq!(state(&mut h).1, narrowed);
        // Option-Shift-double-click fills the same region in one undo step.
        for count in 1..=2 {
            resize_press(&mut h, x - 410., y, count)?;
            h.up(x - 410., y)?;
        }
        assert_eq!(state(&mut h).1, filled);
        h.press(undo)?;
        assert_eq!(state(&mut h).1, narrowed);
        h.down(grip.0, grip.1, 1)?;
        h.move_to(757., 29., true)?;
        h.up(757., 29.)?;
        let placed = state(&mut h).1;
        assert!(
            placed.floating(spectrum),
            "Spectrum stayed tiled on empty canvas"
        );
        let landed = placed.floating_frame(spectrum).unwrap();
        assert_eq!((landed.w, landed.h), (bars.w, bars.h));
        assert!((landed.x + landed.w * 0.5 - 701.).abs() < 0.01);
        h.press(undo)?;
        h.press(undo)?;
        assert_eq!(state(&mut h).1, initial.1);

        // In a narrower strip, a top-grip drag puts the pointer inside the
        // opening but leaves the center of the ghost far below the target.
        resize(&mut h, x, y)?;
        h.move_to(x - 240., y, true)?;
        h.up(x - 240., y)?;
        let gap = Rect {
            x: wave.w - 240. + 4.,
            y: 0.,
            w: 236.,
            h: initial.2.h,
        };
        let aim_x = 56. + gap.x + gap.w * 0.5;
        let hint = |h: &mut Harness<Desktop>| {
            h.cx.update(|cx| {
                h.window
                    .read_with(cx, |s, _| s.drag.as_ref().and_then(|drag| drag.hint))
            })
            .unwrap()
        };
        h.down(grip.0, grip.1, 1)?;
        h.move_to(aim_x, 360., true)?;
        h.cx.advance_clock(Duration::from_millis(100));
        h.draw()?;
        assert!(hint(&mut h).is_none_or(|r| r.h != gap.h));
        h.move_to(grip.0, grip.1, true)?;
        h.cx.advance_clock(Duration::from_millis(200));
        h.draw()?;
        assert_eq!(hint(&mut h), Some(bars));
        h.move_to(aim_x, 360., true)?;
        h.cx.advance_clock(Duration::from_millis(200));
        h.draw()?;
        let outline = hint(&mut h).unwrap();
        assert!(
            (outline.x - gap.x).abs() < 0.01 && (outline.w - gap.w).abs() < 0.01,
            "{outline:?} expected {gap:?}"
        );
        assert_eq!(outline.h, gap.h);
        assert!(!state(&mut h).1.floating(spectrum));
        h.up(aim_x, 360.)?;
        assert_eq!(state(&mut h).1.floating_frame(spectrum), Some(outline));
        h.press(undo)?;
        h.press(undo)?;
        assert_eq!(state(&mut h).1, initial.1);

        resize(&mut h, x, y)?;
        h.up(x, y)?;
        assert!(!state(&mut h).1.floating(first));
        resize(&mut h, x, y)?;
        h.move_to(x - 80., y - 60., true)?;
        let expected = Rect {
            w: wave.w - 80.,
            h: wave.h - 60.,
            ..wave
        };
        let check_gap = |space: &Space| {
            assert_eq!(space.floating_frame(first), Some(expected));
            let frames = space.layout(initial.2, 4.);
            assert_eq!(frames[..2], original[1..]);
            assert!(
                frames
                    .iter()
                    .all(|(_, r)| !r.contains([wave.w - 30., wave.h - 30.]))
            );
        };
        check_gap(&state(&mut h).1);
        h.press("escape")?;
        h.up(x - 80., y - 60.)?;
        assert_eq!(state(&mut h).1.layout(initial.2, 4.), original);
        resize(&mut h, x, y)?;
        h.move_to(x - 80., y - 60., true)?;
        h.up(x - 80., y - 60.)?;
        let detached = state(&mut h).1;
        check_gap(&detached);
        h.click(28., 624.)?;
        assert_eq!(state(&mut h).1, initial.1);
        h.press(redo)?;
        assert_eq!(state(&mut h).1, detached);
        assert!(original[1..].iter().all(|(id, _)| !detached.floating(*id)));
        // The left side of Spectrum now borders empty canvas. Pulling it
        // across that gap must not resize the controls above it.
        let side = original[2].1.x + 54.;
        h.down(side, 500., 1)?;
        h.move_to(side - 32., 500., true)?;
        let side_drag = state(&mut h).1;
        assert!(side_drag.floating(original[2].0));
        assert_eq!(side_drag.layout(initial.2, 4.)[0], original[1]);
        h.press("escape")?;
        h.up(side - 32., 500.)?;
        check_gap(&state(&mut h).1);
        h.down(x, y, 2)?;
        h.up(x, y)?;
        assert!(
            h.cx.update(|cx| h.window.read_with(cx, |d, _| d.picker.is_some()))
                .unwrap()
        );
        h.press("escape")?;
        h.click(300., 300.)?; // Refocus Waveform after interacting with Spectrum.
        h.press("alt-v")?;
        assert_eq!(state(&mut h).1.layout(initial.2, 4.), original);
        h.press("ctrl-alt-left")?;
        let keyboard = state(&mut h).1.layout(initial.2, 4.);
        assert_eq!(keyboard[..2], original[1..]);
        assert_eq!(keyboard[2].1.w, wave.w - 32.);
        h.press("alt-v")?;
        // Pull down the exposed top edge, clear of the central grip.
        h.down(300., 5., 1)?;
        h.move_to(300., 45., true)?;
        h.up(300., 45.)?;
        let outer = state(&mut h).1.layout(initial.2, 4.);
        assert_eq!(outer[..2], original[1..]);
        assert_eq!(outer[2].1.y, wave.y + 40.);
        h.press("alt-v")?;
        assert_eq!(state(&mut h).1.layout(initial.2, 4.), original);
        h.press("alt-4")?;
        assert_eq!(state(&mut h).0, 3);
        h.press("alt-r")?;
        h.press("down")?;
        h.press("enter")?;
        h.press("alt-q")?;
        let (_, space, area, count) = state(&mut h);
        assert_eq!(count, 9);
        assert_eq!(space.ids().len(), 2);
        assert!(space.ids().iter().all(|&id| space.floating(id)));
        let free = space.layout(area, 4.);
        assert!(!free[0].1.intersects(free[1].1));
        h.press("alt-t")?;
        let space = state(&mut h).1;
        assert!(!space.has_floats());
        h.press("alt-shift-t")?;
        for (id, r) in free {
            assert_eq!(state(&mut h).1.floating_frame(id), Some(r));
        }
        h.press("alt-t")?;
        let second = space.focused().unwrap();
        h.press("alt-j")?;
        assert_ne!(space.layout(area, 4.), state(&mut h).1.layout(area, 4.));
        h.press("alt-v")?;
        let r = state(&mut h).1.floating_frame(second).unwrap();
        let down = |h: &mut Harness<Desktop>, x: f32, y: f32| {
            h.event(PlatformInput::MouseDown(MouseDownEvent {
                position: point(px(x), px(y)),
                button: MouseButton::Left,
                modifiers: Modifiers {
                    alt: true,
                    ..Default::default()
                },
                ..Default::default()
            }))
        };
        let x = r.x + 56. + r.w * 0.5;
        let y = r.y + 4. + r.h * 0.5;
        down(&mut h, x, y)?;
        h.move_to(x + 52., y + 15., true)?;
        h.up(x + 52., y + 15.)?;
        let moved = state(&mut h).1.floating_frame(second).unwrap();
        assert_eq!(moved.x, r.x + 52.);
        h.press("alt-t")?;
        let tiled = state(&mut h).1;
        assert!(!tiled.floating(second));
        // The two tiles can be stacked or side by side. Target their actual centers.
        let tiles = tiled.layout(area, 4.);
        let center = |r: Rect| (56. + r.x + r.w * 0.5, 4. + r.y + r.h * 0.5);
        let (x, y) = center(tiles[0].1);
        let (to_x, to_y) = center(tiles[1].1);
        down(&mut h, x, y)?;
        h.move_to(to_x, to_y, true)?;
        h.press("escape")?;
        h.up(to_x, to_y)?;
        assert_eq!(state(&mut h).1.layout(area, 4.), tiles);
        down(&mut h, x, y)?;
        h.move_to(to_x, to_y, true)?;
        h.up(to_x, to_y)?;
        let swapped = state(&mut h).1.layout(area, 4.);
        assert_eq!(swapped[0], (tiles[1].0, tiles[0].1));
        assert_eq!(swapped[1], (tiles[0].0, tiles[1].1));
        h.press("alt-1")?;
        assert_eq!(state(&mut h).1.focused(), Some(first));
        h.press("alt-shift-9")?;
        assert_eq!(state(&mut h).0, 8);
        assert_eq!(state(&mut h).1.focused(), Some(first));
        h.press("alt-shift-s")?;
        assert!(state(&mut h).1.ids().is_empty());
        h.press("alt-s")?;
        assert_eq!(state(&mut h).1.focused(), Some(first));
        h.press("alt-1")?;
        assert_eq!(state(&mut h).1.ids().len(), 2);
        h.press("alt-f")?;
        assert_eq!(state(&mut h).1.layout(area, 4.).len(), 1);
        h.press("alt-f")?;
        let before_close = state(&mut h);
        h.press("alt-c")?;
        h.press(undo)?;
        assert_eq!(state(&mut h), before_close);
        h.press(redo)?;
        assert_eq!(state(&mut h).1.ids().len(), 1);

        // Transfer to a real rail cell while dragging, even at fractional scale.
        let moving = state(&mut h).1.focused().unwrap();
        down(&mut h, 320., 320.)?;
        h.move_to(28., 336., true)?;
        h.up(28., 336.)?;
        assert_eq!(state(&mut h).0, 4);
        assert_eq!(state(&mut h).1.ids(), vec![moving]);
        h.press(undo)?;
        assert_eq!(state(&mut h).0, 0);
        assert_eq!(state(&mut h).1.ids(), vec![moving]);
        h.press(redo)?;
        assert_eq!(state(&mut h).0, 4);
        assert_eq!(state(&mut h).1.ids(), vec![moving]);
        h.press("alt-q")?;
        let ids = state(&mut h).1.ids();
        assert_eq!(ids.len(), 2);
        h.press("alt-shift-t")?;
        let floats = state(&mut h).1;
        assert!(ids.iter().all(|&i| floats.floating(i)));
        let focused = floats.focused().unwrap();
        let other = ids.iter().copied().find(|&id| id != focused).unwrap();
        let r = floats.floating_frame(focused).unwrap();
        let x = r.x + r.w + 36.;
        let y = r.y + r.h - 12.;
        resize(&mut h, x, y)?;
        h.event(PlatformInput::MouseMove(gpui::MouseMoveEvent {
            position: point(px(x - 42.), px(y - 30.)),
            pressed_button: Some(MouseButton::Left),
            ..Default::default()
        }))?;
        h.event(PlatformInput::MouseUp(gpui::MouseUpEvent {
            position: point(px(x - 42.), px(y - 30.)),
            button: MouseButton::Left,
            ..Default::default()
        }))?;
        let resized = state(&mut h).1.floating_frame(focused).unwrap();
        assert!((resized.w - r.w + 42.).abs() < 0.01 && (resized.h - r.h + 30.).abs() < 0.01);
        assert_eq!(
            state(&mut h).1.floating_frame(other),
            floats.floating_frame(other)
        );
        h.press("alt-shift-p")?;
        h.click(28., 372.)?;
        assert_eq!(state(&mut h).0, 5);
        assert_eq!(state(&mut h).1.floating_frame(focused), Some(resized));
        h.press("alt-shift-p")?;
        h.press("ctrl-alt-5")?;
        assert!(state(&mut h).1.ids().is_empty());
        h.event(PlatformInput::Scroll(gpui::ScrollEvent {
            position: point(px(430.), px(420.)),
            delta: gpui::ScrollDelta::Lines(point(0., 1.)),
            modifiers: Modifiers {
                alt: true,
                ..Default::default()
            },
            ..Default::default()
        }))?;
        assert_eq!(state(&mut h).0, 5);
        h.press("alt-[")?;
        assert_eq!(state(&mut h).0, 4);
        h.press("alt-t")?;
        h.press("alt-b")?;
        // Exercise the horizontal resize handle regardless of the initial arrangement.
        if state(&mut h).1.layout(area, 4.)[1].1.y > area.y {
            h.press("alt-j")?;
        }
        let before = state(&mut h).1.layout(area, 4.);
        h.down(626., 310., 1)?;
        h.move_to(681., 310., true)?;
        h.up(681., 310.)?;
        let after = state(&mut h).1.layout(area, 4.);
        assert!((after[0].1.w - before[0].1.w - 55.).abs() < 0.01);
        // A drop at the lower edge creates a vertical split, with the
        // destination above the dragged view. Moving freely then detaches it.
        let moved_id = after[0].0;
        down(&mut h, 300., 290.)?;
        h.move_to(860., 700., true)?;
        h.up(860., 700.)?;
        let stacked = state(&mut h).1.layout(area, 4.);
        assert_eq!(stacked[1].0, moved_id);
        assert!(stacked[1].1.y > 300.);
        down(&mut h, 480., 480.)?;
        h.move_to(670., 300., true)?;
        h.event(PlatformInput::MouseUp(gpui::MouseUpEvent {
            position: point(px(670.), px(300.)),
            button: MouseButton::Left,
            modifiers: Modifiers {
                shift: true,
                ..Default::default()
            },
            ..Default::default()
        }))?;
        assert!(state(&mut h).1.floating(moved_id));
        h.press("alt-o")?;
        h.press("7")?;
        assert_eq!(state(&mut h).0, 6);
        let focused_kind = |h: &mut Harness<Desktop>| {
            h.cx.update(|cx| {
                h.window
                    .read_with(cx, |d, _| NAMES[d.views[&d.space().focused().unwrap()].0])
            })
            .unwrap()
        };
        h.click(28., 71.)?;
        h.press("enter")?;
        assert_eq!(focused_kind(&mut h), "Empty Region");
        let blank = state(&mut h);
        h.down(620., 340., 2)?;
        h.up(620., 340.)?;
        for key in ["w->w", "a->a", "v->v", "enter"] {
            h.press(key)?;
        }
        assert_eq!(focused_kind(&mut h), "Waveform");
        assert_eq!(state(&mut h), blank);
        h.press(undo)?;
        assert_eq!(focused_kind(&mut h), "Empty Region");
        h.press(redo)?;
        let original_view = state(&mut h);
        let launch = original_view.1.clone();
        let source = launch.focused().unwrap();
        let rect = launch.floating_frame(source).unwrap();
        let grip_x = 56. + rect.x + rect.w / 2.;
        let grip_y = 4. + rect.y + 5.;

        h.press(duplicate)?;
        let copy = state(&mut h);
        let cloned = copy.1.focused().unwrap();
        assert_ne!(source, cloned);
        assert_eq!(focused_kind(&mut h), "Waveform");
        assert_eq!(copy.1.floating_frame(source), Some(rect));
        let placed = copy.1.floating_frame(cloned).unwrap();
        assert!(!rect.intersects(placed));
        assert_eq!((placed.w, placed.h), (rect.w, rect.h));
        h.press(undo)?;
        assert_eq!(state(&mut h), original_view);

        // Option-dragging the grip preserves the source. A click or Escape
        // discards the pending copy, and committing creates one history entry.
        down(&mut h, grip_x, grip_y)?;
        h.up(grip_x, grip_y)?;
        assert_eq!(state(&mut h), original_view);
        down(&mut h, grip_x, grip_y)?;
        h.move_to(243., 80., true)?;
        h.press("escape")?;
        h.up(243., 80.)?;
        assert_eq!(state(&mut h), original_view);
        down(&mut h, grip_x, grip_y)?;
        h.move_to(243., 80., true)?;
        h.up(243., 80.)?;
        let copied = state(&mut h);
        assert_eq!(copied.3, original_view.3 + 1);
        assert_eq!(copied.1.floating_frame(source), Some(rect));
        assert_ne!(copied.1.focused(), Some(source));
        assert_eq!(focused_kind(&mut h), "Waveform");
        h.press(undo)?;
        assert_eq!(state(&mut h), original_view);
        h.press(redo)?;
        assert_eq!(state(&mut h), copied);
        h.press(undo)?;

        // The bare canvas defaults to Empty Region even after using Waveform.
        h.down(110., 92., 2)?;
        h.up(110., 92.)?;
        h.press("enter")?;
        assert_eq!(focused_kind(&mut h), "Empty Region");
        h.press(undo)?;
        assert_eq!(state(&mut h), original_view);
        assert!(launch.floating(launch.focused().unwrap()));
        // The click determines placement, even when the popup has to shift inward.
        h.down(1180., 698., 2)?;
        h.up(1180., 698.)?;
        // The popup is anchored to the bottom edge. Target the Sound settings row.
        let row = Theme::default().compact_height();
        h.click(
            1110.,
            708. - (NAMES.len() - parts::SOUND) as f32 * row + row / 2.,
        )?;
        let last_kind = |h: &mut Harness<Desktop>| {
            h.cx.update(|cx| h.window.read_with(cx, |d, _| NAMES[d.last]))
                .unwrap()
        };
        assert_eq!(last_kind(&mut h), "Sound settings");
        let corner = state(&mut h).1;
        assert_eq!(corner.ids().len(), 2);
        let r = corner.floating_frame(corner.focused().unwrap()).unwrap();
        assert!((r.x + r.w - area.w).abs() < 0.01);
        assert!((r.y + r.h - area.h).abs() < 0.01);
        h.press(undo)?;
        assert_eq!(state(&mut h).1, launch);

        h.down(110., 92., 2)?;
        h.up(110., 92.)?;
        h.press("z->z")?;
        h.press("enter")?;
        assert_eq!(state(&mut h).1, launch);
        h.click(350., 100.)?;
        assert!(
            h.cx.update(|cx| h.window.read_with(cx, |d, _| d.picker.is_none()))
                .unwrap()
        );

        h.down(110., 92., 2)?;
        h.up(110., 92.)?;
        for key in ["s->s", "p->p", "e->e", "c->c", "enter"] {
            h.press(key)?;
        }
        assert_eq!(last_kind(&mut h), "Spectrum");
        let added = state(&mut h).1;
        let pair = added.layout(area, 4.);
        assert_eq!(pair.len(), 2);
        assert!(pair.iter().all(|(id, _)| added.floating(*id)));
        assert_eq!((pair[1].1.x, pair[1].1.y), (area.x, area.y));
        let (i, r) = pair[0];
        down(&mut h, 56. + r.x + r.w / 2., 4. + r.y + r.h / 2.)?;
        h.move_to(56. + pair[1].1.x + 40., 4. + pair[1].1.y + 40., true)?;
        let (ghost, landing) =
            h.cx.update(|cx| {
                h.window.read_with(cx, |d, _| {
                    let drag = d.drag.as_ref().unwrap();
                    (drag.preview.unwrap(), drag.hint.unwrap())
                })
            })
            .unwrap();
        assert!(ghost.intersects(pair[1].1));
        assert!(!landing.intersects(pair[1].1));
        h.press("escape")?;
        h.up(200., 100.)?;
        assert_eq!(state(&mut h).1.floating_frame(i), Some(r));
        down(&mut h, 56. + r.x + r.w / 2., 4. + r.y + r.h / 2.)?;
        h.move_to(190., 140., true)?;
        h.up(190., 140.)?;
        let landed = state(&mut h).1.layout(area, 4.);
        assert_eq!(landed[1], pair[1]);
        assert!(!landed[0].1.intersects(landed[1].1));

        // Move across complete barriers with the pointer still held.
        let start = Rect {
            x: 60.,
            y: 55.,
            w: 200.,
            h: 150.,
        };
        let blocker = pair[1].0;
        for (wall, across, end) in [
            (
                Rect {
                    x: 480.,
                    w: 140.,
                    ..area
                },
                [550., 130.],
                [890., 130.],
            ),
            (
                Rect {
                    y: 280.,
                    h: 140.,
                    ..area
                },
                [160., 350.],
                [160., 555.],
            ),
        ] {
            h.window.update(&mut h.cx, |d, _, cx| {
                d.transition = None;
                d.current().float(i, start);
                d.current().float(blocker, wall);
                cx.notify();
            })?;
            h.draw()?;
            down(&mut h, 216., 134.)?;
            h.move_to(across[0] + 56., across[1] + 4., true)?;
            h.cx.update(|cx| {
                h.window.read_with(cx, |d, _| {
                    let drag = d.drag.as_ref().unwrap();
                    assert!(drag.preview.unwrap().intersects(wall));
                    assert!(!drag.hint.unwrap().intersects(wall));
                })
            })
            .unwrap();
            h.move_to(end[0] + 56., end[1] + 4., true)?;
            h.up(end[0] + 56., end[1] + 4.)?;
            let after = state(&mut h).1;
            assert_eq!(after.floating_frame(blocker), Some(wall));
            assert_eq!(
                after.floating_frame(i),
                Some(Rect {
                    x: end[0] - 100.,
                    y: end[1] - 75.,
                    ..start
                })
            );
        }
        placement(&mut h, i, blocker, undo, redo)?;
        println!(
            "Live workspace keys, picker, movement, cancellation, switching and scratchpad passed at {scale}x"
        );
    }
    Ok(())
}

fn placement(
    h: &mut Harness<Desktop>,
    id: Id,
    blocker: Id,
    undo: &'static str,
    redo: &'static str,
) -> Result<()> {
    let rect = |x, y, w, h| Rect { x, y, w, h };
    let start = rect(620., 350., 300., 225.);
    let slot = rect(0., 0., 336., 252.);
    let right = rect(340., 0., 358., 252.);
    let below = rect(0., 256., 336., 340.);
    let lower = h.window.update(&mut h.cx, |s, _, cx| {
        let lower = s.create(parts::SPECTRUM, cx);
        s.transition = None;
        s.current().float(blocker, right);
        s.current().float(lower, below);
        s.current().float(id, start);
        cx.notify();
        lower
    })?;
    h.draw()?;
    let frame = |h: &mut Harness<Desktop>| {
        h.cx.update(|cx| {
            h.window
                .read_with(cx, |d, _| d.space().floating_frame(id).unwrap())
        })
        .unwrap()
    };
    let preview = |h: &mut Harness<Desktop>| {
        h.cx.update(|cx| {
            h.window.read_with(cx, |d, _| {
                let drag = d.drag.as_ref().unwrap();
                (drag.preview, drag.hint, drag.guides)
            })
        })
        .unwrap()
    };

    // Changing the window settings during a drag takes effect on the next press.
    h.window
        .update(&mut h.cx, |s, _, _| s.snap.alignment_reach = 8.)?;
    h.down(826., 359., 1)?;
    h.window
        .update(&mut h.cx, |s, _, _| s.snap = SnapSettings::default())?;
    h.move_to(553., 359., true)?;
    assert_eq!(preview(h).2[0].unwrap().x, 340.);
    h.press("escape")?;
    h.up(553., 359.)?;

    // The top grip and exposed left edge should align to the same vertical.
    h.down(826., 359., 1)?;
    h.move_to(548., 359., true)?;

    let (moving, _, guides) = preview(h);
    assert_eq!(moving.unwrap().x, 340.);
    assert_eq!(guides[0].unwrap().x, 340.);
    h.move_to(553., 359., true)?;
    assert!((preview(h).0.unwrap().x - 346.).abs() < 0.001);
    h.press("escape")?;
    h.up(553., 359.)?;
    h.down(676., 448., 1)?;
    h.move_to(398., 448., true)?;
    assert_eq!(frame(h), rect(340., 350., 580., 225.));
    assert_eq!(preview(h).2[0].unwrap().x, 340.);
    h.up(398., 448.)?;
    h.press(undo)?;
    assert_eq!(frame(h), start);

    // Pass through the same center at high speed. Release before the timer
    // matures must not accept a fit that was never displayed.
    h.down(826., 359., 1)?;
    h.move_to(460., 27., true)?;
    h.cx.advance_clock(Duration::from_millis(16));
    h.move_to(238., 27., true)?;
    assert_ne!(preview(h).1, Some(slot));
    h.up(238., 27.)?;
    assert_ne!(frame(h), slot);
    h.cx.advance_clock(Duration::from_millis(150));
    assert_ne!(frame(h), slot);
    h.press(undo)?;
    assert_eq!(frame(h), start);

    // An offset grip still fits by the center of the frame. Preview leaves
    // the model alone until release and a single undo restores the old size.
    h.down(826., 359., 1)?;
    h.move_to(238., 27., true)?;

    assert_eq!(preview(h).1, Some(slot));
    assert_eq!(frame(h), start);
    h.up(238., 27.)?;
    assert_eq!(frame(h), slot);
    h.press(undo)?;
    assert_eq!(frame(h), start);
    h.press(redo)?;
    assert_eq!(frame(h), slot);
    h.press(undo)?;
    h.down(826., 359., 1)?;
    h.move_to(238., 27., true)?;
    assert_eq!(preview(h).1, Some(slot));
    h.event(PlatformInput::ModifiersChanged(
        gpui::ModifiersChangedEvent {
            modifiers: Modifiers {
                control: true,
                ..Default::default()
            },
            ..Default::default()
        },
    ))?;
    assert_eq!(preview(h).1, None);
    h.event(PlatformInput::MouseUp(gpui::MouseUpEvent {
        button: MouseButton::Left,
        position: point(px(238.), px(27.)),
        modifiers: Modifiers {
            control: true,
            ..Default::default()
        },
        ..Default::default()
    }))?;
    let precise = frame(h);
    assert!((precise.x - 32.).abs() < 0.001 && (precise.y - 18.).abs() < 0.001);
    assert_eq!((precise.w, precise.h), (start.w, start.h));
    h.press(redo)?;
    assert_eq!(frame(h), precise);

    // Start with an aligned pair inset from the top edge.
    h.window.update(&mut h.cx, |s, _, cx| {
        s.transition = None;
        s.current().float(blocker, rect(0., 40., 220., 180.));
        s.current().float(lower, rect(224., 40., 220., 180.));
        s.current().float(id, start);
        cx.notify();
    })?;
    h.draw()?;
    // A plain gutter drag between two floating regions is a single edit.
    h.down(278., 140., 1)?;
    h.move_to(319., 142., true)?;
    h.up(319., 142.)?;
    let pair = |h: &mut Harness<Desktop>| {
        h.cx.update(|cx| {
            h.window.read_with(cx, |d, _| {
                [blocker, lower].map(|key| d.space().floating_frame(key).unwrap())
            })
        })
        .unwrap()
    };
    assert_eq!(
        pair(h),
        [rect(0., 40., 261., 180.), rect(265., 40., 179., 180.)]
    );
    h.press(undo)?;
    assert_eq!(
        pair(h),
        [rect(0., 40., 220., 180.), rect(224., 40., 220., 180.)]
    );
    // Neither passing the center nor pausing extends an interior row.
    h.down(826., 359., 1)?;
    h.move_to(660., 55., true)?;
    assert_eq!(preview(h).1, None);
    h.cx.advance_clock(Duration::from_millis(200));
    h.draw()?;
    assert_eq!(preview(h).1, None);
    h.press("escape")?;
    h.up(660., 55.)?;

    // Along the top edge the same pair offers a proportional continuation.
    h.window.update(&mut h.cx, |s, _, cx| {
        s.transition = None;
        s.current().float(blocker, rect(0., 0., 220., 180.));
        s.current().float(lower, rect(224., 0., 220., 180.));
        s.current().focus(id);
        cx.notify();
    })?;
    h.draw()?;
    let continuation = rect(448., 0., 240., 180.);
    h.down(826., 359., 1)?;
    h.move_to(624., 27., true)?;
    assert_eq!(preview(h).1, Some(continuation));
    assert_eq!(frame(h), start);
    h.up(624., 27.)?;
    assert_eq!(frame(h), continuation);
    h.press(undo)?;
    assert_eq!(frame(h), start);

    // The same gap offers either height, even when the dragged frame's
    // center is close enough to snap to the shorter panel immediately.
    h.window.update(&mut h.cx, |s, _, cx| {
        s.transition = None;
        let width = s.bounds().w;
        s.current().float(blocker, rect(0., 0., 300., 180.));
        s.current().float(lower, rect(578., 0., width - 578., 300.));
        s.current().focus(id);
        cx.notify();
    })?;
    h.draw()?;
    h.down(826., 359., 1)?;
    // The shorter fit stretches from 240 to 270 px to close the row.
    let short = rect(304., 0., 270., 180.);
    let tall = rect(304., 0., 270., 300.);
    h.move_to(455., 14., true)?;
    h.cx.advance_clock(Duration::from_millis(200));
    h.draw()?;
    assert_eq!(preview(h).1, Some(short));
    for (x, expected) in [
        (520., tall),
        (494., tall),
        (445., short),
        (535., tall),
        (455., short),
    ] {
        h.move_to(x, 14., true)?;
        h.draw()?;
        assert_eq!(preview(h).1, Some(expected));
    }
    h.up(455., 14.)?;
    assert_eq!(frame(h), short);
    h.press(undo)?;
    assert_eq!(frame(h), start);

    // One corner starts either axis. Moving around the corner must change
    // the pending target, and release must use exactly the visible outline.
    h.window.update(&mut h.cx, |s, _, cx| {
        s.transition = None;
        s.current().remove(lower);
        s.views.remove(&lower);
        s.current().float(blocker, rect(0., 0., 260., 180.));
        s.current().focus(id);
        cx.notify();
    })?;
    h.draw()?;
    h.down(826., 359., 1)?;
    // Moving continuously over a single candidate must not count as a pause.
    for x in [572., 552., 532., 512.] {
        h.move_to(x, 38., true)?;
        h.cx.advance_clock(Duration::from_millis(50));
        h.draw()?;
        assert_eq!(preview(h).1, None);
    }
    h.move_to(522., 38., true)?;
    assert_eq!(preview(h).1, None);
    h.cx.advance_clock(Duration::from_millis(200));
    h.draw()?;
    assert_eq!(preview(h).1, Some(rect(264., 0., 240., 180.)));
    h.move_to(193., 261., true)?;
    h.cx.advance_clock(Duration::from_millis(200));
    h.draw()?;
    let column = rect(0., 184., 260., 195.);
    assert_eq!(preview(h).1, Some(column));
    assert_eq!(frame(h), start);
    h.up(193., 261.)?;
    assert_eq!(frame(h), column);
    h.press(undo)?;
    assert_eq!(frame(h), start);

    // The same corner can offer an immediate fit with a zero hover delay.
    h.window.update(&mut h.cx, |s, _, _| {
        s.transition = None;
        s.snap.hover_delay = Duration::ZERO;
    })?;
    h.draw()?;
    h.down(826., 359., 1)?;
    h.move_to(522., 38., true)?;
    assert_eq!(preview(h).1, Some(rect(264., 0., 240., 180.)));
    h.press("escape")?;
    h.up(522., 38.)?;

    // A one-pixel reversal between the two corner proposals must neither
    // restart the timer nor change the destination on release.
    h.window.update(&mut h.cx, |s, _, cx| {
        s.snap = SnapSettings::default();
        s.current().float(blocker, rect(0., 0., 240., 160.));
        s.current().float(id, rect(620., 350., 200., 150.));
        cx.notify();
    })?;
    h.draw()?;
    h.down(776., 359., 1)?;
    // Derive the stage origin from the press. At fractional display
    // scales the rail can round by enough to start on the other side.
    let [sx, sy] = h
        .window
        .update(&mut h.cx, |s, _, _| s.drag.as_ref().unwrap().start)?;
    let (x, y) = (776. - sx + 262., 359. - sy + 185.);
    h.move_to(x, y, true)?;
    h.cx.advance_clock(Duration::from_millis(80));
    h.move_to(x + 1., y, true)?;
    h.cx.advance_clock(Duration::from_millis(50));
    h.draw()?;
    let below = rect(0., 164., 240., 180.);
    assert_eq!(preview(h).1, Some(below));
    h.up(x + 1., y)?;
    assert_eq!(frame(h), below);
    Ok(())
}
