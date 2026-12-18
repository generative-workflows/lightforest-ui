//! Exercise a host that previews rail and drawer changes and can roll them back.
use super::headless::Harness;
use anyhow::{Result, ensure};
use gpui::{Context, Empty, Window, prelude::*};
use lightforest_ui::{design::Sidebar, gesture::Phase, navigation::RailAction, theme::Theme};

struct Shell {
    sidebar: Sidebar,
    tabs: Vec<u8>,
    events: Vec<RailAction<u8>>,
    phases: Vec<Phase>,
}
impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::app(cx);
        let owner = cx.weak_entity();
        let rail = t.navigation(
            "nav",
            &self.tabs,
            None,
            |_| Empty,
            move |action, cx| {
                let _ = owner.update(cx, |s, cx| {
                    s.events.push(action);
                    if let RailAction::Reorder { key, index, .. } = action {
                        s.tabs.retain(|k| *k != key);
                        s.tabs.insert(index, key);
                    }
                    cx.notify();
                });
            },
        );
        let owner = cx.weak_entity();
        let navigation = t.navigation_region(
            "resize",
            self.sidebar,
            100.0..=250.,
            rail,
            || "Library",
            move |state, phase, cx| {
                let _ = owner.update(cx, |s, cx| {
                    s.phases.push(phase);
                    s.sidebar = state;
                    cx.notify()
                });
            },
        );
        t.application_frame(navigation, Empty)
    }
}

pub fn check() -> Result<()> {
    use Phase::{Begin, Cancel, Commit, Preview};
    use RailAction::{Reorder, Toggle};
    let initial = Sidebar {
        open: true,
        width: 160.,
    };
    let mut h = Harness::new(440., 340., 1., |_, cx| {
        cx.new(|_| Shell {
            sidebar: initial,
            tabs: vec![1, 2],
            events: vec![],
            phases: vec![],
        })
    })?;
    // The margin around the 34 px tile belongs to the 46 px rail button.
    h.click(7., 70.)?;
    for cancel in [true, false] {
        h.down(24., 70., 1)?;
        h.move_to(24., 106., true)?;
        if cancel {
            h.press("escape")?;
        }
        h.up(24., 106.)?;
    }
    h.cx.update(|cx| {
        h.window.read_with(cx, |s, _| -> Result<()> {
            let reorder = |index, phase| Reorder {
                key: 1,
                index,
                phase,
            };
            ensure!(
                s.events
                    == [
                        Toggle(1),
                        reorder(0, Begin),
                        reorder(1, Preview),
                        reorder(0, Cancel),
                        reorder(0, Begin),
                        reorder(1, Preview),
                        reorder(1, Commit)
                    ],
                "rail events {:?}",
                s.events
            );
            ensure!(s.tabs == [2, 1]);
            Ok(())
        })
    })??;
    h.down(214., 140., 1)?;
    h.move_to(246., 140., true)?;
    h.press("escape")?;
    h.up(246., 140.)?;
    h.cx.update(|cx| {
        h.window.read_with(cx, |s, _| -> Result<()> {
            ensure!(
                s.phases == [Begin, Preview, Cancel],
                "resize phases {:?}",
                s.phases
            );
            ensure!(s.sidebar == initial);
            Ok(())
        })
    })??;
    Ok(())
}
