# Build a Lightforest workspace with the defaults

The [Workspaces app](desktop.rs) opens with a fixed rail and nine independent layouts. Click **+** to create a region. Drag its top-center handle to another region or onto a workspace number. Double-click empty canvas to add a region. On macOS, hold **Option + Shift** and drag inward from the lower-right part of Waveform to resize it and reveal empty canvas. The other regions stay in place. **Option + drag** moves it over other regions. Drag a shared divider with no modifiers to keep both regions tiled. The grid icon opens an overview. Read the [mouse and keyboard guide](SHORTCUTS.md) for the full command set.

Choose **4** to start with [empty canvas](empty.png). Double-click to add floating regions. Drag across other regions to reach the far side. Thin guides help align floating regions. Drag toward the center of a similarly shaped gap to preview a fit. You can also drag a tile directly onto empty canvas. Pause beside a single region to start a row or column. Try either side of a corner region to see how the proposed layout changes. A white outline shows the landing spot. Use **Undo layout** in the rail to reverse a layout change. Press **Option + T** to tile everything and **Option + Shift + T** to restore the floating arrangement.

![Five floating regions on the Studio dot grid](floating.png)

Open **Sound** on workspace 1 and drag Level. Both plots change as you move. Resize the spectrum using the divider under the knobs, switch to Color, then come back. The values and divider stay where you left them. The example draws the signal without playing audio.

![Files on the left, waveform in the center, and compact Sound settings above the spectrum on the right](files.png)

Open **Files** using the folder icon, select Dusk, then switch to Color by clicking 2. The selected file stays visible. The knobs on the right give way to Color’s histograms and comparison controls. The file preview is independent of the two pictures in the comparison.

Run the app from the `lightforest-ui` directory.

```sh
cargo run --locked --release --example workspaces
```

Compare the same five regions [after tiling](arranged.png) and in the [workspace overview](overview.png).

## 1. Start with one model

The [Sound workspace](sound.rs) stores the harmonic profile and four knob values together. The controls, waveform and spectrum all read the same settings.

```rust
let model = cx.new(|_| Voice {
    shape: Shape::Glass,
    time: Interval::FULL,
    band: Interval::FULL,
    values: [0.84, 0.73, 0.69, 0.18],
});
```

