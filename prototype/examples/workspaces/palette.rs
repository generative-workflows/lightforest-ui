//! Region commands and miniature layouts. The host owns focus and selection.
use std::rc::Rc;

use gpui::{MouseButton, relative, rgba};
use lightforest_ui::{prelude::*, theme::glyph};

use super::{
    parts::NAMES,
    shortcuts::{Command, EditorMode},
};

#[derive(Clone, Copy, PartialEq)]
pub enum Palette {
    Spawn(bool),
    Help,
    Overview,
    Actions,
}

pub enum Choice {
    Spawn(usize, bool),
    Command(Command),
    Dismiss,
}

type Choose = Rc<dyn Fn(Choice, &mut App)>;
type Space = Vec<(&'static str, [f32; 4])>;

pub const ACTIONS: &[(Command, &str, &str)] = &[
    (Command::Spawn, "New region", "R"),
    (
        Command::Edit(EditorMode::Prompt),
        "Prompt region",
        if cfg!(target_os = "macos") {
            "⌘I"
        } else {
            "Ctrl I"
        },
    ),
    (Command::Edit(EditorMode::Rename), "Rename region", "F2"),
    (Command::Labels, "Cycle region labels", "L"),
    (
        Command::Duplicate,
        "Duplicate region",
        if cfg!(target_os = "macos") {
            "⌘D"
        } else {
            "Ctrl D"
        },
    ),
    (Command::Float, "Toggle floating", "V"),
    (Command::FillAvailable, "Fill Available Space", "Shift F"),
    (Command::Fullscreen, "Toggle fullscreen", "F"),
    (Command::Split, "Rotate split", "J"),
    (Command::SwapSplit, "Swap split sides", "Shift J"),
    (Command::Balance, "Balance splits", "B"),
    (Command::TileAll, "Tile all regions", "T"),
    (Command::FloatAll, "Float all regions", "Shift T"),
    (Command::Center, "Center floating region", "Ctrl C"),
    (Command::Pin, "Pin across workspaces", "Shift P"),
    (Command::Pseudo, "Toggle pseudotiling", "P"),
    (Command::ToScratch, "Move to scratchpad", "Shift S"),
    (Command::Overview, "Workspace overview", "Tab"),
    (Command::Help, "Shortcuts", "/"),
    (Command::Close, "Close region", "C"),
];

pub fn render(
    ui: Theme,
    palette: Palette,
    selected: usize,
    active: usize,
    spaces: [Space; 9],
    choose: impl Fn(Choice, &mut App) + 'static,
) -> Div {
    let choose: Choose = Rc::new(choose);
    let (title, width, body) = match palette {
        Palette::Spawn(floating) => ("New region", 10., launcher(ui, selected, floating, &choose)),
        Palette::Actions => ("Region actions", 9., actions(ui, selected, &choose)),
        Palette::Help => ("Shortcuts", 21., help(ui)),
        Palette::Overview => (
            "Workspaces",
            21.,
            overview(ui, spaces, selected, active, &choose),
        ),
    };
    let close = choose.clone();
    let heading = row()
        .flex_none()
        .pl(px(ui.gap * 2.))
        .h(px(ui.height + ui.gap))
        .border_b_1()
        .border_color(rgb(ui.line))
        .child(ui.title(title).flex_1())
        .child(
            ui.icon_button("dismiss", glyph("close").unwrap_or_default())
                .on_click(move |_, _, cx| close(Choice::Dismiss, cx)),
        );
    let panel = ui
        .menu_panel()
        .w(px(ui.height * width))
        .max_w_full()
        .max_h_full()
        .child(heading)
        .child(
            column()
                .id(title)
                .overflow_y_scroll()
                .child(body.flex_none()),
        );
    column()
        .absolute()
        .inset_0()
        .items_center()
        .justify_center()
        .p(px(ui.gap * 2.))
        .child(
            div()
                .absolute()
                .inset_0()
                .occlude()
                .bg(rgba(ui.canvas << 8 | 0xb0))
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    cx.stop_propagation();
                    choose(Choice::Dismiss, cx)
                }),
        )
        .child(panel)
}

fn launcher(ui: Theme, selected: usize, floating: bool, choose: &Choose) -> Div {
    let switch = choose.clone();
    let modes = ui.choices(
        "placement",
        ChoiceStyle::Segments,
        [(false, "Tiled"), (true, "Floating")],
        &floating,
        move |floating, cx| {
            switch(
                Choice::Command(if floating {
                    Command::SpawnFloat
                } else {
                    Command::Spawn
                }),
                cx,
            )
        },
    );
    column()
        .child(ui.control_input(modes).m(px(ui.gap * 2.)).w_auto())
        .children(NAMES.iter().enumerate().map(|(index, &name)| {
            let choose = choose.clone();
            ui.menu_action(index, true)
                .when(index == selected, |row| row.bg(rgb(ui.hover)))
                .child(label(name).flex_1())
                .when(index == selected, |row| row.child(ui.caption("Enter")))
                .on_click(move |_, _, cx| choose(Choice::Spawn(index, floating), cx))
        }))
}

