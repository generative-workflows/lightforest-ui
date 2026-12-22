# Proportions for desktop views

Start with the task that needs the most area. In [Sound](examples/workspaces/sound.rs)
the waveform and spectrum grow with the window. The four knobs stay together
at the top of the inspector so their labels remain easy to scan.

## Published guidance

- [Apple on layout](https://developer.apple.com/design/human-interface-guidelines/layout)
  recommends alignment across changing window sizes. [Carbon on spacing](https://www.carbondesignsystem.com/building-blocks/foundations/spacing/overview)
  explains how smaller gaps signal closer relationships.
- [Apple on accessibility](https://developer.apple.com/design/human-interface-guidelines/accessibility)
  lists 28 × 28 pt as the default macOS control size and 20 × 20 pt as the minimum.
  Leave room between targets. [Microsoft on compact sizing](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/compact-sizing)
  recommends applying density locally in a mixed interface, especially for pointer-driven settings.
- [Apple on split views](https://developer.apple.com/design/human-interface-guidelines/split-views)
  shows how a navigator and inspector can flank an authoring canvas.
  [Apple on sidebars](https://developer.apple.com/design/human-interface-guidelines/sidebars)
  places navigation on the leading edge and accounts for its cost in screen space.

## Lightforest defaults

These are local choices in GPUI logical pixels at the default scale. The
[theme](src/theme.rs) supplies a standard height of 32 and gap of 4.
The [composition helpers](src/defaults.rs) derive their measurements from both.

| Container | Placement |
| --- | --- |
| `ui.row()` and `ui.grid()` | Separate peers by 4. Use the free `row()` for touching edges. |
| `ui.column()` and `ui.panel()` | Leave 8 between related rows. A general panel has 16 padding and 12 between groups. |
| `ui.control_stack()` | Keep settings together at the leading edge. Cap width at 256 including 8 on either side. Leave 6 above and below and 4 between rows. |
| `ui.control_row()` | Align short labels in 64. Leave 4 before the value. Below 184 inner width, move the value to the next line so it gets the whole width. |
| `ui.control_input()` | Fill the value column at height 28. A taller child can grow its row. |
| `ui.control_rows_height(n)` | Reserve only the rows and intervening gaps in a fixed grid. Two rows take 60. Let wrapping forms measure themselves. |
| `ui.canvas_surface()` | Fill the region. Place plots outside the capped stack and let them share spare height. |

The field and compact row use `ui.control_value_width()` for the 116 preferred input width. At the 256 cap a slider gets 172. At 200 it still gets 116. At 199 it wraps
and gets 183. For long translated labels, use a separate line above the input.
Keep the containing panel scrollable if its height can fall below its contents.

```rust
let fields = ui.control_stack()
    .max_w(px(320.))
    .child(ui.control_row("Gain", ui.control_input(gain)))
    .child(ui.control_row("Pan", ui.control_input(pan).h(px(32.))));
```

Apply a local `ui.scaled(factor)` to scale type and geometry together.
Change `gap` on a copy of the theme for spacing alone. Use GPUI modifiers
last for individual exceptions. The app owns the split and its resize limits.

## Workbench placement guide

These recommendations use the names in the [story list](examples/workbench/stories.rs).
The linked sources explain the principles or show a product precedent.
The table describes how to compose each family in Lightforest.

| Components | Placement and proportions |
| --- | --- |
| Button, Icon, Toolbar, Switch, Checkbox | Center a 16 glyph in a 28 target. Include the checkbox label in the target. Separate [toolbar groups](https://developer.apple.com/design/human-interface-guidelines/toolbars) by more space than their members. |
| Knob, Slider, NumericCell, NumberField | Pair a dial with two 14-high lines for name and value. Give the slider spare width. For [precise adjustment](https://developer.apple.com/design/human-interface-guidelines/sliders) keep a numeric value and units close. |
| Tabs, Segments, Select | Fit tabs to captions. Give [segments](https://developer.apple.com/design/human-interface-guidelines/segmented-controls) equal shares. Switch to Select when the longest caption no longer fits its share. |
| Text, TextField, TextArea, NameField | Use 12 type on 16 lines for controls. Reserve a full row for a single line. Grow multiline text vertically. Keep the name in place while editing. |
| Tooltip, Popover, Menu | Anchor beside the trigger, clear of the pointer. Fit the longest action and shortcut. Keep [popovers](https://developer.apple.com/design/human-interface-guidelines/popovers) to one small group. |
| Progress, History, EditScope, InputScope, FrameScope, Cached | Give progress a thin track across the available width. Keep the content's existing bounds through updates. Scopes need no extra frame or padding. |
| Row, Column, Grid, Flow, AutoFit, Rule, Scroll | Align shared edges with Grid. Let repeated tiles reflow at their minimum useful width. Reserve a single 1-pixel rule between groups and scroll only the constrained area. |
| ControlField, ControlGroup, PanelRows | Use the wrapping 46/54 field split for longer names. Stack joined rows flush and put disclosure above the rows it controls. |
| Sidebar, Navigation, NavigationSection, NavigationFooter, CatalogPanel, Search, FileBrowser, TaskManager | Keep search above results and actions below. Let the list absorb height changes. Reserve space for file or task status at the trailing edge. |
| Item, List, VirtualRows, ChevronMenu, ChevronBranch, FileTree | Align names at each depth. Reserve a disclosure column even for leaves and a distinct target for secondary actions. |
| Table, VariableRows, Sparkbars, Sparkline | Align [table columns](https://developer.apple.com/design/human-interface-guidelines/lists-and-tables) by value type. Give long names spare width. Match the size and scale of charts being compared across rows. |
| ColorWheel, ColorPicker, ColorRamp, CurveMapping, PointHandle | Keep the wheel square, with a [color sample](https://developer.apple.com/design/human-interface-guidelines/color-wells) near its numeric value. Stretch ramps horizontally. Leave room to grab handles at both endpoints. |
| LevelMeter, Spectrum, Scope, Plot2D, Plot3D, TextOverlay, RunOverlay | Keep meters slim. Give plots remaining space. Reduce [axis label density](https://developer.apple.com/design/human-interface-guidelines/charts) as width falls. Anchor readouts away from the moving marker. |
| Canvas, Placed, Node, Annotation, Marker, Port, Wires | Give [related nodes](https://reactflow.dev/learn/layouting/sub-flows) a shared frame. Align port centers to rows, leave a lane for wires and keep hit areas larger than the marks. |
| NodeAction, NodeHeader, NodeSection, NodeField, Mark, Preview, Readout, Summary | Reserve header ends for actions. Stack fields on shared edges, align values, and let the preview keep its aspect ratio as node width changes. |
| DragSource, DropTarget, ModelViewer, MediaPreview, Stage, MediaCompare, Media, Expanded, Choice, Placer, StageGrip | Fit the whole subject initially. Compare at equal scale. Keep [drop destinations](https://developer.apple.com/design/human-interface-guidelines/drag-and-drop) and handles visible over the image without shifting it. |
| MediaTransport, MediaPlayhead, Clock, Waveform, MuteButton, PlayButton, VideoPlayer | Reserve stable widths for the buttons and widest clock reading. Give seeking the remaining span and a taller hit area than the hairline. |
| TimelineRuler, TimelinePlayhead, TimeScale, TrackLane, TrackHeader, TrackTimeline, PlaybackRange, KeyLane | Use one time origin and scale across lanes. Match header and lane heights. Thin ticks before labels collide. |
| ClipBlock, ClipStack, ClipFilmstrip, ClipWaveform | Preserve duration horizontally. Adjust strip and waveform heights to the editing task, as in [Final Cut Pro](https://support.apple.com/guide/final-cut-pro/verb8e5d346/mac). Protect trim targets on short clips. |
| Timecode, RulerUnits, FrameField, InOutReadout, PlaybackControls, PlaybackMode | Reserve the widest formatted reading. Keep transport buttons together so changing units leaves play and step targets stationary. |
| Gutter, View, Region, Workspace, KeyedView, RegionActions, RegionTab | Give a lone view the full frame. Share one gutter across a split. Keep actions outside scrolling tabs and make the grab area wider than the visible seam. |
