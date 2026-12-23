# Lightforest UI

This Cargo workspace is the starting point for porting the original GPUI kit one component at a time.

- [lightforest-ui](crates/ui) provides `Theme`, `button`, `checkbox`, `label`, `progress`, `rule`, and `switch`.
- [lightforest-workspace](crates/workspace) hosts tiled and floating regions. Drag the top grip to move a region or drag a shared edge to resize.
- [Workbench](examples/workbench) shows the six components together. Click **Add one**, flip the switch, or toggle **Lock**.

Keep a checkout of `lightforest-runtime` beside this repository. The graphics
module uses its image buffers with FFmpeg disabled.

Run the new Workbench from the repository root with `cargo run --locked -p workbench`.

## Layout

The four [layout containers](crates/ui/src/layout) take GPUI children and use explicit
spacing. Resize the Workbench to compare the fixed and responsive grids. Short
windows scroll through the examples.

- `row()` centers children vertically. `column()` stacks them vertically. Both start with zero gap.
- `grid(Columns::Fixed(3))` keeps three equal columns even when a row is incomplete.
- `grid(Columns::AutoFit { min_width: px(120.) })` fits as many equal columns as the
  available width, gap, and child count allow. It falls back to one column in narrow
  views. Give it a bounded area, since GPUI measures the container before laying out its children.
- `stack()` paints children over one another in order. Use `.absolute()` with edge
  offsets on a child to anchor it inside the stack.

Use GPUI overflow methods on a bounded container to enable scrolling, as in
`column().id("items").size_full().overflow_y_scroll()`. Give the container a stable
ID and use `.flex_none()` on children that should keep their size.

```rust
use gpui::{ParentElement, Styled, div, px};
use lightforest_ui::layout::{Columns, grid};

let gallery = grid(Columns::AutoFit { min_width: px(120.) })
    .h(px(180.))
    .gap(px(8.))
    .children((1..=6).map(|n| div().child(format!("Cell {n}"))));
```

## Use the button

Register the bundled [Inter Regular and Medium](crates/ui/assets/Inter-LICENSE) font once at startup
with `cx.text_system().add_fonts(lightforest_ui::fonts())?`. Keep a `Theme::default()`
on the view and pass it by reference when rendering. The button takes a stable ID
and a label. The view handles clicks.

```rust
button(&self.theme, "add", "Add one").on_click(cx.listener(|this, _, _, cx| {
    this.count += 1;
    cx.notify();
}))
```

See the [Workbench source](examples/workbench/src/main.rs) for the full example.

## Icons

`Tabler` and `Lightforest` implement the same `Icon` trait. Pass either to `icon()`
and set the color explicitly. The returned GPUI SVG defaults to 16 px.

```rust
use gpui::{Styled, px};
use lightforest_ui::icons::{Lightforest, Tabler, icon};

let play = icon(Tabler::Play).text_color(theme.foreground);
let sigil = icon(Lightforest::Sigil).size(px(24.)).text_color(theme.accent);
```

The [icon catalogue](crates/ui/src/icons) stores static SVG markup. The checkbox uses
`Lightforest::CheckboxMark` to preserve its original shape. The [Tabler outlines](https://github.com/tabler/tabler-icons/tree/main/icons/outline)
use the [MIT license](crates/ui/assets/Tabler-LICENSE).

## Compare with the original

The [original kit and five examples](legacy/README.md) live in a separate Cargo project
with their own lockfile. Run the original Workbench from the repository root with
`cargo run --locked --manifest-path legacy/Cargo.toml --example workbench`.
Run other commands from the original README inside `legacy/`.
