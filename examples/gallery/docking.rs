use anyhow::{Result, ensure};
use gpui::{App, EmptyView, Entity, Window, prelude::*, px};
use gpui_base::dock::DockArea;
use lightforest_ui::region::{DockLayout, Policy, Tabs, View, region, workspace_with_policies};

use super::headless::Harness;

type Rules = Policy<&'static str>;

fn dock(w: &mut Window, cx: &mut App, target: Rules, source: Rules) -> Entity<DockArea> {
    let mut view = |name| View::new(name, cx.new(|_| EmptyView), cx);
    let left = view("Graph");
    let right = view("Inspector");
    let extra = view("Tools");
    let layout = DockLayout::h_split()
        .child(region(left.clone()), None)
        .child(
            DockLayout::tabs().panel(right.clone()).panel(extra.clone()),
            Some(px(300.)),
        );
    let controls = Policy::new("controls", Tabs::Horizontal).movable(true);
    workspace_with_policies(
        layout,
        [(left, target), (right, controls), (extra, source)],
        w,
        cx,
    )
}

pub fn check(scale: f32) -> Result<()> {
    // Start each drag inside the label, clear of the shared tab boundary.
    const INSPECTOR: f32 = 568.;
    const TOOLS: f32 = 649.;
    let main = Policy::new("main", Tabs::Horizontal).movable(true);
    let build =
        |target, source| Harness::new(800., 400., scale, move |w, cx| dock(w, cx, target, source));
    let mut stage = build(main, main)?;
    let layout = |s: &mut Harness<DockArea>| {
        s.cx.update(|cx| s.window.read_with(cx, |d, cx| d.dump(cx).center))
    };
    let drag = |s: &mut Harness<DockArea>, from: f32, x: f32, y: f32| -> Result<()> {
        s.down(from, 17., 1)?;
        s.move_to(from - 25., 17., true)?;
        s.move_to(x, y, true)?;
        s.move_to(x - 1., y, true)?;
        s.up(x - 1., y)
    };
    let before = layout(&mut stage)?;
    for (x, y) in [(40., 17.), (240., 17.), (240., 170.)] {
        drag(&mut stage, INSPECTOR, x, y)?;
        ensure!(
            layout(&mut stage)? == before,
            "incompatible merge at ({x}, {y})"
        );
    }
    drag(&mut stage, TOOLS, 40., 17.)?;
    let after = layout(&mut stage)?;
    ensure!(
        after.children[0].children.len() == 2 && after.children[1].children.len() == 1,
        "compatible tab did not dock: {after:?}"
    );
    // The slot before Tools is already occupied by Inspector. Only
    // dropping beyond its midpoint should reverse the two tabs.
    let controls = Policy::new("controls", Tabs::Horizontal).movable(true);
    let mut reorder = build(controls, controls)?;
    for (x, first) in [(634., "Inspector"), (674., "Tools")] {
        drag(&mut reorder, INSPECTOR, x, 17.)?;
        let state = layout(&mut reorder)?;
        ensure!(
            state.children[1].children[0].panel_name == first,
            "unexpected tab order at {x}: {state:?}"
        );
    }

    let mut locked = build(main, Policy::new("main", Tabs::Horizontal))?;
    let before = layout(&mut locked)?;
    for x in [240., 12.] {
        drag(&mut locked, TOOLS, x, 170.)?;
        ensure!(layout(&mut locked)? == before, "locked source moved");
    }

    let mut single = build(
        Policy {
            accepts_tabs: false,
            ..main
        },
        main,
    )?;
    let before = layout(&mut single)?;
    drag(&mut single, TOOLS, 240., 170.)?;
    ensure!(
        layout(&mut single)? == before,
        "closed group accepted a merge"
    );
    drag(&mut single, TOOLS, 12., 170.)?;
    ensure!(
        layout(&mut single)? != before,
        "closed group blocked a separate split"
    );
    Ok(())
}
