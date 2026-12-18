use super::{Browser, Harness, Result};
use anyhow::ensure;
use gpui::{
    ExternalPaths, FileDropEvent as Drop, PlatformInput as Input, ScrollDelta, ScrollEvent, point,
    px,
};
use lightforest_ui::timeline::Sequence;

type TestWindow = Harness<Browser>;

fn project(h: &mut TestWindow) -> Result<Sequence> {
    h.cx.update(|cx| {
        h.window
            .read_with(cx, |b, cx| b.current(cx).read(cx).timeline_snapshot().0)
    })
}
fn window(h: &mut TestWindow) -> Result<std::ops::Range<u32>> {
    h.cx.update(|cx| {
        h.window
            .read_with(cx, |b, cx| b.current(cx).read(cx).timeline_snapshot().1)
    })
}
fn first(h: &mut TestWindow) -> Result<(usize, u32, u32)> {
    let take = *project(h)?.get(1).unwrap();
    Ok((take.track, take.clip.start(), take.clip.end()))
}

pub fn check(h: &mut TestWindow) -> Result<()> {
    tools(h)?;
    edits(h)?;
    placement(h)?;
    navigation(h)
}

fn tools(h: &mut TestWindow) -> Result<()> {
    let view = h.cx.capture_screenshot(h.window.into())?;
    let pixel = |x, y| view.get_pixel(view.width() * x / 1100u32, view.height() * y / 720u32);
    // Check an unlettered area of the caption and the tinted audio body.
    ensure!(
        pixel(615u32, 199u32)[0] > 215 && pixel(615, 222)[0] < 200,
        "clip caption and source contrast"
    );
    let choose = |h: &mut Harness<Browser>, y| -> Result<()> {
        h.click(430., 459.)?;
        h.click(432., y)
    };
    let drag = |h: &mut Harness<Browser>, x, y, end| -> Result<()> {
        h.down(x, y, 1)?;
        h.move_to(end, y, true)?;
        h.up(end, y)
    };
    choose(h, 516.)?;
    drag(h, 758., 353., 817.)?;
    ensure!(
        project(h)?.transitions().count() == 1,
        "range created a transition without a command"
    );
    h.click(820., 492.)?;
    let edited = project(h)?;
    ensure!(
        edited
            .transitions()
            .any(|(l, _)| l.left == 8 && l.right == 9 && l.before == 8),
        "limited crossfade"
    );
    h.click(860., 492.)?;
    ensure!(project(h)?.transitions().count() == 1, "remove crossfade");
    h.press("escape")?;
    choose(h, 543.)?;
    drag(h, 657., 339., 675.)?;
    let rolled = project(h)?;
    ensure!(
        rolled.get(4).unwrap().clip.end() == 47 && rolled.get(8).unwrap().clip.start() == 47,
        "roll shared edge"
    );
    h.press("cmd-z")?;
    choose(h, 570.)?;
    drag(h, 627., 204., 645.)?;
    ensure!(
        project(h)?.get(2).unwrap().clip.start() == 48,
        "ripple the next clip"
    );
    h.press("cmd-z")?;
    choose(h, 597.)?;
    drag(h, 721., 339., 739.)?;
    let slid = project(h)?;
    ensure!(
        slid.get(4).unwrap().clip.end() == 47
            && slid.get(8).unwrap().clip.start() == 47
            && slid.get(9).unwrap().clip.start() == 84,
        "slide middle clip"
    );
    h.press("cmd-z")?;
    h.press("escape")?;
    Ok(())
}
fn edits(h: &mut TestWindow) -> Result<()> {
    // A fast drag can skip right past the cut. Contact is stable through release.
    h.down(627., 224., 1)?;
    h.move_to(661., 224., true)?;
    h.move_to(677., 224., true)?;
    ensure!(first(h)? == (0, 5, 43), "edge overshot the cut");
    h.up(677., 224.)?;
    ensure!(first(h)? == (0, 5, 43), "trim release");
    h.press("cmd-z")?;
    ensure!(first(h)? == (0, 5, 34), "undo complete drag");
    h.press("cmd-shift-z")?;
    ensure!(first(h)? == (0, 5, 43), "redo trim");
    h.press("cmd-z")?;
    h.down(572., 246., 1)?;
    h.move_to(574., 246., true)?;
    ensure!(first(h)? == (0, 5, 34), "pointer jitter moved clip");
    h.move_to(572., 255., true)?;
    ensure!(
        first(h)? == (1, 5, 34),
        "row boundary did not follow pointer"
    );
    h.press("escape")?;
    h.up(572., 255.)?;
    h.move_to(572., 214., false)?;
    h.event(Input::MouseDown(gpui::MouseDownEvent {
        position: point(px(572.), px(214.)),
        button: gpui::MouseButton::Left,
        modifiers: gpui::Modifiers {
            alt: true,
            ..Default::default()
        },
        click_count: 1,
        ..Default::default()
    }))?;
    h.move_to(590., 214., true)?;
    h.up(590., 214.)?;
    ensure!(
        first(h)? == (0, 5, 34) && project(h)?.get(1).unwrap().clip.source().unwrap().offset == 13,
        "slip changed operation after releasing Option"
    );
    h.press("cmd-z")?;
    h.down(572., 214., 1)?;
    h.move_to(605., 214., true)?;
    ensure!(first(h)? == (0, 14, 43), "right boundary snap");
    h.move_to(643., 214., true)?;
    h.up(643., 214.)?;
    ensure!(
        first(h)? == (0, 25, 54) && project(h)?.get(2).unwrap().clip.start() == 43,
        "default overlap must preserve both clips"
    );
    h.press("cmd-z")?;
    h.down(572., 214., 1)?;
    h.move_to(590., 214., true)?;
    ensure!(first(h)? == (0, 10, 39), "move preview");
    h.press("escape")?;
    h.up(590., 214.)?;
    ensure!(first(h)? == (0, 5, 34), "cancel move");
    h.down(528., 214., 1)?;
    h.move_to(546., 214., true)?;
    h.up(546., 214.)?;
    ensure!(first(h)? == (0, 10, 34), "trim left edge");
    Ok(())
}
fn placement(h: &mut TestWindow) -> Result<()> {
    h.click(465., 494.)?;
    h.down(573., 214., 1)?;
    h.move_to(573., 268., true)?;
    h.up(573., 268.)?;
    ensure!(first(h)? == (0, 10, 34), "protect destination");
    h.click(590., 494.)?;
    h.down(573., 214., 1)?;
    h.move_to(573., 268., true)?;
    h.up(573., 268.)?;
    ensure!(first(h)? == (1, 10, 34), "move into another row");
    h.move_to(695., 214., false)?;
    h.event(gpui::PlatformInput::MouseDown(gpui::MouseDownEvent {
        position: gpui::point(gpui::px(695.), gpui::px(214.)),
        button: gpui::MouseButton::Left,
        modifiers: gpui::Modifiers {
            platform: true,
            ..Default::default()
        },
        click_count: 1,
        ..Default::default()
    }))?;
    h.up(695., 214.)?;
    h.down(695., 214., 1)?;
    h.move_to(713., 214., true)?;
    h.up(713., 214.)?;
    ensure!(
        first(h)?.1 == 15 && project(h)?.get(2).unwrap().clip.start() == 48,
        "group move"
    );
    Ok(())
}
fn navigation(h: &mut TestWindow) -> Result<()> {
    // Stay clear of a half-tick tie when the dock rounds its
    // physical pixel bounds at fractional display scales.
    h.move_to(728., 169., false)?;
    h.event(Input::Scroll(ScrollEvent {
        position: point(px(728.), px(169.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(100.))),
        ..Default::default()
    }))?;
    ensure!(window(h)? == (24..97), "zoomed time window");
    let original = project(h)?;
    h.down(570., 268., 1)?;
    h.move_to(985., 268., true)?;
    for _ in 0..6 {
        h.cx.update_window(h.window.into(), |_, w, cx| w.simulate_next_frame(cx))?;
        h.draw()?;
    }
    ensure!(
        window(h)?.start > 24,
        "held drag should pan beyond the right edge"
    );
    h.move_to(985., 268., false)?;
    ensure!(
        project(h)? == original,
        "lost capture must cancel the group edit"
    );
    h.click(423., 169.)?;
    ensure!(window(h)? == (0..120), "fit the sequence");
    h.move_to(728., 169., false)?;
    h.event(Input::Scroll(ScrollEvent {
        position: point(px(728.), px(169.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(100.))),
        ..Default::default()
    }))?;
    let position = point(px(728.), px(268.));
    let paths = ExternalPaths(
        [std::path::PathBuf::from("sample.wav")]
            .into_iter()
            .collect(),
    );
    h.event(Input::FileDrop(Drop::Entered { position, paths }))?;
    h.event(Input::FileDrop(Drop::Pending { position }))?;
    h.event(Input::FileDrop(Drop::Submit { position }))?;
    ensure!(
        project(h)?
            .get(10)
            .is_some_and(|t| t.track == 1 && t.clip.start() == 61),
        "drop at anchor"
    );
    Ok(())
}
