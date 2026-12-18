# Moving regions in Lightforest Workspaces

Hold **Option** on macOS or **Alt** elsewhere for the shortcuts below. Linux and Windows also accept **Super** if the desktop passes it through. Commands act on regions inside the app. The left rail stays available on all nine workspaces.

Open the picker with **Option + R**, choose a region and press **Option + Q** to add another of the same kind. **Option + V** lifts the focused region out of its tile. Drag it with **Option + left button**, then press **Option + T** to tile everything again.

## Undo and redo

Use **Undo layout** above the overview button in the rail, or press **Command + Z** on macOS and **Control + Z** elsewhere. Add **Shift** to redo. The last 64 layout changes are shared across the nine workspaces and scratchpad. Undoing a close brings back the same region. A drag counts once when released. Changing focus, switching workspaces and editing content inside a region stay separate.

## Pointer

- Click a region to focus it. Right-click for actions. Double-click empty canvas to add a region. In floating space the picker defaults to a floating region near the click.
- Drag the short grip at the top center or use the modifier anywhere in a region. Double-click the grip to maximize or restore. Drag a shared divider to resize the tiles together. Drag an exposed edge to resize just that region.
- Drag a tile onto empty canvas to float it at its current size. Drop a tile over a tiled neighbor’s center to exchange positions. Drop near an edge to split on that side. A floating region stays free until you drop close to a tile edge. Hold Shift after starting a move to force floating over a tile. Escape cancels the drag.
- Drop a region on a number to move it there. Shift-click a number to send the focused region and follow it. A dot marks an occupied workspace.
- Hold Control together with Option or Alt to pan the image or 3D plot inside its frame.

## Modified pointer gestures

| While holding the modifier | Result |
| --- | --- |
| Left drag | Move a region |
| Shift + left drag | Detach a tile and resize from the nearest corner, or resize an existing float. Hold both keys before pressing the mouse button. |
| Shift + wheel | Move the focused region to a neighboring workspace and follow it |

## Keys

| While holding the modifier | Result |
| --- | --- |
| R / Shift + V | Open the picker with the workspace default / explicitly choose floating |
| Q or Return | Repeat the last region using this workspace’s placement mode |
| C | Close the focused region |
| V | Switch between floating and tiling |
| T / Shift + T | Tile all regions / float all regions |
| Arrow | Focus in that direction |
| Shift + arrow | Move in that direction |
| Control + arrow | Move the right or bottom edge, leaving other regions in place |
| Semicolon / apostrophe | Resize left / right |
| J / Shift + J | Rotate the split / exchange its two sides |
| B | Balance the splits |
| P | Toggle pseudotiling, keeping a smaller region inside a tile |
| Shift + P | Pin a floating region across workspaces |
| Control + C | Center a floating region |
| F or D | Fill the workspace with one region or restore the layout |
| Backtick / Shift + backtick | Cycle forward / backward through regions |
| 1–9 | Switch workspace |
| Shift + 1–9 | Move the focused region and follow it |
| Control + 1–9 | Send the focused region and stay here |
| Left / right bracket or Page Up / Page Down | Cycle workspaces |
| S / Shift + S | Toggle the scratchpad / send the focused region to it |
| Tab or O | Toggle the workspace overview |
| / | Show shortcuts |

## Floating space

In workspace 1, hold Option and Shift, press in the lower-right quarter of Waveform and drag up and left. Waveform lifts out at its current size and its opposite corner stays in place. The other tiles stay put. Double-click the exposed canvas to add a region, or press Option + V with Waveform focused to put it back in its original slot. Escape during the drag restores the split. To resize adjacent tiles together, drag their shared divider with no modifier keys.

Empty workspaces default to floating. Double-click the dots to place a region near the pointer. You can drag across a whole row or column of regions. When the preview crosses an occupied area, the outline shows the nearest available landing spot. Release to place it there or press Escape to cancel. Resizing stops at neighboring edges.

A thin guide appears when a floating region’s edges or center come within five logical pixels of another region or the canvas. Resizing aligns only the edges you pull. Moving the center of a region into a similarly shaped gap previews a fit immediately.

To start a row or column, pause for 180 ms beside a single region. Try placing one region in a corner, then hover beside or below it with another. Workspace edges attract suggestions from farther away, and corners have the most reach. Moving away dismisses the suggestion.

The white outline shows where the region will land. A partial fit changes the region’s proportions. Joining a row matches its height and keeps your width. Joining a column matches its width and keeps your height. The remaining dimension adjusts if space is tight or the gap is a close fit. Release to accept. Hold **Control** after starting the drag and through release to ignore alignment and fitting. The usual collision limits still apply.

Adding a region first uses available canvas, trying a smaller size if necessary. If no usable space remains, it shares the largest existing frame. Dragging an existing region never makes room by moving its neighbors.

## Tiling a floating arrangement

Arrange floating regions by dragging them, then press **Option + T** to fill the workspace. **Option + Shift + T** returns to floating. The solver divides the longer axis and groups nearby region centers on each side. Repeating this process gives equal areas while preserving approximate spatial order. Shift + T restores the remembered floating positions. Resetting the existing splits with B keeps their structure.

The first three workspaces have examples. The other six start empty. S opens a temporary scratchpad above the current workspace. Shift + S there returns the selected region to the workspace below.

## Where the controls come from

The [Hyprland example configuration](https://github.com/hyprwm/Hyprland/blob/main/example/hyprland.lua) assigns Q to launch, R to the launcher, C to close, V to float, P to pseudotile and J to change the split. It also supplies directional focus, numbered workspaces, scratchpad controls and [mouse gestures](https://wiki.hypr.land/configuring/core/binds/devices/mouse/). Lightforest launches regions inside the app and uses the nine numbers on its rail.

The [end-4 configuration](https://github.com/end-4/dots-hyprland/blob/main/dots/.config/hypr/hyprland/keybinds.lua) adds Shift + arrow movement, Shift + wheel transfers, Tab overview, a slash shortcut guide, split adjustment keys and an independent send-without-following command. Its Q closes a window and P pins one. Lightforest keeps the upstream Q and P commands and uses Shift + P for pinning. Control stands in for a second modifier when Option is already held.

Lightforest assigns its own keys to tile all, balance, exchange split sides, open a floating picker and center a region. See [Dwindle layout](https://wiki.hypr.land/configuring/layouts/dwindle-layout/) for the underlying split model and [Hyprland dispatchers](https://wiki.hypr.land/configuring/core/dispatchers/) for the distinction between an action and a binding. Change [shortcuts.rs](shortcuts.rs) to remap the example without changing the layout model.
