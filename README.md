# Lightforest UI

This Cargo workspace is the starting point for porting the original GPUI kit one component at a time.

- [lightforest-ui](crates/ui) provides `Theme`, `button`, `checkbox`, `label`, `progress`, `rule`, and `switch`.
- [lightforest-workspace](crates/workspace) will hold docking and tiling.
- [Workbench](examples/workbench) shows the six components together. Click **Add one**, flip the switch, or toggle **Lock**.

Run the new Workbench from the repository root with `cargo run --locked -p workbench`.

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
use lightforest_ui::{Lightforest, Tabler, icon};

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
