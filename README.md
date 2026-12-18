# Lightforest UI

This Cargo workspace is the starting point for porting the original GPUI kit one component at a time.

- [lightforest-ui](crates/ui) will hold reusable elements and the Lightforest design system.
- [lightforest-workspace](crates/workspace) will hold docking and tiling.
- [Workbench](examples/workbench) opens an empty catalogue for the first examples.

Run the new Workbench from the repository root with `cargo run --locked -p workbench`.
On Debian and Ubuntu the X11 backend needs `libxkbcommon-x11-dev` to link.

## Compare with the original

The [original kit and five examples](legacy/README.md) live in a separate Cargo project
with their own lockfile. Run the original Workbench from the repository root with
`cargo run --locked --manifest-path legacy/Cargo.toml --example workbench`.
Run other commands from the original README inside `legacy/`.
