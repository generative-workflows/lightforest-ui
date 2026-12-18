# Lightforest visual system

Use one [Theme](src/theme.rs) per view. Read it with `Theme::app(cx)`, pass a copy to children and use `theme.scaled(factor)` for zoom. The values below describe the defaults. Use the named roles in components so a local theme can change them.

## Reference

[Paradigm’s Erdős scene](https://www.paradigm.xyz/#erdos) gives the lattice the whole stage. Its [layout](https://www.paradigm.xyz/_app/immutable/assets/11.BL3Xp0Zr.css) and [lattice renderer](https://www.paradigm.xyz/_app/immutable/chunks/feaW1KM8.js) pair fine geometry with monospaced steps and a green mark for the selected step. The [site styles](https://www.paradigm.xyz/_app/immutable/assets/0.B1UVKr4Z.css) pair serif prose with technical labels, neutral dark surfaces, 1 px rules and restrained hover fills.

Lightforest keeps its dense workspace, Inter labels and lime accent. Give the image, plot or model the available canvas. Keep technical readouts small, align numbers and draw the selection mark only where it conveys state.

## Default roles

| Use | Theme role | Treatment |
| --- | --- | --- |
| Workspace and media | `canvas` | #0a0a0a |
| Panels and menus | `surface` | #161616 |
| Editors and controls | `field`, `control` | #202020 and #282828 |
| Row dividers and outlines | `line`, `border` | 1 px in #323232 and #404040 |
| Selected row and hover | `navigation_active`, `hover` | #2b2b2b and #383838. Use `item` or `selected_row` to keep a 2 × 12 px tick visible through hover. |
| Primary text and secondary detail | `foreground`, `muted` | #fafafa and #ababab |
| Brand and current position | `accent` | #e3fba0. Preserve data, media and status colors. |
| Numeric interactions | `panel_fill`, `inline_fill` | Each has idle, hover and active levels. Use `scrub` for a filled range. |

Use the 4 px gap as a unit. Standard controls are 32 px tall. Use `compact_height()` for 28 px rows with the same type and icons. Keep joined cells square. Use `control_corner()` for 4 px detached corners and `region_corner()` for 8 px frames.

Plot traces, scopes and sparklines use a shared 1.25 px stroke over 1 px reference lines. Reserve `ui.registration_marks(points)` for meaningful coordinates, such as the eight projected vertices in [Plot3D](src/plot/series.rs). Leave preview frames and media edges plain.

## Type

Use [TextStyle](src/theme/text.rs) through `theme.text(style, value)` or `theme.type_style(style)` for editable children. Figures use tabular spacing.

| Role | Default size / line height |
| --- | --- |
| Control, Label, Action | 12 / 16 px Inter. Labels and actions use medium weight. |
| RegionTab, Title | 13 / 18 px regular and 14 / 20 px medium |
| Mono | 12 / 16 px platform monospace for values. The primary timecode uses 14 px. |
| Caption, Detail | 11 / 16 and 10 / 16 px platform monospace for metadata and plot labels |

Run `cargo test --lib theme::tests` after palette changes. The tests check the default text contrast floor of 4.5 to 1 and the order of surface and interaction brightness. Check custom host colors separately. Run `cargo test --locked --features capture --examples` on a Metal-capable Mac to check painted selection marks during hover, control wrapping, scale overrides, and the application examples.
