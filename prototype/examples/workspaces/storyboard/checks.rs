use super::{
    edit::Edit,
    views::{stage, timing},
};
use crate::capture::headless::Harness;
use anyhow::Result;
use lightforest_ui::prelude::*;
use std::time::Duration;

impl Render for Edit {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ui = Theme::app(cx);
        let view = |id, body| div().id(id).w(px(600.)).h_full().child(body);
        row()
            .size_full()
            .child(view("stage", stage(ui, self, &cx.entity())))
            .child(view("timing", timing(ui, self, &cx.entity())))
    }
}

pub fn run() -> Result<()> {
    let mut h = Harness::new(1200., 600., 1., |_, cx| cx.new(|_| Edit::default()))?;
    let state = |h: &mut Harness<Edit>| {
        h.cx.update(|cx| {
            h.window
                .read_with(cx, |s, _| (s.selected, s.frame, s.total(), s.comparing))
        })
    };
    assert_eq!(state(&mut h)?, (2, 54, 192, false));
    h.click(60., 550.)?;
    assert_eq!(state(&mut h)?, (0, 0, 192, false));
    h.click(750., 550.)?;
    assert_eq!(state(&mut h)?, (1, 36, 192, false));
    h.down(554., 20., 1)?;
    assert!(state(&mut h)?.3);
    h.up(200., 200.)?;
    assert!(!state(&mut h)?.3);
    h.click(737., 458.)?;
    assert_eq!(state(&mut h)?.2, 193);
    h.click(1165., 458.)?;
    h.click(737., 458.)?;
    assert_eq!(state(&mut h)?.2, 193);
    assert_eq!(
        h.cx.update(|cx| h.window.read_with(cx, |s, _| s.holds[1..3].to_vec()))?,
        [20, 23]
    );
    h.click(900., 490.)?;
    assert_eq!(state(&mut h)?, (1, 97, 193, false));
    h.click(582., 20.)?;
    assert_eq!(state(&mut h)?, (2, 54, 192, false));
    h.click(231., 20.)?;
    h.cx.advance_clock(Duration::from_millis(500));
    h.draw()?;
    assert!(state(&mut h)?.1 > 54);
    h.cx.advance_clock(Duration::from_secs(8));
    h.draw()?;
    assert_eq!(state(&mut h)?, (2, 191, 192, false));
    Ok(())
}
