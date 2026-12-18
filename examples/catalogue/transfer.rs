use super::headless::Harness;
use anyhow::{Result, ensure};
use gpui::{Context, Render, ScrollHandle};
use lightforest_ui::{prelude::*, timeline::TimeWindow};
use std::time::Duration;

#[derive(Default)]
struct Host {
    scroll: ScrollHandle,
    clicks: usize,
    drops: Vec<(u64, u32)>,
}
impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let target = TimeWindow::new(100, 20..80)
            .drop_target(move |id: &u64, frame, cx| {
                let _ = owner.update(cx, |s, cx| {
                    s.drops.push((*id, frame));
                    cx.notify();
                });
            })
            .accepts(|&id, at| id != 0 && at.local().y < px(80.))
            .auto_scroll(&self.scroll);
        let list = div()
            .id("list")
            .w_full()
            .h(px(80.))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(div().w_full().h(px(500.)).flex_none());
        let item = |id| div().id(id).w(px(100.)).h(px(30.));
        let file = item("file").on_click(cx.listener(|s, _, _, _| s.clicks += 1));
        row()
            .size_full()
            .child(
                column()
                    .child(DragSource::new(11u64, "Dawn").attach(file))
                    .child(DragSource::new(0u64, "Locked").attach(item("locked")))
                    .child(DragSource::new("not an ID", "Label").attach(item("type"))),
            )
            .child(target.attach(div().w(px(200.)).h(px(100.)).bg(rgb(0x121212)).child(list)))
    }
}

pub fn check(scale: f32) -> Result<()> {
    let mut h = Harness::new(300., 100., scale, |_, cx| cx.new(|_| Host::default()))?;
    let start = |h: &mut Harness<Host>, y| {
        h.down(23., y, 1)?;
        h.move_to(35., y, true)?;
        h.move_to(150., 20., true)
    };
    let state = |h: &mut Harness<Host>| {
        h.cx.update(|cx| {
            h.window.read_with(cx, |s, cx| {
                (s.clicks, s.drops.clone(), cx.has_active_drag())
            })
        })
    };
    h.click(20., 12.)?;
    start(&mut h, 12.)?;
    ensure!(
        state(&mut h)? == (1, vec![], true),
        "hover must not deliver"
    );
    let lit = |h: &mut Harness<Host>| -> Result<bool> {
        let shot = h.cx.capture_screenshot(h.window.into())?;
        let x = (150. * scale) as u32;
        Ok((x - 1..=x + 1).any(|i| shot.get_pixel(i, (8. * scale) as u32)[0] > 180))
    };
    ensure!(lit(&mut h)?, "expected insertion line {scale}");
    h.press("escape")?;
    ensure!(
        state(&mut h)? == (1, vec![], false) && !lit(&mut h)?,
        "cancel clears preview"
    );
    h.up(150., 20.)?;
    for y in [43., 73.] {
        start(&mut h, y)?;
        ensure!(!lit(&mut h)?, "rejected payload highlighted");
        h.up(150., 20.)?;
    }
    start(&mut h, 12.)?;
    h.move_to(150., 90., true)?;
    h.up(150., 90.)?;
    start(&mut h, 12.)?;
    h.move_to(31., 18., true)?;
    h.up(31., 18.)?;
    ensure!(
        state(&mut h)? == (1, vec![], false),
        "rejected or outside drop"
    );
    start(&mut h, 12.)?;
    h.move_to(250., 33., true)?;
    h.up(250., 33.)?;
    ensure!(
        state(&mut h)? == (1, vec![(11, 65)], false),
        "drop once at release position"
    );
    let step = |h: &mut Harness<Host>| -> Result<_> {
        h.cx.advance_clock(Duration::from_millis(16));
        h.cx.update(|cx| {
            h.window.update(cx, |s, w, cx| {
                w.simulate_next_frame(cx);
                s.scroll.offset().y
            })
        })
    };
    start(&mut h, 12.)?;
    h.move_to(150., 79., true)?;
    let scrolled = step(&mut h)?;
    ensure!(
        scrolled < px(-4.),
        "hover should scroll at the lower edge, got {scrolled:?}"
    );
    h.draw()?;
    h.press("escape")?;
    ensure!(step(&mut h)? == scrolled, "scroll after cancellation");
    h.up(150., 79.)?;
    across_regions(scale)
}

fn across_regions(scale: f32) -> Result<()> {
    let mut panes = Vec::new();
    let mut h = Harness::new(644., 174., scale, |w, cx| {
        let [a, b] = ["left", "right"].map(|key| {
            let content = cx.new(|_| Host::default());
            panes.push(content.clone());
            region(View::keyed(key, "Preview", content, cx))
        });
        workspace(DockLayout::h_split().child(a, None).child(b, None), w, cx)
    })?;
    h.down(25., 55., 1)?;
    h.move_to(40., 55., true)?;
    h.move_to(500., 74., true)?;
    h.up(500., 74.)?;
    h.cx.update(|cx| {
        ensure!(
            panes[0].read(cx).drops.is_empty(),
            "source received the drop"
        );
        ensure!(
            matches!(panes[1].read(cx).drops.as_slice(), [(11, _)]),
            "destination missed the drop"
        );
        Ok(())
    })
}