Here `cx` is the GPUI context. Calling `cx.new` gives you a handle to a piece of state that GPUI can observe. The four numbers are Level, Brightness, Resonance and Phase. The [viewer controls](../../README.md#scrolling-panning-and-orbiting) have two independent intervals. Scroll over the waveform to examine a shorter time or over the spectrum to inspect fewer harmonics. Drag to pan and press Escape to cancel.

## 2. Give each plot a region

The waveform fills the main region. The right column stacks settings above the spectrum. The settings region starts just tall enough for a strip of tabs, two rows of knobs and their spacing.

```rust
use lightforest_ui::region::{space::Space, tiles::{Direction, Rect}};

let area = Rect { x: 0., y: 0., w: 1200., h: 700. };
let mut layout = Space::default();
layout.dock(1, None, None, area);
layout.dock(2, Some(1), Some(Direction::Right), area);
layout.dock(3, Some(2), Some(Direction::Down), area);
layout.resize(1, Direction::Right, 300., area);
let frames = layout.layout(area, 4.);
```

Each frame pairs an ID with a rectangle. The host looks up the matching GPUI entity and places it there. The same view can move, float and return to the tree without being recreated. The layout only stores geometry and IDs. For a single split tree without floating regions, use [Tiles](../../src/region/tiles.rs) directly.

The [launcher](parts.rs) uses factories from [pane.rs](pane.rs). Each call creates a unique view observing the existing model. Two instances of Waveform share the same Sound settings even on different workspaces. Closing a view leaves the model available for later instances. Layouts last for this window session.

To try the classic fixed arrangement with GPUI Base docks, add `-- --classic` to the launch command.

## 3. Let the content fill the frame

The region already provides its border, rounded corners and gutter. In Sound, the waveform itself fills the view.

```rust
plot::scope(ui.accent, signal)
    .relative()
    .size_full()
    .bg(rgb(ui.canvas))
    .child(ui.text_overlay("Waveform").description("110 Hz"))
```

The spectrum uses `ui.canvas_surface()` so the bars and scale share one background. The settings region uses `ui.surface()` for a continuous control surface. Use `ui.panel()` when a group of controls needs padding. Adding it around a plot introduces an extra margin on all four sides.

### Where to put the information

- **Give the main task the most room.** Keep global tools in the left drawer and the active workspace’s controls on the right. [Apple’s split view guidance](https://developer.apple.com/design/human-interface-guidelines/split-views) describes this arrangement for authoring tools.
- **Preserve the plot area.** A short title inside the upper left identifies the display without a second toolbar. Keep the curve brighter than its grid. When the data needs every pixel in that corner, use [plot_channel](../../src/plot.rs) to reserve a narrow label column. See [Apple’s chart guidance](https://developer.apple.com/design/human-interface-guidelines/charts).
- **Anchor the readout and move the marker.** The eye can return to the same spot to compare readings. Show both the position and its value with units, following [TradingView’s legend](https://tradingview.github.io/lightweight-charts/examples/tooltips-and-legends/legend) and [Carbon’s chart anatomy](https://www.carbondesignsystem.com/building-blocks/data-visualization/chart-anatomy). The [overlay example](../../README.md#display-titles-and-live-values) uses one sample for the text, guide and marker.
- **Check contrast over actual content.** In [Color](color.png), a translucent background covers just the text area. Test it on both light and dark frames. [Premiere’s monitor overlays](https://helpx.adobe.com/premiere/desktop/get-started/source-and-program-monitor-adjustments/set-overlay-settings.html) illustrate how opacity and placement affect the picture.
- **Check the smallest split.** Open Files, widen the drawer and narrow the settings region. Titles should still identify each display, the wipe should drag through the text and the knobs should keep their arrangement.

## 4. Size the controls for pointer use

Use `ui.compact_height()` for settings that people operate repeatedly with a mouse or trackpad. It gives 28 logical pixels at the default theme scale. Controls elsewhere keep the standard 32. Reducing the frame around a control preserves its type size.

- [Apple’s accessibility guidelines](https://developer.apple.com/design/human-interface-guidelines/accessibility) give a default macOS target of 28 × 28 points. The Reset and Swap buttons use `ui.icon_button` with that target and a 16-point glyph.
- [Microsoft’s compact sizing guide](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/compact-sizing) recommends applying compact styling locally in mixed interfaces. Use `ui.control_input(slider)` to fill a compact value column, or `.h(px(ui.compact_height()))` for height alone.
- [MacKenzie and Buxton on Fitts’s law](https://www.yorku.ca/mack/CHI92.html) explain why the usable dimensions of a target matter when pointing. With `ui.knob_field`, dragging the name, value or dial edits the same parameter. The drag sensitivity stays constant as the region changes size.

Keep each label and readout closer to its dial than to the next parameter. This applies the [Gestalt principle of proximity](https://www.nngroup.com/articles/gestalt-proximity/) without adding borders between fields.

[Sound](sound.rs) keeps its four knobs in a two-by-two grid directly under the tabs. Widen the panel or drag the divider down. The grid stays at the top left, with spare space to the right and below.

Use `ui.control_stack()` to give a group the height of its contents. At the default scale it grows to 256 logical pixels wide, including 8 pixels of padding on each side. It contracts when the panel gets narrower. Override the limit with `.max_w(px(width))` for a different set of controls.

[Color](color.rs) and [Motion](motion.rs) use `ui.control_row` to line up short labels and controls. When a row has less than 184 logical pixels inside its padding, the value moves beneath the label. This threshold follows the theme scale and `ui.control_value_width()`. Place the plots outside the stack so they can fill the rest of the region.

```rust
let fields = ui.control_stack()
    .child(ui.control_row("Mode", mode))
    .child(ui.control_row("Framing", framing));
```

The profile tabs select which harmonics to draw. All three profiles share the four values. The tabs use the same outline as workspace tabs and have no docking gestures.

```rust
let profile = ui.control_tabs(
    "profile",
    [(Shape::All, "All"), (Shape::Odd, "Odd"), (Shape::Glass, "Glass")],
    &voice.shape,
    change(model, |s, i| s.shape = i),
);
```

The example’s `change` helper updates the model and calls `cx.notify()`. Both plots observe this model and show the result immediately.

## 5. Add global tools once

The [rail](desktop/rail.rs) and its drawer live outside all nine workspaces. The folder and task icons toggle the drawer. Drag the edge to resize or collapse it. [Files and Tasks](navigation/tools.rs) keep their state when the user changes workspaces. Files previews bundled images and Tasks lets you cancel entries in a demo queue.

Place tools here if they should follow the user to every workspace. Give model-specific controls their own movable region.
