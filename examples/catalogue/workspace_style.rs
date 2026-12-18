//! A narrow, standalone frame exercises the kit without either application.
use super::headless::Harness;
use anyhow::{Result, ensure};
use gpui::{
    Context, Empty, Entity, PlatformInput, ScrollDelta, ScrollEvent, Window, point, prelude::*, px,
};
use lightforest_ui::{
    forms::InputState,
    navigation::{Entry, Tree},
    region::{Policy, Tabs},
    theme::{TextStyle, Theme, column},
};

struct Sample {
    input: Entity<InputState>,
    files: Tree<u8>,
    active: usize,
}
impl Render for Sample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::app(cx);
        let tabs = t.region_tab_row("strip").children(
            ["Lead", "Bass", "Drums", "Percussion", "Last"]
                .into_iter()
                .enumerate()
                .map(|(i, name)| {
                    t.region_tab(i, i == self.active, t.text(TextStyle::RegionTab, name))
                        .on_click(cx.listener(move |s, _, _, cx| {
                            s.active = i;
                            cx.notify()
                        }))
                }),
        );
        t.surface()
            .child(t.navigation_search(&self.input, cx))
            .child(column().h(px(72.)).flex_none().child(self.files.render(
                "files",
                t,
                Some(1),
                |_, _| {},
            )))
            .child(column().flex_1().child(t.region_frame(
                &Policy::new("edit", Tabs::Horizontal),
                || tabs,
                Empty,
            )))
    }
}

pub fn check(scale: f32) -> Result<()> {
    let mut h = Harness::new(210., 200., scale, |w, cx| {
        let input = Theme::default().search_input("Search", w, cx);
        cx.new(|_| Sample {
            input,
            files: Tree::new(
                &[Entry::new(0, "Folder")
                    .branch(vec![Entry::new(1, "Kick"), Entry::new(2, "Snare")])],
                |_| true,
            )
            .compact(),
            active: 0,
        })
    })?;
    let t = Theme::default();
    let unit = |x: f32| (x * scale).round() as u32;
    let before = h.cx.capture_screenshot(h.window.into())?;
    let color = |x, y| {
        let [r, g, b, _] = before.get_pixel(x, y).0;
        u32::from_be_bytes([0, r, g, b])
    };
    let edge = unit(8.);
    ensure!(
        color(edge, unit(24.)) == t.border
            && color(edge + scale.ceil() as u32, unit(24.)) == t.field,
        "single border at {scale}x"
    );
    let selected = (unit(48.)..unit(120.))
        .filter(|&y| color(unit(180.), y) == t.navigation_active)
        .count();
    ensure!(
        selected == unit(24.) as usize,
        "compact tree selected {selected} pixels at {scale}x"
    );
    // The selection must remain visible even when hover replaces the fill.
    let mark = unit(1.);
    ensure!(
        color(mark, unit(84.)) == t.accent,
        "tree selection tick at {scale}x"
    );
    h.move_to(110., 84., false)?;
    let selected_hover = h.cx.capture_screenshot(h.window.into())?;
    ensure!(
        before.get_pixel(mark, unit(84.)) == selected_hover.get_pixel(mark, unit(84.))
            && before.get_pixel(unit(180.), unit(84.))
                != selected_hover.get_pixel(unit(180.), unit(84.)),
        "tree hover erased selection or missed its row at {scale}x"
    );
    h.move_to(96., 136., false)?;
    let hover = h.cx.capture_screenshot(h.window.into())?;
    // The active tab curves into the strip just to the left of Bass.
    for x in unit(53.)..unit(118.) {
        for y in unit(149.)..unit(152.) {
            ensure!(
                before.get_pixel(x, y) == hover.get_pixel(x, y),
                "hover covered tab edge at {x}, {y} at {scale}x"
            );
        }
    }
    h.event(PlatformInput::Scroll(ScrollEvent {
        position: point(px(110.), px(136.)),
        delta: ScrollDelta::Pixels(point(px(-500.), px(0.))),
        ..Default::default()
    }))?;
    h.click(182., 136.)?;
    ensure!(
        h.cx.update(|cx| h.window.read_with(cx, |s, _| s.active))? == 4,
        "last tab unreachable at {scale}x"
    );
    Ok(())
}