fn actions(ui: Theme, selected: usize, choose: &Choose) -> Div {
    column().children(
        ACTIONS
            .iter()
            .enumerate()
            .map(|(index, &(command, name, key))| {
                let choose = choose.clone();
                ui.menu_action(name, true)
                    .when(index == selected, |row| ui.selected_row(row))
                    .child(label(name).flex_1())
                    .child(ui.caption(
                        if matches!(command, Command::Edit(_) | Command::Duplicate) {
                            key.to_owned()
                        } else {
                            format!("Mod {key}")
                        },
                    ))
                    .on_click(move |_, _, cx| choose(Choice::Command(command), cx))
            }),
    )
}

fn help(ui: Theme) -> Div {
    let modifier = if cfg!(target_os = "macos") {
        "Mod = Option"
    } else {
        "Mod = Alt or Super"
    };
    let line = |name: &'static str, key: &'static str| {
        row()
            .h(px(ui.height * 0.75))
            .child(label(name).flex_1())
            .child(ui.caption(key))
    };
    let extra = [
        (
            "Pick prompt target",
            if cfg!(target_os = "macos") {
                "⇧⌘I"
            } else {
                "Ctrl Shift I"
            },
        ),
        ("Repeat last region", "Q or Return"),
        ("New floating region", "Shift V"),
        ("Focus neighbor", "Arrows"),
        ("Move region", "Shift Arrows"),
        ("Resize region", "Ctrl Arrows"),
        ("Cycle regions", "Backtick"),
        ("Switch workspace", "1–9"),
        ("Move and follow", "Shift 1–9"),
        ("Move without following", "Ctrl 1–9"),
        ("Cycle workspaces", "[  ]"),
        ("Send and follow", "Shift Wheel"),
        ("Show scratchpad", "S"),
        ("Move · center swaps, edge splits", "Drag"),
        ("Float on empty canvas", "Drag"),
        ("Duplicate from grip", "Drag grip"),
        ("Float and resize", "Shift Drag"),
        ("Fill available space", "Shift Double-click"),
    ];
    column()
        .p(px(ui.gap * 3.))
        .gap(px(ui.gap * 2.))
        .child(
            row()
                .child(ui.caption(modifier).text_color(rgb(ui.accent)))
                .child(ui.caption(if cfg!(target_os = "macos") { "   ·   Use ⌘I, ⇧⌘I, ⌘D and F2 directly" } else { "   ·   Use Ctrl I, Ctrl Shift I, Ctrl D and F2 directly" })),
        )
        .child(
            row()
                .items_start()
                .gap(px(ui.gap * 6.))
                .child(
                    column()
                        .flex_1()
                        .children(ACTIONS.iter().map(|&(_, name, key)| line(name, key))),
                )
                .child(
                    column()
                        .flex_1()
                        .children(extra.map(|(name, key)| line(name, key))),
                ),
        )
        .child(
            ui.caption(if cfg!(target_os = "macos") {
            "⌘Z undo layout · ⇧⌘Z redo · Hold Ctrl during drag for free placement · Esc cancels"
        } else {
            "Ctrl Z undo layout · Ctrl Shift Z redo · Ctrl during drag bypasses snapping · Esc cancels"
        }),
        )
}

fn overview(ui: Theme, spaces: [Space; 9], selected: usize, active: usize, choose: &Choose) -> Div {
    let gap = px(ui.gap * 2.);
    let tile = |index: usize, regions: &Space| {
        let choose = choose.clone();
        column()
            .id(("workspace-preview", index))
            .flex_1()
            .h(px(ui.height * 3.75))
            .bg(rgb(ui.field))
            .rounded(ui.control_corner())
            .overflow_hidden()
            .border_1()
            .border_color(rgb(if selected == index {
                ui.accent
            } else {
                ui.line
            }))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(ui.hover)).border_color(rgb(ui.foreground)))
            .child(
                row()
                    .h(px(ui.height * 0.75))
                    .px(px(ui.gap * 1.5))
                    .child(ui.text(TextStyle::Mono, (index + 1).to_string()).flex_1())
                    .when(index == active, |r| {
                        r.child(ui.caption("Current").text_color(rgb(ui.accent)))
                    }),
            )
            .child(preview(ui, regions))
            .on_click(move |_, _, cx| choose(Choice::Command(Command::Switch(index)), cx))
    };
    column()
        .gap(gap)
        .p(gap)
        .children(
            spaces
                .as_chunks::<3>()
                .0
                .iter()
                .enumerate()
                .map(|(j, tiles)| {
                    row().gap(gap).children(
                        tiles
                            .iter()
                            .enumerate()
                            .map(|(i, regions)| tile(3 * j + i, regions)),
                    )
                }),
        )
}

/// Reuse the solved rectangles without mounting a second copy of the views.
fn preview(ui: Theme, regions: &Space) -> Div {
    div()
        .relative()
        .flex_1()
        .overflow_hidden()
        .bg(rgb(ui.canvas))
        .children(regions.iter().map(|&(name, [x, y, w, h])| {
            row()
                .absolute()
                .left(relative(x))
                .top(relative(y))
                .w(relative(w))
                .h(relative(h))
                .justify_center()
                .bg(rgb(ui.control))
                .border_1()
                .border_color(rgb(ui.canvas))
                .overflow_hidden()
                .when(w > 0.24 && h > 0.2, |r| {
                    r.child(ui.caption(name).px(px(ui.gap)).truncate())
                })
        }))
}
