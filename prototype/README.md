# Lightforest Prototype

Use this project to iterate on the look and feel of Lightforest. Run `cargo prototype` from the repository root to try changes in the full workspace, or use the component Workbench to inspect an individual control. The five examples run independently of Luau.

The desktop app uses the [UI](../crates/ui) and [workspace](../crates/workspace) crates. Changes here reach the app only when deliberately ported. Run the commands below from `prototype/`.

[Prelude](src/prelude.rs) · [Visual system](VISUALS.md) · [Placement guide](PROPORTIONS.md) · [Example workspaces](#example-workspaces) · [Workbench catalogue](examples/workbench/stories.rs)

## Use the prototype kit

With this repository checked out beside your Rust application, add the following dependencies to the application’s `Cargo.toml`.

```toml
[dependencies]
lightforest-ui = { path = "../lightforest-ui/prototype" }
gpui = "=0.3.0"
```

Start with the [prelude](src/prelude.rs) and call `lightforest_ui::init(cx)?` once during startup. The [mixer](examples/composition/main.rs) and [shared launch code](examples/support/app.rs) show a complete desktop application. The examples use `gpui_platform` to open windows. See [Cargo.toml](Cargo.toml) for the platform dependencies.

## Open an example

| Local Mac app | Source | Try it |
| --- | --- | --- |
| `target/LightforestPrototype.app` | [Lightforest Prototype](examples/workspaces/main.rs) | Open the region picker with +. Switch with 1–9 in the rail. [Float, split and tile](examples/workspaces/SHORTCUTS.md) the live regions. |
| `target/LightforestWorkbench.app` | [Component Workbench](examples/workbench/main.rs) | Find a control, exercise it, switch widths and reset its state. |
| `target/LightforestComposition.app` | [Mixer](examples/composition/mixer.rs) | Raise Drums, swap the channels, then press the same button to raise Bass. |
| `target/LightforestCatalogue.app` | [Signal desk](examples/catalogue.rs) | Switch between Signal, Orbit and Compare. Try Compact, drag the gain knob or move the curve point. |
| `target/LightforestGallery.app` | [Oscillator](examples/gallery.rs) | Drag a node, move a tab, edit values and scrub playback. |

The app bundles include their fonts. To build from this directory with stable Rust and the platform build tools, use the following commands.

```sh
cargo run --locked --release --example workspaces
cargo run --locked --release --example workbench
cargo run --locked --release --example composition
cargo run --locked --release --example catalogue
cargo run --locked --release --example gallery
```

On macOS, `sh package-macos.sh prototype` creates `target/LightforestPrototype.app`. If you already have `../target/LightforestWorkspaces.app`, the same command updates that launcher too. Substitute `workbench`, `composition`, `catalogue` or `gallery` for the other examples. Metal shaders compile at runtime.

## Start with the defaults

The [prelude](src/prelude.rs) brings common layout helpers, controls and GPUI traits into scope with one import.

```rust
use lightforest_ui::prelude::*;

fn volume(cx: &App, level: f32) -> Div {
    let ui = Theme::app(cx);
    ui.panel()
        .child(ui.title("Volume"))
        .child(ui.progress(level))
        .child(ui.row().child(button("Lower")).child(button("Raise")))
}
```

This snippet shows the layout. Attach `.on_click(cx.listener(...))` in a view to change its data. The [Mixer](examples/composition/mixer.rs) shows the full interaction.

- `ui.panel()` fills a grid cell or view and supplies the font, text color, background, padding and section spacing. Use `ui.surface()` for controls that fill a region and `ui.canvas_surface()` for plots or media. Both use the frame’s existing edges.
- `ui.row()`, `ui.column()` and `ui.grid(&["gain pan"])?` use the application’s spacing. Plain `row()` and `column()` have zero gap.
- `button("Reset")` uses its source location as its ID. In a list, supply a stable key with `button(title).id(key)` before `.on_click(...)`. For a local theme or direct GPUI styling, use `ui.action(key, title)`. For arbitrary children, use `ui.button(key).child(...)`.
- Place a [control stack](src/defaults.rs) beneath `ui.control_tabs` to keep settings together as a region grows. Use `ui.control_row("Mode", mode)` for aligned labels. Wrap a slider or selector with `ui.control_input(control)` for a compact, full-width value. [Color](examples/workspaces/color.rs) shows two such rows. Use `ui.control_rows_height(n)` for a fixed grid of compact inputs.
- Match buttons and sliders with `.h(px(ui.compact_height()))`. [Sound](examples/workspaces/sound.rs) pairs `ui.icon_button` with a two-by-two grid of `ui.knob_field` controls. The label, readout and knob form one drag target.
- Install a theme with `cx.set_global(theme)` at startup. A local copy such as `let small = ui.scaled(0.85);` affects only the elements you construct with it. A final GPUI modifier such as `.gap(px(0.))` overrides the default for that element.

## Example workspaces

[Walk through the complete Sound workspace](examples/workspaces/README.md) or run `cargo run --locked --release --example workspaces`. Click **+** to add a live region. The rail starts with Sound on 1, Color on 2 and Motion on 3. Workspaces 4–9 start empty. [Files and Tasks](examples/workspaces/navigation/tools.rs) stay available across workspaces. Use the grid icon to see all nine layouts and the information icon for [shortcuts](examples/workspaces/SHORTCUTS.md).

On an empty workspace, use **+** to add **Storyboard Stage** and **Storyboard Timing**. Select a panel in Stage and adjust its hold in Timing. Ripple changes the total duration. Roll takes frames from the next panel or gives them back. The [example](examples/workspaces/storyboard/views.rs) owns the [shared edit](examples/workspaces/storyboard/edit.rs). **Movable Grid** has its own order.

The kit's [Space](src/region/space.rs) combines a [split tree](src/region/tiles.rs) and floating frames. The [example](examples/workspaces/desktop.rs) owns its views, shortcuts, transitions and workspace count. The original fixed layouts remain available with `cargo run --locked --release --example workspaces -- --classic`.

To tune floating placement, override the `snap` field in [Desktop](examples/workspaces/desktop.rs). [SnapSettings](src/region/space/assist/settings.rs) holds the defaults. For example, `snap: SnapSettings { alignment_reach: 8., ..Default::default() },` increases the exact hold to eight logical pixels for an isolated guide. Tune the release distance with `alignment_falloff`. The separate `layout_tolerance` controls how rows and edges are recognized. Each drag keeps the settings it started with. Set `hover_delay` to `Duration::ZERO` for immediate hover suggestions.

| Workspace | Try it |
| --- | --- |
| [Sound](examples/workspaces/sound.png) · [Source](examples/workspaces/sound.rs) | Scroll to zoom the waveform and spectrum independently. Drag to pan. Escape cancels a drag. The oscillator is visual only. |
| [Color](examples/workspaces/color.png) · [Source](examples/workspaces/color.rs) | Scroll to zoom both images. Drag the wipe or hold Control + Option/Alt to pan. In Split, drag either image to pan both. Fill covers the region and crops the edges as needed. Fit shows the whole picture. Choose Dawn or Dusk to see its histograms. |
| [Motion](examples/workspaces/motion.png) · [Source](examples/workspaces/motion.rs) | Change the turns or phase to reshape a 3D knot and its coordinate plots. Drag to orbit, scroll to zoom and Control + Option/Alt-drag to pan. Yaw and Pitch follow the camera. |

## Component Workbench

![Native Workbench showing the multitrack timeline](examples/workbench/preview.png)

Open **MovableGrid** to drag pictures, then switch to swatches. [`Theme::movable_grid`](src/layout/movable.rs) accepts keyed children and reports a move relative to a neighbor. The caller updates the order. **PictureSurface**, **TimingIndicator** and **PanelStrip** are [separate controls](src/media/panels.rs). The strip reveals the current key while the caller decides which panel to highlight.

Open **VideoPlayer** to compare Center and Rail on the same clip. Click the picture or press play, then scrub the thin line. **MediaCompare** uses the whole picture as the wipe target. The [Workbench assets](examples/workbench/assets) include the Orbit animation and landscape previews. Native playback uses a visual clock and decoded frames. The mute button demonstrates state changes on the silent sample. Wrap a player in `media::fit_picture` with its natural dimensions. Reserve `media::RAIL_HEIGHT` for Rail or zero for Center so the controls stay on the picture as the panel changes shape.

Use the grid icon to browse all examples or pick a family from the rail to narrow the list. Click the active icon to close the drawer. Drag its edge to resize or reopen it. Escape cancels a resize. The current example stays mounted while you browse.

Each selection opens a fresh example with local sample data. Search by component name, family or Rust API. Compact, Standard and Fill change the available width while preserving the current edit. Reset recreates just the example. The bottom row identifies the API and suggests an interaction.

```sh
cargo run --locked --example workbench -- Grid
cargo run --locked --example workbench -- --list
cargo test --locked --features capture --example workbench
cargo run --locked --features capture --example workbench -- --capture Knob target/knob.png
cargo run --locked --features capture --example workbench -- --capture-all target/workbench-shots
```

`--list` prints the component name, family, Rust API and interaction hint as tab-separated columns.

### Examples to try

| Open in Workbench | What to try |
| --- | --- |
| [RunOverlay](examples/workbench/sample/text_overlay.rs) | Click Run to switch between stills. The pointer readout expands above the pinned filename. |
| [TextOverlay](examples/workbench/sample/text_overlay.rs) | Move across 20 simulated trading days. The closing price, volume and marker follow the selected day. |
| Grid | Compare the measured browser column with the narrower stacked layout. A content track uses the largest child wholly inside that track. Rows measure after widths resolve. |
| EditScope, InputScope, FrameScope | Share an edit between two controls, change a focused shortcut and suspend one of two displays. |
| Navigation, NavigationFooter | Reorder rail icons, drag a drawer shut and reopen it. Drag above the preview to resize. |
| FileBrowser | Select one file, many files, a directory or a proposed save name. Double-click the name in Save mode. Choose displays the request. The example uses virtual paths and never writes a file. |
| Canvas, Placed | Pan and zoom through 1,000 indexed objects. Drag between ports, Shift-drag a selection box, double-click a node to select it or right-click for commands. Only visible items build elements. |
| CurveMapping, ColorRamp | Click to insert a point. Drag it, cancel with Escape or remove it. Double-click the hex value to change the selected stop. |
| Stage, Placer, VideoPlayer | Zoom at the cursor, move a marker in image coordinates or compare two playback layouts using a local silent animation. |
| TrackTimeline | Drag a body to move or an edge to trim. Option-drag slips the source. Command-click groups clips. Shift bypasses snap. Scroll on the ruler to zoom, scroll sideways to pan and click Fit to reset. Use Range for fades. |
| Workspace | Save the current split, move a tab and restore. The example holds the layout in memory. |

## Build a Lightforest application

[Workbench](examples/workbench/browser.rs) and [Workspaces](examples/workspaces/desktop.rs) use the same [native design system](src/design.rs). Each app supplies the contents and decides which views to open. The theme controls the sigil, spacing, borders and corner radii.

1. Create a GPUI entity for each view. Wrap it in `View::new` and mount the initial layout with `region::workspace` once. Retain the workspace while rendering.
2. Keep a [Sidebar](src/design/sidebar.rs) and the selected global tool in the application. Compose the rail using `theme.rail_action`. Only tool buttons call `sidebar.toggle(selected == tool)`. A workspace switch leaves the drawer alone.
3. Call `theme.navigation_region` with the actions, drawer builder, allowed widths and a callback that stores the updated sidebar and calls `cx.notify()`. Use `sidebar.visible_width(&limits)` when measuring the remaining canvas. Hidden drawers skip their builder. Keep search and scroll state on the owner.
4. Return `theme.application_frame(navigation, workspace.clone())`. The frame and dock provide their own gutters. Use [Grid](src/layout/grid.rs) wherever the contents of a view need named layout areas.

[Preview](examples/workbench/preview.rs) shows the shared toolbar and footer around a component. Workbench uses the [search field](src/design/catalogue.rs) to filter components. Use `floating_panel` and `floating_header` for a square inspector over a canvas.

### Workspace styling defaults

Use the same [theme](src/theme.rs) for the frame and its contents. The dimensions below are logical pixels at the default scale. Use `theme.scaled(factor)` to change the scale of one branch.

| Part | Shared rule |
| --- | --- |
| Regions | A single view fills its frame. Regions stay in place while their dividers resize. Grouped views have tabs for switching. |
| Canvas and settings | Let plots and images fill their regions. Settings have their own region. The compact tabs inside it switch local modes and cannot be dragged between regions. [Motion](examples/workspaces/motion.rs) labels each trace with an overlay inside the plot. |
| Desktop controls | The standard height is 32. [Compact controls](examples/workspaces/README.md#4-size-the-controls-for-pointer-use) use 28 and keep the existing text scale. Keep each group at the top left. The default control stack grows to 256 wide. Below 200, the value moves below the label. Plots can use the full width. |
| Horizontal tabs | Place `theme.region_tab` controls in a scrollable `theme.region_tab_row`. Use `TextStyle::RegionTab` for the labels. A 13 px regular label sits in a 32 px strip with 16 px side padding. The active outline meets the 8 px frame corners. The close target is 24 px. |
| Navigation | `theme.rail_action` and reorderable `theme.navigation` use a 46 px target with a 34 px tile. Use `theme.rail_item` for custom contents. |
| Headers and lists | `theme.sidebar` pairs a 48 px heading with a 14 px medium title. Use `theme.navigation_message` for an empty row. List text uses 12 px regular. Actions use medium weight. Selection uses `theme.navigation_active`, independently of button hover. |
| Search | Create `theme.search_input(hint, window, cx)` once, then render `theme.navigation_search(&input, cx)`. Append filters to the returned row. The field owns its border and the hint takes the theme’s muted color at creation. |
| Trees | `Tree::compact()` reduces the default row from 32 to 24 px and keeps 16 px icons. Indentation and guides sit inside the click target. The caller chooses the glyphs. |

## Start with composition

![Two channels composed from the same buttons, labels and level bar](examples/composition/preview.png)

The [Mixer](examples/composition/mixer.rs) owns two levels. It places the same `channel` function in two named Grid cells. Each channel is a Column containing a Row of labels, a progress bar and a Row of buttons. The buttons have local IDs, so both copies can use `lower` and `raise`. The callback tells the Mixer which level to change.

**Swap channels** changes just the Grid template from `"drums bass"` to `"bass drums"`. Try clicking Raise on the left, swapping, then clicking Raise on the left again. Drums goes from 70% to 75%, then Bass goes from 45% to 50%. The [interaction checks](examples/composition/capture.rs) exercise both buttons before and after the swap and measure the two painted bars. This is a UI example with no audio engine.

## Signal desk

- Type `glsas` into Find tracks to find Glass. Clear the search to recover the previous expansion state. All tracks in this example share one set of demo controls.
- Double-click Level, type `100 / 4` and press Enter. A single click focuses the field for stepping. Control plus wheel steps, Backspace resets, and the system copy and paste shortcuts work on a focused value.
- Change Response to Linear or Constant. Drag the point in the Response plot. Change the channel color. Switch to Orbit and turn Pan to rotate the plot.
- Compare the two generated traces with Wipe or Split. Only the divider starts a wipe gesture.
- Drag the clip body to move it or either edge to trim it. Hold Alt to slip the source. Drag an automation key horizontally for time and vertically for its value. Escape cancels a drag. Switch Frames to Seconds to see seconds and frames within the second.

## Oscillator


- Drag either node by its title. The wire passes through the square port marks. The top right button restores the node positions.
- Scrub a number horizontally or turn a knob by dragging up or right. Shift adjusts more slowly. Control snaps to tenths of the normalized range. Escape cancels a drag. Double-click a numeric slider in the inspector to type a value in its displayed units.
- Choose a waveform, toggle the effect or open Presets. The inspector and both nodes share a single set of values. A continuous edit creates one history entry. The two arrows in the left rail undo and redo parameter edits.
- Drag a tab onto another strip to merge it or onto the edge of a view to split. Resize with a gutter. The top button in the rail restores the starting layout.
- Click or drag the ruler to seek. The play button advances a visual clock over eight seconds at a timecode rate of 24 frames per second. The clip blocks illustrate rendering only.

## Find a component

Call `lightforest_ui::init(cx)` once before constructing views. Build local API documentation with `cargo doc --locked --no-deps`. The links below point to code used by the native examples.

| Need | Native API | Example |
| --- | --- | --- |
| Application frame | [Design system](src/design.rs), [Sidebar](src/design/sidebar.rs) | [Workbench](examples/workbench/browser.rs) |
| Theme and dimensions | [Theme](src/theme.rs), surface, row, column, label | [Application frame](examples/gallery.rs) |
| Recursive layouts | [Grid, Template, Track](src/layout/grid.rs), [flow, auto_fit, fitted, Limits, scroll](src/layout.rs) | [Nested grids](examples/catalogue/dashboard.rs) |
| Forms | [button, icon_button, toggle, field, slider, knob, knob_field](src/controls.rs), [control_tabs](src/region/frame.rs), [choices, group, checkbox, progress, text inputs](src/forms.rs) | [Channel](examples/catalogue/library.rs) |
| Numeric edits | [NumberField, Range](src/number/field.rs), [expression](src/number/expression.rs), editable_number | [Inspector](examples/gallery/inspector.rs) |
| Popups and search | [select, popover, Tooltip](src/menu/popover.rs), [menu](src/menu.rs), [search](src/menu/search.rs) | [Response](examples/catalogue/dashboard.rs) |
| Transfers | [DragSource, DropTarget, DropLocation, DropIndicator](src/transfer.rs) | [Library, comparison and timeline](examples/workbench/sample/transfer.rs) |
| Input and history | [drag, drag_region, Phase, Gestures](src/gesture.rs), [History](src/history.rs), [EditScope, InputScope, FrameScope](src/scope.rs) | [Shared edits](examples/gallery/history.rs) |
| Files, tasks and menus | [Tree, Entry, Action, sidebar, rail](src/navigation.rs), [FileIndex](src/navigation/files.rs), [FilePicker](src/navigation/picker.rs), [virtual_rows](src/navigation/rows.rs) | [Searchable browser](examples/catalogue/library.rs) |
| Rows and tables | [Table, TableColumn, Sort](src/navigation/table.rs), [variable_rows](src/navigation/variable.rs), [scrollbar](src/layout/scrollbar.rs) | [Sortable queue](examples/workbench/sample/data.rs), [10,000 expandable entries](examples/workbench/sample/data/entries.rs) |
| Inline charts | [sparkline](src/plot/sparkline.rs), [sparkbars](src/plot/meter.rs) | [Activity and utilization](examples/workbench/sample/data.rs) |
| Regions | [View, DockLayout](src/region.rs), [region, workspace, workspace_with_policies](src/region/docking.rs), [Policy, Tabs, gutter, snap_edge](src/region/policy.rs) | [Docked views](examples/gallery.rs), [tested rules](examples/gallery/docking.rs) |
| Floating and tiled layouts | [Space](src/region/space.rs), [Tiles](src/region/tiles.rs), [SnapTargets](src/region/space/assist.rs), [SnapSettings](src/region/space/assist/settings.rs) | [Workspaces](examples/workspaces/desktop.rs), [movement and sizing](examples/workspaces/desktop/input/drag.rs) |
| Local rendering | [Cached](src/layout/cached.rs) | [Signal plot and spectrum](examples/catalogue/dashboard.rs) |
| Graph | [Camera](src/graph/camera.rs), [Scene](src/graph/scene.rs), [Node, Wire, paint_connections](src/graph.rs), [NodeFrame, Annotation, control_field](src/node.rs) | [Nodes and wires](examples/workbench/sample/graph.rs) |
| Color and mapping | [Hsv, ColorWheel](src/color.rs), [Points](src/mapping/editor.rs), [ramp, curve, point_handle](src/mapping.rs) | [Channel](examples/catalogue/library.rs) |
| Reference marks | [registration_marks](src/plot.rs) | [Plot3D](src/plot/series.rs) |
| Display overlays | [text_overlay, description, stat, inspect](src/layout/overlay/text.rs), [Probe](src/layout/probe.rs), [overlays, overlay, run_overlay](src/layout/overlay.rs) | [Daily chart and still viewer](examples/workbench/sample/text_overlay.rs) |
| Viewer controls | [Interval, PanZoom, Orbit and OrbitCamera](src/viewport.rs) | [Motion](examples/workspaces/motion.rs), [Waveform](examples/workbench/sample/media.rs) |
| 3D models | [ModelView, MeshPart, Renderer](src/model.rs) | [Rangefinder and model imports](examples/workbench/sample/model.rs) |
| Signals | [level, spectrum](src/plot/meter.rs), [plot_2d, plot_3d, Orbit](src/plot/series.rs), scope | [Cached chart](examples/catalogue/dashboard.rs) |
| Media | [viewer, transport, waveform, seek_bar](src/media.rs), [compare, Stage, Camera](src/media/compare.rs), [Player](src/media/player.rs) | [Playback and comparison](examples/workbench/sample/media.rs) |
| Timeline | [ruler, track, clip, playhead](src/timeline.rs), [editable_clip](src/timeline/block.rs), [key_lane](src/timeline/key.rs), [TrackTimeline](src/timeline/tracks.rs), [PlaybackRange](src/timeline/transport.rs) | [Editable sequence](examples/catalogue/sequence.rs) |
| Clip math and visibility | [Clip, Edit, Source](src/timeline/sequence.rs), [Lane](src/timeline/lane.rs), [Sequence](src/timeline/editor.rs), [Transition](src/timeline/transition.rs), [Link](src/timeline/links.rs) | [Timeline doctest](src/timeline.rs) |

## Compose a View

A container takes a native GPUI element. A child can therefore be another layout, a control, or a custom GPUI view. Give a named Grid a definite size. Repeat a name to span a rectangle and use a dot for a hole. Supply the same cells in both maps. The host can keep templates for reuse. The checked [layout example](src/layout.rs) demonstrates nested grids.

```rust
Grid::new(Template::new(&["library analysis channel", "library timeline timeline"])?)
    .compact(990., Template::new(&["analysis channel", "library channel", "timeline timeline"])?)
    .gap(6.)
    .cell("library", library)
    .cell("analysis", analysis)
    .cell("channel", channel)
    .cell("timeline", timeline)
    .build()
```

### Style and composition

Read `Theme::app(cx)` once at the root. Install application defaults with `cx.set_global(theme)` and `cx.set_global(gestures)`. Pass a local copy down a branch for a local override. For instance, `field.theme(compact)` on a [NumberField](src/number/field.rs) carries the chosen height and colors through both dragging and text entry. An unconfigured NumberField reads the app theme. The standalone constructors in `controls` use the built-in defaults. The prelude’s labeled `button` reads the application theme at mount time. Some specialized graph and timeline paint still uses fixed palette values.

A group, popover body, media viewer or node footer takes any GPUI element. Closed groups and popovers and unready media keep their content lazy. For an absent node footer, use `None::<gpui::Div>` to give Rust the child type. See the [nested field check](examples/catalogue/composition.rs).

Use `theme.scaled(factor)` to adjust the height and spacing of a branch. Use the same [controls](examples/workbench/sample/controls.rs) in a zoomable node and a compact inspector. Set `panel_fill` and `inline_fill` for numeric cells independently.

### Using controls in an application

- Use `theme.name_field(id, value, rename)` or `theme.editable_number(id, text, control, commit)`. Each editor gets its window when GPUI mounts it. The same local field ID can appear in several named groups, branches or node sections.
- `navigation_region` calls `resize(sidebar, phase, cx)`. Handle `RailAction::Reorder { key, index, phase }` against the starting order. A click sends only `Toggle`. Previewing a reorder is optional. See the [live host test](examples/catalogue/navigation.rs).
- A host may keep a `FilePicker` or handle tree actions itself. Use `expanded_mut()` to restore open folders, `set_name` for the save field and `handle` for disclosure and selection. `FileIndex::add` returns an error for invalid paths. `FileIndex::new` skips them when collecting a list.
- Keep `Points` in the host and apply callback values. `insert` and `delete` return `PointError` on failure. Replacing the list retires an active handle. A duplicate insertion selects the existing point. `Sequence::link` reports `LinkError` if a cut is invalid, locked or already covered.
- `TrackTimeline::options_mut()` controls tools, spacing, snapping and overlays. `selection()` preserves the order for group edits and `selected_ids()` shares a read-only lookup with clip renderers. Both reflect the last `set_selection(ids)` call.
- `init` loads fonts and initializes GPUI Base. The [example apps](examples/support/app.rs) set their own text selection color. Use `theme.viewer` to keep the same local palette for empty, loading and failed media.

### Drag and drop

Try **Media → DragSource** and **Media → DropTarget** in Workbench. Drag a library thumbnail to the viewer, either side of the comparison wipe, or a time on the strip. The example places a still at the indicated second and holds it until the next one. Clicking a library item previews it. Starting a drag on the wipe moves the divider.

Use the [prelude](src/prelude.rs) and pass a host-owned key. In this example the host supplies `show`, a callback that receives the key and the app context.

```rust
let source = DragSource::new(asset_id, "Dawn");
let target = DropTarget::new(move |id: &AssetId, _, cx| show(*id, cx));
row().child(source.attach(file_row)).child(target.attach(viewer))
```

- Give the source a stable element ID. Use a dedicated grip if dragging the content already pans, orbits or edits. Customize the badge with `.thumbnail(...)` and `.count(n)`. For multiple items, carry the keys in the payload.
- Attach a target after building its content. GPUI matches the Rust type. Use a distinct type per kind of payload and attach each type once per element. Use separate hit areas for destinations that receive the same type.
- `.accepts(|item, at| ...)` runs on hover and release. Keep this check cheap and free of side effects. The receiving callback runs once on an accepted drop. Escape and dropping outside cancel a kit drag. The host decides whether to show, copy, link or move the item.
- `at.local()` measures pixels from the top left. `at.fraction()` gives the same point from 0 to 1. `at.modifiers` records the current keys. The default outline can become a vertical or horizontal insertion line via `.indicator(...)`. Use [TimeWindow::drop_target](src/timeline/tracks/navigation.rs) on a timeline lane to share the tick calculation between the line and the drop.
- Attach `.auto_scroll(&handle)` to the stationary frame around a scrolling child. Only accepted drags near an edge request scrolling. To receive OS files, use a target for `gpui::ExternalPaths` as in the [model viewer](examples/workbench/sample/model.rs).

### 3D models

Open **Media → ModelViewer** in Workbench. Drag to orbit, scroll to zoom and click an axis to face it. Click the same axis again to flip. The bottom controls switch wireframe on and off and reset the camera. With the viewport focused, use the arrows, +, − and Home. Escape cancels a drag.

The [example](examples/workbench/sample/model.rs) starts with a [procedural camera](examples/workbench/sample/model/demo.rs). Choose the folder button or drop a self-contained GLB, FBX or OBJ file. Workbench reads static triangle surfaces and embedded base colors. OBJ imports geometry without companion materials. The [importers](examples/workbench/sample/model/import.rs) never fetch external files. Animation, skinning, sparse accessors and blended transparency are outside this preview.

- Create one `model::Renderer` on a background executor. Call `renderer.upload(parts)` when the geometry changes. Supply triangle indices and vertices in the same Y-up space for all parts. Leave normals at zero for flat shading.
- Share the resulting `Model` between views. Give each a stable ID and a `ModelView`. Store the callback's new value on every gesture phase, including cancellation. Mount `view.tools` wherever the two buttons fit.
- The viewport uses the GPU for lighting, depth testing and antialiasing. It reuses the last frame until the pose, model or dimensions change. A worker transfers the result to GPUI with one frame in flight per viewer, capped at 2× and 2048 pixels on the longest side.

### Tables, lists and inline charts

Use `navigation::Table` for fixed-height rows with aligned columns. Keep it on the view. Each header stays above the scrolling body. A column's weight controls its share of the width. The cell builder takes a row key and a column key and can return any GPUI element.

```rust
use lightforest_ui::navigation::{Table, TableColumn};
let table = Table::new(
    [
        TableColumn::new("clip", "Clip").weight(2).sortable(),
        TableColumn::new("activity", "Activity"),
    ],
    [17_u64, 42, 93],
);
```

Pass the ID, theme, empty state, cell builder and action handler to `table.render`. Select and Activate report the row key. On Sort, the owner updates `table.sort` and reorders `table.items`. Keep the selected key across reordering. Use `table.scroll.scroll_to_item(index, gpui::ScrollStrategy::Center)` to bring it back into view. See the [working queue](examples/workbench/sample/data.rs).

For rows that expand or wrap, keep a `gpui::ListState` per list. Pass it to [variable_rows](examples/workbench/sample/data/entries.rs). GPUI measures rows near the viewport. Call `remeasure_items(range)` after content changes, `splice(range, count)` for inserts or deletions, or `reset_with_uniform_height(count, px(theme.height))` for a new dataset. The scrollbar uses estimated heights until rows are measured. Call `scroll_to_reveal_item(index)` for a valid row, `scroll_to_end()` for a single jump or `set_follow_mode(gpui::FollowMode::Tail)` to follow a growing log. Notify the view after changing its state.

For ordinary [scrolling content](examples/workbench/sample/layout.rs), add `theme.scrollbar("bar", &handle)` after the scrollable child inside a relative parent. The scrollbar and child must share a handle. Reserve `layout::SCROLLBAR_WIDTH` if controls reach the edge. Use `layout::ScrollbarAxis` and `layout::ScrollbarMode` with `.axis()` and `.mode()` to change direction and visibility.

Use `plot::sparkline(samples, scale, color)` for a short history and `plot::sparkbars(samples, scale, color)` for individual levels. Both fill their parent and let its background show through. Choose one `plot::Scale` for comparable rows.

### Display titles, live values and actions

Add `ui.text_overlay("Waveform")` as the last child of a sized, relative display. It occupies no layout space. Use `.description("110 Hz")` for a secondary label. Add `.stat("Peak", value, ui.accent)` for values you already know. The display still receives pointer gestures through the text.

Text defaults to the top left. Use `.at(Anchor::BottomRight)` to move it. The prelude includes `Anchor`, with four corners and the midpoint of each edge. Run defaults to the top right and uses the kit's action button. Give it a stable ID and a click handler. The application decides what to do on click.

To stack items, put them in **one** `ui.overlays()` per display. Each corner has its own stack. Larger priorities sit closest to the edge. At the bottom, lower priorities stack upward. Priority defaults to zero and ties keep insertion order starting at the edge. Separate layers position themselves independently.

```rust
let labels = ui.overlays()
    .child(ui.text_overlay("Light study"))
    .child(ui.run_overlay("run", on_run))
    .child(ui.text_overlay("Position").at(Anchor::BottomLeft))
    .child(ui.text_overlay("Dawn.png").at(Anchor::BottomLeft).priority(10));

div().relative().size_full().child(picture).child(labels)
```

Use `ui.overlays().inset(16., 12.)` to set horizontal and vertical margins in logical pixels. Wrap another control with `ui.overlay(control).at(Anchor::TopRight)` to place it in the same stack as Run. Oversized stacks clip to the display. Allow space between opposing corners when choosing labels for narrow views.

To update the readout under the cursor, call `.inspect(id, callback)`. The callback takes the original overlay and a local [Probe](src/layout/probe.rs). Give each sibling its own ID. X and Y run from 0 to 1, starting at the top left. The callback chooses the data and units. Returning the original overlay keeps the title visible over gaps. Leaving the area restores the original overlay.

```rust
let title = ui.text_overlay("Waveform").description("110 Hz");
let overlay = title.inspect("wave", move |text, p| {
    let v = sample(p.x);
    text.stat("Amp", format!("{v:+.3}"), ui.accent)
        .guide(p.x)
        .marker([p.x, plot::scope_y(v)], ui.accent)
});
plot::scope(ui.accent, sample).relative().size_full().child(overlay)
```

For evenly spaced bars, use `p.bin(count)` to select a column, then place both the guide and marker at its center. For a projected path, [Motion](examples/workspaces/motion.rs) uses `OrbitCamera::nearest_sample` on the displayed points. [Color](examples/workspaces/color/sample.rs) uses the image's fitted bounds to sample the source pixel.

Open **RunOverlay** in Workbench to see all four corners, including a growing readout above a fixed filename. Run switches between two bundled stills. Open **TextOverlay** in Workbench or run `cargo run --locked --example workbench -- TextOverlay` to try the [simulated daily series](examples/workbench/sample/text_overlay.rs).

| Day 8 | Day 14 |
| --- | --- |
| ![Day 8 close 72.45 and volume 1.5M](examples/workbench/day-08.png) | ![Day 14 close 74.38 and volume 1.8M](examples/workbench/day-14.png) |

### Scrolling, panning and orbiting

Draw a static preview with the ordinary plot or image function. To make a viewer interactive, put a control layer inside the viewer's relative frame. Store its value on the owner. Here the caller supplies a callback that updates the camera and asks GPUI to redraw.

```rust
use lightforest_ui::{
    gesture::Modifier,
    plot::{plot_3d, Scale, Series},
    prelude::*,
    viewport::OrbitCamera,
};

fn trajectory(
    path: Series<3>,
    camera: OrbitCamera,
    change: impl Fn(OrbitCamera, Phase, &mut App) + 'static,
) -> Div {
    plot_3d(vec![path], [Scale::UNIT; 3], camera)
        .child(camera.controls("trajectory", Modifier::Alt, change))
}
```

| Use | Start with | Connect drawing and inspection |
| --- | --- | --- |
| Time or frequency | `Interval::FULL` | Use `at(x)` to sample the source and `fraction(t)` for markers. `show` lays out a short strip with its hit targets. Use `bins` to find visible samples in a long recording. |
| Flat images or plots | `PanZoom::FIT` | Use `show` for a picture, `point` for picking and `project` for markers. For plotted data, use `axes` for both lines and labels. |
| 3D | `OrbitCamera::default()` | Drag to rotate. The chosen modifier pans. Give the same camera to `plot_3d` and `nearest_sample`. A custom renderer can read the angles in radians or use just `Orbit::controls`. |

The two flat controls take `None` for plain drag or `Some(Modifier::Alt)` to reserve plain drag for another tool. Put them after the tool and before passive labels. [Waveform](examples/workbench/sample/media.rs) keeps its seek target inside the zoomed strip. [Color](examples/workspaces/color.rs) shares one transform between images and keeps its wipe outside. Give siblings distinct local IDs, even when they share a value.

Wheel zoom follows the cursor between 1× and 64×. Horizontal scrolling and zoom steps beyond the limits pass to the parent. Wheel steps report `Commit`. On drag, display previews and restore the supplied starting value on `Cancel`. Shift adjusts precision by default. For custom mappings, [drag_when](src/gesture.rs) chooses a tool on press and [scroll_for](src/gesture/wheel.rs) lets the caller handle or pass on each scroll event.

### Identity and edits

Give each interactive element a stable ID within its enclosing scope. A named Grid cell or `theme.group` scopes the entire subtree, so two groups can each contain a field named `level`. A plain Row or Column needs its own `.id(...)` when repeating a subtree. The group builder now returns `Stateful<Div>`. Pass the ID directly to `group` and remove any extra `.id(...)` on its result. See the [reordering checks](examples/catalogue/identity.rs).

Capture the domain ID in the callback to route edits. Use unique, hashable keys for tree rows, choices and select options. For a changing menu, call [keyed_menu](src/menu.rs) with pairs of stable keys and display labels. Labels may repeat. The short `menu` helper returns indices for fixed lists. For your own buttons, `item_id(&key)` turns a domain key into a local GPUI ID.

Build a [Tree](src/navigation.rs) with `Tree::new` for nested data or `Tree::from_rows` for an already flattened list of `TreeRow` values. Retain it between changes to the list. The renderer builds elements for the visible range and reports selection and expansion by key.

Control drags report Begin, zero or more Previews and a single Commit or Cancel. The callback from the press stays with the gesture. Removing the target from a live window cancels it. Reflow with the same keyed target preserves it. Use `Drag::delta` for placement and `Drag::precision_delta` for numeric movement. The precision modifier affects only new travel. Each History supports one open edit at a time. A NumberField ignores steps during its own drag. Other fields can still receive steps. Use an EditScope to coordinate controls that write to the same history. Graph and media viewports ignore wheel input during their own pan.

The [ruler](examples/catalogue/sequence.rs) takes the current position as a fraction before the division count. Its callback receives the fraction, phase and app. Escape returns the pre-press position, as on the media seek bar. The node frame movement callback also receives the phase.

Sliders and knobs accept a fraction from 0 to 1. The host converts the fraction to its own units, updates the value on preview and stores history on commit. The [signal model](examples/gallery/patch.rs) binds the same parameter to either shape.

```rust
let drive = Param::Drive;
let value = self.patch.read(cx).value().get(drive);
let dial = knob("drive", value, 48., drive.bind(&self.patch));
```

### Expensive views

Create [Cached::observe](src/layout/cached.rs) once in the owning view. Give it an initial value, a function that selects the inputs from the owner and a drawing function. Mount a clone in a slot with a definite size. The owner calls `cx.notify()` on changes. GPUI can reuse the drawing while the selected inputs and layout stay the same. App theme changes refresh the drawing. Include any local theme overrides in the selected inputs. Keep ordinary controls as element builders.

Keep a [FrameScope](src/scope/frames.rs) created with `FrameScope::new(budget, cx)` on the owner of a group of live views in one window. Pass `scope.child(active)` to nested displays. Use `poll(window, cx, sample)` during rendering to share the budget and subscribe to the next frame. Keep the old reading when it returns `None`. Hosts with their own frame clock can use `run` with a shared timestamp. A hidden view skips work, as does a view that already used its budget. This is cooperative. A single expensive callback can still block the UI thread. Keep decoding, I/O and expensive processing off that thread in the host.

### Docking

Start with `workspace(region(view), window, cx)`. A single view fills its region without a tab. Drag the gutters to resize adjacent regions. To put two views in one region, use `DockLayout::tabs().panel(a).panel(b)`. This gives you tabs for switching views. All of these layouts stay fixed by default.

Use [workspace_with_policies](src/region/docking.rs) to opt in per view. Unlisted views keep the defaults.

| Behavior | Policy |
| --- | --- |
| Show a fixed tab, even for a single view | `Policy::new("editor", Tabs::Horizontal)` |
| Let users drag the tab | `Policy::new("editor", Tabs::Horizontal).movable(true)` |

The [Gallery](examples/gallery.rs) enables dragging. A merge requires compatible kinds and permission to accept tabs throughout the target group. A split creates a new group. The host supplies the initial layout, size limits and collapse behavior.

For repeated or editable tab titles, assign each View a durable key. Keep the key unique within its workspace and reuse it when reopening the same instance.

```rust
let a = View::keyed("clip-17", "Preview", source, cx);
let b = View::keyed("clip-42", "Preview", output, cx);
let tabs = region(a).panel(b.clone());
b.update(cx, |view, cx| view.set_title("Output", cx));
```

`View::new` uses the original title as its key. Existing saved names remain valid. To migrate an existing tab to `View::keyed`, use its original saved name as the key. Changing the title leaves the key intact. See [KeyedView](examples/workbench/sample/workspace.rs).

[restore_layout](src/region/snapshot.rs) accepts the serializable output of `area.dump(cx)` and the live view entities. Duplicate keys fail validation. The function validates the central split tree and all side and bottom docks before applying them. It rejects unsupported versions, unknown views and malformed groups. Restore only layouts approved for the host’s current docking policy.

### Timeline state

Store [Sequence](src/timeline/editor.rs) in the owner. Build [TrackTimeline](src/timeline/tracks.rs) once and call `refresh` with each new project revision, including previews. Reuse it during playback. Handle `TrackEvent::Seek` and `Empty` with the local clock. The latter also clears selection in Workbench. Pass the full `TimeWindow` from `TrackEvent::Window` to `set_view` to preserve sub-frame scrolling. Use `set_window` for an explicit frame range such as Fit. The ruler, playhead, edit gestures and file targets share that range. For `TrackEvent::Files`, resolve the requested paths and call `Sequence::place` with the target track, frame and a new source. Locked tracks ignore drops.

Use `Theme::track_heading` for a track stripe, icon, title and trailing actions. Use `timeline::clip_face` as the content of an editable or locked clip. Pass the same track color and provide a waveform, filmstrip or custom preview as the child. For audio, pass the clip and normalized peak magnitudes for the full recording to [timeline::clip_waveform](src/timeline/waveform.rs). Trimming and slipping crop the same peaks. The separate `media::waveform` takes byte magnitudes, a playhead fraction, a bar width and `media::WAVE_COLORS` for the Studio audio player. Selection adds an inset outline. The [arrangement example](examples/workbench/sample/timeline/arrangement.rs) shows how to preserve source position while slipping and trimming. Use `Unit::format` for short ruler ticks and `Unit::timecode` for a full clock.

The [Workbench edit handler](examples/workbench/sample/timeline/arrangement/edits.rs) keeps the current tool separate from the placement policy. Layer is the example’s default. It allows overlapping drops with both sources intact and stops ordinary extending trims at the next clip. Protect previews a conflicting move as an outline and leaves the original intact. Insert opens space for an incoming clip. Overwrite replaces covered time and retains the source positions of surviving fragments. Insert and Overwrite moves accept one incoming clip.

Use `set_selection(ids)` to assign active clip IDs, toggle membership on `TrackEvent::Toggle` and update `options_mut().overlay` for the guide, proposed destination or time selection. The final field of `TrackEvent::Change` is the optional alignment tick. For each change, call `propose` against the project at pointer-down. A proposal either returns a complete revision or rejects the edit. Discard previews on cancellation and commit one revision at release. Group moves accept a slice of selected IDs. Register adjacent clips with `Sequence::link` for an explicit transition. It follows an edited cut while the source media still covers the requested range. Choose Roll to move a shared edge, Ripple to trim and shift following clips on the same track, or Slide to move a clip between two cuts. Choose Range and drag across one edge or one cut. `Sequence::fade_target` returns the available fade, limited by the source handles. Workbench shows the available crossfade duration and lets you cycle the curve before applying with a click or F. Escape returns to Select. Command-Z undoes one edit and Shift-Command-Z redoes it.

## Check changes

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets --features capture -- -D warnings
cargo test --locked --all-targets --features capture
cargo test --locked --features capture --doc
cargo run --locked --features capture --example workspaces -- target/workspace-previews
cargo run --locked --features capture --example composition -- target/composition.png
cargo run --locked --features capture --example catalogue -- target/signal.png 1
cargo run --locked --features capture --example catalogue -- target/compact.png 1 compact
cargo run --locked --release --features capture --example catalogue -- --bench 1
cargo run --locked --features capture --example gallery -- target/gallery.png 2
```

The headless Metal tests exercise all five examples at 1×, 1.25× and 2×. The catalogue capture accepts an output path, display scale and optional `compact`, `compare` or `orbit` mode. The benchmark warms up 16 frames and times 240 updates each for a moving playhead and changing gain. This measures application updates and headless GPUI frame preparation. It excludes physical presentation and input latency. The 1,000-clip unit test checks visibility and source lookup only.

## Scope

- Host code supplies files, task execution, media decoding, playback clocks and durable storage.
- The Workspace component in Workbench restores tabs, splits and a bottom dock. Durable persistence and host-specific size policies belong to the application.
- The multitrack example supports group moves, explicit transitions and four placement modes. A file drop places a ten-frame placeholder per file using only its name. The host determines actual media properties.
- The Canvas example edits a single connection in a 1,000-node graph. Use `Scene::interactive_viewport` for marquee selection and context actions. It reports world coordinates for hit testing and window coordinates for menus. The host chooses commands. `Points::from_domain` and `domain_values` convert custom curve units for editing. The host supplies axis labels.

The kit includes three Latin faces of Inter. See the [Inter license](assets/Inter-LICENSE).
The native glyph set includes paths from [Tabler Icons](https://tabler.io/icons). See the [Tabler license](assets/Tabler-LICENSE).
