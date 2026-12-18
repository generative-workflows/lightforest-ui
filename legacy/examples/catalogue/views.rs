//! Layout snapshots address live Views by key, even when tab labels collide.
use super::headless::Harness;
use anyhow::Result;
use gpui::Context;
use lightforest_ui::{
    prelude::*,
    region::{LayoutError, restore_layout},
};

struct Counter(usize);
impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("counter")
            .size_full()
            .child(self.0.to_string())
            .on_click(cx.listener(|s, _, _, cx| {
                s.0 += 1;
                cx.notify()
            }))
    }
}

struct Pair {
    area: Entity<DockArea>,
    views: [Entity<View>; 2],
    counts: [Entity<Counter>; 2],
}

impl Render for Pair {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.area.clone()
    }
}

pub fn check() -> Result<()> {
    let mut h = Harness::new(320., 200., 1., |w, cx| {
        let counts = [0, 1].map(|_| cx.new(|_| Counter(0)));
        let views =
            [0, 1].map(|i| View::keyed(format!("clip-{i}"), "Preview", counts[i].clone(), cx));
        let area = workspace(region(views[0].clone()).panel(views[1].clone()), w, cx);
        cx.new(|_| Pair {
            area,
            views,
            counts,
        })
    })?;
    let tabs = |h: &mut Harness<Pair>| -> Result<_> {
        let pixels = h.cx.capture_screenshot(h.window.into())?;
        Ok(image::imageops::crop_imm(&pixels, 0, 0, 320, 32).to_image())
    };
    let before = tabs(&mut h)?;
    h.cx.update(|cx| {
        h.window.update(cx, |s, _, cx| {
            s.views[1].update(cx, |v, cx| v.set_title("Other", cx))
        })
    })?;
    h.draw()?;
    assert_ne!(tabs(&mut h)?, before, "inactive title must repaint");
    h.cx.update(|cx| {
        h.window.update(cx, |s, _, cx| {
            s.views[1].update(cx, |v, cx| v.set_title("Preview", cx))
        })
    })?;
    h.draw()?;
    assert_eq!(tabs(&mut h)?, before);
    h.click(110., 16.)?;
    h.click(50., 94.)?;
    h.cx.update(|cx| {
        h.window.update(cx, |s, w, cx| {
            let legacy = View::new("Original", s.counts[0].clone(), cx);
            legacy.update(cx, |v, cx| v.set_title("New", cx));
            assert_eq!(legacy.read(cx).key(), "Original");
            let [a, b] = &s.views;
            assert_eq!(s.counts[1].read(cx).0, 1);
            let mut saved = s.area.read(cx).dump(cx);
            assert_eq!(saved.center.children[0].children[0].panel_name, "clip-0");
            assert_eq!(saved.center.children[0].children[1].panel_name, "clip-1");
            b.update(cx, |v, cx| v.set_title("Final", cx));
            s.area.update(cx, |d, cx| {
                d.set_center(region(b.clone()).panel(a.clone()), w, cx)
            });
            let ordered = [b.clone(), a.clone()];
            let duplicate = View::keyed("clip-0", "Different", s.counts[0].clone(), cx);
            assert_eq!(
                restore_layout(&saved, &[a.clone(), duplicate], &s.area, w, cx),
                Err(LayoutError::ViewMismatch)
            );
            saved.center.children[0].children[1].panel_name = "clip-0".into();
            assert_eq!(
                restore_layout(&saved, &ordered, &s.area, w, cx),
                Err(LayoutError::ViewMismatch)
            );
            assert_eq!(
                s.area.read(cx).dump(cx).center.children[0].children[0].panel_name,
                "clip-1"
            );
            saved.center.children[0].children[1].panel_name = "clip-1".into();
            restore_layout(&saved, &ordered, &s.area, w, cx).unwrap();
            assert_eq!(b.read(cx).title(), "Final");
            assert_eq!(
                s.area.read(cx).dump(cx).center.children[0].children[1].panel_name,
                "clip-1"
            );
        })
    })?;
    h.draw()?;
    h.click(50., 94.)?;
    h.click(25., 16.)?;
    h.click(50., 94.)?;
    h.cx.update(|cx| {
        h.window.read_with(cx, |s, cx| {
            assert_eq!(s.counts[0].read(cx).0, 1);
            assert_eq!(s.counts[1].read(cx).0, 2);
        })
    })?;
    Ok(())
}
